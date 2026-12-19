//! Meshes bent by an armature (bones), as characters from Blender are.
//!
//! Every corner of such a mesh hangs on one or two bones, each with a share of the pull.
//! When the bones move (an [`AnimationPlayer`](crate::AnimationPlayer) moves them like
//! any other objects), every corner is carried along: its place is worked out from where
//! its bones are now compared with where they were when the mesh was made (its rest pose).
//!
//! That is done once per frame on the main CPU (on the console with the help of its vector
//! unit VU0, [`ps2_rt::vu0::skin_point_normal`]), for each position of the mesh (not for
//! each triangle corner: a position is shared by the triangles around it), into a copy of
//! the mesh's triangles that belongs to the entity (two characters sharing a mesh bend
//! separately). The copy is laid out for the vector unit VU1, which then transforms, lights
//! and draws it like any other mesh. A bent mesh is always shaded smoothly.
//!
//! Nothing here is set up by hand: [`Scenes::spawn`](crate::Scenes::spawn) gives a
//! [`Skin`] to every mesh that has an armature in Blender.
use crate::render3d::{Mesh3d, MeshId, Meshes};
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Mat4, Vec3};
use bevy_platform::sync::Arc;
use bevy_transform::components::GlobalTransform;

/// A position as the mesh was made: where it is, which way its surface faces, the two
/// bones it hangs on and the first one's share of the pull (out of 255).
pub(crate) type RestVertex = (Vec3, Vec3, [u8; 3]);

/// Makes a mesh follow the bones of an armature.
#[derive(Component)]
#[component(on_add = enlist)]
pub struct Skin {
    /// The entity of each bone.
    bones: Vec<Entity>,
    /// For each bone: from the mesh's rest pose into the bone's own space.
    from_rest: Vec<Mat4>,
    /// The mesh's positions in rest pose; filled on first use.
    rest: Vec<RestVertex>,
    /// Which position each triangle corner is.
    corner_positions: Vec<u16>,
    /// The positions and directions bent for this frame (kept to reuse its memory).
    bent: Vec<(Vec3, Vec3)>,
    /// The bent triangles, laid out for the vector unit; rewritten every frame.
    corners: Arc<Vec<u128>>,
    /// The mesh and shading the two lists above were made from.
    made_from: Option<(MeshId, bool)>,
    /// Each bone's matrix this frame (kept to reuse its memory).
    matrices: Vec<Mat4>,
    /// The ball that holds the bent mesh this frame: centre and radius, in the mesh's space.
    ball: (Vec3, f32),
}

impl Skin {
    pub(crate) fn new(bones: Vec<Entity>, from_rest: Vec<Mat4>) -> Skin {
        Skin {
            bones,
            from_rest,
            rest: Vec::new(),
            corner_positions: Vec::new(),
            bent: Vec::new(),
            corners: Arc::new(Vec::new()),
            made_from: None,
            matrices: Vec::new(),
            ball: (Vec3::ZERO, 0.0),
        }
    }

    /// Number of bones.
    pub fn bone_count(&self) -> usize {
        self.bones.len()
    }

    /// The box around the bent mesh this frame, in the mesh's own space: its lowest and
    /// highest x, y and z. `None` before the first frame.
    // The loop as it was timed on a console.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut corners = self
            .corners
            .chunks_exact(3)
            .map(|corner| Vec3::from(ps2_gs::vu1::corner_position(corner)));
        let first = corners.next()?;
        Some(corners.fold((first, first), |(low, high), p| (low.min(p), high.max(p))))
    }
}

/// A bent mesh as the renderer is handed it each frame: its entity, its triangles
/// (shared with the [`Skin`] until the frame is drawn, not copied) and the ball that
/// holds them.
pub(crate) type Bent = (Entity, Arc<Vec<u128>>, Vec3, f32);

/// The first [`Skin`] of a game puts [`bend`] on the plugin's list of late jobs (see
/// [`crate::jobs`]), ahead of the others: once every bone has its place for the frame.
/// A game without a skinned mesh has none of that code.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late_first::<Skin>(&mut world, crate::jobs::BEND, bend);
}

/// What [`bend`] reads and changes.
type Bending<'w, 's> = (
    Res<'w, Meshes>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut Skin,
            &'static Mesh3d,
            &'static GlobalTransform,
        ),
    >,
    Query<'w, 's, &'static GlobalTransform>,
);

/// Bends every skinned mesh to where its bones are this frame, and lists them for the
/// renderer in the order of their entities' numbers.
fn bend(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    let mut list = core::mem::take(&mut extra.bent);
    list.clear();
    crate::jobs::with::<Bending>(world, state, |(meshes, mut skins, places)| {
        for (entity, mut skin, part, place) in &mut skins {
            let skin = &mut *skin;
            bend_one(skin, &meshes, part, place, &places);
            list.push((entity, skin.corners.clone(), skin.ball.0, skin.ball.1));
        }
    });
    crate::jobs::in_entity_order(&mut list, |(entity, ..)| *entity);
    if let Some(extra) = crate::render::extra(world) {
        extra.bent = list;
    }
}

/// Bends one skinned mesh to where its bones are this frame.
// The loop as it was timed on a console.
#[allow(clippy::chunks_exact_to_as_chunks)]
#[inline]
#[optimize(speed)]
fn bend_one(
    skin: &mut Skin,
    meshes: &Meshes,
    part: &Mesh3d,
    place: &GlobalTransform,
    places: &Query<&GlobalTransform>,
) {
    // First use (or the entity was given another mesh): take the mesh's triangles.
    if skin.made_from != Some((part.mesh, part.smooth)) {
        let Some(mesh) = meshes.get(part.mesh) else {
            return;
        };
        skin.rest = mesh.rest_vertices();
        skin.corner_positions = mesh.corner_positions();
        skin.corners = Arc::new(mesh.corners_for_vu1(part.smooth));
        skin.made_from = Some((part.mesh, part.smooth));
    }
    if skin.rest.is_empty() {
        return;
    }
    // Each bone's matrix: rest pose -> the bone's space -> where the bone is now ->
    // back into the mesh's own space, which is what the renderer draws from.
    let into_mesh = place.to_matrix().inverse();
    skin.matrices.clear();
    for (bone, from_rest) in skin.bones.iter().zip(&skin.from_rest) {
        let now = places
            .get(*bone)
            .map_or(Mat4::IDENTITY, |place| place.to_matrix());
        // On VU0 on the console (both matrices are 16-byte aligned already).
        let into_mesh_now = ps2_rt::vu0::mat4_mul_mat4(&into_mesh, &now);
        skin.matrices
            .push(ps2_rt::vu0::mat4_mul_mat4(&into_mesh_now, from_rest));
    }
    let matrices = &skin.matrices;
    // Every position once (on VU0 on the console: the bone matrices are loaded from where
    // they are, each position and direction is copied into an aligned block first)...
    skin.bent.clear();
    skin.bent.extend(
        skin.rest
            .iter()
            .map(|&(position, normal, [first, second, share])| {
                // Most positions hang on one bone only; the others are mixed from two.
                let second =
                    (share < 255).then(|| (&matrices[second as usize], share as f32 / 255.0));
                ps2_rt::vu0::skin_point_normal(&matrices[first as usize], second, position, normal)
            }),
    );
    // The ball around where the positions are now: the middle of their box, and the
    // distance from there to the farthest of them.
    let (low, high) = skin.bent.iter().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(low, high), (p, _)| (low.min(*p), high.max(*p)),
    );
    let centre = (low + high) * 0.5;
    let farthest = skin
        .bent
        .iter()
        .map(|(p, _)| (*p - centre).length_squared())
        .fold(0.0, f32::max);
    skin.ball = (centre, ps2_rt::float::sqrt(farthest));
    // ... then into each triangle corner that uses it. (In place: the copy of the list
    // the renderer was handed last frame was let go when that frame was drawn.)
    let corners = Arc::make_mut(&mut skin.corners);
    for (&index, corner) in skin
        .corner_positions
        .iter()
        .zip(corners.chunks_exact_mut(3))
    {
        let (p, n) = skin.bent[index as usize];
        ps2_gs::vu1::set_corner(corner, p.to_array(), n.to_array());
    }
}
