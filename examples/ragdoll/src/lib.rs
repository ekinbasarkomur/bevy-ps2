//! A ragdoll: a figure goes limp at the top of a flight of steps, tumbles down them,
//! settles, is dragged up by its head, settles again and gets back on its feet. Beside
//! the steps a chain hangs from a pin: the same engine with other data.
//!
//! ```text
//! make-assets.py   makes the figure and rest.rs (run it again to change them)
//! assets/          characters/CH_Doll.glb   boxes on thirteen bones; "Stand", "March"
//! src/             this file; rest.rs, the ragdoll's points at rest
//! ```
//!
//! - **the body** ([`RagdollBody`]): seventeen points (the joints, the top of the head,
//!   the hands and the toes), each with the size of the box round it; sticks that hold
//!   the bones' lengths and brace the trunk, and sticks with only a least length that
//!   keep a limb from folding further than a body's; the trunk and head held in their
//!   rest shape as one piece; knees that bend only forwards and elbows only backwards;
//!   and the bones the points turn, by name. All of it is this game's data: the engine
//!   knows no body;
//! - **going limp** ([`Ragdoll::limp`]): the points start where the animated bones are
//!   and move as the figure was moving; from then on the engine steps them against the
//!   level and turns the bones to lie between them;
//! - **dragging** ([`Ragdoll::nearest_to_line`], [`Ragdoll::drag`]): the point nearest
//!   a line from the camera is taken and pulled where the game says;
//! - **getting up** ([`Ragdoll::pull_to`]): the points are pulled into the standing pose
//!   on the floor under the pelvis, then the bones go back to the animation;
//! - **a chain** ([`Ragdoll::pin`]): thirteen points and twelve rigid sticks made in
//!   code, no bones, its top point pinned. It starts level, swings down across the
//!   steps and comes to rest hanging, its end on the ground; a small box is drawn at
//!   each point.
//!
//! The level is made in code: a landing 2 m high and four steps down from it.
//!
//! △: go limp; limp, get up. R2 held: take the point nearest the middle of the screen,
//! and move it with the right stick. (Keyboard, on the web and in the PC's window: F
//! for △, the right mouse button for R2 and the mouse for the right stick.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script plays:
//! limp, down the steps, settled, dragged up by the head, let go, settled, up. In the
//! PC's window and on the web page the figure is the player's from the start; F1 (or
//! "Play by itself" on the page) starts the script.
#![no_std]
extern crate alloc;
mod rest;

use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Camera3d, ClearColor, Clock, Collision, Color, Display, DisplaySettings,
    FrameStats, Mesh, Mesh3d, Meshes, Ps2Plugin, Ragdoll, RagdollBody, RagdollBone, RagdollFrame,
    RagdollHinge, SceneId, Scenes, Text, View,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};
use rest::*;

ps2_rt::entry!(main);

const SKY: Color = Color(150, 180, 210);
/// Where the figure stands at the start: on the landing, facing the steps (+x).
const START: Vec3 = Vec3::new(-0.5, 2.0, 0.0);
/// How it is moving when it goes limp: forwards and a little up (a stumble).
const THROWN: Vec3 = Vec3::new(2.5, 1.0, 0.0);
/// The script: limp at this frame; dragged for `DRAG_FRAMES` once settled; pulled into
/// the standing pose for `PULL_FRAMES`; the checks at `CHECK_FRAME`.
const LIMP_FRAME: u32 = 30;
const DRAG_FRAMES: u32 = 50;
const LIE_FRAMES: u32 = 25;
const PULL_FRAMES: u32 = 20;
/// It must come to rest within this many frames of going limp (and of being let go).
const SETTLE_WITHIN: u32 = 300;
const CHECK_FRAME: u32 = 900;

/// How big each point is against the level: the boxes round it.
const RADII: [f32; POINTS] = [
    0.14, 0.12, 0.10, 0.07, 0.05, 0.05, 0.07, 0.05, 0.05, 0.08, 0.06, 0.05, 0.04, 0.08, 0.06, 0.05,
    0.04,
];

/// Pairs of points held at their distance at rest: the bones; braces that make the
/// trunk and the head one piece; then (from `RIGID` on) pairs that only keep at least a
/// share of their distance, so the feet, elbows and knees fold no further than a body's
/// and the limbs stay off the far side of the trunk.
const STICKS: [(usize, usize); 39] = [
    // the bones
    (PELVIS, NECK),
    (NECK, HEAD),
    (SHOULDER_L, ELBOW_L),
    (ELBOW_L, HAND_L),
    (SHOULDER_R, ELBOW_R),
    (ELBOW_R, HAND_R),
    (HIP_L, KNEE_L),
    (KNEE_L, ANKLE_L),
    (ANKLE_L, TOE_L),
    (HIP_R, KNEE_R),
    (KNEE_R, ANKLE_R),
    (ANKLE_R, TOE_R),
    // the trunk
    (NECK, SHOULDER_L),
    (NECK, SHOULDER_R),
    (SHOULDER_L, SHOULDER_R),
    (PELVIS, SHOULDER_L),
    (PELVIS, SHOULDER_R),
    (PELVIS, HIP_L),
    (PELVIS, HIP_R),
    (HIP_L, HIP_R),
    (NECK, HIP_L),
    (NECK, HIP_R),
    (SHOULDER_L, HIP_L),
    (SHOULDER_R, HIP_R),
    (SHOULDER_L, HIP_R),
    (SHOULDER_R, HIP_L),
    // the head
    (HEAD, SHOULDER_L),
    (HEAD, SHOULDER_R),
    (HEAD, PELVIS),
    // least lengths: feet at their angle, elbows and knees not folded flat
    (KNEE_L, TOE_L),
    (KNEE_R, TOE_R),
    (SHOULDER_L, HAND_L),
    (SHOULDER_R, HAND_R),
    (HIP_L, ANKLE_L),
    (HIP_R, ANKLE_R),
    // the arms and legs kept off the far side of the trunk
    (SHOULDER_R, ELBOW_L),
    (SHOULDER_L, ELBOW_R),
    (HIP_R, KNEE_L),
    (HIP_L, KNEE_R),
];
const RIGID: usize = 29;
const LEAST: [f32; STICKS.len() - RIGID] =
    [0.75, 0.75, 0.35, 0.35, 0.35, 0.35, 0.85, 0.85, 0.85, 0.85];

/// The trunk and the head: one piece.
const TRUNK: [usize; 7] = [PELVIS, NECK, HEAD, SHOULDER_L, SHOULDER_R, HIP_L, HIP_R];

/// Knees bend forwards (+z: the doll faces +z at rest), elbows backwards.
const HINGES: [RagdollHinge; 4] = [
    RagdollHinge::new(HIP_L, KNEE_L, ANKLE_L, Vec3::Z),
    RagdollHinge::new(HIP_R, KNEE_R, ANKLE_R, Vec3::Z),
    // (At rest the elbows are bent only a little: a smaller margin.)
    RagdollHinge {
        margin: 0.01,
        ..RagdollHinge::new(SHOULDER_L, ELBOW_L, HAND_L, Vec3::NEG_Z)
    },
    RagdollHinge {
        margin: 0.01,
        ..RagdollHinge::new(SHOULDER_R, ELBOW_R, HAND_R, Vec3::NEG_Z)
    },
];

/// The bones the points turn: the doll's left is +x, so each line across runs from a
/// right point to a left one (the bones' own x axis at rest).
const BONES: [RagdollBone; 13] = [
    RagdollBone::new("Hips", PELVIS, NECK, 0.60).side(HIP_R, HIP_L),
    RagdollBone::new("Torso", PELVIS, NECK, 0.55)
        .child_of(0)
        .side(SHOULDER_R, SHOULDER_L),
    RagdollBone::new("Head", NECK, HEAD, 0.22)
        .child_of(1)
        .side(SHOULDER_R, SHOULDER_L),
    RagdollBone::new("UpperArm.L", SHOULDER_L, ELBOW_L, 0.33).child_of(1),
    RagdollBone::new("LowerArm.L", ELBOW_L, HAND_L, 0.36).child_of(3),
    RagdollBone::new("UpperArm.R", SHOULDER_R, ELBOW_R, 0.33).child_of(1),
    RagdollBone::new("LowerArm.R", ELBOW_R, HAND_R, 0.36).child_of(5),
    RagdollBone::new("Thigh.L", HIP_L, KNEE_L, 0.42).child_of(0),
    RagdollBone::new("Shin.L", KNEE_L, ANKLE_L, 0.40).child_of(7),
    RagdollBone::new("Foot.L", ANKLE_L, TOE_L, 0.16).child_of(8),
    RagdollBone::new("Thigh.R", HIP_R, KNEE_R, 0.42).child_of(0),
    RagdollBone::new("Shin.R", KNEE_R, ANKLE_R, 0.40).child_of(10),
    RagdollBone::new("Foot.R", ANKLE_R, TOE_R, 0.16).child_of(11),
];

const BODY: RagdollBody = RagdollBody {
    points: &REST,
    radii: &RADII,
    sticks: &STICKS,
    rigid: RIGID,
    least: &LEAST,
    trunk: &TRUNK,
    frame: Some(
        RagdollFrame::new((PELVIS, NECK), (HIP_R, HIP_L)).and_across((SHOULDER_R, SHOULDER_L)),
    ),
    hinges: &HINGES,
    bones: &BONES,
};

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 6] = [
    (
        Vec3::new(-8.0, -0.5, -6.0),
        Vec3::new(12.0, 0.0, 6.0),
        Color(110, 150, 95),
    ),
    // The landing, its edge at x = 0.
    (
        Vec3::new(-4.0, 0.0, -2.0),
        Vec3::new(0.0, 2.0, 2.0),
        Color(170, 160, 150),
    ),
    // Four steps down, 0.6 m deep and 0.4 m high.
    (
        Vec3::new(0.0, 0.0, -2.0),
        Vec3::new(0.6, 1.6, 2.0),
        Color(160, 150, 140),
    ),
    (
        Vec3::new(0.6, 0.0, -2.0),
        Vec3::new(1.2, 1.2, 2.0),
        Color(170, 160, 150),
    ),
    (
        Vec3::new(1.2, 0.0, -2.0),
        Vec3::new(1.8, 0.8, 2.0),
        Color(160, 150, 140),
    ),
    (
        Vec3::new(1.8, 0.0, -2.0),
        Vec3::new(2.4, 0.4, 2.0),
        Color(170, 160, 150),
    ),
];

/// The chain: `LINKS` links of `LINK` metres from a pin at `PIN`, laid out level
/// towards the steps at the start so that it swings down across them.
const LINKS: usize = 12;
const LINK: f32 = 0.25;
const PIN: Vec3 = Vec3::new(3.4, 2.6, -1.0);
const LINK_RADIUS: f32 = 0.05;

#[derive(Resource)]
struct Level {
    level: SceneId,
    figure: SceneId,
    doll: Entity,
    chain: Entity,
}

/// One link of the chain, drawn at its point.
#[derive(Component)]
struct ChainLink(usize);

/// What the figure is doing, for the script and the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Standing,
    Limp,
    /// Pulled into the standing pose at this place, for so many frames more.
    GettingUp {
        place: Transform,
        left: u32,
    },
}

/// What has happened so far, for the screen and the checks.
#[derive(Resource)]
struct Story {
    doing: Doing,
    /// Frames since it went limp or was let go, and when it settled after each.
    since: u32,
    settled: [Option<u32>; 2],
    /// The point taken by the drag, how high it was, how high it got.
    dragged: Option<usize>,
    drag_from: f32,
    drag_top: f32,
    drag_frames: u32,
    /// Got up and stood (frames standing again).
    got_up: u32,
    /// After the pull: the farthest point from the standing pose, metres.
    pull_gap: f32,
    /// Frames on which a point was inside the level (deeper than 1 cm): must stay 0.
    inside: u32,
    /// The most a rigid stick was off its length, as a share of it: lying at rest, and
    /// while it moves (from a second after going limp).
    stretch: f32,
    stretch_moving: f32,
    /// The most a bone's far end was from its point, metres: at rest (and on how many
    /// frames), and while it moves.
    bone_gap: f32,
    bone_frames: u32,
    bone_gap_moving: f32,
    /// The lowest the pelvis went (it must not fall through the floor).
    lowest: f32,
    /// Standing again: how far the bones were from the standing pose, metres.
    stand_gap: f32,
    /// The script's own state.
    letting_go: bool,
}

impl Default for Story {
    fn default() -> Story {
        Story {
            doing: Doing::Standing,
            since: 0,
            settled: [None; 2],
            dragged: None,
            drag_from: 0.0,
            drag_top: 0.0,
            drag_frames: 0,
            got_up: 0,
            pull_gap: 0.0,
            inside: 0,
            stretch: 0.0,
            stretch_moving: 0.0,
            bone_gap: 0.0,
            bone_frames: 0,
            bone_gap_moving: 0.0,
            lowest: f32::MAX,
            stand_gap: 0.0,
            letting_go: false,
        }
    }
}

#[derive(Component)]
struct Hud;

fn main() {
    println!("ragdoll");
    App::new()
        // The TV's frames as the clock: the same run moves the same everywhere, so the
        // checks see the same fall. (A game can leave the real clock: the ragdoll takes
        // fixed steps of its own either way.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, draw_chain, hud).chain())
        .add_systems(First, (watch, checks).chain())
        .run();
}

/// The twelve triangles of a box from `low` to `high` (see examples/ledges).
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

/// Facing +x (the doll faces +z at rest).
fn facing_steps() -> Quat {
    Quat::from_rotation_y(core::f32::consts::FRAC_PI_2)
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    for (low, high, color) in BLOCKS {
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let triangles: Vec<[Vec3; 3]> = BLOCKS
        .iter()
        .flat_map(|&(low, high, _)| block(low, high))
        .collect();
    // Handed to the scenes, so that the ragdoll can name it.
    let level = scenes.add_collision(Collision::from_triangles(triangles));
    let figure = scenes
        .load("characters/CH_Doll.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the figure: {error:?}"));
    // The ragdoll is on the figure from the start, not limp: it costs nothing until it
    // is asked to go limp.
    let doll = commands
        .spawn((
            Transform::from_translation(START).with_rotation(facing_steps()),
            Ragdoll::new(&BODY).in_level(level),
        ))
        .id();
    scenes.spawn_under(figure, doll, &mut commands);
    // The chain: the same engine with other data, made here in code. Points only, no
    // bones: each link is a small box put at its point every frame.
    let points: [Vec3; LINKS + 1] = core::array::from_fn(|i| PIN - Vec3::X * (LINK * i as f32));
    let links: [(usize, usize); LINKS] = core::array::from_fn(|i| (i, i + 1));
    let chain_body = RagdollBody {
        points: &points,
        radii: &[LINK_RADIUS; LINKS + 1],
        sticks: &links,
        rigid: LINKS,
        ..RagdollBody::NONE
    };
    let mut chain = Ragdoll::at_rest(&chain_body, Transform::IDENTITY).in_level(level);
    chain.pin(0, true);
    // A hanging chain carries its whole weight on its top link: more rounds than a body.
    chain.rounds = 24;
    let chain = commands.spawn(chain).id();
    let link_mesh = meshes.add(Mesh::cuboid(Vec3::splat(LINK_RADIUS * 2.0)));
    for (i, &at) in points.iter().enumerate() {
        commands.spawn((
            ChainLink(i),
            Mesh3d::new(link_mesh, Color(90, 90, 100)),
            Transform::from_translation(at),
        ));
    }
    commands.insert_resource(Level {
        level,
        figure,
        doll,
        chain,
    });
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(0.8, 3.0, 6.5).looking_at(Vec3::new(1.0, 0.9, 0.0), Vec3::Y),
    ));
    for line in 0..2 {
        commands.spawn((
            Hud,
            Text::new("", 2, Color(255, 255, 255)),
            Transform::from_xyz(
                0.0,
                display.screen.height as f32 / 2.0 - 24.0 - 20.0 * line as f32,
                0.0,
            ),
        ));
    }
}

/// What the player (or the script) asks for this frame: △ pressed; R2 held; the right
/// stick.
struct Ask {
    toggle: bool,
    grab: bool,
    stick: Vec2,
}

fn ask(frame: u32, story: &Story, ragdoll: &Ragdoll, gamepads: &Query<&Gamepad>) -> Ask {
    if frame <= CHECK_FRAME && bevy_ps2::self_play() {
        let mut ask = Ask {
            toggle: false,
            grab: false,
            stick: Vec2::ZERO,
        };
        match story.doing {
            Doing::Standing => ask.toggle = frame == LIMP_FRAME,
            Doing::Limp => {
                // Settled the first time: dragged up for a while, then let go. Settled
                // again: up.
                // (Each time after lying still for `LIE_FRAMES`, for the checks to look.)
                let lain =
                    |settled: Option<u32>| settled.is_some_and(|f| story.since >= f + LIE_FRAMES);
                if lain(story.settled[0]) && story.settled[1].is_none() && !story.letting_go {
                    ask.grab = story.drag_frames < DRAG_FRAMES;
                    ask.stick = Vec2::Y;
                } else if lain(story.settled[1]) && ragdoll.settled() {
                    ask.toggle = true;
                }
            }
            Doing::GettingUp { .. } => {}
        }
        return ask;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return Ask {
            toggle: false,
            grab: false,
            stick: Vec2::ZERO,
        };
    };
    Ask {
        toggle: gamepad.just_pressed(GamepadButton::North),
        grab: gamepad.pressed(GamepadButton::RightTrigger2),
        stick: gamepad.right_stick(),
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    stats: Res<FrameStats>,
    level: Res<Level>,
    scenes: Res<Scenes>,
    view: Res<View>,
    gamepads: Query<&Gamepad>,
    mut story: ResMut<Story>,
    mut dolls: Query<(&mut Transform, &mut Ragdoll, &mut AnimationPlayer)>,
) {
    let Ok((mut at, mut ragdoll, mut player)) = dolls.get_mut(level.doll) else {
        return;
    };
    let ask = ask(stats.frame, &story, &ragdoll, &gamepads);
    story.since += 1;
    match story.doing {
        Doing::Standing => {
            if let Some(stand) = scenes.animation(level.figure, "Stand")
                && player.playing() != Some(stand)
            {
                player.play(stand);
            }
            if ask.toggle {
                // From the pose the animation has this frame, moving as it was thrown.
                ragdoll.go_limp(THROWN);
                story.doing = Doing::Limp;
                story.since = 0;
            }
        }
        Doing::Limp => {
            // Settled: noted once after going limp, and once after being let go.
            let slot = story.settled[0].is_some() as usize;
            if ragdoll.settled()
                && story.settled[slot].is_none()
                && story.dragged.is_none()
                && (slot == 0 || story.letting_go)
            {
                story.settled[slot] = Some(story.since);
                story.letting_go = false;
            }
            // R2 held: the point nearest the middle of the screen is taken, then moved
            // with the right stick in the camera's plane.
            if ask.grab {
                let to = match (story.dragged, ragdoll.dragged()) {
                    (Some(_), Some((point, to))) => Some((point, to)),
                    _ => {
                        let (from, direction) =
                            view.screen_to_ray(script_aim(&story, &ragdoll, &view));
                        ragdoll
                            .nearest_to_line(from, direction, 30.0)
                            .map(|(point, _)| {
                                story.drag_from = ragdoll.point(point).y;
                                (point, ragdoll.point(point))
                            })
                    }
                };
                if let Some((point, to)) = to {
                    // Up is up; across is the screen's right, along the ground.
                    let (_, looking) = view.screen_to_ray(Vec2::ZERO);
                    let right = looking.cross(Vec3::Y).normalize_or_zero();
                    let moved = (right * ask.stick.x + Vec3::Y * ask.stick.y) * 0.02;
                    ragdoll.drag(point, to + moved);
                    story.dragged = Some(point);
                    story.drag_frames += 1;
                    story.drag_top = story.drag_top.max(ragdoll.point(point).y);
                }
            } else if story.dragged.take().is_some() {
                ragdoll.let_go();
                story.since = 0;
                story.letting_go = true;
            }
            if ask.toggle && ragdoll.age() > 0.5 {
                // Pulled into the standing pose on the floor under the pelvis, facing
                // the way the body's front points along the ground.
                let pelvis = ragdoll.point(PELVIS);
                let floor = scenes
                    .collision(level.level)
                    .and_then(|c| c.ground(pelvis + Vec3::Y * 0.3, 0.0))
                    .unwrap_or(pelvis.y - REST[PELVIS].y);
                let place = Transform::from_translation(Vec3::new(pelvis.x, floor, pelvis.z))
                    .with_rotation(facing_steps());
                ragdoll.let_go();
                ragdoll.pull_to(&REST, place);
                story.doing = Doing::GettingUp {
                    place,
                    left: PULL_FRAMES,
                };
            }
        }
        Doing::GettingUp { place, left } => {
            if left == 0 {
                let world = place.compute_affine();
                story.pull_gap = (0..POINTS)
                    .map(|i| ragdoll.point(i).distance(world.transform_point3(REST[i])))
                    .fold(0.0, f32::max);
                // The bones go back to the animation, which stands where the pose was.
                ragdoll.stop();
                *at = place;
                story.doing = Doing::Standing;
                story.got_up = 0;
            } else {
                story.doing = Doing::GettingUp {
                    place,
                    left: left - 1,
                };
            }
        }
    }
    if story.doing == Doing::Standing && story.settled[1].is_some() {
        story.got_up += 1;
    }
}

/// Where on the screen the script aims to take a point: at the head.
fn script_aim(story: &Story, ragdoll: &Ragdoll, view: &View) -> Vec2 {
    if bevy_ps2::self_play() && story.settled[0].is_some() {
        view.world_to_screen(ragdoll.point(HEAD))
            .unwrap_or(Vec2::ZERO)
    } else {
        Vec2::ZERO
    }
}

/// Every frame, before the game moves anything: the body and the bones as last frame
/// left them.
fn watch(
    level: Option<Res<Level>>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    dolls: Query<(&Ragdoll, &AnimationPlayer, &GlobalTransform)>,
    bones: Query<&GlobalTransform>,
) {
    let Some(level) = level else { return };
    let Ok((ragdoll, player, doll)) = dolls.get(level.doll) else {
        return;
    };
    let Some(collision) = scenes.collision(level.level) else {
        return;
    };
    let bone = |name: &str| {
        scenes
            .entity_named(player, name)
            .and_then(|b| bones.get(b).ok())
    };
    if story.doing == Doing::Limp && ragdoll.is_limp() && ragdoll.age() > 0.0 {
        let points = ragdoll.points();
        story.inside += points
            .iter()
            .zip(RADII)
            .any(|(&p, r)| collision.overlap_ball(p.into(), r - 0.01))
            as u32;
        let mut worst = 0.0f32;
        for &(a, b) in &STICKS[..RIGID] {
            let rest = REST[a].distance(REST[b]);
            worst = worst.max((points[a].distance(points[b]) - rest).abs() / rest);
        }
        if ragdoll.settled() {
            story.stretch = story.stretch.max(worst);
        } else if ragdoll.age() > 1.0 {
            story.stretch_moving = story.stretch_moving.max(worst);
        }
        story.lowest = story.lowest.min(points[PELVIS].y);
        // Each bone's far end where its point is.
        let mut gap = 0.0f32;
        for b in &BONES {
            if let Some(place) = bone(b.name) {
                let end = place.transform_point(Vec3::new(0.0, b.length, 0.0));
                gap = gap.max(end.distance(points[b.to].into()));
            }
        }
        if ragdoll.settled() {
            story.bone_gap = story.bone_gap.max(gap);
            story.bone_frames += 1;
        } else {
            story.bone_gap_moving = story.bone_gap_moving.max(gap);
        }
    }
    // Standing again: the bones in the standing pose where it got up.
    if story.doing == Doing::Standing && story.got_up == 10 {
        let mut gap = 0.0f32;
        for b in &BONES {
            if let Some(place) = bone(b.name) {
                let end = place.transform_point(Vec3::new(0.0, b.length, 0.0));
                gap = gap.max(end.distance(doll.transform_point(REST[b.to])));
            }
        }
        story.stand_gap = gap;
    }
}

/// The chain's links where its points are.
fn draw_chain(
    level: Res<Level>,
    chains: Query<&Ragdoll>,
    mut links: Query<(&ChainLink, &mut Transform)>,
) {
    let Ok(chain) = chains.get(level.chain) else {
        return;
    };
    for (link, mut at) in &mut links {
        at.translation = chain.point(link.0);
    }
}

fn hud(stats: Res<FrameStats>, story: Res<Story>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 5 != 0 {
        return;
    }
    let doing = match story.doing {
        Doing::Standing => "TRIANGLE: GO LIMP",
        Doing::Limp if story.dragged.is_some() => "DRAGGING",
        Doing::Limp => "LIMP  R2: DRAG  TRIANGLE: GET UP",
        Doing::GettingUp { .. } => "GETTING UP",
    };
    let line = format!("STRETCH {:.1} %", story.stretch * 100.0);
    for (n, mut text) in texts.iter_mut().enumerate() {
        text.text = if n == 0 { doing.into() } else { line.clone() };
    }
}

/// The cost of a step on this machine: a second ragdoll, dropped onto the steps, stepped
/// 200 times. Microseconds a step, the mean and the worst.
fn step_cost(collision: &Collision) -> (u32, u32) {
    let place =
        Transform::from_translation(START + Vec3::new(0.6, 0.5, 0.0)).with_rotation(facing_steps());
    let mut body = Ragdoll::at_rest(&BODY, place);
    let mut point = body.point(HEAD);
    point.x += 0.3;
    *body.point_mut(HEAD) = point.into();
    let (mut total, mut worst) = (0, 0);
    for _ in 0..200 {
        let micros = ps2_rt::time::micros(ps2_rt::time::measure(|| body.step(Some(collision))));
        total += micros;
        worst = worst.max(micros);
    }
    (total / 200, worst)
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    level: Option<Res<Level>>,
    scenes: Res<Scenes>,
    story: Res<Story>,
    chains: Query<&Ragdoll>,
) {
    let Some(level) = level else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let (mean, worst) = scenes.collision(level.level).map_or((0, 0), step_cost);
    let chain = chains.get(level.chain).ok();
    // The chain: its links' worst error, its lowest point, and whether a link is in the
    // level.
    let (mut links_off, mut lowest_link, mut link_inside) = (0.0f32, f32::MAX, false);
    if let (Some(chain), Some(collision)) = (chain, scenes.collision(level.level)) {
        for i in 0..LINKS {
            links_off =
                links_off.max((chain.point(i).distance(chain.point(i + 1)) - LINK).abs() / LINK);
        }
        for i in 0..=LINKS {
            lowest_link = lowest_link.min(chain.point(i).y);
            link_inside |= collision.overlap_ball(chain.point(i), LINK_RADIUS - 0.01);
        }
    }
    let mut t = Checks::new();
    println!(
        "frame {}: settled {:?} frames after going limp and after being let go; dragged \
         point from {:.2} m up to {:.2} m over {} frames; pelvis lowest {:.3} m; frames \
         inside the level {}; rigid sticks off by {:.2} % at rest ({:.2} % while it \
         moved); bones' ends from their points {:.4} m at rest over {} frames ({:.4} m \
         while it moved); after the pull {:.4} m from the pose; standing, bones {:.4} m \
         from the pose; a step {} us mean, {} us worst; chain links off by {:.2} %, its \
         lowest point {:.3} m; work {} us",
        stats.frame,
        story.settled,
        story.drag_from,
        story.drag_top,
        story.drag_frames,
        story.lowest,
        story.inside,
        story.stretch * 100.0,
        story.stretch_moving * 100.0,
        story.bone_gap,
        story.bone_frames,
        story.bone_gap_moving,
        story.pull_gap,
        story.stand_gap,
        mean,
        worst,
        links_off * 100.0,
        lowest_link,
        stats.work_micros
    );
    t.check(
        "it went limp, fell down the steps and settled in time",
        story.settled[0].is_some_and(|f| f <= SETTLE_WITHIN) && story.lowest < START.y - 0.5,
    );
    t.check("no point went into the level (1 cm)", story.inside == 0);
    t.check(
        "lying at rest, the rigid sticks kept their lengths (1 %)",
        story.stretch <= 0.01,
    );
    t.check(
        "lying at rest, the bones were on the points (2 cm)",
        story.bone_frames >= 2 * LIE_FRAMES && story.bone_gap <= 0.02,
    );
    t.check(
        "dragged by the head, it came up at least half a metre",
        story.dragged.is_none() && story.drag_top - story.drag_from >= 0.5,
    );
    t.check(
        "let go, it settled again in time",
        story.settled[1].is_some_and(|f| f <= SETTLE_WITHIN),
    );
    t.check(
        "pulled into the standing pose, every point came within 5 cm of it",
        story.got_up > 10 && story.pull_gap <= 0.05,
    );
    t.check(
        "and the animation stood it there (1 mm)",
        story.stand_gap <= 0.001,
    );
    t.check(
        "the chain hung from its pin, its links kept (1 %), its end on the ground, none in the level",
        chain.is_some_and(|c| c.point(0) == PIN && c.settled())
            && links_off <= 0.01
            && lowest_link < LINK_RADIUS + 0.01
            && !link_inside,
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the figure is yours from now on
}
