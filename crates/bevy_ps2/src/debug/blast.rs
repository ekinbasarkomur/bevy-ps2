//! Debug drawing of blasts: [`DebugDraw::blast`], and [`draw_blasts`], a system that
//! draws every one for a moment.
use super::DebugDraw;
use crate::Color;
use crate::blast::{Blast, Blasted};
use alloc::vec::Vec;
use bevy_ecs::message::{MessageCursor, Messages};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_transform::components::GlobalTransform;

/// For how many frames [`draw_blasts`] goes on drawing a blast that was applied once.
const SHOWN: u8 = 20;

impl DebugDraw {
    /// A [`Blast`] with its middle at `centre`: a ball of its radius, and inside it
    /// the ball of whole damage if it has one.
    pub fn blast(&mut self, blast: &Blast, centre: Vec3, color: Color) {
        self.sphere(centre, blast.radius, color);
        if blast.inner > 0.0 && blast.inner < blast.radius {
            self.sphere(centre, blast.inner, color);
        }
    }
}

/// Draws every [`Blast`] that goes on (a burning area: orange, with its inner radius)
/// and, for a third of a second, every one that was applied ([`Blasted`]: yellow,
/// fading). Add it to the builds you debug with:
///
/// ```ignore
/// app.add_systems(Update, bevy_ps2::draw_blasts);
/// ```
pub fn draw_blasts(
    blasts: Query<(&Blast, &GlobalTransform)>,
    blasted: Option<Res<Messages<Blasted>>>,
    mut cursor: Local<MessageCursor<Blasted>>,
    mut recent: Local<Vec<(Blasted, u8)>>,
    mut debug: ResMut<DebugDraw>,
) {
    for (blast, at) in &blasts {
        debug.blast(blast, at.translation(), Color(255, 140, 40));
    }
    if let Some(blasted) = blasted {
        recent.extend(cursor.read(&blasted).map(|blasted| (*blasted, SHOWN)));
    }
    recent.retain_mut(|(blasted, left)| {
        let light = (*left as u32 * 255 / SHOWN as u32) as u8;
        debug.sphere(
            blasted.centre,
            blasted.radius,
            Color(light, light, light / 3),
        );
        *left -= 1;
        *left > 0
    });
}
