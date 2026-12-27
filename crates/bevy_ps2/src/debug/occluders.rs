//! Debug drawing of occluders: [`DebugDraw::occluder`], and [`draw_occluders`], a
//! system that draws every occluder's box and what each one hides.
use super::DebugDraw;
use crate::Color;
use crate::occluders::{Occluded, Occluder, OccluderBox, OcclusionStats};
use crate::render3d::{Mesh3d, Meshes};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_transform::components::GlobalTransform;

impl DebugDraw {
    /// The twelve edges of an [`Occluder`]'s box where it is in the world (see
    /// [`Occluder::in_world`]).
    pub fn occluder(&mut self, placed: &OccluderBox, color: Color) {
        let corners = placed.corners();
        // Each corner to the three it shares an edge with, once.
        for n in 0..8usize {
            for bit in [1, 2, 4] {
                if n & bit == 0 {
                    self.line(corners[n], corners[n | bit], color);
                }
            }
        }
    }
}

/// Draws every [`Occluder`]'s box: green while it is one of those in use, grey while
/// it is not (too small on screen, out of view, hidden itself, or the camera is inside
/// it), with its margin taken off. And for every mesh left out, a red cross at its
/// middle and a line to the occluder that hides it. Add it to the builds you debug
/// with:
///
/// ```ignore
/// app.add_systems(Update, bevy_ps2::draw_occluders);
/// ```
///
/// What to look for: a red cross on something you can see. The box its line leads to
/// is not solid there: it is larger than the thing it stands for, or the thing has a
/// hole. Look from a second camera with [`Occlusion::from`](crate::Occlusion::from)
/// set to the game's own, to see what that one leaves out.
///
/// Everything is as it was when the last frame was drawn.
pub fn draw_occluders(
    occluders: Query<(Entity, &Occluder, &GlobalTransform)>,
    hidden: Query<(&Mesh3d, &GlobalTransform), With<Occluded>>,
    stats: Option<Res<OcclusionStats>>,
    meshes: Res<Meshes>,
    mut debug: ResMut<DebugDraw>,
) {
    let (used, volumes) = stats.as_ref().map_or((&[][..], &[][..]), |stats| {
        (stats.occluders(), stats.volumes())
    });
    for (entity, occluder, at) in &occluders {
        if !occluder.measured() {
            continue;
        }
        let color = if used.contains(&entity) {
            Color(80, 255, 80)
        } else {
            Color(140, 140, 140)
        };
        debug.occluder(&occluder.in_world(at), color);
    }
    let red = Color(255, 60, 60);
    for (part, at) in &hidden {
        let Some((centre, radius)) = meshes.get(part.mesh).map(|mesh| mesh.ball()) else {
            continue;
        };
        let centre = at.transform_point(centre);
        let radius = radius * at.compute_transform().scale.max_element();
        debug.cross(centre, radius.min(0.5), red);
        // The first of the occluders in use that hides it, as the engine looks.
        let by = volumes
            .iter()
            .position(|volume| volume.hides(centre, radius))
            .and_then(|found| occluders.get(used[found]).ok());
        if let Some((_, occluder, place)) = by {
            let towards = Vec3::from(occluder.in_world(place).centre);
            debug.line(centre, towards, red);
        }
    }
}
