//! Level of detail: a mesh that is swapped for a coarser one from some distance on.
//!
//! A thing far from the camera covers few pixels, and nobody sees how many triangles it
//! is made of. A [`Lod`] on an entity with a [`Mesh3d`] names up to three coarser
//! versions of its mesh and the distance at which each takes over; every frame the
//! entity's `Mesh3d::mesh` is set to the one for its distance from the camera.
//!
//! The coarser meshes can come from Blender by name: an object `Tree_LOD1` beside an
//! object `Tree` (see [`lods_from_names`] and `docs/BLENDER.md`).
use crate::jobs::{self, State};
use crate::render::FrameStats;
use crate::render3d::{Mesh3d, MeshId};
use crate::scene::{AnimationPlayer, Scenes};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_transform::components::GlobalTransform;
use core::time::Duration;

/// Swaps the mesh of the [`Mesh3d`] on the same entity by its distance from the camera.
///
/// ```ignore
/// commands.spawn((
///     Mesh3d::new(tree, Color(255, 255, 255)),
///     // From 15 m on the 60-triangle tree, from 40 m on the 12-triangle one.
///     Lod::new(tree).then(tree_coarse, 15.0).then(tree_coarsest, 40.0),
///     Transform::from_xyz(4.0, 0.0, -30.0),
/// ));
/// ```
///
/// The distance is measured from the camera of the frame before to the entity's own
/// origin. So that a thing standing right at a distance does not flicker between two
/// meshes, a switch to a coarser mesh happens a little beyond the distance and the
/// switch back a little inside it ([`Lod::hysteresis`]).
///
/// Only the mesh is swapped: colour, texture and the other settings of the `Mesh3d`
/// stay, so the coarser meshes use the same texture layout.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Lod {
    /// The meshes from the finest to the coarsest, each with the distance in metres
    /// from which it is shown (0 for the first).
    levels: [(MeshId, f32); Self::LEVELS],
    count: u8,
    /// The one showing now.
    current: u8,
    /// How far past a distance the switch happens, as a share of that distance: with
    /// 0.1 and a distance of 20 m, coarser from 22 m on and finer again inside 18 m.
    pub hysteresis: f32,
}

impl Lod {
    /// Most meshes a `Lod` holds: the finest and three coarser ones.
    pub const LEVELS: usize = 4;

    /// Starts with the finest mesh: the one shown up close.
    pub fn new(finest: MeshId) -> Self {
        Lod {
            levels: [(finest, 0.0); Self::LEVELS],
            count: 1,
            current: 0,
            hysteresis: 0.1,
        }
    }

    /// Adds the next coarser mesh, shown from `distance` metres on. Add them in the
    /// order of their distances. (Past [`Lod::LEVELS`] meshes nothing is added.)
    pub fn then(mut self, mesh: MeshId, distance: f32) -> Self {
        if (self.count as usize) < Self::LEVELS {
            self.levels[self.count as usize] = (mesh, distance);
            self.count += 1;
        }
        self
    }

    /// The meshes with their distances, finest first.
    pub fn levels(&self) -> &[(MeshId, f32)] {
        &self.levels[..self.count as usize]
    }

    /// Which of the meshes is showing: 0 is the finest.
    pub fn level(&self) -> usize {
        self.current as usize
    }

    /// Which mesh to show at `distance` metres, given the one showing now.
    fn pick(&self, distance: f32) -> usize {
        let starts = self.levels.map(|(_, from)| from);
        level_at(
            &starts[..self.count as usize],
            self.current as usize,
            distance,
            self.hysteresis,
        )
    }
}

/// Which level to show at `distance`, where level `n` starts at `starts[n]` (rising;
/// `starts[0]` is not looked at) and `current` is showing: a coarser one only from a
/// little past its start, a finer one only from a little inside the current one's.
pub(crate) fn level_at(starts: &[f32], current: usize, distance: f32, hysteresis: f32) -> usize {
    let mut level = current.min(starts.len().saturating_sub(1));
    while level + 1 < starts.len() && distance >= starts[level + 1] * (1.0 + hysteresis) {
        level += 1;
    }
    while level > 0 && distance < starts[level] * (1.0 - hysteresis) {
        level -= 1;
    }
    level
}

/// For an object named `Tree_LOD2`: the name of the object it is a coarser version of
/// and which one it is (`("Tree", 2)`). `None` for any other name.
pub(crate) fn coarser_name(name: &str) -> Option<(&str, usize)> {
    let (base, level) = name.rsplit_once("_LOD")?;
    let level: usize = level.parse().ok()?;
    (!base.is_empty() && (1..Lod::LEVELS).contains(&level)).then_some((base, level))
}

fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<Lod>(&mut world, choose);
}

/// Gives every entity with a [`Lod`] the mesh for its distance from the camera.
fn choose(world: &mut World, state: &mut State, _: Duration) {
    let Some(eye) = world
        .get_resource::<crate::View>()
        .map(|view| view.eye().translation)
    else {
        return;
    };
    let mut reduced = 0;
    jobs::each::<(&mut Lod, &mut Mesh3d, &GlobalTransform)>(
        world,
        state,
        |(mut lod, mut part, at)| {
            let distance = ps2_rt::float::sqrt((at.translation() - eye).length_squared());
            let now = lod.pick(distance);
            // (Written only when something changes: nothing downstream is woken for
            // nothing.)
            if now != lod.current as usize {
                lod.current = now as u8;
            }
            let mesh = lod.levels[now].0;
            if part.mesh != mesh {
                part.mesh = mesh;
            }
            reduced += (now > 0) as u32;
        },
    );
    if let Some(mut stats) = world.get_resource_mut::<FrameStats>() {
        stats.lod_reduced = reduced;
    }
}

/// A system for a game whose Blender files name coarser meshes (`Tree_LOD1`): add it
/// to `Update` and every scene that is spawned gets its [`Lod`]s
/// ([`Scenes::apply_lods`]), in the frame after it was spawned.
///
/// ```ignore
/// app.add_systems(Update, bevy_ps2::lods_from_names);
/// ```
pub fn lods_from_names(
    mut commands: Commands,
    scenes: Res<Scenes>,
    spawned: Query<&AnimationPlayer, Added<AnimationPlayer>>,
) {
    for player in &spawned {
        scenes.apply_lods(player, &mut commands);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_follows_the_distance() {
        let starts = [0.0, 20.0, 50.0];
        assert_eq!(level_at(&starts, 0, 5.0, 0.0), 0);
        assert_eq!(level_at(&starts, 0, 20.0, 0.0), 1);
        assert_eq!(level_at(&starts, 0, 49.0, 0.0), 1);
        assert_eq!(level_at(&starts, 0, 500.0, 0.0), 2);
        assert_eq!(level_at(&starts, 2, 1.0, 0.0), 0);
        // One mesh only, or a level that is not there: the finest.
        assert_eq!(level_at(&[0.0], 0, 99.0, 0.1), 0);
        assert_eq!(level_at(&starts, 7, 30.0, 0.0), 1);
    }

    #[test]
    fn a_switch_does_not_flicker_at_its_distance() {
        let starts = [0.0, 20.0, 50.0];
        // Going away: coarser only from 22 m on.
        assert_eq!(level_at(&starts, 0, 20.5, 0.1), 0);
        assert_eq!(level_at(&starts, 0, 21.9, 0.1), 0);
        assert_eq!(level_at(&starts, 0, 22.0, 0.1), 1);
        // Coming back: finer only inside 18 m.
        assert_eq!(level_at(&starts, 1, 20.5, 0.1), 1);
        assert_eq!(level_at(&starts, 1, 18.1, 0.1), 1);
        assert_eq!(level_at(&starts, 1, 17.9, 0.1), 0);
        // Wobbling around 20 m changes nothing, whichever is showing.
        for distance in [19.5, 20.5, 19.0, 21.0, 20.0] {
            assert_eq!(level_at(&starts, 0, distance, 0.1), 0);
            assert_eq!(level_at(&starts, 1, distance, 0.1), 1);
        }
        // A jump across two distances goes all the way at once.
        assert_eq!(level_at(&starts, 0, 80.0, 0.1), 2);
        assert_eq!(level_at(&starts, 2, 3.0, 0.1), 0);
    }

    #[test]
    fn coarser_objects_are_known_by_their_names() {
        assert_eq!(coarser_name("Tree_LOD1"), Some(("Tree", 1)));
        assert_eq!(coarser_name("Tree.001_LOD3"), Some(("Tree.001", 3)));
        assert_eq!(coarser_name("Old_LOD_Tree_LOD2"), Some(("Old_LOD_Tree", 2)));
        assert_eq!(coarser_name("Tree"), None);
        assert_eq!(coarser_name("Tree_LOD0"), None);
        assert_eq!(coarser_name("Tree_LOD4"), None);
        assert_eq!(coarser_name("Tree_LODx"), None);
        assert_eq!(coarser_name("_LOD1"), None);
        assert_eq!(coarser_name("Tree_lod1"), None);
    }
}
