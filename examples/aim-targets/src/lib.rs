//! Aim targets: aim assist by property. A small range made by `make-assets.py` as
//! Blender would export it; some of its objects carry the custom property `AimTarget`,
//! and that alone makes them targets. Nothing in the code lists them:
//!
//! - **properties become components**: the game registers, once, which property becomes
//!   which component (`app.property::<AimTarget>("AimTarget")`, and two of its own,
//!   [`Points`] from a number and [`Team`] from text); every object spawned with the
//!   property gets the component, made from its value;
//! - **the assist finds its targets**: the camera carries an [`AimAssist`]; every frame
//!   the engine looks at every entity `With<AimTarget>` and writes the camera's
//!   [`AimHelp`], which [`apply_help`] adds to the view's angles;
//! - **priority**: `Boss` (`AimTarget` = 3) wins over `Grunt` (`AimTarget` = on, which is
//!   1) even where `Grunt` is nearer the middle of the screen;
//! - **stickiness**: between `TwinA` and `TwinB`, equal targets, the view shakes a little
//!   from side to side; the camera keeps the twin it has, while a second aiming entity
//!   with no stickiness ([`Plain`]) flips between them every frame;
//! - **removing a component**: taking `AimTarget` off `Left` stops its help, putting it
//!   back starts it again; taking `AimAssist` off the camera sets its help to none.
//!
//! `Decoy` looks like a target but has no `AimTarget`: it is never helped. The target
//! that helps turns orange. On screen: the test, the helped target and the turn.
//!
//! Right stick: turn the view (the mouse on the web and in the PC's window).
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script puts
//! the view at each test's starting angle; the assist does the rest, so the checks see
//! the same thing on every machine. In the PC's window and on the web page the view is
//! the player's from the start; F1 (or "Play by itself" on the page) starts the script.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::{EulerRot, Quat, Vec2, Vec3};
use bevy_ps2::{
    AimAssist, AimFrom, AimHelp, AimTarget, Assist, AssistPrefer, Camera3d, ClearColor, Color,
    Display, FrameStats, FromProperty, Mesh3d, Meshes, Properties, PropertyApp, Ps2Plugin, SceneId,
    Scenes, Text, Value,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{float::atan2, println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
const HELPED: Color = Color(250, 150, 40);
/// Where the player's eyes are: the view turns about this point and does not move.
const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);
/// How fast the stick turns the view at full tilt, radians a second.
const TURN_SPEED: f32 = 2.5;
/// The assist's settings: the defaults, with a reach that covers the range.
const ASSIST: Assist = Assist {
    cone: 0.12,
    pull: 6.0,
    slow: 0.6,
    reach: 40.0,
    prefer: AssistPrefer::Centre,
};
/// How far the view shakes either way between the twins in the stickiness test.
const SHAKE: f32 = 0.004;

/// Points for hitting it: the custom property `Points` (a number) on an object.
#[derive(Component, Debug, PartialEq)]
pub struct Points(pub u32);

impl FromProperty for Points {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}

/// Whose side it is on: the custom property `Team` (text), registered with a function
/// instead of the trait.
#[derive(Component, Debug, PartialEq)]
pub struct Team(pub String);

/// Frame at which the automatic checks run; the script plays until then.
const CHECK_FRAME: u32 = 180;
/// What each of the script's tests measures.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Test {
    /// Just beside `Decoy`, which has no `AimTarget`: nothing helps.
    Untagged,
    /// Just right of `Grunt`, with `Boss` further right: `Boss` helps.
    Priority,
    /// Between the twins, shaking from side to side every frame.
    Shake,
    /// Beside `Left`; `AimTarget` taken off it at [`REMOVE`], put back at [`RESTORE`].
    Remove,
    /// Beside `Left`; `AimAssist` taken off the camera at the start.
    NoAssist,
}
/// The tests: from the frame it starts (the view is put at its angle then) to the frame
/// before it ends, what it measures, which object the starting angle is taken from, and
/// how far to the left of it (radians of yaw; negative is to the right).
const SCRIPT: [(u32, u32, Test, &str, f32); 5] = [
    (20, 40, Test::Untagged, "Decoy", 0.02),
    (45, 75, Test::Priority, "Grunt", -0.01),
    // The twins stand 0.06 apart: 0.03 right of TwinA is the middle between them.
    (80, 120, Test::Shake, "TwinA", -0.03),
    (125, 160, Test::Remove, "Left", 0.03),
    (165, 178, Test::NoAssist, "Left", 0.03),
];
const REMOVE: u32 = 140;
const RESTORE: u32 = 150;

/// The camera the player looks through.
#[derive(Component)]
struct Main;

/// A second entity that aims from the same angles, with no stickiness: it has no
/// camera and no transform (it aims from [`AimFrom::Angles`]).
#[derive(Component)]
struct Plain;

#[derive(Component)]
struct Hud(usize);

/// An object's own colour, to go back to when it no longer helps.
#[derive(Component)]
struct Own(Color);

/// Where the player looks (radians; yaw 0 looks along −z, more turns left).
#[derive(Resource)]
struct Look {
    yaw: f32,
    pitch: f32,
    /// How fast the stick turns the view, from the assist (1: its usual speed).
    slow: f32,
}

#[derive(Resource)]
struct Range(SceneId);

/// What happened, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    /// Each frame of each test: the test, the frame, the camera's help and the plain
    /// entity's, and how far the view's yaw is left of the test's object.
    frames: Vec<(Test, u32, AimHelp, AimHelp, f32)>,
    /// `Left`'s target while it is off.
    taken: Option<AimTarget>,
}

fn main() {
    println!("aim-targets");
    App::new()
        .add_plugins(Ps2Plugin)
        // The properties this game gives meaning to: once, here.
        .property::<AimTarget>("AimTarget")
        .property::<Points>("Points")
        .property_with("Team", |value, _| Some(Team(String::from(value.text()?))))
        .insert_resource(ClearColor(SKY))
        .insert_resource(Look {
            yaw: 0.0,
            pitch: 0.0,
            slow: 1.0,
        })
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, apply_help, look, paint, hud).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let range = scenes
        .load_level("Range", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the range: {error:?}"));
    scenes.spawn(range, &mut commands);
    commands.insert_resource(Range(range));

    // The camera aims from its own transform (set from the look every frame).
    commands.spawn((
        Main,
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_translation(EYE),
        AimAssist {
            assist: ASSIST,
            level: Some(range),
            ..AimAssist::default()
        },
    ));
    commands.spawn((
        Plain,
        AimAssist {
            assist: ASSIST,
            stick: 0.0,
            from: AimFrom::Angles {
                eye: EYE,
                yaw: 0.0,
                pitch: 0.0,
            },
            ..AimAssist::default()
        },
    ));
    let top = display.screen.height as f32 / 2.0 - 24.0;
    for line in 0..3 {
        commands.spawn((
            Hud(line),
            Text::new("", 2, Color(255, 255, 255)),
            Transform::from_xyz(0.0, top - 20.0 * line as f32, 0.0),
        ));
    }
}

/// The test running on `frame`, with its start, object and starting offset.
fn test_at(frame: u32) -> Option<(u32, Test, &'static str, f32)> {
    if !bevy_ps2::self_play() {
        return None;
    }
    SCRIPT
        .iter()
        .find(|test| (test.0..test.1).contains(&frame))
        .map(|&(from, _, test, name, off)| (from, test, name, off))
}

/// The yaw and pitch that put `point` in the middle of the screen.
fn angles_to(point: Vec3) -> (f32, f32) {
    let way = point - EYE;
    (
        atan2(-way.x, -way.z),
        atan2(way.y, Vec2::new(way.x, way.z).length()),
    )
}

/// Where on the object called `name` the script aims: its target's point, or for an
/// object that is not a target, 1.6 m above its origin (where its head is).
fn aim_point(
    objects: &Query<(Entity, &Name, &GlobalTransform, Option<&AimTarget>)>,
    name: &str,
) -> Option<Vec3> {
    let (_, _, place, target) = objects.iter().find(|(_, n, ..)| n.as_str() == name)?;
    Some(match target {
        Some(target) => place.transform_point(target.offset),
        None => place.translation() + Vec3::Y * 1.6,
    })
}

/// The stick turns the view; the script puts it at each test's angle, shakes it, and
/// takes components off and puts them back.
#[allow(clippy::too_many_arguments)]
fn control(
    mut commands: Commands,
    time: Res<Time>,
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    objects: Query<(Entity, &Name, &GlobalTransform, Option<&AimTarget>)>,
    main: Query<Entity, With<Main>>,
    mut look: ResMut<Look>,
    mut story: ResMut<Story>,
) {
    if let Some((from, test, name, off)) = test_at(stats.frame)
        && let Some(point) = aim_point(&objects, name)
    {
        let (yaw, pitch) = angles_to(point);
        if stats.frame == from {
            (look.yaw, look.pitch) = (yaw + off, pitch);
        }
        if test == Test::Shake {
            let side = if stats.frame % 2 == 0 { SHAKE } else { -SHAKE };
            (look.yaw, look.pitch) = (yaw + off + side, pitch);
        }
        let left = objects.iter().find(|(_, n, ..)| n.as_str() == "Left");
        if test == Test::Remove
            && stats.frame == REMOVE
            && let Some((entity, _, _, Some(target))) = left
        {
            story.taken = Some(*target);
            commands.entity(entity).remove::<AimTarget>();
        }
        if test == Test::Remove
            && stats.frame == RESTORE
            && let (Some((entity, ..)), Some(target)) = (left, story.taken)
        {
            commands.entity(entity).insert(target);
        }
        if test == Test::NoAssist && stats.frame == from {
            for camera in &main {
                commands.entity(camera).remove::<AimAssist>();
            }
        }
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let stick = gamepad.right_stick();
    if stick.length_squared() >= 0.04 {
        let turn = stick * TURN_SPEED * look.slow * time.delta_secs();
        look.yaw -= turn.x;
        look.pitch = (look.pitch + turn.y).clamp(-1.2, 1.2);
    }
}

/// The camera's help, from the engine, added to the view's angles (not while the
/// script shakes the view: there it only watches which twin helps).
fn apply_help(
    stats: Res<FrameStats>,
    main: Query<&AimHelp, With<Main>>,
    plain: Query<&AimHelp, With<Plain>>,
    objects: Query<(Entity, &Name, &GlobalTransform, Option<&AimTarget>)>,
    mut look: ResMut<Look>,
    mut story: ResMut<Story>,
) {
    let help = main.single().copied().unwrap_or(AimHelp::NONE);
    let test = test_at(stats.frame);
    if test.is_none_or(|(_, test, ..)| test != Test::Shake) {
        look.yaw += help.turn.x;
        look.pitch += help.turn.y;
    }
    look.slow = help.slow;
    if let Some((_, test, name, _)) = test
        && let Some(point) = aim_point(&objects, name)
    {
        let left = look.yaw - angles_to(point).0;
        let other = plain.single().copied().unwrap_or(AimHelp::NONE);
        story.frames.push((test, stats.frame, help, other, left));
    }
}

/// The camera at the eye, looking along the view; the plain entity aims the same way.
fn look(
    look: Res<Look>,
    mut cameras: Query<&mut Transform, With<Main>>,
    mut plain: Query<&mut AimAssist, With<Plain>>,
) {
    if let Ok(mut camera) = cameras.single_mut() {
        camera.rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
    }
    for mut aim in &mut plain {
        aim.from = AimFrom::Angles {
            eye: EYE,
            yaw: look.yaw,
            pitch: look.pitch,
        };
    }
}

/// The target that helps the camera turns orange; the others keep their own colour.
fn paint(
    mut commands: Commands,
    main: Query<&AimHelp, With<Main>>,
    mut objects: Query<(Entity, &mut Mesh3d, Option<&Own>), With<Name>>,
) {
    let helped = main.single().ok().and_then(|help| help.target);
    for (entity, mut mesh, own) in &mut objects {
        let Some(&Own(color)) = own else {
            commands.entity(entity).insert(Own(mesh.color));
            continue;
        };
        mesh.color = if Some(entity) == helped {
            HELPED
        } else {
            color
        };
    }
}

/// Three lines: the test, the target, the turn and the stick's speed.
fn hud(
    stats: Res<FrameStats>,
    main: Query<&AimHelp, With<Main>>,
    names: Query<&Name>,
    mut texts: Query<(&Hud, &mut Text)>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let help = main.single().copied().unwrap_or(AimHelp::NONE);
    let target = help.target.and_then(|entity| names.get(entity).ok());
    for (line, mut text) in &mut texts {
        text.text = match line.0 {
            0 => format!(
                "TEST {}",
                test_at(stats.frame).map_or("-", |(_, test, ..)| match test {
                    Test::Untagged => "NO PROPERTY",
                    Test::Priority => "PRIORITY",
                    Test::Shake => "STICKINESS",
                    Test::Remove => "REMOVE TARGET",
                    Test::NoAssist => "REMOVE ASSIST",
                })
            ),
            1 => format!("TARGET {}", target.map_or("NONE", |name| name.as_str())),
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
#[allow(clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    range: Option<Res<Range>>,
    scenes: Res<Scenes>,
    objects: Query<(
        Entity,
        &Name,
        &GlobalTransform,
        Option<&AimTarget>,
        Option<&Points>,
        Option<&Team>,
    )>,
    main: Query<(&AimHelp, Has<AimAssist>), With<Main>>,
) {
    let Some(range) = range else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let find = |name: &str| objects.iter().find(|(_, n, ..)| n.as_str() == name);
    let entity = |name: &str| find(name).map(|(entity, ..)| entity);
    let of = |test: Test, after: u32| {
        story
            .frames
            .iter()
            .filter(move |(which, frame, ..)| *which == test && *frame >= after)
            .map(|&(_, frame, help, plain, left)| (frame, help, plain, left))
    };
    let start = |test: Test| SCRIPT.iter().find(|s| s.2 == test).map_or(0, |s| s.0);
    let names = |helps: &mut dyn Iterator<Item = Option<Entity>>| -> Vec<&str> {
        helps
            .map(|target| {
                target
                    .and_then(|e| objects.get(e).ok())
                    .map_or("-", |(_, name, ..)| name.as_str())
            })
            .collect()
    };
    println!(
        "frame {}: {} objects in the range, {} of them targets; shake: camera {:?}, plain {:?}",
        stats.frame,
        scenes.object_count(range.0),
        objects.iter().filter(|o| o.3.is_some()).count(),
        names(&mut of(Test::Shake, start(Test::Shake) + 2).map(|o| o.1.target)),
        names(&mut of(Test::Shake, start(Test::Shake) + 2).map(|o| o.2.target)),
    );

    // Properties became components, made from their values.
    let targets: Vec<&str> = objects
        .iter()
        .filter(|o| o.3.is_some())
        .map(|o| o.1.as_str())
        .collect();
    t.check(
        "the objects with the AimTarget property, and only they, are targets",
        targets.len() == 5 && find("Decoy").is_some_and(|o| o.3.is_none()),
    );
    let boss = find("Boss");
    t.check(
        "a property's value is the component's: priority 3, a switch 1, aim 1.6 m up",
        boss.is_some_and(|o| {
            o.3 == Some(&AimTarget {
                priority: 3.0,
                offset: Vec3::new(0.0, 1.6, 0.0),
            })
        }) && find("Grunt").is_some_and(|o| o.3.is_some_and(|t| t.priority == 1.0)),
    );
    t.check(
        "the game's own properties became its components: Points from a number, Team from text",
        boss.is_some_and(|o| o.4 == Some(&Points(500)) && o.5 == Some(&Team(String::from("red"))))
            && find("Decoy").is_some_and(|o| o.4 == Some(&Points(10)) && o.5.is_none()),
    );

    // An object without the property: in the cone, but never helped.
    let decoy = find("Decoy").map(|o| o.2.translation() + Vec3::Y * 1.6);
    let (yaw, pitch) = decoy.map_or((0.0, 0.0), angles_to);
    let would = decoy.and_then(|at| {
        ASSIST
            .help(EYE, yaw + 0.02, pitch, [at], None, 1.0 / 60.0)
            .target
    });
    t.check(
        "an object without AimTarget is never helped (as a target it would be)",
        would == Some(0)
            && of(Test::Untagged, start(Test::Untagged) + 2).count() > 15
            && of(Test::Untagged, start(Test::Untagged) + 2)
                .all(|(_, help, plain, _)| help == AimHelp::NONE && plain == AimHelp::NONE),
    );

    // Priority: Boss helps, although Grunt is nearer the middle (without priority it wins).
    let point = |name: &str| find(name).and_then(|o| Some(o.2.transform_point(o.3?.offset)));
    let (grunt_at, boss_at) = (point("Grunt"), point("Boss"));
    let (grunt_yaw, grunt_pitch) = grunt_at.map_or((0.0, 0.0), angles_to);
    let unweighted = match (grunt_at, boss_at) {
        (Some(g), Some(b)) => {
            ASSIST
                .help(EYE, grunt_yaw - 0.01, grunt_pitch, [g, b], None, 1.0 / 60.0)
                .target
        }
        _ => None,
    };
    let priority: Vec<_> = of(Test::Priority, start(Test::Priority) + 2).collect();
    t.check(
        "a higher priority wins over a target nearer the middle",
        unweighted == Some(0)
            && priority.len() > 25
            && priority
                .iter()
                .all(|(_, help, ..)| help.target == entity("Boss")),
    );
    // The view goes over to the boss: further left of the grunt every frame.
    let boss_left = boss_at.map_or(0.0, |b| angles_to(b).0) - grunt_yaw;
    t.check(
        "and draws the view across to itself, never past it",
        priority.windows(2).all(|pair| pair[1].3 < pair[0].3)
            && priority
                .last()
                .is_some_and(|&(.., left)| left > boss_left && left < boss_left * 0.3),
    );

    // Stickiness: the camera keeps one twin while the view shakes; the plain one flips.
    let shake: Vec<_> = of(Test::Shake, start(Test::Shake) + 2).collect();
    let changes = |pick: fn(&(u32, AimHelp, AimHelp, f32)) -> Option<Entity>| {
        shake
            .windows(2)
            .filter(|pair| pick(&pair[0]) != pick(&pair[1]))
            .count()
    };
    let twins = [entity("TwinA"), entity("TwinB")];
    t.check(
        "with stickiness the help stays on one of two equal targets while the view shakes",
        shake.len() > 30
            && changes(|o| o.1.target) == 0
            && shake.first().is_some_and(|o| twins.contains(&o.1.target)),
    );
    t.check(
        "without it the help flips between them every frame",
        changes(|o| o.2.target) + 1 >= shake.len()
            && shake.iter().all(|o| twins.contains(&o.2.target)),
    );

    // Taking AimTarget off Left stops its help; putting it back starts it again.
    let left = entity("Left");
    let remove: Vec<_> = of(Test::Remove, start(Test::Remove) + 2).collect();
    let during = |from: u32, to: u32| remove.iter().filter(move |o| (from..=to).contains(&o.0));
    t.check(
        "removing AimTarget at run time stops the help, inserting it again restores it",
        during(start(Test::Remove) + 2, REMOVE).count() > 10
            && during(start(Test::Remove) + 2, REMOVE).all(|o| o.1.target == left)
            && during(REMOVE + 1, RESTORE).count() > 8
            && during(REMOVE + 1, RESTORE).all(|o| o.1 == AimHelp::NONE && o.2 == AimHelp::NONE)
            && during(RESTORE + 1, start(Test::NoAssist)).count() > 5
            && during(RESTORE + 1, start(Test::NoAssist)).all(|o| o.1.target == left),
    );

    // Taking AimAssist off the camera: its help is none; the plain entity still aims.
    let without = of(Test::NoAssist, start(Test::NoAssist) + 1);
    t.check(
        "removing AimAssist sets the camera's help to none; another aiming entity goes on",
        main.single()
            .is_ok_and(|(help, has)| *help == AimHelp::NONE && !has)
            && without.clone().count() > 8
            && without
                .clone()
                .all(|o| o.1 == AimHelp::NONE && o.2.target == left),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the controller is yours from now on
}
