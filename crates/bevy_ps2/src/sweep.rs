//! More questions to ask a level's [`Collision`]: where a moving ball or capsule first
//! touches it ([`Collision::sweep_ball`], [`Collision::sweep_capsule`]), the nearest
//! surface to a point ([`Collision::closest_point`]), and whether a shape fits where it
//! is ([`Collision::overlap_ball`], [`Collision::overlap_capsule`]). And how much work
//! the frame's questions were ([`CollisionStats`]).
//!
//! Nothing here changes what `ground`, `push_out`, `ray` and `segment` answer: these are
//! new questions beside them. A game that does not ask them has none of their code.
//!
//! The capsules are upright: a segment along the world's up axis, `half_height` metres
//! above and below the middle, with a ball of `radius` round every point of it.
//!
//! `docs/collision.md` is the guide.
use crate::scene::{Collision, cells};
use alloc::vec::Vec;
use bevy_math::{Vec3, Vec3A};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use ps2_rt::float::sqrt;

/// Where a moving ball or capsule first touches a level's [`Collision`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepHit {
    /// How far along the move the touch is: 0 at `from`, 1 at `to`. 0 also when the
    /// shape already overlapped a surface at `from` and was moving further into it.
    pub time: f32,
    /// Metres travelled before the touch.
    pub distance: f32,
    /// Where the shape's middle is at the touch: as far as it can go.
    pub centre: Vec3,
    /// The point of the level that is touched.
    pub point: Vec3,
    /// The direction from the surface towards the shape at the touch, length 1. Slide
    /// along a wall by taking this part out of the rest of the move.
    pub normal: Vec3,
    /// Which triangle was touched (see [`Collision::triangle`]).
    pub triangle: usize,
}

/// The nearest point of a level to a point, from [`Collision::closest_point`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    /// The point on a surface.
    pub point: Vec3,
    /// Metres from the point asked about.
    pub distance: f32,
    /// From the surface towards the point asked about, length 1 (the triangle's own
    /// direction, on that side, when the point is on the surface).
    pub normal: Vec3,
    /// Which triangle it is on.
    pub triangle: usize,
}

/// How much work a game's collision questions have been: running totals since the game
/// began, for every [`Collision`] together. Take two and subtract them
/// ([`CollisionStats::since`]) for one frame's share.
///
/// Every question counts: `ground`, `push_out`, rays, sweeps, `closest_point` and the
/// overlaps, also those a [`Character`](crate::Character) or a
/// [`FollowCamera`](crate::FollowCamera) asks. The frame log prints them when the
/// `frame-log` feature is on (`collision_queries`, `collision_cells`,
/// `collision_triangles`).
///
/// ```ignore
/// let before = CollisionStats::total();
/// let hit = collision.sweep_ball(from, to, 0.3);
/// let cost = CollisionStats::total().since(before); // cost.triangles: how many were tried
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionStats {
    /// Questions asked.
    pub queries: u32,
    /// Lookup cells looked into.
    pub cells: u32,
    /// Triangles found in those cells (a triangle in two cells a question looks into
    /// is counted twice, even when it is tried once).
    pub triangles: u32,
}

/// The running totals. (Loads and stores, not atomic additions, which the console's
/// processor does not have: questions are asked from one thread.)
static COUNTS: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

/// Adds to the running totals.
#[inline]
pub(crate) fn count(queries: u32, cells: u32, triangles: u32) {
    for (counter, more) in COUNTS.iter().zip([queries, cells, triangles]) {
        counter.store(counter.load(Relaxed).wrapping_add(more), Relaxed);
    }
}

impl CollisionStats {
    /// The totals so far.
    pub fn total() -> CollisionStats {
        CollisionStats {
            queries: COUNTS[0].load(Relaxed),
            cells: COUNTS[1].load(Relaxed),
            triangles: COUNTS[2].load(Relaxed),
        }
    }

    /// What was counted between `earlier` and these totals.
    pub fn since(self, earlier: CollisionStats) -> CollisionStats {
        CollisionStats {
            queries: self.queries.wrapping_sub(earlier.queries),
            cells: self.cells.wrapping_sub(earlier.cells),
            triangles: self.triangles.wrapping_sub(earlier.triangles),
        }
    }
}

/// A box seen from above, in cells: x from, x to, z from, z to (all inclusive).
type Rect = (usize, usize, usize, usize);

impl Collision {
    /// The three corners of triangle number `index` (as in [`SweepHit::triangle`]).
    pub fn triangle(&self, index: usize) -> Option<[Vec3; 3]> {
        if let Some(pieces) = &self.pieces {
            return pieces.triangle(index);
        }
        self.triangles.get(index).copied()
    }

    /// The cells under the box from `low` to `high` (seen from above), or `None` if the
    /// box is wholly off the level.
    fn rect(&self, low: Vec3A, high: Vec3A) -> Option<Rect> {
        let xs = cells(
            (low.x + high.x) / 2.0 - self.origin.x,
            (high.x - low.x) / 2.0,
            self.size.0,
            self.cell,
        );
        let zs = cells(
            (low.z + high.z) / 2.0 - self.origin.y,
            (high.z - low.z) / 2.0,
            self.size.1,
            self.cell,
        );
        (!xs.is_empty() && !zs.is_empty() && !self.triangles.is_empty())
            .then(|| (xs.start, xs.end - 1, zs.start, zs.end - 1))
    }

    /// Calls `each` once with every triangle in the cells of `rect` (a triangle that
    /// spans several of them is handed over once, in the first of them it is in), with
    /// its number. `each` returns false to stop.
    #[inline]
    fn each_in(&self, rect: Rect, each: impl FnMut(usize, [Vec3A; 3]) -> bool) {
        let (looked, found) = self.visit(rect, each);
        count(1, looked, found);
    }

    /// [`Collision::each_in`] without counting: returns the cells looked into and the
    /// triangles found in them.
    #[inline]
    fn visit(&self, rect: Rect, mut each: impl FnMut(usize, [Vec3A; 3]) -> bool) -> (u32, u32) {
        let (x0, x1, z0, z1) = rect;
        let (mut looked, mut found) = (0u32, 0u32);
        'all: for z in z0..=z1 {
            for x in x0..=x1 {
                let cell = &self.cells[z * self.size.0 + x];
                looked += 1;
                found += cell.len() as u32;
                for &number in cell {
                    let [a, b, c] = self.triangles[number as usize];
                    let (a, b, c) = (Vec3A::from(a), Vec3A::from(b), Vec3A::from(c));
                    // The first cell of the rectangle this triangle is in: the cell of
                    // its least x and least z, moved into the rectangle.
                    if x != x0 || z != z0 {
                        let low = a.min(b).min(c);
                        let first = |at: f32, origin: f32, count: usize| {
                            (((at - origin) / self.cell).max(0.0) as usize).min(count - 1)
                        };
                        if first(low.x, self.origin.x, self.size.0).max(x0) != x
                            || first(low.z, self.origin.y, self.size.1).max(z0) != z
                        {
                            continue;
                        }
                    }
                    if !each(number as usize, [a, b, c]) {
                        break 'all;
                    }
                }
            }
        }
        (looked, found)
    }

    /// Calls `each` once with every triangle whose own box meets the box from `low` to
    /// `high`: its corners, and the low and high corner of its box. `each` returns false
    /// to stop. One question in [`CollisionStats`], however many are asked of what it
    /// found (see [`crate::near`]).
    #[optimize(speed)]
    pub(crate) fn each_within(
        &self,
        low: Vec3A,
        high: Vec3A,
        each: &mut dyn FnMut([Vec3A; 3], Vec3A, Vec3A) -> bool,
    ) {
        if let Some(pieces) = &self.pieces {
            pieces.each(&mut |_, piece| piece.each_within(low, high, &mut *each));
            return;
        }
        let Some(rect) = self.rect(low, high) else {
            return;
        };
        self.each_in(rect, |_, [a, b, c]| {
            let (least, most) = (a.min(b).min(c), a.max(b).max(c));
            if least.cmpgt(high).any() || low.cmpgt(most).any() {
                return true;
            }
            each([a, b, c], least, most)
        });
    }

    /// Calls `each` once with every triangle that has a part in the box `centre` ±
    /// `reach`; not counted in [`CollisionStats`] (for drawing).
    #[cfg(any(feature = "debug", test))]
    pub(crate) fn each_near(&self, centre: Vec3, reach: Vec3, mut each: impl FnMut([Vec3; 3])) {
        if let Some(pieces) = &self.pieces {
            // (Through `dyn`, so that the call into each piece is not a new instance of
            // this function inside itself.)
            let each: &mut dyn FnMut([Vec3; 3]) = &mut each;
            pieces.each(&mut |_, piece| piece.each_near(centre, reach, &mut *each));
            return;
        }
        let (low, high) = (Vec3A::from(centre - reach), Vec3A::from(centre + reach));
        if let Some(rect) = self.rect(low, high) {
            self.visit(rect, |_, [a, b, c]| {
                if !(a.min(b).min(c).cmpgt(high).any() || low.cmpgt(a.max(b).max(c)).any()) {
                    each([a.into(), b.into(), c.into()]);
                }
                true
            });
        }
    }

    /// Where a ball of `radius` moving in a straight line from `from` to `to` first
    /// touches the level, or `None` if it gets there freely. Surfaces count from both
    /// sides.
    ///
    /// A ball that already overlaps a surface at `from` touches it at time 0 if it moves
    /// further into it, and passes it by if it moves away or along it: a ball resting on
    /// a floor can roll off it, and one pushed a little into a wall can leave it.
    ///
    /// Exact (not stepped), so a fast ball does not pass through a thin wall. It looks at
    /// every cell under the box round the move: cheap for a character's or a camera's
    /// move, dearer for a long one.
    #[optimize(speed)]
    pub fn sweep_ball(&self, from: Vec3, to: Vec3, radius: f32) -> Option<SweepHit> {
        self.sweep(from, to, radius.max(0.0), 0.0)
    }

    /// [`Collision::sweep_ball`] for an upright capsule: a ball of `radius` round every
    /// point from `half_height` metres below its middle to as far above. `from`, `to` and
    /// [`SweepHit::centre`] are where its middle is. With `half_height` 0 it is a ball.
    #[optimize(speed)]
    pub fn sweep_capsule(
        &self,
        from: Vec3,
        to: Vec3,
        radius: f32,
        half_height: f32,
    ) -> Option<SweepHit> {
        self.sweep(from, to, radius.max(0.0), half_height.max(0.0))
    }

    pub(crate) fn sweep(&self, from: Vec3, to: Vec3, radius: f32, half: f32) -> Option<SweepHit> {
        if let Some(pieces) = &self.pieces {
            return pieces.sweep(from, to, radius, half);
        }
        let (from, to) = (Vec3A::from(from), Vec3A::from(to));
        let along = to - from;
        let reach = Vec3A::new(radius, radius + half, radius);
        let (low, high) = (from.min(to) - reach, from.max(to) + reach);
        let rect = self.rect(low, high)?;
        let mut best: Option<(f32, Vec3A, usize)> = None;
        // Straight up or down, as a character is lifted over a step and put down again: a
        // triangle that is not the floor it comes down on waits until that is found, and is
        // then mostly out of reach (see `beside`). `order` tells which of two touched at
        // the same time came first, as if none had waited.
        let upright = half > 0.0 && along.x == 0.0 && along.z == 0.0;
        let mut waiting = [(0u32, 0u32); 16];
        let (mut waiters, mut order, mut best_order) = (0, 0u32, 0u32);
        self.each_in(rect, |number, [a, b, c]| {
            order += 1;
            // Not near the move at all.
            let (tri_low, tri_high) = (a.min(b).min(c), a.max(b).max(c));
            if tri_low.cmpgt(high).any() || low.cmpgt(tri_high).any() {
                return true;
            }
            if keeps_off(from, to, radius, half, [a, b, c]) {
                return true;
            }
            let limit = best.map_or(1.0, |(time, _, _)| time);
            let found = if half == 0.0 {
                ball_triangle(from, along, radius, [a, b, c], limit)
            } else if upright && waiters < waiting.len() {
                let found = onto_face(from, along, radius, half, [a, b, c], limit);
                if found.is_none() {
                    waiting[waiters] = (number as u32, order);
                    waiters += 1;
                }
                found
            } else {
                capsule_triangle(from, along, radius, half, [a, b, c], limit)
            };
            if let Some((time, point)) = found
                && best.is_none_or(|(known, _, _)| time < known)
            {
                best = Some((time, point, number));
                best_order = order;
            }
            // A touch at the very start cannot be beaten.
            best.is_none_or(|(time, _, _)| time > 0.0)
        });
        for &(number, order) in &waiting[..waiters] {
            let triangle = self.triangles[number as usize].map(Vec3A::from);
            let limit = best.map_or(1.0, |(time, _, _)| time);
            if beside(from, along * limit, radius, half, triangle) {
                continue;
            }
            if let Some((time, point)) =
                capsule_triangle(from, along, radius, half, triangle, limit)
                && best.is_none_or(|(known, _, _)| {
                    time < known || (time == known && order < best_order)
                })
            {
                best = Some((time, point, number as usize));
                best_order = order;
            }
        }
        let (time, point, triangle) = best?;
        let centre = from + along * time;
        // The point of the shape that touches: on its upright segment, nearest the point.
        let axis = Vec3A::new(
            centre.x,
            (point.y).clamp(centre.y - half, centre.y + half),
            centre.z,
        );
        let away = axis - point;
        let normal = if away.length_squared() > 1e-12 {
            away / sqrt(away.length_squared())
        } else {
            // On the surface itself: the triangle's own direction, against the move.
            let [a, b, c] = self.triangles[triangle].map(Vec3A::from);
            let face = (b - a).cross(c - a);
            let face = face / sqrt(face.length_squared()).max(1e-20);
            if face.dot(along) > 0.0 { -face } else { face }
        };
        Some(SweepHit {
            time,
            distance: time * sqrt(along.length_squared()),
            centre: centre.into(),
            point: point.into(),
            normal: normal.into(),
            triangle,
        })
    }

    /// The nearest point of the level to `point`, no further than `max_distance`
    /// metres away, or `None` if there is nothing that near. Looks at the cells within
    /// `max_distance`: keep it small.
    #[optimize(speed)]
    pub fn closest_point(&self, point: Vec3, max_distance: f32) -> Option<Nearest> {
        if let Some(pieces) = &self.pieces {
            return pieces.closest(point, max_distance);
        }
        let p = Vec3A::from(point);
        let reach = Vec3A::splat(max_distance.max(0.0));
        let rect = self.rect(p - reach, p + reach)?;
        let mut best: Option<(f32, Vec3A, usize)> = None;
        let mut limit = max_distance * max_distance;
        self.each_in(rect, |number, [a, b, c]| {
            // A box round the triangle farther than the best so far: nothing nearer in it.
            let outside = p - p.clamp(a.min(b).min(c), a.max(b).max(c));
            if outside.length_squared() > limit {
                return true;
            }
            let nearest = closest_on_triangle(p, a, b, c);
            let distance_squared = nearest.distance_squared(p);
            if distance_squared <= limit {
                limit = distance_squared;
                best = Some((distance_squared, nearest, number));
            }
            true
        });
        let (distance_squared, nearest, triangle) = best?;
        let distance = sqrt(distance_squared);
        let normal = if distance > 1e-6 {
            (p - nearest) / distance
        } else {
            let [a, b, c] = self.triangles[triangle].map(Vec3A::from);
            let face = (b - a).cross(c - a);
            face / sqrt(face.length_squared()).max(1e-20)
        };
        Some(Nearest {
            point: nearest.into(),
            distance,
            normal: normal.into(),
            triangle,
        })
    }

    /// Whether a ball of `radius` at `centre` overlaps any surface (only touching does
    /// not count).
    pub fn overlap_ball(&self, centre: Vec3, radius: f32) -> bool {
        self.overlap_capsule(centre, radius, 0.0)
    }

    /// Whether an upright capsule (see [`Collision::sweep_capsule`]) overlaps any surface:
    /// "is there room to stand up here?"
    #[optimize(speed)]
    pub fn overlap_capsule(&self, centre: Vec3, radius: f32, half_height: f32) -> bool {
        let mut any = false;
        self.overlapping(centre, radius, half_height, |_| {
            any = true;
            false
        });
        any
    }

    /// Puts the number of every triangle that a ball of `radius` at `centre` overlaps
    /// into `out`, which is emptied first. Nothing is allocated while `out` has room.
    pub fn overlap_ball_into(&self, centre: Vec3, radius: f32, out: &mut Vec<usize>) {
        out.clear();
        self.overlapping(centre, radius, 0.0, |number| {
            out.push(number);
            true
        });
    }

    pub(crate) fn overlapping(
        &self,
        centre: Vec3,
        radius: f32,
        half: f32,
        mut each: impl FnMut(usize) -> bool,
    ) {
        if let Some(pieces) = &self.pieces {
            pieces.overlapping(centre, radius, half, &mut each);
            return;
        }
        let centre = Vec3A::from(centre);
        let radius = radius.max(0.0);
        let reach = Vec3A::new(radius, radius + half, radius);
        let (low, high) = (centre - reach, centre + reach);
        let Some(rect) = self.rect(low, high) else {
            return;
        };
        let (bottom, top) = (centre - Vec3A::Y * half, centre + Vec3A::Y * half);
        self.each_in(rect, |number, [a, b, c]| {
            if a.min(b).min(c).cmpgt(high).any() || low.cmpgt(a.max(b).max(c)).any() {
                return true;
            }
            let (_, on_segment, on_triangle) = segment_triangle(bottom, top, [a, b, c]);
            if on_segment.distance_squared(on_triangle) < radius * radius {
                return each(number);
            }
            true
        });
    }
}

/// The point of triangle `abc` nearest to `p` (the same as `scene::closest_point`, on
/// four-wide vectors).
#[inline]
fn closest_on_triangle(p: Vec3A, a: Vec3A, b: Vec3A, c: Vec3A) -> Vec3A {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let total = va + vb + vc;
    if total <= 0.0 {
        // A triangle with no area: its corner nearest the point will do.
        return a;
    }
    let scale = 1.0 / total;
    a + ab * (vb * scale) + ac * (vc * scale)
}

/// The nearest points of the segment `p0`–`p1` and the segment `q0`–`q1`.
#[inline]
fn segment_segment(p0: Vec3A, p1: Vec3A, q0: Vec3A, q1: Vec3A) -> (Vec3A, Vec3A) {
    let (d1, d2, r) = (p1 - p0, q1 - q0, p0 - q0);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    let (s, t);
    if a <= 1e-12 && e <= 1e-12 {
        return (p0, q0);
    }
    if a <= 1e-12 {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= 1e-12 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s0 = if denom > 1e-12 {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t0 = (b * s0 + f) / e;
            if t0 < 0.0 {
                t0 = 0.0;
                s0 = (-c / a).clamp(0.0, 1.0);
            } else if t0 > 1.0 {
                t0 = 1.0;
                s0 = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = s0;
            t = t0;
        }
    }
    (p0 + d1 * s, q0 + d2 * t)
}

/// The nearest points of the segment `p0`–`p1` (which may be a single point) and a
/// triangle: (their distance squared, the point on the segment, the point on the
/// triangle). Distance 0 where the segment passes through the triangle.
#[inline]
fn segment_triangle(p0: Vec3A, p1: Vec3A, [a, b, c]: [Vec3A; 3]) -> (f32, Vec3A, Vec3A) {
    let on = closest_on_triangle(p0, a, b, c);
    let mut best = (p0.distance_squared(on), p0, on);
    if p1 == p0 {
        return best;
    }
    // Through the triangle?
    let along = p1 - p0;
    let normal = (b - a).cross(c - a);
    let facing = -along.dot(normal);
    if facing != 0.0 {
        let start = p0 - a;
        let part = start.dot(normal) / facing;
        if (0.0..=1.0).contains(&part) {
            let u = start.dot(along.cross(c - a)) / facing;
            let v = along.dot(start.cross(b - a)) / facing;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                let crossing = p0 + along * part;
                return (0.0, crossing, crossing);
            }
        }
    }
    let on = closest_on_triangle(p1, a, b, c);
    let far = (p1.distance_squared(on), p1, on);
    if far.0 < best.0 {
        best = far;
    }
    for (e0, e1) in [(a, b), (b, c), (c, a)] {
        let (on_segment, on_edge) = segment_segment(p0, p1, e0, e1);
        let distance = on_segment.distance_squared(on_edge);
        if distance < best.0 {
            best = (distance, on_segment, on_edge);
        }
    }
    best
}

/// Whether `p`, a point in the plane of the triangle, is inside it (with a hair of
/// slack, so a ball aimed at the seam between two triangles does not slip through).
#[inline]
fn inside(p: Vec3A, a: Vec3A, b: Vec3A, c: Vec3A, normal: Vec3A) -> bool {
    let slack = -1e-6 * normal.length_squared();
    (b - a).cross(p - a).dot(normal) >= slack
        && (c - b).cross(p - b).dot(normal) >= slack
        && (a - c).cross(p - c).dot(normal) >= slack
}

/// When a ball of `radius` whose middle moves from `p` along `d` (time 0 to 1) first
/// touches triangle `abc`, and the point it touches, if that is before `limit`.
#[inline]
pub(crate) fn ball_triangle(
    p: Vec3A,
    d: Vec3A,
    radius: f32,
    [a, b, c]: [Vec3A; 3],
    limit: f32,
) -> Option<(f32, Vec3A)> {
    let rr = radius * radius;
    // Already overlapping: a touch at once if it moves further in.
    let start = closest_on_triangle(p, a, b, c);
    let away = p - start;
    if away.length_squared() < rr {
        let out = if away.length_squared() > 1e-12 {
            away
        } else {
            (b - a).cross(c - a) * -(b - a).cross(c - a).dot(d).signum()
        };
        return (out.dot(d) < 0.0).then_some((0.0, start));
    }
    moving_ball_triangle(p, d, radius, [a, b, c], limit)
}

/// [`ball_triangle`] for a ball that does not overlap the triangle at the start.
#[inline]
pub(crate) fn moving_ball_triangle(
    p: Vec3A,
    d: Vec3A,
    radius: f32,
    [a, b, c]: [Vec3A; 3],
    limit: f32,
) -> Option<(f32, Vec3A)> {
    let rr = radius * radius;
    let mut best: Option<(f32, Vec3A)> = None;
    let mut limit = limit;
    // The face: the plane moved `radius` towards the ball.
    let normal = (b - a).cross(c - a);
    let area = normal.length_squared();
    if area > 1e-20 {
        let unit = normal / sqrt(area);
        let mut height = (p - a).dot(unit);
        let mut unit = unit;
        if height < 0.0 {
            (height, unit) = (-height, -unit);
        }
        let speed = d.dot(unit);
        if speed < 0.0 && height >= radius - 1e-5 {
            let time = ((height - radius) / -speed).max(0.0);
            if time <= limit {
                let touch = p + d * time - unit * radius;
                if inside(touch, a, b, c, normal) {
                    // Nothing on the edges or corners can come before the face.
                    return Some((time, touch));
                }
            }
        }
    }
    let dd = d.dot(d);
    if dd <= 1e-20 {
        return None;
    }
    // The edges: a cylinder of `radius` round each.
    for (e0, e1) in [(a, b), (b, c), (c, a)] {
        let edge = e1 - e0;
        let m = p - e0;
        let (ee, ed, em) = (edge.dot(edge), edge.dot(d), edge.dot(m));
        let qa = ee * dd - ed * ed;
        if qa <= 1e-12 * ee * dd {
            // Moving along the edge: its ends (the corners) are met first.
            continue;
        }
        let qb = ee * m.dot(d) - em * ed;
        let qc = ee * (m.dot(m) - rr) - em * em;
        let disc = qb * qb - qa * qc;
        if qb >= 0.0 || disc < 0.0 {
            continue;
        }
        let time = (-qb - sqrt(disc)) / qa;
        if !(-1e-6..=limit).contains(&time) {
            continue;
        }
        let time = time.max(0.0);
        let s = (em + time * ed) / ee;
        if (0.0..=1.0).contains(&s) {
            limit = time;
            best = Some((time, e0 + edge * s));
        }
    }
    // The corners: a ball of `radius` round each.
    for corner in [a, b, c] {
        let m = p - corner;
        let qb = m.dot(d);
        let qc = m.dot(m) - rr;
        let disc = qb * qb - dd * qc;
        if qb >= 0.0 || disc < 0.0 {
            continue;
        }
        let time = (-qb - sqrt(disc)) / dd;
        if (-1e-6..=limit).contains(&time) {
            limit = time.max(0.0);
            best = Some((limit, corner));
        }
    }
    best
}

/// Whether an upright capsule (a ball, with `half` 0) that moves from `from` to `to`
/// certainly stays clear of the triangle, because it stays on one side of its plane, more
/// than a millimetre off. The full question costs 30 times as much, and most triangles
/// near a character are the floor it walks along, two millimetres under it.
#[inline]
fn keeps_off(from: Vec3A, to: Vec3A, radius: f32, half: f32, [a, b, c]: [Vec3A; 3]) -> bool {
    let (ab, ac) = (b - a, c - a);
    let normal = ab.cross(ac);
    let area = normal.length_squared();
    // (A sliver's direction is not known well enough to tell.)
    if area <= 1e-4 * ab.length_squared() * ac.length_squared() {
        return false;
    }
    let reach = (radius + 0.001) * sqrt(area) + half * normal.y.abs();
    let (start, end) = ((from - a).dot(normal), (to - a).dot(normal));
    (start > reach && end > reach) || (start < -reach && end < -reach)
}

/// The usual case of [`capsule_triangle`], found out for a tenth of its price: a capsule
/// that starts clear of a floor or a ceiling and comes down (or up) on the middle of it.
/// The time of the touch, or `None` if that is not what happens, and the whole question
/// has to be asked. (With the point that is touched.)
///
/// Of the eight triangles there, only the one stretched towards the capsule can then be
/// touched first: the others lie behind its plane, and near it only at its edges, which
/// must be 2 cm away. So the time is the one that triangle gives, by the same function.
#[inline]
fn onto_face(
    p: Vec3A,
    d: Vec3A,
    radius: f32,
    half: f32,
    [a, b, c]: [Vec3A; 3],
    limit: f32,
) -> Option<(f32, Vec3A)> {
    /// How far inside every edge the touch must be, metres.
    const MARGIN: f32 = 0.02;
    let (ab, ac) = (b - a, c - a);
    let normal = ab.cross(ac);
    let area = normal.length_squared();
    // Level enough (30° from upright or more), and no sliver.
    if normal.y * normal.y < 0.25 * area || area <= 1e-4 * ab.length_squared() * ac.length_squared()
    {
        return None;
    }
    let length = sqrt(area);
    let height = (p - a).dot(normal);
    // On the triangle's front, or on its back; clear of it, and coming nearer.
    let side = if height > 0.0 { 1.0 } else { -1.0 };
    if height * side <= (radius + 0.001) * length + half * normal.y.abs()
        || d.dot(normal) * side >= 0.0
    {
        return None;
    }
    let up = Vec3A::Y * if normal.y * side > 0.0 { half } else { -half };
    let face = [a + up, b + up, c + up];
    let (time, touch) = moving_ball_triangle(p, d, radius, face, limit)?;
    let within = |from: Vec3A, to: Vec3A| {
        let edge = to - from;
        edge.cross(touch - from).dot(normal) >= MARGIN * length * sqrt(edge.length_squared())
    };
    if !(within(face[0], face[1]) && within(face[1], face[2]) && within(face[2], face[0])) {
        return None;
    }
    // (As the whole question finds it.)
    let (at, up) = (p + d * time, Vec3A::Y * half);
    let (_, _, on_triangle) = segment_triangle(at - up, at + up, [a, b, c]);
    Some((time, on_triangle))
}

/// Whether an upright capsule that moves straight up or down by `d` passes the triangle by,
/// with half a millimetre to spare: all it goes through is a longer capsule, so one
/// distance says so.
#[inline(never)]
#[optimize(speed)]
fn beside(p: Vec3A, d: Vec3A, radius: f32, half: f32, triangle: [Vec3A; 3]) -> bool {
    let (low, high) = (d.y.min(0.0) - half, d.y.max(0.0) + half);
    let (distance, ..) = segment_triangle(p + Vec3A::Y * low, p + Vec3A::Y * high, triangle);
    distance > (radius + 0.0005) * (radius + 0.0005)
}

/// [`ball_triangle`] for an upright capsule of `half` height: the capsule touches the
/// triangle when its middle point, as a ball, touches the triangle stretched up and
/// down by `half` (a prism of five faces, as eight triangles).
#[inline]
fn capsule_triangle(
    p: Vec3A,
    d: Vec3A,
    radius: f32,
    half: f32,
    [a, b, c]: [Vec3A; 3],
    limit: f32,
) -> Option<(f32, Vec3A)> {
    let up = Vec3A::Y * half;
    let (distance, on_segment, on_triangle) = segment_triangle(p - up, p + up, [a, b, c]);
    if distance < radius * radius {
        let out = if distance > 1e-12 {
            on_segment - on_triangle
        } else {
            (b - a).cross(c - a) * -(b - a).cross(c - a).dot(d).signum()
        };
        return (out.dot(d) < 0.0).then_some((0.0, on_triangle));
    }
    let faces = [
        [a + up, b + up, c + up],
        [a - up, b - up, c - up],
        [a - up, b - up, b + up],
        [a - up, b + up, a + up],
        [b - up, c - up, c + up],
        [b - up, c + up, b + up],
        [c - up, a - up, a + up],
        [c - up, a + up, c + up],
    ];
    let mut best: Option<f32> = None;
    let mut limit = limit;
    for face in faces {
        if let Some((time, _)) = moving_ball_triangle(p, d, radius, face, limit) {
            limit = time;
            best = Some(time);
        }
    }
    // The point of the real triangle that is touched: the one nearest the capsule then.
    let time = best?;
    let at = p + d * time;
    let (_, _, on_triangle) = segment_triangle(at - up, at + up, [a, b, c]);
    Some((time, on_triangle))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]) -> [[Vec3; 3]; 2] {
        let [a, b, c, d] = [a, b, c, d].map(Vec3::from);
        [[a, b, c], [a, c, d]]
    }

    /// A 40 m floor at height 0, a wall at z = -5 (3 m tall, 0 thick), a box pillar
    /// 1 m across at x = 6, z = 0 (2 m tall), and a step 0.3 m high from z = 5 to 10.
    fn yard() -> Collision {
        let mut t = Vec::new();
        t.extend(face(
            [-20.0, 0.0, 20.0],
            [20.0, 0.0, 20.0],
            [20.0, 0.0, -20.0],
            [-20.0, 0.0, -20.0],
        ));
        t.extend(face(
            [-20.0, 0.0, -5.0],
            [20.0, 0.0, -5.0],
            [20.0, 3.0, -5.0],
            [-20.0, 3.0, -5.0],
        ));
        // Pillar: four sides.
        let (x0, x1, z0, z1, h) = (5.5, 6.5, -0.5, 0.5, 2.0);
        t.extend(face([x0, 0.0, z1], [x1, 0.0, z1], [x1, h, z1], [x0, h, z1]));
        t.extend(face([x1, 0.0, z1], [x1, 0.0, z0], [x1, h, z0], [x1, h, z1]));
        t.extend(face([x1, 0.0, z0], [x0, 0.0, z0], [x0, h, z0], [x1, h, z0]));
        t.extend(face([x0, 0.0, z0], [x0, 0.0, z1], [x0, h, z1], [x0, h, z0]));
        // Step: its riser facing -z at z = 5, and its top.
        t.extend(face(
            [4.0, 0.0, 5.0],
            [-4.0, 0.0, 5.0],
            [-4.0, 0.3, 5.0],
            [4.0, 0.3, 5.0],
        ));
        t.extend(face(
            [-4.0, 0.3, 5.0],
            [-4.0, 0.3, 10.0],
            [4.0, 0.3, 10.0],
            [4.0, 0.3, 5.0],
        ));
        Collision::from_triangles(t)
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-3
    }

    #[test]
    fn a_ball_stops_at_a_wall() {
        let yard = yard();
        let hit = yard
            .sweep_ball(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, -10.0), 0.5)
            .unwrap();
        assert!((hit.distance - 4.5).abs() < 1e-3, "{hit:?}");
        assert!((hit.time - 0.45).abs() < 1e-4);
        assert!(close(hit.centre, Vec3::new(0.0, 1.0, -4.5)), "{hit:?}");
        assert!(close(hit.point, Vec3::new(0.0, 1.0, -5.0)));
        assert!(close(hit.normal, Vec3::Z));
        // From behind it faces the other way.
        let back = yard
            .sweep_ball(Vec3::new(0.0, 1.0, -9.0), Vec3::new(0.0, 1.0, 0.0), 0.5)
            .unwrap();
        assert!(close(back.centre, Vec3::new(0.0, 1.0, -5.5)) && close(back.normal, -Vec3::Z));
        // Over the top of the wall: past it, though the ball's bottom clears it by 0.1 m.
        assert_eq!(
            yard.sweep_ball(Vec3::new(0.0, 3.6, 0.0), Vec3::new(0.0, 3.6, -10.0), 0.5),
            None
        );
        // Grazing it: the ball's bottom meets the wall's top edge.
        let edge = yard
            .sweep_ball(Vec3::new(0.0, 3.4, 0.0), Vec3::new(0.0, 3.4, -10.0), 0.5)
            .unwrap();
        assert!(
            (edge.point - Vec3::new(0.0, 3.0, -5.0)).length() < 1e-3,
            "{edge:?}"
        );
        let expected_z = -5.0 + sqrt(0.25 - 0.16);
        assert!((edge.centre.z - expected_z).abs() < 1e-3, "{edge:?}");
    }

    #[test]
    fn a_fast_ball_does_not_pass_through() {
        let yard = yard();
        // 200 m in one move, through a wall of no thickness.
        let hit = yard
            .sweep_ball(Vec3::new(0.0, 1.0, 15.0), Vec3::new(0.0, 1.0, -185.0), 0.1)
            .unwrap();
        assert!((hit.centre.z - (-4.9)).abs() < 1e-3, "{hit:?}");
    }

    #[test]
    fn a_ball_meets_the_corner_of_a_pillar() {
        let yard = yard();
        // Aimed past the pillar's corner at (5.5, -0.5): the side of the ball catches it.
        let hit = yard
            .sweep_ball(Vec3::new(0.0, 1.0, -0.9), Vec3::new(10.0, 1.0, -0.9), 0.5)
            .unwrap();
        assert!(
            (hit.point - Vec3::new(5.5, 1.0, -0.5)).length() < 1e-3,
            "{hit:?}"
        );
        assert!((hit.centre.distance(hit.point) - 0.5).abs() < 1e-3);
        assert!(hit.normal.z < 0.0 && hit.normal.x < 0.0, "{hit:?}");
        // Further off it passes.
        assert_eq!(
            yard.sweep_ball(Vec3::new(0.0, 1.0, -1.1), Vec3::new(10.0, 1.0, -1.1), 0.5),
            None
        );
    }

    #[test]
    fn a_ball_on_the_floor_rolls_but_does_not_sink() {
        let yard = yard();
        // Resting on the floor (a hair into it): along it is free, down is not.
        let resting = Vec3::new(-10.0, 0.4999, 0.0);
        assert_eq!(yard.sweep_ball(resting, resting + Vec3::X * 3.0, 0.5), None);
        let down = yard.sweep_ball(resting, resting - Vec3::Y, 0.5).unwrap();
        assert_eq!(down.time, 0.0);
        assert!(close(down.normal, Vec3::Y));
        // Lifted off it: free.
        assert_eq!(yard.sweep_ball(resting, resting + Vec3::Y, 0.5), None);
        // Falling onto it.
        let fall = yard
            .sweep_ball(Vec3::new(-10.0, 5.0, 0.0), Vec3::new(-10.0, -5.0, 0.0), 0.5)
            .unwrap();
        assert!((fall.centre.y - 0.5).abs() < 1e-4 && close(fall.normal, Vec3::Y));
    }

    #[test]
    fn a_capsule_meets_a_step_with_its_bottom() {
        let yard = yard();
        // A capsule 1.8 m tall (radius 0.3, half height 0.6) standing on the floor:
        // its middle is 0.9 m up. Walking at the step, its rounded bottom meets the
        // riser's top edge.
        let from = Vec3::new(0.0, 0.9, 2.0);
        let hit = yard
            .sweep_capsule(from, from + Vec3::Z * 5.0, 0.3, 0.6)
            .unwrap();
        // The bottom ball's middle is 0.3 up and its edge reaches the riser at z = 5.
        assert!((hit.centre.z - 4.7).abs() < 1e-3, "{hit:?}");
        assert!(close(hit.normal, -Vec3::Z), "{hit:?}");
        assert!(hit.point.z == 5.0 && hit.point.y <= 0.3 + 1e-4);
        // A ball at the capsule's middle passes over the step.
        assert_eq!(yard.sweep_ball(from, from + Vec3::Z * 5.0, 0.3), None);
        // Against the wall, the capsule's whole side touches it.
        let wall = yard
            .sweep_capsule(
                Vec3::new(0.0, 0.9, 0.0),
                Vec3::new(0.0, 0.9, -10.0),
                0.3,
                0.6,
            )
            .unwrap();
        assert!((wall.centre.z + 4.7).abs() < 1e-3 && close(wall.normal, Vec3::Z));
        // Stood up under a beam: the capsule overlaps it, a ball at its feet does not.
        let mut beam = Vec::new();
        beam.extend(face(
            [-2.0, 1.5, 1.0],
            [2.0, 1.5, 1.0],
            [2.0, 1.5, -1.0],
            [-2.0, 1.5, -1.0],
        ));
        let beam = Collision::from_triangles(beam);
        assert!(beam.overlap_capsule(Vec3::new(0.0, 0.9, 0.0), 0.3, 0.6));
        assert!(!beam.overlap_capsule(Vec3::new(0.0, 0.6, 0.0), 0.3, 0.3));
        assert!(!beam.overlap_ball(Vec3::new(0.0, 0.3, 0.0), 0.3));
        // Rising into it.
        let rise = beam
            .sweep_capsule(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 2.0, 0.0), 0.3, 0.6)
            .unwrap();
        assert!(
            (rise.centre.y - 0.6).abs() < 1e-3 && close(rise.normal, -Vec3::Y),
            "{rise:?}"
        );
    }

    #[test]
    fn the_nearest_surface_and_overlaps() {
        let yard = yard();
        let near = yard.closest_point(Vec3::new(0.0, 1.5, -4.0), 2.0).unwrap();
        assert!(close(near.point, Vec3::new(0.0, 1.5, -5.0)) && (near.distance - 1.0).abs() < 1e-4);
        assert!(close(near.normal, Vec3::Z));
        assert_eq!(yard.closest_point(Vec3::new(0.0, 10.0, 0.0), 2.0), None);
        let mut list = Vec::new();
        // In the corner between the wall and the floor: both, and nothing else.
        yard.overlap_ball_into(Vec3::new(15.0, 0.3, -4.7), 0.5, &mut list);
        assert_eq!(list.len(), 2, "{list:?}");
        for &number in &list {
            let [a, b, c] = yard.triangle(number).unwrap();
            assert!(a.y == 0.0 || a.z == -5.0 || b.z == -5.0 || c.z == -5.0);
        }
        assert!(yard.overlap_ball(Vec3::new(15.0, 0.3, -4.7), 0.5));
        assert!(!yard.overlap_ball(Vec3::new(15.0, 1.0, -3.0), 0.5));
        assert!(yard.triangle(9999).is_none());
    }

    #[test]
    fn stats_count_the_work() {
        let yard = yard();
        let before = CollisionStats::total();
        yard.sweep_ball(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, -10.0), 0.5);
        yard.ground(Vec3::new(0.0, 1.0, 0.0), 0.3);
        let work = CollisionStats::total().since(before);
        assert!(
            work.queries >= 2 && work.cells >= 2 && work.triangles >= 2,
            "{work:?}"
        );
    }

    #[test]
    fn a_cell_of_its_own() {
        // Triangles 1.2 m across: the suggestion rounds up to 1.5 m.
        let mut small = Vec::new();
        for i in 0..20 {
            let x = i as f32 * 1.2;
            small.extend(face(
                [x, 0.0, 1.2],
                [x + 1.2, 0.0, 1.2],
                [x + 1.2, 0.0, 0.0],
                [x, 0.0, 0.0],
            ));
        }
        assert_eq!(Collision::suggested_cell(&small), 1.5);
        let grid = Collision::from_triangles_with_cell(small.clone(), 1.5);
        assert_eq!(grid.cell_size(), 1.5);
        assert_eq!(grid.size, (17, 1));
        // The answers are the same as with 4 m cells.
        let usual = Collision::from_triangles(small);
        for x in [0.1, 3.3, 7.9, 12.0, 23.9] {
            let p = Vec3::new(x, 1.0, 0.6);
            assert_eq!(grid.ground(p, 0.3), usual.ground(p, 0.3));
            assert_eq!(
                grid.ray(p, Vec3::new(0.3, -1.0, 0.1), 5.0),
                usual.ray(p, Vec3::new(0.3, -1.0, 0.1), 5.0)
            );
            assert_eq!(
                grid.sweep_ball(p, p - Vec3::Y * 2.0, 0.3),
                usual.sweep_ball(p, p - Vec3::Y * 2.0, 0.3)
            );
        }
        // Nonsense falls back to 4 m; too small is kept at half a metre.
        assert_eq!(
            Collision::from_triangles_with_cell(Vec::new(), f32::NAN).cell_size(),
            4.0
        );
        assert_eq!(
            Collision::from_triangles_with_cell(Vec::new(), 0.1).cell_size(),
            4.0
        );
        assert_eq!(
            Collision::from_triangles_with_cell(Vec::new(), 100.0).cell_size(),
            32.0
        );
        assert_eq!(Collision::suggested_cell(&[]), 4.0);
    }

    /// Not a check: the same questions against a level's collision with 4 m cells and
    /// with the converter's cell, for docs/collision.md. Give the converted `COL_` files:
    /// `COLLISION_BENCH=a.scn:b.scn cargo test -p bevy_ps2 --release -- --ignored
    /// --nocapture cell_sizes`
    #[test]
    #[ignore]
    fn cell_sizes() {
        let Ok(files) = std::env::var("COLLISION_BENCH") else {
            std::println!("COLLISION_BENCH is not set: nothing to measure");
            return;
        };
        for path in files.split(':') {
            let bytes = std::fs::read(path).expect("a converted COL_ file");
            let (triangles, chosen) = crate::scene::collision_file(&bytes).unwrap();
            let chosen = chosen.unwrap_or_else(|| Collision::suggested_cell(&triangles));
            std::println!(
                "\n{path}: {} triangles; converter's cell {chosen} m (suggested at run time: {} m)",
                triangles.len(),
                Collision::suggested_cell(&triangles)
            );
            let grids = [
                Collision::from_triangles(triangles.clone()),
                Collision::from_triangles_with_cell(triangles.clone(), chosen),
            ];
            // The questions: everywhere over the level, from a fixed scramble.
            let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for t in &triangles {
                low = low.min(t[0].min(t[1]).min(t[2]));
                high = high.max(t[0].max(t[1]).max(t[2]));
            }
            let mut seed = 5u32;
            let mut random = move || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 8) as f32 / (1 << 24) as f32
            };
            let mut points = Vec::new();
            for _ in 0..2000 {
                let (x, z) = (
                    low.x + random() * (high.x - low.x),
                    low.z + random() * (high.z - low.z),
                );
                let p = Vec3::new(x, high.y + 1.0, z);
                // On the ground where there is some.
                let y = grids[0].ground(p, 0.0).unwrap_or(low.y);
                let turn = random() * core::f32::consts::TAU;
                let flat = Vec3::new(ps2_rt::float::cos(turn), 0.0, ps2_rt::float::sin(turn));
                points.push((Vec3::new(x, y, z), flat));
            }
            std::println!(
                "| question | cell | memory | cells mean / most | triangles mean / most | PC time |"
            );
            std::println!("|---|---|---|---|---|---|");
            type Ask = fn(&Collision, Vec3, Vec3) -> u32;
            let questions: [(&str, Ask); 6] = [
                ("ground", |c, p, _| {
                    c.ground(p + Vec3::Y, 0.3).is_some() as u32
                }),
                ("push_out", |c, p, _| {
                    (c.push_out(p + Vec3::Y * 0.65, 0.35).x > 0.0) as u32
                }),
                ("steep ray (8 m down)", |c, p, _| {
                    c.ray(p + Vec3::Y * 8.0, -Vec3::Y, 10.0).is_some() as u32
                }),
                ("flat ray (16 m)", |c, p, f| {
                    c.ray(p + Vec3::Y * 1.0, f, 16.0).is_some() as u32
                }),
                ("ball sweep (0.35, 0.5 m)", |c, p, f| {
                    c.sweep_ball(p + Vec3::Y * 0.6, p + Vec3::Y * 0.6 + f * 0.5, 0.35)
                        .is_some() as u32
                }),
                ("capsule sweep (0.35 / 0.55, 0.5 m)", |c, p, f| {
                    c.sweep_capsule(p + Vec3::Y * 0.95, p + Vec3::Y * 0.95 + f * 0.5, 0.35, 0.55)
                        .is_some() as u32
                }),
            ];
            for (name, ask) in questions {
                let mut answers = [0u32; 2];
                for (which, grid) in grids.iter().enumerate() {
                    let (mut cells, mut tris, mut most_cells, mut most_tris) =
                        (0u64, 0u64, 0u32, 0u32);
                    for &(p, f) in &points {
                        let before = CollisionStats::total();
                        answers[which] += ask(grid, p, f);
                        let work = CollisionStats::total().since(before);
                        (cells, tris) = (cells + work.cells as u64, tris + work.triangles as u64);
                        most_cells = most_cells.max(work.cells);
                        most_tris = most_tris.max(work.triangles);
                    }
                    let rounds = 20;
                    let start = std::time::Instant::now();
                    let mut sum = 0;
                    for _ in 0..rounds {
                        for &(p, f) in &points {
                            sum += ask(grid, core::hint::black_box(p), f);
                        }
                    }
                    core::hint::black_box(sum);
                    let nanos = start.elapsed().as_nanos() as f64 / (rounds * points.len()) as f64;
                    let memory = grid.cells.len() * 12
                        + grid.cells.iter().map(|c| c.len() * 2).sum::<usize>()
                        + grid.triangles.len() * 36;
                    let n = points.len() as f64;
                    std::println!(
                        "| {name} | {} m | {:.1} KiB | {:.1} / {most_cells} | {:.1} / {most_tris} | {:.2} µs |",
                        grid.cell,
                        memory as f64 / 1024.0,
                        cells as f64 / n,
                        tris as f64 / n,
                        nanos / 1000.0
                    );
                }
                // Both grids give the same answers.
                assert_eq!(answers[0], answers[1], "{name}");
            }
        }
    }

    /// The slow and sure answer: every triangle, each tried in full.
    fn slow_sweep(triangles: &[[Vec3; 3]], from: Vec3, to: Vec3, r: f32, half: f32) -> Option<f32> {
        let (p, d) = (Vec3A::from(from), Vec3A::from(to - from));
        triangles
            .iter()
            .filter_map(|t| {
                let t = t.map(Vec3A::from);
                if half == 0.0 {
                    ball_triangle(p, d, r, t, 1.0)
                } else {
                    capsule_triangle(p, d, r, half, t, 1.0)
                }
            })
            .map(|(time, _)| time)
            .min_by(f32::total_cmp)
    }

    /// The least distance from an upright capsule at `centre` to any triangle.
    fn gap(triangles: &[[Vec3; 3]], centre: Vec3, half: f32) -> f32 {
        let c = Vec3A::from(centre);
        let up = Vec3A::Y * half;
        triangles
            .iter()
            .map(|t| sqrt(segment_triangle(c - up, c + up, t.map(Vec3A::from)).0))
            .fold(f32::MAX, f32::min)
    }

    /// Sweeps agree with trying every triangle, and the shape never goes into a
    /// surface before the time they give, nor misses one they let it pass.
    #[test]
    fn sweeps_agree_with_brute_force() {
        let mut seed = 99u32;
        let mut random = move |span: f32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1 << 24) as f32 * span
        };
        let mut triangles = Vec::new();
        for _ in 0..200 {
            let at = Vec3::new(random(40.0) - 20.0, random(3.0), random(40.0) - 20.0);
            let (b, c) = (
                Vec3::new(random(4.0) - 2.0, random(3.0) - 1.5, random(4.0) - 2.0),
                Vec3::new(random(4.0) - 2.0, random(3.0) - 1.5, random(4.0) - 2.0),
            );
            triangles.push([at, at + b, at + c]);
        }
        let level = Collision::from_triangles(triangles.clone());
        let small = Collision::from_triangles_with_cell(triangles.clone(), 1.0);
        let mut hits = 0;
        for round in 0..400 {
            let half = if round % 2 == 0 { 0.0 } else { random(0.8) };
            let r = 0.1 + random(0.5);
            let from = Vec3::new(random(50.0) - 25.0, random(4.0), random(50.0) - 25.0);
            let to = from + Vec3::new(random(12.0) - 6.0, random(2.0) - 1.0, random(12.0) - 6.0);
            if gap(&triangles, from, half) < r {
                continue;
            }
            let slow = slow_sweep(&triangles, from, to, r, half);
            for grid in [&level, &small] {
                let fast = grid.sweep_capsule(from, to, r, half).map(|hit| hit.time);
                assert_eq!(fast, slow, "{from:?} to {to:?} r {r} half {half}");
            }
            let end = slow.unwrap_or(1.0);
            // Up to the touch, never inside anything.
            for step in 0..=50 {
                let at = from + (to - from) * (end * step as f32 / 50.0);
                assert!(
                    gap(&triangles, at, half) > r - 1e-3,
                    "{from:?} to {to:?} at {step}"
                );
            }
            if let Some(time) = slow {
                hits += 1;
                let at = from + (to - from) * time;
                assert!(
                    (gap(&triangles, at, half) - r).abs() < 2e-3,
                    "{from:?} to {to:?}"
                );
            }
        }
        assert!(hits > 60, "only {hits} hits");
    }

    /// What `keeps_off` leaves out, the full question finds no touch with either: many
    /// moves, most of them close along a triangle's plane.
    #[test]
    fn what_keeps_off_does_not_touch() {
        let mut rng = crate::Rng::new(7);
        let mut left_out = 0;
        for _ in 0..200_000 {
            let mut point = |size: f32| {
                Vec3A::new(
                    rng.range(-size, size),
                    rng.range(-size, size),
                    rng.range(-size, size),
                )
            };
            let far = point(400.0);
            let [a, b, c] = [point(4.0), point(4.0), point(4.0)].map(|p| p + far);
            let normal = (b - a).cross(c - a).normalize_or_zero();
            let (over, turn) = (point(1.0).x.abs(), point(1.0));
            let (radius, half) = (0.1 + turn.y.abs() * 0.4, (turn.z * 0.8).max(0.0));
            // Just off the plane, by up to 4 mm more or less than it reaches.
            let reach = radius + half * normal.y.abs() + 0.004 * turn.x;
            let from = a + (b - a) * over + (c - a) * point(1.0).y + normal * reach;
            let along = point(0.5);
            let along = along - normal * along.dot(normal) * if over < 0.8 { 1.0 } else { 0.0 };
            if keeps_off(from, from + along, radius, half, [a, b, c]) {
                left_out += 1;
                let touch = if half == 0.0 {
                    ball_triangle(from, along, radius, [a, b, c], 1.0)
                } else {
                    capsule_triangle(from, along, radius, half, [a, b, c], 1.0)
                };
                assert!(
                    touch.is_none(),
                    "{from} {along} {radius} {half} {a} {b} {c}"
                );
            }
        }
        assert!(left_out > 20_000, "{left_out}");
    }

    /// `onto_face` says what the whole question says, to the last bit: capsules that come
    /// down on and up at triangles of all sizes and slopes, far from the level's middle.
    #[test]
    fn onto_a_face_is_what_all_the_faces_say() {
        /// [`capsule_triangle`] without the short way.
        fn whole(
            p: Vec3A,
            d: Vec3A,
            radius: f32,
            half: f32,
            [a, b, c]: [Vec3A; 3],
            limit: f32,
        ) -> Option<f32> {
            let up = Vec3A::Y * half;
            if segment_triangle(p - up, p + up, [a, b, c]).0 < radius * radius {
                return Some(-1.0);
            }
            let faces = [
                [a + up, b + up, c + up],
                [a - up, b - up, c - up],
                [a - up, b - up, b + up],
                [a - up, b + up, a + up],
                [b - up, c - up, c + up],
                [b - up, c + up, b + up],
                [c - up, a - up, a + up],
                [c - up, a + up, c + up],
            ];
            let mut best = None;
            let mut limit = limit;
            for face in faces {
                if let Some((time, _)) = moving_ball_triangle(p, d, radius, face, limit) {
                    limit = time;
                    best = Some(time);
                }
            }
            best
        }
        let mut rng = crate::Rng::new(11);
        let mut found = 0;
        for round in 0..300_000 {
            let mut point = |across: f32, high: f32| {
                Vec3A::new(
                    rng.range(-across, across),
                    rng.range(-high, high),
                    rng.range(-across, across),
                )
            };
            let far = point(300.0, 40.0);
            let size = [0.3, 2.0, 8.0][round % 3];
            let [a, b, c] = [0; 3].map(|_| far + point(size, size * 0.4));
            let shape = point(1.0, 1.0);
            let (radius, half) = (0.1 + shape.x.abs() * 0.4, 0.05 + shape.y.abs() * 0.8);
            let over = (a + b + c) / 3.0 + point(size * 0.5, 0.0);
            let above = (radius + half + 0.01 + shape.z.abs() * 0.5)
                * if shape.z > 0.0 { 1.0 } else { -1.0 };
            let p = over + Vec3A::Y * above * 1.3;
            let d = point(0.1, 0.05) - Vec3A::Y * above;
            if let Some((time, _)) = onto_face(p, d, radius, half, [a, b, c], 1.0) {
                found += 1;
                assert_eq!(
                    Some(time.to_bits()),
                    whole(p, d, radius, half, [a, b, c], 1.0).map(f32::to_bits),
                    "{p} {d} {radius} {half} {a} {b} {c}"
                );
            }
        }
        assert!(found > 30_000, "{found}");
    }

    /// A capsule moved straight up and down over a bumpy ground with walls and slivers,
    /// asked of the level, gives to the last bit what asking every triangle the whole
    /// question gives, the first of two equal ones included.
    #[test]
    fn up_and_down_is_what_every_triangle_says() {
        let mut rng = crate::Rng::new(5);
        let mut triangles = Vec::new();
        let height = |x: i32, z: i32| ((x * 7 + z * 13) % 5) as f32 * 0.12 * (x > 0) as u32 as f32;
        for x in -8..8 {
            for z in -8..8 {
                let at = |x: i32, z: i32| Vec3::new(x as f32 * 0.7, height(x, z), z as f32 * 0.7);
                triangles.push([at(x, z), at(x, z + 1), at(x + 1, z + 1)]);
                triangles.push([at(x, z), at(x + 1, z + 1), at(x + 1, z)]);
            }
        }
        for _ in 0..40 {
            let mut point = |size: f32| {
                Vec3::new(
                    rng.range(-size, size),
                    rng.range(-size, size),
                    rng.range(-size, size),
                )
            };
            let at = point(5.0);
            triangles.push([at, at + point(1.0), at + point(1.0)]);
        }
        let level = Collision::from_triangles(triangles);
        let mut hits = 0;
        for round in 0..20_000 {
            let mut from = Vec3::new(
                rng.range(-5.0, 5.0),
                rng.range(0.0, 3.0),
                rng.range(-5.0, 5.0),
            );
            // (On the corners and seams too.)
            if round % 4 == 0 {
                from.x = (from.x / 0.7).round() * 0.7;
            }
            let (radius, half) = (rng.range(0.1, 0.5), rng.range(0.1, 0.7));
            let to = from + Vec3::Y * rng.range(-2.0, 2.0);
            let (p, d) = (Vec3A::from(from), Vec3A::from(to) - Vec3A::from(from));
            let mut best: Option<(f32, Vec3A, usize)> = None;
            let reach = Vec3A::new(radius, radius + half, radius);
            let rect = level
                .rect(p.min(p + d) - reach, p.max(p + d) + reach)
                .unwrap();
            level.visit(rect, |number, corners| {
                let limit = best.map_or(1.0, |(time, ..)| time);
                if let Some((time, point)) = capsule_triangle(p, d, radius, half, corners, limit)
                    && best.is_none_or(|(known, ..)| time < known)
                {
                    best = Some((time, point, number));
                }
                true
            });
            let hit = level.sweep_capsule(from, to, radius, half);
            assert_eq!(
                hit.map(|hit| (hit.time.to_bits(), hit.point, hit.triangle)),
                best.map(|(time, point, number)| (time.to_bits(), Vec3::from(point), number)),
                "{from} {to} {radius} {half}"
            );
            hits += hit.is_some() as u32;
        }
        assert!(hits > 5_000, "{hits}");
    }
}
