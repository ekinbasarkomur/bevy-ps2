//! Workflow: a yard laid out in Blender and set up by kinds, the way a scene of nodes
//! with scripts is elsewhere.
//!
//! The example to read for how a level's objects become things that do something,
//! without code that knows the level:
//!
//! - **Each kind is one type in one file** (`src/kinds/`): [`Guard`], [`Crate`],
//!   [`Lamp`], [`Door`]. The file has the component every object of the kind carries,
//!   its fields with their types and defaults, `setup` (once for each object) and the
//!   systems (every frame, over all of them). `main` only lists them: `add_kind`.
//! - **Which object is what** is said in Blender: the custom property `Kind`. The
//!   fields an object sets are its own values; the rest are the defaults in the code.
//! - **A prop is a saved scene**: `PROP_Lamp` has `Kind` = `Lamp` and `Brightness` = 2
//!   on its root, the value of every copy. The copy `Lamp.B` sets 3.5 and a `Tint` on
//!   its marker: that copy alone is brighter and orange.
//! - **A reference to another object** (`Opens` on the door, `Round` on the guard) is
//!   picked in Blender and arrives as an `Entity`.
//! - **A property that names another object, on any object**: the post `Post.A` has
//!   `LookFor` = `Door`, and `app.property_in_scene` makes it the engine's
//!   `LineOfSight` looking for the door, once the whole yard exists.
//! - **`Ready`** is sent for each spawned scene once it is set up: both lamps' before
//!   the yard's, and the yard's before `LevelLoaded`.
//! - **When a kind is set up**: the example writes down the moment a lamp's component
//!   is put on, and what the first `Update` system of that frame can read. All of it
//!   is in the frame the yard arrives in, the setup before `Update`.
//! - **A spawner** (`Spawner` = `Guard` on the empty `Nest`) makes three guards, two
//!   at a time. The game removes one, and the third appears.
//! - **A bot with bones**: a guard looks like the character `CH_Guard`, a mesh on
//!   three bones with two animations. Each guard, placed or spawned, has its own
//!   player: the one on its round walks while the spawned ones stand and look about.
//! - **Every type of field** is used by some kind: numbers, switches, text, lists,
//!   choices, flags, colours (with and without alpha), vectors, directions, angles,
//!   references to objects and meshes, and names of assets.
//! - **The list for the tools**, `assets/properties.json`, is made from these
//!   registrations by every build (`./x props workflow`). The converter checks the
//!   levels against it: `LVL_Wrong` has a mistake in every object, and the build says
//!   so. This game then shows what those objects are at run time.
//!
//! The assets are made by `make-assets.py`, as Blender would export them.
//!
//! Nothing to steer: the guard walks its round. After six seconds the checks run.
#![no_std]
extern crate alloc;
use alloc::{string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{
    AnimationPlayer, Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, Field,
    FrameStats, FromProperty, KindOf, LevelFlowPlugin, LevelLoaded, Levels, LineOfSight, Mesh3d,
    Meshes, MoveIntent, PropSpawn, Properties, PropertyApp, PropertyComponents, Ps2Plugin, Ready,
    SceneReady, Scenes, SightTarget, Skin, Spawned, SpawnedBy, SpawnedGone, Spawner, UnknownKind,
    Value,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

pub mod kinds;
use kinds::{Crate, Door, Guard, Lamp};

ps2_rt::entry!(main);

const SKY: Color = Color(60, 70, 100);
/// What a lamp's light is when neither the lamp nor its prop says: the game's own
/// choice, in place of the white the field declares.
const WARM: Color = Color(255, 230, 180);
/// The frame the game removes one of the spawner's guards, and the frame of the checks.
const REMOVE_AT: u32 = 150;
const CHECK_AT: u32 = 360;
/// The list the tools read, as it is in the repository: the checks see that it names
/// everything this game registers.
const LIST: &str = include_str!("../assets/properties.json");

/// A property that becomes a component by a rule, beside the kinds: what a crate is
/// worth.
#[derive(Component, Debug, PartialEq)]
struct Points(u32);

impl FromProperty for Points {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}

/// What has happened so far, for the checks.
#[derive(Resource, Default)]
struct Log {
    /// The root of every scene `Ready` was sent for, in order.
    ready: Vec<Entity>,
    /// Whether the level's `Ready` had come when its `LevelLoaded` did.
    ready_before_loaded: bool,
    level: Option<Entity>,
    /// The root the level with mistakes was spawned under.
    wrong: Option<Entity>,
    spawned: u32,
    gone: u32,
    /// The most of the spawner's guards alive at once.
    most_alive: usize,
    removed: bool,
    reported: bool,
    /// The farthest a leg has swung so far (the sine of half the angle), among the
    /// guard on its round and among the spawner's, who stand.
    walker_legs: f32,
    standing_legs: f32,
    /// The farthest the hips of one of the spawner's have turned.
    standing_hips: f32,
}

/// What happened when the yard arrived, in the order it did: the frame, the last of
/// the game's own systems to have run before it (`First`, `Update`), and what. The
/// page on a kind's place in the frame (docs/lifecycle/objects.md) prints it.
#[derive(Resource, Default)]
struct Order {
    frame: u32,
    after: &'static str,
    seen: Vec<(u32, &'static str, &'static str)>,
}

impl Order {
    /// Writes `what` down, the first time it happens.
    fn note(&mut self, what: &'static str) {
        if !self.seen.iter().any(|(.., seen)| *seen == what) {
            self.seen.push((self.frame, self.after, what));
        }
    }
}

/// The frame begins: counted in `First`.
fn frame_begins(mut order: ResMut<Order>) {
    order.frame += 1;
    order.after = "First";
}

/// A lamp's component has just been put on its entity: the moment its hooks run, and
/// the moment right after the kind's `setup` returned it.
fn lamp_inserted(_: On<Add<Lamp>>, mut order: ResMut<Order>) {
    order.note("Lamp inserted (its setup has run; on_add hooks and Add observers run)");
}

/// The first of the game's `Update` systems: what is there to read.
fn update_begins(
    mut order: ResMut<Order>,
    new: Query<(), Added<Lamp>>,
    mut ready: MessageReader<Ready>,
    mut loaded: MessageReader<LevelLoaded>,
) {
    order.after = "Update";
    if !new.is_empty() {
        order.note("Added<Lamp> matches in Update");
    }
    if ready.read().next().is_some() {
        order.note("Ready is read in Update");
    }
    if loaded.read().next().is_some() {
        order.note("LevelLoaded is read in Update");
    }
}

fn main() {
    println!("workflow");
    App::new()
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..DisplaySettings::default()
        })
        .add_plugins((Ps2Plugin, LevelFlowPlugin))
        .insert_resource(ClearColor(SKY))
        .init_resource::<Log>()
        .init_resource::<Order>()
        // The kinds: each brings its fields, its setup and its systems.
        .add_kind::<Guard>()
        .add_kind::<Crate>()
        .add_kind::<Lamp>()
        .add_kind::<Door>()
        // A lamp that says nothing shines warm, not white.
        .property_default("Tint", "1 0.902 0.706")
        // Properties that become components by a rule: the engine's spawner, and one
        // of the game's own, described for the tools.
        .property::<Spawner>("Spawner")
        .property::<Points>("Points")
        // And one that names another object: made once the object's whole scene exists.
        .property_in_scene::<LineOfSight>("LookFor")
        .describe(
            Field::whole("Points", 10)
                .range(0.0, 1000.0)
                .about("What the object is worth when collected"),
        )
        .add_message::<Spawned>()
        .add_message::<SpawnedGone>()
        .add_systems(Startup, setup)
        // (`note` before `arrive`: both read what was sent before `Update`, and the
        // checks ask which of the two messages was there first.)
        .add_systems(
            Update,
            (
                (update_begins, note, arrive).chain(),
                remove_one,
                watch_bones,
            ),
        )
        .add_systems(First, (frame_begins, checks).chain())
        .add_observer(lamp_inserted)
        .run();
}

fn setup(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(0.0, 11.0, 13.0).looking_at(Vec3::new(0.0, 0.0, -1.0), Vec3::Y),
    ));
    // The guards' figure is read now, not when the first guard appears.
    if let Err(error) = scenes.load("characters/CH_Guard.scn", &mut display, &mut meshes) {
        println!("CH_Guard: {error:?}");
    }
    levels.switch_to("Yard");
}

/// Writes down what the engine reports.
fn note(
    mut ready: MessageReader<Ready>,
    mut spawned: MessageReader<Spawned>,
    mut gone: MessageReader<SpawnedGone>,
    spawners: Query<&Spawner>,
    mut log: ResMut<Log>,
) {
    log.ready.extend(ready.read().map(|ready| ready.root));
    log.spawned += spawned.read().count() as u32;
    log.gone += gone.read().count() as u32;
    for spawner in &spawners {
        log.most_alive = log.most_alive.max(spawner.alive().len());
    }
}

/// The yard has arrived: beside it, the level with mistakes, to see what they do.
fn arrive(
    mut commands: Commands,
    mut loaded: MessageReader<LevelLoaded>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut log: ResMut<Log>,
) {
    for level in loaded.read() {
        log.level = Some(level.root);
        log.ready_before_loaded = log.ready.contains(&level.root);
        match scenes.load("levels/LVL_Wrong.scn", &mut display, &mut meshes) {
            Ok(wrong) => {
                let root = commands
                    .spawn((
                        Transform::from_xyz(0.0, 0.0, 30.0),
                        Name::new("wrong"),
                        ChildOf(level.root),
                    ))
                    .id();
                scenes.spawn_under(wrong, root, &mut commands);
                log.wrong = Some(root);
            }
            Err(error) => println!("LVL_Wrong: {error:?}"),
        }
    }
}

/// The game takes one of the spawner's guards away, once: the spawner makes its last.
fn remove_one(
    mut commands: Commands,
    stats: Res<FrameStats>,
    spawners: Query<&Spawner>,
    mut log: ResMut<Log>,
) {
    if stats.frame < REMOVE_AT || log.removed {
        return;
    }
    if let Some(&first) = spawners.iter().find_map(|spawner| spawner.alive().first()) {
        commands.entity(first).despawn();
        log.removed = true;
    }
}

/// Notes how far the guards' bones have turned: the legs of the one that walks, and
/// the legs and hips of those that stand.
fn watch_bones(
    guards: Query<(Entity, Has<SpawnedBy>), With<Guard>>,
    parents: Query<&ChildOf>,
    bones: Query<(Entity, &Name, &Transform)>,
    mut log: ResMut<Log>,
) {
    for (bone, name, at) in &bones {
        let (leg, hips) = (name.as_str() == "Leg.L", name.as_str() == "Hips");
        if !(leg || hips) {
            continue;
        }
        // Whose bone it is: the guard above it.
        let owner = parents
            .iter_ancestors(bone)
            .find_map(|above| guards.get(above).ok());
        match owner {
            Some((_, false)) if leg => log.walker_legs = log.walker_legs.max(at.rotation.x.abs()),
            Some((_, true)) if leg => {
                log.standing_legs = log.standing_legs.max(at.rotation.x.abs())
            }
            Some((_, true)) => log.standing_hips = log.standing_hips.max(at.rotation.y.abs()),
            _ => {}
        }
    }
}

/// What the checks read.
type World<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static Name,
            Option<&'static ChildOf>,
            Option<&'static KindOf>,
        ),
    >,
    Query<'w, 's, (&'static Guard, Has<MoveIntent>, Option<&'static SpawnedBy>)>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static Guard,
            &'static Transform,
            Option<&'static AnimationPlayer>,
            Has<SpawnedBy>,
        ),
    >,
    Query<'w, 's, (Has<Skin>, Has<Mesh3d>)>,
    Res<'w, Scenes>,
    Query<'w, 's, (&'static Crate, Option<&'static Points>)>,
    Query<'w, 's, &'static Lamp>,
    Query<'w, 's, &'static Door>,
    Query<'w, 's, &'static Spawner>,
    Query<'w, 's, &'static UnknownKind>,
    Query<'w, 's, (Has<SceneReady>, Has<PropSpawn>, Has<Lamp>)>,
    Query<'w, 's, &'static LineOfSight>,
);

fn checks(
    stats: Res<FrameStats>,
    rules: Res<PropertyComponents>,
    levels: Res<Levels>,
    mut log: ResMut<Log>,
    order: Res<Order>,
    (names, guards, bots, parts, scenes, crates, lamps, doors, spawners, unknown, roots, sights): World,
) {
    if log.reported || stats.frame < CHECK_AT {
        return;
    }
    log.reported = true;
    // The entity called `name` whose parent is `under` (or anywhere, for `None`).
    let find = |name: &str, under: Option<Entity>| {
        names
            .iter()
            .find(|(_, has, parent, _)| {
                has.as_str() == name
                    && under.is_none_or(|under| parent.map(ChildOf::parent) == Some(under))
            })
            .map(|(entity, ..)| entity)
    };
    let level = log.level;
    let lamp_of = |marker: &str| {
        let marker = find(marker, level)?;
        lamps.get(find("Lamp", Some(marker))?).ok()
    };
    let mut t = Checks::new();

    // Kinds: each built, with its component and what its setup put beside it.
    let guard = find("Guard", level).and_then(|guard| guards.get(guard).ok());
    println!("guard {:?}", guard.map(|(guard, ..)| guard));
    t.check(
        "the guard is a Guard with the values its object set and a MoveIntent",
        guard.is_some_and(|(guard, moves, by)| {
            guard.speed == 3.0 && guard.round.len() == 3 && moves && by.is_none()
        }),
    );
    t.check(
        "fields it did not set are the defaults declared in Rust",
        guard.is_some_and(|(guard, ..)| guard.team == 0b001 && guard.mood == 0),
    );
    let posts = ["Post.A", "Post.B", "Post.C"].map(|post| find(post, level));
    t.check(
        "its round names other objects, and they arrived as their entities, in order",
        guard.is_some_and(|(guard, ..)| guard.round.iter().map(|&e| Some(e)).eq(posts)),
    );
    t.check(
        "it walked: at least two points of its round reached",
        guard.is_some_and(|(guard, ..)| guard.reached >= 2),
    );
    let crate_of = |name: &str| find(name, level).and_then(|found| crates.get(found).ok());
    t.check(
        "a crate with only its Kind has every default",
        crate_of("Crate.001")
            == Some((
                &Crate {
                    weight: 10.0,
                    contents: Vec::new(),
                    spill: Vec3::new(0.0, 0.5, 0.0),
                    lid: None,
                },
                None,
            )),
    );
    let lid = find("Crate.002", level).and_then(|full| find("Crate.002.Lid", Some(full)));
    let full = Crate {
        weight: 40.0,
        contents: alloc::vec![String::from("coin"), String::from("key")],
        // (In Blender 0.5 0 1, with z up: the converter turned it to the game's axes.)
        spill: Vec3::new(0.5, 1.0, 0.0),
        lid,
    };
    t.check(
        "a crate with values of its own has them, and a property rule applied beside the kind",
        crate_of("Crate.002") == Some((&full, Some(&Points(50)))),
    );
    t.check(
        "a vector field arrived in the game's axes, and a mesh field as the mesh object's entity",
        crate_of("Crate.002").is_some_and(|(full, _)| {
            full.spill == Vec3::new(0.5, 1.0, 0.0)
                && full.lid.is_some()
                && full.lid == lid
                && lid.is_some_and(|lid| parts.get(lid).is_ok_and(|(_, mesh)| mesh))
        }),
    );
    t.check(
        "every object of a kind carries KindOf",
        ["Guard", "Crate.001", "Lamp.C", "Door"].iter().all(|name| {
            names
                .iter()
                .any(|(_, has, _, kind)| has.as_str() == *name && kind.is_some())
        }),
    );

    // A prop's root, its copies, and the order of where a value comes from.
    println!("lamps A {:?}, B {:?}", lamp_of("Lamp.A"), lamp_of("Lamp.B"));
    t.check(
        "a copy that sets nothing has the prop root's value (2), not the kind's default (1)",
        lamp_of("Lamp.A").is_some_and(|lamp| lamp.brightness == 2.0 && lamp.lit),
    );
    t.check(
        "the copy that sets Brightness and Tint on its marker has them, and only that copy",
        lamp_of("Lamp.B")
            .is_some_and(|lamp| lamp.brightness == 3.5 && lamp.tint == Color(255, 128, 64))
            && lamp_of("Lamp.A").is_some_and(|lamp| lamp.tint == WARM),
    );
    let own = find("Lamp.C", level).and_then(|lamp| lamps.get(lamp).ok());
    t.check(
        "a lamp of the level itself has the kind's default, and the game-wide tint",
        own.is_some_and(|lamp| lamp.brightness == 1.0 && lamp.tint == WARM),
    );
    t.check(
        "a colour with alpha arrived as four parts where it is set, and is the default elsewhere",
        own.is_some_and(|lamp| lamp.glow == (Color(51, 153, 255), 51))
            && lamp_of("Lamp.A").is_some_and(|lamp| lamp.glow == (Color(255, 240, 200), 128)),
    );
    let markers = [find("Lamp.A", level), find("Lamp.B", level)];
    t.check(
        "a marker is only a place: the Lamp is on the prop's root",
        markers.iter().all(|marker| {
            marker
                .is_some_and(|marker| roots.get(marker).is_ok_and(|(_, prop, lamp)| prop && !lamp))
        }),
    );
    t.check(
        "the converter left out the copies Blender exports under collection instances",
        names
            .iter()
            .filter(|(_, name, ..)| name.as_str() == "Lamp.Head")
            .count()
            == 2,
    );

    // A reference picked in Blender.
    let door = find("Door", level).and_then(|door| doors.get(door).ok());
    t.check(
        "the door's Opens is the entity of the object it names, and its angle is in radians",
        door.is_some_and(|door| {
            door.opens.is_some()
                && door.opens == markers[1]
                && door.open
                && (door.swing - 60f32.to_radians()).abs() < 1e-4
                && (door.turned - door.swing).abs() < 1e-4
        }),
    );

    t.check(
        "an asset field arrived as the name it was given: the level behind the door",
        door.is_some_and(|door| door.leads == "Wrong"),
    );

    // A property that names another object, by a rule that waits for the scene.
    let watch = find("Post.A", level).and_then(|post| sights.get(post).ok());
    println!(
        "the post's sight {:?}",
        watch.map(|sight| (sight.target, sight.range))
    );
    t.check(
        "a property naming another object became a component: the post looks for the door",
        watch.is_some_and(|sight| {
            find("Door", level).map(SightTarget::Entity) == Some(sight.target)
                && sight.range == 12.0
        }) && sights.iter().count() == 1,
    );

    // When a kind is set up, in the frame the level arrives in.
    for (frame, after, what) in &order.seen {
        let when = match *after {
            "First" => "after First and before Update",
            _ => "in Update",
        };
        println!("order: frame {frame}, {when}: {what}");
    }
    let at = |what: &str| {
        order
            .seen
            .iter()
            .position(|(.., seen)| seen.starts_with(what))
    };
    let arrived = order.seen.first().map(|&(frame, ..)| frame);
    t.check(
        "a kind is set up before Update of the frame its level arrives in, where Added, Ready and LevelLoaded are all read",
        matches!(
            (at("Lamp inserted"), at("Added<Lamp>"), at("Ready"), at("LevelLoaded")),
            (Some(0), Some(1), Some(2), Some(3))
        ) && order.seen[0].1 == "First"
            && order.seen.iter().all(|&(frame, ..)| Some(frame) == arrived)
            && order.seen[1..].iter().all(|&(_, after, _)| after == "Update"),
    );

    // Ready: children first, and before LevelLoaded.
    let place = |root: Option<Entity>| log.ready.iter().position(|&ready| Some(ready) == root);
    println!("ready {:?}, level {:?}", log.ready, level);
    t.check(
        "Ready came for both copies before the level they stand in",
        matches!(
            (place(markers[0]), place(markers[1]), place(level)),
            (Some(a), Some(b), Some(level)) if a < b && b < level
        ),
    );
    t.check(
        "the level's Ready came before its LevelLoaded, and its root has SceneReady",
        log.ready_before_loaded
            && level.is_some_and(|level| roots.get(level).is_ok_and(|(ready, ..)| ready)),
    );
    t.check(
        "a model a kind asked for (the guards' figure) has a Ready of its own",
        find("Guard", level).is_some_and(|guard| place(Some(guard)).is_some()),
    );

    // The spawner.
    let nest = spawners.iter().next();
    println!(
        "spawner {:?}, spawned {}, gone {}, most alive {}",
        nest.map(|nest| (nest.made, nest.gone, nest.alive().len())),
        log.spawned,
        log.gone,
        log.most_alive
    );
    t.check(
        "the spawner read its settings from Blender",
        nest.is_some_and(|nest| {
            nest.kind == "Guard" && nest.count == 3 && nest.max_alive == 2 && nest.radius == 2.0
        }),
    );
    t.check(
        "it never had more alive than its limit, and made its count in all",
        log.most_alive == 2 && nest.is_some_and(|nest| nest.made == 3 && nest.finished()),
    );
    t.check(
        "one was removed: SpawnedGone told of it, and the dead stayed dead",
        log.removed && log.gone == 1 && log.spawned == 3 && nest.is_some_and(|nest| nest.gone == 1),
    );
    let made: Vec<&Guard> = guards
        .iter()
        .filter(|(.., by)| by.is_some())
        .map(|(guard, ..)| guard)
        .collect();
    t.check(
        "what it made are guards, with the Speed set on the spawner's object",
        made.len() == 2
            && made
                .iter()
                .all(|guard| guard.speed == 1.5 && guard.round.is_empty()),
    );

    // Bots with bones: each guard has its own figure, skin and player.
    let figure = |bot: Entity| find("Guard", Some(bot));
    let animation = |player: Option<&AnimationPlayer>| {
        let player = player?;
        let playing = player.playing()?;
        ["Walk", "Idle"]
            .into_iter()
            .find(|name| scenes.animation(player.scene(), name) == Some(playing))
    };
    let mut times: Vec<f32> = Vec::new();
    for (_, _, _, player, _) in &bots {
        times.extend(player.map(|player| player.time));
    }
    println!(
        "bots {}, player times {:?}, legs walking {} standing {}, hips standing {}",
        bots.iter().count(),
        times,
        log.walker_legs,
        log.standing_legs,
        log.standing_hips
    );
    t.check(
        "every guard, placed or spawned, has the boned figure: a mesh with a Skin under it",
        bots.iter().count() == 3
            && bots.iter().all(|(bot, ..)| {
                figure(bot).is_some_and(|mesh| parts.get(mesh) == Ok((true, true)))
            }),
    );
    t.check(
        "each has a player of its own: the one on its round plays Walk, the spawned ones Idle",
        bots.iter().all(|(_, _, _, player, spawned)| {
            animation(player) == Some(if spawned { "Idle" } else { "Walk" })
        }),
    );
    t.check(
        "each animates in its own time: no two players are at the same moment",
        times.len() == 3
            && times[0] != times[1]
            && times[1] != times[2]
            && times[0] != times[2]
            && times.iter().all(|&time| time > 0.0),
    );
    t.check(
        "the bones moved: the walker's legs swung, the standing ones' hips turned and their legs did not",
        log.walker_legs > 0.2 && log.standing_hips > 0.08 && log.standing_legs == 0.0,
    );
    t.check(
        "a direction field: the spawned guards look the way the spawner's Facing says, the other its default",
        bots.iter().all(|(_, guard, at, _, spawned)| {
            if spawned {
                guard.facing == Vec3::X && (at.rotation * Vec3::NEG_Z).distance(Vec3::X) < 1e-3
            } else {
                guard.facing == Vec3::NEG_Z
            }
        }),
    );

    // The level with mistakes, at run time.
    let wrong = log.wrong;
    let lamp_in = |name: &str| find(name, wrong).and_then(|lamp| lamps.get(lamp).ok());
    t.check(
        "a Kind that is not registered is reported: an UnknownKind with the name asked for",
        unknown
            .iter()
            .map(|unknown| unknown.0.as_str())
            .eq(["Gost"]),
    );
    t.check(
        "a misspelt property changes nothing: the default is used",
        lamp_in("Lamp.Typo").is_some_and(|lamp| lamp.brightness == 1.0),
    );
    t.check(
        "a value out of its range is still the value (the range is for the tools)",
        lamp_in("Lamp.Far").is_some_and(|lamp| lamp.brightness == 9.0),
    );
    t.check(
        "text where a number belongs counts as not set",
        find("Crate.Odd", wrong)
            .and_then(|found| crates.get(found).ok())
            .is_some_and(|(found, _)| found.weight == 10.0),
    );

    // The list for the tools names everything registered here.
    let listed = |name: &str| LIST.contains(&alloc::format!("\"name\": \"{name}\""));
    let mut missing = Vec::new();
    for kind in rules.kinds() {
        if !listed(kind) {
            missing.push(kind);
        }
        for field in rules.kind_fields(kind).unwrap_or(&[]) {
            if !listed(field.name()) {
                missing.push(field.name());
            }
        }
    }
    println!(
        "kinds {:?}, missing from the list {:?}",
        rules.kinds().collect::<Vec<_>>(),
        missing
    );
    t.check(
        "assets/properties.json lists every kind and field registered, and the game's own property",
        rules.kinds().count() == 4 && missing.is_empty() && listed("Points"),
    );
    t.check(
        "it lists the engine's properties too, and says which this game registers",
        ["SpawnPoint", "PropSpawn", "Trigger", "LodLevels", "Spawner"]
            .iter()
            .all(|name| listed(name))
            && LIST.contains("\"game\": \"workflow\""),
    );
    t.check("no level failed to load", levels.error().is_none());
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the guard walks on
}
