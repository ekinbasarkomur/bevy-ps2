//! Many copies of one mesh from one entity: grass, crates, a fence's posts.
//!
//! A thousand entities with the same [`Mesh3d`] already share the mesh's triangles: the
//! vector unit reads them from where they lie, and each copy costs only its own
//! settings (a matrix, a colour). What the copies cost beyond that is being entities:
//! each has a `Transform` and a `GlobalTransform` that Bevy keeps in step, a place in
//! the tables Bevy looks through, and a row in every query that asks for meshes.
//!
//! An [`Instances`] is one entity that holds the places of all its copies. Their places
//! in the world are worked out when they change, not every frame, and each frame the
//! renderer is handed the finished list. Every copy is still checked against the view
//! on its own and skipped when it is out of sight.
use crate::jobs::{self, State};
use crate::render3d::Mesh3d;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;

/// Draws one mesh at many places.
///
/// ```ignore
/// let mut field = Instances::new(Mesh3d::new(crate_mesh, Color(255, 255, 255)), 500);
/// for n in 0..500 {
///     field.push(Transform::from_xyz((n % 25) as f32 * 2.0, 0.0, (n / 25) as f32 * -2.0));
/// }
/// commands.spawn(field);
/// ```
///
/// The places are relative to the entity: moving, turning or scaling the entity moves
/// all of them. The room for the copies is taken once, when the `Instances` is made,
/// and never grows.
#[derive(Component)]
#[component(on_add = enlist)]
#[require(Transform)]
pub struct Instances {
    /// What every copy looks like: mesh, colour, texture and the rest. May be changed
    /// at any time.
    pub mesh: Mesh3d,
    places: Vec<Transform>,
    /// Each copy's place in the world, as last worked out, and what from.
    world: Vec<GlobalTransform>,
    parent: GlobalTransform,
    stale: bool,
}

impl Instances {
    /// Room for `capacity` copies of `mesh`, none of them placed yet.
    pub fn new(mesh: Mesh3d, capacity: usize) -> Self {
        Instances {
            mesh,
            places: Vec::with_capacity(capacity),
            world: Vec::with_capacity(capacity),
            parent: GlobalTransform::IDENTITY,
            stale: true,
        }
    }

    /// A copy at each of `places`, and room for no more.
    pub fn at(mesh: Mesh3d, places: &[Transform]) -> Self {
        let mut instances = Instances::new(mesh, places.len());
        instances.places.extend_from_slice(places);
        instances
    }

    /// Adds a copy. Returns its number, or `None` when there is no room left.
    pub fn push(&mut self, place: Transform) -> Option<usize> {
        if self.places.len() == self.places.capacity() {
            return None;
        }
        self.places.push(place);
        self.stale = true;
        Some(self.places.len() - 1)
    }

    /// Moves copy number `index`. Nothing happens if there is no such copy.
    pub fn set(&mut self, index: usize, place: Transform) {
        if let Some(known) = self.places.get_mut(index) {
            *known = place;
            self.stale = true;
        }
    }

    /// Takes copy number `index` away; the last copy gets its number.
    pub fn swap_remove(&mut self, index: usize) {
        if index < self.places.len() {
            self.places.swap_remove(index);
            self.stale = true;
        }
    }

    /// Takes every copy away.
    pub fn clear(&mut self) {
        self.places.clear();
        self.stale = true;
    }

    /// Where the copies are, relative to the entity.
    pub fn places(&self) -> &[Transform] {
        &self.places
    }

    /// How many copies there are, and how many there is room for.
    pub fn len(&self) -> usize {
        self.places.len()
    }

    /// True when there are no copies.
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    /// How many copies there is room for.
    pub fn capacity(&self) -> usize {
        self.places.capacity()
    }

    /// Works the copies' places in the world out again if they or the entity moved.
    fn settle(&mut self, parent: &GlobalTransform) {
        if !self.stale && self.parent == *parent {
            return;
        }
        (self.stale, self.parent) = (false, *parent);
        self.world.clear();
        // (Room for as many as there are places was taken when this was made.)
        self.world
            .extend(self.places.iter().map(|place| *parent * *place));
    }
}

fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<Instances>(&mut world, collect);
}

/// Hands the renderer every copy of every [`Instances`] for this frame.
fn collect(world: &mut World, state: &mut State, _: Duration) {
    // The renderer's list is taken out while the entities are gone through.
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    let mut objects = core::mem::take(&mut extra.objects);
    objects.clear();
    jobs::each::<(Entity, &mut Instances, &GlobalTransform)>(
        world,
        state,
        |(entity, mut instances, at)| {
            // (Looked at without marking it changed; written only when something moved.)
            let known = instances.bypass_change_detection();
            known.settle(at);
            let mesh = known.mesh;
            // Grows until it has held the most copies there have been at once.
            objects.extend(known.world.iter().map(|place| (mesh, *place, entity)));
        },
    );
    if let Some(extra) = crate::render::extra(world) {
        extra.objects = objects;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;
    use bevy_math::Vec3;

    fn some_mesh() -> Mesh3d {
        let mut meshes = crate::Meshes::default();
        Mesh3d::new(meshes.add(crate::Mesh::cube(1.0)), Color(255, 255, 255))
    }

    #[test]
    fn copies_fill_the_room_and_no_more() {
        let mut field = Instances::new(some_mesh(), 2);
        assert_eq!(field.push(Transform::from_xyz(1.0, 0.0, 0.0)), Some(0));
        assert_eq!(field.push(Transform::from_xyz(2.0, 0.0, 0.0)), Some(1));
        assert_eq!(field.push(Transform::from_xyz(3.0, 0.0, 0.0)), None);
        assert_eq!((field.len(), field.capacity()), (2, 2));
        field.swap_remove(0);
        assert_eq!(field.places()[0].translation.x, 2.0);
        assert_eq!(field.push(Transform::IDENTITY), Some(1));
    }

    #[test]
    fn copies_follow_their_entity() {
        let places = [
            Transform::from_xyz(1.0, 0.0, 0.0),
            Transform::from_xyz(0.0, 0.0, -2.0),
        ];
        let mut field = Instances::at(some_mesh(), &places);
        // The entity at (10, 0, 0), turned a quarter turn about y and twice the size.
        let parent = GlobalTransform::from(
            Transform::from_xyz(10.0, 0.0, 0.0)
                .with_rotation(bevy_math::Quat::from_rotation_y(
                    core::f32::consts::FRAC_PI_2,
                ))
                .with_scale(Vec3::splat(2.0)),
        );
        field.settle(&parent);
        let near = |n: usize, wanted: Vec3| (at_of(&field, n) - wanted).length() < 1e-4;
        assert!(
            near(0, Vec3::new(10.0, 0.0, -2.0)),
            "{:?}",
            at_of(&field, 0)
        );
        assert!(near(1, Vec3::new(6.0, 0.0, 0.0)), "{:?}", at_of(&field, 1));
        // Nothing moved: nothing is worked out again.
        let before = field.world.as_ptr();
        field.settle(&parent);
        assert!(!field.stale && field.world.as_ptr() == before && field.world.len() == 2);
        // A copy moved: it is.
        field.set(1, Transform::from_xyz(0.0, 5.0, 0.0));
        field.settle(&parent);
        assert!((at_of(&field, 1) - Vec3::new(10.0, 10.0, 0.0)).length() < 1e-4);
    }

    fn at_of(field: &Instances, n: usize) -> Vec3 {
        field.world[n].translation()
    }
}
