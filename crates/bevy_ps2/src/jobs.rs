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

/// The plugin's three systems, for ordering other systems against them.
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
const LAST: u8 = u8::MAX - 2;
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
/// to be searched by entity. Entities mostly come out of a query in that order, and
/// then this only looks. (Otherwise a short sort of its own: the standard library's is
/// several kilobytes for each kind of list.)
pub fn in_entity_order<T>(list: &mut [T], entity: impl Fn(&T) -> Entity) {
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
