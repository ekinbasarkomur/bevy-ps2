//! The debugging tools, on a small level made in code.
//!
//! - **debug drawing** ([`DebugDraw`](bevy_ps2::DebugDraw)): a line, a box, a ball, a
//!   cross, a dot, a grid, a ray and a label in the world, and a line and a frame in
//!   2D; over everything, or hidden by what is nearer;
//! - **colliders, triggers and the level's collision** shown by a flag;
//! - **the overlay** ([`DebugOverlay`](bevy_ps2::DebugOverlay)): frame time bars and
//!   counts;
//! - **a camera to fly round with** ([`FlyCamera`](bevy_ps2::FlyCamera));
//! - **pause, single frames and slow motion** ([`DebugTime`](bevy_ps2::DebugTime)).
//!
//! All of it comes from `DebugPlugin`, which this example adds because its `debug`
//! feature is on by default. Built without it (`--no-default-features`), the same level
//! is drawn with none of the tools in the program.
//!
//! SELECT + L1 + R1: the overlay. SELECT + L1 + □: colliders. SELECT + L2 + R2: the fly
//! camera (left stick moves, right stick looks, L1 and R1 down and up, R2 faster).
//! SELECT + START: pause. SELECT + d-pad right: one frame. SELECT + d-pad down: slow
//! motion.
//!
//! (Keyboard, on the web and in the PC's window: Tab is SELECT, Enter START, Q and E
//! L1 and R1, the right and left mouse buttons L2 and R2, C □, the arrows the d-pad;
//! W A S D move the fly camera and the mouse turns it.)
//!
//! On the console and in the tests, for the first frames a recording presses those for
//! you, so that the automatic checks see the same thing on every machine (`script.rs`).
//! In the PC's window and on the web page the tools are the player's from the start; F1
//! (or "Play by itself" on the page) starts it again with the recording. After the
//! recording, or from the start without it, a yellow cross moves across the level by the
//! game's clock: something to pause, step and slow.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, ClearColor, Collider, Collision, Color, Mesh, Mesh3d, Meshes, Ps2Plugin, Scenes,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::println;

#[cfg(feature = "debug")]
mod script;

ps2_rt::entry!(main);

const SKY: Color = Color(120, 160, 210);
/// The boxes of the level: (low corner, high corner, colour). The ground, and a wall.
const BLOCKS: [(Vec3, Vec3, Color); 2] = [
    (
        Vec3::new(-10.0, -0.5, -10.0),
        Vec3::new(10.0, 0.0, 10.0),
        Color(90, 140, 90),
    ),
    (WALL.0, WALL.1, Color(150, 120, 100)),
];
const WALL: (Vec3, Vec3) = (Vec3::new(2.0, 0.0, -1.0), Vec3::new(6.0, 2.5, -0.5));
/// Where the game's camera is, and what it looks at.
const EYE: Vec3 = Vec3::new(0.0, 5.0, 11.0);
const LOOK_AT: Vec3 = Vec3::new(0.0, 0.8, 0.0);
/// A crate with a box for a collider, a ball, and a trigger to walk into.
const CRATE: Vec3 = Vec3::new(-1.0, 0.5, 2.0);
const CRATE_HALF: Vec3 = Vec3::splat(0.5);
const BALL: Vec3 = Vec3::new(-4.0, 1.0, 0.0);
const BALL_RADIUS: f32 = 1.0;
const DOOR: Vec3 = Vec3::new(0.0, 1.0, -4.0);
const DOOR_HALF: Vec3 = Vec3::new(1.5, 1.0, 1.0);
/// Metres a second the [`Mover`] goes: by the game's clock, so it stops when that does.
const MOVER_SPEED: f32 = 2.0;
/// The frame whose picture the build without the tools prints the checksum of, and the
/// build with them compares its own with: nothing has been drawn over the level yet.
const BARE_FRAME: u32 = 4;

/// The level's camera.
#[derive(Component)]
struct GameCamera;

/// Something that moves by the game's clock. It is not drawn.
#[derive(Component)]
struct Mover;

/// What the game's clock has done so far.
#[derive(Resource, Default)]
struct Clock {
    /// Frames in which the game's clock moved on.
    frames: u32,
}

fn main() {
    println!("debugs");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Clock>()
        .add_systems(Startup, setup)
        .add_systems(Update, tick);
    #[cfg(feature = "debug")]
    script::add(&mut app);
    #[cfg(not(feature = "debug"))]
    app.add_systems(First, bare);
    app.run();
}

/// The twelve triangles of a box from `low` to `high`, corners anticlockwise from outside.
fn block(low: Vec3, high: Vec3) -> [[Vec3; 3]; 12] {
    let corner = |i: usize| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    };
    const FACES: [[usize; 4]; 6] = [
        [1, 3, 7, 5],
        [0, 4, 6, 2],
        [2, 6, 7, 3],
        [0, 1, 5, 4],
        [4, 5, 7, 6],
        [0, 2, 3, 1],
    ];
    let mut triangles = [[Vec3::ZERO; 3]; 12];
    for (n, face) in FACES.iter().enumerate() {
        triangles[n * 2] = [corner(face[0]), corner(face[1]), corner(face[2])];
        triangles[n * 2 + 1] = [corner(face[0]), corner(face[2]), corner(face[3])];
    }
    triangles
}

fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>, mut meshes: ResMut<Meshes>) {
    // The level: every box is a mesh to see and twelve triangles to bump into.
    let mut triangles = Vec::new();
    for (low, high, color) in BLOCKS {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    scenes.add_collision(Collision::from_triangles(triangles));

    // Three colliders: a crate (a box), a ball nobody sees, and a trigger.
    let crate_mesh = meshes.add(Mesh::cuboid(CRATE_HALF * 2.0));
    commands.spawn((
        Mesh3d::new(crate_mesh, Color(200, 160, 80)),
        Collider::cuboid(CRATE_HALF),
        Transform::from_translation(CRATE),
    ));
    commands.spawn((
        Collider::sphere(BALL_RADIUS),
        Transform::from_translation(BALL),
    ));
    commands.spawn((
        Collider::cuboid(DOOR_HALF).as_trigger(),
        Transform::from_translation(DOOR),
    ));
    commands.spawn((Mover, Transform::IDENTITY));

    commands.spawn((
        GameCamera,
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 80.0,
        },
        Transform::from_translation(EYE).looking_at(LOOK_AT, Vec3::Y),
    ));
}

/// The game's own part: something moves, by the game's clock.
fn tick(time: Res<Time>, mut clock: ResMut<Clock>, mut movers: Query<&mut Transform, With<Mover>>) {
    if time.delta_secs() > 0.0 {
        clock.frames += 1;
    }
    for mut mover in &mut movers {
        mover.translation.x += MOVER_SPEED * time.delta_secs();
    }
}

/// Without the tools: the checksum of the level's picture, and nothing else.
#[cfg(not(feature = "debug"))]
fn bare(stats: Res<bevy_ps2::FrameStats>, display: Res<bevy_ps2::Display>) {
    if stats.frame != BARE_FRAME + 1 || !bevy_ps2::self_play() {
        return;
    }
    let crc = ps2_gs::readback::Snapshot::take(&display.screen).crc32();
    println!("the level without the debugging tools: crc32 = {crc:#010x}");
    let mut t = ps2_rt::test::Checks::new();
    t.check("the level was drawn", stats.triangles > 20);
    t.finish();
}
