//! Aim: aim assist ([`Assist`]) and nothing else. A view from where a player stands,
//! turned with the right stick, and five targets round it: one near, one far, one near
//! the far one, one high up, and one behind a wall.
//!
//! - **the pull**: a target near the middle of the screen draws the view onto itself, a
//!   share of the angle each frame, never past it; further off than the cone, it does
//!   nothing ([`assist`]);
//! - **the slow-down**: over a target the stick turns the view more slowly
//!   ([`Assist::slow`], applied in [`control`]);
//! - **walls**: the target behind the wall never pulls, although it is in the cone;
//! - **`prefer`**: with two targets in the cone, [`AssistPrefer::Centre`] takes the one
//!   nearest the middle, [`AssistPrefer::Nearest`] the nearest in metres;
//! - **on and off**: with the assist off nothing moves the view but the stick.
//!
//! The target that helps turns orange. On screen: assist on or off, which `prefer`,
//! which target helps, this frame's turn (milliradians, across and up) and the stick's
//! speed.
//!
//! Right stick: turn the view. ✕: assist on or off. □: centre or nearest. (Mouse and
//! keyboard on the web and in the PC's window: move the mouse to turn, Space and C.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a
//! [`Recording`] plays in place of the controller (it presses the buttons) and a script
//! puts the view at each test's starting angle; the assist then does the rest, so the
//! checks see the same thing on every machine. In the PC's window and on the web page
//! the controller is the player's from the start; F1 (or "Play by itself" on the page)
//! starts the script.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{EulerRot, Quat, Vec2, Vec3};
use bevy_ps2::{
    Assist, AssistHelp, AssistPrefer, Camera3d, ClearColor, Collision, Color, Controllers, Display,
    FrameStats, Mesh, Mesh3d, Meshes, Port, Ps2Plugin, Quad, Recording, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{float::atan2, println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
const WHITE: Color = Color(240, 240, 240);
const HELPED: Color = Color(250, 150, 40);
/// Where the player's eyes are: the view turns about this point and does not move.
const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);
/// The targets, in this order (the index [`AssistHelp::target`] names), with their names
/// for the screen.
const NEAR: usize = 0;
const FAR: usize = 1;
const BESIDE: usize = 2;
const WALLED: usize = 4;
const TARGETS: [(Vec3, &str); 5] = [
    // 7 m away, to the right.
    (Vec3::new(1.5, 1.6, -7.0), "NEAR"),
    // 22 m away, a little to the left.
    (Vec3::new(-2.0, 1.6, -22.0), "FAR"),
    // 8 m away, 0.08 radians further left than the far one: the two are in the cone
    // together when the view is between them.
    (Vec3::new(-1.36, 1.6, -7.88), "BESIDE"),
    // High up on the left.
    (Vec3::new(-6.0, 5.0, -14.0), "HIGH"),
    // On the right, behind the wall.
    (Vec3::new(5.0, 1.6, -16.0), "WALLED"),
];
const BALL: f32 = 0.4;
/// The wall hiding the last target: from low to high corner.
const WALL: (Vec3, Vec3) = (Vec3::new(2.0, 0.0, -11.0), Vec3::new(5.0, 3.0, -10.5));
/// How fast the stick turns the view at full tilt, radians a second.
const TURN_SPEED: f32 = 2.5;
/// The assist's settings: the defaults, with a reach that covers the scene. Every field
/// is a setting; ✕ and □ change `prefer` and whether it is used at all.
const ASSIST: Assist = Assist {
    cone: 0.12,
    pull: 6.0,
    slow: 0.6,
    reach: 40.0,
    prefer: AssistPrefer::Centre,
};

/// Frame at which the automatic checks run; the script plays until then.
const CHECK_FRAME: u32 = 170;
/// What each of the script's tests measures.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Test {
    /// 0.3 radians right of the near target: outside the cone, nothing else in it.
    Outside,
    /// 0.07 radians left of the near target: inside the cone.
    Pull,
    /// 0.06 radians right of the walled target: inside the cone, nothing else in it.
    Walled,
    /// Between the far target and the one beside it, 0.02 from the far one and 0.06
    /// from the one beside it: Centre takes the far one, Nearest the one beside it.
    Centre,
    Nearest,
    /// The assist switched off, at the pull's starting angle.
    Off,
}
/// The tests: from the frame it starts (the view is put at its angle then) to the frame
/// before it ends, what it measures, which target the starting angle is taken from, and
/// how far to the left of it (radians of yaw; negative is to the right).
const SCRIPT: [(u32, u32, Test, usize, f32); 6] = [
    (20, 38, Test::Outside, NEAR, -0.3),
    (40, 68, Test::Pull, NEAR, 0.07),
    (70, 88, Test::Walled, WALLED, -0.06),
    (90, 98, Test::Centre, FAR, 0.02),
    (105, 120, Test::Nearest, FAR, 0.02),
    (130, 148, Test::Off, NEAR, 0.07),
];
/// The buttons the recording presses, at these frames (it starts on frame 2), each
/// between two tests: □ to Nearest before the Nearest test, □ back to Centre, ✕ off
/// before the Off test, ✕ on after it.
const PRESSES: [(u32, GamepadButton); 4] = [
    (100, GamepadButton::West),
    (122, GamepadButton::West),
    (125, GamepadButton::South),
    (155, GamepadButton::South),
];

#[derive(Component)]
struct Target(usize);

#[derive(Component)]
struct Hud(usize);

#[derive(Component)]
struct Crosshair;

/// Where the player looks (radians; yaw 0 looks along −z, more turns left), and the
/// assist's switches.
#[derive(Resource)]
struct Look {
    yaw: f32,
    pitch: f32,
    on: bool,
    prefer: AssistPrefer,
    /// How fast the stick turns the view, from last frame's assist (1: its usual speed).
    slow: f32,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            yaw: 0.0,
            pitch: 0.0,
            on: true,
            prefer: ASSIST.prefer,
            slow: 1.0,
        }
    }
}

/// What the assist did, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    /// This frame's help.
    help: Option<AssistHelp>,
    /// Each frame of each test: the test, the help, and how far the view's yaw is left
    /// of the test's target after the help (radians).
    frames: Vec<(Test, AssistHelp, f32)>,
    /// Frames on which a button changed a switch.
    presses: Vec<u32>,
}

fn main() {
    println!("aim");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Look>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, assist, look, hud).chain())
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

/// The level: a floor and the wall, triangles for the assist's line of sight.
#[derive(Resource)]
struct Level(Collision);

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    let floor = (Vec3::new(-15.0, -0.5, -30.0), Vec3::new(15.0, 0.0, 5.0));
    let mut triangles = Vec::new();
    for ((low, high), color) in [(floor, Color(110, 150, 95)), (WALL, Color(160, 130, 110))] {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    commands.insert_resource(Level(Collision::from_triangles(triangles)));

    // The targets: balls, each on a thin post down to the floor.
    let ball = meshes.add(Mesh::sphere(BALL, 6, 10));
    let post = meshes.add(Mesh::cuboid(Vec3::new(0.08, 1.0, 0.08)));
    for (index, (at, _)) in TARGETS.iter().enumerate() {
        commands.spawn((
            Target(index),
            Mesh3d::new(ball, WHITE),
            Transform::from_translation(*at),
        ));
        commands.spawn((
            Mesh3d::new(post, Color(90, 90, 90)),
            Transform::from_xyz(at.x, (at.y - BALL) * 0.5, at.z).with_scale(Vec3::new(
                1.0,
                at.y - BALL,
                1.0,
            )),
        ));
    }

    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_translation(EYE),
    ));
    for size in [Vec2::new(14.0, 2.0), Vec2::new(2.0, 14.0)] {
        commands.spawn((
            Crosshair,
            Quad {
                size,
                color: Color(255, 255, 255),
            },
            Transform::IDENTITY,
        ));
    }
    let top = display.screen.height as f32 / 2.0 - 24.0;
    for line in 0..3 {
        commands.spawn((
            Hud(line),
            Text::new("", 2, Color(255, 255, 255)),
            Transform::from_xyz(0.0, top - 20.0 * line as f32, 0.0),
        ));
    }
}

/// The yaw and pitch that put target `index` in the middle of the screen.
fn angles_to(index: usize) -> (f32, f32) {
    let way = TARGETS[index].0 - EYE;
    (
        atan2(-way.x, -way.z),
        atan2(way.y, Vec2::new(way.x, way.z).length()),
    )
}

/// The test running on `frame`, with its start, target and starting offset.
fn test_at(frame: u32) -> Option<(u32, Test, usize, f32)> {
    if !bevy_ps2::self_play() {
        return None;
    }
    SCRIPT
        .iter()
        .find(|test| (test.0..test.1).contains(&frame))
        .map(|&(from, _, test, index, off)| (from, test, index, off))
}

/// The controller (in the script, the recording) turns the view and works the switches;
/// at the start of each of the script's tests the view is put at its angle.
fn control(
    time: Res<Time>,
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut controllers: ResMut<Controllers>,
    mut look: ResMut<Look>,
    mut story: ResMut<Story>,
) {
    if stats.frame == 1 && bevy_ps2::self_play() {
        // Nobody holds a controller in a test: a recording does, from frame 2.
        let mut script = Recording::new();
        let mut at = 2;
        for (frame, button) in PRESSES {
            script = script.wait(frame - at).hold(button, 1);
            at = frame + 1;
        }
        controllers.play(Port::ONE, script.wait(CHECK_FRAME - at));
    }
    if let Some((from, _, index, off)) = test_at(stats.frame)
        && stats.frame == from
    {
        let (yaw, pitch) = angles_to(index);
        (look.yaw, look.pitch) = (yaw + off, pitch);
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    if gamepad.just_pressed(GamepadButton::South) {
        look.on = !look.on;
        story.presses.push(stats.frame);
    }
    if gamepad.just_pressed(GamepadButton::West) {
        look.prefer = match look.prefer {
            AssistPrefer::Centre => AssistPrefer::Nearest,
            AssistPrefer::Nearest => AssistPrefer::Centre,
        };
        story.presses.push(stats.frame);
    }
    let stick = gamepad.right_stick();
    if stick.length_squared() >= 0.04 {
        let turn = stick * TURN_SPEED * look.slow * time.delta_secs();
        look.yaw -= turn.x;
        look.pitch = (look.pitch + turn.y).clamp(-1.2, 1.2);
    }
}

/// One frame of aim assist on the angles the player commands. With the assist off it is
/// not asked at all: the view is the stick's alone.
fn assist(
    time: Res<Time>,
    stats: Res<FrameStats>,
    level: Res<Level>,
    mut look: ResMut<Look>,
    mut story: ResMut<Story>,
    mut targets: Query<(&Target, &mut Mesh3d)>,
) {
    let help = if look.on {
        let assist = Assist {
            prefer: look.prefer,
            ..ASSIST
        };
        let points = TARGETS.iter().map(|(at, _)| *at);
        assist.help(
            EYE,
            look.yaw,
            look.pitch,
            points,
            Some(&level.0),
            time.delta_secs(),
        )
    } else {
        AssistHelp::NONE
    };
    look.yaw += help.turn.x;
    look.pitch += help.turn.y;
    look.slow = help.slow;
    story.help = Some(help);
    for (target, mut mesh) in &mut targets {
        mesh.color = if help.target == Some(target.0) {
            HELPED
        } else {
            WHITE
        };
    }
    if let Some((_, test, index, _)) = test_at(stats.frame) {
        let left = look.yaw - angles_to(index).0;
        story.frames.push((test, help, left));
    }
}

/// The camera at the eye, looking along the view.
fn look(look: Res<Look>, mut cameras: Query<&mut Transform, With<Camera3d>>) {
    if let Ok(mut camera) = cameras.single_mut() {
        camera.rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
    }
}

/// Three lines: the switches, the target, the turn and the stick's speed.
fn hud(
    stats: Res<FrameStats>,
    look: Res<Look>,
    story: Res<Story>,
    mut texts: Query<(&Hud, &mut Text)>,
    mut crosshair: Query<&mut Quad, With<Crosshair>>,
) {
    let help = story.help.unwrap_or(AssistHelp::NONE);
    for mut quad in &mut crosshair {
        quad.color = if help.target.is_some() {
            HELPED
        } else {
            Color(255, 255, 255)
        };
    }
    if stats.frame % 5 != 0 {
        return;
    }
    for (line, mut text) in &mut texts {
        text.text = match line.0 {
            0 => format!(
                "ASSIST {}  {}",
                if look.on { "ON" } else { "OFF" },
                match look.prefer {
                    AssistPrefer::Centre => "CENTRE",
                    AssistPrefer::Nearest => "NEAREST",
                }
            ),
            1 => format!(
                "TARGET {}",
                help.target.map_or("NONE", |index| TARGETS[index].1)
            ),
            _ => format!(
                "TURN {:+.1} {:+.1}  SLOW {:.2}",
                help.turn.x * 1000.0,
                help.turn.y * 1000.0,
                help.slow
            ),
        };
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(stats: Res<FrameStats>, story: Res<Story>, level: Option<Res<Level>>) {
    let Some(level) = level else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let of = |test: Test| {
        story
            .frames
            .iter()
            .filter(move |(which, ..)| *which == test)
            .map(|(_, help, left)| (*help, *left))
    };
    let count = |test: Test| of(test).count();
    println!(
        "frame {}: presses on frames {:?}; frames per test: outside {}, pull {}, walled {}, \
         centre {}, nearest {}, off {}; the pull's offsets {:?}",
        stats.frame,
        story.presses,
        count(Test::Outside),
        count(Test::Pull),
        count(Test::Walled),
        count(Test::Centre),
        count(Test::Nearest),
        count(Test::Off),
        of(Test::Pull).map(|(_, left)| left).collect::<Vec<_>>(),
    );

    t.check(
        "the recording pressed the four buttons",
        story.presses.len() == PRESSES.len(),
    );
    // Outside the cone: no target, no turn, the stick at its usual speed, the view
    // where the script put it.
    t.check(
        "outside the cone nothing moves",
        count(Test::Outside) > 15
            && of(Test::Outside)
                .all(|(help, left)| help == AssistHelp::NONE && (left + 0.3).abs() < 1e-5),
    );
    // Inside: the near target, closer every frame, never past it, nearly there by the end.
    let pull: Vec<(AssistHelp, f32)> = of(Test::Pull).collect();
    t.check(
        "inside the cone the near target pulls and slows the stick",
        pull.len() > 20
            && pull.iter().all(|(help, _)| {
                help.target == Some(NEAR) && help.slow == ASSIST.slow && help.turn.x < 0.0
            }),
    );
    t.check(
        "the pull closes every frame and never passes",
        pull.first().is_some_and(|&(_, left)| left < 0.07)
            && pull
                .windows(2)
                .all(|pair| pair[1].1 < pair[0].1 && pair[1].1 >= 0.0)
            && pull.last().is_some_and(|&(_, left)| left < 0.02),
    );
    // The walled target: in the cone (without the level it would pull), but it never does.
    let (yaw, pitch) = angles_to(WALLED);
    let points = TARGETS.iter().map(|(at, _)| *at);
    let unwalled = ASSIST.help(EYE, yaw - 0.06, pitch, points, None, 1.0 / 60.0);
    t.check(
        "the target behind the wall never pulls",
        unwalled.target == Some(WALLED)
            && count(Test::Walled) > 15
            && of(Test::Walled)
                .all(|(help, left)| help == AssistHelp::NONE && (left + 0.06).abs() < 1e-5),
    );
    // Centre and Nearest from the same place: the far target, then the one beside it.
    let first = |test: Test| of(test).next().and_then(|(help, _)| help.target);
    t.check(
        "Centre takes the target nearest the middle, Nearest the nearest in metres",
        first(Test::Centre) == Some(FAR) && first(Test::Nearest) == Some(BESIDE),
    );
    t.check(
        "each keeps its own target, and Nearest draws the view across to the one beside",
        of(Test::Centre).all(|(help, _)| help.target == Some(FAR))
            && of(Test::Nearest).all(|(help, _)| help.target == Some(BESIDE))
            && of(Test::Nearest)
                .next_back()
                .is_some_and(|(_, left)| left > 0.03),
    );
    // Off: the pull's starting angle again, and nothing.
    t.check(
        "with the assist off nothing moves",
        count(Test::Off) > 15
            && of(Test::Off)
                .all(|(help, left)| help == AssistHelp::NONE && (left - 0.07).abs() < 1e-5),
    );
    // And the level is what blocks: the line to the walled target meets the wall.
    let way = TARGETS[WALLED].0 - EYE;
    t.check(
        "the wall is between the eye and the walled target",
        level
            .0
            .ray(EYE, way.normalize(), way.length())
            .is_some_and(|hit| hit.point.z <= WALL.1.z + 0.01),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the controller is yours from now on
}
