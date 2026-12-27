//! The level's triangles near a body, gathered once and asked many times.
//!
//! A body of points ([`crate::Ragdoll`], [`crate::Rope`]) asks the level two or three things for every
//! point in every step. Asked of the [`Collision`] itself, each question goes through
//! every triangle of the cells it looks into: seventy or so, thirty-odd times a step, and
//! nearly all of them far from the point. [`Near`] looks into the cells once, for a box
//! round the whole body, and keeps the few triangles that reach into it, each with its
//! box and its direction worked out. A point's question then goes through those.
//!
//! The answers are those of [`Collision::sweep_ball`] and [`Collision::push_out`]: the same
//! tests on the same triangles. A question that reaches out of the box, or a level with
//! more triangles near the body than there is room for, is asked of the level itself.
use crate::scene::{Collision, FLOOR, closest_point};
use crate::sweep::{ball_triangle, moving_ball_triangle};
use bevy_math::{Vec3, Vec3A};
use core::mem::MaybeUninit;
use ps2_rt::float::{add, mul, sqrt, sub};

/// The most triangles kept. (Nine kilobytes on the stack, touched only as far as filled.)
const ROOM: usize = 64;

#[inline(always)]
fn dot(a: Vec3A, b: Vec3A) -> f32 {
    add(add(mul(a.x, b.x), mul(a.y, b.y)), mul(a.z, b.z))
}

/// A triangle, and what every question would work out about it again.
#[derive(Clone, Copy)]
struct Triangle {
    corners: [Vec3A; 3],
    /// The direction it faces, length 1; zero for a triangle with no area.
    unit: Vec3A,
    /// Whether it is a wall for [`Collision::push_out`].
    wall: bool,
}

/// Where a moving ball first touches the level.
pub(crate) struct Touch {
    /// Where its middle is then.
    pub centre: Vec3A,
    /// From the surface towards it, length 1.
    pub normal: Vec3A,
}

/// The triangles of a level that reach into a box.
pub(crate) struct Near<'a> {
    collision: &'a Collision,
    low: Vec3A,
    high: Vec3A,
    /// How many are kept; none are, and every question is asked of the level, when there
    /// were too many.
    count: usize,
    /// The box round each (its low corner, its high corner): what every question goes
    /// through, so kept close together.
    boxes: [MaybeUninit<[Vec3A; 2]>; ROOM],
    triangles: [MaybeUninit<Triangle>; ROOM],
}

/// How much further than its points reach the level is gathered round a body, metres: what
/// holds the points together seldom pulls one further in a step.
const ROUND: f32 = 0.1;

/// The box round balls of `radius` at every place in `from` and `to`.
#[optimize(speed)]
fn span(from: &[Vec3A], to: &[Vec3A], radius: f32) -> (Vec3A, Vec3A) {
    let (mut low, mut high) = (Vec3A::MAX, Vec3A::MIN);
    for &at in from.iter().chain(to) {
        (low, high) = (low.min(at), high.max(at));
    }
    (low - Vec3A::splat(radius), high + Vec3A::splat(radius))
}

impl<'a> Near<'a> {
    /// What `collision` has round points that go from `from` to `to`, the largest of them
    /// a ball of `radius`.
    pub(crate) fn around(
        collision: &'a Collision,
        from: &[Vec3A],
        to: &[Vec3A],
        radius: f32,
    ) -> Near<'a> {
        let (low, high) = span(from, to, radius + ROUND);
        Near::gather(collision, low, high)
    }

    /// Whether points that go from `from` to `to` stay in the box that was gathered. If
    /// not (pulled far by a drag, or thrown): gather again.
    #[inline]
    pub(crate) fn covers(&self, from: &[Vec3A], to: &[Vec3A], radius: f32) -> bool {
        let (low, high) = span(from, to, radius);
        self.holds(low, high)
    }

    /// What `collision` has in the box from `low` to `high`.
    #[optimize(speed)]
    fn gather(collision: &'a Collision, low: Vec3A, high: Vec3A) -> Near<'a> {
        let mut near = Near {
            collision,
            low,
            high,
            count: 0,
            boxes: [const { MaybeUninit::uninit() }; ROOM],
            triangles: [const { MaybeUninit::uninit() }; ROOM],
        };
        let mut all = true;
        collision.each_within(low, high, &mut |[a, b, c], least, most| {
            if near.count == ROOM {
                all = false;
                return false;
            }
            let normal = (b - a).cross(c - a);
            let squared = normal.length_squared();
            near.boxes[near.count].write([least, most]);
            near.triangles[near.count].write(Triangle {
                corners: [a, b, c],
                unit: if squared > 1e-20 {
                    normal / sqrt(squared)
                } else {
                    Vec3A::ZERO
                },
                wall: normal.y * normal.y < FLOOR * squared,
            });
            near.count += 1;
            true
        });
        if !all {
            // Too many: a box that holds no question.
            (near.low, near.high) = (Vec3A::MAX, Vec3A::MIN);
            near.count = 0;
        }
        near
    }

    /// Whether the box from `low` to `high` lies in the one gathered.
    #[inline]
    fn holds(&self, low: Vec3A, high: Vec3A) -> bool {
        self.low.cmple(low).all() && self.high.cmpge(high).all()
    }

    /// Calls `each` with every kept triangle whose box meets the box from `low` to `high`.
    #[inline]
    fn meeting(&self, low: Vec3A, high: Vec3A, mut each: impl FnMut(&Triangle) -> bool) {
        for (bounds, triangle) in self.boxes[..self.count].iter().zip(&self.triangles) {
            // SAFETY: the first `count` of both are written.
            let [least, most] = unsafe { bounds.assume_init_ref() };
            if least.x > high.x
                || low.x > most.x
                || least.y > high.y
                || low.y > most.y
                || least.z > high.z
                || low.z > most.z
            {
                continue;
            }
            if !each(unsafe { triangle.assume_init_ref() }) {
                return;
            }
        }
    }

    /// [`Collision::sweep_ball`].
    #[optimize(speed)]
    pub(crate) fn sweep_ball(&self, from: Vec3A, to: Vec3A, radius: f32) -> Option<Touch> {
        let reach = Vec3A::splat(radius);
        let (low, high) = (from.min(to) - reach, from.max(to) + reach);
        if !self.holds(low, high) {
            let hit = self.collision.sweep_ball(from.into(), to.into(), radius)?;
            return Some(Touch {
                centre: hit.centre.into(),
                normal: hit.normal.into(),
            });
        }
        let along = to - from;
        let mut best: Option<(f32, Vec3A, Vec3A)> = None;
        self.meeting(low, high, |triangle| {
            let limit = best.map_or(1.0, |(time, ..)| time);
            // How far its middle is from the triangle's plane, and how fast it comes
            // nearer.
            let [corner, ..] = triangle.corners;
            let height = dot(from - corner, triangle.unit);
            let nearing = -dot(along, triangle.unit);
            let (height, nearing) = if height < 0.0 {
                (-height, -nearing)
            } else {
                (height, nearing)
            };
            // (With a hair of slack.)
            let clear = height > radius + 1e-4;
            // It cannot touch the triangle before it reaches the plane: not at all, or
            // not before what it touches already.
            if clear && sub(height, radius) >= mul(nearing, limit) {
                return true;
            }
            let found = if clear {
                moving_ball_triangle(from, along, radius, triangle.corners, limit)
            } else {
                ball_triangle(from, along, radius, triangle.corners, limit)
            };
            if let Some((time, point)) = found
                && best.is_none_or(|(known, ..)| time < known)
            {
                best = Some((time, point, triangle.unit));
            }
            // A touch at the very start cannot be beaten.
            best.is_none_or(|(time, ..)| time > 0.0)
        });
        let (time, point, unit) = best?;
        let centre = from + along * time;
        let away = centre - point;
        let squared = away.length_squared();
        let normal = if squared > 1e-12 {
            away / sqrt(squared)
        } else if unit.dot(along) > 0.0 {
            // On the surface itself: the triangle's own direction, against the move.
            -unit
        } else {
            unit
        };
        Some(Touch { centre, normal })
    }

    /// [`Collision::push_out`].
    #[optimize(speed)]
    pub(crate) fn push_out(&self, centre: Vec3A, radius: f32) -> Vec3A {
        let reach = Vec3A::splat(radius);
        let mut centre = centre;
        // Twice, so that a corner between two walls settles; once where nothing pushed.
        for _ in 0..2 {
            let before = centre;
            // (Asked again of the level from where it is now, if a push took it out of
            // the box.)
            if !self.holds(centre - reach, centre + reach) {
                return self.collision.push_out(centre.into(), radius).into();
            }
            self.meeting(centre - reach, centre + reach, |triangle| {
                if !triangle.wall {
                    return true;
                }
                let [a, b, c] = triangle.corners.map(Vec3::from);
                let away = Vec3::from(centre) - closest_point(centre.into(), a, b, c);
                let squared = away.length_squared();
                if squared < radius * radius && squared > 1e-8 {
                    let distance = sqrt(squared);
                    // Sideways only, as there.
                    centre += Vec3A::new(away.x, 0.0, away.z) * ((radius - distance) / distance);
                }
                true
            });
            if centre == before {
                break;
            }
        }
        centre
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    /// A floor of `side` × `side` squares of a metre, and steps going up along x from the
    /// middle, 0.4 m each.
    fn steps(side: usize) -> Collision {
        let mut triangles: Vec<[Vec3; 3]> = Vec::new();
        let mut quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
            triangles.extend([[a, b, c], [a, c, d]]);
        };
        for i in 0..side * side {
            let (x, z) = ((i % side) as f32, (i / side) as f32);
            let up = (x - side as f32 / 2.0).max(0.0) * 0.4;
            let at = |dx: f32, y: f32, dz: f32| Vec3::new(x + dx, y, z + dz);
            quad(
                at(0.0, up, 0.0),
                at(0.0, up, 1.0),
                at(1.0, up, 1.0),
                at(1.0, up, 0.0),
            );
            quad(
                at(0.0, up - 0.4, 0.0),
                at(0.0, up - 0.4, 1.0),
                at(0.0, up, 1.0),
                at(0.0, up, 0.0),
            );
        }
        // (One cell, so that both go through the triangles in the same order: of two walls
        // the one met first pushes first, and in two cells one pushes twice.)
        Collision::from_triangles_with_cell(triangles, 32.0)
    }

    #[test]
    fn the_answers_are_the_levels_own() {
        // Few triangles; and more than there is room for, where the level is asked.
        for (side, kept) in [(4, true), (12, false)] {
            let level = steps(side);
            let size = side as f32;
            let near = Near::gather(
                &level,
                Vec3A::splat(-1.0),
                Vec3A::new(size + 1.0, 4.0, size + 1.0),
            );
            assert_eq!(near.count > 0, kept);
            let mut seed = 7u32;
            let mut random = |to: f32| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 8) as f32 / 16_777_216.0 * to
            };
            let (mut hits, mut pushed) = (0, 0);
            for _ in 0..4000 {
                let from = Vec3A::new(random(size), random(1.5), random(size));
                let by = Vec3A::new(random(0.6), random(0.6), random(0.6)) - 0.3;
                let radius = 0.03 + random(0.15);
                let own = level.sweep_ball(from.into(), (from + by).into(), radius);
                let ours = near.sweep_ball(from, from + by, radius);
                assert_eq!(own.is_some(), ours.is_some(), "{from} by {by}, {radius}");
                if let (Some(own), Some(ours)) = (own, ours) {
                    hits += 1;
                    // (Where it stops. Which way it is pushed can differ when it starts
                    // in two surfaces at once: whichever is looked at first.)
                    let off = ours.centre.distance(own.centre.into());
                    assert!(off < 1e-4, "{from} by {by}, {radius}: {off} apart");
                    if own.time > 0.0 {
                        assert!(ours.normal.distance(own.normal.into()) < 1e-2);
                    }
                }
                let own = level.push_out(from.into(), radius);
                let ours = near.push_out(from, radius);
                pushed += (ours != from) as u32;
                assert!(
                    ours.distance(own.into()) < 1e-4,
                    "{from}, {radius}: {own} {ours}"
                );
            }
            assert!(hits > 200 && pushed > 50, "{hits} hits, {pushed} pushed");
        }
    }
}
