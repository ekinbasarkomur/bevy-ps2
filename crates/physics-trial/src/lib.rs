//! One small game for comparing physics engines on the console: a walled yard, boxes and
//! balls dropped into it, and a heavier ball the player rolls through them.
//!
//! The game ([`run`]) knows no engine. It talks to a [`Backend`]: build a world from a
//! ground mesh and a list of bodies, step it, read where each body is, push one. Each
//! `examples/trial-*` is this game with one back end. The project's own prototype engine
//! is in [`own`]; the others live in their examples, next to the dependency they need.
//!
//! Everything the scene is made of comes from integers ([`ground`], [`bodies`]), so every
//! engine on every platform starts from the same numbers. See `docs/physics-trial.md`.
#![no_std]
// For `own`: its square root is one raw instruction on the console, `core`'s elsewhere.
#![cfg_attr(target_arch = "mips64", feature(asm_experimental_arch))]
#![cfg_attr(not(target_arch = "mips64"), feature(core_float_math))]
extern crate alloc;
use alloc::vec::Vec;

mod game;
// The prototype is kept as the report measured it, lint findings included.
#[allow(clippy::question_mark, clippy::needless_range_loop)]
pub mod own;

pub use game::run;

/// What an engine must do to run the game.
///
/// Bodies are known by their place in the list given to [`Backend::build`].
pub trait Backend: Send + Sync + 'static {
    /// Shown on screen and in the log.
    const NAME: &'static str;

    /// A world with the ground as a static triangle mesh and one dynamic body per entry.
    fn build(ground: &Ground, bodies: &[BodySpec]) -> Self;

    /// Advances the world by `dt` seconds, with the engine's default solver settings.
    fn step(&mut self, dt: f32);

    /// Where a body's centre is.
    fn position(&self, body: usize) -> [f32; 3];

    /// How a body is turned: a quaternion as x, y, z, w.
    fn rotation(&self, body: usize) -> [f32; 4];

    /// Adds to a body's velocity, in metres a second, and wakes it if it sleeps.
    fn add_velocity(&mut self, body: usize, change: [f32; 3]);

    /// Bodies the engine is still simulating: not asleep.
    fn awake(&self) -> usize;
}

/// The yard's ground and walls: corners, and triangles as three corner numbers each,
/// anticlockwise seen from the side bodies are on.
pub struct Ground {
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// A cube: half its side.
    Box {
        half: f32,
    },
    Ball {
        radius: f32,
    },
}

/// One dynamic body at the start.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BodySpec {
    pub shape: Shape,
    pub at: [f32; 3],
    /// Kilograms.
    pub mass: f32,
}

/// The yard is a square this many metres on a side, centred on the origin.
pub const YARD: u32 = 12;
/// Half of [`YARD`]: the walls stand at x = ±6 and z = ±6.
pub const HALF_YARD: f32 = 6.0;
/// The walls reach from under the ground to this height.
pub const WALL_TOP: f32 = 4.0;
/// Half the side of a box, and the radius of a ball.
pub const HALF_BOX: f32 = 0.25;
pub const BALL: f32 = 0.25;
/// The player's ball is larger and heavier than the rest.
pub const PLAYER_BALL: f32 = 0.35;
pub const PLAYER_MASS: f32 = 4.0;
/// The body counts L1 and R1 step through. The player's ball comes on top of each.
pub const COUNTS: [usize; 4] = [10, 25, 50, 100];

/// The same integer hash as `experiments/common` of the physics report.
fn hash(x: u32, z: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ z.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// The yard: ground corners 1 m apart with bumps of 0 to 0.3 m (288 triangles), and four
/// walls of 1 m wide strips (96 triangles), all facing inwards and upwards.
pub fn ground() -> Ground {
    let side = YARD + 1;
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for z in 0..side {
        for x in 0..side {
            let height = (hash(x, z) % 308) as f32 / 1024.0;
            vertices.push([x as f32 - HALF_YARD, height, z as f32 - HALF_YARD]);
        }
    }
    for z in 0..YARD {
        for x in 0..YARD {
            let a = z * side + x;
            let (b, c, d) = (a + 1, a + side, a + side + 1);
            // Anticlockwise seen from above.
            triangles.push([a, c, b]);
            triangles.push([b, c, d]);
        }
    }
    // Walls: along each side, a strip from below the ground to WALL_TOP. `along` walks
    // the side so that the inside of the yard is on the left of the walk.
    let corners: [([f32; 2], [f32; 2]); 4] = [
        ([-HALF_YARD, HALF_YARD], [1.0, 0.0]), // near side (z = +6), walking +x
        ([HALF_YARD, HALF_YARD], [0.0, -1.0]), // right side (x = +6), walking -z
        ([HALF_YARD, -HALF_YARD], [-1.0, 0.0]), // far side (z = -6), walking -x
        ([-HALF_YARD, -HALF_YARD], [0.0, 1.0]), // left side (x = -6), walking +z
    ];
    for (from, along) in corners {
        let first = vertices.len() as u32;
        for i in 0..side {
            let (x, z) = (from[0] + along[0] * i as f32, from[1] + along[1] * i as f32);
            vertices.push([x, -0.5, z]);
            vertices.push([x, WALL_TOP, z]);
        }
        for i in 0..YARD {
            let low = first + 2 * i;
            let (high, next_low, next_high) = (low + 1, low + 2, low + 3);
            // Anticlockwise seen from inside the yard.
            triangles.push([low, next_high, next_low]);
            triangles.push([low, high, next_high]);
        }
    }
    Ground {
        vertices,
        triangles,
    }
}

/// `count` boxes and balls, half and half, then the player's ball as the last entry.
///
/// The first half is a stack in the middle (three by three, level on level, each a little
/// off centre so that it topples); the rest is scattered over the yard, one to a
/// 1.2 m square.
pub fn bodies(count: usize) -> Vec<BodySpec> {
    let stacked = count - count / 2;
    let mut list = Vec::with_capacity(count + 1);
    for i in 0..count {
        let n = i as u32;
        let shape = if i % 2 == 0 {
            Shape::Box { half: HALF_BOX }
        } else {
            Shape::Ball { radius: BALL }
        };
        let at = if i < stacked {
            let (column, level) = (n % 9, n / 9);
            let lean = (hash(n, 7) % 64) as f32 / 1024.0;
            [
                (column % 3) as f32 * 0.6 - 0.6 + lean,
                1.0 + level as f32 * 0.6,
                (column / 3) as f32 * 0.6 - 0.6 - lean,
            ]
        } else {
            // 9 by 9 squares without the 3 by 3 in the middle, where the stack is: 72
            // places, visited in an order that spreads a few bodies over the whole yard.
            let (column, row) = square(((i - stacked) as u32 * 37) % 72);
            [
                column as f32 * 1.2 - 4.8,
                1.0 + (hash(n, 3) % 512) as f32 / 1024.0,
                row as f32 * 1.2 - 4.8,
            ]
        };
        list.push(BodySpec {
            shape,
            at,
            mass: 1.0,
        });
    }
    list.push(BodySpec {
        shape: Shape::Ball {
            radius: PLAYER_BALL,
        },
        at: [0.6, 1.0, 5.4],
        mass: PLAYER_MASS,
    });
    list
}

/// The `place`-th of the 72 squares that are not under the stack, as column and row.
fn square(place: u32) -> (u32, u32) {
    let mut left = place;
    for s in 0..81 {
        let (column, row) = (s % 9, s / 9);
        if (3..6).contains(&column) && (3..6).contains(&row) {
            continue;
        }
        if left == 0 {
            return (column, row);
        }
        left -= 1;
    }
    (0, 0)
}

/// FNV-1a over the bit patterns of `values`, as in `experiments/common`.
pub fn checksum(values: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in values {
        for byte in v.to_bits().to_le_bytes() {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_yard_faces_inwards_and_upwards() {
        let ground = ground();
        assert_eq!(ground.triangles.len(), 288 + 96);
        for t in &ground.triangles {
            let [a, b, c] = t.map(|i| ground.vertices[i as usize]);
            let (u, v) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
            );
            let normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            // Towards a point high above the middle of the yard.
            let inwards = [-a[0], 50.0 - a[1], -a[2]];
            let facing = normal[0] * inwards[0] + normal[1] * inwards[1] + normal[2] * inwards[2];
            assert!(facing > 0.0, "{t:?} faces out");
        }
    }

    #[test]
    fn bodies_start_apart_and_inside() {
        for count in COUNTS {
            let list = bodies(count);
            assert_eq!(list.len(), count + 1);
            let reach = |b: &BodySpec| match b.shape {
                Shape::Box { half } => half,
                Shape::Ball { radius } => radius,
            };
            for (i, a) in list.iter().enumerate() {
                assert!(
                    a.at[0].abs() + reach(a) < HALF_YARD && a.at[2].abs() + reach(a) < HALF_YARD
                );
                assert!(a.at[1] - reach(a) > 0.31, "above the highest bump");
                for b in &list[i + 1..] {
                    // Apart along at least one axis (boxes start unturned).
                    let apart = (0..3).any(|k| (a.at[k] - b.at[k]).abs() >= reach(a) + reach(b));
                    assert!(apart, "{count}: {:?} and {:?} overlap", a.at, b.at);
                }
            }
        }
    }
}
