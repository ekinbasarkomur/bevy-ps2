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
//! skipping put back: going up from everything that changed marks the trees to walk
//! (as Bevy's `mark_dirty_trees` does, with a list of what it marked), and within them
//! only the branches with a change in them are looked at. The rest is not even asked:
//! a character under a level of 250 objects costs its own bones.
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
use bevy_transform::systems::{StaticTransformOptimizations, sync_simple_transforms};

/// Bevy's `TransformPlugin` with the propagation system of this module.
pub(crate) struct Ps2TransformPlugin;

impl Plugin for Ps2TransformPlugin {
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        let systems = || {
            (propagate, sync_simple_transforms)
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

/// The matrix in a `GlobalTransform`, where it is (its own `affine()` hands out a copy).
#[inline]
pub(crate) fn affine_of(place: &GlobalTransform) -> &Affine3A {
    // SAFETY: that matrix is all there is in one (checked above at compile time).
    unsafe { &*core::ptr::from_ref(place).cast::<Affine3A>() }
}

/// What is known of an entity in a tree: where it is relative to its parent, whether
/// something changed in it or below, what is under it and what it is under.
type Node<'a> = (
    &'a Transform,
    &'a mut TransformTreeChanged,
    Option<&'a Children>,
    Option<&'a ChildOf>,
);

/// Everything whose own `Transform` or parent changed, or that is new.
type Touched = Or<(Changed<Transform>, Changed<ChildOf>, Added<GlobalTransform>)>;

/// What changed in this frame, and all that is above it.
#[derive(Default)]
struct Marked {
    /// The entities without a parent.
    roots: Vec<Entity>,
    /// (parent, entity) of the others, in the order of the parents.
    under: Vec<(Entity, Entity)>,
}

impl Marked {
    /// The marked entities right under `parent`.
    fn children(&self, parent: Entity) -> impl Iterator<Item = Entity> {
        let from = self.under.partition_point(|(other, _)| *other < parent);
        self.under[from..]
            .iter()
            .take_while(move |(other, _)| *other == parent)
            .map(|(_, child)| *child)
    }
}

/// Updates the `GlobalTransform` of every entity in a tree in which something changed.
///
/// First it goes up from every changed entity and marks all that is above it, as Bevy's
/// `mark_dirty_trees` does, and writes down what it marked; then it goes down again
/// through that. A level is one object with hundreds of children, and a knight under it
/// that takes a step must not cost a look at each of them. (One system and not two: each
/// is several kilobytes in every game.)
#[optimize(speed)]
fn propagate(
    // (One at a time: the first asks when the places were added that the second writes.)
    mut touched_and_places: ParamSet<(Query<Entity, Touched>, Query<&mut GlobalTransform>)>,
    mut orphaned: RemovedComponents<ChildOf>,
    mut nodes: Query<Node>,
    mut marked: Local<Marked>,
    // Branches still to visit: (entity, its parent's place).
    mut pending: Local<Vec<(Entity, GlobalTransform)>>,
) {
    let marked = &mut *marked;
    marked.roots.clear();
    marked.under.clear();
    for entity in touched_and_places.p0().iter().chain(orphaned.read()) {
        let mut next = entity;
        while let Ok((_, mut tree, _, parent)) = nodes.get_mut(next) {
            // Marked before in this run, and so is everything above it. (A new one always
            // looks marked: go on.)
            let new = tree.is_added();
            if tree.is_changed() && !new {
                break;
            }
            tree.set_changed();
            let Some(parent) = parent.map(ChildOf::parent) else {
                marked.roots.push(next);
                break;
            };
            // (A new one is touched itself, and is listed when its turn comes: not once
            // more for everything under it.)
            if !new || next == entity {
                marked.under.push((parent, next));
            }
            next = parent;
        }
    }
    crate::jobs::in_entity_order(&mut marked.roots, |root| *root);
    marked.roots.dedup();
    crate::jobs::in_entity_order(&mut marked.under, |pair| *pair);
    marked.under.dedup();

    let mut places = touched_and_places.p1();
    for &root in &marked.roots {
        // (One with nothing under it is for `sync_simple_transforms`.)
        let Ok((transform, _, Some(_), None)) = nodes.get(root) else {
            continue;
        };
        pending.clear();
        let mut next = Some((root, GlobalTransform::from(*transform)));
        while let Some((entity, now)) = next {
            if let Ok((_, _, children, _)) = nodes.get(entity)
                && let Ok(mut place) = places.get_mut(entity)
            {
                // All children of what moved; of what stayed, those with a change in them
                // or below. Any other branch is left alone.
                if *place != now {
                    *place = now;
                    if let Some(children) = children {
                        pending.extend(children.iter().map(|child| (child, now)));
                    }
                } else {
                    pending.extend(marked.children(entity).map(|child| (child, now)));
                }
            }
            next = None;
            while let Some((entity, parent_place)) = pending.pop() {
                if let Ok((transform, ..)) = nodes.get(entity) {
                    next = Some((entity, compose(&parent_place, transform)));
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use bevy_math::{Quat, Vec3};

    /// Where every entity must be, worked out from the roots down with nothing left out.
    fn expected(world: &World, entity: Entity) -> GlobalTransform {
        let own = *world.get::<Transform>(entity).unwrap();
        match world.get::<ChildOf>(entity) {
            Some(parent) => expected(world, parent.parent()) * own,
            None => GlobalTransform::from(own),
        }
    }

    /// A few hundred frames of a small world in which things move, are touched without
    /// moving, change parents, come and go: every place is right after every frame.
    #[test]
    fn places_follow_whatever_changes() {
        let mut rng = Rng::new(3);
        let mut app = App::new();
        app.add_plugins(Ps2TransformPlugin);
        let mut all: Vec<Entity> = Vec::new();
        let place = |rng: &mut Rng| {
            Transform::from_xyz(rng.range(-9.0, 9.0), rng.range(-9.0, 9.0), 1.0)
                .with_rotation(Quat::from_rotation_y(rng.range(-3.0, 3.0)))
                .with_scale(Vec3::splat(rng.range(0.5, 2.0)))
        };
        for frame in 0..400 {
            let world = app.world_mut();
            for _ in 0..rng.below(6) {
                let at = if rng.below(3) == 0 {
                    Transform::IDENTITY
                } else {
                    place(&mut rng)
                };
                let new = world.spawn(at).id();
                if let Some(&parent) = all.get(rng.below(all.len() as u32 + 1) as usize) {
                    world.entity_mut(new).insert(ChildOf(parent));
                }
                all.push(new);
            }
            for _ in 0..rng.below(5) {
                let Some(&one) = all.get(rng.below(all.len() as u32 + 1) as usize) else {
                    continue;
                };
                match rng.below(6) {
                    0 => {
                        world.entity_mut(one).remove::<ChildOf>();
                    }
                    1 => {
                        // Under another, unless that hangs from it.
                        let other = all[rng.below(all.len() as u32) as usize];
                        let mut above = Some(other);
                        while let Some(this) = above.filter(|this| *this != one) {
                            above = world.get::<ChildOf>(this).map(ChildOf::parent);
                        }
                        if above.is_none() {
                            world.entity_mut(one).insert(ChildOf(other));
                        }
                    }
                    2 if frame % 7 == 0 => {
                        world.despawn(one);
                        all.retain(|&entity| world.get_entity(entity).is_ok());
                    }
                    // Marked as changed, and not moved.
                    3 => world.get_mut::<Transform>(one).unwrap().set_changed(),
                    _ => *world.get_mut::<Transform>(one).unwrap() = place(&mut rng),
                }
            }
            app.update();
            let world = app.world();
            for &entity in &all {
                assert_eq!(
                    *world.get::<GlobalTransform>(entity).unwrap(),
                    expected(world, entity),
                    "frame {frame}, {entity}"
                );
            }
        }
        assert!(all.len() > 100, "{}", all.len());
    }

    /// What stays where it is costs nothing: a change under one child of a level does not
    /// have its other children looked at. (Their places are made wrong by hand here: one
    /// that is looked at is put right.)
    #[test]
    fn only_the_changed_branch_is_visited() {
        let mut app = App::new();
        app.add_plugins(Ps2TransformPlugin);
        let level = app.world_mut().spawn(Transform::IDENTITY).id();
        let under = |app: &mut App, parent| {
            app.world_mut()
                .spawn((Transform::IDENTITY, ChildOf(parent)))
                .id()
        };
        let children: Vec<Entity> = (0..50).map(|_| under(&mut app, level)).collect();
        let hand = under(&mut app, children[20]);
        app.update();
        app.update();
        let wrong = GlobalTransform::from_xyz(7.0, 7.0, 7.0);
        for &child in &children {
            *app.world_mut().get_mut::<GlobalTransform>(child).unwrap() = wrong;
        }
        app.world_mut()
            .get_mut::<Transform>(hand)
            .unwrap()
            .translation
            .x = 1.0;
        app.update();
        let place = |entity| *app.world().get::<GlobalTransform>(entity).unwrap();
        for (number, &child) in children.iter().enumerate() {
            let visited = number == 20;
            assert_eq!(place(child) != wrong, visited, "{number}");
        }
        assert_eq!(place(hand), GlobalTransform::from_xyz(1.0, 0.0, 0.0));
    }
}
