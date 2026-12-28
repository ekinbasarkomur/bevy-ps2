//! Work the plugin does every frame, but only in a game that uses it.
//!
//! A system added to the schedule is part of every game's program, used or not: 10 to
//! 20 KB for each kind of query it makes, measured on the web build (as eight queries in
//! two systems, tweens, delays and cooldowns added 118 KB to a game without any; with
//! some twenty features each a system of its own, every console program was 600 KB
//! larger). So they are not systems. Each is a *job*: a function that is handed the
//! world. A job is put on the list the first time a game uses what it is for, and the
//! plugin's three systems here call the jobs on their lists.
//!
//! What "uses" means decides whether the code is in the program at all. The linker
//! keeps a function only if something that is kept names it, so a job must be named
//! only by what a game itself names:
//! - a component's `on_add` hook ([`enlist`], [`enlist_late`]): the hook is part of the
//!   program only if some code in it names the component;
//! - a method of a resource that the game calls (`Levels::switch_to`, `Actions::bind`,
//!   `Scenes::unload_since`): the method leaves the job in the resource, and
//!   [`run_early`] or [`run`] takes it from there ([`Request`]).
//!
//! Nothing the plugin always does may name such a component or job: one query for it
//! in a system of the plugin, and every game has the code again.
//!
//! So a game that never makes a `Tween<Tint>` has no code for one, and a game that uses
//! none of this pays for three systems that each look at an empty list, and for three
//! looks a frame at whether a resource has left a job.
//!
//! There are three lists. *Early* jobs run in `PreUpdate`, after Bevy has taken in the
//! frame's input and before the game's `Update` ([`run_early`]). Most jobs move things,
//! so they run after `Update` and before transforms are passed down to children
//! ([`run`]). A *late* job runs after that ([`run_late`]), when every entity's place in
//! the world is known: the cameras' shake and blends are one.
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_ecs::query::{IterQueryData, QueryState};
use bevy_ecs::system::{SystemParam, SystemParamItem, SystemState};
use bevy_ecs::world::DeferredWorld;
use bevy_time::Time;
use core::any::{Any, TypeId};
use core::time::Duration;

/// What a job keeps between frames: its query, made the first time it runs.
pub type State = Option<Box<dyn Any + Send + Sync>>;

/// Moves every component of one type on by the frame's time.
pub type Job = fn(&mut World, &mut State, Duration);

struct Entry {
    /// The component type the job is for: one job for each.
    kind: TypeId,
    /// Jobs with a lower number run first; among equals, the one listed first.
    rank: u8,
    run: Job,
    state: State,
}

/// Where in the frame a list of jobs runs.
#[derive(Clone, Copy)]
enum When {
    Early = 0,
    Update = 1,
    Late = 2,
}

/// The jobs of what this game has used so far, by when they run.
#[derive(Resource, Default)]
pub struct Jobs([Vec<Entry>; 3]);

/// The plugin's three systems, for ordering other systems against them. (A game names
/// them through [`Ps2Systems`].)
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    /// [`run_early`].
    Early,
    /// [`run`].
    Update,
    /// [`run_late`].
    Late,
}

/// A job that a resource's method has asked for, until the plugin's system takes it.
/// (The method has the resource and not the world, so it cannot put the job on the
/// list itself.)
pub type Request = Option<Job>;

/// The rank of most jobs: they run in the order their components first appeared.
const LAST: u8 = u8::MAX - 3;
/// Ranks of the jobs that others build on, which run first whenever they were listed:
/// animations pose the objects of scenes, then `Rotate` turns them, and only then do
/// tweens, attachments and cameras move things (the order these had as systems).
pub const ANIMATE: u8 = 0;
pub const ROTATE: u8 = 1;
/// The rank of the jobs that move characters by what they intend
/// ([`MoveIntent`](crate::MoveIntent)): after the two above and before every job of the
/// usual rank, the cameras among them, so that a camera follows this frame's step.
///
/// The whole order of the update list, then: [`ANIMATE`], [`ROTATE`], [`MOVE`], the
/// jobs without a rank of their own (in the order their components first appeared),
/// [`SIMULATE`], [`POSE`].
pub const MOVE: u8 = 2;
/// The rank of a job that moves bones by simulation (a ragdoll): after the animations
/// and blends, before feet and hands are placed on what it made.
pub const SIMULATE: u8 = u8::MAX - 1;
/// The rank of a job that changes the pose the others have made (feet placed on the
/// ground): it runs after every other job of the list, blends included.
pub const POSE: u8 = u8::MAX;
/// And of the late jobs: meshes are bent to their bones before anything else looks at
/// where things are.
pub const BEND: u8 = 0;
/// A late job that hands on what a later one takes (the fog, for the effects' job).
pub const HAND_ON: u8 = 1;

/// Puts the job for components of type `T` on the list, unless it is there. Called from
/// `T`'s `on_add` hook.
pub fn enlist<T: 'static>(world: &mut DeferredWorld, run: Job) {
    enlist_at(world, When::Update, TypeId::of::<T>(), LAST, run);
}

/// The same for an early job, which runs before the game's `Update` (in `PreUpdate`).
pub fn enlist_early<T: 'static>(world: &mut DeferredWorld, run: Job) {
    enlist_at(world, When::Early, TypeId::of::<T>(), LAST, run);
}

/// [`enlist_early`] for a job that reads what the other early jobs have worked out: it
/// runs after every one of them, whenever it was listed. The level flow runs after
/// [`Levels`](crate::Levels)' own job, so it sees a level the frame it arrives;
/// [`ActionState`](crate::ActionState) copies the frame's actions to entities after
/// the job that works them out. Two such jobs run in the order they were listed.
pub fn enlist_early_last<T: 'static>(world: &mut DeferredWorld, run: Job) {
    enlist_at(world, When::Early, TypeId::of::<T>(), POSE, run);
}

/// The same for a late job, which runs once every entity's `GlobalTransform` is set.
pub fn enlist_late<T: 'static>(world: &mut DeferredWorld, run: Job) {
    enlist_at(world, When::Late, TypeId::of::<T>(), LAST, run);
}

/// [`enlist`] for a job with a rank of its own: [`ANIMATE`], [`ROTATE`] or [`MOVE`]
/// (before the others), [`SIMULATE`] (after the others) or [`POSE`] (after them all).
pub fn enlist_first<T: 'static>(world: &mut DeferredWorld, rank: u8, run: Job) {
    enlist_at(world, When::Update, TypeId::of::<T>(), rank, run);
}

/// [`enlist_late`] for a job that runs before the others: `rank` is [`BEND`] or
/// [`HAND_ON`].
pub fn enlist_late_first<T: 'static>(world: &mut DeferredWorld, rank: u8, run: Job) {
    enlist_at(world, When::Late, TypeId::of::<T>(), rank, run);
}

/// Puts `run` on the update list as the job for `T`, in the place of the job listed
/// for `T` if one is (what that one kept between frames is dropped), and as
/// [`enlist_first`] would if none is. For a component that makes another component's
/// job do more: the fuller job is part of a game only if the game names that
/// component, and a game that does not keeps the plain one, byte for byte.
/// ([`MoveOverride`](crate::MoveOverride) does this to the job of
/// [`MoveIntent`](crate::MoveIntent).) Called from a command, with the whole world,
/// and once: see `motor.rs`.
pub fn enlist_instead<T: 'static>(world: &mut World, rank: u8, run: Job) {
    if !world.contains_resource::<Jobs>() {
        world.insert_resource(Jobs::default());
    }
    let jobs = &mut world.resource_mut::<Jobs>().0[When::Update as usize];
    let kind = TypeId::of::<T>();
    match jobs.iter_mut().find(|entry| entry.kind == kind) {
        // In its place: the order of the list is as it was.
        Some(entry) => (entry.run, entry.state) = (run, None),
        None => add(jobs, kind, rank, run),
    }
}

fn enlist_at(world: &mut DeferredWorld, when: When, kind: TypeId, rank: u8, run: Job) {
    match world.get_resource_mut::<Jobs>() {
        Some(mut jobs) => add(&mut jobs.0[when as usize], kind, rank, run),
        // Before the plugin was added (a resource inserted ahead of it, say), or in a
        // world without it: the list is made now, and the plugin keeps it.
        None => world.commands().queue(move |world: &mut World| {
            if !world.contains_resource::<Jobs>() {
                world.insert_resource(Jobs::default());
            }
            add(
                &mut world.resource_mut::<Jobs>().0[when as usize],
                kind,
                rank,
                run,
            );
        }),
    }
}

fn add(jobs: &mut Vec<Entry>, kind: TypeId, rank: u8, run: Job) {
    if jobs.iter().all(|entry| entry.kind != kind) {
        // After every job of its rank and of the ranks before it.
        let at = jobs.partition_point(|entry| entry.rank <= rank);
        jobs.insert(
            at,
            Entry {
                kind,
                rank,
                run,
                state: None,
            },
        );
    }
}

/// For a job: calls `each` with every entity the query `D` finds. The query is kept in
/// `state`, so it is made once.
pub fn each<D: IterQueryData + 'static>(
    world: &mut World,
    state: &mut State,
    mut each: impl for<'w, 's> FnMut(D::Item<'w, 's>),
) {
    let state = state.get_or_insert_with(|| Box::new(world.query::<D>()));
    let Some(query) = state.downcast_mut::<QueryState<D>>() else {
        return;
    };
    for item in query.iter_mut(world) {
        each(item);
    }
}

/// For a job that is written as a system: calls `run` with the system parameters `P`.
/// What they keep between frames (queries, `Local`s, where a message reader is) is kept
/// in `state`; commands are carried out as soon as `run` returns.
pub fn with<P: SystemParam + 'static>(
    world: &mut World,
    state: &mut State,
    run: impl for<'w, 's> FnOnce(SystemParamItem<'w, 's, P>),
) {
    let state = state.get_or_insert_with(|| Box::new(SystemState::<P>::new(world)));
    let Some(state) = state.downcast_mut::<SystemState<P>>() else {
        return;
    };
    // (A resource it needs is not there, in a world without the whole plugin: nothing
    // to do.)
    match state.get_mut(world) {
        Ok(params) => run(params),
        Err(_) => return,
    }
    state.apply(world);
}

/// Puts a list a job has made for the renderer in the order of its entities' numbers,
/// to be searched by entity (or by whatever `entity` makes of an item). Entities mostly
/// come out of a query in that order, and then this only looks. (Otherwise a short sort of its own: the standard library's is
/// several kilobytes for each kind of list.)
pub fn in_entity_order<T, K: Ord>(list: &mut [T], entity: impl Fn(&T) -> K) {
    if list.is_sorted_by_key(&entity) {
        return;
    }
    // Shell's sort, with the gaps of Ciura.
    for gap in [701, 301, 132, 57, 23, 10, 4, 1] {
        for start in gap..list.len() {
            let mut at = start;
            while at >= gap && entity(&list[at - gap]) > entity(&list[at]) {
                list.swap(at - gap, at);
                at -= gap;
            }
        }
    }
}

/// Runs one list's jobs.
fn run_list(world: &mut World, when: When) {
    if world.resource::<Jobs>().0[when as usize].is_empty() {
        return;
    }
    let delta = world.resource::<Time>().delta();
    let mut next = 0;
    // By number, and with the job's state taken out while it runs: the job has the whole
    // world, the list included.
    while let Some(entry) = world.resource_mut::<Jobs>().0[when as usize].get_mut(next) {
        let (job, mut state) = (entry.run, entry.state.take());
        job(world, &mut state, delta);
        world.resource_mut::<Jobs>().0[when as usize][next].state = state;
        next += 1;
    }
}

/// Moves a job a resource has asked for onto a list. `R` is only the name it is
/// listed under.
fn take<R: 'static>(world: &mut World, request: Request, when: When) {
    if let Some(job) = request {
        let mut jobs = world.resource_mut::<Jobs>();
        add(&mut jobs.0[when as usize], TypeId::of::<R>(), LAST, job);
    }
}

/// The plugin's first system: runs the early jobs, before the game's `Update` systems.
pub fn run_early(world: &mut World) {
    let asked = crate::levels::requested(world);
    take::<crate::Levels>(world, asked, When::Early);
    let asked = crate::actions::requested(world);
    take::<crate::Actions>(world, asked, When::Early);
    run_list(world, When::Early);
}

/// The plugin's system: runs the jobs, after the game's `Update` systems.
pub fn run(world: &mut World) {
    let asked = crate::scene::requested(world);
    take::<crate::Scenes>(world, asked, When::Update);
    run_list(world, When::Update);
}

/// The plugin's other system: runs the late jobs, after transforms have been passed down.
pub fn run_late(world: &mut World) {
    run_list(world, When::Late);
}

// Down here, so that adding it moved no line above (panic messages carry line numbers).

/// The engine's own systems, by name, for ordering a game's systems against them.
///
/// A game's systems mostly go in `Update`, and then none of this is needed: the
/// controller was read before it and everything the engine moves, moves after it. These
/// names are for a system that must sit in the same schedule as the engine's work, on
/// one side of it:
///
/// ```ignore
/// app.add_systems(
///     PostUpdate,
///     // A camera of the game's own: after the engine has walked the characters and
///     // moved the tweens, before transforms are passed down to children.
///     my_camera
///         .after(Ps2Systems::Jobs)
///         .before(TransformSystems::Propagate),
/// )
/// // Reads `OverlapStarted` in the frame the overlap began.
/// .add_systems(PostUpdate, hits.after(Ps2Systems::LateJobs));
/// ```
///
/// | Name | Schedule | What the engine does there |
/// |---|---|---|
/// | `ReadInput` | `First` | Reads the controllers into the `Gamepad`s |
/// | `EarlyJobs` | `PreUpdate` | Levels and tiles come and go, the action map, the level flow, menus |
/// | `Jobs` | `PostUpdate`, before `TransformSystems::Propagate` | Animations, `Rotate`, characters with a `MoveIntent`, tweens, timers, cameras, and last of all `Rope`s |
/// | `LateJobs` | `PostUpdate`, after `TransformSystems::Propagate` | Bones, overlaps and their messages, the lists for drawing |
/// | `Draw` | `Last` | Sends the frame to the graphics chip |
/// | `Present` | `Last`, after `Draw` | Waits for the TV and shows the picture |
///
/// A name only has a meaning in its own schedule: `.after(Ps2Systems::Jobs)` on a system
/// in `Update` orders nothing (and `Update` is before all of `PostUpdate` anyway).
///
/// They are names to order against, with `.before(..)` and `.after(..)` (on a system, a
/// tuple of systems or a set of the game's own). They are not sets to put systems into
/// or to give a condition: `.in_set(Ps2Systems::Jobs)` does not compile. That is what
/// lets a game that names none of them have no code for them: each name stands for a
/// system the engine has anyway, and nothing was added to the schedules to make them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ps2Systems {
    /// The controllers are read: `Gamepad`s made and filled, in `First`.
    ReadInput,
    /// The early jobs, in `PreUpdate`.
    EarlyJobs,
    /// The jobs, in `PostUpdate` before transforms are passed down.
    Jobs,
    /// The late jobs, in `PostUpdate` after transforms are passed down.
    LateJobs,
    /// The frame is drawn, in `Last`.
    Draw,
    /// The finished picture is shown, in `Last` after [`Ps2Systems::Draw`]: the wait
    /// for the TV is here.
    Present,
}

impl bevy_ecs::schedule::IntoSystemSet<()> for Ps2Systems {
    type Set = bevy_ecs::schedule::InternedSystemSet;

    /// The set Bevy knows the named system by.
    ///
    /// (Never inlined, on purpose. Compiled here and named by nothing in the engine,
    /// it is left out of a game that orders against none of these by the linker. As an
    /// inline function it would be compiled into the game instead, and the engine's
    /// systems it names would have to be visible from there: that alone changed how
    /// they were compiled, and made every game 47 bytes larger on the web and 128 on
    /// the console.)
    #[inline(never)]
    fn into_system_set(self) -> Self::Set {
        use bevy_ecs::schedule::IntoSystemSet as Named;
        match self {
            Ps2Systems::ReadInput => Named::into_system_set(crate::input::read_controller).intern(),
            Ps2Systems::EarlyJobs => Step::Early.intern(),
            Ps2Systems::Jobs => Step::Update.intern(),
            Ps2Systems::LateJobs => Step::Late.intern(),
            Ps2Systems::Draw => Named::into_system_set(crate::render::draw).intern(),
            Ps2Systems::Present => Named::into_system_set(crate::render::present).intern(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Controllers, FrameStats, Port, Ps2Plugin, Quad, Recording};
    use bevy_app::{App, First, Last, PostUpdate, PreUpdate, Startup, Update};
    use bevy_ecs::lifecycle::HookContext;
    use bevy_input::gamepad::Gamepad;
    use bevy_transform::TransformSystems;
    use bevy_transform::components::Transform;

    /// What ran, in order.
    #[derive(Resource, Default)]
    struct Ran(Vec<&'static str>);

    /// A component with a job on each of the three lists, which only say that they ran.
    #[derive(Component)]
    #[component(on_add = enlist_all)]
    struct Marked;

    fn enlist_all(mut world: DeferredWorld, _: HookContext) {
        enlist_early::<Marked>(&mut world, |world, _, _| note(world, "early jobs"));
        enlist::<Marked>(&mut world, |world, _, _| note(world, "jobs"));
        enlist_late::<Marked>(&mut world, |world, _, _| note(world, "late jobs"));
    }

    fn note(world: &mut World, what: &'static str) {
        world.resource_mut::<Ran>().0.push(what);
    }

    fn says(what: &'static str) -> impl Fn(ResMut<Ran>) {
        move |mut ran: ResMut<Ran>| ran.0.push(what)
    }

    #[test]
    fn a_game_orders_its_systems_against_the_engines_by_name() {
        let mut app = App::new();
        app.add_plugins(Ps2Plugin)
            .insert_resource(Ran::default())
            .add_systems(
                Startup,
                |mut commands: Commands, mut controllers: ResMut<Controllers>| {
                    // A controller in port 1, played from a recording.
                    controllers.play(Port::ONE, Recording::new().wait(4));
                    commands.spawn(Marked);
                    commands.spawn((
                        Quad {
                            size: bevy_math::Vec2::splat(8.0),
                            color: crate::Color(255, 255, 255),
                        },
                        Transform::IDENTITY,
                    ));
                },
            )
            .add_systems(
                First,
                (
                    (|pads: Query<&Gamepad>, mut ran: ResMut<Ran>| {
                        ran.0.push(if pads.is_empty() {
                            "no gamepad yet"
                        } else {
                            "a gamepad before the read"
                        });
                    })
                    .before(Ps2Systems::ReadInput),
                    (|pads: Query<&Gamepad>, mut ran: ResMut<Ran>| {
                        ran.0.push(if pads.is_empty() {
                            "still no gamepad"
                        } else {
                            "a gamepad"
                        });
                    })
                    .after(Ps2Systems::ReadInput),
                ),
            )
            .add_systems(
                PreUpdate,
                (
                    says("before the early jobs").before(Ps2Systems::EarlyJobs),
                    says("after the early jobs").after(Ps2Systems::EarlyJobs),
                ),
            )
            .add_systems(Update, says("update"))
            .add_systems(
                PostUpdate,
                (
                    says("before the jobs").before(Ps2Systems::Jobs),
                    says("after the jobs")
                        .after(Ps2Systems::Jobs)
                        .before(TransformSystems::Propagate),
                    says("before the late jobs")
                        .after(TransformSystems::Propagate)
                        .before(Ps2Systems::LateJobs),
                    says("after the late jobs").after(Ps2Systems::LateJobs),
                ),
            )
            .add_systems(
                Last,
                (
                    (|stats: Res<FrameStats>, mut ran: ResMut<Ran>| {
                        ran.0.push(if stats.quads == 0 {
                            "nothing drawn yet"
                        } else {
                            "drawn too early"
                        });
                    })
                    .before(Ps2Systems::Draw),
                    (|stats: Res<FrameStats>, mut ran: ResMut<Ran>| {
                        ran.0.push(if stats.quads == 1 && stats.frame == 0 {
                            "drawn, not shown"
                        } else {
                            "not between draw and present"
                        });
                    })
                    .after(Ps2Systems::Draw)
                    .before(Ps2Systems::Present),
                    (|stats: Res<FrameStats>, mut ran: ResMut<Ran>| {
                        ran.0.push(if stats.frame == 1 {
                            "shown"
                        } else {
                            "not shown"
                        });
                    })
                    .after(Ps2Systems::Present),
                ),
            );
        app.finish();
        app.cleanup();
        app.update();
        assert_eq!(
            app.world().resource::<Ran>().0,
            [
                "no gamepad yet",
                "a gamepad",
                "before the early jobs",
                "early jobs",
                "after the early jobs",
                "update",
                "before the jobs",
                "jobs",
                "after the jobs",
                "before the late jobs",
                "late jobs",
                "after the late jobs",
                "nothing drawn yet",
                "drawn, not shown",
                "shown",
            ]
        );
    }
}
