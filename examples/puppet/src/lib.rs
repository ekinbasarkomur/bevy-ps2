//! A character on bones: Lumen, a lantern fish bent by an armature, and its animations.
//!
//! ```text
//! art/      Lumen.blend: the source
//! assets/   characters/CH_Lumen.glb      one mesh of 200 triangles on five bones along its
//!                                        spine, with the actions "Idle", "Swim" and "Roll"
//!           levels/LVL_Tank.glb          sand, three rocks, a camera and a sun
//! src/      this file
//! ```
//!
//! In Blender the fish is an ordinary rigged mesh: an armature, an Armature modifier,
//! and a vertex group per bone. Nothing about that is set up in code. Spawning the
//! character makes an entity per bone, gives the mesh a [`Skin`], and puts an
//! [`AnimationPlayer`] on the entity it was spawned under; the animations move the
//! bones and the engine bends the mesh once a frame. Each corner follows its two
//! strongest bones (the fish is weighted that way already; see `docs/BLENDER.md`).
//!
//! This viewer shows what a game does with the player: look an animation up by name
//! ([`Scenes::animation`]), start it ([`AnimationPlayer::play`]), and change
//! [`AnimationPlayer::speed`] to slow it, stop it or run it backwards.
//!
//! D-pad left/right: previous and next animation. D-pad up/down: faster and slower
//! (down past zero plays backwards). ✕: pause and resume. Left stick: turn the fish.
//! (Keyboard, on the web and in the PC's window: arrows, Space, A and D.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script goes
//! through the animations, while the automatic checks measure how far the mesh bends.
//! In the PC's window and on the web page it waits for the player instead; F1 (or "Play
//! by itself" on the page) starts it again, playing by itself.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_ps2::{
    AnimationPlayer, ClearColor, Color, Display, FrameStats, Meshes, Ps2Plugin, SceneId, Scenes,
    Skin, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const DEEP: Color = Color(18, 44, 78);
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 170;

/// The character and the names of its animations, in the order they are stepped through.
#[derive(Resource)]
struct Stage {
    fish: SceneId,
    animations: Vec<String>,
    current: usize,
    /// The speed to return to when a pause ends.
    speed: f32,
    paused: bool,
}

/// The entity the fish was spawned under: it has the animation player.
#[derive(Component)]
struct Puppet;

#[derive(Component)]
enum Label {
    Name,
    Details,
}

/// What the checks measured while the script ran.
#[derive(Default)]
struct Seen {
    /// For each animation: whether it was played, and the widest the bent mesh got
    /// from side to side and from bottom to top, in metres.
    played: [bool; 3],
    width: [f32; 3],
    height: [f32; 3],
    /// The player's time at the start and the end of the script's pause.
    paused_at: (f32, f32),
}

fn main() {
    println!("puppet");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DEEP))
        .add_systems(Startup, setup)
        .add_systems(Update, (direct, labels).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let tank = scenes.load_level("Tank", &mut display, &mut meshes);
    let fish = scenes.load("characters/CH_Lumen.scn", &mut display, &mut meshes);
    let (Ok(tank), Ok(fish)) = (tank, fish) else {
        panic!("could not load the tank or the fish: {tank:?} {fish:?}");
    };
    scenes.spawn(tank, &mut commands);
    let puppet = commands.spawn((Puppet, Transform::IDENTITY)).id();
    scenes.spawn_under(fish, puppet, &mut commands);
    commands.insert_resource(Stage {
        fish,
        animations: scenes.animations(fish).map(String::from).collect(),
        current: 0,
        speed: 1.0,
        paused: false,
    });
    let top = display.screen.height as f32 / 2.0;
    commands.spawn((
        Label::Name,
        Text::new("", 3, Color(255, 236, 150)),
        Transform::from_xyz(0.0, top - 40.0, 0.0),
    ));
    commands.spawn((
        Label::Details,
        Text::new("", 1, Color(170, 200, 230)),
        Transform::from_xyz(0.0, -top + 30.0, 0.0),
    ));
}

/// Chooses the animation and its speed, from the controller or from the script.
fn direct(
    stats: Res<FrameStats>,
    time: Res<Time>,
    scenes: Res<Scenes>,
    gamepads: Query<&Gamepad>,
    mut stage: ResMut<Stage>,
    mut puppets: Query<(&mut AnimationPlayer, &mut Transform), With<Puppet>>,
) {
    let Ok((mut player, mut at)) = puppets.single_mut() else {
        return;
    };
    let count = stage.animations.len();
    let mut step = None;
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: each animation for 40 frames, then a pause of 10 in the last one.
        match stats.frame {
            1 => step = Some(0),
            40 | 80 => step = Some(1),
            130 => stage.paused = true,
            140 => stage.paused = false,
            _ => {}
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        if gamepad.just_pressed(GamepadButton::DPadRight) {
            step = Some(1);
        }
        if gamepad.just_pressed(GamepadButton::DPadLeft) {
            step = Some(count - 1);
        }
        if gamepad.just_pressed(GamepadButton::DPadUp) {
            stage.speed = (stage.speed + 0.25).min(3.0);
        }
        if gamepad.just_pressed(GamepadButton::DPadDown) {
            stage.speed = (stage.speed - 0.25).max(-3.0);
        }
        if gamepad.just_pressed(GamepadButton::South) {
            stage.paused = !stage.paused;
        }
        let stick = gamepad.left_stick().x;
        if stick.abs() > 0.2 {
            at.rotate_y(stick * 2.5 * time.delta_secs());
        }
    }
    if stats.frame == 1 && step.is_none() {
        // Nobody plays the script: the player starts on the first animation too.
        step = Some(0);
    }
    if let Some(step) = step {
        stage.current = (stage.current + step) % count;
        // Animations are started by number; the number is looked up by name.
        if let Some(number) = scenes.animation(stage.fish, &stage.animations[stage.current]) {
            player.play(number);
        }
    }
    let speed = if stage.paused { 0.0 } else { stage.speed };
    if player.speed != speed {
        player.speed = speed;
    }
}

fn labels(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    stage: Res<Stage>,
    puppets: Query<&AnimationPlayer, With<Puppet>>,
    skins: Query<&Skin>,
    mut labels: Query<(&Label, &mut Text)>,
) {
    // The time shown moves on, so the text is rewritten ten times a second.
    if !stage.is_changed() && stats.frame % 5 != 0 {
        return;
    }
    let Ok(player) = puppets.single() else { return };
    let length = player
        .playing()
        .map_or(0.0, |number| scenes.animation_length(stage.fish, number));
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Name => format!("< {} >", stage.animations[stage.current]),
            Label::Details => format!(
                "{:.1} OF {:.1} S   SPEED {:.2}{}   {} BONES   {} TRIANGLES ON SCREEN",
                player.time,
                length,
                stage.speed,
                if stage.paused { " (PAUSED)" } else { "" },
                skins.iter().next().map_or(0, Skin::bone_count),
                stats.triangles
            ),
        };
    }
}

/// Measures the bent mesh every frame; reports once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    stage: Option<Res<Stage>>,
    puppets: Query<&AnimationPlayer, With<Puppet>>,
    skins: Query<&Skin>,
    names: Query<&Name>,
    mut seen: Local<Seen>,
) {
    let Some(stage) = stage else { return };
    if !bevy_ps2::self_play() {
        return;
    }
    let (Ok(player), Some(skin)) = (puppets.single(), skins.iter().next()) else {
        return;
    };
    if let (Some(number), Some((low, high))) = (player.playing(), skin.bounds())
        && number < 3
        && player.time > 0.2
    {
        seen.played[number] = true;
        seen.width[number] = seen.width[number].max(high.x - low.x);
        seen.height[number] = seen.height[number].max(high.y - low.y);
    }
    match stats.frame {
        132 => seen.paused_at.0 = player.time,
        139 => seen.paused_at.1 = player.time,
        _ => {}
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    println!(
        "frame {}: animations {:?}; widest {:?}, tallest {:?}; {} triangles, work {} us",
        stats.frame, stage.animations, seen.width, seen.height, stats.triangles, stats.work_micros
    );
    t.check(
        "the fish's mesh hangs on five bones",
        skins.iter().count() == 1 && skin.bone_count() == 5,
    );
    let bones = ["Head", "Body", "Hip", "Tail", "Fin"];
    t.check(
        "every bone is an entity with its name from Blender",
        bones
            .iter()
            .all(|bone| names.iter().any(|name| name.as_str() == *bone)),
    );
    let number = |name: &str| scenes.animation(stage.fish, name);
    let length = |name: &str| number(name).map(|n| scenes.animation_length(stage.fish, n));
    let about = |value: Option<f32>, wanted: f32| value.is_some_and(|v| (v - wanted).abs() < 0.05);
    // 48, 24 and 36 frames at Blender's 24 frames a second.
    t.check(
        "three animations with their names and lengths",
        stage.animations.len() == 3
            && about(length("Idle"), 2.0)
            && about(length("Swim"), 1.0)
            && about(length("Roll"), 1.5),
    );
    t.check("the script played all three", seen.played == [true; 3]);
    let of = |name: &str, values: &[f32; 3]| number(name).map_or(0.0, |n| values[n]);
    // At rest the fish is 0.68 m from side to side; idling sways the tail inside that
    // width, swimming swings it well outside.
    t.check(
        "swimming bends the mesh further than idling",
        of("Swim", &seen.width) > of("Idle", &seen.width) + 0.1 && of("Idle", &seen.width) > 0.6,
    );
    // Rolling lays the tall tail fin on its side: wider than tall at some moment.
    t.check(
        "rolling turns the whole fish about its spine",
        of("Roll", &seen.width) > 0.95,
    );
    t.check(
        "speed 0 holds the pose",
        seen.paused_at.0 > 0.0 && seen.paused_at.0 == seen.paused_at.1,
    );
    t.check(
        "and it moves on afterwards",
        player.time != seen.paused_at.1 && player.speed == 1.0,
    );
    t.check("the fish is drawn", stats.triangles >= 200);
    // The picture: deep water in a top corner, the fish (not water) in the middle.
    let snap = Snapshot::take(&display.screen);
    let middle = display.screen.height / 2;
    t.check(
        "the fish is in the picture",
        snap.pixel(6, 6) == DEEP.pixel() && snap.pixel(320, middle) != DEEP.pixel(),
    );
    t.report(); // the test runner stops here; the fish is yours from now on
}
