//! Hamlet: a small place to walk around in, built the way a Blender game is laid out.
//!
//! ```text
//! art/      Hamlet.blend: the source, one collection per file below
//! assets/   what was exported, one file per collection, sorted by its prefix:
//!             levels/LVL_Hamlet.glb          what you see
//!             collision/COL_Hamlet.glb       what stops you (never drawn)
//!             props/PROP_Lantern.glb         a thing placed in the level
//!             props/PROP_Flag.glb            a flag bent by an armature, with a "Wave" animation
//!             characters/CH_Walker.glb       the player, with "Idle" and "Walk" animations
//! src/      this file
//! ```
//!
//! The level's objects carry custom properties that become behaviour: `SpawnPoint` (the
//! player starts there), `Rotate` (the windmill turns), `PropSpawn` (a lantern appears)
//! and `ColliderMarker` (an unseen block keeps you out of the pond).
//!
//! Left stick or d-pad: walk. The checks at the bottom run once, 40 frames in.
#![no_std]
extern crate alloc;
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Camera3d, Character, ClearColor, ColliderMarker, Color, Display, FrameStats,
    Mesh3d, Meshes, PropSpawn, Ps2Plugin, Rotate, SceneId, Scenes, Skin, SpawnPoint, Text,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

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
const CHECK_FRAME: u32 = 40;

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
    println!("scene");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .add_systems(Startup, setup)
        .add_systems(Update, (place_player, start_props, walk, follow).chain())
        .add_systems(First, checks)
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
    game: Res<Game>,
    players: Query<(), With<Player>>,
    spawn_points: Query<&GlobalTransform, With<SpawnPoint>>,
    level_cameras: Query<Entity, (With<Camera3d>, Without<FollowCamera>)>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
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
            // Walls, steps, slopes and gravity are the character's business.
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
    game: Res<Game>,
    gamepads: Query<&Gamepad>,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    mut players: Query<(
        &mut Transform,
        &mut Player,
        &mut Character,
        &mut AnimationPlayer,
    )>,
) {
    let (Ok(camera), Ok((mut at, mut player, mut character, mut animation))) =
        (cameras.single(), players.single_mut())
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    game: Option<Res<Game>>,
    names: Query<(&Name, &GlobalTransform, &Transform, Has<Mesh3d>)>,
    players: Query<(&Transform, &AnimationPlayer), With<Player>>,
    spawned_props: Query<&PropSpawn>,
    turning: Query<&Rotate>,
    blockers: Query<Has<Mesh3d>, With<ColliderMarker>>,
    skins: Query<&Skin>,
    mut flag_before: Local<Option<(Vec3, Vec3)>>,
) {
    let Some(game) = game else { return };
    // Where the flag's cloth was halfway to the checks, to see that it moves.
    if stats.frame == CHECK_FRAME / 2 {
        *flag_before = skins.iter().next().and_then(Skin::bounds);
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    println!(
        "frame {}: {} triangles, 3D {} us, work {} us",
        stats.frame, stats.triangles, stats.draw_3d_micros, stats.work_micros
    );
    let find = |wanted: &str| names.iter().find(|(name, ..)| name.as_str() == wanted);

    t.check(
        "the level has its 17 objects",
        scenes.object_count(game.level) == 17,
    );

    // SpawnPoint: the player stands on the object marked with it, at (0, 0, 8).
    let player = players.single().ok();
    t.check(
        "the player starts on the spawn point",
        player.is_some_and(|(at, _)| (at.translation - Vec3::new(0.0, 0.0, 8.0)).length() < 0.01),
    );
    // Rotate: the hub turns by itself, about its own up axis (the axle).
    let hub = find("Hub").map(|(_, _, local, _)| local.rotation);
    let laid = Quat::from_rotation_x(core::f32::consts::FRAC_PI_2);
    t.check(
        "the windmill's Rotate property turns it",
        turning.iter().count() == 1
            && hub
                .is_some_and(|now| now.angle_between(laid) > 0.3 && now.angle_between(laid) < 1.2),
    );
    // PropSpawn: two markers, and each got a lantern as its child.
    let lanterns: alloc::vec::Vec<Vec3> = names
        .iter()
        .filter(|(name, ..)| name.as_str() == "Lantern")
        .map(|(_, world, ..)| world.translation())
        .collect();
    t.check(
        "a lantern appears at each PropSpawn",
        spawned_props.iter().count() == 3
            && lanterns.len() == 2
            && lanterns
                .iter()
                .any(|p| (p.x - 0.5).abs() < 0.01 && (p.z - 4.0).abs() < 0.01)
            && lanterns
                .iter()
                .any(|p| (p.x + 4.0).abs() < 0.01 && (p.z - 0.9).abs() < 0.01),
    );
    // The lanterns' own animation moves them up from where their markers are.
    t.check(
        "the props' animation plays",
        lanterns
            .iter()
            .any(|p| (p.x - 0.5).abs() < 0.01 && p.y > 1.3),
    );
    // ColliderMarker: the block around the pond exists, is not drawn, and stops a ball.
    t.check(
        "a ColliderMarker object is not drawn",
        blockers.iter().count() == 1 && blockers.iter().all(|drawn| !drawn),
    );
    let collision = scenes.collision(game.level);
    // COL_Hamlet has 40 triangles, the pond's block 10.
    t.check(
        "the level's collision came with it",
        collision.is_some_and(|c| c.len() == 50),
    );
    if let Some(collision) = collision {
        t.check(
            "the ground is under the player",
            collision.ground(Vec3::new(0.0, 0.6, 8.0), 0.0) == Some(0.0),
        );
        let into_hut = collision.push_out(Vec3::new(-4.0, 0.6, 0.8), 0.4);
        t.check(
            "the hut's wall pushes back",
            (into_hut.z - 1.0).abs() < 0.01,
        );
        let into_pond = collision.push_out(Vec3::new(0.5, 0.3, 5.7), 0.4);
        t.check(
            "the pond's block pushes back",
            (into_pond.z - 5.9).abs() < 0.01,
        );
        let free = Vec3::new(8.0, 0.6, 8.0);
        t.check(
            "open lawn does not push",
            collision.push_out(free, 0.4) == free,
        );
    }
    // The flag: its cloth follows four bones, and their "Wave" animation bends it. Flat
    // in its rest pose, the cloth is spread sideways once the bones swing, and by a
    // different amount from one moment to the next.
    let flag = skins.iter().next();
    let flag_now = flag.and_then(Skin::bounds);
    t.check(
        "the flag's cloth hangs on four bones",
        skins.iter().count() == 1 && flag.is_some_and(|skin| skin.bone_count() == 4),
    );
    t.check(
        "the bones bend the cloth",
        flag_now.is_some_and(|(low, high)| high.z - low.z > 0.1 && high.x - low.x > 1.0),
    );
    t.check(
        "the cloth keeps moving",
        match (*flag_before, flag_now) {
            (Some(before), Some(now)) => {
                (before.1 - now.1).length() + (before.0 - now.0).length() > 0.02
            }
            _ => false,
        },
    );
    // The character: six parts, standing still in its "Idle" animation.
    t.check(
        "the character's parts follow the player",
        find("Head").is_some_and(|(_, world, ..)| {
            let head = world.translation();
            (head.x).abs() < 0.01 && (head.z - 8.0).abs() < 0.01 && head.y > 1.3
        }),
    );
    let idle = scenes.animation(game.walker, "Idle");
    t.check(
        "the character has Idle and Walk, and idles",
        scenes.animation(game.walker, "Walk").is_some()
            && scenes.animations(game.walker).count() == 2
            && player
                .is_some_and(|(_, animation)| animation.playing() == idle && animation.time > 0.2),
    );

    // The picture. Positions are measured from the centre of the screen, y up.
    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let at = |x: i32, y: i32| {
        let p = snap.pixel((320 + x) as u32, (half_h - y) as u32);
        [p & 0xFF, p >> 8 & 0xFF, p >> 16 & 0xFF]
    };
    let near = |p: [u32; 3], want: [u32; 3], slack: u32| {
        p.iter().zip(want).all(|(&a, b)| a.abs_diff(b) <= slack)
    };
    let sky = [SKY.0 as u32, SKY.1 as u32, SKY.2 as u32];
    t.check("sky above the scene", near(at(-250, 200), sky, 0));
    let lawn = at(-200, -150);
    t.check(
        "the lawn is green",
        lawn[1] > lawn[0] + 30 && lawn[1] > lawn[2] + 30,
    );
    println!("framebuffer crc32 = {:#010x}", snap.crc32());
    t.finish();
}
