//! Work the plugin does every frame, but only in a game that uses it.
//!
//! A system added to the schedule is part of every game's program, used or not: 10 to
//! 20 KB for each kind of query it makes, measured on the web build (as eight queries in
//! two systems, tweens, delays and cooldowns added 118 KB to a game without any). So
//! they are not systems. Each is a *job*: a function that
//! goes over the components of one type. A job is put on the list by a hook that runs
//! when the first component of its type is added to an entity, and the plugin's one
//! system here ([`run`]) calls the jobs on the list.
//!
//! So a game that never makes a `Tween<Tint>` has no code for one, and a game that uses
//! none of this pays for one system that looks at an empty list.
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_ecs::query::{IterQueryData, QueryState};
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
    run: Job,
    state: State,
}

/// The jobs of the component types this game has used so far.
#[derive(Resource, Default)]
pub struct Jobs(Vec<Entry>);

/// Puts the job for components of type `T` on the list, unless it is there. Called from
/// `T`'s `on_add` hook. Without the plugin there is no list, and nothing happens.
pub fn enlist<T: 'static>(world: &mut DeferredWorld, run: Job) {
    let Some(mut jobs) = world.get_resource_mut::<Jobs>() else {
        return;
    };
    let kind = TypeId::of::<T>();
    if jobs.0.iter().all(|entry| entry.kind != kind) {
        jobs.0.push(Entry {
            kind,
            run,
            state: None,
        });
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

/// The plugin's system: runs the jobs, after the game's `Update` systems.
pub fn run(world: &mut World) {
    if world.resource::<Jobs>().0.is_empty() {
        return;
    }
    let delta = world.resource::<Time>().delta();
    let mut next = 0;
    // By number, and with the job's state taken out while it runs: the job has the whole
    // world, the list included.
    while let Some(entry) = world.resource_mut::<Jobs>().0.get_mut(next) {
        let (job, mut state) = (entry.run, entry.state.take());
        job(world, &mut state, delta);
        world.resource_mut::<Jobs>().0[next].state = state;
        next += 1;
    }
}
