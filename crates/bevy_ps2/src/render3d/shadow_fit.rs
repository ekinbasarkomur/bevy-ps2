//! A blob shadow that follows the ground: [`BlobShadow::fitted`](super::BlobShadow).
//!
//! The plain shadow is one flat disc on the floor under the entity's middle. This one
//! asks for the floor's height at eight points of the rim as well. Where the rim is on
//! the same slope as the middle the disc simply lies on it. Where it is not (a ledge, a
//! step, the foot of a ramp) two more questions along that spoke find how far out the
//! middle's floor goes, and the disc is drawn in pieces: the inside up to there, and the
//! part beyond on its own floor, if that has one.
//!
//! Nothing here touches the mesh loop: the pieces are cut to the view and handed to the
//! graphics chip by functions of this module's own.
use super::{NOWHERE, PLANES, Plane, Point, Polygon, SHADOW_LIFT, SHADOW_NEARER, on_screen};
use bevy_math::{Mat4, Vec3};
use ps2_gs::{Packet, Screen};

/// Spokes of a fitted shadow: the rim is asked about at this many points.
pub(crate) const SPOKES: usize = 8;

/// The spokes' directions on the ground: (x, z), an eighth of a turn apart.
const SPOKE: [(f32, f32); SPOKES] = {
    let d = core::f32::consts::FRAC_1_SQRT_2;
    [
        (1.0, 0.0),
        (d, d),
        (0.0, 1.0),
        (-d, d),
        (-1.0, 0.0),
        (-d, -d),
        (0.0, -1.0),
        (d, -d),
    ]
};

/// How far from the middle's own slope a point of the ground may be and still count as
/// on it: this many metres, plus this share of its distance from the middle.
const LEVEL: f32 = 0.03;
const LEVEL_SHARE: f32 = 0.05;

/// One spoke of a fitted shadow, from the middle to the rim. Distances along it are
/// shares of the radius (0 the middle, 1 the rim).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spoke {
    /// The farthest point asked about that is on the middle's floor, and its height.
    /// (1 for a rim that is on it; 0 when not even the nearest point asked about was.)
    inner: f32,
    inner_height: f32,
    /// The nearest point asked about that is not, and the height of the ground there
    /// (`None`: there is none, or none within reach). Equal to `inner` for a whole spoke.
    outer: f32,
    outer_height: Option<f32>,
    /// The ground's height at the rim.
    rim_height: Option<f32>,
    /// The ground between `inner` and `outer` is a crease, not a drop: no steeper than
    /// one in one, so the shadow runs on across it.
    joined: bool,
    /// The ground from `outer` to the rim is one floor: the shadow can lie on it.
    beyond: bool,
}

/// A [`BlobShadow`](super::BlobShadow) laid over the ground for this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fan {
    /// The middle, on the ground.
    centre: Vec3,
    radius: f32,
    /// The entity's own height: the farther below it a piece of ground is, the fainter
    /// the shadow on it.
    top: f32,
    /// The alpha a shadow has right under the entity (the graphics chip's scale: 128 is
    /// black), and the height below the entity at which it has faded away.
    alpha: f32,
    reach: f32,
    spokes: [Spoke; SPOKES],
}

/// A corner of a piece of shadow: where it is in the world, and its alpha.
pub(crate) type Corner = (Vec3, f32);

/// Lays a shadow over the ground under `position`.
///
/// `floor` is the ground under the middle: its height and the direction it faces
/// (length 1). `ground` says how high the ground is under any other point, or `None`
/// over a hole. It is asked 8 times on open ground and 2 more times for each spoke that
/// leaves the middle's floor: 24 at most.
pub(crate) fn fit(
    position: Vec3,
    radius: f32,
    (alpha, reach): (f32, f32),
    floor: (f32, Vec3),
    ground: &mut dyn FnMut(Vec3) -> Option<f32>,
) -> Fan {
    let (height, normal) = floor;
    let spokes = SPOKE.map(|(x, z)| {
        // The ground's height `share` of the way out along this spoke, and whether that
        // is where the middle's own slope would be.
        let mut ask = |share: f32| {
            let (dx, dz) = (x * radius * share, z * radius * share);
            let found = ground(Vec3::new(position.x + dx, position.y, position.z + dz));
            let expected = height - (normal.x * dx + normal.z * dz) / normal.y.max(1e-3);
            let close = LEVEL + LEVEL_SHARE * radius * share;
            let level = found.is_some_and(|found| (found - expected).abs() <= close);
            (found, level)
        };
        let (rim_height, level) = ask(1.0);
        if level {
            let rim = rim_height.unwrap_or(height);
            return Spoke {
                inner: 1.0,
                inner_height: rim,
                outer: 1.0,
                outer_height: rim_height,
                rim_height,
                joined: true,
                beyond: true,
            };
        }
        // The rim has left the middle's floor. Halve the way twice to find where.
        let (mut inner, mut inner_height) = (0.0, height);
        let (mut outer, mut outer_height) = (1.0, rim_height);
        let (mut share, mut step) = (0.5, 0.25);
        for _ in 0..2 {
            let (found, level) = ask(share);
            if level {
                (inner, inner_height) = (share, found.unwrap_or(height));
                share += step;
            } else {
                (outer, outer_height) = (share, found);
                share -= step;
            }
            step /= 2.0;
        }
        // A crease in the ground (the foot of a ramp), or a drop (a step, a ledge)?
        let joined =
            outer_height.is_some_and(|h| (h - inner_height).abs() <= (outer - inner) * radius);
        // The same question for the ground from there to the rim.
        let beyond = outer_height
            .zip(rim_height)
            .is_some_and(|(near, far)| (near - far).abs() <= (1.0 - outer) * radius + LEVEL);
        Spoke {
            inner,
            inner_height,
            outer,
            outer_height,
            rim_height,
            joined,
            beyond,
        }
    });
    Fan {
        centre: Vec3::new(position.x, height, position.z),
        radius,
        top: position.y,
        alpha,
        reach,
        spokes,
    }
}

impl Fan {
    /// A corner `share` of the way out along spoke `spoke`, on ground of this height:
    /// lifted a hair off it, darkest in the middle and under the entity, clear at the
    /// rim and `reach` below the entity.
    fn corner(&self, spoke: usize, share: f32, height: f32) -> Corner {
        let (x, z) = SPOKE[spoke];
        let out = self.radius * share;
        let at = Vec3::new(
            self.centre.x + x * out,
            height + SHADOW_LIFT,
            self.centre.z + z * out,
        );
        let below = (self.top - height).max(0.0);
        let near = (1.0 - below / self.reach.max(1e-3)).clamp(0.0, 1.0);
        (at, (self.alpha * near).min(128.0) * (1.0 - share))
    }

    /// Hands every piece of the shadow to `piece`, as triangles: 8 on open ground, 40
    /// at the very most.
    pub(crate) fn triangles(&self, piece: &mut dyn FnMut([Corner; 3])) {
        let middle = (
            self.centre + Vec3::Y * SHADOW_LIFT,
            self.corner(0, 0.0, self.centre.y).1,
        );
        for a in 0..SPOKES {
            let b = (a + 1) % SPOKES;
            let (one, two) = (&self.spokes[a], &self.spokes[b]);
            // The inside, on the middle's floor: from the middle to where each spoke
            // leaves that floor.
            let inner = [
                self.corner(a, one.inner, one.inner_height),
                self.corner(b, two.inner, two.inner_height),
            ];
            if one.inner > 0.0 && two.inner > 0.0 {
                piece([middle, inner[0], inner[1]]);
            }
            // Where the ground beyond starts. Below the middle's floor (a step down)
            // it starts under that floor's edge, which hides the overlap; above it
            // (a step up) only where the upper floor is known to be.
            let start = |spoke: &Spoke| match spoke.outer_height {
                Some(height) if !spoke.joined && height < spoke.inner_height => spoke.inner,
                _ => spoke.outer,
            };
            let outer = [
                self.corner(a, start(one), one.outer_height.unwrap_or(one.inner_height)),
                self.corner(b, start(two), two.outer_height.unwrap_or(two.inner_height)),
            ];
            // Across a crease: the band between the two.
            if one.joined && two.joined {
                if one.outer > one.inner {
                    piece([inner[0], outer[0], outer[1]]);
                }
                if two.outer > two.inner {
                    piece([inner[0], outer[1], inner[1]]);
                }
            }
            // Beyond: out to the rim, if both spokes found one floor there and it is
            // the same floor (rims no farther apart in height than along the ground).
            let (Some(rim_one), Some(rim_two)) = (one.rim_height, two.rim_height) else {
                continue;
            };
            let same_floor = one.joined == two.joined
                && (one.joined || (rim_one - rim_two).abs() <= self.radius * 0.77);
            if one.beyond && two.beyond && same_floor {
                let rim = [self.corner(a, 1.0, rim_one), self.corner(b, 1.0, rim_two)];
                if start(one) < 1.0 {
                    piece([outer[0], rim[0], rim[1]]);
                }
                if start(two) < 1.0 {
                    piece([outer[0], rim[1], outer[1]]);
                }
            }
        }
    }
}

/// Draws a fitted shadow: each piece cut to the view and mixed over the picture.
/// Returns the number of triangles. Expects what [`draw_shadows`](super::draw_shadows)
/// has set up (no alpha test, depth writing off).
#[inline(never)]
pub(crate) fn draw(screen: &Screen, packet: &mut Packet, fan: &Fan, to_clip: Mat4) -> u32 {
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    let mut drawn = 0;
    fan.triangles(&mut |corners| {
        // A piece on ground too far below the entity is clear all over: not drawn.
        if corners.iter().all(|(_, alpha)| *alpha < 0.5) {
            return;
        }
        // The corner's alpha travels where a mesh's corner has its red.
        let [a, b, c] = corners.map(|(at, alpha)| Point {
            clip: to_clip * at.extend(1.0),
            extra: [alpha, 0.0, 0.0, 0.0, 0.0],
        });
        let mut polygon = Polygon::triangle(a, b, c);
        for plane in PLANES {
            if polygon.corners[..polygon.len]
                .iter()
                .any(|corner| plane.dot(corner.clip) < 0.0)
            {
                polygon = cut(&polygon, plane);
            }
        }
        let corner = |point: Point| {
            let mut corner = on_screen(
                Point {
                    extra: [0.0; 5],
                    ..point
                },
                (point.extra[0] + 0.5) as u8,
                half_w,
                half_h,
            );
            corner.depth = (corner.depth + SHADOW_NEARER).min(65535);
            corner
        };
        for i in 1..polygon.len.saturating_sub(1) {
            let corners = [
                corner(polygon.corners[0]),
                corner(polygon.corners[i]),
                corner(polygon.corners[i + 1]),
            ];
            triangle(screen, packet, corners);
            drawn += 1;
        }
    });
    drawn
}

/// One see-through triangle of a shadow, to the graphics chip. (A function of the
/// shadows' own, kept out of line: the meshes' drawing stays the only code built
/// around its own call.)
#[inline(never)]
fn triangle(screen: &Screen, packet: &mut Packet, corners: [ps2_gs::Corner; 3]) {
    screen.triangle_3d_shaded(packet, corners, false, true);
}

/// Keeps the part of a shadow's polygon on the positive side of `plane`. (The same
/// steps as the meshes' own cutting, written out again here: a second caller of that
/// one would stop the compiler building it into the mesh loop, which costs the console
/// time on every mesh at the edge of the view.)
#[inline(never)]
fn cut(polygon: &Polygon, plane: Plane) -> Polygon {
    let mut out = Polygon {
        corners: [NOWHERE; 9],
        len: 0,
    };
    let mut push = |corner: Point| {
        if out.len < out.corners.len() {
            out.corners[out.len] = corner;
            out.len += 1;
        }
    };
    for i in 0..polygon.len {
        let (from, to) = (polygon.corners[i], polygon.corners[(i + 1) % polygon.len]);
        let (d_from, d_to) = (plane.dot(from.clip), plane.dot(to.clip));
        if d_from >= 0.0 {
            push(from);
        }
        if (d_from >= 0.0) != (d_to >= 0.0) {
            let t = d_from / (d_from - d_to);
            // Only the alpha travels with a shadow's corner.
            let alpha = from.extra[0] + (to.extra[0] - from.extra[0]) * t;
            push(Point {
                clip: from.clip + (to.clip - from.clip) * t,
                extra: [alpha, 0.0, 0.0, 0.0, 0.0],
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    const RADIUS: f32 = 0.6;

    /// A shadow of radius 0.6 under an entity 1 m above the origin, over this ground.
    /// Returns its triangles and how often the ground was asked about.
    fn shadow(slope: Vec3, ground: impl Fn(f32, f32) -> Option<f32>) -> (Vec<[Corner; 3]>, usize) {
        let mut asked = 0;
        let height = ground(0.0, 0.0).expect("ground under the middle");
        let fan = fit(
            Vec3::new(0.0, 1.0, 0.0),
            RADIUS,
            (100.0, 4.0),
            (height, slope.normalize()),
            &mut |point| {
                asked += 1;
                ground(point.x, point.z)
            },
        );
        let mut triangles = Vec::new();
        fan.triangles(&mut |triangle| triangles.push(triangle));
        (triangles, asked)
    }

    fn corners(triangles: &[[Corner; 3]]) -> impl Iterator<Item = Corner> + '_ {
        triangles.iter().flatten().copied()
    }

    /// The area of the triangles seen from above.
    fn area(triangles: &[[Corner; 3]]) -> f32 {
        triangles
            .iter()
            .map(|[a, b, c]| {
                let (ab, ac) = (b.0 - a.0, c.0 - a.0);
                (ab.x * ac.z - ab.z * ac.x).abs() / 2.0
            })
            .sum()
    }

    #[test]
    fn on_open_ground_it_is_a_fan_of_eight() {
        let (triangles, asked) = shadow(Vec3::Y, |_, _| Some(0.0));
        assert_eq!((triangles.len(), asked), (8, 8));
        // An octagon in the rim: 2 * sqrt(2) * r².
        assert!((area(&triangles) - 2.828 * RADIUS * RADIUS).abs() < 1e-3);
        for (at, alpha) in corners(&triangles) {
            assert!((at.y - SHADOW_LIFT).abs() < 1e-6);
            let out = (at.x * at.x + at.z * at.z).sqrt() / RADIUS;
            // 100 under the entity, three quarters of that from 1 m up with a reach
            // of 4 m; clear at the rim.
            assert!(
                (alpha - 75.0 * (1.0 - out)).abs() < 1e-3,
                "{alpha} at {out}"
            );
        }
    }

    #[test]
    fn it_lies_on_a_slope() {
        // A ramp rising 1 in 2 towards +x.
        let (triangles, asked) = shadow(Vec3::new(-0.5, 1.0, 0.0), |x, _| Some(0.5 * x));
        assert_eq!((triangles.len(), asked), (8, 8));
        for (at, _) in corners(&triangles) {
            assert!((at.y - (0.5 * at.x + SHADOW_LIFT)).abs() < 1e-5);
        }
    }

    #[test]
    fn it_is_cut_at_a_ledge() {
        // The floor ends 0.25 m ahead (+x); nothing below.
        let floor = |x: f32, _: f32| (x <= 0.25).then_some(0.0);
        let (triangles, asked) = shadow(Vec3::Y, floor);
        // Three spokes reach over the edge: two more questions each.
        assert_eq!(asked, 8 + 3 * 2);
        assert!(!triangles.is_empty());
        let farthest = corners(&triangles).map(|(at, _)| at.x).fold(-9.0, f32::max);
        // Nothing hangs over the drop, and the shadow comes within a quarter of its
        // radius of the edge.
        assert!(
            farthest <= 0.25 && farthest >= 0.25 - RADIUS / 4.0,
            "{farthest}"
        );
        // Behind the entity it is whole.
        let back = corners(&triangles).map(|(at, _)| at.x).fold(9.0, f32::min);
        assert!((back + RADIUS).abs() < 1e-5);
        // Where it is cut it is not clear, as the rim is: it ends as a hard edge.
        assert!(corners(&triangles).any(|(at, alpha)| at.x > 0.1 && alpha > 15.0));
    }

    #[test]
    fn it_steps_down_a_stair() {
        // A step down of 0.3 m, 0.25 m ahead.
        let stair = |x: f32, _: f32| Some(if x <= 0.25 { 0.0 } else { -0.3 });
        let (triangles, _) = shadow(Vec3::Y, stair);
        let (upper, lower): (Vec<_>, Vec<_>) = triangles
            .iter()
            .partition(|triangle| triangle[0].0.y > -0.1);
        assert!(!upper.is_empty() && !lower.is_empty());
        // Every triangle lies flat on one of the two treads: none slopes between them.
        for triangle in &triangles {
            let level = if triangle[0].0.y > -0.1 { 0.0 } else { -0.3 };
            for (at, _) in triangle {
                assert!((at.y - (level + SHADOW_LIFT)).abs() < 1e-5, "{triangle:?}");
            }
        }
        // The upper piece stops at the edge; the lower one reaches the rim.
        assert!(corners(&upper).all(|(at, _)| at.x <= 0.25));
        assert!(corners(&lower).any(|(at, _)| (at.x - RADIUS).abs() < 1e-5));
        // The lower tread is farther below the entity: its shadow is fainter there
        // than the same spot of a shadow on level ground would be.
        let (flat, _) = shadow(Vec3::Y, |_, _| Some(0.0));
        let darkest = |triangles: &[[Corner; 3]]| {
            corners(triangles)
                .filter(|(at, _)| at.x > 0.4)
                .map(|(_, alpha)| alpha)
                .fold(0.0, f32::max)
        };
        assert!(darkest(&lower) <= darkest(&flat));
    }

    #[test]
    fn it_stops_at_a_step_up_and_goes_on_on_top() {
        // A step up of 0.3 m, 0.25 m ahead.
        let stair = |x: f32, _: f32| Some(if x <= 0.25 { 0.0 } else { 0.3 });
        let (triangles, _) = shadow(Vec3::Y, stair);
        for (at, _) in corners(&triangles) {
            // On top of the step only past its edge: nothing floats in front of it.
            if at.y > 0.1 {
                assert!(at.x > 0.25, "{at:?}");
                assert!((at.y - (0.3 + SHADOW_LIFT)).abs() < 1e-5);
            } else {
                assert!(at.x <= 0.25, "{at:?}");
            }
        }
        assert!(corners(&triangles).any(|(at, _)| at.y > 0.1));
    }

    #[test]
    fn it_runs_on_across_the_foot_of_a_ramp() {
        // Level ground that turns into a ramp (1 in 2) 0.2 m ahead.
        let ramp = |x: f32, _: f32| Some(if x <= 0.2 { 0.0 } else { (x - 0.2) * 0.5 });
        let (triangles, _) = shadow(Vec3::Y, ramp);
        // Nearly all of the octagon is there: no gap at the crease.
        let whole = 2.828 * RADIUS * RADIUS;
        assert!(area(&triangles) > whole * 0.97, "{}", area(&triangles));
        // And every corner is on the ground.
        for (at, _) in corners(&triangles) {
            let ground = ramp(at.x, at.z).unwrap() + SHADOW_LIFT;
            assert!((at.y - ground).abs() < 1e-4, "{at:?}");
        }
    }

    #[test]
    fn the_ground_is_asked_about_24_times_at_most() {
        // A pillar's top, smaller than the shadow: every spoke leaves it.
        let pillar = |x: f32, z: f32| (x.abs() < 0.1 && z.abs() < 0.1).then_some(0.0);
        let (triangles, asked) = shadow(Vec3::Y, pillar);
        assert_eq!(asked, 24);
        // No spoke found the pillar's top anywhere it asked: nothing to draw.
        assert!(triangles.is_empty());
    }

    #[test]
    fn cutting_keeps_the_near_side_and_the_alpha_along_the_edge() {
        let point = |x: f32, alpha: f32| Point {
            clip: bevy_math::Vec4::new(x, 0.0, 0.0, 1.0),
            extra: [alpha, 0.0, 0.0, 0.0, 0.0],
        };
        let polygon = Polygon::triangle(point(-2.0, 0.0), point(0.0, 100.0), point(0.0, 100.0));
        // Keep x >= -1.
        let kept = cut(&polygon, bevy_math::Vec4::new(1.0, 0.0, 0.0, 1.0));
        assert_eq!(kept.len, 4);
        // The same answer as the meshes' own cutting.
        let theirs = polygon.cut(bevy_math::Vec4::new(1.0, 0.0, 0.0, 1.0));
        assert_eq!(theirs.len, kept.len);
        for (ours, theirs) in kept.corners.iter().zip(&theirs.corners) {
            assert_eq!(ours.clip, theirs.clip);
            assert_eq!(ours.extra[0], theirs.extra[0]);
        }
        assert!(
            kept.corners[..4]
                .iter()
                .any(|c| c.clip.x == -1.0 && c.extra[0] == 50.0)
        );
    }
}
