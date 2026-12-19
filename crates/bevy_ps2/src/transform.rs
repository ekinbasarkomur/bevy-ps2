//! Passing transforms down to children, skipping what did not move.
//!
//! Every entity has a `Transform` (where it is relative to its parent) and a
//! `GlobalTransform` (where that puts it in the world), and the second must follow the
//! first: when a parent moves, all its children's world places change.
//!
//! Bevy's own system for this comes in two forms. The one for several CPU cores skips
//! trees in which nothing moved; the one for a single core, which is what a PS2 gets,
//! walks every tree every frame. A level of three hundred objects that never move cost
//! about a millisecond a frame that way. This module is the single-core system with the
//! skipping put back: Bevy already marks which trees changed ([`TransformTreeChanged`],
//! kept up to date by its `mark_dirty_trees` system), so only those are walked, and
//! within them only the branches that changed.
//!
//! The results are the same as Bevy's: a child's `GlobalTransform` is its parent's times
//! its own `Transform`, updated whenever either changes, for new entities, and when an
//! entity is given another parent.
//!
//! One part of Bevy's plugin is left out: `ValidateParentHasComponentPlugin`, which
//! watches every `GlobalTransform` insert and warns (Bevy's warning B0004) when a child's
//! parent has no `GlobalTransform`. It reports through the `log` crate, and this engine
//! installs no logger on any target, so the warning was never shown; the observer, the
//! message and the system in `Last` only cost size and time.
use alloc::vec::Vec;
use bevy_app::{App, Plugin, PostStartup, PostUpdate};
use bevy_ecs::hierarchy::{ChildOf, Children};
use bevy_ecs::prelude::*;
use bevy_transform::TransformSystems;
use bevy_transform::components::{GlobalTransform, Transform, TransformTreeChanged};
use bevy_transform::systems::{
    StaticTransformOptimizations, mark_dirty_trees, sync_simple_transforms,
};

/// Bevy's `TransformPlugin` with the propagation system of this module.
pub(crate) struct Ps2TransformPlugin;

impl Plugin for Ps2TransformPlugin {
    fn build(&self, app: &mut App) {
        let systems = || {
            (mark_dirty_trees, propagate, sync_simple_transforms)
                .chain()
                .in_set(TransformSystems::Propagate)
        };
        app.init_resource::<StaticTransformOptimizations>()
            // Once after start-up too, so that the first frame is already right.
            .add_systems(PostStartup, systems())
            .add_systems(PostUpdate, systems());
    }
}

type Node<'a> = (
    &'a Transform,
    Ref<'a, TransformTreeChanged>,
    Option<&'a Children>,
);

/// Updates the `GlobalTransform` of every entity in a tree in which something changed.
#[optimize(speed)]
fn propagate(
    roots: Query<(Entity, Node), (Without<ChildOf>, With<Children>)>,
    nodes: Query<Node, With<ChildOf>>,
    mut places: Query<&mut GlobalTransform>,
    // Branches still to visit: (entity, its parent's place, whether that place changed).
    mut pending: Local<Vec<(Entity, GlobalTransform, bool)>>,
) {
    for (root, (transform, tree, children)) in &roots {
        // Nothing in this tree changed since the last run: its places still hold.
        if !tree.is_changed() {
            continue;
        }
        let Ok(mut place) = places.get_mut(root) else {
            continue;
        };
        let now = GlobalTransform::from(*transform);
        let moved = *place != now;
        if moved {
            *place = now;
        }
        pending.clear();
        if let Some(children) = children {
            pending.extend(children.iter().map(|child| (child, now, moved)));
        }
        while let Some((entity, parent_place, parent_moved)) = pending.pop() {
            let Ok((transform, tree, children)) = nodes.get(entity) else {
                continue;
            };
            // Neither this branch nor anything above it changed: leave it alone.
            if !parent_moved && !tree.is_changed() {
                continue;
            }
            let Ok(mut place) = places.get_mut(entity) else {
                continue;
            };
            let now = parent_place * *transform;
            let moved = *place != now;
            if moved {
                *place = now;
            }
            if let Some(children) = children {
                pending.extend(children.iter().map(|child| (child, now, moved)));
            }
        }
    }
}
