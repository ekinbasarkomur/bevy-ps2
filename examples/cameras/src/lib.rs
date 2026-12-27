//! Cameras: every kind the engine has, around one character and one wall.
//!
//! - **a follow camera** ([`FollowCamera`]): behind and above the character, swung
//!   round it by the right stick, and kept out of the wall: when the character walks
//!   behind the wall the camera comes forward to this side of it;
//! - **a fixed camera** ([`FixedCamera`]) in a corner, which turns to watch;
//! - **a rail camera** ([`RailCamera`]) that slides along three points;
//! - **first person** ([`FirstPerson`]): a camera at the character's eyes;
//! - **which one is used** ([`CameraPriority`]) and **a glide** to it ([`CameraBlend`]);
//! - **a shake** ([`CameraShake`]);
//! - **a marker and a name over the character's head** ([`View::world_to_screen`]) and
//!   **a ray from the screen into the world** ([`View::screen_to_ray`]).
//!
//! The level is made in code: its collision is handed to the engine with
//! [`Scenes::add_collision`], so the follow camera can be told about it.
//!
//! Left stick: walk. Right stick: look round. △: the next camera. ✕: shake.
//! (Keyboard, on the web and in the PC's window: W A S D or arrows walk, the mouse
//! looks round, F is △, Space is ✕.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script walks,
//! turns the stick, changes camera and shakes, so that the automatic checks see the same
//! thing on every machine. In the PC's window and on the web page the controller is the
//! player's from the start; F1 (or "Play by itself" on the page) starts it again with
//! the script.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera3d, CameraBlend, CameraPriority, CameraShake, Character, ClearColor, Collision, Color,
    Controllers, DeadZone, Display, FirstPerson, FixedCamera, FollowCamera, FrameStats, Mesh,
    Mesh3d, Meshes, Port, Ps2Plugin, Quad, RailCamera, Recording, SceneId, Scenes, Swing, Text,
    View,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{float::atan2, println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(140, 180, 220);
/// Metres a second.
const SPEED: f32 = 4.0;
/// The follow camera: this far behind the character and this far above its feet.
const BACK: f32 = 6.5;
const UP: f32 = 3.4;
/// The boxes of the level: (low corner, high corner, colour). The ground, and a wall.
const BLOCKS: [(Vec3, Vec3, Color); 2] = [
    (
        Vec3::new(-14.0, -0.5, -14.0),
        Vec3::new(14.0, 0.0, 14.0),
        Color(96, 150, 90),
    ),
    (
        Vec3::new(-2.0, 0.0, 0.0),
        Vec3::new(6.0, 4.0, 0.5),
        Color(150, 120, 100),
    ),
];
/// Where the character starts, and the corners the script walks it to, as (x, z):
/// round the end of the wall and along the back of it.
const START: Vec3 = Vec3::new(-5.0, 0.0, 5.0);
const PATH: [Vec2; 2] = [Vec2::new(-5.0, -2.5), Vec2::new(2.0, -2.5)];
/// The hat: a small cube above the character's head, in a colour nothing else has.
const HAT: Vec3 = Vec3::new(0.0, 1.45, 0.0);
const HAT_SIZE: f32 = 0.06;
const HAT_COLOR: Color = Color(255, 0, 255);
/// The marker drawn over it in 2D.
const MARK_COLOR: Color = Color(0, 255, 255);
const MARK_SIZE: f32 = 4.0;
/// Where the fixed camera is.
const CORNER: Vec3 = Vec3::new(-8.0, 5.0, -8.0);
/// The rail camera's rail.
const RAIL: [Vec3; 3] = [
    Vec3::new(-10.0, 5.0, -9.0),
    Vec3::new(0.0, 6.0, -11.0),
    Vec3::new(10.0, 5.0, -9.0),
];
/// A point of the ground the pick ray is sent to.
const SPOT: Vec3 = Vec3::new(1.0, 0.0, -1.5);
/// The script: by `MARK_FRAME` the walk is over and the camera has settled; from
/// `STICK_FRAME` the right stick is held to the right for `STICK_FRAMES`; at
/// `SWITCH_FRAME` the fixed camera takes over; at `SHAKE_FRAME` it is shaken; the
/// checks are reported at `CHECK_FRAME`. The numbers are frames at 50 Hz; [`frame_of`]
/// gives the frame at the same moment on a 60 Hz screen, because the walk, the cameras
/// and the blends go by seconds.
const MARK_FRAME: u32 = 250;
const STICK_FRAME: u32 = 252;
const STICK_FRAMES: u32 = 40;
const SWITCH_FRAME: u32 = 320;
const SHAKE_FRAME: u32 = 430;
const CHECK_FRAME: u32 = 560;

/// The frame at which a moment of the script comes, on a screen of `hz` frames a second.
fn frame_of(frame_at_50: u32, hz: u32) -> u32 {
    frame_at_50 * hz / 50
}

#[derive(Resource)]
struct Level(SceneId);

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Mark;

#[derive(Component)]
struct NameTag;

#[derive(Component)]
struct Hud;

/// The four cameras, and which is in use.
#[derive(Resource)]
struct Cameras {
    all: [Entity; 4],
    current: usize,
}

const NAMES: [&str; 4] = ["FOLLOW", "FIXED", "RAIL", "FIRST PERSON"];
const FOLLOW: usize = 0;
const FIXED: usize = 1;
const RAIL_CAMERA: usize = 2;
const FIRST: usize = 3;

/// What has happened so far, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// Which corner of [`PATH`] the script is walking to.
    corner: usize,
    /// Where the marker was put, in 2D coordinates.
    mark: Option<Vec2>,
    /// Frames on which the camera was nearer than it wants to be, and on which
    /// something was between it and the character's head.
    pulled: u32,
    blocked: u32,
    /// Checks made on the way, each on the frame it is about.
    results: Vec<(&'static str, bool)>,
    /// During the blend: the view was strictly between the two cameras.
    between: bool,
    /// During the shake: the furthest the view was from the camera, and whether the
    /// camera's own `Transform` ever changed.
    shaken: f32,
    camera_moved: bool,
    fixed_at: Option<Transform>,
}

fn main() {
    println!("cameras");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (direct, walk, mark, hud).chain())
        .add_systems(First, checks)
        .run();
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

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut meshes: ResMut<Meshes>,
    mut controllers: ResMut<Controllers>,
    display: Res<Display>,
) {
    // A stick that nobody touches does not rest at exactly zero, and without a dead zone
    // the cameras that a stick turns would drift for as long as the game runs.
    controllers.set_dead_zone(Port::ONE, DeadZone::new(0.2, 0.95));

    // The level: every box is a mesh to see and twelve triangles to bump into. Handing
    // the triangles to `Scenes` gives them a `SceneId`, as a level from Blender has.
    let mut triangles = Vec::new();
    for (low, high, color) in BLOCKS {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let level = scenes.add_collision(Collision::from_triangles(triangles));
    commands.insert_resource(Level(level));

    // The character: its transform is where its feet are.
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.5, 1.2, 0.5)));
    let hat = meshes.add(Mesh::cube(HAT_SIZE));
    let mut hat = Mesh3d::new(hat, HAT_COLOR);
    hat.unlit = true;
    let player = commands
        .spawn((
            Player,
            Character::default(),
            Transform::from_translation(START),
        ))
        .with_child((
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.6, 0.0),
        ))
        .with_child((hat, Transform::from_translation(HAT)))
        .id();

    // 1. The follow camera. It is spawned first, so it is the one in use until
    //    another is given a higher `CameraPriority`.
    let follows = FollowCamera::new(player)
        .at(BACK, UP)
        .swing(Swing::Fixed)
        .stick(Port::ONE)
        .walls(level);
    let lens = Camera3d {
        fov_degrees: 60.0,
        near: 0.3,
        far: 70.0,
    };
    let glide = CameraBlend::new(1.0);
    let follow = commands
        .spawn((
            lens,
            follows,
            glide,
            CameraShake::default(),
            Transform::from_translation(START + Vec3::new(0.0, UP, BACK)),
        ))
        .id();
    // 2. The fixed camera in a corner: a narrower view, so the blend changes that too.
    let fixed = commands
        .spawn((
            Camera3d {
                fov_degrees: 40.0,
                ..lens
            },
            FixedCamera::new(player),
            glide,
            CameraShake::default(),
            Transform::from_translation(CORNER),
        ))
        .id();
    // 3. The rail camera.
    let rail = commands
        .spawn((
            lens,
            RailCamera::new(player, &RAIL),
            glide,
            CameraShake::default(),
            Transform::from_translation(RAIL[0]),
        ))
        .id();
    // 4. First person: a child of the character, at its eyes.
    let first = commands
        .spawn((
            lens,
            FirstPerson::new(Port::ONE),
            glide,
            CameraShake::default(),
            Transform::from_xyz(0.0, 1.6, 0.0),
            ChildOf(player),
        ))
        .id();
    commands.insert_resource(Cameras {
        all: [follow, fixed, rail, first],
        current: FOLLOW,
    });

    // 2D: the marker and the name over the head, and a line of help.
    commands.spawn((
        Mark,
        Quad {
            size: Vec2::splat(MARK_SIZE),
            color: MARK_COLOR,
        },
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
    commands.spawn((
        NameTag,
        Text::new("HERO", 1, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 3.0),
    ));
}

/// The script's part and the player's: which camera is in use, and the shakes.
fn direct(
    mut commands: Commands,
    stats: Res<FrameStats>,
    display: Res<Display>,
    gamepads: Query<&Gamepad>,
    mut controllers: ResMut<Controllers>,
    mut cameras: ResMut<Cameras>,
    mut shakes: Query<&mut CameraShake>,
) {
    let at = |frame| frame_of(frame, display.hz());
    let (mut next, mut shake) = (false, 0.0);
    if stats.frame <= at(CHECK_FRAME) && bevy_ps2::self_play() {
        if stats.frame == at(STICK_FRAME) {
            // Nobody holds a controller in a test: a recording does.
            let script = Recording::new().state(Vec2::ZERO, Vec2::X, &[], at(STICK_FRAMES));
            controllers.play(Port::ONE, script);
        }
        next = stats.frame == at(SWITCH_FRAME);
        if stats.frame == at(SHAKE_FRAME) {
            shake = 1.0;
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        next = gamepad.just_pressed(GamepadButton::North);
        if gamepad.just_pressed(GamepadButton::South) {
            shake = 0.6;
        }
    }
    if next {
        // The one in use gets the higher number; the one it was goes back to 0.
        commands
            .entity(cameras.all[cameras.current])
            .insert(CameraPriority(0));
        cameras.current = (cameras.current + 1) % cameras.all.len();
        commands
            .entity(cameras.all[cameras.current])
            .insert(CameraPriority(1));
    }
    if shake > 0.0 {
        // Each camera has a shake of its own; only the one in use shows.
        for mut each in &mut shakes {
            each.add(shake);
        }
    }
}

/// Moves the character: along the script's path, or where the left stick says, as
/// seen from the camera in use.
#[allow(clippy::too_many_arguments)]
fn walk(
    time: Res<Time>,
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    level: Res<Level>,
    view: Res<View>,
    gamepads: Query<&Gamepad>,
    mut story: ResMut<Story>,
    mut players: Query<(&mut Transform, &mut Character), With<Player>>,
) {
    let (Ok((mut at, mut character)), Some(collision)) =
        (players.single_mut(), scenes.collision(level.0))
    else {
        return;
    };
    let mut velocity = Vec3::ZERO;
    if stats.frame <= frame_of(CHECK_FRAME, display.hz()) && bevy_ps2::self_play() {
        if let Some(corner) = PATH.get(story.corner) {
            let way = Vec3::new(
                corner.x - at.translation.x,
                0.0,
                corner.y - at.translation.z,
            );
            if way.length() < 0.1 {
                story.corner += 1;
            } else {
                velocity = way.normalize() * SPEED;
            }
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        let mut stick = gamepad.left_stick();
        if stick.length_squared() < 0.04 {
            stick = gamepad.dpad();
        }
        // "Up" on the stick is the way the picture looks, along the ground.
        let eye = view.eye();
        let away = (eye.rotation * Vec3::NEG_Z)
            .with_y(0.0)
            .try_normalize()
            .unwrap_or(Vec3::NEG_Z);
        let right = Vec3::new(-away.z, 0.0, away.x);
        velocity = (away * stick.y + right * stick.x).clamp_length_max(1.0) * SPEED;
    }
    at.translation = character.walk(
        collision,
        at.translation,
        velocity,
        false,
        time.delta_secs(),
    );
}

/// Puts the marker on the hat and the name above it: where the hat was drawn last
/// frame is where [`View`] says its middle is.
#[allow(clippy::type_complexity)]
fn mark(
    view: Res<View>,
    mut story: ResMut<Story>,
    players: Query<&Transform, With<Player>>,
    mut marks: Query<&mut Transform, (With<Mark>, Without<Player>, Without<NameTag>)>,
    mut tags: Query<&mut Transform, (With<NameTag>, Without<Player>, Without<Mark>)>,
) {
    let (Ok(player), Ok(mut mark), Ok(mut tag)) =
        (players.single(), marks.single_mut(), tags.single_mut())
    else {
        return;
    };
    // Behind the camera (in first person the hat is): off the screen with both.
    let at = view.world_to_screen(player.translation + HAT);
    story.mark = at;
    let at = at.unwrap_or(Vec2::splat(10_000.0));
    mark.translation = at.extend(mark.translation.z);
    tag.translation = (at + Vec2::Y * 14.0).extend(tag.translation.z);
}

/// The line of help, written again when the camera changes.
fn hud(cameras: Res<Cameras>, mut texts: Query<&mut Text, With<Hud>>) {
    if !cameras.is_changed() {
        return;
    }
    if let Ok(mut text) = texts.single_mut() {
        text.text = alloc::format!("{}   TRIANGLE: NEXT   X: SHAKE", NAMES[cameras.current]);
    }
}

/// The angle of the turn from one rotation to another, in radians, from the length of
/// the vector part of their difference.
///
/// `Quat::angle_between` takes the arc cosine of a number just below 1, which turns the
/// last bits of a float into a large angle: on a console, whose floats are cut off
/// towards zero, it finds 0.0014 between a rotation and itself.
fn turn_between(from: Quat, to: Quat) -> f32 {
    let turn = to * from.inverse();
    2.0 * atan2(turn.xyz().length(), turn.w.abs())
}

/// The checks. Most are about one frame of the script and are made on that frame;
/// all are reported at `CHECK_FRAME`. This runs at the start of a frame, so what it
/// sees is the frame before, as it was drawn.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    level: Option<Res<Level>>,
    cameras: Option<Res<Cameras>>,
    view: Res<View>,
    mut story: ResMut<Story>,
    players: Query<&Transform, With<Player>>,
    eyes: Query<(
        &Transform,
        &Camera3d,
        Option<&FollowCamera>,
        Option<&FirstPerson>,
        Option<&RailCamera>,
        &CameraShake,
    )>,
    priorities: Query<&CameraPriority>,
) {
    let (Some(level), Some(cameras)) = (level, cameras) else {
        return;
    };
    let frame = stats.frame;
    let at = |frame| frame_of(frame, display.hz());
    if !(2..=at(CHECK_FRAME)).contains(&frame) || !bevy_ps2::self_play() {
        return;
    }
    let (Ok(player), Some(collision)) = (players.single(), scenes.collision(level.0)) else {
        return;
    };
    let camera = |which: usize| eyes.get(cameras.all[which]).ok();
    let (Some(follow), Some(fixed), Some(rail), Some(first)) = (
        camera(FOLLOW),
        camera(FIXED),
        camera(RAIL_CAMERA),
        camera(FIRST),
    ) else {
        return;
    };
    let head = player.translation + Vec3::Y;
    let (seen, lens) = (view.eye(), view.lens());
    let near = |a: Vec3, b: Vec3, by: f32| (a - b).length() < by;
    // Keeps a check's result until they are all reported.
    macro_rules! note {
        ($name:expr, $ok:expr $(,)?) => {{
            let ok = $ok;
            story.results.push(($name, ok));
        }};
    }

    // The walk, with the follow camera.
    if frame == at(60) {
        // Still in the open: at its distance (a little behind, since it eases) and height.
        let level_gap = (follow.0.translation - player.translation)
            .with_y(0.0)
            .length();
        note!(
            "the follow camera keeps its distance and height in the open",
            (level_gap - BACK).abs() < 1.5 && (follow.0.translation.y - UP).abs() < 0.2,
        );
        note!(
            "without priorities the first camera is the one in use",
            priorities.is_empty() && near(seen.translation, follow.0.translation, 1e-4),
        );
    }
    if frame <= at(MARK_FRAME) {
        let gap = (follow.0.translation - head).length();
        let wanted = (Vec3::new(0.0, UP - 1.0, BACK)).length();
        story.pulled += (gap < wanted - 1.0) as u32;
        story.blocked += collision.segment(head, follow.0.translation).is_some() as u32;
    }
    if frame == at(MARK_FRAME) {
        let (pulled, blocked) = (story.pulled, story.blocked);
        let wanted = player.translation + Vec3::new(0.0, UP, BACK);
        note!(
            "the character walked behind the wall",
            near(player.translation, Vec3::new(2.0, 0.0, -2.5), 0.15)
                && collision.segment(head, wanted).is_some(),
        );
        note!(
            "the camera came forward to this side of the wall",
            pulled > 20 && follow.0.translation.z < 0.0 && near(follow.0.translation, head, 3.5),
        );
        note!(
            "nothing was ever between the camera and the character",
            blocked == 0,
        );
        note!(
            "the rail camera is at the place on its rail nearest the character",
            rail.4.is_some_and(|rail_camera| {
                near(
                    rail.0.translation,
                    rail_camera.nearest(player.translation),
                    0.05,
                )
            }),
        );

        // The marker: the hat's pixels on screen are around the marker's.
        let snap = Snapshot::take(&display.screen);
        let bounds = |color: Color, also: Color| {
            let mut found: Option<(u32, u32, u32, u32)> = None;
            for y in 0..snap.height {
                for x in 0..snap.width {
                    let pixel = snap.pixel(x, y);
                    if pixel == color.pixel() || pixel == also.pixel() {
                        let (x0, y0, x1, y1) = found.unwrap_or((x, y, x, y));
                        found = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
                    }
                }
            }
            found
        };
        let middle = |(x0, y0, x1, y1): (u32, u32, u32, u32)| {
            Vec2::new((x0 + x1 + 1) as f32 / 2.0, (y0 + y1 + 1) as f32 / 2.0)
        };
        let half = view.half_size();
        let on_screen = story.mark.map(|at| Vec2::new(half.x + at.x, half.y - at.y));
        let hat = bounds(HAT_COLOR, MARK_COLOR);
        let marker = bounds(MARK_COLOR, MARK_COLOR);
        println!("marker at {on_screen:?}; hat pixels {hat:?}; marker pixels {marker:?}");
        let ok = match (on_screen, hat, marker) {
            (Some(at), Some(hat), Some(marker)) => {
                // The hat is wider than the marker and all round it, and both have
                // their middle where `world_to_screen` said.
                hat.2 - hat.0 > marker.2 - marker.0
                    && hat.0 < marker.0
                    && hat.2 > marker.2
                    && hat.1 < marker.1
                    && hat.3 > marker.3
                    && (middle(hat) - at).abs().max_element() <= 1.5
                    && (middle(marker) - at).abs().max_element() <= 1.0
            }
            _ => false,
        };
        note!("a marker put on the hat is on the hat on screen", ok);

        // And back: the ray through that place on the screen passes through the hat.
        let through = story.mark.map(|at| view.screen_to_ray(at));
        note!(
            "the ray through the marker passes through the hat",
            through.is_some_and(|(origin, direction)| {
                let hat = player.translation + HAT;
                let along = (hat - origin).dot(direction);
                along > 0.0 && near(origin + direction * along, hat, 0.01)
            }),
        );
        // Picking: a ray through where a spot of the ground is on screen hits the
        // ground there.
        let hit = view.world_to_screen(SPOT).and_then(|at| {
            let (origin, direction) = view.screen_to_ray(at);
            collision.ray(origin, direction, 50.0)
        });
        note!(
            "a pick ray finds a known spot of the ground",
            hit.is_some_and(|hit| near(hit.point, SPOT, 0.02) && hit.normal.y > 0.99),
        );
    }

    // The right stick.
    if frame == at(SWITCH_FRAME) {
        note!(
            "the right stick swings the follow camera round the character",
            follow.2.is_some_and(|follows| follows.yaw < -1.0)
                && follow.0.translation.x < player.translation.x - 4.0,
        );
        note!(
            "and turns the first-person camera",
            first.3.is_some_and(|look| look.yaw < -1.0) && (first.0.rotation * Vec3::NEG_Z).x > 0.8,
        );
    }

    // The glide to the fixed camera.
    if frame == at(SWITCH_FRAME) + 1 {
        note!(
            "a blend starts from the camera the view is leaving",
            near(seen.translation, follow.0.translation, 1e-3) && lens.fov_degrees == 60.0,
        );
    }
    if frame > at(SWITCH_FRAME) + 1 && frame < at(SHAKE_FRAME) {
        story.between |= !near(seen.translation, follow.0.translation, 1.0)
            && !near(seen.translation, CORNER, 1.0)
            && lens.fov_degrees > 45.0
            && lens.fov_degrees < 55.0;
    }
    if frame == at(SHAKE_FRAME) {
        let between = story.between;
        note!(
            "on the way the view is between the two, field of view and all",
            between,
        );
        note!(
            "the blend ends on the fixed camera",
            near(seen.translation, CORNER, 1e-4)
                && turn_between(seen.rotation, fixed.0.rotation) < 1e-3
                && lens.fov_degrees == 40.0,
        );
        note!(
            "the fixed camera has turned to the character",
            (fixed.0.rotation * Vec3::NEG_Z).dot((head - CORNER).normalize()) > 0.9999
                && fixed.0.translation == CORNER,
        );
        story.fixed_at = Some(*fixed.0);
    }

    // The shake.
    if frame > at(SHAKE_FRAME) {
        story.shaken = story
            .shaken
            .max((seen.translation - fixed.0.translation).length());
        story.camera_moved |= story.fixed_at != Some(*fixed.0);
    }
    if frame == at(SHAKE_FRAME) + 2 {
        note!(
            "a shaken camera's picture moves at once",
            !near(seen.translation, CORNER, 0.01),
        );
    }
    if frame < at(CHECK_FRAME) {
        return;
    }
    let mut t = Checks::new();
    for (name, ok) in story.results.iter() {
        t.check(name, *ok);
    }
    println!("the shake moved the view by up to {} m", story.shaken);
    t.check(
        "the shake moves the picture, no further than it may, and not the camera",
        story.shaken > 0.05 && story.shaken < 0.3 * 1.42 && !story.camera_moved,
    );
    t.check(
        "the shake has faded and the view is the camera's again",
        fixed.5.trauma == 0.0
            && near(seen.translation, CORNER, 1e-4)
            && turn_between(seen.rotation, fixed.0.rotation) < 1e-3,
    );
    t.check(
        "the camera in use is the one with the highest priority",
        priorities.get(cameras.all[FIXED]) == Ok(&CameraPriority(1))
            && priorities.get(cameras.all[FOLLOW]) == Ok(&CameraPriority(0)),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the cameras are yours from now on
}
