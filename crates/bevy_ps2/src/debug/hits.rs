//! Debug drawing of hit areas and projectiles: [`DebugDraw::hitbox`],
//! [`DebugDraw::projectile`], and [`draw_hit_areas`], a system that draws them all.
use super::DebugDraw;
use crate::Color;
use crate::hitbox::{Hitbox, PlacedHitbox};
use crate::projectile::Projectile;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_transform::components::{GlobalTransform, Transform};

impl DebugDraw {
    /// A [`Hitbox`]'s shape where it is, for an entity at `at`.
    pub fn hitbox(&mut self, hitbox: &Hitbox, at: &GlobalTransform, color: Color) {
        match hitbox.placed(at) {
            PlacedHitbox::Capsule { a, b, radius } if a == b => self.sphere(a, radius, color),
            PlacedHitbox::Capsule { a, b, radius } => self.capsule_between(a, b, radius, color),
            PlacedHitbox::Box { centre, axes, half } => {
                let corner = |n: usize| {
                    let side = |bit: usize, axis: usize| {
                        axes[axis]
                            * if n & bit == 0 {
                                -half[axis]
                            } else {
                                half[axis]
                            }
                    };
                    centre + side(1, 0) + side(2, 1) + side(4, 2)
                };
                // Each corner to the three it shares an edge with, once.
                for n in 0..8usize {
                    for bit in [1, 2, 4] {
                        if n & bit == 0 {
                            self.line(corner(n), corner(n | bit), color);
                        }
                    }
                }
            }
        }
    }

    /// A [`Projectile`] at `at`: its ball, and where it will be in a tenth of a second.
    pub fn projectile(&mut self, projectile: &Projectile, at: Vec3, color: Color) {
        self.sphere(at, projectile.radius.max(0.02), color);
        self.line(at, at + projectile.velocity * 0.1, color);
    }
}

/// Draws every [`Hitbox`] (red while it is on, grey while off) and every
/// [`Projectile`] in flight (yellow). Add it to the builds you debug with:
///
/// ```ignore
/// app.add_systems(Update, bevy_ps2::draw_hit_areas);
/// ```
///
/// The shapes are where the entities were when the last frame was drawn.
pub fn draw_hit_areas(
    hitboxes: Query<(&Hitbox, &GlobalTransform)>,
    projectiles: Query<(&Projectile, &Transform)>,
    mut debug: ResMut<DebugDraw>,
) {
    for (hitbox, at) in &hitboxes {
        let color = if hitbox.active {
            Color(255, 60, 60)
        } else {
            Color(140, 140, 140)
        };
        debug.hitbox(hitbox, at, color);
    }
    for (projectile, at) in &projectiles {
        if projectile.flying {
            debug.projectile(projectile, at.translation, Color(255, 230, 90));
        }
    }
}
