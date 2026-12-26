//! Sound in a Bevy game.
//!
//! [`Audio`] is a resource: add sounds to it once, then play them from any system.
//!
//! ```ignore
//! fn setup(mut audio: ResMut<Audio>) {
//!     let ping = audio.add(Sound::tone(880, 120, 200));
//!     audio.play(ping, 255);
//! }
//! ```
//!
//! Every frame the plugin mixes one frame's worth of samples and sends it to the output:
//! the console's sound chip, the browser, or (on a PC, with `PS2_AUDIO_DUMP=file.wav`) a file.
//!
//! A sound can also belong to a place: a [`SoundEmitter`] on an entity is heard louder
//! the nearer it is to the listener, and from the side it is on.
//!
//! The mix is made for one speaker for as long as no playing sound is off the middle,
//! exactly as it was before sounds could be panned; a frame in which one is, is mixed
//! for two.
use crate::Camera3d;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_audio::{
    Group, Mixer, Music, MusicError, Output, Playback, SAMPLE_RATE, Sound, SoundId, Voice, Volumes,
};

/// Plays sounds. See the module documentation.
#[derive(Resource)]
pub struct Audio {
    mixer: Mixer,
    /// `None` if the console's sound driver could not be loaded: the game runs silent.
    output: Option<Output>,
    /// Whether opening the output has been tried (it happens on first use).
    opened: bool,
    buffer: Vec<i16>,
    music: Option<Music>,
    /// Music that is fading out while `music` fades in: a crossfade.
    leaving: Option<Music>,
    /// The loudest sample of the last frame's mix, and of each speaker.
    peak: i16,
    levels: (i16, i16),
}

impl Default for Audio {
    fn default() -> Self {
        Audio {
            mixer: Mixer::new(),
            output: None,
            opened: false,
            buffer: Vec::new(),
            music: None,
            leaving: None,
            peak: 0,
            levels: (0, 0),
        }
    }
}

impl Audio {
    /// Stores a sound for playing later.
    pub fn add(&mut self, sound: Sound) -> SoundId {
        self.mixer.add(sound)
    }

    /// Loads one of the game's sound files (WAV) by name; see `ps2_rt::fs::asset`.
    /// `None` if the file is missing or not a WAV this crate can read.
    pub fn load_wav(&mut self, name: &str) -> Option<SoundId> {
        let file = ps2_rt::fs::asset(name).ok()?;
        Some(self.add(Sound::from_wav(&file).ok()?))
    }

    /// Plays a sound once at `volume` (0..=255).
    pub fn play(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.mixer.play(sound, volume)
    }

    /// Plays a sound over and over until stopped.
    pub fn play_looped(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.mixer.play_looped(sound, volume)
    }

    /// Plays a sound with everything said: its volume group, its place between the
    /// speakers, its priority, a fade in.
    /// `audio.play_with(line, Playback { group: Group::Voice, ..Default::default() })`.
    pub fn play_with(&mut self, sound: SoundId, how: Playback) -> Option<Voice> {
        self.mixer.play_with(sound, how)
    }

    /// Loudness of a playing sound, 0..=255. Nothing happens if it has ended.
    pub fn set_volume(&mut self, voice: Voice, volume: u8) {
        self.mixer.set_volume(voice, volume);
    }

    /// Moves a playing sound between the speakers: −127 left, 0 the middle, 127 right.
    pub fn set_pan(&mut self, voice: Voice, pan: i8) {
        self.mixer.set_pan(voice, pan);
    }

    /// Speed and pitch of a playing sound: 1000 is as recorded, 2000 an octave higher.
    pub fn set_pitch(&mut self, voice: Voice, per_mille: u32) {
        self.mixer.set_pitch(voice, per_mille);
    }

    /// Stops a playing sound at once. Nothing happens if it has ended.
    pub fn stop(&mut self, voice: Voice) {
        self.mixer.stop(voice);
    }

    /// Stops every sound at once (a level ends, the game is paused). The music plays on:
    /// that is [`stop_music`](Audio::stop_music).
    pub fn stop_all(&mut self) {
        self.mixer.stop_all();
    }

    /// Lets a playing sound die away over `millis`, then stops it and frees its voice.
    pub fn fade_out(&mut self, voice: Voice, millis: u32) {
        self.mixer.fade_out(voice, millis);
    }

    /// Makes a playing sound rise from silence over `millis`.
    pub fn fade_in(&mut self, voice: Voice, millis: u32) {
        self.mixer.fade_in(voice, millis);
    }

    /// True until that sound has ended, been stopped or faded out: how to ask whether a
    /// sound has finished.
    pub fn is_playing(&mut self, voice: Voice) -> bool {
        self.mixer.is_playing(voice)
    }

    /// How many of the eight voices are busy.
    pub fn playing(&self) -> usize {
        self.mixer.playing()
    }

    /// The volume controls: the master and one per group, each 0..=255.
    pub fn volumes(&self) -> Volumes {
        self.mixer.volumes
    }

    /// Sets the volume controls; heard from this frame on, by sounds already playing too.
    pub fn set_volumes(&mut self, volumes: Volumes) {
        self.mixer.volumes = volumes;
    }

    /// Starts music from one of the game's files (see `ps2_rt::fs::open_asset`), replacing
    /// any music already playing. The file is a WAV with 16-bit mono samples at 24,000 a
    /// second; put an `.mp3`, `.ogg` or `.flac` in `assets/` and the build makes one.
    /// The music is read from its file as it plays, so its length costs no memory.
    pub fn play_music(&mut self, name: &str, repeat: bool) -> Result<(), MusicError> {
        let file = ps2_rt::fs::open_asset(name).map_err(|_| MusicError::File)?;
        self.music = Some(Music::open(file, repeat)?);
        Ok(())
    }

    /// Starts music as [`play_music`](Audio::play_music) does, but fades it in over
    /// `millis` while the music already playing fades out: a crossfade. For that long
    /// two files are read each frame instead of one. (If an earlier crossfade is still
    /// going, the music that was fading out stops.) With no music playing it is a fade in.
    pub fn crossfade_music(
        &mut self,
        name: &str,
        repeat: bool,
        millis: u32,
    ) -> Result<(), MusicError> {
        let file = ps2_rt::fs::open_asset(name).map_err(|_| MusicError::File)?;
        let mut music = Music::open(file, repeat)?;
        music.fade_in(millis);
        self.fade_out_music(millis);
        self.music = Some(music);
        Ok(())
    }

    /// Lets the music die away over `millis`, then stops it.
    pub fn fade_out_music(&mut self, millis: u32) {
        if let Some(mut music) = self.music.take() {
            music.fade_out(millis);
            self.leaving = Some(music);
        }
    }

    /// True while music is still fading out: a crossfade or a fade out is under way.
    pub fn music_fading(&self) -> bool {
        self.leaving.is_some()
    }

    /// Stops the music at once, and any music that was still fading out.
    pub fn stop_music(&mut self) {
        self.music = None;
        self.leaving = None;
    }

    /// Loudness of the music, 0..=255.
    pub fn set_music_volume(&mut self, volume: u8) {
        if let Some(music) = &mut self.music {
            music.volume = volume;
        }
    }

    /// Seconds of the music played so far (of this pass, when repeating); `None` if no
    /// music is playing.
    pub fn music_seconds(&self) -> Option<f32> {
        self.music
            .as_ref()
            .filter(|music| !music.finished())
            .map(Music::seconds)
    }

    /// How loud the last frame's mix was: its largest sample, 0 (silence) to 32767.
    pub fn peak(&self) -> i16 {
        self.peak
    }

    /// How loud the last frame's mix was in the left and in the right speaker. The two
    /// are equal unless a sound is panned.
    pub fn levels(&self) -> (i16, i16) {
        self.levels
    }

    /// False if the console's sound driver is missing (the game then runs without sound).
    pub fn available(&self) -> bool {
        !self.opened || self.output.is_some()
    }
}

/// Mixes the next frame of sound and queues it. Runs once per frame.
pub(crate) fn play(mut audio: ResMut<Audio>, display: Res<crate::Display>) {
    let audio = &mut *audio;
    if !audio.opened {
        audio.opened = true;
        audio.output = Output::open();
        if audio.output.is_none() {
            ps2_rt::println!("no sound: the sound driver (audsrv.irx) could not be loaded");
        }
    }
    let Some(output) = &mut audio.output else {
        return;
    };
    let hz = if display.screen.height == 512 { 50 } else { 60 };
    let samples = output.wanted((SAMPLE_RATE / hz) as usize);
    // For one speaker unless a sound is off the middle this frame.
    let stereo = audio.mixer.stereo();
    if stereo {
        audio.buffer.resize(samples * 2, 0);
        audio.mixer.mix_stereo(&mut audio.buffer);
    } else {
        audio.buffer.resize(samples, 0);
        audio.mixer.mix(&mut audio.buffer);
    }
    let volumes = audio.mixer.volumes;
    for music in [&mut audio.leaving, &mut audio.music].into_iter().flatten() {
        // The group's control and the master apply for the length of the mix only: what
        // `set_music_volume` set stays what it was.
        let own = music.volume;
        music.volume = volumes.apply(Group::Music, own);
        if stereo {
            music.mix_into_stereo(&mut audio.buffer);
        } else {
            music.mix_into(&mut audio.buffer);
        }
        music.volume = own;
    }
    // Faded out: its file is closed.
    if audio.leaving.as_ref().is_some_and(Music::finished) {
        audio.leaving = None;
    }
    if stereo {
        audio.levels = (
            loudest(audio.buffer.iter().step_by(2)),
            loudest(audio.buffer.iter().skip(1).step_by(2)),
        );
        audio.peak = audio.levels.0.max(audio.levels.1);
        output.queue_stereo(&audio.buffer);
    } else {
        audio.peak = loudest(audio.buffer.iter());
        audio.levels = (audio.peak, audio.peak);
        output.queue(&audio.buffer);
    }
}

/// The largest sample, as a level: 0 (silence) to 32767.
fn loudest<'a>(samples: impl Iterator<Item = &'a i16>) -> i16 {
    samples
        .map(|sample| sample.saturating_abs())
        .max()
        .unwrap_or(0)
}

/// A sound that comes from a place in the world: put it on an entity with a `Transform`.
/// It is heard louder the nearer the entity is to the listener, and from the side it is
/// on. See [`SoundListener`] for who listens.
///
/// ```ignore
/// commands.spawn((SoundEmitter::looped(sounds.waterfall, 30.0), Transform::from_xyz(4.0, 0.0, -12.0)));
/// ```
///
/// A looped emitter holds one of the eight voices while it is within `range` of the
/// listener and gives it back beyond (it starts over when the listener returns). One that
/// is not looped plays once from when it is added, heard or not. Removing the component
/// or despawning the entity stops the sound.
#[derive(Component, Clone, Copy, Debug)]
#[require(Transform)]
#[component(on_add = enlist, on_remove = silence)]
pub struct SoundEmitter {
    /// The sound it plays.
    pub sound: SoundId,
    /// How loud it is right at the listener, 0..=255.
    pub volume: u8,
    /// The distance at which it can no longer be heard, in the world's units. The
    /// loudness falls in a straight line from `volume` at the listener to nothing here.
    pub range: f32,
    /// Whether the sound repeats (true) or plays once (false).
    pub looped: bool,
    /// The volume control it obeys.
    pub group: Group,
    state: Emitting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Emitting {
    /// Not started, or a looped sound out of range.
    Waiting,
    Playing(Voice),
    /// A sound that is not looped has played.
    Done,
}

impl SoundEmitter {
    /// A sound played once from where the entity is, at full volume.
    pub fn new(sound: SoundId, range: f32) -> Self {
        SoundEmitter {
            sound,
            volume: 255,
            range,
            looped: false,
            group: Group::Effects,
            state: Emitting::Waiting,
        }
    }

    /// A sound that repeats for as long as the entity has this component.
    pub fn looped(sound: SoundId, range: f32) -> Self {
        SoundEmitter {
            looped: true,
            ..SoundEmitter::new(sound, range)
        }
    }

    /// The same emitter this loud right at the listener, 0..=255.
    pub fn with_volume(mut self, volume: u8) -> Self {
        self.volume = volume;
        self
    }

    /// The same emitter obeying this volume control instead of `Group::Effects`.
    pub fn with_group(mut self, group: Group) -> Self {
        self.group = group;
        self
    }

    /// The voice it is playing on right now, to change its pitch for example.
    pub fn voice(&self) -> Option<Voice> {
        match self.state {
            Emitting::Playing(voice) => Some(voice),
            _ => None,
        }
    }

    /// True once a sound that is not looped has played to its end.
    pub fn finished(&self) -> bool {
        self.state == Emitting::Done
    }
}

/// Marks the entity that hears [`SoundEmitter`]s: its place, and which way it faces
/// (its right-hand side, +x of its `Transform`, is the right speaker). Without one the
/// first [`Camera3d`] listens; in a game with neither, the middle of the screen.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(Transform)]
pub struct SoundListener;

/// The first emitter of a game puts [`emit`] on the plugin's list of late jobs (see
/// [`crate::jobs`]): once every emitter and listener has its place in the world, before
/// the frame's sound is mixed. A game without emitters has none of that code.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<SoundEmitter>(&mut world, |world, state, _| {
        crate::jobs::with::<Emitters>(world, state, emit);
    });
}

/// What [`emit`] reads and changes.
type Emitters<'w, 's> = (
    ResMut<'w, Audio>,
    Query<'w, 's, (&'static mut SoundEmitter, &'static GlobalTransform)>,
    Query<'w, 's, &'static GlobalTransform, With<SoundListener>>,
    Query<'w, 's, &'static GlobalTransform, With<Camera3d>>,
);

/// An emitter is going away: its sound stops (over a few milliseconds, so it does not click).
fn silence(mut world: DeferredWorld, context: HookContext) {
    let voice = world
        .get::<SoundEmitter>(context.entity)
        .and_then(SoundEmitter::voice);
    if let (Some(voice), Some(mut audio)) = (voice, world.get_resource_mut::<Audio>()) {
        audio.fade_out(voice, 20);
    }
}

/// Sets the volume and the side of every emitter's sound from where it is relative to the
/// listener. Runs once per frame, before the mix; does nothing in a game without emitters.
pub(crate) fn emit((mut audio, mut emitters, listeners, cameras): Emitters) {
    if emitters.is_empty() {
        return;
    }
    let ear = listeners.iter().next().or_else(|| cameras.iter().next());
    let ear = ear.copied().unwrap_or(GlobalTransform::IDENTITY);
    let (_, facing, place) = ear.to_scale_rotation_translation();
    let turned = facing.inverse();
    for (mut emitter, at) in &mut emitters {
        // Where the sound is as the listener sees it: +x is to its right.
        let offset = turned * (at.translation() - place);
        let distance = offset.length();
        let range = emitter.range.max(f32::MIN_POSITIVE);
        let near = (1.0 - distance / range).clamp(0.0, 1.0);
        let volume = (emitter.volume as f32 * near) as u8;
        // The side it is on. Right next to the listener the direction means little and
        // would jump about: within a tenth of the range it eases to the middle.
        let side = (offset.x / distance.max(range * 0.1)).clamp(-1.0, 1.0);
        let pan = bevy_math::ops::round(side * 127.0) as i8;
        let playing = emitter.voice().filter(|voice| audio.is_playing(*voice));
        let state = match (playing, emitter.state) {
            (Some(voice), _) if near == 0.0 && emitter.looped => {
                audio.stop(voice);
                Emitting::Waiting
            }
            (Some(voice), state) => {
                audio.set_volume(voice, volume);
                audio.set_pan(voice, pan);
                state
            }
            (None, Emitting::Waiting) if near > 0.0 || !emitter.looped => {
                let how = Playback {
                    volume,
                    looped: emitter.looped,
                    group: emitter.group,
                    pan,
                    ..Playback::default()
                };
                match audio.play_with(emitter.sound, how) {
                    Some(voice) => Emitting::Playing(voice),
                    // No voice was free. A looped sound tries again; another is over.
                    None if emitter.looped => Emitting::Waiting,
                    None => Emitting::Done,
                }
            }
            (None, Emitting::Playing(_)) if !emitter.looped => Emitting::Done,
            // A looped sound that was stopped from outside (`stop_all`) starts again.
            (None, Emitting::Playing(_)) => Emitting::Waiting,
            (None, state) => state,
        };
        if state != emitter.state {
            emitter.state = state;
        }
    }
}
