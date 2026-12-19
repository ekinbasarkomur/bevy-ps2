//! Ledges: grab points and vaulting, on a small level made in code.
//!
//! - **grab points** ([`Ledges`]): the edges a character can take hold of, where a floor
//!   meets a wall below it with room above. A level from Blender gets them from the asset
//!   converter ([`Ledges::load`]); this one is made in code, so it finds its own once at
//!   the start ([`Ledges::find`]). The block under the low roof has none: there is no
//!   room to climb onto it;
//! - **the vault check** ([`vault_check`]): when ✕ is pressed, "is there a ledge in
//!   front of me, and what can I do with it?" A low one (waist to chest) is vaulted, in
//!   a short arc over a fence or up onto a block; a higher one within reach is grabbed:
//!   the character hangs from it. Pressing ✕ while hanging pulls it up (a simple move;
//!   real climbing is the next piece), and □ or ○ lets go;
//! - **debug drawing** (with the `debug` feature, on by default): the ledges near the
//!   character as yellow lines with a tick out of the wall, the one it would use in
//!   white.
//!
//! Left stick or d-pad: walk. ✕: vault, grab, pull up. □ or ○: let go. (Keyboard, on
//! the web and in the PC's window: W A S D, Space for ✕, C for □, V for ○.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and a script walks the character to the right and presses ✕ whenever there
//! is something to do, so that the automatic checks see the same thing on every machine.
//! In the PC's window and on the web page the character is the player's from the start;
//! F1 (or "Play by itself" on the page) starts the script.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Climber, Collision, Color, Display, FrameStats, LedgeMove, LedgeRules,
    Ledges, Mesh, Mesh3d, Meshes, Ps2Plugin, Text, vault_check,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(160, 190, 220);
/// Seconds a frame. The moves are worked out with this rather than the clock, so that
/// every machine moves the same.
const STEP: f32 = 0.02;
const WALK_SPEED: f32 = 3.0;
const GRAVITY: f32 = 9.8;
/// The character: what it can reach and how big it is (the engine's defaults: 1.8 m
/// tall, vaults ledges 0.5 to 1.3 m above its feet, grabs them up to 2.3 m).
const BODY: Climber = Climber {
    radius: 0.35,
    height: 1.8,
    reach: 0.5,
    vault_low: 0.5,
    vault_high: 1.3,
    grab_high: 2.3,
    hands_up: 2.0,
    over: 1.0,
};
/// Its capsule for walking starts this far above the feet, so that it slides over
/// anything lower (steps are walked up by following the ground instead).
const KNEE: f32 = 0.3;
const START: Vec3 = Vec3::new(-10.0, 0.0, 0.0);
/// How long a vault and a pull-up take, in seconds.
const VAULT_TIME: f32 = 0.45;
const PULL_TIME: f32 = 0.7;
/// The script hangs this many frames before pulling up.
const HANG_FRAMES: u32 = 25;
const CHECK_FRAME: u32 = 420;

/// The boxes of the level, left to right: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 6] = [
    // The ground.
    (
        Vec3::new(-14.0, -0.5, -8.0),
        Vec3::new(16.0, 0.0, 14.0),
        Color(110, 150, 95),
    ),
    // A fence 0.8 m high: vaulted over.
    (
        Vec3::new(-6.1, 0.0, -3.0),
        Vec3::new(-5.9, 0.8, 3.0),
        Color(150, 110, 80),
    ),
    // A block 1.1 m high: vaulted onto.
    (
        Vec3::new(-2.5, 0.0, -3.0),
        Vec3::new(-0.5, 1.1, 3.0),
        Color(175, 170, 160),
    ),
    // A block 2.1 m high: grabbed, then climbed.
    (
        Vec3::new(2.0, 0.0, -3.0),
        Vec3::new(4.0, 2.1, 3.0),
        Color(160, 150, 175),
    ),
    // A block 1 m high under a roof 1.2 m above it: no room on top, so no ledge.
    (
        Vec3::new(7.0, 0.0, -3.0),
        Vec3::new(9.0, 1.0, 3.0),
        Color(175, 160, 140),
    ),
    (
        Vec3::new(6.5, 2.2, -3.5),
        Vec3::new(9.5, 2.5, 3.5),
        Color(120, 100, 90),
    ),
];

/// The level's collision and its grab points.
#[derive(Resource)]
struct Level {
    collision: Collision,
    ledges: Ledges,
}

/// What the character is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Walking,
    /// In the air on its way from `from` to `to`, `t` from 0 to 1: a vault (an arc that
    /// clears `top`) or a pull-up (up first, then in).
    Vaulting {
        from: Vec3,
        to: Vec3,
        top: f32,
        t: f32,
    },
    PullingUp {
        from: Vec3,
        to: Vec3,
        t: f32,
    },
    Hanging {
        at: Vec3,
        up_to: Option<Vec3>,
        frames: u32,
    },
}

#[derive(Component)]
struct Runner {
    doing: Doing,
    facing: Vec3,
    fall: f32,
}

#[derive(Component)]
struct Hud;

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    vaults_over: u32,
    vaults_onto: u32,
    grabs: u32,
    pull_ups: u32,
    /// The highest the feet stood (walking, not in a move).
    highest_stand: f32,
    /// Frames on which the walking capsule ended a move inside the level: must stay 0.
    inside: u32,
    /// The ledge move the character could make now, if ✕ were pressed.
    offer: Option<LedgeMove>,
}

fn main() {
    println!("ledges");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, hud).chain())
        .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, draw.after(run));
    }
    app.run();
}

/// The twelve triangles of a box from `low` to `high`, corners anticlockwise from
/// outside. Neighbouring faces share their corners exactly, which is how the ledge
/// finder knows that a top and a side meet at an edge.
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

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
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
    let collision = Collision::from_triangles(triangles);
    // Once, when the level is built: the grab points, by the converter's rules.
    let ledges = Ledges::find(&collision, &LedgeRules::default());
    println!(
        "{} ledge pieces, in lookup squares of {} m",
        ledges.len(),
        ledges.cell_size()
    );
    commands.insert_resource(Level { collision, ledges });
    // The character is drawn as a box as tall and wide as it is, its origin at its feet
    // (the box is moved up inside a child).
    let body = meshes.add(Mesh::cuboid(Vec3::new(
        BODY.radius * 2.0,
        BODY.height,
        BODY.radius * 2.0,
    )));
    commands
        .spawn((
            Runner {
                doing: Doing::Walking,
                facing: Vec3::X,
                fall: 0.0,
            },
            Transform::from_translation(START),
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d::new(body, Color(240, 200, 60)),
                Transform::from_xyz(0.0, BODY.height * 0.5, 0.0),
            ));
        });
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(1.5, 5.0, 12.5).looking_at(Vec3::new(1.5, 1.0, 0.0), Vec3::Y),
    ));
    // Two lines at the top: what it is doing (and what the buttons would do), and the
    // count of moves.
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

/// The walking capsule's middle, for feet at `feet`.
fn capsule(feet: Vec3) -> (Vec3, f32) {
    let half = (BODY.height - KNEE) * 0.5 - BODY.radius;
    (feet + Vec3::Y * (KNEE + BODY.radius + half), half)
}

/// The stick (or the script), ✕ and □/○, as (walk direction, ✕ pressed, let go).
fn controls(
    frame: u32,
    runner: &Runner,
    offer: Option<LedgeMove>,
    gamepads: &Query<&Gamepad>,
) -> (Vec2, bool, bool) {
    if frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: always to the right; ✕ whenever there is something to do, and
        // after hanging a moment.
        let jump = match runner.doing {
            Doing::Walking => offer.is_some(),
            Doing::Hanging { frames, .. } => frames >= HANG_FRAMES,
            _ => false,
        };
        return (Vec2::X, jump, false);
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return (Vec2::ZERO, false, false);
    };
    let mut stick = gamepad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = gamepad.dpad();
    }
    // Up on the stick is away from the camera.
    (
        Vec2::new(stick.x, -stick.y).clamp_length_max(1.0),
        gamepad.just_pressed(GamepadButton::South),
        gamepad.just_pressed(GamepadButton::West) || gamepad.just_pressed(GamepadButton::East),
    )
}

fn run(
    stats: Res<FrameStats>,
    level: Res<Level>,
    gamepads: Query<&Gamepad>,
    mut story: ResMut<Story>,
    mut runners: Query<(&mut Transform, &mut Runner)>,
) {
    let Ok((mut at, mut runner)) = runners.single_mut() else {
        return;
    };
    let (collision, ledges) = (&level.collision, &level.ledges);
    let mut feet = at.translation;
    // What ✕ would do now: asked every frame here only to show it and to let the
    // script decide; a game asks only when the button is pressed.
    story.offer = match runner.doing {
        Doing::Walking if runner.fall == 0.0 => {
            vault_check(collision, ledges, feet, runner.facing, &BODY)
        }
        _ => None,
    };
    let (wish, jump, let_go) = controls(stats.frame, &runner, story.offer, &gamepads);
    match runner.doing {
        Doing::Walking => {
            if wish != Vec2::ZERO {
                runner.facing = Vec3::new(wish.x, 0.0, wish.y);
            }
            match story.offer {
                Some(LedgeMove::Vault(vault)) if jump => {
                    runner.doing = Doing::Vaulting {
                        from: feet,
                        to: vault.over_to,
                        top: vault.top.y,
                        t: 0.0,
                    };
                    if vault.onto {
                        story.vaults_onto += 1;
                    } else {
                        story.vaults_over += 1;
                    }
                }
                Some(LedgeMove::Grab(grab)) if jump => {
                    // Turn to the wall and hang.
                    runner.facing = -grab.normal;
                    runner.doing = Doing::Hanging {
                        at: grab.hang,
                        up_to: grab.up_to,
                        frames: 0,
                    };
                    feet = grab.hang;
                    story.grabs += 1;
                }
                _ => {
                    feet = walk(collision, feet, wish, &mut runner.fall);
                    let (middle, half) = capsule(feet);
                    story.inside +=
                        collision.overlap_capsule(middle, BODY.radius - 0.01, half) as u32;
                    if runner.fall == 0.0 {
                        story.highest_stand = story.highest_stand.max(feet.y);
                    }
                }
            }
        }
        Doing::Vaulting { from, to, top, t } => {
            let t = (t + STEP / VAULT_TIME).min(1.0);
            // Along a straight line, lifted by an arc that clears the top by 0.1 m.
            let lift = (top + 0.1 - (from.y + to.y) * 0.5).max(0.0);
            feet = from.lerp(to, t) + Vec3::Y * (lift * 4.0 * t * (1.0 - t));
            runner.doing = if t < 1.0 {
                Doing::Vaulting { from, to, top, t }
            } else {
                Doing::Walking
            };
        }
        Doing::Hanging {
            at: hang,
            up_to,
            frames,
        } => {
            feet = hang;
            runner.doing = match up_to {
                Some(to) if jump => {
                    story.pull_ups += 1;
                    Doing::PullingUp {
                        from: hang,
                        to,
                        t: 0.0,
                    }
                }
                // Letting go: walking again, and falling if the feet are off the ground.
                _ if let_go => Doing::Walking,
                _ => Doing::Hanging {
                    at: hang,
                    up_to,
                    frames: frames + 1,
                },
            };
        }
        Doing::PullingUp { from, to, t } => {
            let t = (t + STEP / PULL_TIME).min(1.0);
            // Up first (in the first 60% of the time), then in over the edge.
            let up = (t / 0.6).min(1.0);
            let ahead = ((t - 0.5) / 0.5).max(0.0);
            feet = Vec3::new(
                from.x + (to.x - from.x) * ahead,
                from.y + (to.y - from.y) * up,
                from.z + (to.z - from.z) * ahead,
            );
            runner.doing = if t < 1.0 {
                Doing::PullingUp { from, to, t }
            } else {
                Doing::Walking
            };
        }
    }
    at.translation = feet;
    // Face the way it is going.
    let facing = runner.facing;
    at.rotation = bevy_math::Quat::from_rotation_y(ps2_rt::float::atan2(facing.x, facing.z));
}

/// One frame of walking: sweep the capsule along the ground and slide along what it
/// touches, then follow the ground: up steps, down slopes, and off edges with gravity.
fn walk(collision: &Collision, mut feet: Vec3, wish: Vec2, fall: &mut f32) -> Vec3 {
    let mut motion = Vec3::new(wish.x, 0.0, wish.y) * WALK_SPEED * STEP;
    for _ in 0..3 {
        if motion.length_squared() < 1e-10 {
            break;
        }
        let (middle, half) = capsule(feet);
        let Some(hit) = collision.sweep_capsule(middle, middle + motion, BODY.radius, half) else {
            feet += motion;
            break;
        };
        feet += motion.normalize_or_zero() * (hit.distance - 0.002).max(0.0);
        let rest = motion * (1.0 - hit.time);
        let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        motion = rest - normal * rest.dot(normal).min(0.0);
    }
    // The ground: the highest floor no more than a knee above the feet.
    let ground = collision.ground(feet, KNEE);
    match ground {
        Some(y) if *fall == 0.0 && y >= feet.y - 0.05 => feet.y = y,
        _ => {
            *fall += GRAVITY * STEP;
            feet.y -= *fall * STEP;
            if let Some(y) = ground
                && feet.y <= y
            {
                feet.y = y;
                *fall = 0.0;
            }
        }
    }
    feet
}

fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    runners: Query<&Runner>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(runner) = runners.single() else {
        return;
    };
    let doing = match (runner.doing, story.offer) {
        (Doing::Walking, Some(LedgeMove::Vault(_))) => "X: VAULT",
        (Doing::Walking, Some(LedgeMove::Grab(_))) => "X: GRAB",
        (Doing::Walking, None) => "WALK",
        (Doing::Vaulting { .. }, _) => "VAULTING",
        (Doing::Hanging { up_to: Some(_), .. }, _) => "HANGING  X: UP  SQUARE: DROP",
        (Doing::Hanging { .. }, _) => "HANGING  SQUARE: DROP",
        (Doing::PullingUp { .. }, _) => "PULLING UP",
    };
    let counts = format!(
        "VAULTS {}  GRABS {}",
        story.vaults_over + story.vaults_onto,
        story.grabs
    );
    for (n, mut text) in texts.iter_mut().enumerate() {
        text.text = if n == 0 { doing.into() } else { counts.clone() };
    }
}

/// The ledges near the character, and the one ✕ would use.
#[cfg(feature = "debug")]
fn draw(
    level: Res<Level>,
    story: Res<Story>,
    mut debug: ResMut<bevy_ps2::DebugDraw>,
    runners: Query<&Transform, With<Runner>>,
) {
    for at in &runners {
        debug.ledges(
            &level.ledges,
            at.translation + Vec3::Y,
            4.0,
            Color(255, 220, 60),
        );
    }
    let white = Color(255, 255, 255);
    match story.offer {
        Some(LedgeMove::Vault(vault)) => {
            debug.cross(vault.top, 0.25, white);
            debug.cross(vault.over_to, 0.25, white);
        }
        Some(LedgeMove::Grab(grab)) => {
            debug.cross(grab.hands, 0.25, white);
            debug.ray(grab.hands, grab.normal * 0.5, white);
        }
        None => {}
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    level: Option<Res<Level>>,
    story: Res<Story>,
    runners: Query<(&Transform, &Runner)>,
) {
    let Some(level) = level else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let (collision, ledges) = (&level.collision, &level.ledges);
    let mut t = Checks::new();
    let runner = runners.single().ok();
    let feet = runner.map(|(at, _)| at.translation);
    println!(
        "frame {}: {} ledge pieces; {} vaults over, {} onto, {} grabs, {} pull-ups; \
         highest stand {:.2} m; feet at {:?}, doing {:?}; work {} us",
        stats.frame,
        ledges.len(),
        story.vaults_over,
        story.vaults_onto,
        story.grabs,
        story.pull_ups,
        story.highest_stand,
        feet,
        runner.map(|(_, r)| r.doing),
        stats.work_micros
    );

    // The ledges that were found.
    let at = |x: f32, y: f32| {
        ledges
            .near(Vec3::new(x, y, 0.5), 0.05)
            .map(|near| near.normal)
            .collect::<Vec<_>>()
    };
    t.check(
        "the fence has a ledge on each side, facing out of it",
        matches!(at(-6.1, 0.8)[..], [n] if (n + Vec3::X).length() < 1e-4)
            && matches!(at(-5.9, 0.8)[..], [n] if (n - Vec3::X).length() < 1e-4),
    );
    t.check(
        "the low and the high block have a ledge along their top edges",
        at(-2.5, 1.1).len() == 1 && at(2.0, 2.1).len() == 1 && at(4.0, 2.1).len() == 1,
    );
    t.check(
        "the block under the roof has none (no room above it); the roof has its own",
        at(7.0, 1.0).is_empty() && at(9.0, 1.0).is_empty() && at(6.5, 2.5).len() == 1,
    );

    // What the character did.
    t.check(
        "it vaulted over the fence and onto the low block",
        story.vaults_over == 1 && story.vaults_onto == 1,
    );
    t.check(
        "it grabbed the high block, pulled itself up and stood on top",
        story.grabs == 1 && story.pull_ups == 1 && (story.highest_stand - 2.1).abs() < 1e-3,
    );
    t.check("walking, it never went into the level", story.inside == 0);
    t.check(
        "it ended on the ground against the block under the roof, with nothing to do",
        feet.is_some_and(|f| {
            (f.x - (7.0 - BODY.radius)).abs() < 0.01 && f.y == 0.0 && f.z.abs() < 1e-3
        }) && story.offer.is_none(),
    );

    // Single questions, whose answers are known.
    let ask = |x: f32, facing: Vec3| {
        vault_check(collision, ledges, Vec3::new(x, 0.0, 0.5), facing, &BODY)
    };
    t.check(
        "facing the fence from 0.6 m: a vault over it, landing on the far side",
        matches!(ask(-6.7, Vec3::X), Some(LedgeMove::Vault(v))
            if !v.onto && v.over_to.x > -5.9 + BODY.radius && v.over_to.y == 0.0
                && (v.height - 0.8).abs() < 1e-4),
    );
    t.check(
        "facing away from it, or 2 m from it: nothing",
        ask(-6.7, -Vec3::X).is_none() && ask(-8.0, Vec3::X).is_none(),
    );
    t.check(
        "facing the high block: a grab, the feet hanging a radius out from the wall",
        matches!(ask(1.4, Vec3::X), Some(LedgeMove::Grab(g))
            if (g.hands - Vec3::new(2.0, 2.1, 0.5)).length() < 1e-4
                && (g.hang.x - (2.0 - BODY.radius - 0.02)).abs() < 1e-4
                && g.up_to.is_some_and(|up| (up.y - 2.1).abs() < 1e-4 && up.x > 2.0)),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the character is yours from now on
}
