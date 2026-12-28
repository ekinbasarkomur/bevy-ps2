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
//! entity is given another parent. On the console that product is worked out on the
//! vector unit VU0 ([`ps2_rt::vu0::transform_compose`]), loading the parent's place and
//! the child's `Transform` straight from the components: both are laid out in 16-byte
//! pieces (see below). On PC and web it is Bevy's own `GlobalTransform * Transform`.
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
use bevy_math::Affine3A;
use bevy_transform::TransformSystems;
use bevy_transform::components::{GlobalTransform, Transform, TransformTreeChanged};
use bevy_transform::systems::{
    StaticTransformOptimizations, mark_dirty_trees, sync_simple_transforms,
};

/// Bevy's `TransformPlugin` with the propagation system of this module.
pub(crate) struct Ps2TransformPlugin;

impl Plugin for Ps2TransformPlugin {
    #[optimize(size)]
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

// The layout of `Transform` on the console, made fixed by the `#[repr(C)]` of the patched
// `bevy_transform` (patches/bevy_transform/PATCH.md): each field starts on a 16-byte
// boundary, so vector-unit code can load each one with a single quadword load. If glam's
// `scalar-math` feature were switched on, `Quat` would lose its 16-byte alignment and this
// would stop the build. `GlobalTransform` (glam's `Affine3A`, four 16-byte-aligned
// columns) needs nothing.
#[cfg(target_arch = "mips64")]
const _: () = {
    use bevy_math::Affine3A;
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<Transform>() == 48 && align_of::<Transform>() == 16);
    assert!(offset_of!(Transform, translation) == 0);
    assert!(offset_of!(Transform, rotation) == 16);
    assert!(offset_of!(Transform, scale) == 32);
    assert!(size_of::<GlobalTransform>() == 64 && align_of::<GlobalTransform>() == 16);
    assert!(offset_of!(Affine3A, matrix3) == 0 && offset_of!(Affine3A, translation) == 48);
};

// `Transform` and `ps2_rt::vu0::TransformLayout` are both `#[repr(C)]` with the same three
// fields of the same types, so one can be read as the other. `GlobalTransform` is a struct
// whose one field is an `Affine3A` (patches/bevy_transform/src/components/global_transform.rs):
// of the same size, that field is all of it. Both hold on every platform; these check it.
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    use ps2_rt::vu0::TransformLayout;
    assert!(size_of::<Transform>() == size_of::<TransformLayout>());
    assert!(align_of::<Transform>() == align_of::<TransformLayout>());
    assert!(offset_of!(Transform, translation) == offset_of!(TransformLayout, translation));
    assert!(offset_of!(Transform, rotation) == offset_of!(TransformLayout, rotation));
    assert!(offset_of!(Transform, scale) == offset_of!(TransformLayout, scale));
    assert!(size_of::<GlobalTransform>() == size_of::<Affine3A>());
    assert!(align_of::<GlobalTransform>() == align_of::<Affine3A>());
};

/// `parent * child`, Bevy's `GlobalTransform * Transform`: on VU0 on the console, loading
/// both straight from the components; on PC and web glam's maths, as Bevy does it.
#[inline]
fn compose(parent: &GlobalTransform, child: &Transform) -> GlobalTransform {
    // SAFETY: the layouts are the same (checked above at compile time).
    unsafe {
        let parent = &*core::ptr::from_ref(parent).cast::<Affine3A>();
        let child = &*core::ptr::from_ref(child).cast::<ps2_rt::vu0::TransformLayout>();
        core::mem::transmute::<Affine3A, GlobalTransform>(ps2_rt::vu0::transform_compose(
            parent, child,
        ))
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
            let now = compose(&parent_place, transform);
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
