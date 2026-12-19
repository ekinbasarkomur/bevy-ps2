//! Sweeps: collision questions for things that move, on a small level made in code.
//!
//! - **a ball swept** ([`Collision::sweep_ball`]): it flies round the level at waist
//!   height and bounces off whatever it meets. Each frame it asks "where do I first
//!   touch something on the way from here to where I want to be?" and goes no further,
//!   so it never passes through a wall however fast it goes ([`bounce`]);
//! - **a capsule swept** ([`Collision::sweep_capsule`]): an upright body that walks
//!   and slides along walls, and is stopped by a step it has no legs to climb and by a
//!   beam too low for its head ([`walk`]). This is the "collide and slide" a character
//!   controller is made of;
//! - **the nearest surface and overlaps** ([`Collision::closest_point`],
//!   [`Collision::overlap_capsule`]): "how far is the wall?" and "is there room to
//!   stand up here?" ([`checks`]);
//! - **what the questions cost** ([`CollisionStats`]): the cells and triangles they
//!   looked at this frame, on the screen;
//! - **debug drawing** (with the `debug` feature, on by default): the level's triangles
//!   near each shape, and where each sweep stopped, through
//!   [`DebugDraw`](bevy_ps2::DebugDraw).
//!
//! Left stick or d-pad: walk the capsule. (Keyboard, on the web and in the PC's window:
//! W A S D or arrows.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and a script walks the capsule, so that the automatic checks see the same
//! thing on every machine. In the PC's window and on the web page the capsule is the
//! player's from the start; F1 (or "Play by itself" on the page) starts the script.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Collision, CollisionStats, Color, Display, FrameStats, Mesh, Mesh3d,
    Meshes, Ps2Plugin, SweepHit, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 215);
/// Seconds a frame. The moves are worked out with this rather than the clock, so that
/// every machine moves the same.
const STEP: f32 = 0.02;
/// The ball: its size, where it starts, and its speed (metres a second; fast enough
/// to cross a wall's thickness many times over in one frame).
const BALL_RADIUS: f32 = 0.4;
const BALL_START: Vec3 = Vec3::new(1.0, 0.9, 0.0);
const BALL_VELOCITY: Vec3 = Vec3::new(9.0, 0.0, -6.5);
/// The capsule: a ball of `CAPSULE_RADIUS` round an upright segment `CAPSULE_HALF` above
/// and below its middle: 1.8 m tall, standing on the ground.
const CAPSULE_RADIUS: f32 = 0.35;
const CAPSULE_HALF: f32 = 0.55;
const CAPSULE_START: Vec3 = Vec3::new(0.0, 0.91, -2.0);
/// Metres a second.
const WALK_SPEED: f32 = 3.0;
/// The corners the script walks to, as (x, z): into the step, then under the beam.
const PATH: [(Vec2, u32); 3] = [
    (Vec2::new(-4.0, -2.0), 80),
    (Vec2::new(-4.0, 3.0), 170),
    (Vec2::new(1.0, 2.5), CHECK_FRAME),
];
/// A move stops this far short of a surface, so the next frame's sweep starts outside it.
const SKIN: f32 = 0.002;
const CHECK_FRAME: u32 = 300;

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 8] = [
    // The ground.
    (
        Vec3::new(-8.0, -0.5, -8.0),
        Vec3::new(8.0, 0.0, 8.0),
        Color(100, 150, 95),
    ),
    // A wall across the back.
    (
        Vec3::new(-6.0, 0.0, -4.3),
        Vec3::new(6.0, 2.5, -4.0),
        Color(150, 120, 100),
    ),
    // A pillar.
    (
        Vec3::new(3.5, 0.0, -1.5),
        Vec3::new(4.5, 2.0, -0.5),
        Color(170, 160, 150),
    ),
    // A step, 0.3 m high.
    (
        Vec3::new(-6.0, 0.0, 1.0),
        Vec3::new(-2.0, 0.3, 4.0),
        Color(175, 175, 165),
    ),
    // A beam 1.4 m above the ground, held up by nothing.
    (
        Vec3::new(-1.0, 1.4, 2.0),
        Vec3::new(3.0, 1.7, 3.0),
        Color(130, 100, 80),
    ),
    // Low walls at the front and the sides, so the ball stays in.
    (
        Vec3::new(-6.0, 0.0, 6.0),
        Vec3::new(6.0, 1.5, 6.3),
        Color(150, 120, 100),
    ),
    (
        Vec3::new(-6.3, 0.0, -4.3),
        Vec3::new(-6.0, 1.5, 6.3),
        Color(150, 120, 100),
    ),
    (
        Vec3::new(6.0, 0.0, -4.3),
        Vec3::new(6.3, 1.5, 6.3),
        Color(150, 120, 100),
    ),
];

/// The level's collision.
#[derive(Resource)]
struct Level(Collision);

#[derive(Component)]
struct Ball {
    velocity: Vec3,
}

#[derive(Component)]
struct Walker;

#[derive(Component)]
struct Hud;

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    bounces: u32,
    /// Frames on which either shape ended a move overlapping the level: must stay 0.
    ball_inside: u32,
    walker_inside: u32,
    /// Frames on which the walker's sweep was stopped by the step and by the beam.
    held_by_step: u32,
    held_by_beam: u32,
    corner: usize,
    /// This frame's collision work, and the most of any frame.
    work: CollisionStats,
    most_triangles: u32,
    /// The last place each sweep stopped, for drawing.
    ball_hit: Option<SweepHit>,
    walker_hit: Option<SweepHit>,
}

fn main() {
    println!("sweeps");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (bounce, walk, count, hud).chain())
        .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, draw.after(count));
    }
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

fn triangles() -> Vec<[Vec3; 3]> {
    BLOCKS
        .iter()
        .flat_map(|&(low, high, _)| block(low, high))
        .collect()
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    for (low, high, color) in BLOCKS {
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    commands.insert_resource(Level(Collision::from_triangles(triangles())));
    let ball = meshes.add(Mesh::sphere(BALL_RADIUS, 6, 10));
    commands.spawn((
        Ball {
            velocity: BALL_VELOCITY,
        },
        Mesh3d::new(ball, Color(240, 90, 70)),
        Transform::from_translation(BALL_START),
    ));
    // The capsule is drawn as a box as tall and wide as it is.
    let body = meshes.add(Mesh::cuboid(Vec3::new(
        CAPSULE_RADIUS * 2.0,
        (CAPSULE_HALF + CAPSULE_RADIUS) * 2.0,
        CAPSULE_RADIUS * 2.0,
    )));
    commands.spawn((
        Walker,
        Mesh3d::new(body, Color(240, 200, 60)),
        Transform::from_translation(CAPSULE_START),
    ));
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(0.0, 11.0, 12.0).looking_at(Vec3::new(0.0, 0.0, 0.5), Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// The ball: sweep the whole frame's move; where it touches, stop there, turn the
/// velocity about the surface's direction (a bounce), and carry on with what is left
/// of the move. Three tries a frame are plenty.
fn bounce(
    level: Res<Level>,
    mut story: ResMut<Story>,
    mut balls: Query<(&mut Transform, &mut Ball)>,
) {
    let Ok((mut at, mut ball)) = balls.single_mut() else {
        return;
    };
    let mut left = STEP;
    for _ in 0..3 {
        let (from, to) = (at.translation, at.translation + ball.velocity * left);
        let Some(hit) = level.0.sweep_ball(from, to, BALL_RADIUS) else {
            at.translation = to;
            break;
        };
        // Up to the touch, less a hair.
        let travelled = (hit.distance - SKIN).max(0.0);
        at.translation = from + (to - from).normalize_or_zero() * travelled;
        // Flat bounces only: it flies at one height.
        let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        let into = ball.velocity.dot(normal);
        ball.velocity -= normal * (2.0 * into);
        left *= 1.0 - hit.time;
        story.bounces += 1;
        story.ball_hit = Some(hit);
    }
    story.ball_inside += level.0.overlap_ball(at.translation, BALL_RADIUS - SKIN) as u32;
}

/// The capsule: where the stick (or the script) wants to go, swept; at a touch, stop
/// there and slide: take the part of the move that goes into the surface away, and
/// sweep what is left. This is how a character controller keeps out of walls.
fn walk(
    stats: Res<FrameStats>,
    level: Res<Level>,
    gamepads: Query<&Gamepad>,
    mut story: ResMut<Story>,
    mut walkers: Query<&mut Transform, With<Walker>>,
) {
    let Ok(mut at) = walkers.single_mut() else {
        return;
    };
    let mut wish = Vec2::ZERO;
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: towards each corner of the path until its frame.
        while story.corner < PATH.len() && stats.frame >= PATH[story.corner].1 {
            story.corner += 1;
        }
        if let Some(&(corner, _)) = PATH.get(story.corner) {
            let way = corner - Vec2::new(at.translation.x, at.translation.z);
            if way.length() > 0.05 {
                wish = way.normalize();
            }
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        let mut stick = gamepad.left_stick();
        if stick.length_squared() < 0.04 {
            stick = gamepad.dpad();
        }
        // Up on the stick is away from the camera.
        wish = Vec2::new(stick.x, -stick.y).clamp_length_max(1.0);
    }
    let mut motion = Vec3::new(wish.x, 0.0, wish.y) * WALK_SPEED * STEP;
    for _ in 0..3 {
        if motion.length_squared() < 1e-10 {
            break;
        }
        let from = at.translation;
        let Some(hit) = level
            .0
            .sweep_capsule(from, from + motion, CAPSULE_RADIUS, CAPSULE_HALF)
        else {
            at.translation = from + motion;
            break;
        };
        at.translation = from + motion.normalize_or_zero() * (hit.distance - SKIN).max(0.0);
        // What stopped it: the step's riser is at z = 1 below 0.3 m, the beam's
        // underside and sides are above 1.4 m.
        if hit.point.y <= 0.3 + 1e-3 && hit.normal.y.abs() < 0.5 {
            story.held_by_step += 1;
        } else if hit.point.y >= 1.4 - 1e-3 {
            story.held_by_beam += 1;
        }
        story.walker_hit = Some(hit);
        // Slide: what is left of the move, less its part into the surface (along the
        // ground only: the capsule neither climbs nor sinks).
        let rest = motion * (1.0 - hit.time);
        let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        motion = rest - normal * rest.dot(normal).min(0.0);
    }
    story.walker_inside +=
        level
            .0
            .overlap_capsule(at.translation, CAPSULE_RADIUS - SKIN, CAPSULE_HALF) as u32;
}

/// This frame's share of the collision work, from the running totals.
fn count(mut story: ResMut<Story>, mut last: Local<CollisionStats>) {
    let now = CollisionStats::total();
    story.work = now.since(*last);
    story.most_triangles = story.most_triangles.max(story.work.triangles);
    *last = now;
}

fn hud(stats: Res<FrameStats>, story: Res<Story>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    text.text = format!(
        "BOUNCES {}   QUERIES {}  CELLS {}  TRIANGLES {}",
        story.bounces, story.work.queries, story.work.cells, story.work.triangles
    );
}

/// The level near each shape, the shapes, and where their sweeps last stopped.
#[cfg(feature = "debug")]
fn draw(
    level: Res<Level>,
    story: Res<Story>,
    mut debug: ResMut<bevy_ps2::DebugDraw>,
    balls: Query<&Transform, With<Ball>>,
    walkers: Query<&Transform, With<Walker>>,
) {
    let near = Color(120, 220, 255);
    for at in &balls {
        debug.collision_near(&level.0, at.translation, 1.5, near);
    }
    for at in &walkers {
        debug.collision_near(&level.0, at.translation, 1.5, near);
        debug.capsule(
            at.translation,
            CAPSULE_RADIUS,
            CAPSULE_HALF,
            Color(255, 255, 255),
        );
    }
    if let Some(hit) = &story.ball_hit {
        debug.sweep_hit(hit, BALL_RADIUS, 0.0, Color(255, 120, 100));
    }
    if let Some(hit) = &story.walker_hit {
        debug.sweep_hit(hit, CAPSULE_RADIUS, CAPSULE_HALF, Color(255, 230, 90));
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    level: Option<Res<Level>>,
    story: Res<Story>,
    walkers: Query<&Transform, With<Walker>>,
) {
    let Some(level) = level else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let level = &level.0;
    let mut t = Checks::new();
    let walker = walkers.single().map(|at| at.translation).ok();
    println!(
        "frame {}: {} bounces, walker at {:?}, held by the step {} times and by the beam {}, \
         this frame's collision work {:?} (most triangles in a frame {}), work {} us",
        stats.frame,
        story.bounces,
        walker,
        story.held_by_step,
        story.held_by_beam,
        story.work,
        story.most_triangles,
        stats.work_micros
    );

    // What happened while it ran.
    t.check(
        "the ball bounced round the level and never went into it",
        story.bounces >= 8 && story.ball_inside == 0,
    );
    t.check(
        "the walker was held by the step and by the beam, and never went into anything",
        story.held_by_step >= 20 && story.held_by_beam >= 20 && story.walker_inside == 0,
    );
    t.check(
        "the walker slid along the beam and ended against it, its feet where they were",
        walker.is_some_and(|at| {
            (at.x - 1.0).abs() < 0.05
                && (at.z - (2.0 - CAPSULE_RADIUS)).abs() < 0.01
                && at.y == 0.91
        }),
    );
    t.check(
        "the questions were counted",
        story.work.queries >= 2 && story.work.cells >= 2 && story.most_triangles > 0,
    );

    // Single questions, whose answers are known.
    let ball = level.sweep_ball(Vec3::new(-3.0, 1.0, 3.0), Vec3::new(-3.0, 1.0, -10.0), 0.4);
    t.check(
        "a ball sent at the wall stops a radius short of it, facing back",
        ball.is_some_and(|hit| {
            (hit.centre - Vec3::new(-3.0, 1.0, -3.6)).length() < 1e-3
                && (hit.distance - 6.6).abs() < 1e-3
                && (hit.point.z + 4.0).abs() < 1e-4
                && (hit.normal - Vec3::Z).length() < 1e-4
        }),
    );
    let fast = level.sweep_ball(Vec3::new(0.0, 1.0, 40.0), Vec3::new(0.0, 1.0, -60.0), 0.1);
    t.check(
        "a ball 100 m in one move does not pass through the walls",
        fast.is_some_and(|hit| (hit.centre.z - 6.4).abs() < 1e-3),
    );
    let step = level.sweep_capsule(
        Vec3::new(-4.0, 0.91, -2.0),
        Vec3::new(-4.0, 0.91, 3.0),
        CAPSULE_RADIUS,
        CAPSULE_HALF,
    );
    t.check(
        "a capsule meets the step with its bottom; a ball at its middle passes over",
        // The bottom of the capsule is a ball whose middle is 0.06 m above the step's
        // edge: it touches the edge a little round from its front.
        step.is_some_and(|hit| {
            let reach = ps2_rt::float::sqrt(CAPSULE_RADIUS * CAPSULE_RADIUS - 0.06 * 0.06);
            (hit.centre.z - (1.0 - reach)).abs() < 1e-3
                && (hit.point - Vec3::new(-4.0, 0.3, 1.0)).length() < 1e-4
                && hit.normal.z < -0.98
                && hit.normal.y > 0.0
        }) && level
            .sweep_ball(
                Vec3::new(-4.0, 0.91, -2.0),
                Vec3::new(-4.0, 0.91, 3.0),
                CAPSULE_RADIUS,
            )
            .is_none(),
    );
    let rise = level.sweep_capsule(
        Vec3::new(1.0, 0.66, 2.5),
        Vec3::new(1.0, 2.0, 2.5),
        CAPSULE_RADIUS,
        0.3,
    );
    t.check(
        "a crouched capsule standing up under the beam meets its underside",
        rise.is_some_and(|hit| {
            (hit.centre.y - (1.4 - 0.3 - CAPSULE_RADIUS)).abs() < 1e-3
                && (hit.normal + Vec3::Y).length() < 1e-4
        }),
    );
    t.check(
        "under the beam there is room to crouch but not to stand",
        level.overlap_capsule(Vec3::new(1.0, 0.91, 2.5), CAPSULE_RADIUS, CAPSULE_HALF)
            && !level.overlap_capsule(Vec3::new(1.0, 0.66, 2.5), CAPSULE_RADIUS, 0.3),
    );
    let near = level.closest_point(Vec3::new(4.0, 1.2, 0.3), 2.0);
    t.check(
        "the nearest surface to a point beside the pillar is the pillar's face",
        near.is_some_and(|near| {
            (near.point - Vec3::new(4.0, 1.2, -0.5)).length() < 1e-4
                && (near.distance - 0.8).abs() < 1e-4
                && (near.normal - Vec3::Z).length() < 1e-4
        }) && level.closest_point(Vec3::new(0.0, 5.0, 0.0), 2.0).is_none(),
    );
    // The same level with cells the size the converter would choose: the same answers.
    let all = triangles();
    let cell = Collision::suggested_cell(&all);
    let other = Collision::from_triangles_with_cell(all, cell);
    t.check(
        "with another cell size the answers are the same",
        other.cell_size() == cell
            && other.sweep_ball(Vec3::new(-3.0, 1.0, 3.0), Vec3::new(-3.0, 1.0, -10.0), 0.4)
                == ball
            && other.sweep_capsule(
                Vec3::new(-4.0, 0.91, -2.0),
                Vec3::new(-4.0, 0.91, 3.0),
                CAPSULE_RADIUS,
                CAPSULE_HALF,
            ) == step,
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the capsule is yours from now on
}
