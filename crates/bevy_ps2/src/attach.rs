//! Attaching an entity to a bone: a sword in a hand, a hat on a head.
//!
//! Every bone of a character from Blender is an entity with a `Transform`, moved by
//! the animations, and Bevy already has the way to make one thing follow another: make
//! it a child. A [`BoneAttachment`] does that by name. It finds the bone's entity in
//! the scene spawned under some root and makes its own entity a child of it; from then
//! on the entity's `Transform` is its place relative to the bone, and it is carried
//! along when transforms are passed down, after the animations have placed the bones.
use crate::jobs::{self, State};
use crate::scene::{AnimationPlayer, Scenes};
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;

/// Makes the entity follow a bone (or any other object) of a spawned scene.
///
/// ```ignore
/// commands.spawn((
///     Mesh3d::new(sword, Color(200, 200, 210)),
///     // `hero` is the entity the character was spawned under.
///     BoneAttachment::new(hero, "Hand.R"),
///     // Where the sword is in the hand: relative to the bone.
///     Transform::from_xyz(0.0, 0.1, 0.0),
/// ));
/// ```
///
/// The entity becomes a child of the bone's entity the first time the bone can be
/// found: once the scene has been spawned under `root`. In Blender a bone's own y axis
/// runs along the bone, from its head to its tail, and that is how the `Transform`
/// here is read.
#[derive(Component, Clone, Debug)]
#[component(on_add = enlist)]
#[require(Transform)]
pub struct BoneAttachment {
    /// The entity the scene was spawned under: the one with its [`AnimationPlayer`].
    pub root: Entity,
    /// The bone's (or object's) name in Blender.
    pub bone: Cow<'static, str>,
    /// Read the entity's `Transform` in metres whatever the bone's own scale: without
    /// this, an armature scaled in Blender scales what hangs on it too.
    pub in_metres: bool,
    state: Attached,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attached {
    Waiting,
    To(Entity),
    /// The scene is there and has no object by that name.
    NotFound,
}

impl BoneAttachment {
    /// Follows the object called `bone` of the scene spawned under `root`.
    pub fn new(root: Entity, bone: impl Into<Cow<'static, str>>) -> Self {
        BoneAttachment {
            root,
            bone: bone.into(),
            in_metres: false,
            state: Attached::Waiting,
        }
    }

    /// The same with [`BoneAttachment::in_metres`] set.
    pub fn in_metres(mut self) -> Self {
        self.in_metres = true;
        self
    }

    /// The bone's entity, once it has been found.
    pub fn bone_entity(&self) -> Option<Entity> {
        match self.state {
            Attached::To(bone) => Some(bone),
            _ => None,
        }
    }
}

/// The place relative to a bone that puts a thing where `wanted` says in metres: the
/// bone's scale is taken out of the position and the size. (`bone` is where the bone
/// is in the world.)
pub(crate) fn in_metres(wanted: Transform, bone: &GlobalTransform) -> Transform {
    let axes = bone.affine().matrix3;
    let length = |axis: bevy_math::Vec3A| ps2_rt::float::sqrt(axis.length_squared()).max(1e-6);
    let scale = Vec3::new(
        length(axes.x_axis),
        length(axes.y_axis),
        length(axes.z_axis),
    );
    Transform {
        translation: wanted.translation / scale,
        rotation: wanted.rotation,
        scale: wanted.scale / scale,
    }
}

fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<BoneAttachment>(&mut world, attach);
}

/// What the job keeps: its query, and the list of attachments to make this frame
/// (kept to reuse its memory).
struct Kept {
    query: QueryState<(Entity, &'static BoneAttachment)>,
    found: Vec<(Entity, Option<Entity>)>,
}

/// Finds the bones of the attachments that are still waiting for theirs.
fn attach(world: &mut World, state: &mut State, _: Duration) {
    let state = state.get_or_insert_with(|| {
        Box::new(Kept {
            query: world.query(),
            found: Vec::new(),
        })
    });
    let Some(Kept { query, found }) = state.downcast_mut::<Kept>() else {
        return;
    };
    found.clear();
    for (entity, attachment) in query.iter(world) {
        if attachment.state != Attached::Waiting {
            continue;
        }
        // Not spawned yet: look again next frame.
        let Some(player) = world.get::<AnimationPlayer>(attachment.root) else {
            continue;
        };
        let bone = world
            .get_resource::<Scenes>()
            .and_then(|scenes| scenes.entity_named(player, &attachment.bone));
        found.push((entity, bone));
    }
    for (entity, bone) in found.drain(..) {
        let Some(bone) = bone else {
            if let Some(mut attachment) = world.get_mut::<BoneAttachment>(entity) {
                ps2_rt::println!("BoneAttachment: no object called {:?}", attachment.bone);
                attachment.state = Attached::NotFound;
            }
            continue;
        };
        let place = world.get::<GlobalTransform>(bone).copied();
        let Ok(mut entity) = world.get_entity_mut(entity) else {
            continue;
        };
        let metres = entity
            .get_mut::<BoneAttachment>()
            .is_some_and(|mut attachment| {
                attachment.state = Attached::To(bone);
                attachment.in_metres
            });
        if let (true, Some(place), Some(mut own)) = (metres, place, entity.get_mut::<Transform>()) {
            *own = in_metres(*own, &place);
        }
        entity.insert(ChildOf(bone));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::Quat;

    #[test]
    fn a_thing_in_a_scaled_hand_keeps_its_size_and_distance() {
        // A hand at (1, 2, 3), turned a quarter turn about z, on an armature scaled
        // to a hundredth (as some exports are).
        let turn = Quat::from_rotation_z(core::f32::consts::FRAC_PI_2);
        let hand = GlobalTransform::from(
            Transform::from_xyz(1.0, 2.0, 3.0)
                .with_rotation(turn)
                .with_scale(Vec3::splat(0.01)),
        );
        // Wanted: 0.5 m along the bone, twice its modelled size.
        let wanted = Transform::from_xyz(0.0, 0.5, 0.0).with_scale(Vec3::splat(2.0));
        let world = (hand * in_metres(wanted, &hand)).compute_transform();
        // The bone's y axis points along the world's −x after the turn.
        let at = Vec3::new(1.0, 2.0, 3.0) + turn * Vec3::new(0.0, 0.5, 0.0);
        assert!((world.translation - at).length() < 1e-4, "{world:?}");
        assert!((world.translation - Vec3::new(0.5, 2.0, 3.0)).length() < 1e-4);
        assert!(
            (world.scale - Vec3::splat(2.0)).length() < 1e-3,
            "{world:?}"
        );
        assert!(world.rotation.angle_between(turn) < 1e-3);
    }

    #[test]
    fn an_unscaled_bone_changes_nothing() {
        let hand = GlobalTransform::from(Transform::from_xyz(4.0, 0.0, 0.0));
        let wanted = Transform::from_xyz(0.0, 0.2, 0.1).with_scale(Vec3::splat(1.5));
        let place = in_metres(wanted, &hand);
        assert!((place.translation - wanted.translation).length() < 1e-6);
        assert!((place.scale - wanted.scale).length() < 1e-6);
        // As a child it ends up at the bone's place plus its own.
        let world = (hand * place).translation();
        assert!((world - Vec3::new(4.0, 0.2, 0.1)).length() < 1e-5);
    }
}
