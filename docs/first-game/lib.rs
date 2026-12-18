//! Lantern Hunt: the game built step by step in docs/first-game.md.
//!
//! It is the starter that `./x new` creates (a level to walk around in, see the comments
//! there) plus a hunt: walk up to each of the three things the level places with
//! `PropSpawn` (two lanterns and a flag). A found thing starts to turn, a note plays, and
//! the text at the top counts; when all are found it says how long it took.
//!
//!     ./x web lanterns --run             in a browser: http://localhost:8000/?game=lanterns
//!     ./x pc lanterns --test             its checks, on this machine
//!     ./x ps2 lanterns --release --run   on the console
//!
//! Left stick or d-pad (arrows or W A S D in a browser): walk.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Audio, Camera3d, Character, ClearColor, Color, Display, FrameStats, Meshes,
    PropSpawn, Ps2Plugin, Rotate, SceneId, Scenes, Sound, SoundId, SpawnPoint, Text,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(120, 170, 230);
/// Walking speed in metres a second, and how quickly the player turns to face its way.
const SPEED: f32 = 4.0;
const TURN: f32 = 10.0;
/// The player's size for collisions: a ball this wide, this far above its feet.
const RADIUS: f32 = 0.4;
const WAIST: f32 = 0.6;
/// Where the camera sits relative to the player: behind and above.
const CAMERA_BACK: f32 = 7.0;
const CAMERA_UP: f32 = 3.5;

/// How close the player must come to a thing to find it, in metres.
const REACH: f32 = 2.5;
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 30;

/// The hunt: how many things there are, how many are found, and for how long it has run.
#[derive(Resource, Default)]
struct Hunt {
    total: u32,
    found: u32,
    seconds: f32,
}

/// Marks a thing that has been found.
#[derive(Component)]
struct Found;

/// The line of text that counts.
#[derive(Component)]
struct Counter;

/// The note played when something is found.
#[derive(Resource)]
struct Ding(SoundId);

/// What `setup` loaded.
#[derive(Resource)]
struct Game {
    level: SceneId,
    walker: SceneId,
}

/// The entity the controller moves. Holds which animation it is playing.
#[derive(Component)]
struct Player {
    walking: bool,
    start: Vec3,
}

/// The camera that follows the player.
#[derive(Component)]
struct FollowCamera;

fn main() {
    println!("lanterns");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Hunt>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (place_player, start_props, walk, follow, hunt, count).chain(),
        )
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut audio: ResMut<Audio>,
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
    // The hunt's own things: a line of text at the top, and a note made in code
    // (880 Hz for 150 milliseconds).
    commands.spawn((
        Counter,
        Text::new("", 2, Color(255, 236, 150)),
        Transform::from_xyz(0.0, 200.0, 0.0),
    ));
    commands.insert_resource(Ding(audio.add(Sound::tone(880, 150, 200))));
}

/// Whether a player standing at `player` has found the thing at `thing`. Height does
/// not count: the lanterns hang above the ground.
fn reached(player: Vec3, thing: Vec3) -> bool {
    (player - thing).with_y(0.0).length() < REACH
}

/// Finds the things the player has walked up to: each gets the `Found` mark and starts
/// to turn, and a note plays.
#[allow(clippy::too_many_arguments)]
fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    mut hunt: ResMut<Hunt>,
    mut audio: ResMut<Audio>,
    ding: Res<Ding>,
    players: Query<&Transform, With<Player>>,
    all: Query<(), With<PropSpawn>>,
    hidden: Query<(Entity, &GlobalTransform), (With<PropSpawn>, Without<Found>)>,
) {
    let Ok(player) = players.single() else { return };
    hunt.total = all.iter().count() as u32;
    if hunt.found < hunt.total {
        hunt.seconds += time.delta_secs();
    }
    for (thing, at) in &hidden {
        if reached(player.translation, at.translation()) {
            // `Rotate` is the component a `Rotate` property in Blender gives an object;
            // a game can add it itself just as well.
            commands
                .entity(thing)
                .insert((Found, Rotate { speed: 3.0 }));
            hunt.found += 1;
            audio.play(ding.0, 255);
            // To the terminal, the browser's log, or the development machine.
            println!("found {} of {}", hunt.found, hunt.total);
        }
    }
}

/// Keeps the line of text up to date.
fn count(hunt: Res<Hunt>, mut counters: Query<&mut Text, With<Counter>>) {
    let Ok(mut text) = counters.single_mut() else {
        return;
    };
    let shown = if hunt.total > 0 && hunt.found == hunt.total {
        format!("ALL {} FOUND IN {:.0} SECONDS", hunt.total, hunt.seconds)
    } else {
        format!("FOUND {} OF {}", hunt.found, hunt.total)
    };
    // Writing to a component marks it as changed: only do it when the words differ.
    if text.text != shown {
        text.text = shown;
    }
}

/// The game's own checks: `./x pc lanterns --test` runs the game until the line
/// "PS2TEST status=N" and passes if N is 0. The same works with `web` and `ps2`.
fn checks(
    stats: Res<FrameStats>,
    hunt: Res<Hunt>,
    players: Query<&Transform, With<Player>>,
    counters: Query<&Text, With<Counter>>,
) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    t.check("the level has three things to find", hunt.total == 3);
    t.check(
        "nothing is found before the player moves",
        hunt.found == 0 && counters.iter().any(|text| text.text == "FOUND 0 OF 3"),
    );
    t.check("the player is in the level", players.iter().count() == 1);
    let lantern = Vec3::new(0.5, 1.4, 4.0);
    t.check(
        "a thing is found from close by, whatever its height",
        reached(Vec3::new(0.5, 0.0, 5.0), lantern) && !reached(Vec3::new(0.5, 0.0, 8.0), lantern),
    );
    t.report(); // the test runner stops here; the game goes on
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
