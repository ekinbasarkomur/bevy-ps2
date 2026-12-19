//! A sound playground: single sounds, a tune sequenced in code, and music from a file.
//!
//! Three ways to make noise with [`Audio`], side by side:
//!
//! - **Sounds made in code.** [`Sound::tone`] and [`Sound::noise`] build a short
//!   recording from a frequency and a length; [`Audio::play`] starts it on one of the
//!   mixer's eight voices. A looped voice ([`Audio::play_looped`]) keeps going while its
//!   pitch and volume are changed ([`Audio::set_pitch`], [`Audio::set_volume`]): the
//!   "siren" here.
//! - **A tune sequenced in code.** [`Sequencer`] steps through sixteen-step patterns of
//!   notes, eight steps a second, playing a bass note, a melody note and a tick of noise
//!   as it goes. The whole tune is thirty-two numbers; it takes no file and almost no
//!   memory.
//! - **Music from a file.** [`Audio::play_music`] plays `assets/drift.wav` (written by
//!   `make-music.py`) straight from its file, a frame's worth at a time, however long it
//!   is. `.mp3`, `.ogg` and `.flac` files in `assets/` are converted by the build.
//!
//! The bar on screen is the loudest sample of the last frame's mix ([`Audio::peak`]).
//!
//! ✕: the sequenced tune on and off. △: the music file on and off. ○: a thud.
//! □: a chirp. Hold R1: the siren, its pitch on the left stick. D-pad up/down: the music's
//! volume. (Keyboard, on the web and in the PC's window: Space ✕, F △, V ○, C □, hold E
//! for R1 with W and S bending the siren, up and down arrows for the volume; on the web,
//! sound starts after the first key press.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script plays
//! each of the three in turn, while the automatic checks listen to the mix. In the PC's
//! window and on the web page there is no script: the desk is the player's from the
//! first frame. F1 (or "Play by itself" on the page) starts it again with the script.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Audio, ClearColor, Color, FrameStats, MusicError, Ps2Plugin, Quad, Sound, SoundId, Text, Voice,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const MUSIC_FILE: &str = "drift.wav";
/// Seconds one step of the sequencer lasts: eight steps a second.
const STEP: f32 = 0.125;
/// The melody and the bass, one entry a step: a note of [`SCALE`], or `-` for a rest.
const MELODY: &[u8; 16] = b"4-67-6-4-2-46-7-";
const BASS: &[u8; 16] = b"0---0---3---2---";
/// Frequencies of the notes the patterns name with the digits 0 to 7.
const SCALE: [u32; 8] = [196, 220, 262, 294, 330, 392, 440, 523];
/// How wide the level meter is at full loudness, in pixels.
const METER: f32 = 400.0;
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 200;

/// Every sound the example plays, made once at the start.
#[derive(Resource)]
struct Sounds {
    melody: [SoundId; 8],
    bass: [SoundId; 8],
    tick: SoundId,
    thud: SoundId,
    chirp: SoundId,
    siren: SoundId,
}

/// The tune sequenced in code: which step it is on and when the next is due.
#[derive(Resource, Default)]
struct Sequencer {
    playing: bool,
    step: usize,
    /// Seconds until the next step.
    wait: f32,
    /// Steps played since the program started.
    played: u32,
}

/// What is switched on, and the voices that have to be remembered to change them later.
#[derive(Resource, Default)]
struct Desk {
    music: bool,
    music_volume: u8,
    siren: Option<Voice>,
    /// A chirp in flight: its voice and how far its pitch has risen (per mille).
    chirp: Option<(Voice, u32)>,
    /// What starting the music file last answered.
    music_started: Option<Result<(), MusicError>>,
}

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    toggle_tune: bool,
    toggle_music: bool,
    thud: bool,
    chirp: bool,
    siren: bool,
    /// −1 to 1: the siren's pitch.
    bend: f32,
    volume_step: i32,
}

#[derive(Component)]
struct Meter;

#[derive(Component)]
struct Status;

fn main() {
    println!("jukebox");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(26, 18, 40)))
        .init_resource::<Sequencer>()
        .init_resource::<Intent>()
        .insert_resource(Desk {
            music_volume: 200,
            ..Desk::default()
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (control, desk, sequence, show).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut audio: ResMut<Audio>) {
    commands.insert_resource(Sounds {
        // The melody an octave above the scale and short; the bass an octave below and long.
        melody: SCALE.map(|hz| audio.add(Sound::tone(hz * 2, 110, 110))),
        bass: SCALE.map(|hz| audio.add(Sound::tone(hz / 2, 380, 130))),
        tick: audio.add(Sound::noise(25, 90)),
        thud: audio.add(Sound::noise(220, 160)),
        chirp: audio.add(Sound::tone(600, 260, 170)),
        siren: audio.add(Sound::tone(330, 1000, 130)),
    });
    let white = Color(244, 240, 250);
    let soft = Color(170, 160, 200);
    commands.spawn((
        Text::new("JUKEBOX", 4, white),
        Transform::from_xyz(0.0, 150.0, 0.0),
    ));
    commands.spawn((
        Status,
        Text::new("", 2, Color(255, 220, 130)),
        Transform::from_xyz(0.0, 70.0, 0.0),
    ));
    // The level meter: a dark slot with a bright bar in it, drawn over it (higher z).
    commands.spawn((
        Quad {
            size: Vec2::new(METER + 8.0, 28.0),
            color: Color(50, 40, 70),
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    commands.spawn((
        Meter,
        Quad {
            size: Vec2::new(0.0, 20.0),
            color: Color(120, 230, 160),
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
    for (line, y) in [
        (
            "X: TUNE IN CODE   /\\: MUSIC FILE   O: THUD   []: CHIRP",
            -70.0,
        ),
        (
            "HOLD R1: SIREN, STICK BENDS IT   D-PAD UP/DOWN: MUSIC VOLUME",
            -100.0,
        ),
    ] {
        commands.spawn((Text::new(line, 1, soft), Transform::from_xyz(0.0, y, 0.0)));
    }
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
fn control(stats: Res<FrameStats>, gamepads: Query<&Gamepad>, mut intent: ResMut<Intent>) {
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script. Frames 5 to 70: the tune in code. 80 to 110: a thud, a chirp and
        // the siren, bent upwards. 120 on: the music file.
        match stats.frame {
            5 | 70 => intent.toggle_tune = true,
            80 => intent.thud = true,
            85 => intent.chirp = true,
            120 => intent.toggle_music = true,
            _ => {}
        }
        intent.siren = (90..110).contains(&stats.frame);
        intent.bend = (stats.frame as f32 - 90.0) / 20.0;
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    *intent = Intent {
        toggle_tune: gamepad.just_pressed(GamepadButton::South),
        toggle_music: gamepad.just_pressed(GamepadButton::North),
        thud: gamepad.just_pressed(GamepadButton::East),
        chirp: gamepad.just_pressed(GamepadButton::West),
        siren: gamepad.pressed(GamepadButton::RightTrigger),
        bend: gamepad.left_stick().y,
        volume_step: gamepad.just_pressed(GamepadButton::DPadUp) as i32
            - gamepad.just_pressed(GamepadButton::DPadDown) as i32,
    };
}

/// Acts on the intent: single sounds, the siren, and the music file.
fn desk(
    intent: Res<Intent>,
    sounds: Res<Sounds>,
    mut audio: ResMut<Audio>,
    mut desk: ResMut<Desk>,
    mut sequencer: ResMut<Sequencer>,
) {
    if intent.toggle_tune {
        sequencer.playing = !sequencer.playing;
        (sequencer.step, sequencer.wait) = (0, 0.0);
    }
    if intent.thud {
        audio.play(sounds.thud, 220);
    }
    // A chirp: a tone whose pitch climbs for as long as it sounds.
    if intent.chirp {
        desk.chirp = audio.play(sounds.chirp, 255).map(|voice| (voice, 1000));
    }
    if let Some((voice, pitch)) = desk.chirp {
        if audio.is_playing(voice) {
            audio.set_pitch(voice, pitch);
            desk.chirp = Some((voice, pitch + 60));
        } else {
            desk.chirp = None;
        }
    }
    // The siren: a looped voice that exists while R1 is held. Stick up: up to an octave
    // higher (2000 per mille); stick down: down to an octave lower (500).
    match (intent.siren, desk.siren) {
        (true, None) => desk.siren = audio.play_looped(sounds.siren, 200),
        (false, Some(voice)) => {
            audio.stop(voice);
            desk.siren = None;
        }
        _ => {}
    }
    if let Some(voice) = desk.siren {
        let bend = intent.bend.clamp(-1.0, 1.0);
        let pitch = if bend >= 0.0 {
            1000.0 + 1000.0 * bend
        } else {
            1000.0 + 500.0 * bend
        };
        audio.set_pitch(voice, pitch as u32);
    }
    // The music file.
    if intent.toggle_music {
        desk.music = !desk.music;
        if desk.music {
            let started = audio.play_music(MUSIC_FILE, true);
            desk.music = started.is_ok();
            desk.music_started = Some(started);
        } else {
            audio.stop_music();
        }
    }
    if intent.volume_step != 0 {
        desk.music_volume =
            (desk.music_volume as i32 + intent.volume_step * 25).clamp(0, 250) as u8;
    }
    if desk.music {
        audio.set_music_volume(desk.music_volume);
    }
}

/// Plays the tune: when a step is due, its bass note, its melody note, and a tick on
/// every other step.
fn sequence(
    time: Res<Time>,
    sounds: Res<Sounds>,
    mut audio: ResMut<Audio>,
    mut sequencer: ResMut<Sequencer>,
) {
    if !sequencer.playing {
        return;
    }
    sequencer.wait -= time.delta_secs();
    if sequencer.wait > 0.0 {
        return;
    }
    // Not `= STEP`: what the frame overshot by is taken off the next wait, so the tune
    // keeps time on a 50 Hz and a 60 Hz console alike.
    sequencer.wait += STEP;
    let step = sequencer.step;
    let note = |pattern: &[u8; 16]| pattern[step].checked_sub(b'0').filter(|n| *n < 8);
    if let Some(n) = note(BASS) {
        audio.play(sounds.bass[n as usize], 220);
    }
    if let Some(n) = note(MELODY) {
        audio.play(sounds.melody[n as usize], 200);
    }
    if step % 2 == 1 {
        audio.play(sounds.tick, 160);
    }
    sequencer.step = (step + 1) % 16;
    sequencer.played += 1;
}

/// The level meter and the line that says what is on.
fn show(
    audio: Res<Audio>,
    desk: Res<Desk>,
    sequencer: Res<Sequencer>,
    mut meters: Query<(&mut Quad, &mut Transform), With<Meter>>,
    mut status: Query<&mut Text, With<Status>>,
) {
    if let Ok((mut bar, mut at)) = meters.single_mut() {
        // Left end fixed, right end at the level: a quad is placed by its centre.
        let width = METER * audio.peak() as f32 / 32767.0;
        bar.size.x = width;
        at.translation.x = (width - METER) / 2.0;
    }
    if let Ok(mut text) = status.single_mut() {
        let on = |on: bool| if on { "ON" } else { "OFF" };
        let shown = format!(
            "TUNE {}   MUSIC {} ({})",
            on(sequencer.playing),
            on(desk.music),
            desk.music_volume
        );
        if text.text != shown {
            text.text = shown;
        }
    }
}

/// What the checks heard in each part of the script.
#[derive(Default)]
struct Heard {
    /// The loudest sample while the tune in code played, while the single sounds did,
    /// and while the music file did.
    tune: i16,
    singles: i16,
    music: i16,
    siren_was_playing: bool,
    silence_between: i16,
}

/// Listens every frame; reports once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    mut audio: ResMut<Audio>,
    desk: Option<Res<Desk>>,
    sequencer: Res<Sequencer>,
    meters: Query<&Quad, With<Meter>>,
    mut heard: Local<Heard>,
) {
    let Some(desk) = desk else { return };
    let peak = audio.peak();
    match stats.frame {
        6..=70 => heard.tune = heard.tune.max(peak),
        81..=110 => heard.singles = heard.singles.max(peak),
        // The tune's last notes and the siren have died away; the music has not begun.
        117..=119 => heard.silence_between = heard.silence_between.max(peak),
        122..=200 => heard.music = heard.music.max(peak),
        _ => {}
    }
    if stats.frame == 100 {
        heard.siren_was_playing = desk.siren.is_some_and(|voice| audio.is_playing(voice));
    }
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let seconds = audio.music_seconds();
    println!(
        "loudest: tune {}, single sounds {}, between {}, music {}; {} steps; music at {:?} s; work {} us",
        heard.tune,
        heard.singles,
        heard.silence_between,
        heard.music,
        sequencer.played,
        seconds,
        stats.work_micros
    );
    t.check("the sound output opened", audio.available());
    // 65 frames of tune at eight steps a second: 11 steps at 50 Hz, 9 at 60 Hz.
    t.check(
        "the sequencer steps eight times a second",
        (8..=12).contains(&sequencer.played) && !sequencer.playing,
    );
    t.check("the tune in code is heard", heard.tune > 2000);
    t.check("the single sounds are heard", heard.singles > 2000);
    t.check(
        "a looped voice plays until it is stopped",
        heard.siren_was_playing && desk.siren.is_none(),
    );
    t.check(
        "with everything stopped the mix is silent",
        heard.silence_between == 0,
    );
    t.check("the music file starts", desk.music_started == Some(Ok(())));
    t.check("the music is heard", heard.music > 2000);
    // 80 frames after it began: 1.6 s at 50 Hz, 1.3 s at 60 Hz.
    t.check(
        "the music moves on",
        seconds.is_some_and(|s| s > 1.0 && s < 2.0),
    );
    // The bar was sized from the mix of the frame before the last, so compare loosely:
    // music is playing, so it has some length, and it never leaves its slot.
    t.check(
        "the meter shows the level",
        meters
            .single()
            .is_ok_and(|bar| bar.size.x > 4.0 && bar.size.x <= METER),
    );
    // A file that is not there is an answer, not a crash, and the music that is
    // playing carries on.
    t.check(
        "a missing music file is reported",
        audio.play_music("nothing.wav", true) == Err(MusicError::File)
            && audio.music_seconds().is_some(),
    );
    t.report(); // the test runner stops here; the buttons are yours from now on
}
