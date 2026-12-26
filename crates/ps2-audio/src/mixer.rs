//! The mixer: several sounds playing at once, added into one stream.
use crate::Sound;
use alloc::vec::Vec;

/// How many sounds can play at the same time.
pub const VOICES: usize = 8;

/// A sound added to a [`Mixer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundId(usize);

/// A sound that is playing: use it to change or stop that one playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voice {
    slot: usize,
    /// Tells this playback apart from an earlier one that used the same slot.
    serial: u32,
}

/// Which volume control a sound obeys: see [`Volumes`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    /// Sound effects: what a sound belongs to unless told otherwise.
    #[default]
    Effects,
    /// Music: the stream played from a file, and any sound played as music.
    Music,
    /// Speech.
    Voice,
}

/// The volume controls of an options menu, each 0 (silent) to 255 (full): one for
/// everything and one per [`Group`]. Four plain numbers, so a save can store them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volumes {
    /// Loudness of everything, 0 (silent) to 255 (full). 255 by default.
    pub master: u8,
    /// Loudness of the music, 0 to 255, on top of `master`. 255 by default.
    pub music: u8,
    /// Loudness of sound effects, 0 to 255, on top of `master`. 255 by default.
    pub effects: u8,
    /// Loudness of speech, 0 to 255, on top of `master`. 255 by default.
    pub voice: u8,
}

impl Default for Volumes {
    fn default() -> Self {
        Volumes::FULL
    }
}

impl Volumes {
    /// Everything at full: what a game starts with.
    pub const FULL: Volumes = Volumes {
        master: 255,
        music: 255,
        effects: 255,
        voice: 255,
    };

    /// The control of one group.
    pub fn of(&self, group: Group) -> u8 {
        match group {
            Group::Effects => self.effects,
            Group::Music => self.music,
            Group::Voice => self.voice,
        }
    }

    /// Sets one group's volume control, 0 (silent) to 255 (full).
    pub fn set(&mut self, group: Group, volume: u8) {
        match group {
            Group::Effects => self.effects = volume,
            Group::Music => self.music = volume,
            Group::Voice => self.voice = volume,
        }
    }

    /// What is left of `volume` after the group's control and the master. With both at
    /// full it is `volume` itself, so a game that never touches them hears no change.
    pub fn apply(&self, group: Group, volume: u8) -> u8 {
        let group = self.of(group);
        if group == 255 && self.master == 255 {
            return volume;
        }
        (volume as u32 * group as u32 / 255 * self.master as u32 / 255) as u8
    }
}

/// How to start a sound, for [`Mixer::play_with`]. `Playback::default()` is what
/// [`Mixer::play`] does at full volume; name only what differs:
/// `Playback { volume: 180, group: Group::Voice, ..Default::default() }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Playback {
    /// 0 (silent) to 255.
    pub volume: u8,
    /// Repeats until stopped.
    pub looped: bool,
    /// The volume control it obeys.
    pub group: Group,
    /// −127 (left speaker only) to 127 (right speaker only); 0 is the middle.
    pub pan: i8,
    /// When all voices are busy, a new sound takes the place of one whose priority is
    /// not higher than its own: the lowest first, the oldest among equals.
    pub priority: u8,
    /// Milliseconds over which it rises from silence; 0 starts at once.
    pub fade_in: u32,
}

impl Default for Playback {
    fn default() -> Self {
        Playback {
            volume: 255,
            looped: false,
            group: Group::Effects,
            pan: 0,
            priority: 0,
            fade_in: 0,
        }
    }
}

/// A level that rises or falls a little with every sample: a fade.
#[derive(Clone, Copy)]
pub(crate) struct Fade {
    /// 0 (silent) to [`Fade::FULL`].
    level: u32,
    /// How far the level moves per sample; 0 when it is at rest.
    step: i32,
}

impl Fade {
    const FULL: u32 = 1 << 24;
    /// At full and at rest: no fade.
    pub(crate) const NONE: Fade = Fade {
        level: Fade::FULL,
        step: 0,
    };

    /// How far to move per sample to cross the whole range in `millis`.
    fn step(millis: u32) -> i32 {
        let samples = millis.min(600_000) * (crate::SAMPLE_RATE / 1000);
        (Fade::FULL / samples.max(1)).max(1) as i32
    }

    /// Starts from silence and rises to full in `millis`.
    pub(crate) fn rise(&mut self, millis: u32) {
        if millis > 0 {
            *self = Fade {
                level: 0,
                step: Fade::step(millis),
            };
        }
    }

    /// Falls to silence from where it is, at the pace that takes `millis` from full.
    pub(crate) fn fall(&mut self, millis: u32) {
        self.step = -Fade::step(millis);
    }

    /// True if there is nothing to do per sample.
    pub(crate) fn none(&self) -> bool {
        self.level == Fade::FULL && self.step == 0
    }

    /// True once a fall has reached silence.
    pub(crate) fn ended(&self) -> bool {
        self.level == 0 && self.step < 0
    }

    /// The level for the next sample, 0..=65536, moving on by one sample.
    #[inline(always)]
    pub(crate) fn next(&mut self) -> i32 {
        let gain = (self.level >> 8) as i32;
        self.level = (self.level as i32 + self.step).clamp(0, Fade::FULL as i32) as u32;
        gain
    }

    /// After a block: a rise that has arrived is no longer a fade.
    pub(crate) fn settle(&mut self) {
        if self.level == Fade::FULL {
            self.step = 0;
        }
    }
}

/// Adds `value` to a sample of the mix; too loud is limited, not wrapped around.
#[inline(always)]
pub(crate) fn add(sample: &mut i16, value: i32) {
    *sample = (*sample as i32 + value).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
}

/// The volume of each speaker for a sound at `volume` panned to `pan`. In the middle both
/// get `volume` (so an unpanned sound is as loud as it always was); towards one side the
/// other speaker falls away in a straight line and the near one stays as it is.
pub(crate) fn speakers(volume: i32, pan: i8) -> (i32, i32) {
    let pan = pan.max(-127) as i32;
    (
        volume * (127 - pan.max(0)) / 127,
        volume * (127 + pan.min(0)) / 127,
    )
}

struct Playing {
    sound: usize,
    serial: u32,
    /// Position in the sound, in 1/65536 samples.
    position: u64,
    /// How far the position moves per output sample: 65536 is the sound's own pitch.
    step: u32,
    volume: u8,
    looping: bool,
    group: Group,
    pan: i8,
    priority: u8,
    fade: Fade,
}

impl Playing {
    /// The next sample of the sound, moving on; `None` at the end of one that does not
    /// repeat.
    #[inline(always)]
    fn next(&mut self, samples: &[i16], length: u64) -> Option<i32> {
        if self.position >= length {
            if !self.looping {
                return None;
            }
            self.position %= length;
        }
        let sample = samples[(self.position >> 16) as usize] as i32;
        self.position += self.step as u64;
        Some(sample)
    }
}

/// Plays sounds and adds them together.
pub struct Mixer {
    sounds: Vec<Sound>,
    voices: [Option<Playing>; VOICES],
    serial: u32,
    /// The volume controls. Changing them is heard from the next [`mix`](Mixer::mix) on.
    pub volumes: Volumes,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    /// A mixer with no sounds loaded and nothing playing.
    pub fn new() -> Self {
        Mixer {
            sounds: Vec::new(),
            voices: [const { None }; VOICES],
            serial: 0,
            volumes: Volumes::FULL,
        }
    }

    /// Stores a sound for playing later.
    pub fn add(&mut self, sound: Sound) -> SoundId {
        self.sounds.push(sound);
        SoundId(self.sounds.len() - 1)
    }

    /// Starts a sound at `volume` (0..=255). If all voices are busy, the one that started
    /// earliest and is not looping gives way; if all are looping, nothing plays.
    pub fn play(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.play_with(
            sound,
            Playback {
                volume,
                ..Playback::default()
            },
        )
    }

    /// Starts a sound that repeats until stopped (an engine, music).
    pub fn play_looped(&mut self, sound: SoundId, volume: u8) -> Option<Voice> {
        self.play_with(
            sound,
            Playback {
                volume,
                looped: true,
                ..Playback::default()
            },
        )
    }

    /// Starts a sound with everything said: its group, its place between the speakers,
    /// its priority, a fade in. See [`Playback`].
    pub fn play_with(&mut self, sound: SoundId, how: Playback) -> Option<Voice> {
        if self
            .sounds
            .get(sound.0)
            .is_none_or(|s| s.samples.is_empty())
        {
            return None;
        }
        let free = self.voices.iter().position(|v| v.is_none());
        // Who gives way: a sound that does not loop and does not matter more than the
        // new one; of those the one that matters least, and of equals the oldest.
        let gives_way = || {
            let one_shots = self.voices.iter().enumerate().filter(|(_, v)| {
                v.as_ref()
                    .is_some_and(|v| !v.looping && v.priority <= how.priority)
            });
            one_shots
                .min_by_key(|(_, v)| v.as_ref().map(|v| (v.priority, v.serial)))
                .map(|(slot, _)| slot)
        };
        let slot = free.or_else(gives_way)?;
        self.serial += 1;
        let mut fade = Fade::NONE;
        fade.rise(how.fade_in);
        self.voices[slot] = Some(Playing {
            sound: sound.0,
            serial: self.serial,
            position: 0,
            step: 65536,
            volume: how.volume,
            looping: how.looped,
            group: how.group,
            pan: how.pan,
            priority: how.priority,
            fade,
        });
        Some(Voice {
            slot,
            serial: self.serial,
        })
    }

    fn voice(&mut self, voice: Voice) -> Option<&mut Playing> {
        self.voices[voice.slot]
            .as_mut()
            .filter(|v| v.serial == voice.serial)
    }

    /// True while that playback has not ended or been stopped.
    pub fn is_playing(&mut self, voice: Voice) -> bool {
        self.voice(voice).is_some()
    }

    /// How many voices are busy.
    pub fn playing(&self) -> usize {
        self.voices.iter().flatten().count()
    }

    /// Loudness of a playing sound, 0..=255. Nothing happens if it has ended.
    pub fn set_volume(&mut self, voice: Voice, volume: u8) {
        if let Some(v) = self.voice(voice) {
            v.volume = volume;
        }
    }

    /// Moves a playing sound between the speakers: −127 left, 0 the middle, 127 right.
    pub fn set_pan(&mut self, voice: Voice, pan: i8) {
        if let Some(v) = self.voice(voice) {
            v.pan = pan;
        }
    }

    /// Changes the speed and with it the pitch: 1000 is as recorded, 2000 twice as fast and
    /// an octave higher, 500 half speed. Allowed range 50..=8000.
    pub fn set_pitch(&mut self, voice: Voice, per_mille: u32) {
        if let Some(v) = self.voice(voice) {
            v.step = (per_mille.clamp(50, 8000) as u64 * 65536 / 1000) as u32;
        }
    }

    /// Stops a playing sound at once. Nothing happens if it has ended.
    pub fn stop(&mut self, voice: Voice) {
        if self.voice(voice).is_some() {
            self.voices[voice.slot] = None;
        }
    }

    /// Stops every playing sound at once.
    pub fn stop_all(&mut self) {
        self.voices = [const { None }; VOICES];
    }

    /// Lets a playing sound die away, then stops it: from full it takes `millis`, from
    /// part of the way into a fade in that much less. 0 stops it at once.
    pub fn fade_out(&mut self, voice: Voice, millis: u32) {
        if millis == 0 {
            return self.stop(voice);
        }
        if let Some(v) = self.voice(voice) {
            v.fade.fall(millis);
        }
    }

    /// Makes a playing sound rise from silence to its volume in `millis`. (To start a
    /// sound that way, [`Playback::fade_in`].)
    pub fn fade_in(&mut self, voice: Voice, millis: u32) {
        if let Some(v) = self.voice(voice) {
            v.fade.rise(millis);
        }
    }

    /// True if any playing sound is off the middle: the mix then differs between the
    /// speakers and [`mix_stereo`](Mixer::mix_stereo) is the one to call.
    pub fn stereo(&self) -> bool {
        self.voices.iter().flatten().any(|v| v.pan != 0)
    }

    /// Fills `out` with the next samples of everything that is playing, for one speaker
    /// (panning is ignored). Sounds that are too loud together are limited, not wrapped
    /// around.
    pub fn mix(&mut self, out: &mut [i16]) {
        out.fill(0);
        for slot in &mut self.voices {
            let Some(voice) = slot else { continue };
            let samples = &self.sounds[voice.sound].samples;
            let length = (samples.len() as u64) << 16;
            // The group's control and the master are folded into the voice's own volume
            // here, once per call: nothing more is done per sample for them.
            let volume = self.volumes.apply(voice.group, voice.volume) as i32;
            if voice.fade.none() {
                for sample in out.iter_mut() {
                    if voice.position >= length {
                        if !voice.looping {
                            break;
                        }
                        voice.position %= length;
                    }
                    let value = samples[(voice.position >> 16) as usize] as i32 * volume / 255;
                    *sample =
                        (*sample as i32 + value).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                    voice.position += voice.step as u64;
                }
            } else {
                // Fading: one more multiplication per sample, for this voice only.
                for sample in out.iter_mut() {
                    let Some(value) = voice.next(samples, length) else {
                        break;
                    };
                    add(sample, (value * volume / 255 * voice.fade.next()) >> 16);
                    if voice.fade.ended() {
                        break;
                    }
                }
                voice.fade.settle();
            }
            if (voice.position >= length && !voice.looping) || voice.fade.ended() {
                *slot = None;
            }
        }
    }

    /// Like [`mix`](Mixer::mix), for two speakers: `out` holds pairs of samples, left then
    /// right. A sound in the middle goes to both alike, exactly as `mix` would make it.
    pub fn mix_stereo(&mut self, out: &mut [i16]) {
        out.fill(0);
        for slot in &mut self.voices {
            let Some(voice) = slot else { continue };
            let samples = &self.sounds[voice.sound].samples;
            let length = (samples.len() as u64) << 16;
            let volume = self.volumes.apply(voice.group, voice.volume) as i32;
            let (left, right) = speakers(volume, voice.pan);
            let (pairs, _) = out.as_chunks_mut::<2>();
            if !voice.fade.none() {
                for pair in pairs {
                    let Some(value) = voice.next(samples, length) else {
                        break;
                    };
                    let gain = voice.fade.next();
                    add(&mut pair[0], (value * left / 255 * gain) >> 16);
                    add(&mut pair[1], (value * right / 255 * gain) >> 16);
                    if voice.fade.ended() {
                        break;
                    }
                }
                voice.fade.settle();
            } else if voice.pan == 0 {
                // In the middle: worked out once, added twice.
                for pair in pairs {
                    let Some(value) = voice.next(samples, length) else {
                        break;
                    };
                    let value = value * volume / 255;
                    add(&mut pair[0], value);
                    add(&mut pair[1], value);
                }
            } else {
                for pair in pairs {
                    let Some(value) = voice.next(samples, length) else {
                        break;
                    };
                    add(&mut pair[0], value * left / 255);
                    add(&mut pair[1], value * right / 255);
                }
            }
            if (voice.position >= length && !voice.looping) || voice.fade.ended() {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn steady(value: i16, count: usize) -> Sound {
        Sound {
            samples: vec![value; count],
        }
    }

    #[test]
    fn sounds_add_up_and_end() {
        let mut mixer = Mixer::new();
        let (a, b) = (mixer.add(steady(1000, 4)), mixer.add(steady(300, 2)));
        let first = mixer.play(a, 255).unwrap();
        mixer.play(b, 255);
        let mut out = [0i16; 6];
        mixer.mix(&mut out);
        assert_eq!(out, [1300, 1300, 1000, 1000, 0, 0]);
        assert!(!mixer.is_playing(first));
    }

    #[test]
    fn volume_scales_and_loud_sounds_are_limited() {
        let mut mixer = Mixer::new();
        let loud = mixer.add(steady(30_000, 2));
        mixer.play(loud, 255);
        mixer.play(loud, 255);
        let mut out = [0i16; 2];
        mixer.mix(&mut out);
        assert_eq!(out, [32_767, 32_767]);
        mixer.play(loud, 51); // one fifth
        mixer.mix(&mut out);
        assert_eq!(out, [6000, 6000]);
    }

    #[test]
    fn looping_and_pitch() {
        let mut mixer = Mixer::new();
        let ramp = mixer.add(Sound {
            samples: vec![0, 10, 20, 30],
        });
        let voice = mixer.play_looped(ramp, 255).unwrap();
        let mut out = [0i16; 6];
        mixer.mix(&mut out);
        assert_eq!(out, [0, 10, 20, 30, 0, 10]);
        mixer.set_pitch(voice, 2000); // twice as fast: every second sample
        mixer.mix(&mut out);
        assert_eq!(out, [20, 0, 20, 0, 20, 0]);
        mixer.stop(voice);
        mixer.mix(&mut out);
        assert_eq!(out, [0; 6]);
    }

    #[test]
    fn a_new_sound_replaces_the_oldest_when_all_voices_are_busy() {
        let mut mixer = Mixer::new();
        let long = mixer.add(steady(1, 1000));
        let first = mixer.play(long, 255).unwrap();
        for _ in 1..VOICES {
            mixer.play(long, 255);
        }
        let newest = mixer.play(long, 255).unwrap();
        assert!(!mixer.is_playing(first));
        assert!(mixer.is_playing(newest));
    }

    /// A game that uses none of the newer features (groups, fades, panning) must hear
    /// exactly what it heard before they existed. This script was run against the mixer
    /// as it was before them, and the sum below is what it produced then.
    #[test]
    fn a_game_without_the_new_features_sounds_exactly_as_before() {
        assert_eq!(old_script(false), 7_730_641_035_563_133_341);
        // Mixed for two speakers, each speaker gets those same samples.
        assert_eq!(old_script(true), 7_730_641_035_563_133_341);
    }

    /// Plays a fixed script through the calls that have always existed and sums up every
    /// sample that comes out (FNV-1a over the bytes).
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn old_script(stereo: bool) -> u64 {
        let mut mixer = Mixer::new();
        let tone = mixer.add(Sound::tone(440, 300, 200));
        let high = mixer.add(Sound::tone(1320, 90, 160));
        let noise = mixer.add(Sound::noise(100, 180));
        let hum = mixer.add(Sound::tone(110, 1000, 120));
        let mut sum = 0xcbf2_9ce4_8422_2325u64;
        let mut out = vec![0i16; 480];
        let mut pairs = vec![0i16; 960];
        let mut looped = None;
        for frame in 0..120u32 {
            match frame {
                0 => {
                    mixer.play(tone, 255);
                }
                3 => looped = mixer.play_looped(hum, 90),
                5 => {
                    mixer.play(noise, 220);
                    mixer.play(high, 51);
                }
                20..=40 => {
                    let voice = looped.unwrap();
                    mixer.set_pitch(voice, 1000 + (frame - 20) * 50);
                    mixer.set_volume(voice, (90 + frame) as u8);
                    assert!(mixer.is_playing(voice));
                }
                // More sounds than voices: the oldest give way.
                50 => {
                    for _ in 0..VOICES + 3 {
                        mixer.play(tone, 77);
                    }
                    mixer.play(noise, 255);
                }
                // Loud enough together to be limited.
                60 => {
                    for _ in 0..6 {
                        mixer.play(noise, 255);
                    }
                }
                80 => mixer.stop(looped.unwrap()),
                90 => {
                    let voice = mixer.play(high, 200).unwrap();
                    mixer.set_pitch(voice, 437);
                }
                100 => {
                    mixer.play_looped(noise, 140);
                }
                110 => mixer.stop_all(),
                _ => {}
            }
            // A PAL frame and an NTSC frame in turn.
            let count = if frame % 2 == 0 { 480 } else { 400 };
            if stereo {
                mixer.mix_stereo(&mut pairs[..count * 2]);
                for (sample, pair) in out.iter_mut().zip(pairs.chunks_exact(2)) {
                    assert_eq!(pair[0], pair[1]);
                    *sample = pair[0];
                }
            } else {
                mixer.mix(&mut out[..count]);
            }
            for sample in &out[..count] {
                for byte in sample.to_le_bytes() {
                    sum = (sum ^ byte as u64).wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        sum
    }

    #[test]
    fn group_and_master_volumes_scale_their_sounds() {
        let mut mixer = Mixer::new();
        let sound = mixer.add(steady(1000, 100));
        let speech = Playback {
            group: Group::Voice,
            ..Playback::default()
        };
        mixer.play(sound, 255); // an effect
        mixer.play_with(sound, speech);
        let mut out = [0i16; 2];
        mixer.mix(&mut out);
        assert_eq!(out, [2000, 2000]);
        // Effects to a fifth: the effect is 200, the speech still 1000.
        mixer.volumes.effects = 51;
        mixer.mix(&mut out);
        assert_eq!(out, [1200, 1200]);
        // The master at 102 of 255 (two fifths): 20 of 255 and 102 of 255.
        mixer.volumes.master = 102;
        mixer.mix(&mut out);
        assert_eq!(out, [78 + 400; 2]);
        mixer.volumes.set(Group::Voice, 0);
        mixer.mix(&mut out);
        assert_eq!(out, [78; 2]);
        mixer.volumes = Volumes::FULL;
        mixer.mix(&mut out);
        assert_eq!(out, [2000, 2000]);
        // At full a volume passes through untouched, whatever it is.
        assert!((0..=255).all(|v| Volumes::FULL.apply(Group::Music, v) == v));
        assert_eq!(mixer.volumes.of(Group::Music), 255);
    }

    #[test]
    fn a_fade_out_reaches_exactly_zero_and_frees_the_voice() {
        let mut mixer = Mixer::new();
        let sound = mixer.add(steady(10_000, 16));
        let voice = mixer.play_looped(sound, 255).unwrap();
        let mut out = [0i16; 300];
        mixer.mix(&mut out[..10]);
        assert_eq!(out[..10], [10_000; 10]);
        mixer.fade_out(voice, 10); // 240 samples
        mixer.mix(&mut out[..100]);
        assert_eq!(out[0], 10_000);
        assert!(out[..100].windows(2).all(|pair| pair[1] <= pair[0]));
        assert!(out[99] > 5000 && out[99] < 6500);
        assert!(mixer.is_playing(voice));
        mixer.mix(&mut out);
        assert!(out[..142].windows(2).all(|pair| pair[1] <= pair[0]));
        assert!(out[139] > 0 && out[139] < 100);
        assert_eq!(out[142..], [0; 158]);
        assert!(!mixer.is_playing(voice));
        assert_eq!(mixer.playing(), 0);
        // In no time at all: stopped.
        let voice = mixer.play_looped(sound, 255).unwrap();
        mixer.fade_out(voice, 0);
        assert!(!mixer.is_playing(voice));
    }

    #[test]
    fn a_fade_in_rises_from_silence_to_exactly_full() {
        let mut mixer = Mixer::new();
        let sound = mixer.add(steady(10_000, 16));
        let fading = Playback {
            volume: 128,
            looped: true,
            fade_in: 5, // 120 samples
            ..Playback::default()
        };
        let voice = mixer.play_with(sound, fading).unwrap();
        let (mut out, full) = ([0i16; 200], 5019); // 10,000 × 128 / 255
        mixer.mix(&mut out);
        assert_eq!(out[0], 0);
        assert!(out[..125].windows(2).all(|pair| pair[1] >= pair[0]));
        assert!(out[60] > full / 2 - 100 && out[60] < full / 2 + 100);
        assert_eq!(out[125..], [full; 75]);
        // Once arrived it is an ordinary voice again; fading out mid-way works in stereo too.
        mixer.fade_in(voice, 5);
        mixer.fade_out(voice, 5);
        mixer.mix_stereo(&mut out);
        assert_eq!(out, [0; 200]);
        assert!(!mixer.is_playing(voice));
    }

    #[test]
    fn panning_takes_from_the_far_speaker_only() {
        assert_eq!(speakers(255, 0), (255, 255));
        assert_eq!(speakers(255, 127), (0, 255));
        assert_eq!(speakers(255, -127), (255, 0));
        assert_eq!(speakers(255, -128), (255, 0));
        assert_eq!(speakers(254, 64), (126, 254));
        let mut mixer = Mixer::new();
        let sound = mixer.add(steady(1000, 100));
        let voice = mixer.play_looped(sound, 255).unwrap();
        assert!(!mixer.stereo());
        let mut out = [0i16; 4];
        mixer.mix_stereo(&mut out);
        assert_eq!(out, [1000; 4]);
        mixer.set_pan(voice, 127);
        assert!(mixer.stereo());
        mixer.mix_stereo(&mut out);
        assert_eq!(out, [0, 1000, 0, 1000]);
        mixer.set_pan(voice, -64);
        mixer.mix_stereo(&mut out);
        // 63 of 127 of the way down: a volume of 126, so 1000 × 126 / 255.
        assert_eq!(out, [1000, 494, 1000, 494]);
        // A fading voice is panned by the same law.
        mixer.set_pan(voice, -127);
        mixer.fade_out(voice, 1000);
        mixer.mix_stereo(&mut out);
        assert!(out[0] > 990 && out[1] == 0 && out[2] > 990 && out[3] == 0);
    }

    #[test]
    fn a_sound_that_matters_more_is_not_replaced_by_one_that_matters_less() {
        let mut mixer = Mixer::new();
        let long = mixer.add(steady(1, 1000));
        let important = Playback {
            priority: 5,
            ..Playback::default()
        };
        let speech = mixer.play_with(long, important).unwrap();
        let first = mixer.play(long, 255).unwrap();
        for _ in 2..VOICES {
            mixer.play(long, 255);
        }
        // The oldest ordinary sound gives way, not the older speech.
        assert!(mixer.play(long, 255).is_some());
        assert!(mixer.is_playing(speech) && !mixer.is_playing(first));
        // With every voice important, an ordinary sound finds no place; an equal does.
        mixer.stop_all();
        let voices: Vec<Voice> = (0..VOICES)
            .map(|_| mixer.play_with(long, important).unwrap())
            .collect();
        assert_eq!(mixer.play(long, 255), None);
        assert!(mixer.play_with(long, important).is_some());
        assert!(!mixer.is_playing(voices[0]) && mixer.is_playing(voices[1]));
    }
}
