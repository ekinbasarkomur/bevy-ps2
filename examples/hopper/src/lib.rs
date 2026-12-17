//! Pond Hop: cross a pond on stepping stones, picking up five gems on the way.
//!
//! A small 3D platform game on the Blender layout, and the example to read for jumping:
//!
//! ```text
//! art/      Pond.blend: the source, one collection per file below
//! assets/   levels/LVL_Pond.glb          banks, stones, water, a beacon; markers with properties
//!           collision/COL_Pond.glb       plain shapes to stand on and bump into (never drawn)
//!           props/PROP_Gem.glb           a gem; its own object has a `Rotate` property
//!           characters/CH_Hopper.glb     the player: a body with eyes and feet as children
//! src/      this file
//! ```
//!
//! What the level's custom properties do here:
//! - `SpawnPoint` on an empty: where the hopper starts, and returns to after a splash;
//! - `PropSpawn = "Gem"` on five empties: a gem appears at each. They also carry a
//!   property of this game's own, `Pickup`, which the code reads through [`Properties`];
//! - `Rotate` on the beacon's vane, and on the gem inside its prop: they turn by themselves;
//! - `Goal`, another property of this game's own, on an empty at the far bank.
//!
//! How the hopper moves ([`hop`]) is the whole of a platform game's physics in thirty
//! lines: [`Collision::push_out`] keeps a ball at waist height out of walls,
//! gravity pulls, and [`Collision::ground`] says how high the floor is under the feet.
//! Falling in the water costs nothing but time.
//!
//! Left stick or d-pad: move. ✕: jump. START: start again.
//! (Web: arrows or W A S D, Z, Enter.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script walks and
//! jumps towards the next gem, so that the automatic checks see a crossing in progress.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Audio, Camera3d, ClearColor, Collision, Color, Display, FrameStats, Meshes, PropSpawn,
    Properties, Ps2Plugin, Rotate, SceneId, Scenes, Sound, SoundId, Text,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 200, 235);
/// Metres a second on the ground and in the air.
const SPEED: f32 = 4.5;
/// Metres a second upwards when a jump starts, and metres a second lost each second.
const JUMP: f32 = 7.5;
const GRAVITY: f32 = 20.0;
/// The hopper for collisions: a ball this wide, this far above its feet.
const RADIUS: f32 = 0.35;
const WAIST: f32 = 0.5;
/// A ledge this far above the feet can still be stepped onto.
const STEP: f32 = 0.3;
/// Below this height the hopper is in the water.
const DROWNED: f32 = -1.2;
/// How close the hopper's middle must come to a gem to take it, and to the goal to finish.
const REACH: f32 = 0.9;
const GEMS: u32 = 5;
/// Where the camera sits relative to the hopper: behind and above.
const CAMERA: Vec3 = Vec3::new(0.0, 3.4, 6.5);
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 350;

/// What `setup` loaded and how the crossing is going.
#[derive(Resource)]
struct Run {
    level: SceneId,
    hopper: SceneId,
    /// The entity all of the level hangs under: despawning it removes the level.
    level_root: Entity,
    start: Vec3,
    goal: Vec3,
    gems: u32,
    splashes: u32,
    seconds: f32,
    finished: bool,
}

#[derive(Component, Default)]
struct Hopper {
    /// Metres a second upwards.
    rising: f32,
    grounded: bool,
}

#[derive(Component)]
struct FollowCamera;

#[derive(Component)]
struct Hud;

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// x: right, y: away from the camera; no longer than 1.
    walk: Vec2,
    jump: bool,
    restart: bool,
}

#[derive(Resource)]
struct Sounds {
    jump: SoundId,
    gem: SoundId,
    splash: SoundId,
    done: SoundId,
}

fn main() {
    println!("hopper");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (control, restart, hop, collect, follow, hud).chain(),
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
    // LVL_Pond with COL_Pond, and the gems its PropSpawn objects ask for.
    let level = scenes.load_level("Pond", &mut display, &mut meshes);
    let hopper = scenes.load("characters/CH_Hopper.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(hopper)) = (level, hopper) else {
        panic!("could not load the level or the character: {level:?} {hopper:?}");
    };
    // Where things are, read from the level's objects by their properties.
    let marked = |property: &str| {
        scenes
            .objects(level)
            .find(|(_, _, properties)| properties.has(property))
            .map(|(_, at, _)| at.translation)
    };
    let (Some(start), Some(goal)) = (marked("SpawnPoint"), marked("Goal")) else {
        panic!("the level needs an object with SpawnPoint and one with Goal");
    };
    let level_root = scenes.spawn(level, &mut commands);
    commands.insert_resource(Run {
        level,
        hopper,
        level_root,
        start,
        goal,
        gems: 0,
        splashes: 0,
        seconds: 0.0,
        finished: false,
    });
    let player = commands
        .spawn((Hopper::default(), Transform::from_translation(start)))
        .id();
    scenes.spawn_under(hopper, player, &mut commands);
    commands.spawn((
        FollowCamera,
        Camera3d {
            fov_degrees: 55.0,
            near: 0.5,
            far: 70.0,
        },
        Transform::from_translation(start + CAMERA).looking_at(start + Vec3::Y, Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
    commands.insert_resource(Sounds {
        jump: audio.add(Sound::tone(330, 70, 150)),
        gem: audio.add(Sound::tone(988, 120, 190)),
        splash: audio.add(Sound::noise(400, 210)),
        done: audio.add(Sound::tone(659, 500, 200)),
    });
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
#[allow(clippy::too_many_arguments)]
fn control(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    run: Res<Run>,
    gamepads: Query<&Gamepad>,
    hoppers: Query<(&Transform, &Hopper)>,
    gems: Query<(&GlobalTransform, &Properties), With<PropSpawn>>,
    level_cameras: Query<Entity, (With<Camera3d>, Without<FollowCamera>)>,
    mut commands: Commands,
    mut intent: ResMut<Intent>,
) {
    // The level brings a camera of its own (handy for looking at it in Blender); the
    // game uses the one that follows the hopper.
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME {
        // The script: head for the gem with the lowest `Pickup` number, or the goal when
        // none is left, and jump wherever the floor ahead is not the floor underfoot.
        let (Ok((at, hopper)), Some(collision)) = (hoppers.single(), scenes.collision(run.level))
        else {
            return;
        };
        let next_gem = gems
            .iter()
            .filter_map(|(at, properties)| Some((properties.number("Pickup")?, at.translation())))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let target = next_gem.map_or(run.goal, |(_, place)| place);
        let way = (target - at.translation).with_y(0.0).normalize_or_zero();
        intent.walk = Vec2::new(way.x, -way.z);
        let ahead = collision.ground(at.translation + way * 0.9 + Vec3::Y * 2.0, 0.0);
        intent.jump = hopper.grounded
            && stats.frame > 20
            && ahead.is_none_or(|floor| (floor - at.translation.y).abs() > 0.05);
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut walk = gamepad.left_stick();
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad(); // a worn stick never rests exactly at the centre
    }
    intent.walk = walk.clamp_length_max(1.0);
    intent.jump = gamepad.just_pressed(GamepadButton::South);
    intent.restart = gamepad.just_pressed(GamepadButton::Start);
}

/// START: the level is taken away and spawned again (which brings the gems back), and
/// the hopper returns to the start.
fn restart(
    mut commands: Commands,
    intent: Res<Intent>,
    scenes: Res<Scenes>,
    mut run: ResMut<Run>,
    mut hoppers: Query<(&mut Transform, &mut Hopper)>,
) {
    if !intent.restart {
        return;
    }
    commands.entity(run.level_root).despawn();
    run.level_root = scenes.spawn(run.level, &mut commands);
    (run.gems, run.splashes, run.seconds, run.finished) = (0, 0, 0.0, false);
    if let Ok((mut at, mut hopper)) = hoppers.single_mut() {
        at.translation = run.start;
        *hopper = Hopper::default();
    }
}

/// Moves the hopper: walking, walls, jumping, falling, landing, and the water.
fn hop(
    time: Res<Time>,
    intent: Res<Intent>,
    scenes: Res<Scenes>,
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    mut hoppers: Query<(&mut Transform, &mut Hopper)>,
) {
    let (Ok((mut at, mut hopper)), Some(collision)) =
        (hoppers.single_mut(), scenes.collision(run.level))
    else {
        return;
    };
    // A long frame must not drop the hopper through a stone.
    let dt = time.delta_secs().min(0.05);
    if !run.finished {
        run.seconds += dt;
    }
    // Sideways: the stick's "up" is away from the camera, which looks along −z.
    let step = Vec3::new(intent.walk.x, 0.0, -intent.walk.y) * SPEED * dt;
    let mut feet = at.translation + step;
    let waist = collision.push_out(feet + Vec3::Y * WAIST, RADIUS);
    (feet.x, feet.z) = (waist.x, waist.z);
    // Up and down.
    if intent.jump && hopper.grounded {
        hopper.rising = JUMP;
        hopper.grounded = false;
        audio.play(sounds.jump, 200);
    }
    hopper.rising -= GRAVITY * dt;
    feet.y += hopper.rising * dt;
    hopper.grounded = false;
    if hopper.rising <= 0.0 {
        // The floor counts if the feet have come down to it; one that is a small step
        // above them counts too, so that the rim of a stone is climbed, not bumped.
        if let Some(floor) = collision.ground(feet, STEP) {
            if feet.y <= floor {
                feet.y = floor;
                hopper.rising = 0.0;
                hopper.grounded = true;
            }
        }
    }
    if feet.y < DROWNED {
        audio.play(sounds.splash, 255);
        run.splashes += 1;
        feet = run.start;
        hopper.rising = 0.0;
    }
    at.translation = feet;
    // Face the way it goes (the character faces −z), and stretch a little with the jump.
    if step.length_squared() > 0.0 {
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, step.normalize());
        at.rotation = at.rotation.slerp(facing, (12.0 * dt).min(1.0));
    }
    let stretch = (hopper.rising * 0.03).clamp(-0.2, 0.25);
    at.scale = Vec3::new(1.0 - stretch * 0.5, 1.0 + stretch, 1.0 - stretch * 0.5);
}

/// Takes the gems the hopper reaches, and notices the goal.
fn collect(
    mut commands: Commands,
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    hoppers: Query<&Transform, With<Hopper>>,
    gems: Query<(Entity, &GlobalTransform, &Properties), With<PropSpawn>>,
) {
    let Ok(hopper) = hoppers.single() else { return };
    let middle = hopper.translation + Vec3::Y * WAIST;
    for (marker, at, properties) in &gems {
        if properties.has("Pickup") && at.translation().distance(middle) < REACH {
            // The gem is the marker's child: it goes with it.
            commands.entity(marker).despawn();
            run.gems += 1;
            audio.play(sounds.gem, 230);
        }
    }
    if !run.finished && hopper.translation.distance(run.goal) < 1.4 {
        run.finished = true;
        audio.play(sounds.done, 255);
    }
}

/// Keeps the camera behind and above the hopper.
fn follow(
    time: Res<Time>,
    hoppers: Query<&Transform, (With<Hopper>, Without<FollowCamera>)>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
    let (Ok(hopper), Ok(mut camera)) = (hoppers.single(), cameras.single_mut()) else {
        return;
    };
    let wanted = hopper.translation + CAMERA;
    camera.translation = camera
        .translation
        .lerp(wanted, (4.0 * time.delta_secs()).min(1.0));
    let from = camera.translation;
    *camera = Transform::from_translation(from).looking_at(from - CAMERA + Vec3::Y, Vec3::Y);
}

/// Rewrites the line of text ten times a second.
fn hud(stats: Res<FrameStats>, run: Res<Run>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let (seconds, tenths) = (run.seconds as u32, (run.seconds * 10.0) as u32 % 10);
    text.text = if run.finished {
        format!(
            "ACROSS IN {seconds}.{tenths} S WITH {} OF {GEMS} GEMS - START: AGAIN",
            run.gems
        )
    } else {
        format!(
            "GEMS {}/{GEMS}   SPLASHES {}   {seconds}.{tenths} S",
            run.gems, run.splashes
        )
    };
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    run: Option<Res<Run>>,
    hoppers: Query<(&Transform, &Hopper)>,
    gems: Query<&Properties, With<PropSpawn>>,
    turning: Query<&Rotate>,
    cameras: Query<&Camera3d>,
    mut highest: Local<f32>,
) {
    let Some(run) = run else { return };
    let hopper = hoppers.single().ok();
    if let Some((at, _)) = hopper {
        *highest = highest.max(at.translation.y);
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    println!(
        "frame {}: {} gems, {} splashes, hopper at {:?}, highest {:.2}, {} triangles, work {} us",
        stats.frame,
        run.gems,
        run.splashes,
        hopper.map(|(at, _)| at.translation),
        *highest,
        stats.triangles,
        stats.work_micros
    );
    t.check(
        "the level has its 19 objects",
        scenes.object_count(run.level) == 19 && scenes.object_count(run.hopper) == 7,
    );
    // The start is the object marked SpawnPoint: 0.8 m this side of the bank's middle.
    t.check(
        "the hopper started on the spawn point",
        (run.start - Vec3::new(0.0, 0.0, 0.8)).length() < 0.001,
    );
    let collision: Option<&Collision> = scenes.collision(run.level);
    // COL_Pond: four eight-sided stones of 28 triangles and two banks of 12.
    t.check(
        "the level's collision came with it",
        collision.is_some_and(|c| c.len() == 4 * 28 + 2 * 12),
    );
    if let Some(collision) = collision {
        t.check(
            "the bank is under the start, the water is not ground",
            collision.ground(run.start + Vec3::Y * WAIST, 0.0) == Some(0.0)
                && collision.ground(Vec3::new(6.0, 1.0, -6.0), 0.0).is_none(),
        );
        // The far bank's near wall is at z = −17: a ball 0.2 m from it is pushed out
        // to its radius.
        let pushed = collision.push_out(Vec3::new(0.0, 0.5, -16.8), RADIUS);
        t.check(
            "the far bank's wall pushes back",
            (pushed.z - (-17.0 + RADIUS)).abs() < 0.01,
        );
        // The first stone's top is 0.3 m up: feet 0.2 m below it are within a step of
        // it, feet a metre lower are not.
        let over_stone = Vec3::new(0.0, 0.1, -4.6);
        let top = |floor: Option<f32>| floor.is_some_and(|floor| (floor - 0.3).abs() < 0.001);
        t.check(
            "a ledge within a step counts as floor",
            top(collision.ground(over_stone, STEP))
                && !top(collision.ground(over_stone - Vec3::Y, STEP)),
        );
    }
    t.check("the script jumps", *highest > 1.0);
    t.check(
        "the script takes gems, and a taken gem is gone",
        run.gems >= 2 && gems.iter().filter(|p| p.has("Pickup")).count() as u32 == GEMS - run.gems,
    );
    t.check(
        "the hopper is out of the water",
        hopper.is_some_and(|(at, _)| at.translation.y > DROWNED),
    );
    // The beacon's vane and every gem still there turn by their Rotate properties.
    t.check(
        "Rotate properties arrived, on the level and inside the prop",
        turning.iter().count() as u32 == 1 + GEMS - run.gems,
    );
    t.check(
        "only the following camera is in use",
        cameras.iter().count() == 1,
    );
    let snap = Snapshot::take(&display.screen);
    t.check("sky above the pond", snap.pixel(6, 6) == SKY.pixel());
    t.report(); // the test runner stops here; the game goes on, in your hands
}
