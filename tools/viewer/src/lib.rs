//! The 3D viewer of the web gallery (`./x gallery`, `docs/gallery.md`): it shows one scene
//! file and lets the camera go round it.
//!
//! It is a game like any other, built with the engine and drawn through the same model of
//! the PS2's graphics chip, so a model looks here as it does in a game: its textures as
//! the console stores them, its vertex colours, its baked light, its animations.
//!
//! The page hands it the files of the example the model belongs to, as it does for a
//! game, and one more, `viewer.txt`, which says what to show:
//!
//! ```text
//! props/PROP_Crate.scn        the scene file, by its path inside assets/
//! 0.0 0.4 0.0 0.9             the middle of the model and its radius, in metres
//! ```
//!
//! (`tools/gallery.py` works the second line out from the scene file.) To show another
//! model the page starts the program again with another `viewer.txt`.
//!
//! The controller, which the page drives with the mouse:
//!
//! - left stick: turn the camera round the model. The page sends how far the mouse was
//!   dragged since the last frame, so a stick held over keeps turning.
//! - right stick, up and down: nearer and farther. L1 and R1 do the same.
//! - d-pad: turn in steps, for the keyboard.
//! - ✕: the next animation, and after the last one none. ○: the slow turn on and off.
//! - START: back to the first view.
//!
//! It is not an example: it has no checks of its own and nothing to show without the
//! page, so it lives in `tools/` and `tools/matrix` does not take it.
#![no_std]
extern crate alloc;
use alloc::string::String;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec3;
use bevy_ps2::{
    AnimationPlayer, Camera3d, CameraPriority, ClearColor, Color, Display, Meshes, Ps2Plugin,
    SceneId, Scenes,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::println;

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(34, 36, 44);
/// Radians the camera turns for a full stick in one frame. The page sends one stick step
/// (1/127) for each pixel the mouse moved, so a pixel is a little over half a degree.
const DRAG: f32 = 1.27;
/// Radians a second the d-pad turns the camera, and the slow turn by itself.
const STEP: f32 = 1.6;
const SLOW_TURN: f32 = 0.5;
/// How far up or down the camera may look, in radians: short of straight up.
const STEEPEST: f32 = 1.5;
/// The camera's distance, in radii of the model: at the start, nearest and farthest.
const START: f32 = 2.3;
const NEAREST: f32 = 0.3;
const FARTHEST: f32 = 12.0;
const FOV_DEGREES: f32 = 50.0;

/// What is on show and where the camera is.
#[derive(Resource)]
struct View {
    scene: SceneId,
    middle: Vec3,
    radius: f32,
    /// The camera's place: angles in radians round the model, and its distance in radii.
    yaw: f32,
    pitch: f32,
    distance: f32,
    turning: bool,
}

/// The viewer's own camera. A scene may bring cameras of its own; this one outranks them.
#[derive(Component)]
struct Orbit;

fn main() {
    println!("viewer");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, (animations, orbit).chain())
        .run();
}

/// What `viewer.txt` asks for: the scene's path, the model's middle and its radius.
fn request() -> (String, Vec3, f32) {
    let file = ps2_rt::fs::asset("viewer.txt")
        .unwrap_or_else(|_| panic!("there is no viewer.txt: the gallery's page hands it over"));
    let text = String::from_utf8_lossy(&file);
    let mut lines = text.lines();
    let path = lines.next().unwrap_or("").trim();
    let mut numbers = lines
        .next()
        .unwrap_or("")
        .split_whitespace()
        .map(|number| number.parse::<f32>().unwrap_or(0.0));
    let mut next = || numbers.next().unwrap_or(0.0);
    let middle = Vec3::new(next(), next(), next());
    let radius = next();
    // A scene with nothing to measure (a camera and a sun, say) still gets a view.
    let radius = if radius > 0.0 { radius } else { 1.0 };
    (String::from(path), middle, radius)
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let (path, middle, radius) = request();
    let scene = scenes
        .load(&path, &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load {path}: {error:?}"));
    scenes.spawn(scene, &mut commands);
    println!(
        "{path}: {} objects, {} animations, {} KB of video memory left for textures",
        scenes.object_count(scene),
        scenes.animations(scene).count(),
        display.free_texture_kb()
    );
    commands.spawn((
        Orbit,
        Camera3d {
            fov_degrees: FOV_DEGREES,
            ..Default::default()
        },
        CameraPriority(i32::MAX),
    ));
    commands.insert_resource(View {
        scene,
        middle,
        radius,
        yaw: 0.6,
        pitch: 0.35,
        distance: START,
        turning: true,
    });
}

/// Plays the scene's first animation when it appears; ✕ goes on to the next, and after
/// the last one to none.
fn animations(
    scenes: Res<Scenes>,
    view: Res<View>,
    gamepads: Query<&Gamepad>,
    mut players: Query<&mut AnimationPlayer>,
    mut started: Local<bool>,
) {
    let count = scenes.animations(view.scene).count();
    if count == 0 {
        return;
    }
    let pressed = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::South));
    for mut player in &mut players {
        if player.scene() != view.scene {
            continue;
        }
        let next = if !*started {
            Some(0)
        } else if pressed {
            match player.playing() {
                Some(playing) if playing + 1 < count => Some(playing + 1),
                Some(_) => None,
                None => Some(0),
            }
        } else {
            continue;
        };
        *started = true;
        match next {
            Some(animation) => {
                player.play(animation);
                let name = scenes.animations(view.scene).nth(animation).unwrap_or("");
                println!("animation {} of {count}: {name}", animation + 1);
            }
            None => {
                player.stop();
                println!("no animation");
            }
        }
    }
}

/// Moves the camera as the controller says and points it at the model.
fn orbit(
    time: Res<Time>,
    mut view: ResMut<View>,
    gamepads: Query<&Gamepad>,
    mut cameras: Query<(&mut Transform, &mut Camera3d), With<Orbit>>,
) {
    let seconds = time.delta_secs();
    if let Some(gamepad) = gamepads.iter().next() {
        let held = |button| gamepad.pressed(button) as i32 as f32;
        let drag = gamepad.left_stick();
        let turn = held(GamepadButton::DPadRight) - held(GamepadButton::DPadLeft);
        let tilt = held(GamepadButton::DPadUp) - held(GamepadButton::DPadDown);
        let zoom = held(GamepadButton::LeftTrigger) - held(GamepadButton::RightTrigger);
        if drag.length() > 0.0 || turn != 0.0 || tilt != 0.0 {
            view.turning = false;
        }
        if gamepad.just_pressed(GamepadButton::East) {
            view.turning = !view.turning;
        }
        if gamepad.just_pressed(GamepadButton::Start) {
            (view.yaw, view.pitch, view.distance, view.turning) = (0.6, 0.35, START, true);
        }
        // Dragging to the right brings the model's left side round, as if it were held.
        view.yaw += -drag.x * DRAG + turn * STEP * seconds;
        view.pitch += -drag.y * DRAG + tilt * STEP * seconds;
        let nearer = gamepad.right_stick().y * DRAG + zoom * -1.5 * seconds;
        view.distance *= bevy_math::ops::exp(-nearer);
    }
    if view.turning {
        view.yaw += SLOW_TURN * seconds;
    }
    view.pitch = view.pitch.clamp(-STEEPEST, STEEPEST);
    view.distance = view.distance.clamp(NEAREST, FARTHEST);

    let Ok((mut at, mut camera)) = cameras.single_mut() else {
        return;
    };
    let (sin_yaw, cos_yaw) = bevy_math::ops::sin_cos(view.yaw);
    let (sin_pitch, cos_pitch) = bevy_math::ops::sin_cos(view.pitch);
    let away = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);
    let distance = view.distance * view.radius;
    *at =
        Transform::from_translation(view.middle + away * distance).looking_at(view.middle, Vec3::Y);
    // Depth has 16 bits: keep near and far as close around the model as they can be.
    camera.near = (distance - view.radius * 1.5).max(view.radius * 0.02);
    camera.far = distance + view.radius * 1.5;
}
