//! Ropes: four of them, each a [`Rope`] component with other parameters.
//!
//! The example to read for anything that hangs, sags or lies in a heap: a rope, a
//! chain, a cable, a washing line. A rope is one entity with a [`Rope`] (what it is:
//! its length, how many segments, what holds its ends) and, to be seen, an
//! [`Instances`] (the engine lays one copy of its mesh along each segment). The engine
//! keeps a [`RopePoints`] beside it, which the game reads.
//!
//! - **The bell rope** (left) is not made here at all: the level has an empty called
//!   `Bell rope` with the custom property `Rope` = 3.5, and
//!   `app.property::<Rope>("Rope")` turns it into the component. [`dress`] gives it
//!   something to be drawn with, and [`breeze`] pushes it so that it sways.
//! - **The cable** runs between two posts: [`Rope::between`], one end at a point of
//!   the world ([`RopePin::Point`]) and the other at an entity ([`RopePin::Entity`]).
//!   It is longer than the gap, so it sags.
//! - **The hook rope** hangs under the trolley, as a child of it, pinned to its own
//!   entity ([`RopePin::Here`]): move the trolley and the rope swings after it. ✕ lets
//!   it go (`rope.start = RopePin::Free`) and it falls on the floor; ✕ again pins it
//!   back.
//! - **The loose rope** is held by nothing ([`Rope::loose`]) and has
//!   [`collide`](Rope::collide) at [`RopeCollide::LEVEL`]: it falls over the crate and lies on it and on the
//!   floor, then sleeps.
//!
//! The level is made by `make-assets.py`, as Blender would export it.
//!
//! Left stick or d-pad: move the trolley. ✕: let the hook rope go, or pin it again.
//! ○: a gust of wind. (Keyboard, on the web and in the PC's window: A and D, Space, V.)
//!
//! On the console and in the tests a recorded controller drives the trolley to and
//! fro, lets the rope go, pins it again and blows once; then the automatic checks run.
//! In the PC's window and on the web page the controls are the player's; F1 (or "Play
//! by itself" on the page) starts the game again with the recording.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, ClearColor, Clock, CollisionStats, Color, Controllers, Display, DisplaySettings,
    FrameStats, Instances, Mesh, Mesh3d, MeshId, Meshes, Port, PropertyApp, Ps2Plugin, Recording,
    Rope, RopeCollide, RopePin, RopePoints, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(46, 52, 84);
/// The tops of the two posts the cable runs between, and the cable's length: 0.6 m
/// more than the gap.
const POST_A: Vec3 = Vec3::new(-3.5, 3.0, 0.0);
const POST_B: Vec3 = Vec3::new(0.5, 3.0, 0.0);
const CABLE: f32 = 4.6;
/// Where the trolley starts, how far it runs each way along x, and its speed in
/// metres a second.
const TROLLEY: Vec3 = Vec3::new(5.0, 5.3, 0.0);
const RAIL: (f32, f32) = (2.5, 7.5);
const SPEED: f32 = 3.0;
/// Where the loose rope is laid out, along x, above the crate.
const LOOSE_FROM: Vec3 = Vec3::new(-3.5, 2.6, 2.6);
/// The crate, as `make-assets.py` makes it: its low and high corners.
const CRATE: (Vec3, Vec3) = (Vec3::new(-2.1, 0.0, 2.0), Vec3::new(-0.9, 1.2, 3.2));
/// The frames of the recorded run at which things are looked at.
const LET_GO: u32 = 330;
const PIN_AGAIN: u32 = 560;
const GUST: u32 = 800;
const REPORT: u32 = 830;

/// The four ropes (and the twin of the loose one, which is not drawn: the checks
/// compare the two point for point).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Which {
    Bell,
    Cable,
    Hook,
    Loose,
    Twin,
}

#[derive(Component)]
struct Trolley;

#[derive(Component)]
struct Hud(u8);

/// The mesh every rope is drawn with: a thin box one unit tall, which the engine
/// stretches from point to point.
#[derive(Resource)]
struct Link(MeshId);

/// What has happened so far, for the checks.
#[derive(Resource)]
struct Log {
    /// The furthest a pinned end was from its pin, metres, over every frame.
    cable_off: f32,
    hook_off: f32,
    bell_off: f32,
    /// The most any segment of each rope was too long (a share of its length), the
    /// most each whole rope was (a share of its), and the same once it slept.
    stretch: [f32; 5],
    too_long: [f32; 5],
    too_long_asleep: [f32; 5],
    /// The frame at which every rope was asleep at once, the hook rope pinned again.
    all_rested: Option<u32>,
    /// The lowest any point of a colliding rope got, less the rope's radius.
    lowest: f32,
    /// Frames in which a point of the loose rope was inside the crate.
    in_crate: u32,
    /// Frames in which the loose rope and its twin differed in any bit.
    twin_differs: u32,
    /// The bell rope as the property made it.
    bell_from_blender: bool,
    /// The fastest the bell rope's end went (it swayed), and whether it came to rest.
    bell_swayed: f32,
    bell_rested: bool,
    /// The cable's lowest point, once at rest.
    cable_sag: f32,
    /// How far the hook rope's end swung to the side of the trolley.
    hook_swung: f32,
    /// How fast its fastest point was in the frame before it was let go.
    hook_speed: f32,
    /// After it was let go: whether it came to rest, how many of its points did not
    /// lie on the floor then, and how high its highest point was.
    dropped_rested: bool,
    dropped_in_air: u32,
    dropped_top: f32,
    /// The frame at which the bell rope fell asleep.
    bell_asleep_at: Option<u32>,
    /// After it was pinned again: at rest, straight down.
    hung_again: bool,
    /// Questions asked of the level in ten frames with every rope asleep.
    asked_asleep: Option<u32>,
    quiet_from: Option<(u32, CollisionStats)>,
    /// Each rope just before the gust: asleep or not, its length, where its end is
    /// and how many of its points lie on the level. Printed with the checks.
    before_gust: [(bool, f32, Vec3, u32); 5],
    /// The gust: ropes asleep before it and awake after it.
    woken: u32,
    reported: bool,
}

fn main() {
    println!("rope");
    App::new()
        // (A clock that steps one TV frame per update: the recorded run is the same
        // on every machine.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..DisplaySettings::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(Log {
            cable_off: 0.0,
            hook_off: 0.0,
            bell_off: 0.0,
            stretch: [0.0; 5],
            too_long: [0.0; 5],
            too_long_asleep: [0.0; 5],
            all_rested: None,
            lowest: f32::MAX,
            in_crate: 0,
            twin_differs: 0,
            bell_from_blender: false,
            bell_swayed: 0.0,
            bell_rested: false,
            cable_sag: 0.0,
            hook_swung: 0.0,
            hook_speed: 0.0,
            dropped_rested: false,
            dropped_in_air: u32::MAX,
            dropped_top: f32::MAX,
            bell_asleep_at: None,
            hung_again: false,
            asked_asleep: None,
            quiet_from: None,
            before_gust: [(false, 0.0, Vec3::ZERO, 0); 5],
            woken: 0,
            reported: false,
        })
        // An object of the level with the custom property `Rope` gets a `Rope`.
        .property::<Rope>("Rope")
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (watch, dress, breeze, drive, let_go, gust, hud).chain(),
        )
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut controllers: ResMut<Controllers>,
) {
    // The level: what is seen, what ropes lie on (its `ColliderMarker` objects), and
    // the empty with the `Rope` property.
    let level = match scenes.load_level("Rig", &mut display, &mut meshes) {
        Ok(level) => level,
        Err(error) => panic!("could not load the level: {error:?}"),
    };
    scenes.spawn(level, &mut commands);

    // One mesh for every rope: a little longer than a unit, so that the copies
    // overlap where the rope bends.
    let link = meshes.add(Mesh::cuboid(Vec3::new(0.09, 1.1, 0.09)));
    commands.insert_resource(Link(link));
    let drawn = |color: Color, segments: usize| Instances::new(Mesh3d::new(link, color), segments);

    // The cable: from a point of the world to a place on an entity (the second
    // post's top: three metres above its origin).
    let post = commands
        .spawn(Transform::from_xyz(POST_B.x, 0.0, POST_B.z))
        .id();
    commands.spawn((
        Which::Cable,
        Rope::between(
            RopePin::Point(POST_A),
            RopePin::Entity(post, Vec3::Y * POST_B.y),
            CABLE,
        )
        .with_segments(16),
        drawn(Color(70, 70, 80), 16),
        Transform::IDENTITY,
    ));

    // The trolley, and the rope under it: a child of the trolley, pinned to itself.
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.8, 0.3, 0.5)));
    commands
        .spawn((
            Trolley,
            Mesh3d::new(body, Color(230, 190, 60)),
            Transform::from_translation(TROLLEY),
        ))
        .with_child((
            Which::Hook,
            Rope {
                length: 3.2,
                segments: 16,
                collide: RopeCollide::LEVEL,
                ..Rope::default()
            },
            drawn(Color(215, 180, 120), 16),
            Transform::from_xyz(0.0, -0.15, 0.0),
        ));

    // The loose rope, and its twin: the same rope at the same place, not drawn.
    let loose = Rope::loose(4.0, Vec3::X).with_segments(20).colliding();
    commands.spawn((
        Which::Loose,
        loose,
        drawn(Color(200, 90, 70), 20),
        Transform::from_translation(LOOSE_FROM),
    ));
    commands.spawn((Which::Twin, loose, Transform::from_translation(LOOSE_FROM)));

    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(0.0, 4.6, 14.5).looking_at(Vec3::new(0.0, 2.4, 0.0), Vec3::Y),
    ));
    for line in 0..2 {
        commands.spawn((
            Hud(line),
            Text::new("", 1, Color(255, 255, 255)),
            Transform::from_xyz(0.0, 200.0 - 14.0 * line as f32, 0.0),
        ));
    }

    if bevy_ps2::self_play() {
        use GamepadButton::{East, South};
        let script = Recording::new()
            .wait(20)
            .stick(1.0, 0.0, 60) // 20: the trolley runs right
            .stick(-1.0, 0.0, 90) // 80: left
            .stick(1.0, 0.0, 40) // 170: right, and stops
            .wait(LET_GO - 210)
            .hold(South, 1) // lets the hook rope go
            .wait(PIN_AGAIN - LET_GO - 1)
            .hold(South, 1) // pins it again
            .wait(GUST - PIN_AGAIN - 1)
            .hold(East, 1); // a gust of wind
        controllers.play(Port::ONE, script);
    }
}

/// A rope that came from the level (the only one this file did not give a [`Which`])
/// has nothing to be drawn with: give it an [`Instances`] with room for the most
/// segments a rope can have.
fn dress(
    mut commands: Commands,
    link: Res<Link>,
    mut log: ResMut<Log>,
    made: Query<(Entity, &Rope), Without<Which>>,
) {
    for (entity, rope) in &made {
        // For the checks: the property's values arrived, and it hangs from itself.
        log.bell_from_blender = rope.length == 3.5
            && rope.segments == 14
            && rope.radius == 0.05
            && rope.start == RopePin::Here
            && !rope.collide.is_on();
        commands.entity(entity).insert((
            Which::Bell,
            Instances::new(
                Mesh3d::new(link.0, Color(225, 215, 190)),
                Rope::MAX_SEGMENTS,
            ),
        ));
    }
}

/// The bell rope is pushed once, as soon as it has points: it sways for some seconds
/// and comes to rest.
fn breeze(mut pushed: Local<bool>, mut ropes: Query<(&Which, &mut RopePoints)>) {
    for (which, mut points) in &mut ropes {
        if *which == Which::Bell && !*pushed && !points.is_empty() {
            *pushed = true;
            let end = points.len() - 1;
            points.push(end, Vec3::new(3.0, 0.0, 1.0));
        }
    }
}

fn stick(gamepads: &Query<&Gamepad>) -> f32 {
    let Some(pad) = gamepads.iter().next() else {
        return 0.0;
    };
    let stick = pad.left_stick().x;
    if stick.abs() < 0.2 {
        pad.dpad().x
    } else {
        stick
    }
}

/// Moves the trolley along its rail. Nothing here knows of the rope: it is a child of
/// the trolley, pinned to itself.
fn drive(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut trolleys: Query<&mut Transform, With<Trolley>>,
) {
    let push = stick(&gamepads).clamp(-1.0, 1.0);
    for mut at in &mut trolleys {
        if push != 0.0 {
            let x = at.translation.x + push * SPEED * time.delta_secs();
            at.translation.x = x.clamp(RAIL.0, RAIL.1);
        }
    }
}

/// ✕ lets the hook rope go, or pins it again. Letting go is one field; pinning again
/// also forgets where the points lie, so that the rope is laid out afresh under the
/// trolley rather than pulled there across the floor.
fn let_go(gamepads: Query<&Gamepad>, mut ropes: Query<(&Which, &mut Rope, &mut RopePoints)>) {
    if !gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::South))
    {
        return;
    }
    for (which, mut rope, mut points) in &mut ropes {
        if *which != Which::Hook {
            continue;
        }
        if rope.start == RopePin::Free {
            rope.start = RopePin::Here;
            points.reset();
        } else {
            rope.start = RopePin::Free;
        }
    }
}

/// ○ blows on every rope: each point gets some speed to the right and away.
fn gust(
    gamepads: Query<&Gamepad>,
    mut log: ResMut<Log>,
    mut ropes: Query<(&Which, &mut RopePoints)>,
) {
    if !gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::East))
    {
        return;
    }
    for (which, mut points) in &mut ropes {
        // (Not the twin: it would no longer be the loose rope's twin.)
        if matches!(which, Which::Bell | Which::Cable | Which::Hook) {
            log.woken += points.resting() as u32;
            points.push_all(Vec3::new(1.5, 0.0, -0.8));
            log.woken -= points.resting() as u32;
        }
    }
}

/// Looks at where every rope is (as the last frame left it) and writes down what the
/// checks ask about.
fn watch(
    stats: Res<FrameStats>,
    mut log: ResMut<Log>,
    ropes: Query<(&Which, &Rope, &RopePoints, &GlobalTransform)>,
) {
    let frame = stats.frame;
    let find = |wanted: Which| ropes.iter().find(|(which, ..)| **which == wanted);
    let mut all_rest = true;
    for (which, rope, points, at) in &ropes {
        if points.is_empty() {
            return;
        }
        all_rest &= points.resting();
        let slot = *which as usize;
        log.stretch[slot] = log.stretch[slot].max(points.stretch());
        let too_long = points.length() / rope.length - 1.0;
        log.too_long[slot] = log.too_long[slot].max(too_long);
        if frame == GUST - 1 {
            log.before_gust[slot] = (
                points.resting(),
                points.length(),
                points.end(),
                points.touches(),
            );
        }
        if points.resting() {
            log.too_long_asleep[slot] = log.too_long_asleep[slot].max(too_long);
        }
        if rope.collide.is_on() {
            for point in points.points() {
                log.lowest = log.lowest.min(point.y - rope.radius);
            }
        }
        match which {
            Which::Bell => {
                log.bell_off = log.bell_off.max(points.start().distance(at.translation()));
                log.bell_swayed = log.bell_swayed.max(points.speed());
                log.bell_rested |= points.resting();
                if points.resting() && log.bell_asleep_at.is_none() {
                    log.bell_asleep_at = Some(frame);
                }
            }
            Which::Cable => {
                let off = points
                    .start()
                    .distance(POST_A)
                    .max(points.end().distance(POST_B));
                log.cable_off = log.cable_off.max(off);
                if points.resting() {
                    let lowest = points.points().iter().map(|point| point.y);
                    log.cable_sag = POST_A.y - lowest.fold(f32::MAX, f32::min);
                }
            }
            Which::Hook => {
                if rope.start == RopePin::Here {
                    log.hook_off = log.hook_off.max(points.start().distance(at.translation()));
                    let side = (points.end().x - at.translation().x).abs();
                    if frame < LET_GO {
                        log.hook_swung = log.hook_swung.max(side);
                        log.hook_speed = points.speed();
                    }
                    if frame > PIN_AGAIN && points.resting() {
                        log.hung_again = side < 0.05 && (points.length() - rope.length).abs() < 0.1;
                    }
                } else if points.resting() {
                    log.dropped_rested = true;
                    log.dropped_in_air = points.len() as u32 - points.touches();
                    let heights = points.points().iter().map(|point| point.y);
                    log.dropped_top = heights.fold(f32::MIN, f32::max);
                }
            }
            Which::Loose => {
                let (low, high) = (CRATE.0 + 0.03, CRATE.1 - 0.03);
                let inside = |point: Vec3| point.cmpgt(low).all() && point.cmplt(high).all();
                log.in_crate += points.points().iter().any(|&p| inside(p.into())) as u32;
                if let Some((.., twin, _)) = find(Which::Twin) {
                    let bits = |points: &RopePoints, index: usize| {
                        points.point(index).to_array().map(f32::to_bits)
                    };
                    let same = points.len() == twin.len()
                        && (0..points.len()).all(|index| bits(points, index) == bits(twin, index));
                    log.twin_differs += !same as u32;
                }
            }
            Which::Twin => {}
        }
    }
    if all_rest && frame > PIN_AGAIN && log.all_rested.is_none() {
        log.all_rested = Some(frame);
    }
    // Ten frames with every rope asleep: how many questions the level was asked.
    if frame > PIN_AGAIN && frame < GUST - 10 && log.asked_asleep.is_none() {
        match (all_rest, log.quiet_from) {
            (false, _) => log.quiet_from = None,
            (true, None) => log.quiet_from = Some((frame, CollisionStats::total())),
            (true, Some((since, before))) if frame >= since + 10 => {
                log.asked_asleep = Some(CollisionStats::total().since(before).queries);
            }
            _ => {}
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    ropes: Query<(&Which, &Rope, &RopePoints)>,
    mut texts: Query<(&Hud, &mut Text)>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let mut lines = [alloc::string::String::new(), alloc::string::String::new()];
    for (which, rope, points) in &ropes {
        let state = if points.resting() {
            "RESTS"
        } else if rope.start == RopePin::Free && rope.end == RopePin::Free {
            "LOOSE"
        } else {
            "MOVES"
        };
        let (line, name) = match which {
            Which::Bell => (0, "BELL"),
            Which::Cable => (0, "CABLE"),
            Which::Hook => (1, "HOOK"),
            Which::Loose => (1, "LOOSE"),
            Which::Twin => continue,
        };
        lines[line] += &format!(
            "{name} {:.2}M OF {:.2} {state} {} ON LEVEL   ",
            points.length(),
            rope.length,
            points.touches()
        );
    }
    for (hud, mut text) in &mut texts {
        text.text = lines[hud.0 as usize].trim_end().into();
    }
}

/// The automatic checks, at a fixed frame of the recorded run.
fn checks(stats: Res<FrameStats>, mut log: ResMut<Log>, ropes: Query<(&Which, &RopePoints)>) {
    if log.reported || !bevy_ps2::self_play() || stats.frame < REPORT {
        return;
    }
    log.reported = true;
    // A number made of every point of every rope: the same on every run of one build.
    let mut sum = 0u32;
    let mut awake = 0;
    for (which, points) in &ropes {
        for point in points.points() {
            for part in point.to_array() {
                sum = sum.rotate_left(5) ^ part.to_bits();
            }
        }
        awake += (!points.resting() && !matches!(which, Which::Loose | Which::Twin)) as u32;
    }
    println!(
        "frame {}: pins off by cable {:.6} hook {:.6} bell {:.6}",
        stats.frame, log.cable_off, log.hook_off, log.bell_off
    );
    println!(
        "too long (bell, cable, hook, loose, twin): a segment {:.3?}, the rope {:.3?}, asleep {:.3?}",
        log.stretch, log.too_long, log.too_long_asleep
    );
    println!(
        "lowest {:.4}, sag {:.3}, bell swayed {:.2} m/s and slept at frame {:?}",
        log.lowest, log.cable_sag, log.bell_swayed, log.bell_asleep_at
    );
    println!(
        "hook: swung {:.3} m, {:.2} m/s when let go; dropped: {}, {} points off the floor, the highest {:.3} up",
        log.hook_swung,
        log.hook_speed,
        if log.dropped_rested {
            "came to rest"
        } else {
            "never came to rest"
        },
        log.dropped_in_air.min(99),
        log.dropped_top.min(99.0)
    );
    println!(
        "all asleep at frame {:?}, asked asleep {:?}, woken {}, awake {}, points {:#010x}",
        log.all_rested, log.asked_asleep, log.woken, awake, sum
    );
    for (name, (asleep, length, end, touches)) in ["bell", "cable", "hook", "loose", "twin"]
        .iter()
        .zip(log.before_gust)
    {
        println!(
            "{name:5} before the gust: {}, {length:.3} m long, its end at {end:.2}, {touches} points on the level",
            if asleep { "asleep" } else { "awake" }
        );
    }
    let mut t = Checks::new();
    t.check(
        "the Rope property in the level made a rope with its length, segments and radius",
        log.bell_from_blender,
    );
    t.check(
        "the bell rope stayed on its object, swayed and came to rest",
        log.bell_off < 1e-4 && log.bell_swayed > 1.0 && log.bell_rested,
    );
    t.check(
        "both ends of the cable stayed on their pins, every frame",
        log.cable_off < 1e-4,
    );
    t.check(
        "the cable sags about a metre between its posts",
        (0.8..1.4).contains(&log.cable_sag),
    );
    t.check(
        "the hook rope's first point stayed on the moving trolley, every frame",
        log.hook_off < 1e-4,
    );
    t.check(
        "and its end swung out behind the trolley",
        log.hook_swung > 0.5,
    );
    t.check(
        "no rope was ever more than 8 per cent longer than its length",
        log.too_long.iter().all(|&share| share < 0.08),
    );
    t.check(
        "asleep, the three that hang are within 2.5 per cent of their length",
        log.too_long_asleep[..3].iter().all(|&share| share < 0.025),
    );
    t.check(
        "no segment was ever more than 40 per cent too long (the worst: across the crate's edge)",
        log.stretch.iter().all(|&stretch| stretch < 0.4),
    );
    t.check(
        "let go, the hook rope fell, came to rest and lies flat on the floor",
        log.dropped_rested && log.dropped_in_air == 0 && log.dropped_top < 0.2,
    );
    t.check(
        "pinned again, it hangs straight down from the trolley at its length",
        log.hung_again,
    );
    t.check(
        "no point of a colliding rope ever went below the floor",
        log.lowest > -0.005,
    );
    t.check(
        "no point of the loose rope was ever inside the crate",
        log.in_crate == 0,
    );
    let loose = ropes.iter().find(|(which, _)| **which == Which::Loose);
    t.check(
        "the loose rope lies over the crate and on the floor, asleep",
        loose.is_some_and(|(_, points)| {
            let on_crate = points.points().iter().filter(|p| p.y > CRATE.1.y).count();
            points.resting() && on_crate >= 4 && points.touches() >= 10
        }),
    );
    t.check(
        "the loose rope and its twin were the same bit for bit, every frame",
        log.twin_differs == 0,
    );
    t.check(
        "with every rope asleep the level was asked nothing for ten frames",
        log.asked_asleep == Some(0),
    );
    t.check(
        "the gust woke the three ropes it blew on",
        log.woken == 3 && awake == 3,
    );
    t.check("the ropes were drawn", stats.triangles > 700);
    t.report(); // the test runner stops here; the ropes go on
}
