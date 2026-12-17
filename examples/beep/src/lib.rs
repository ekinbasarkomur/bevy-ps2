//! Sound: a steady test tone, then notes and noises on the controller's buttons.
//!
//! The first three seconds play a 1000 Hz tone so that a recording of the console's audio
//! output can be checked automatically. After that: ✕ ○ □ △ play four notes, the d-pad
//! plays a thud, and a quiet hum (a looped tone) follows the left stick's pitch.
#![no_std]
extern crate alloc;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_ps2::{Audio, ClearColor, Color, FrameStats, Ps2Plugin, Sound, SoundId, Text, Voice};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// Frames the test tone lasts (3 seconds on a PAL console).
const TONE_FRAMES: u32 = 150;

#[derive(Resource)]
struct Sounds {
    notes: [SoundId; 4],
    thud: SoundId,
    hum: Option<Voice>,
    hum_sound: SoundId,
    test_tone: Option<Voice>,
}

fn main() {
    println!("beep");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(18, 22, 40)))
        .add_systems(Startup, setup)
        .add_systems(Update, (report, play))
        .run();
}

fn setup(mut commands: Commands, mut audio: ResMut<Audio>) {
    // Four notes of a major chord and the octave: 440, 554, 659, 880 Hz.
    let notes = [440, 554, 659, 880].map(|hz| audio.add(Sound::tone(hz, 250, 200)));
    let thud = audio.add(Sound::noise(180, 220));
    let hum_sound = audio.add(Sound::tone(110, 1000, 120));
    let tone = audio.add(Sound::tone(1000, 3000, 200));
    let test_tone = audio.play(tone, 255);
    commands.insert_resource(Sounds {
        notes,
        thud,
        hum: None,
        hum_sound,
        test_tone,
    });
    commands.spawn((
        Text::new("SOUND TEST", 4, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 60.0, 0.0),
    ));
    commands.spawn((
        Text::new("1000 Hz for 3 seconds, then:", 2, Color(160, 170, 210)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    commands.spawn((
        Text::new(
            "X O [] /\\ = notes   d-pad = thud   stick = hum",
            1,
            Color(160, 170, 210),
        ),
        Transform::from_xyz(0.0, -40.0, 0.0),
    ));
}

/// Reports once the test tone has been playing for a second.
fn report(stats: Res<FrameStats>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    if stats.frame != 50 {
        return;
    }
    let mut t = Checks::new();
    t.check("the sound output opened", audio.available());
    t.check(
        "the test tone is playing",
        sounds.test_tone.is_some_and(|v| audio.is_playing(v)),
    );
    t.report();
}

fn play(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut audio: ResMut<Audio>,
    mut sounds: ResMut<Sounds>,
) {
    if stats.frame < TONE_FRAMES {
        return;
    }
    if sounds.hum.is_none() {
        sounds.hum = audio.play_looped(sounds.hum_sound, 90);
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let buttons = [
        GamepadButton::South,
        GamepadButton::East,
        GamepadButton::West,
        GamepadButton::North,
    ];
    for (button, note) in buttons.into_iter().zip(sounds.notes) {
        if gamepad.just_pressed(button) {
            audio.play(note, 255);
        }
    }
    let dpad = [
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
    ];
    if dpad.into_iter().any(|b| gamepad.just_pressed(b)) {
        audio.play(sounds.thud, 255);
    }
    if let Some(hum) = sounds.hum {
        // Stick up: an octave higher. Stick down: an octave lower.
        let pitch = 1000.0
            * (1.0
                + gamepad.left_stick().y
                    * if gamepad.left_stick().y > 0.0 {
                        1.0
                    } else {
                        0.5
                    });
        audio.set_pitch(hum, pitch as u32);
    }
}
