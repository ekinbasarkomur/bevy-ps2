//! Feet on the ground: a character on stairs and a slope, each foot on the floor under it.
//!
//! ```text
//! make-assets.py   makes the character (run it again to change it)
//! assets/          characters/CH_Strider.glb   a figure of boxes on nine bones: hips,
//!                                              and per leg a thigh, a shin and a foot;
//!                                              animations "Stand" and "March"
//! src/             this file
//! ```
//!
//! An animation is made for flat ground: on a step, one foot would hang in the air and
//! the other sink into the stair. [`FootIk`] mends that every frame, after the animation
//! has posed the bones and before the mesh is bent to them:
//! - it finds the floor under each ankle (in every loaded level's collision);
//! - it lowers the hips (the bone "Hips") when one foot has to reach lower than the
//!   character stands;
//! - it turns each thigh and shin ([`two_bone_ik`](bevy_ps2::two_bone_ik)) so the ankle
//!   comes to that floor, the knee bending forwards, the foot staying flat.
//!
//! The character itself is moved as simply as can be: its `Transform` is where its feet
//! would be on flat ground, put on the floor under its middle with
//! [`Collision::ground`]. The level (a floor, four steps and a slope) is made in code
//! and handed to the engine with [`Scenes::add_collision`], so [`FootIk`] finds it.
//!
//! Left stick: walk. ✕: march on the spot or stand. △: feet on the ground on and off
//! (they fade in and out over a fifth of a second), to see what the animation alone does.
//! (Keyboard, on the web and in the PC's window: W A S D walk, Space is ✕, F is △.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script stands
//! the character across the slope, then walks it to the stairs and stands it with one
//! foot on each of two steps; the checks measure how far each sole is from the floor
//! under it. In the PC's window and on the web page it waits for the player instead; F1
//! (or "Play by itself" on the page) starts it again, playing by itself.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    AnimationPlayer, Camera3d, ClearColor, Collision, Color, Display, FootIk, FrameStats, Leg,
    Mesh, Mesh3d, Meshes, Ps2Plugin, SceneId, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 215);
/// Metres a second.
const SPEED: f32 = 1.6;
/// The highest step the character walks up, in metres.
const STEP: f32 = 0.35;
/// The ankle is this far above the sole (as `make-assets.py` makes the feet).
const ANKLE: f32 = 0.08;
/// The stairs: four steps up along x, each this deep and this high, from `STAIRS_AT`.
const STAIRS_AT: f32 = 0.5;
const TREAD: f32 = 0.45;
const RISE: f32 = 0.15;
/// The slope: from (`SLOPE_LOW`, 0) up to (`SLOPE_HIGH`, `SLOPE_TOP`), then flat.
const SLOPE_LOW: f32 = -0.5;
const SLOPE_HIGH: f32 = -4.0;
const SLOPE_TOP: f32 = 0.8;
/// The script: across the slope until `SLOPE_FRAME`, then to `ON_STAIRS` (its middle
/// on the second step, its left foot over it and its right foot over the first);
/// checks at `CHECK_FRAME`.
const ON_SLOPE: Vec3 = Vec3::new(-2.2, 0.0, 0.0);
const SLOPE_FRAME: u32 = 80;
const ON_STAIRS: Vec3 = Vec3::new(STAIRS_AT + TREAD + 0.03, 0.0, 0.0);
const CHECK_FRAME: u32 = 320;
/// The sole may be this far from the floor under it, in metres.
const NEAR: f32 = 0.03;

#[derive(Resource)]
struct Stage {
    level: SceneId,
    strider: SceneId,
    hero: Entity,
    marching: bool,
    feet: bool,
}

#[derive(Component)]
struct Hud;

/// What the checks saw on the way.
#[derive(Default)]
struct Seen {
    /// On the slope: how far each sole was from the floor under it, with and without
    /// the feet placed (the second measured from the animation's own pose).
    slope: Option<[f32; 2]>,
    /// The highest number of feet placed in a frame while marching.
    marched: bool,
}

fn main() {
    println!("feet");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .add_systems(Startup, setup)
        .add_systems(Update, (walk, hud).chain())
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
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The level: boxes (the floor, the steps, the top of the slope) and the slope, each
    // a mesh to see and triangles to stand on.
    let mut boxes = vec![
        (
            Vec3::new(-7.0, -0.5, -3.0),
            Vec3::new(5.0, 0.0, 3.0),
            Color(110, 150, 95),
        ),
        (
            Vec3::new(-7.0, 0.0, -3.0),
            Vec3::new(SLOPE_HIGH, SLOPE_TOP, 3.0),
            Color(150, 140, 120),
        ),
    ];
    for step in 0..4 {
        let from = STAIRS_AT + TREAD * step as f32;
        let shade = 150 + 20 * step as u8;
        boxes.push((
            Vec3::new(from, 0.0, -1.5),
            Vec3::new(5.0, RISE * (step + 1) as f32, 1.5),
            Color(shade, shade - 30, 100),
        ));
    }
    let mut triangles = Vec::new();
    for (low, high, color) in boxes {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    // The slope: its top, and its two sides.
    let corners = vec![
        Vec3::new(SLOPE_LOW, 0.0, -3.0),
        Vec3::new(SLOPE_LOW, 0.0, 3.0),
        Vec3::new(SLOPE_HIGH, SLOPE_TOP, 3.0),
        Vec3::new(SLOPE_HIGH, SLOPE_TOP, -3.0),
        Vec3::new(SLOPE_HIGH, 0.0, 3.0),
        Vec3::new(SLOPE_HIGH, 0.0, -3.0),
    ];
    let faces = vec![[0, 2, 1], [0, 3, 2], [1, 2, 4], [0, 5, 3]];
    triangles.extend(faces.iter().map(|face| face.map(|i| corners[i as usize])));
    let slope = meshes.add(Mesh::new(corners, faces));
    commands.spawn((
        Mesh3d::new(slope, Color(140, 170, 110)),
        Transform::IDENTITY,
    ));
    let collision = Collision::from_triangles(triangles);
    // The character starts on the slope: on the floor under where it stands.
    let start = Vec3::new(ON_SLOPE.x, 5.0, ON_SLOPE.z);
    let start = Vec3::new(
        start.x,
        collision.ground(start, 0.0).unwrap_or(0.0),
        start.z,
    );
    let level = scenes.add_collision(collision);

    // The character: spawned under an entity of our own, whose `Transform` is where its
    // feet are. `FootIk` goes on that entity, with the names of the bones in Blender.
    let strider = scenes
        .load("characters/CH_Strider.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the character: {error:?}"));
    let hero = commands
        .spawn((
            Transform::from_translation(start),
            FootIk::new(
                "Hips",
                [
                    Leg::new("Thigh.L", "Shin.L", "Foot.L"),
                    Leg::new("Thigh.R", "Shin.R", "Foot.R"),
                ],
            )
            .reach(STEP, STEP),
        ))
        .id();
    scenes.spawn_under(strider, hero, &mut commands);
    commands.insert_resource(Stage {
        level,
        strider,
        hero,
        marching: false,
        feet: true,
    });
    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 40.0,
        },
        Transform::from_xyz(0.0, 1.6, 3.5),
    ));
    commands.spawn((
        Hud,
        Text::new("", 1, Color(20, 30, 50)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// Moves the character (from the controller or the script), picks its animation, turns
/// the feet on or off, and keeps the camera beside it.
#[allow(clippy::too_many_arguments)]
fn walk(
    stats: Res<FrameStats>,
    time: Res<Time>,
    scenes: Res<Scenes>,
    gamepads: Query<&Gamepad>,
    mut stage: ResMut<Stage>,
    mut heroes: Query<(&mut Transform, &mut AnimationPlayer, &mut FootIk)>,
    mut cameras: Query<&mut Transform, (With<Camera3d>, Without<FootIk>)>,
) {
    let Ok((mut at, mut player, mut ik)) = heroes.get_mut(stage.hero) else {
        return;
    };
    let seconds = time.delta_secs();
    // Where to go (x, z) and which way to face when there.
    let mut wanted = None;
    let scripted = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    if scripted {
        let goal = if stats.frame <= SLOPE_FRAME {
            ON_SLOPE
        } else {
            ON_STAIRS
        };
        let to = Vec3::new(goal.x - at.translation.x, 0.0, goal.z - at.translation.z);
        stage.marching = to.length() > 0.01;
        stage.feet = true;
        wanted = Some(to.clamp_length_max(1.0) / (SPEED * seconds).max(1e-6));
    } else if let Some(gamepad) = gamepads.iter().next() {
        let stick = gamepad.left_stick();
        wanted = Some(Vec3::new(stick.x, 0.0, -stick.y));
        if gamepad.just_pressed(GamepadButton::South) {
            stage.marching = !stage.marching;
        }
        if gamepad.just_pressed(GamepadButton::North) {
            stage.feet = !stage.feet;
        }
    }
    // Walk at most `SPEED`, and face the way walked. (The script, standing, turns it to
    // face the camera, +z.)
    let step = wanted.unwrap_or(Vec3::ZERO).clamp_length_max(1.0) * (SPEED * seconds);
    let facing = if step.length_squared() > 1e-8 {
        Some(Quat::from_rotation_y(ps2_rt::float::atan2(step.x, step.z)))
    } else {
        scripted.then_some(Quat::IDENTITY)
    };
    if let Some(facing) = facing {
        at.rotation = at.rotation.slerp(facing, (8.0 * seconds).min(1.0));
    }
    at.translation += step;
    // On the floor under its middle: the highest it can step up to, or anything below.
    if let Some(floor) = scenes
        .collision(stage.level)
        .and_then(|level| level.ground(at.translation, STEP))
    {
        at.translation.y = floor;
    }
    // Its animation, looked up by name.
    let name = if stage.marching || step.length_squared() > 1e-8 {
        "March"
    } else {
        "Stand"
    };
    if let Some(number) = scenes.animation(stage.strider, name)
        && player.playing() != Some(number)
    {
        player.play(number);
    }
    // The feet fade in and out rather than jump.
    let target = if stage.feet { 1.0 } else { 0.0 };
    let weight = ik.weight + (target - ik.weight).clamp(-5.0 * seconds, 5.0 * seconds);
    if ik.weight != weight {
        ik.weight = weight;
    }
    if let Ok(mut camera) = cameras.single_mut() {
        let look = at.translation + Vec3::new(0.0, 0.6, 0.0);
        *camera =
            Transform::from_translation(look + Vec3::new(1.6, 0.8, 2.8)).looking_at(look, Vec3::Y);
    }
}

fn hud(stage: Res<Stage>, heroes: Query<&FootIk>, mut texts: Query<&mut Text, With<Hud>>) {
    let (Ok(ik), Ok(mut text)) = (heroes.get(stage.hero), texts.single_mut()) else {
        return;
    };
    let [left, right] = ik.rise();
    let line = format!(
        "FEET ON THE GROUND: {}   LEFT {:+.2} M   RIGHT {:+.2} M",
        if stage.feet { "ON" } else { "OFF" },
        left,
        right
    );
    if text.text != line {
        text.text = line;
    }
}

/// Where each sole is above the floor under it (negative: below), left then right.
fn soles(
    scenes: &Scenes,
    stage: &Stage,
    player: &AnimationPlayer,
    places: &Query<&GlobalTransform>,
) -> Option<[f32; 2]> {
    let level = scenes.collision(stage.level)?;
    let mut out = [0.0; 2];
    for (gap, name) in out.iter_mut().zip(["Foot.L", "Foot.R"]) {
        let foot = places
            .get(scenes.entity_named(player, name)?)
            .ok()?
            .translation();
        let floor = level.ground(foot, STEP)?;
        *gap = foot.y - ANKLE - floor;
    }
    Some(out)
}

/// Measures on the way; reports once, at the start of frame `CHECK_FRAME`. (In `First`:
/// the places are those of the frame just drawn.)
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    stage: Option<Res<Stage>>,
    heroes: Query<(&Transform, &AnimationPlayer, &FootIk)>,
    places: Query<&GlobalTransform>,
    mut seen: Local<Seen>,
) {
    let Some(stage) = stage else { return };
    if !bevy_ps2::self_play() {
        return;
    }
    let Ok((at, player, ik)) = heroes.get(stage.hero) else {
        return;
    };
    if stats.frame == SLOPE_FRAME {
        seen.slope = soles(&scenes, &stage, player, &places);
    }
    if stats.frame > SLOPE_FRAME && stage.marching && ik.solved() == 2 {
        seen.marched = true;
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    let stairs = soles(&scenes, &stage, player, &places);
    let place = |name: &str| {
        scenes
            .entity_named(player, name)
            .and_then(|bone| places.get(bone).ok())
            .map(GlobalTransform::translation)
    };
    println!(
        "frame {}: at {:?}; soles above the floor on the slope {:?}, on the stairs {:?}; rise {:?}; work {} us",
        stats.frame,
        at.translation,
        seen.slope,
        stairs,
        ik.rise(),
        stats.work_micros
    );
    let near = |soles: Option<[f32; 2]>| soles.is_some_and(|s| s.iter().all(|g| g.abs() < NEAR));
    t.check("every bone named was found", ik.bones_found() == Some(true));
    t.check("both feet are placed", ik.solved() == 2);
    t.check(
        "across the slope, both soles on the floor (within 3 cm)",
        near(seen.slope),
    );
    t.check(
        "the character stands on the second step",
        (at.translation.y - 2.0 * RISE).abs() < 0.01,
    );
    t.check(
        "one foot on each of two steps: the right one lowered a step",
        (ik.rise()[0]).abs() < 0.01 && (ik.rise()[1] + RISE).abs() < 0.01,
    );
    t.check(
        "on the stairs, both soles on the floor (within 3 cm)",
        near(stairs),
    );
    // The hips come down by the step, so the right leg reaches.
    let hips = place("Hips").map_or(0.0, |p| p.y - at.translation.y);
    t.check(
        "the hips come down by a step",
        hips > 0.928 - RISE - 0.02 && hips < 0.928 - RISE + 0.02,
    );
    // Knees bend forwards: each knee is in front (+z, the way the character faces) of
    // the line from its hip to its ankle.
    let forwards = ["L", "R"].iter().all(|side| {
        let (Some(hip), Some(knee), Some(ankle)) = (
            place(&format!("Thigh.{side}")),
            place(&format!("Shin.{side}")),
            place(&format!("Foot.{side}")),
        ) else {
            return false;
        };
        let line = (ankle - hip).normalize();
        let off = (knee - hip) - line * (knee - hip).dot(line);
        off.z > 0.02
    });
    t.check("both knees bend forwards", forwards);
    t.check("marching on the way, both feet were placed", seen.marched);
    t.check("the character is drawn", stats.triangles >= 108);
    let snap = Snapshot::take(&display.screen);
    t.check(
        "the sky is in the top corner",
        snap.pixel(6, 30) == SKY.pixel(),
    );
    t.report(); // the test runner stops here; the character is yours from now on
}
