//! The circuit: a closed loop of road on flat ground.
//!
//! The road's centre line comes from the level: one `Waypoint` object per short straight
//! piece, placed in Blender (see `art/`). Cars and the computer drivers only ever ask three things of it:
//! which piece am I on, how far am I from the centre, and which way does the road go.
use alloc::vec::Vec;
use bevy_math::Vec2;

/// Width of the road in metres.
pub const WIDTH: f32 = 9.0;
/// How far from the centre line a car can get before an invisible wall turns it back.
pub const LIMIT: f32 = 16.0;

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

impl Track {
    /// A circuit from the points of its centre line, in order round the loop: the
    /// level's `Waypoint` objects.
    pub fn from_centres(centres: Vec<Vec2>) -> Track {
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
