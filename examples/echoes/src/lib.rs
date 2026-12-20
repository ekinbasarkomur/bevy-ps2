//! Sound with controls: volume groups set from a menu, sounds and music that fade, a
//! crossfade between two tunes, and a sound that circles the listener.
//!
//! - **Volume groups.** Every sound belongs to a [`Group`] (effects unless told
//!   otherwise; the music stream is in `Group::Music`), and [`Volumes`] holds one control
//!   per group and a master. The menu here changes them with [`Audio::set_volumes`]: four
//!   plain numbers, which is also all a save has to store.
//! - **Fades.** The hum starts with a fade in ([`Playback::fade_in`]) and ends with
//!   [`Audio::fade_out`], which frees its voice once it is silent. The two tunes
//!   (`assets/day.wav` and `night.wav`, written by `make-tunes.py`) change places with
//!   [`Audio::crossfade_music`]: one fades out while the other fades in.
//! - **A sound in the world.** The small square carries a [`SoundEmitter`]. It circles
//!   the listener in the middle of the screen, and is heard from the side it is on: the
//!   two bars are the levels of the left and the right speaker ([`Audio::levels`]).
//!
//! D-pad up/down: pick a volume control. Left/right: change it. ✕: the other tune.
//! □: the hum on and off. (Keyboard, on the web and in the PC's window: arrows, Space,
//! C; on the web, sound starts after the first key press.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and a script goes through all of it, while the automatic checks listen to
//! the mix. In the PC's window and on the web page the buttons are the player's from
//! the start, with the music on and the sound circling as the script leaves them; F1 (or
//! "Play by itself" on the page) starts it again with the script.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Audio, ClearColor, Color, FrameStats, Group, MusicError, Playback, Ps2Plugin, Quad, Sound,
    SoundEmitter, SoundId, SoundListener, Text, Voice, Volumes,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const TUNES: [&str; 2] = ["day.wav", "night.wav"];
/// The menu's lines, top to bottom.
const LINES: [&str; 4] = ["MASTER", "MUSIC", "EFFECTS", "VOICE"];
/// How far one press of left or right moves a volume control.
const STEP: i32 = 32;
/// How far from the listener the emitter circles, and how far its sound carries.
const RADIUS: f32 = 150.0;
const RANGE: f32 = 300.0;
/// Frames one trip round the listener takes.
const ROUND: f32 = 80.0;
/// How long a level bar is at full loudness, in pixels.
const METER: f32 = 200.0;
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 330;

#[derive(Resource)]
struct Sounds {
    hum: SoundId,
    buzz: SoundId,
    ping: SoundId,
}

/// What is on, and what has to be remembered to change it later.
#[derive(Resource, Default)]
struct Desk {
    /// The menu line the cursor is on.
    line: usize,
    /// Which of [`TUNES`] is playing, if any.
    tune: Option<usize>,
    hum: Option<Voice>,
    /// The entity that circles the listener, and the one that pings once.
    circling: Option<Entity>,
    pinging: Option<Entity>,
    /// What starting each tune answered.
    started: [Option<Result<(), MusicError>>; 2],
}

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// Down the menu (1) or up (−1); a control up (1) or down (−1).
    line: i32,
    change: i32,
    swap_tune: bool,
    toggle_hum: bool,
    // Only the script asks for these.
    fade_music: bool,
    spawn_circling: bool,
    despawn_circling: bool,
    /// Sends the circling sound far away, or brings it back.
    away: Option<bool>,
    ping: bool,
}

/// Goes round the listener, a step a frame.
#[derive(Component, Default)]
struct Circling {
    angle: f32,
    away: bool,
}

#[derive(Component)]
struct Line(usize);

/// A level bar: 0 is the left speaker's, 1 the right's.
#[derive(Component)]
struct Meter(usize);

fn main() {
    println!("echoes");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(16, 28, 34)))
        .init_resource::<Desk>()
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, desk, circle, show).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut audio: ResMut<Audio>) {
    commands.insert_resource(Sounds {
        hum: audio.add(Sound::tone(220, 1000, 160)),
        buzz: audio.add(Sound::tone(330, 1000, 160)),
        ping: audio.add(Sound::tone(880, 100, 200)),
    });
    commands.spawn((
        Text::new("ECHOES", 4, Color(240, 250, 250)),
        Transform::from_xyz(0.0, 215.0, 0.0),
    ));
    for (index, _) in LINES.iter().enumerate() {
        commands.spawn((
            Line(index),
            Text::new("", 1, Color(150, 180, 190)),
            Transform::from_xyz(-200.0, 180.0 - 14.0 * index as f32, 0.0),
        ));
    }
    // The listener, in the middle. (Without one the first 3D camera listens, and in a
    // game without either, as here, the middle of the screen: this marks it anyway.)
    commands.spawn((
        SoundListener,
        Quad {
            size: Vec2::splat(18.0),
            color: Color(240, 250, 250),
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    // The level bars: left speaker's on the left, right speaker's on the right.
    for (side, x) in [(0, -METER / 2.0 - 10.0), (1, METER / 2.0 + 10.0)] {
        commands.spawn((
            Quad {
                size: Vec2::new(METER + 6.0, 16.0),
                color: Color(30, 50, 60),
            },
            Transform::from_xyz(x, -200.0, 0.0),
        ));
        commands.spawn((
            Meter(side),
            Quad {
                size: Vec2::new(0.0, 10.0),
                color: Color(120, 230, 160),
            },
            Transform::from_xyz(x, -200.0, 1.0),
        ));
    }
    commands.spawn((
        Text::new(
            "UP/DOWN: PICK   LEFT/RIGHT: CHANGE   X: OTHER TUNE   []: HUM",
            1,
            Color(150, 180, 190),
        ),
        Transform::from_xyz(0.0, -225.0, 0.0),
    ));
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
fn control(stats: Res<FrameStats>, gamepads: Query<&Gamepad>, mut intent: ResMut<Intent>) {
    *intent = Intent::default();
    let frame = stats.frame;
    if frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script. Music: a tune fades in, the menu halves it and restores it, the
        // other tune is crossfaded in, then the music fades out.
        match frame {
            2 | 70 => intent.swap_tune = true,
            45 => intent.line = 1, // to MUSIC
            46..=49 => intent.change = -1,
            62..=65 => intent.change = 1,
            112 => intent.fade_music = true,
            // The hum: fades in, is muted and restored from the menu, fades out.
            132 | 175 => intent.toggle_hum = true,
            150 => intent.line = 1, // to EFFECTS
            151..=158 => intent.change = -1,
            164..=171 => intent.change = 1,
            // A sound goes once round the listener, then far away and back, and is removed.
            210 => intent.spawn_circling = true,
            295 => intent.away = Some(true),
            300 => intent.away = Some(false),
            305 => intent.despawn_circling = true,
            // A single ping, to the left.
            312 => intent.ping = true,
            _ => {}
        }
        // From here on the buttons are the player's: music on, the sound circling.
        if frame == CHECK_FRAME {
            (intent.swap_tune, intent.spawn_circling) = (true, true);
        }
        return;
    }
    if frame == 2 && !bevy_ps2::self_play() {
        // Where a person plays: at once what the script leaves on for the player.
        (intent.swap_tune, intent.spawn_circling) = (true, true);
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let pressed = |button| gamepad.just_pressed(button) as i32;
    *intent = Intent {
        line: pressed(GamepadButton::DPadDown) - pressed(GamepadButton::DPadUp),
        change: pressed(GamepadButton::DPadRight) - pressed(GamepadButton::DPadLeft),
        swap_tune: gamepad.just_pressed(GamepadButton::South),
        toggle_hum: gamepad.just_pressed(GamepadButton::West),
        ..Intent::default()
    };
}

/// Acts on the intent.
fn desk(
    mut commands: Commands,
    intent: Res<Intent>,
    sounds: Res<Sounds>,
    mut audio: ResMut<Audio>,
    mut desk: ResMut<Desk>,
    mut circling: Query<&mut Circling>,
) {
    // The menu: four volume controls. `Volumes` is four numbers, 0 to 255.
    desk.line = (desk.line as i32 + intent.line).clamp(0, LINES.len() as i32 - 1) as usize;
    if intent.change != 0 {
        let mut volumes = audio.volumes();
        let control = match desk.line {
            0 => &mut volumes.master,
            1 => &mut volumes.music,
            2 => &mut volumes.effects,
            _ => &mut volumes.voice,
        };
        *control = (*control as i32 + intent.change * STEP).clamp(0, 255) as u8;
        audio.set_volumes(volumes);
    }
    // The other tune fades in over 0.4 s while the one playing fades out.
    if intent.swap_tune {
        let next = desk.tune.map_or(0, |tune| 1 - tune);
        let started = audio.crossfade_music(TUNES[next], true, 400);
        if started.is_ok() {
            desk.tune = Some(next);
        }
        desk.started[next] = Some(started);
    }
    if intent.fade_music {
        audio.fade_out_music(200);
        desk.tune = None;
    }
    // The hum: a looped sound that rises over 0.1 s and dies away over 0.3 s.
    if intent.toggle_hum {
        match desk.hum.take().filter(|hum| audio.is_playing(*hum)) {
            Some(hum) => audio.fade_out(hum, 300),
            None => {
                let rising = Playback {
                    volume: 200,
                    looped: true,
                    fade_in: 100,
                    ..Playback::default()
                };
                desk.hum = audio.play_with(sounds.hum, rising);
            }
        }
    }
    // The sound that circles: an entity with an emitter. The engine does the rest.
    if intent.spawn_circling {
        let entity = commands.spawn((
            Circling::default(),
            SoundEmitter::looped(sounds.buzz, RANGE),
            Quad {
                size: Vec2::splat(12.0),
                color: Color(255, 200, 90),
            },
            Transform::from_xyz(RADIUS, 0.0, 1.0),
        ));
        desk.circling = Some(entity.id());
    }
    if let Some(away) = intent.away {
        for mut circling in &mut circling {
            circling.away = away;
        }
    }
    if intent.despawn_circling
        && let Some(entity) = desk.circling.take()
    {
        commands.entity(entity).despawn();
    }
    if intent.ping {
        // Played once, in the voice group, from the listener's left.
        let once = SoundEmitter::new(sounds.ping, RANGE).with_group(Group::Voice);
        let entity = commands.spawn((once, Transform::from_xyz(-RADIUS, 0.0, 0.0)));
        desk.pinging = Some(entity.id());
    }
}

/// Moves the circling sound: anticlockwise from the listener's right, a step a frame.
fn circle(mut circling: Query<(&mut Circling, &mut Transform)>) {
    for (mut circling, mut at) in &mut circling {
        if circling.away {
            at.translation.x = 1000.0;
            continue;
        }
        circling.angle += core::f32::consts::TAU / ROUND;
        let (sin, cos) = bevy_math::ops::sin_cos(circling.angle);
        (at.translation.x, at.translation.y) = (RADIUS * cos, RADIUS * sin);
    }
}

/// The menu's lines and the two level bars.
fn show(
    audio: Res<Audio>,
    desk: Res<Desk>,
    mut lines: Query<(&Line, &mut Text)>,
    mut meters: Query<(&Meter, &mut Quad, &mut Transform)>,
) {
    let volumes = audio.volumes();
    let values = [
        volumes.master,
        volumes.music,
        volumes.effects,
        volumes.voice,
    ];
    for (line, mut text) in &mut lines {
        let marker = if desk.line == line.0 { '>' } else { ' ' };
        let shown = format!("{marker} {:<8}{:>4}", LINES[line.0], values[line.0]);
        if text.text != shown {
            text.text = shown;
        }
    }
    let (left, right) = audio.levels();
    for (meter, mut bar, mut at) in &mut meters {
        // Each bar grows outwards from the middle of the screen.
        let (level, outwards) = if meter.0 == 0 {
            (left, -1.0)
        } else {
            (right, 1.0)
        };
        let width = METER * level as f32 / 32767.0;
        bar.size.x = width;
        at.translation.x = outwards * (10.0 + width / 2.0);
    }
}

/// What the checks heard, and saw, in each part of the script.
#[derive(Default)]
struct Heard {
    /// Loudest samples: the first tune just after it began, at full, with the music
    /// control at half; the least while the tunes changed places; the second tune; after
    /// the music faded out.
    day_rising: i16,
    day: i16,
    day_halved: i16,
    crossing_least: i16,
    was_crossing: bool,
    night: i16,
    night_seconds: Option<f32>,
    crossing_over: bool,
    after_music: i16,
    music_gone: bool,
    /// The hum: rising, at full, with effects at zero, dying away, afterwards.
    hum_rising: i16,
    hum: i16,
    hum_muted: i16,
    muted_volumes: Option<Volumes>,
    hum_was_playing_muted: bool,
    hum_fading: i16,
    after_hum: i16,
    hum_freed: bool,
    /// The circling sound's (left, right) levels when it was to the right, above right,
    /// straight ahead, and to the left.
    right: (i16, i16),
    diagonal: (i16, i16),
    ahead: (i16, i16),
    left: (i16, i16),
    gave_back_its_voice: bool,
    took_a_voice_again: bool,
    silent_once_removed: bool,
    ping: (i16, i16),
    ping_finished: bool,
}

/// Listens every frame; reports once, at the start of frame `CHECK_FRAME`. What it hears
/// at the start of a frame is the mix of the frame before.
fn checks(
    stats: Res<FrameStats>,
    mut audio: ResMut<Audio>,
    desk: Option<Res<Desk>>,
    emitters: Query<(&SoundEmitter, &Transform, Option<&Circling>)>,
    mut heard: Local<Heard>,
) {
    let Some(desk) = desk else { return };
    if !bevy_ps2::self_play() {
        return;
    }
    let (peak, levels) = (audio.peak(), audio.levels());
    let hum_playing = desk.hum.is_some_and(|hum| audio.is_playing(hum));
    match stats.frame {
        4 => heard.day_rising = peak,
        30..=40 => heard.day = heard.day.max(peak),
        52..=60 => heard.day_halved = heard.day_halved.max(peak),
        72 => {
            heard.was_crossing = audio.music_fading();
            heard.crossing_least = peak;
        }
        73..=78 => heard.crossing_least = heard.crossing_least.min(peak),
        100 => {
            heard.crossing_over = !audio.music_fading();
            heard.night_seconds = audio.music_seconds();
        }
        101..=110 => heard.night = heard.night.max(peak),
        126..=129 => heard.after_music = heard.after_music.max(peak),
        130 => heard.music_gone = audio.music_seconds().is_none() && !audio.music_fading(),
        134 => heard.hum_rising = peak,
        142..=146 => heard.hum = heard.hum.max(peak),
        161..=162 => heard.hum_muted = heard.hum_muted.max(peak),
        163 => {
            heard.muted_volumes = Some(audio.volumes());
            heard.hum_was_playing_muted = hum_playing;
        }
        178 => heard.hum_fading = peak,
        200 => heard.hum_freed = !hum_playing && audio.playing() == 0,
        201..=205 => heard.after_hum = heard.after_hum.max(peak),
        298 => heard.gave_back_its_voice = audio.playing() == 0,
        303 => heard.took_a_voice_again = audio.playing() == 1,
        310 => heard.silent_once_removed = audio.playing() == 0 && peak == 0,
        314 => heard.ping = levels,
        _ => {}
    }
    for (emitter, at, circling) in &emitters {
        let (x, y) = (at.translation.x, at.translation.y);
        match circling {
            // Where the circling sound was when the last frame was mixed.
            Some(circling) if !circling.away && emitter.voice().is_some() => {
                if x > RADIUS - 1.0 {
                    heard.right = levels;
                } else if x < 1.0 - RADIUS {
                    heard.left = levels;
                } else if x.abs() < 0.5 && y > 0.0 {
                    heard.ahead = levels;
                } else if (x - RADIUS * 0.707).abs() < 2.0 && y > 0.0 {
                    heard.diagonal = levels;
                }
            }
            Some(_) => {}
            None => heard.ping_finished = emitter.finished(),
        }
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let h = &*heard;
    println!(
        "music: rising {}, day {}, halved {}, crossing {}, night {} at {:?} s, after {}",
        h.day_rising,
        h.day,
        h.day_halved,
        h.crossing_least,
        h.night,
        h.night_seconds,
        h.after_music
    );
    println!(
        "hum: rising {}, full {}, muted {}, fading {}, after {}",
        h.hum_rising, h.hum, h.hum_muted, h.hum_fading, h.after_hum
    );
    println!(
        "circling (left, right): to the right {:?}, above right {:?}, ahead {:?}, to the left {:?}; ping {:?}; work {} us",
        h.right, h.diagonal, h.ahead, h.left, h.ping, stats.work_micros
    );
    let mut t = Checks::new();
    let about = |value: i16, wanted: i32| (value as i32 - wanted).abs() <= wanted / 10;
    t.check("the sound output opened", audio.available());
    t.check(
        "both tunes start",
        desk.started == [Some(Ok(())), Some(Ok(()))],
    );
    // The tunes are steady: day 12,000 and night 6,000 at their loudest.
    t.check(
        "music fades in",
        h.day_rising > 0 && h.day_rising < 8000 && about(h.day, 12_000),
    );
    t.check(
        "the music control at half halves the music",
        about(h.day_halved, 12_000 * 127 / 255),
    );
    t.check(
        "a crossfade plays both tunes and is never silent",
        h.was_crossing && h.crossing_least > 4000,
    );
    // 30 frames after it began: 0.6 s at 50 Hz, 0.5 s at 60 Hz.
    t.check(
        "after the crossfade only the new tune plays",
        h.crossing_over
            && about(h.night, 6000)
            && h.night_seconds.is_some_and(|s| s > 0.3 && s < 0.8),
    );
    t.check(
        "music fades out to silence and is gone",
        h.after_music == 0 && h.music_gone,
    );
    // The hum is a tone of 20,559 played at 200 of 255.
    t.check(
        "a sound fades in",
        h.hum_rising > 0 && h.hum_rising < 12_000 && about(h.hum, 16_125),
    );
    let muted = Volumes {
        effects: 0,
        ..Volumes::FULL
    };
    t.check(
        "the effects control at zero silences it while it plays on",
        h.hum_muted == 0 && h.hum_was_playing_muted && h.muted_volumes == Some(muted),
    );
    t.check(
        "the controls are back at full",
        audio.volumes() == Volumes::FULL,
    );
    t.check(
        "a looped sound fades out and frees its voice",
        h.hum_fading > 0 && h.hum_fading < h.hum && h.after_hum == 0 && h.hum_freed,
    );
    // Half the range away, the sound is at half volume: 20,559 × 127 / 255.
    t.check(
        "a sound to the right is in the right speaker only",
        h.right.0 == 0 && about(h.right.1, 10_239),
    );
    t.check(
        "a sound to the left is in the left speaker only",
        about(h.left.0, 10_239) && h.left.1 == 0,
    );
    t.check(
        "a sound straight ahead is in both alike",
        h.ahead.0 == h.ahead.1 && about(h.ahead.0, 10_239),
    );
    t.check(
        "in between, the far speaker is quieter",
        h.diagonal.0 > 1000 && h.diagonal.0 < h.diagonal.1 && about(h.diagonal.1, 10_239),
    );
    t.check(
        "out of range a looped emitter gives its voice back, and takes one again",
        h.gave_back_its_voice && h.took_a_voice_again,
    );
    t.check(
        "despawning the entity stops its sound",
        h.silent_once_removed,
    );
    t.check(
        "an emitter that is not looped plays once",
        h.ping.0 > 1000 && h.ping.1 == 0 && h.ping_finished,
    );
    t.report(); // the test runner stops here; the buttons are yours from now on
}
