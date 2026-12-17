//! The circuit: a closed loop of road on flat ground.
//!
//! The road's centre line is a smooth curve through a handful of control points, cut into
//! short straight pieces. Cars and the computer drivers only ever ask three things of it:
//! which piece am I on, how far am I from the centre, and which way does the road go.
use alloc::vec::Vec;
use bevy_math::Vec2;

/// Width of the road in metres.
pub const WIDTH: f32 = 9.0;
/// How far from the centre line a car can get before an invisible wall turns it back.
pub const LIMIT: f32 = 16.0;

/// The control points of the circuit, in metres on the ground (x, z).
const CONTROL: [(f32, f32); 11] = [
    (0.0, 0.0),
    (45.0, 0.0),
    (78.0, 12.0),
    (88.0, 40.0),
    (70.0, 62.0),
    (42.0, 54.0),
    (26.0, 72.0),
    (-6.0, 78.0),
    (-34.0, 60.0),
    (-40.0, 30.0),
    (-22.0, 8.0),
];
/// Straight pieces per control point.
const PIECES: usize = 6;

/// One short straight piece of the road.
#[derive(Clone, Copy)]
pub struct Piece {
    /// Where the piece starts, on the centre line.
    pub centre: Vec2,
    /// Unit vector along the road.
    pub along: Vec2,
    /// Unit vector to the left of the road.
    pub left: Vec2,
    /// How sharply the road turns here: the angle to the next piece, in radians.
    pub bend: f32,
}

pub struct Track {
    pub pieces: Vec<Piece>,
}

/// A point on the smooth curve through `p1` and `p2` (Catmull-Rom), at `t` in 0..1.
fn curve(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let (t2, t3) = (t * t, t * t * t);
    (p1 * 2.0
        + (p2 - p0) * t
        + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2
        + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * t3)
        * 0.5
}

impl Track {
    pub fn new() -> Track {
        let n = CONTROL.len();
        let control = |i: usize| Vec2::new(CONTROL[i % n].0, CONTROL[i % n].1);
        let mut centres = Vec::new();
        for i in 0..n {
            for step in 0..PIECES {
                let t = step as f32 / PIECES as f32;
                centres.push(curve(
                    control(i + n - 1),
                    control(i),
                    control(i + 1),
                    control(i + 2),
                    t,
                ));
            }
        }
        let count = centres.len();
        let along = |i: usize| (centres[(i + 1) % count] - centres[i % count]).normalize();
        let pieces = (0..count)
            .map(|i| {
                let (a, next) = (along(i), along(i + 1));
                Piece {
                    centre: centres[i],
                    along: a,
                    left: Vec2::new(a.y, -a.x),
                    bend: a.angle_to(next).abs(),
                }
            })
            .collect();
        Track { pieces }
    }

    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    pub fn piece(&self, index: usize) -> &Piece {
        &self.pieces[index % self.pieces.len()]
    }

    /// The piece nearest to `position`, looking only a little around `last` (where the car
    /// was a moment ago), so a car cannot "jump" to another part of the circuit.
    pub fn nearest(&self, position: Vec2, last: usize) -> usize {
        let count = self.len();
        let mut best = (last, f32::MAX);
        for offset in 0..8 {
            let index = (last + count - 2 + offset) % count;
            let distance = (position - self.pieces[index].centre).length_squared();
            if distance < best.1 {
                best = (index, distance);
            }
        }
        best.0
    }

    /// How far `position` is to the left (+) or right (−) of the centre line at `piece`.
    pub fn offset(&self, position: Vec2, piece: usize) -> f32 {
        let p = self.piece(piece);
        (position - p.centre).dot(p.left)
    }

    /// The sharpest bend among the next `ahead` pieces.
    pub fn bend_ahead(&self, piece: usize, ahead: usize) -> f32 {
        (0..ahead)
            .map(|i| self.piece(piece + i).bend)
            .fold(0.0, f32::max)
    }
}
