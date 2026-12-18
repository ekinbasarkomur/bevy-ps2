//! GAME_NAME: a starting point for your own game. Everything here is meant to be changed.
//!
//! ```text
//! art/      your Blender files (the starter comes with Hamlet.blend)
//! assets/   what Blender exports, one .glb per collection, sorted by its prefix:
//!             levels/LVL_Hamlet.glb          what you see
//!             collision/COL_Hamlet.glb       what stops you (never drawn)
//!             props/PROP_Lantern.glb         a thing placed in the level
//!             props/PROP_Flag.glb            a flag bent by an armature, with a "Wave" animation
//!             characters/CH_Walker.glb       the player, with "Idle" and "Walk" animations
//! src/      this file
//! ```
//!
//! Custom properties on the level's objects become behaviour: `SpawnPoint` (the player
//! starts there), `Rotate` (speed: the object turns), `PropSpawn` (a prop's name: it
//! appears there) and `ColliderMarker` (an unseen surface that stops the player).
//!
//!     ./x web GAME_NAME --run             in a browser: http://localhost:8000/?game=GAME_NAME
//!     ./x ps2 GAME_NAME --release --run   on the console
//!
//! Left stick or d-pad (arrows or W A S D in a browser): walk.
#![no_std]
extern crate alloc;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Camera3d, Character, ClearColor, Color, Display, Meshes, PropSpawn, Ps2Plugin,
    SceneId, Scenes, SpawnPoint, Text,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::println;

ps2_rt::entry!(main);

const SKY: Color = Color(120, 170, 230);
/// Walking speed in metres a second, and how quickly the player turns to face its way.
const SPEED: f32 = 4.0;
const TURN: f32 = 10.0;
/// The player's size for collisions: a ball of this radius, this far above its feet.
const RADIUS: f32 = 0.4;
const WAIST: f32 = 0.6;
/// Where the camera sits relative to the player: behind and above.
const CAMERA_BACK: f32 = 7.0;
const CAMERA_UP: f32 = 3.5;

/// What `setup` loaded.
#[derive(Resource)]
struct Game {
    level: SceneId,
    walker: SceneId,
}

/// The entity the controller moves. Holds which animation it is playing, and where it
/// started.
#[derive(Component)]
struct Player {
    walking: bool,
    start: Vec3,
}

/// The camera that follows the player.
#[derive(Component)]
struct FollowCamera;

fn main() {
    println!("GAME_NAME");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .add_systems(Startup, setup)
        .add_systems(Update, (place_player, start_props, walk, follow).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The level is LVL_Hamlet plus COL_Hamlet; its lanterns (PROP_Lantern) come with it.
    let level = scenes.load_level("Hamlet", &mut display, &mut meshes);
    let walker = scenes.load("characters/CH_Walker.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(walker)) = (level, walker) else {
        // A panic's message is shown on the TV: a game started from a disc has no other
        // way to say that one of its files is missing or damaged.
        panic!("could not load the level or the character: {level:?} {walker:?}");
    };
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Game { level, walker });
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

/// Once the level's entities exist: puts the player on the object marked `SpawnPoint`,
/// and takes the level's own camera out of use in favour of the one that follows.
fn place_player(
    mut commands: Commands,
    scenes: Res<Scenes>,
    game: Option<Res<Game>>,
    players: Query<(), With<Player>>,
    spawn_points: Query<&GlobalTransform, With<SpawnPoint>>,
    level_cameras: Query<Entity, (With<Camera3d>, Without<FollowCamera>)>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
    let Some(game) = game else { return };
    if !players.is_empty() {
        return;
    }
    let Some(start) = spawn_points.iter().next().map(|at| at.translation()) else {
        return;
    };
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
    let player = commands
        .spawn((
            Player {
                walking: false,
                start,
            },
            // Walls, steps, slopes and gravity are the character's business. Give it a
            // `jump` flag in `walk` below and it jumps.
            Character {
                radius: RADIUS,
                waist: WAIST,
                ..Character::default()
            },
            Transform::from_translation(start),
        ))
        .id();
    // The character's objects become the player's children, and the player gets the
    // character's animation player.
    scenes.spawn_under(game.walker, player, &mut commands);
    if let Ok(mut camera) = cameras.single_mut() {
        camera.translation = start + Vec3::new(0.0, CAMERA_UP, CAMERA_BACK);
        camera.look_at(start + Vec3::Y, Vec3::Y);
    }
}

/// Starts the animation of every prop that has one (the lanterns bob), and the player's
/// "Idle".
fn start_props(
    scenes: Res<Scenes>,
    mut fresh: Query<(&mut AnimationPlayer, Has<PropSpawn>, Has<Player>), Added<AnimationPlayer>>,
) {
    for (mut player, is_prop, is_player) in &mut fresh {
        let scene = player.scene();
        if is_prop && scenes.animations(scene).next().is_some() {
            player.play(0);
        }
        if is_player {
            if let Some(idle) = scenes.animation(scene, "Idle") {
                player.play(idle);
            }
        }
    }
}

/// Moves the player with the left stick or the d-pad, relative to where the camera
/// looks; walls stop it and the ground carries it; it walks or stands accordingly.
fn walk(
    time: Res<Time>,
    scenes: Res<Scenes>,
    game: Option<Res<Game>>,
    gamepads: Query<&Gamepad>,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    mut players: Query<(
        &mut Transform,
        &mut Player,
        &mut Character,
        &mut AnimationPlayer,
    )>,
) {
    let (Some(game), Ok(camera), Ok((mut at, mut player, mut character, mut animation))) =
        (game, cameras.single(), players.single_mut())
    else {
        return;
    };
    let mut stick = Vec2::ZERO;
    if let Some(gamepad) = gamepads.iter().next() {
        stick = Vec2::new(
            gamepad.get(GamepadAxis::LeftStickX).unwrap_or(0.0),
            gamepad.get(GamepadAxis::LeftStickY).unwrap_or(0.0),
        );
        let held = |button| gamepad.pressed(button) as i32 as f32;
        stick.x += held(GamepadButton::DPadRight) - held(GamepadButton::DPadLeft);
        stick.y += held(GamepadButton::DPadUp) - held(GamepadButton::DPadDown);
    }
    // A worn stick never rests exactly at zero: ignore small values.
    let moving = stick.length_squared() >= 0.04;
    if moving != player.walking {
        player.walking = moving;
        let clip = if moving { "Walk" } else { "Idle" };
        if let Some(clip) = scenes.animation(animation.scene(), clip) {
            animation.play(clip);
        }
    }
    let stick = if moving {
        stick.clamp_length_max(1.0)
    } else {
        Vec2::ZERO
    };
    // "Up" on the stick is away from the camera, along the ground.
    let away = (at.translation - camera.translation)
        .with_y(0.0)
        .normalize_or_zero();
    let right = Vec3::new(-away.z, 0.0, away.x);
    let velocity = (away * stick.y + right * stick.x) * SPEED;
    if let Some(collision) = scenes.collision(game.level) {
        // Walls push a ball at waist height back out, the floor carries the feet, a
        // small step is climbed, and off a ledge the player falls.
        at.translation = character.walk(
            collision,
            at.translation,
            velocity,
            false,
            time.delta_secs(),
        );
        // Past the edge of the level there is no floor: a fall ends where the walk began.
        if at.translation.y < -10.0 {
            at.translation = player.start;
            character.rising = 0.0;
        }
    }
    if moving {
        // Turn towards the way it walks (the character faces −z).
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize_or_zero());
        at.rotation = at
            .rotation
            .slerp(facing, (TURN * time.delta_secs()).min(1.0));
    }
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
    // Stay on the side of the player the camera is already on, at a fixed distance:
    // walking sideways makes it swing round gently instead of snapping behind.
    let direction = (camera.translation - player.translation)
        .with_y(0.0)
        .try_normalize()
        .unwrap_or(Vec3::Z);
    let wanted = player.translation + direction * CAMERA_BACK + Vec3::Y * CAMERA_UP;
    let amount = (5.0 * time.delta_secs()).min(1.0);
    camera.translation = camera.translation.lerp(wanted, amount);
    camera.look_at(player.translation + Vec3::Y, Vec3::Y);
}
