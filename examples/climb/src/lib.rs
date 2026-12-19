//! Climbing: a figure grabs a shelf on a wall, lets go, grabs it again, moves along it
//! hand over hand, reaches up to the top of the wall and pulls itself up.
//!
//! ```text
//! make-assets.py   makes the figure (run it again to change it)
//! assets/          characters/CH_Climber.glb   boxes on thirteen bones, arms without
//!                                              hand bones; animations "Stand", "March"
//! src/             this file
//! ```
//!
//! - **the climb** ([`Climb`]): the engine's helper for a character hanging from a ledge.
//!   The game asks [`vault_check`] whether there is something to grab when ✕ is pressed,
//!   starts a `Climb` from the answer, and then each frame hands it the controls
//!   ([`ClimbInput`]) and puts the character where it says ([`Climb::feet`]). It moves
//!   the hands along the ledge (and on to the next piece of it), up to a ledge above, over
//!   the top; it says what it is doing ([`ClimbState`]) for the game to pick its
//!   animation and to know when the climb is over;
//! - **the body on a spring** ([`Spring`]): the body hangs from the hands on a critically
//!   damped spring, so it follows them smoothly and never swings past where it should
//!   hang. The checks watch for that;
//! - **hands on the ledge** ([`HandIk`]): the figure has no climbing animation; every
//!   frame its arms are turned at the shoulder and elbow so that its hands are where the
//!   climb holds the ledge.
//!
//! The level is made in code: a wall 3.1 m high with a shelf on part of it, 2.1 m up.
//! The shelf is too high to vault and low enough to grab; it is too narrow to stand on,
//! so from its end the way on is up and across, to the top of the wall beside it. Its grab points are found once
//! ([`Ledges::find`]); the shelf's is cut in two where the lookup squares meet (z = 0),
//! as a converter's long ledges are, and the climb crosses the cut.
//!
//! Left stick or d-pad: walk; while hanging, along the ledge. ✕: grab; while hanging,
//! pull up; with the stick up, reach for the ledge above. □: let go. (Keyboard, on the
//! web and in the PC's window: W A S D, Space for ✕, C for □.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script plays:
//! walk to the wall, grab, let go, grab again, along the shelf to the right, up to the
//! top, over it. In the PC's window and on the web page the figure is the player's from
//! the start; F1 (or "Play by itself" on the page) starts the script.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Camera3d, ClearColor, Climb, ClimbInput, ClimbRules, ClimbState, Collision,
    Color, Display, FrameStats, HandIk, LedgeMove, LedgeRules, Ledges, Leg, Mesh, Mesh3d, Meshes,
    Ps2Plugin, SceneId, Scenes, Text, vault_check,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(165, 195, 225);
/// Seconds a frame. The moves are worked out with this rather than the clock, so that
/// every machine moves the same.
const STEP: f32 = 0.02;
const WALK_SPEED: f32 = 3.0;
const GRAVITY: f32 = 9.8;
/// The walking capsule starts this far above the feet (see examples/ledges).
const KNEE: f32 = 0.3;
const START: Vec3 = Vec3::new(0.0, 0.0, -2.0);
/// The middle of the hand, along the forearm from the elbow (as make-assets.py makes it).
const HAND: f32 = 0.36;
/// The script: hangs this many frames before letting go, before moving on, before
/// pulling up. The checks look at the hands from `SETTLED` frames on, when the body
/// has come (to within a centimetre) to where it hangs.
const HANG_FRAMES: u32 = 30;
const SETTLED: u32 = 25;
/// Where the shelf ends, to the climber's right (z).
const SHELF_END: f32 = 0.5;
const CHECK_FRAME: u32 = 520;

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 3] = [
    // The ground.
    (
        Vec3::new(-8.0, -0.5, -8.0),
        Vec3::new(12.0, 0.0, 8.0),
        Color(110, 150, 95),
    ),
    // The wall, its face towards −x at x = 4.
    (
        Vec3::new(4.0, 0.0, -5.0),
        Vec3::new(6.0, 3.1, 5.0),
        Color(170, 160, 150),
    ),
    // The shelf on it, 0.4 m deep.
    (
        Vec3::new(3.6, 2.0, -3.0),
        Vec3::new(4.0, 2.1, SHELF_END),
        Color(140, 110, 90),
    ),
];

/// The level's collision, its grab points, and how the figure climbs.
#[derive(Resource)]
struct Level {
    collision: Collision,
    ledges: Ledges,
    rules: ClimbRules,
    figure: SceneId,
    hero: Entity,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// On its feet (or falling: `fall` is its speed down).
    Walking {
        fall: f32,
    },
    Climbing(Climb),
}

#[derive(Component)]
struct Runner {
    doing: Doing,
    facing: Vec3,
    /// Frames since the climb's state last changed.
    frames: u32,
}

#[derive(Component)]
struct Hud;

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    grabs: u32,
    drops: u32,
    /// Stood on the ground again after letting go.
    landed: bool,
    /// Ledge pieces held while moving along the shelf (changes of piece).
    crossings: u32,
    reaches: u32,
    pull_ups: u32,
    climbed_up: bool,
    /// The most the body went past where its spring pulls it (above the hang point
    /// while hanging or reaching, above the top while pulling up), in metres.
    overshoot: f32,
    /// The most the climb's hands were from the ledge while hanging still.
    hands_off_ledge: f32,
    /// The most the figure's hands (its bones, after HandIk) were from where the climb
    /// put them, while hanging still; and on how many frames that was measured.
    ik_gap: f32,
    ik_frames: u32,
    /// Frames on which the walking capsule ended a move inside the level: must stay 0.
    inside: u32,
    /// The longest `Climb::update` took, in microseconds.
    worst_micros: u32,
    offer: Option<LedgeMove>,
}

fn main() {
    println!("climb");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, hud).chain())
        .add_systems(First, (watch, checks).chain())
        .run();
}

/// The twelve triangles of a box from `low` to `high`, corners anticlockwise from
/// outside (see examples/ledges).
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
    println!("{} ledge pieces", ledges.len());

    // The figure, spawned under an entity of our own whose `Transform` is where its feet
    // are. `HandIk` goes on that entity, with the names of the arm bones in Blender; the
    // hand is 0.36 m along the forearm (there are no hand bones).
    let figure = scenes
        .load("characters/CH_Climber.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the figure: {error:?}"));
    let hero = commands
        .spawn((
            Runner {
                doing: Doing::Walking { fall: 0.0 },
                facing: Vec3::X,
                frames: 0,
            },
            Transform::from_translation(START),
            HandIk::new([
                Leg::without_foot("UpperArm.L", "LowerArm.L", HAND),
                Leg::without_foot("UpperArm.R", "LowerArm.R", HAND),
            ]),
        ))
        .id();
    scenes.spawn_under(figure, hero, &mut commands);
    commands.insert_resource(Level {
        collision,
        ledges,
        rules: ClimbRules::default(),
        figure,
        hero,
    });
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(-1.8, 3.2, 5.5).looking_at(Vec3::new(3.0, 1.7, -0.6), Vec3::Y),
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

/// The walking capsule's middle, for feet at `feet`.
fn capsule(feet: Vec3, rules: &ClimbRules) -> (Vec3, f32) {
    let body = &rules.body;
    let half = (body.height - KNEE) * 0.5 - body.radius;
    (feet + Vec3::Y * (KNEE + body.radius + half), half)
}

/// What the player (or the script) asks for this frame: the walk direction, and the
/// climb's controls.
fn controls(
    frame: u32,
    runner: &Runner,
    story: &Story,
    gamepads: &Query<&Gamepad>,
) -> (Vec2, ClimbInput) {
    if frame <= CHECK_FRAME && bevy_ps2::self_play() {
        let mut input = ClimbInput::default();
        let walk = match runner.doing {
            Doing::Walking { .. } => {
                // Grab whenever there is something to grab; once on top, stand.
                input.jump = matches!(story.offer, Some(LedgeMove::Grab(_)));
                if story.climbed_up {
                    Vec2::ZERO
                } else {
                    Vec2::X
                }
            }
            Doing::Climbing(climb) => {
                let settled = runner.frames >= HANG_FRAMES;
                match climb.state() {
                    // The first time: hang a moment and let go.
                    ClimbState::Hanging if story.grabs == 1 => input.let_go = settled,
                    // Along the shelf to the right until its end, then up and to the
                    // right (to the top of the wall beyond the shelf), then over.
                    ClimbState::Shuffling => input.side = 1.0,
                    ClimbState::Hanging if story.reaches == 0 && settled => {
                        if climb.held().z < SHELF_END - 0.001 {
                            input.side = 1.0;
                        } else {
                            input = ClimbInput {
                                side: 1.0,
                                up: 1.0,
                                jump: true,
                                let_go: false,
                            };
                        }
                    }
                    ClimbState::Hanging => input.jump = settled,
                    _ => {}
                }
                Vec2::ZERO
            }
        };
        return (walk, input);
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return (Vec2::ZERO, ClimbInput::default());
    };
    let mut stick = gamepad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = gamepad.dpad();
    }
    let input = ClimbInput {
        // The camera looks at the wall from its left: the stick's right is the
        // climber's right, and up is up.
        side: stick.x,
        up: stick.y,
        jump: gamepad.just_pressed(GamepadButton::South),
        let_go: gamepad.just_pressed(GamepadButton::West),
    };
    // Walking, up on the stick is away from the camera.
    (Vec2::new(stick.x, -stick.y).clamp_length_max(1.0), input)
}

#[allow(clippy::too_many_arguments)]
fn run(
    stats: Res<FrameStats>,
    level: Res<Level>,
    scenes: Res<Scenes>,
    gamepads: Query<&Gamepad>,
    mut story: ResMut<Story>,
    mut runners: Query<(
        &mut Transform,
        &mut Runner,
        &mut HandIk,
        &mut AnimationPlayer,
    )>,
) {
    let Ok((mut at, mut runner, mut hand_ik, mut player)) = runners.single_mut() else {
        return;
    };
    let (collision, ledges, rules) = (&level.collision, &level.ledges, &level.rules);
    let mut feet = at.translation;
    // What ✕ would do now (asked every frame only to show it and for the script).
    story.offer = match runner.doing {
        Doing::Walking { fall } if fall == 0.0 => {
            vault_check(collision, ledges, feet, runner.facing, &rules.body)
        }
        _ => None,
    };
    let (wish, input) = controls(stats.frame, &runner, &story, &gamepads);
    let before = match runner.doing {
        Doing::Climbing(climb) => Some(climb.state()),
        _ => None,
    };
    match runner.doing {
        Doing::Walking { mut fall } => {
            if wish != Vec2::ZERO {
                runner.facing = Vec3::new(wish.x, 0.0, wish.y);
            }
            if let (Some(LedgeMove::Grab(grab)), true) = (story.offer, input.jump)
                && let Some(climb) = Climb::start(&grab, collision, ledges, feet, rules)
            {
                story.grabs += 1;
                runner.facing = climb.facing();
                runner.doing = Doing::Climbing(climb);
            } else {
                feet = walk(collision, feet, wish, &mut fall, rules);
                let (middle, half) = capsule(feet, rules);
                story.inside +=
                    collision.overlap_capsule(middle, rules.body.radius - 0.01, half) as u32;
                if fall == 0.0 && story.drops > 0 && feet.y == 0.0 {
                    story.landed = true;
                }
                runner.doing = Doing::Walking { fall };
            }
        }
        Doing::Climbing(mut climb) => {
            let ledge = climb.ledge();
            let mut state = climb.state();
            let micros = ps2_rt::time::micros(ps2_rt::time::measure(|| {
                state = climb.update(collision, ledges, input, rules, STEP);
            }));
            story.worst_micros = story.worst_micros.max(micros);
            feet = climb.feet();
            match state {
                ClimbState::Shuffling if climb.ledge() != ledge => story.crossings += 1,
                ClimbState::ReachingUp if before != Some(ClimbState::ReachingUp) => {
                    story.reaches += 1
                }
                ClimbState::PullingUp if before != Some(ClimbState::PullingUp) => {
                    story.pull_ups += 1
                }
                _ => {}
            }
            // The spring never takes the body past where it pulls it.
            let past = match state {
                ClimbState::Hanging | ClimbState::Shuffling | ClimbState::ReachingUp => {
                    feet.y - climb.hang().y
                }
                ClimbState::PullingUp => climb.up_to().map_or(0.0, |to| feet.y - to.y - 0.03),
                _ => 0.0,
            };
            story.overshoot = story.overshoot.max(past);
            runner.facing = climb.facing();
            runner.doing = match state {
                ClimbState::ClimbedUp => {
                    story.climbed_up = true;
                    Doing::Walking { fall: 0.0 }
                }
                // Letting go: falling from where it hung.
                ClimbState::Dropped => {
                    story.drops += 1;
                    Doing::Walking {
                        // (Never 0: it is not on the ground yet.)
                        fall: (-climb.velocity().y).max(0.001),
                    }
                }
                _ => Doing::Climbing(climb),
            };
        }
    }
    let after = match runner.doing {
        Doing::Climbing(climb) => Some(climb.state()),
        _ => None,
    };
    runner.frames = if after == before {
        runner.frames + 1
    } else {
        0
    };
    // The hands: on the ledge while climbing, as animated otherwise.
    let targets = match runner.doing {
        Doing::Climbing(climb) => climb.hands().map(Some),
        _ => [None; 2],
    };
    if hand_ik.targets != targets {
        hand_ik.targets = targets;
    }
    // Hanging still, the climb's hands are on the ledge.
    if let Doing::Climbing(climb) = runner.doing
        && climb.state() == ClimbState::Hanging
        && runner.frames >= SETTLED
    {
        for hand in climb.hands() {
            let gap = ledges.nearest(hand, 0.5).map_or(1.0, |near| near.distance);
            story.hands_off_ledge = story.hands_off_ledge.max(gap);
        }
    }
    let name = if wish != Vec2::ZERO && matches!(runner.doing, Doing::Walking { .. }) {
        "March"
    } else {
        "Stand"
    };
    if let Some(number) = scenes.animation(level.figure, name)
        && player.playing() != Some(number)
    {
        player.play(number);
    }
    at.translation = feet;
    let facing = runner.facing;
    at.rotation = Quat::from_rotation_y(ps2_rt::float::atan2(facing.x, facing.z));
}

/// One frame of walking: sweep the capsule along the ground and slide along what it
/// touches, then follow the ground (as in examples/ledges).
fn walk(
    collision: &Collision,
    mut feet: Vec3,
    wish: Vec2,
    fall: &mut f32,
    rules: &ClimbRules,
) -> Vec3 {
    let mut motion = Vec3::new(wish.x, 0.0, wish.y) * WALK_SPEED * STEP;
    for _ in 0..3 {
        if motion.length_squared() < 1e-10 {
            break;
        }
        let (middle, half) = capsule(feet, rules);
        let Some(hit) = collision.sweep_capsule(middle, middle + motion, rules.body.radius, half)
        else {
            feet += motion;
            break;
        };
        feet += motion.normalize_or_zero() * (hit.distance - 0.002).max(0.0);
        let rest = motion * (1.0 - hit.time);
        let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        motion = rest - normal * rest.dot(normal).min(0.0);
    }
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

/// Every frame, before the game moves anything: where the figure's hands are (the
/// bones as last frame left them, after HandIk) against where the climb put them.
fn watch(
    level: Option<Res<Level>>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    heroes: Query<(&Runner, &HandIk, &AnimationPlayer)>,
    bones: Query<&GlobalTransform>,
) {
    let Some(level) = level else { return };
    let Ok((runner, hand_ik, player)) = heroes.get(level.hero) else {
        return;
    };
    let Doing::Climbing(climb) = runner.doing else {
        return;
    };
    if climb.state() != ClimbState::Hanging || runner.frames < SETTLED {
        return;
    }
    for (name, target) in ["LowerArm.L", "LowerArm.R"]
        .into_iter()
        .zip(hand_ik.targets)
    {
        let (Some(bone), Some(target)) = (scenes.entity_named(player, name), target) else {
            continue;
        };
        let Ok(place) = bones.get(bone) else { continue };
        let hand = place.transform_point(Vec3::new(0.0, HAND, 0.0));
        story.ik_gap = story.ik_gap.max((hand - target).length());
    }
    story.ik_frames += 1;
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
    let doing = match runner.doing {
        Doing::Walking { .. } if matches!(story.offer, Some(LedgeMove::Grab(_))) => "X: GRAB",
        Doing::Walking { fall } if fall > 0.0 => "FALLING",
        Doing::Walking { .. } => "WALK",
        Doing::Climbing(climb) => match climb.state() {
            ClimbState::Hanging if climb.up_to().is_some() => "HANGING  X: UP  SQUARE: DROP",
            ClimbState::Hanging => "HANGING  UP+X: REACH  SQUARE: DROP",
            ClimbState::Shuffling => "ALONG THE LEDGE",
            ClimbState::ReachingUp => "REACHING UP",
            ClimbState::PullingUp => "PULLING UP",
            ClimbState::ClimbedUp | ClimbState::Dropped => "",
        },
    };
    let counts = format!("GRABS {}  REACHES {}", story.grabs, story.reaches);
    for (n, mut text) in texts.iter_mut().enumerate() {
        text.text = if n == 0 { doing.into() } else { counts.clone() };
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
    let mut t = Checks::new();
    let runner = runners.single().ok();
    let feet = runner.map(|(at, _)| at.translation);
    println!(
        "frame {}: {} ledge pieces; {} grabs, {} drops, {} crossings, {} reaches, {} pull-ups; \
         overshoot {:.4} m; hands off the ledge {:.4} m; figure's hands from the targets \
         {:.4} m over {} frames; feet at {:?}; climb update at most {} us; work {} us",
        stats.frame,
        level.ledges.len(),
        story.grabs,
        story.drops,
        story.crossings,
        story.reaches,
        story.pull_ups,
        story.overshoot,
        story.hands_off_ledge,
        story.ik_gap,
        story.ik_frames,
        feet,
        story.worst_micros,
        stats.work_micros
    );
    t.check(
        "it grabbed the shelf, let go, landed, and grabbed it again",
        story.grabs == 2 && story.drops == 1 && story.landed,
    );
    t.check(
        "along the shelf it crossed from one ledge piece to the next",
        story.crossings == 1,
    );
    t.check(
        "it reached up to the top of the wall and pulled itself up",
        story.reaches == 1 && story.pull_ups == 1 && story.climbed_up,
    );
    t.check(
        "the body never went past where its spring pulled it (1 mm)",
        story.overshoot <= 0.001,
    );
    t.check(
        "hanging still, the hands were on the ledge (1 cm)",
        story.hands_off_ledge <= 0.01,
    );
    t.check(
        "and the figure's hands were where the climb put them (3 cm)",
        story.ik_frames > 10 && story.ik_gap <= 0.03,
    );
    t.check(
        "it ended standing on top of the wall",
        feet.is_some_and(|f| (f.y - 3.1).abs() < 1e-4 && f.x > 4.0 + level.rules.body.radius)
            && runner
                .is_some_and(|(_, r)| matches!(r.doing, Doing::Walking { fall } if fall == 0.0)),
    );
    t.check("walking, it never went into the level", story.inside == 0);
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the figure is yours from now on
}
