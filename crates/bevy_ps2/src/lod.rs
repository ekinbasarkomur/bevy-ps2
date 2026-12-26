//! Level of detail: a mesh that is swapped for a coarser one from some distance on.
//!
//! A thing far from the camera covers few pixels, and nobody sees how many triangles it
//! is made of. A [`Lod`] on an entity with a [`Mesh3d`] names any number of coarser
//! versions of its mesh and the distance at which each takes over, and if asked a
//! distance beyond which it is not drawn at all; every frame the entity's
//! `Mesh3d::mesh` is set to the one for its distance from the camera.
//!
//! These versions are all in memory together. For props in a streamed world, whose
//! versions are files of their own loaded only near the distance they are drawn at,
//! see [`crate::Tiles`].
//!
//! The coarser meshes can come from Blender by name: an object `Tree_LOD1` beside an
//! object `Tree` (see [`lods_from_names`] and `docs/BLENDER.md`).
use crate::jobs::{self, State};
use crate::render::{FrameStats, TextureId};
use crate::render3d::{Mesh3d, MeshId};
use crate::scene::{AnimationPlayer, Scenes};
use alloc::vec::Vec;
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
/// Only the mesh is swapped, unless [`Lod::textures`] gives each mesh its own texture
/// (a coarser version with a smaller one, as the asset converter's automatic versions
/// have): colour and the other settings of the `Mesh3d` stay.
#[derive(Component, Clone, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Lod {
    /// The meshes from the finest to the coarsest, each with the distance in metres
    /// from which it is shown (0 for the first).
    levels: Vec<(MeshId, f32)>,
    /// Beyond this distance nothing is drawn, if set.
    hide: Option<f32>,
    /// The one showing now (`levels.len()`: none, hidden).
    current: usize,
    /// Each mesh's own texture, finest first, if [`Lod::textures`] set them (empty:
    /// the `Mesh3d`'s texture stays).
    textures: Vec<Option<TextureId>>,
    /// How far past a distance the switch happens, as a share of that distance: with
    /// 0.1 and a distance of 20 m, coarser from 22 m on and finer again inside 18 m.
    pub hysteresis: f32,
}

impl Lod {
    /// How many meshes a `Lod` held before version 0.13 (the finest and three coarser
    /// ones). There is no limit now; kept for code that names it, and the versions
    /// Blender names `_LOD1` to `_LOD3` get the default distances 20, 40 and 60 m (and
    /// 20 m more for each one after).
    pub const LEVELS: usize = 4;

    /// Starts with the finest mesh: the one shown up close.
    pub fn new(finest: MeshId) -> Self {
        Lod {
            levels: alloc::vec![(finest, 0.0)],
            hide: None,
            current: 0,
            textures: Vec::new(),
            hysteresis: 0.1,
        }
    }

    /// Adds the next coarser mesh, shown from `distance` metres on. Add them in the
    /// order of their distances; there may be as many as the artist made.
    pub fn then(mut self, mesh: MeshId, distance: f32) -> Self {
        self.levels.push((mesh, distance));
        self
    }

    /// Beyond `distance` metres the entity is not drawn at all (with the same margin as
    /// a switch, [`Lod::hysteresis`]).
    pub fn hide_beyond(mut self, distance: f32) -> Self {
        self.hide = Some(distance);
        self
    }

    /// Gives each mesh its own texture, finest first, one for every mesh (`None`: no
    /// texture): the texture is swapped with the mesh. A list of another length is
    /// ignored. Call it after the last [`Lod::then`].
    pub fn textures(mut self, textures: &[Option<TextureId>]) -> Self {
        if textures.len() == self.levels.len() {
            self.textures = textures.to_vec();
        }
        self
    }

    /// The distance beyond which nothing is drawn, if one is set.
    pub fn hidden_beyond(&self) -> Option<f32> {
        self.hide
    }

    /// The meshes with their distances, finest first.
    pub fn levels(&self) -> &[(MeshId, f32)] {
        &self.levels
    }

    /// Which of the meshes is showing: 0 is the finest; [`Lod::levels`]`().len()` when
    /// none is (beyond [`Lod::hide_beyond`]).
    pub fn level(&self) -> usize {
        self.current
    }

    /// Which mesh to show at `distance` metres, given the one showing now (one past the
    /// last: none).
    fn pick(&self, distance: f32) -> usize {
        let count = self.levels.len();
        if let Some(hide) = self.hide {
            let hidden = self.current >= count;
            let margin = if hidden {
                1.0 - self.hysteresis
            } else {
                1.0 + self.hysteresis
            };
            if distance >= hide * margin {
                return count;
            }
        }
        let mut starts = [0.0f32; 16];
        if count <= starts.len() {
            for (start, (_, from)) in starts.iter_mut().zip(&self.levels) {
                *start = *from;
            }
            return level_at(&starts[..count], self.current, distance, self.hysteresis);
        }
        let starts: Vec<f32> = self.levels.iter().map(|(_, from)| *from).collect();
        level_at(&starts, self.current, distance, self.hysteresis)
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

/// The most coarser versions read from Blender names (`_LOD1` to `_LOD31`); a
/// [`Lod`] made in code has no limit.
pub(crate) const MOST_VERSIONS: usize = 31;

/// For an object named `Tree_LOD2`: the name of the object it is a coarser version of
/// and which one it is (`("Tree", 2)`). `None` for any other name.
pub(crate) fn coarser_name(name: &str) -> Option<(&str, usize)> {
    let (base, level) = name.rsplit_once("_LOD")?;
    let level: usize = level.parse().ok()?;
    (!base.is_empty() && level >= 1).then_some((base, level))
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
            if now != lod.current {
                lod.current = now;
            }
            // Beyond the last distance: a mesh that is never there, which is not drawn.
            let mesh = lod.levels.get(now).map_or(MeshId::NONE, |level| level.0);
            if part.mesh != mesh {
                part.mesh = mesh;
            }
            if let Some(&texture) = lod.textures.get(now)
                && part.texture != texture
            {
                part.texture = texture;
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
    fn any_number_of_meshes_and_none_beyond_the_last_distance() {
        let mesh = |n| crate::render3d::MeshId::for_test(n);
        let mut lod = Lod::new(mesh(0));
        for n in 1..7 {
            lod = lod.then(mesh(n), 10.0 * n as f32);
        }
        let lod = lod.hide_beyond(100.0);
        assert_eq!(lod.levels().len(), 7);
        assert_eq!(lod.pick(65.0), 5);
        // Hidden only a margin past 100 m, and shown again only a margin inside it.
        assert_eq!(lod.pick(105.0), 6);
        assert_eq!(lod.pick(111.0), 7);
        let mut hidden = lod.clone();
        hidden.current = 7;
        assert_eq!(hidden.pick(95.0), 7);
        assert_eq!(hidden.pick(89.0), 6);
    }

    #[test]
    fn each_version_may_bring_its_own_texture() {
        let mesh = |n| crate::render3d::MeshId::for_test(n);
        let lod = Lod::new(mesh(0)).then(mesh(1), 10.0).then(mesh(2), 20.0);
        let three = [Some(TextureId(4)), Some(TextureId(7)), None];
        assert!(lod.clone().textures(&three[..2]).textures.is_empty());
        let lod = lod.textures(&three);
        assert_eq!(lod.textures, three);
    }

    #[test]
    fn coarser_objects_are_known_by_their_names() {
        assert_eq!(coarser_name("Tree_LOD1"), Some(("Tree", 1)));
        assert_eq!(coarser_name("Tree.001_LOD3"), Some(("Tree.001", 3)));
        assert_eq!(coarser_name("Old_LOD_Tree_LOD2"), Some(("Old_LOD_Tree", 2)));
        assert_eq!(coarser_name("Tree"), None);
        assert_eq!(coarser_name("Tree_LOD0"), None);
        assert_eq!(coarser_name("Tree_LOD4"), Some(("Tree", 4)));
        assert_eq!(coarser_name("Tree_LOD12"), Some(("Tree", 12)));
        assert_eq!(coarser_name("Tree_LODx"), None);
        assert_eq!(coarser_name("_LOD1"), None);
        assert_eq!(coarser_name("Tree_lod1"), None);
    }
}
