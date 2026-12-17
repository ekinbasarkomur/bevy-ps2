//! GAME_NAME: a starting point for your own game.
//!
//! It loads `assets/level.glb` (export yours from Blender over it), and lets you walk
//! around in it: the left stick or the d-pad moves the object named "Player", and the
//! camera follows. Everything here is meant to be changed.
//!
//!     ./x pc GAME_NAME --run          on this machine (no window yet: use the web build to see it)
//!     ./x web GAME_NAME --run         in a browser, http://localhost:8000/?game=GAME_NAME
//!     ./x ps2 GAME_NAME --release --run   on the console
//!
//! In Blender, name one object "Player". If there is none, a box stands in for it.
#![no_std]
extern crate alloc;
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Color, Display, Mesh, Mesh3d, Meshes, Ps2Plugin, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::println;

ps2_rt::entry!(main);

/// Walking speed in metres per second, and how fast the player turns to face its way.
const SPEED: f32 = 4.0;
const TURN: f32 = 10.0;
/// Where the camera sits relative to the player: behind and above.
const CAMERA_BACK: f32 = 7.0;
const CAMERA_UP: f32 = 3.5;

/// The entity the controller moves.
#[derive(Component)]
struct Player;

/// The camera that follows the player.
#[derive(Component)]
struct FollowCamera;

fn main() {
    println!("GAME_NAME");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(120, 170, 230)))
        .add_systems(Startup, setup)
        // `find_player` runs until the scene's entities exist (one frame after spawning).
        .add_systems(Update, (find_player, walk, follow).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    match scenes.load("level.scn", &mut display, &mut meshes) {
        Ok(level) => {
            scenes.spawn(level, &mut commands);
        }
        Err(error) => println!("could not load level.scn: {error:?}"),
    }
    // The scene's own camera, if it has one, is replaced by one that follows the player.
    commands.spawn((
        FollowCamera,
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 80.0,
        },
        Transform::from_xyz(0.0, CAMERA_UP, CAMERA_BACK),
    ));
    commands.spawn((
        Text::new("LEFT STICK: WALK", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -200.0, 0.0),
    ));
}

/// Marks the object named "Player", or makes a box if the scene has none. Also removes
/// the scene's own camera so that the following one is used.
fn find_player(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    players: Query<(), With<Player>>,
    named: Query<(Entity, &Name)>,
    scene_cameras: Query<Entity, (With<Camera3d>, Without<FollowCamera>)>,
    mut frames: Local<u32>,
) {
    for camera in &scene_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
    *frames += 1;
    if !players.is_empty() {
        return;
    }
    if let Some((entity, _)) = named.iter().find(|(_, name)| name.as_str() == "Player") {
        commands.entity(entity).insert(Player);
    } else if *frames > 2 {
        let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.6, 0.6)));
        commands.spawn((
            Player,
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.8, 0.0),
        ));
    }
}

/// Moves the player with the left stick or the d-pad, relative to where the camera looks.
fn walk(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    let (Some(gamepad), Ok(camera), Ok(mut player)) = (
        gamepads.iter().next(),
        cameras.single(),
        players.single_mut(),
    ) else {
        return;
    };
    let mut stick = Vec2::new(
        gamepad.get(GamepadAxis::LeftStickX).unwrap_or(0.0),
        gamepad.get(GamepadAxis::LeftStickY).unwrap_or(0.0),
    );
    let held = |button| gamepad.pressed(button) as i32 as f32;
    stick.x += held(GamepadButton::DPadRight) - held(GamepadButton::DPadLeft);
    stick.y += held(GamepadButton::DPadUp) - held(GamepadButton::DPadDown);
    // A worn stick never rests exactly at zero: ignore small values.
    if stick.length_squared() < 0.04 {
        return;
    }
    let stick = stick.clamp_length_max(1.0);
    // "Up" on the stick is away from the camera, along the ground.
    let away = (player.translation - camera.translation).with_y(0.0).normalize_or_zero();
    let right = Vec3::new(-away.z, 0.0, away.x);
    let step = (away * stick.y + right * stick.x) * SPEED * time.delta_secs();
    player.translation += step;
    // Turn towards the way it walks (models face −z, as in Blender's "forward").
    let facing = Quat::from_rotation_arc(Vec3::NEG_Z, step.normalize_or_zero());
    let amount = (TURN * time.delta_secs()).min(1.0);
    player.rotation = player.rotation.slerp(facing, amount);
}

/// Keeps the camera behind and above the player, looking at it.
fn follow(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<FollowCamera>)>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
    let (Ok(player), Ok(mut camera)) = (players.single(), cameras.single_mut()) else {
        return;
    };
    // Stay where the camera already is, direction-wise, at a fixed distance: walking
    // sideways makes it swing round gently instead of snapping behind the player.
    let from_player = (camera.translation - player.translation).with_y(0.0);
    let direction = from_player.try_normalize().unwrap_or(Vec3::Z);
    let wanted = player.translation + direction * CAMERA_BACK + Vec3::Y * CAMERA_UP;
    let amount = (5.0 * time.delta_secs()).min(1.0);
    camera.translation = camera.translation.lerp(wanted, amount);
    *camera = camera.looking_at(player.translation + Vec3::Y, Vec3::Y);
}
