//! The game itself: the same on every engine.
//!
//! Left stick or d-pad: roll the heavy ball. ✕: jump. L1 / R1: fewer / more bodies
//! (10, 25, 50, 100). START: build the scene again.
//! (PC window and web: arrows or W A S D, Z, Q / E, Enter.)
//!
//! One physics step is taken per TV frame, of 1/50 s on a PAL display and 1/60 s on an
//! NTSC one, whatever the frame took: if the step is too slow the game slows down, which
//! is the thing being measured. Only the step is timed (`ps2_rt::time::measure`), not
//! the drawing.
//!
//! With the controller left alone the game first tests itself: 300 frames at each of 10,
//! 25 and 50 bodies, figures and checks printed, then `PS2TEST status=N`. After that it
//! plays by itself, a minute at each body count, until a button is pressed.
use crate::{Backend, PLAYER_BALL};
use crate::{BodySpec, COUNTS, Ground, HALF_YARD, Shape, bodies, checksum, ground};
use alloc::format;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Color, Display, FrameStats, Light, Mesh, Mesh3d, MeshId, Meshes,
    Ps2Plugin, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{heap, println, test::Checks, time};

const SKY: Color = Color(28, 34, 52);
/// Step times are averaged over this many frames for the screen and the log.
const WINDOW: usize = 50;
/// The self-test: this many frames at each of these body counts (places in [`COUNTS`]).
const TEST_FRAMES: u32 = 300;
const TEST_LEVELS: [usize; 3] = [0, 1, 2];
/// The positions are summed up at these two frames of each test run.
const SUM_FRAMES: [u32; 2] = [100, 300];
/// The game plays itself for this long at each body count.
const DEMO_SECONDS: u32 = 60;
/// The player's ball: metres a second gained each second the stick is held, the speed
/// beyond which the stick adds nothing, and metres a second upwards from a jump.
const PUSH: f32 = 14.0;
const TOP_SPEED: f32 = 4.5;
const JUMP: f32 = 4.5;
/// Seconds between two jumps: a little more than one jump lasts.
const JUMP_EVERY: f32 = 1.0;
/// Where the self-playing game steers the ball, in turn (x, z).
const ROUTE: [[f32; 2]; 10] = [
    [0.0, 0.0],
    [4.0, -4.0],
    [-4.0, -4.0],
    [0.0, 0.0],
    [-4.0, 4.0],
    [4.0, 4.0],
    [4.8, 0.0],
    [-4.8, 0.0],
    [0.0, -4.8],
    [0.0, 4.8],
];

/// What the game is doing.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// Testing itself: which of [`TEST_LEVELS`] is running.
    SelfTest(usize),
    /// Playing by itself: which point of [`ROUTE`] it heads for and since which frame.
    Demo { leg: usize, since: u32 },
    /// Somebody plays.
    Play,
}

/// Step times and heap changes since the scene was built.
struct Figures {
    /// Microseconds of the last [`WINDOW`] steps.
    recent: [u32; WINDOW],
    steps: u32,
    total_micros: u64,
    worst_micros: u32,
    /// Bytes the heap grew (or shrank) by during the last step, and the largest such change.
    heap_change: isize,
    heap_largest: isize,
}

impl Figures {
    fn new() -> Self {
        Figures {
            recent: [0; WINDOW],
            steps: 0,
            total_micros: 0,
            worst_micros: 0,
            heap_change: 0,
            heap_largest: 0,
        }
    }

    fn add(&mut self, micros: u32, heap_change: isize) {
        self.recent[self.steps as usize % WINDOW] = micros;
        self.steps += 1;
        self.total_micros += micros as u64;
        self.worst_micros = self.worst_micros.max(micros);
        self.heap_change = heap_change;
        if heap_change.abs() > self.heap_largest.abs() {
            self.heap_largest = heap_change;
        }
    }

    /// Mean and worst of the last [`WINDOW`] steps.
    fn recent(&self) -> (u32, u32) {
        let filled = &self.recent[..(self.steps as usize).min(WINDOW)];
        let sum: u32 = filled.iter().sum();
        (
            sum / filled.len().max(1) as u32,
            filled.iter().copied().max().unwrap_or(0),
        )
    }

    fn mean(&self) -> u32 {
        (self.total_micros / self.steps.max(1) as u64) as u32
    }
}

/// What must never happen to a body, and the first frame at which it did.
#[derive(Default)]
struct Faults {
    below_ground: Option<u32>,
    outside_walls: Option<u32>,
    above_start: Option<u32>,
    huge: Option<u32>,
}

/// An engine's world, kept where Bevy wants `Send` and `Sync`. Not every engine's world is
/// either (one holds `Rc`s), and none needs to be: this game's systems all run on the
/// one thread that calls `App::run`, on every platform.
struct OneThread<B>(B);
// SAFETY: `bevy_ecs` is built without its multi-threaded executor here, so every system
// that reaches the world runs on the thread that built it; nothing else holds a `Trial`.
unsafe impl<B> Send for OneThread<B> {}
unsafe impl<B> Sync for OneThread<B> {}

#[derive(Resource)]
struct Trial<B: Backend> {
    ground: Ground,
    /// `None` only while one world is dropped before the next is built.
    world: Option<OneThread<B>>,
    specs: Vec<BodySpec>,
    /// Which of [`COUNTS`] is in the yard.
    level: usize,
    /// Seconds a step, and steps a second: the display's.
    dt: f32,
    hz: u32,
    /// Steps since the scene was built.
    frame: u32,
    figures: Figures,
    faults: Faults,
    /// Heap bytes the engine's world took when it was built.
    world_bytes: isize,
    mode: Mode,
    checks: Option<Checks>,
    sums: [u64; 2],
    /// The player's ball: where it was a step ago, frames since it jumped; and for the
    /// self-playing game's summary: jumps, metres rolled, greatest height.
    player_was: Vec3,
    since_jump: u32,
    jumps: u32,
    rolled: f32,
    highest: f32,
    /// Where every body was three seconds after the build, for "what did the player move".
    settled: Vec<[f32; 3]>,
    /// The bodies on screen are not the world's: spawn them again.
    undressed: bool,
    /// A file name to save the picture under (PC and web only), when one is wanted.
    picture: Option<alloc::string::String>,
}

impl<B: Backend> Trial<B> {
    fn world(&self) -> &B {
        &self.world.as_ref().expect("a world is built").0
    }

    fn player(&self) -> usize {
        self.specs.len() - 1
    }

    /// Throws the world away and builds the one for `COUNTS[level]`.
    fn build(&mut self, level: usize) {
        self.world = None;
        self.level = level;
        self.specs = bodies(COUNTS[level]);
        let before = heap::used();
        self.world = Some(OneThread(B::build(&self.ground, &self.specs)));
        self.world_bytes = heap::used() as isize - before as isize;
        self.frame = 0;
        self.figures = Figures::new();
        self.faults = Faults::default();
        self.player_was = Vec3::from(self.specs[self.player()].at);
        self.since_jump = u32::MAX / 2;
        self.jumps = 0;
        self.rolled = 0.0;
        self.highest = 0.0;
        self.settled.clear();
        self.undressed = true;
    }

    fn positions(&self) -> Vec<f32> {
        let world = self.world();
        (0..self.specs.len())
            .flat_map(|i| world.position(i))
            .collect()
    }

    /// Looks at every body after a step.
    fn watch(&mut self) {
        let frame = self.frame;
        for (i, spec) in self.specs.iter().enumerate() {
            let [x, y, z] = self.world().position(i);
            let faults = &mut self.faults;
            if !(x.is_finite() && y.is_finite() && z.is_finite())
                || x.abs() > 1000.0
                || y.abs() > 1000.0
                || z.abs() > 1000.0
            {
                faults.huge.get_or_insert(frame);
            }
            // The ground is nowhere below 0, and a centre is a quarter metre above it.
            if y < 0.0 {
                faults.below_ground.get_or_insert(frame);
            }
            if x.abs() > HALF_YARD || z.abs() > HALF_YARD {
                faults.outside_walls.get_or_insert(frame);
            }
            // Nothing pushes upwards in the self-test: a body above where it was dropped
            // from was thrown there by the solver.
            if y > spec.at[1] + 0.01 {
                faults.above_start.get_or_insert(frame);
            }
        }
    }

    /// One line of figures: the log's once a second, and the self-test's per body count.
    fn line(&self) -> alloc::string::String {
        let (mean, worst) = self.figures.recent();
        format!(
            "{}: {} bodies, {} awake, step mean {} us worst {} us (last {} frames), heap {} KiB, last step {:+} B",
            B::NAME,
            COUNTS[self.level],
            self.world().awake(),
            mean,
            worst,
            WINDOW,
            heap::used() / 1024,
            self.figures.heap_change,
        )
    }

    /// The self-test's verdict on the run that just ended.
    fn judge(&mut self) {
        let count = COUNTS[self.level];
        println!(
            "{}: {} bodies, {} frames at {} Hz: step mean {} us, worst {} us; world {} KiB, heap peak {} KiB, largest heap change in one step {:+} B",
            B::NAME,
            count,
            self.frame,
            self.hz,
            self.figures.mean(),
            self.figures.worst_micros,
            self.world_bytes / 1024,
            heap::peak() / 1024,
            self.figures.heap_largest,
        );
        println!(
            "{}: {} bodies: checksum of positions at frame {} = {:016x}, at frame {} = {:016x}",
            B::NAME,
            count,
            SUM_FRAMES[0],
            self.sums[0],
            SUM_FRAMES[1],
            self.sums[1],
        );
        let faults = core::mem::take(&mut self.faults);
        let Some(checks) = self.checks.as_mut() else {
            return;
        };
        let mut check = |what: &str, fault: Option<u32>| {
            let name = match fault {
                None => format!("{count} bodies: {what}"),
                Some(frame) => format!("{count} bodies: {what} (broken first at frame {frame})"),
            };
            checks.check(&name, fault.is_none());
        };
        check("no body below the ground", faults.below_ground);
        check("no body outside the walls", faults.outside_walls);
        check("no body above where it started", faults.above_start);
        check("no huge coordinate", faults.huge);
    }

    /// What the self-playing game did in the minute that just ended.
    fn demo_summary(&self) {
        let world = self.world();
        let moved = self
            .settled
            .iter()
            .enumerate()
            .take(self.player())
            .filter(|(i, was)| {
                let now = world.position(*i);
                let (dx, dz) = (now[0] - was[0], now[2] - was[2]);
                dx * dx + dz * dz > 0.25
            })
            .count();
        let at = world.position(self.player());
        println!(
            "{}: demo, {} bodies, {} s: the ball rolled {} m, jumped {} times (highest {} cm), ended at ({}, {}, {}) cm; {} bodies were moved more than 0.5 m after settling; step mean {} us, worst {} us; faults: below {:?}, outside {:?}, huge {:?}",
            B::NAME,
            COUNTS[self.level],
            self.frame / self.hz,
            self.rolled as i32,
            self.jumps,
            (self.highest * 100.0) as i32,
            (at[0] * 100.0) as i32,
            (at[1] * 100.0) as i32,
            (at[2] * 100.0) as i32,
            moved,
            self.figures.mean(),
            self.figures.worst_micros,
            self.faults.below_ground,
            self.faults.outside_walls,
            self.faults.huge,
        );
    }
}

/// What the player (or the self-playing game) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// x: right, y: away from the camera; no longer than 1.
    roll: Vec2,
    jump: bool,
    /// -1: fewer bodies, 1: more.
    change: i32,
    restart: bool,
}

/// A body on screen: its number in the world.
#[derive(Component)]
struct Body(usize);

/// A line of text at the top: which one.
#[derive(Component)]
struct Hud(usize);

/// The meshes bodies are drawn with.
#[derive(Resource)]
struct Looks {
    cube: MeshId,
    ball: MeshId,
    player: MeshId,
}

/// Runs the game on engine `B`. Does not return.
pub fn run<B: Backend>() {
    println!("physics trial: {}", B::NAME);
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(Light {
            direction: Vec3::new(-0.35, -1.0, -0.5),
            ambient: 0.45,
        })
        .init_resource::<Intent>()
        .add_systems(Startup, setup::<B>)
        .add_systems(
            Update,
            (
                control::<B>,
                simulate::<B>,
                dress::<B>,
                show::<B>,
                hud::<B>,
                picture::<B>,
            )
                .chain(),
        )
        .run();
}

fn setup<B: Backend>(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    // One step per TV frame: 50 a second on a PAL display (512 lines), 60 on NTSC.
    let hz = if display.screen.height == 512 { 50 } else { 60 };
    let ground = ground();

    // The yard as one mesh: a chequered lawn and plain walls. Walls face inwards, so the
    // one between the camera and the yard is not drawn.
    let lawn = (crate::YARD * crate::YARD * 2) as usize;
    let colors = (0..ground.triangles.len())
        .map(|i| {
            if i >= lawn {
                Color(150, 140, 125)
            } else if (i / 2 + i / 2 / crate::YARD as usize) % 2 == 0 {
                Color(70, 130, 70)
            } else {
                Color(60, 112, 62)
            }
        })
        .collect();
    let yard = Mesh::new(
        ground.vertices.iter().map(|v| Vec3::from(*v)).collect(),
        ground
            .triangles
            .iter()
            .map(|t| t.map(|i| i as u16))
            .collect(),
    )
    .with_face_colors(colors);
    let yard = meshes.add(yard);
    commands.spawn((
        Mesh3d::new(yard, Color(255, 255, 255)),
        Transform::default(),
    ));

    // Balls in two shades by turns, so that rolling shows.
    let striped = |radius: f32| {
        let ball = Mesh::sphere(radius, 5, 8);
        let shades = (0..ball.triangle_count())
            .map(|i| {
                if i % 2 == 0 {
                    Color(255, 255, 255)
                } else {
                    Color(190, 190, 190)
                }
            })
            .collect();
        ball.with_face_colors(shades)
    };
    let looks = Looks {
        cube: meshes.add(Mesh::cube(2.0 * crate::HALF_BOX)),
        ball: meshes.add(striped(crate::BALL)),
        player: meshes.add(striped(PLAYER_BALL)),
    };
    commands.insert_resource(looks);

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 9.5, 13.5).looking_at(Vec3::new(0.0, -0.8, 1.2), Vec3::Y),
    ));
    for line in 0..5 {
        commands.spawn((
            Text::new("", 2, Color(255, 255, 255)),
            Transform::from_xyz(0.0, 204.0 - 20.0 * line as f32, 0.0),
            Hud(line),
        ));
    }

    let mut trial = Trial::<B> {
        ground,
        world: None,
        specs: Vec::new(),
        level: 0,
        dt: 1.0 / hz as f32,
        hz,
        frame: 0,
        figures: Figures::new(),
        faults: Faults::default(),
        world_bytes: 0,
        mode: Mode::SelfTest(0),
        checks: Some(Checks::new()),
        sums: [0; 2],
        player_was: Vec3::ZERO,
        since_jump: 0,
        jumps: 0,
        rolled: 0.0,
        highest: 0.0,
        settled: Vec::new(),
        undressed: true,
        picture: None,
    };
    trial.build(TEST_LEVELS[0]);
    println!(
        "{}: self-test, {} frames at each of 10, 25 and 50 bodies, {} steps a second",
        B::NAME,
        TEST_FRAMES,
        hz
    );
    commands.insert_resource(trial);
}

/// Reads the controller, or stands in for it.
fn control<B: Backend>(
    gamepads: Query<&Gamepad>,
    mut trial: ResMut<Trial<B>>,
    mut intent: ResMut<Intent>,
) {
    *intent = Intent::default();
    let gamepad = gamepads.iter().next();
    let mut stick = gamepad.map_or(Vec2::ZERO, |g| g.left_stick());
    if stick.length_squared() < 0.04 {
        // A worn stick never rests exactly at the centre; a keyboard has no stick.
        stick = gamepad.map_or(Vec2::ZERO, |g| g.dpad());
    }
    let touched = stick != Vec2::ZERO || gamepad.is_some_and(|g| g.get_pressed().next().is_some());

    match trial.mode {
        Mode::SelfTest(_) if touched => {
            println!(
                "{}: the controller was touched: self-test left unfinished",
                B::NAME
            );
            trial.checks = None;
            trial.mode = Mode::Play;
            intent.restart = true;
        }
        Mode::SelfTest(_) => {}
        Mode::Demo { .. } if touched => {
            println!("{}: the controller was touched: the game is yours", B::NAME);
            trial.mode = Mode::Play;
        }
        Mode::Demo { leg, since } => {
            let at = trial.world().position(trial.player());
            let goal = ROUTE[leg % ROUTE.len()];
            let way = Vec2::new(goal[0] - at[0], goal[1] - at[2]);
            // On to the next point when this one is reached, or cannot be (ten seconds).
            if way.length_squared() < 0.6 * 0.6 || trial.frame - since > 10 * trial.hz {
                trial.mode = Mode::Demo {
                    leg: leg + 1,
                    since: trial.frame,
                };
            }
            let way = way.normalize_or_zero();
            intent.roll = Vec2::new(way.x, -way.y);
            // A jump every third second, from the second second on.
            intent.jump = trial.frame % (3 * trial.hz) == 2 * trial.hz;
        }
        Mode::Play => {
            let Some(gamepad) = gamepad else {
                return;
            };
            intent.roll = stick.clamp_length_max(1.0);
            intent.jump = gamepad.just_pressed(GamepadButton::South);
            intent.restart = gamepad.just_pressed(GamepadButton::Start);
            intent.change = gamepad.just_pressed(GamepadButton::RightTrigger) as i32
                - gamepad.just_pressed(GamepadButton::LeftTrigger) as i32;
        }
    }
}

/// Pushes the player's ball, takes one step and keeps the figures.
fn simulate<B: Backend>(mut trial: ResMut<Trial<B>>, intent: Res<Intent>) {
    let trial = &mut *trial;
    if intent.restart || intent.change != 0 {
        let level = (trial.level as i32 + intent.change).clamp(0, COUNTS.len() as i32 - 1);
        trial.build(level as usize);
        println!("{}: built {} bodies", B::NAME, COUNTS[trial.level]);
        return;
    }

    let (dt, player) = (trial.dt, trial.player());
    let world = &mut trial.world.as_mut().expect("a world is built").0;

    // The engines are not asked for velocities: the ball's is how far it came last step.
    let at = Vec3::from(world.position(player));
    let velocity = (at - trial.player_was) / dt;
    trial.rolled += (at - trial.player_was).with_y(0.0).length();
    trial.highest = trial.highest.max(at.y - PLAYER_BALL);
    trial.player_was = at;
    let push = Vec3::new(intent.roll.x, 0.0, -intent.roll.y);
    if push != Vec3::ZERO && velocity.dot(push.normalize()) < TOP_SPEED {
        world.add_velocity(player, (push * PUSH * dt).into());
    }
    // A jump needs something to push off from. Nothing here knows what the ball touches,
    // so: it is not rising or falling, and the last jump is over.
    trial.since_jump = trial.since_jump.saturating_add(1);
    if intent.jump && velocity.y.abs() < 0.5 && trial.since_jump as f32 * dt > JUMP_EVERY {
        world.add_velocity(player, [0.0, JUMP, 0.0]);
        trial.since_jump = 0;
        trial.jumps += 1;
    }

    // The step, and nothing else, inside the measurement.
    let heap_before = heap::used();
    let cycles = time::measure(|| world.step(dt));
    let heap_change = heap::used() as isize - heap_before as isize;
    trial.figures.add(time::micros(cycles), heap_change);
    trial.frame += 1;
    trial.watch();

    if trial.frame.is_multiple_of(trial.hz) {
        println!("{}", trial.line());
    }
    if trial.frame == 3 * trial.hz {
        trial.settled = (0..trial.specs.len())
            .map(|i| trial.world().position(i))
            .collect();
    }

    match trial.mode {
        Mode::SelfTest(stage) => {
            for (sum, frame) in SUM_FRAMES.into_iter().enumerate() {
                if trial.frame == frame {
                    trial.sums[sum] = checksum(&trial.positions());
                }
            }
            if trial.frame == TEST_FRAMES {
                trial.judge();
                if stage + 1 < TEST_LEVELS.len() {
                    trial.mode = Mode::SelfTest(stage + 1);
                    trial.build(TEST_LEVELS[stage + 1]);
                } else {
                    if let Some(checks) = trial.checks.take() {
                        checks.report();
                    }
                    trial.picture = Some(format!("host:trial-{}-test.raw", B::NAME));
                    trial.mode = Mode::Demo { leg: 0, since: 0 };
                    trial.build(0);
                    println!(
                        "{}: playing by itself, {} s at each body count; any button takes over",
                        B::NAME,
                        DEMO_SECONDS
                    );
                }
            }
        }
        Mode::Demo { .. } => {
            if trial.frame == DEMO_SECONDS * trial.hz / 2 {
                trial.picture = Some(format!(
                    "host:trial-{}-{}.raw",
                    B::NAME,
                    COUNTS[trial.level]
                ));
            }
            if trial.frame == DEMO_SECONDS * trial.hz {
                trial.demo_summary();
                let next = (trial.level + 1) % COUNTS.len();
                if next == 0 {
                    println!("{}: demo round complete", B::NAME);
                }
                trial.mode = Mode::Demo { leg: 0, since: 0 };
                trial.build(next);
            }
        }
        Mode::Play => {}
    }
}

/// After a build: takes the old bodies off the screen and puts the new ones on.
fn dress<B: Backend>(
    mut commands: Commands,
    mut trial: ResMut<Trial<B>>,
    looks: Res<Looks>,
    old: Query<Entity, With<Body>>,
) {
    if !trial.undressed {
        return;
    }
    trial.undressed = false;
    for entity in &old {
        commands.entity(entity).despawn();
    }
    const BOXES: [Color; 3] = [Color(205, 125, 55), Color(175, 95, 45), Color(225, 160, 75)];
    const BALLS: [Color; 3] = [
        Color(75, 135, 225),
        Color(95, 175, 235),
        Color(120, 110, 220),
    ];
    let player = trial.player();
    for (i, spec) in trial.specs.iter().enumerate() {
        let (mesh, color) = match spec.shape {
            _ if i == player => (looks.player, Color(240, 60, 90)),
            Shape::Box { .. } => (looks.cube, BOXES[i / 2 % 3]),
            Shape::Ball { .. } => (looks.ball, BALLS[i / 2 % 3]),
        };
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation(Vec3::from(spec.at)),
            Body(i),
        ));
    }
}

/// Moves what is on screen to where the engine says it is.
fn show<B: Backend>(trial: Res<Trial<B>>, mut shown: Query<(&mut Transform, &Body)>) {
    let world = trial.world();
    for (mut transform, body) in &mut shown {
        // Bodies of the scene before a build are still here for this one frame.
        if body.0 >= trial.specs.len() || trial.frame == 0 {
            continue;
        }
        transform.translation = Vec3::from(world.position(body.0));
        transform.rotation = Quat::from_array(world.rotation(body.0));
    }
}

/// The figures at the top of the screen, renewed twice a second.
fn hud<B: Backend>(
    trial: Res<Trial<B>>,
    stats: Res<FrameStats>,
    mut lines: Query<(&mut Text, &Hud)>,
) {
    if trial.frame % (trial.hz / 2) != 1 {
        return;
    }
    let (mean, worst) = trial.figures.recent();
    for (mut text, line) in &mut lines {
        text.text = match line.0 {
            0 => format!(
                "{}  {} BODIES  {} AWAKE",
                B::NAME,
                COUNTS[trial.level],
                trial.world().awake()
            ),
            1 => format!("STEP {mean} US  WORST {worst} US"),
            2 => format!(
                "HEAP {} KB  STEP {:+} B",
                heap::used() / 1024,
                trial.figures.heap_change
            ),
            3 => format!("FRAME {} US", stats.work_micros),
            _ => match trial.mode {
                Mode::SelfTest(_) => "SELF-TEST".into(),
                Mode::Demo { .. } => "DEMO: PRESS A BUTTON TO PLAY".into(),
                Mode::Play => "L1 R1: BODIES   START: AGAIN".into(),
            },
        };
    }
}

/// PC and web: saves the picture on screen when [`Trial::picture`] asks, so that what the
/// game looked like can be checked without a person watching. Not on the console, where
/// sending a picture to the development machine takes seconds.
fn picture<B: Backend>(mut trial: ResMut<Trial<B>>, display: Res<Display>) {
    // The picture on screen is the frame before the one that asked: wait for the next.
    if trial.frame < 2 {
        return;
    }
    let Some(name) = trial.picture.take() else {
        return;
    };
    if cfg!(target_arch = "mips64") {
        return;
    }
    let snap = ps2_gs::readback::Snapshot::take(&display.screen);
    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write(&name, &bytes);
}
