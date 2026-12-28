//! Finding the triangles of a mesh that the main CPU has to cut.
//!
//! A mesh at the edge of the view has a few triangles that really cross an edge, and many
//! that do not: the vector unit draws those, or nothing does, because they are out of
//! view. To find the few, not every triangle needs to be looked at. The first time a mesh
//! needs cutting, its triangles are divided into runs of [`RUN`] that lie close together,
//! each with the box that holds its corners, and the runs into groups of [`GROUP`], each
//! with a box of its own. From then on the boxes are tested first, and only a run whose
//! box can hold a triangle to cut is gone through; and a plane that a box is certainly
//! inside of is not tested again for anything in the box.
//!
//! What comes out is, triangle for triangle and in the same order, what testing every
//! corner of the mesh gives: a run is left out only where that test is certain to have
//! left out each of its triangles, with room for the rounding of either sum.
//!
//! The sums here and in the cutting itself are written with [`ps2_rt::float`]: written
//! with `+` and `*` they took the console some three times as long. Where a product's
//! last bit reaches the picture, its factors stand in the order the compiler had them in
//! before (`docs/vu0.md` says why that matters there).
use super::{BAND, Mesh, NEAR_SAFE, PLANES};
use alloc::vec::Vec;
use bevy_math::{Mat4, Vec3, Vec4};
use ps2_rt::float::{add, mul, sub};

/// How many triangles share a box.
const RUN: usize = 8;
/// How many runs share a larger box.
const GROUP: usize = 8;

/// The box that holds the corners of some triangles: its middle, and how far it reaches from
/// there along each axis.
#[derive(Clone, Copy)]
struct Bounds {
    middle: Vec3,
    reach: Vec3,
}

/// Marks, in a corner's bits, one that is not safely inside near or the sides.
const UNSAFE: u8 = 1 << 7;
/// Marks a corner that has been moved and tested in this mesh.
const DONE: u8 = 1 << 6;
/// The bits that name a cutting plane, in the order of [`PLANES`].
const BEYOND: u8 = 0b11_1111;

/// In a mask of what to test: the four sides; a hair behind near, which goes with near.
const SIDES: u8 = 0b11_1100;
const HAIR: u8 = 1 << 6;
/// Marks a triangle to look at, with the mask of what to test its corners for.
const LOOK: u8 = 1 << 7;

/// What the renderer calls here, through pointers that [`Meshes::add`](super::Meshes::add)
/// leaves with the meshes: a game that never adds one has none of this in its program.
#[derive(Clone, Copy)]
pub(super) struct Tools {
    /// [`Mesh::prepare_for_cutting`].
    pub prepare: fn(&mut Mesh, &mut usize),
    /// [`View::keep`].
    pub keep: fn(&View, &[u128]) -> Vec<u128>,
    /// [`Finder::find`].
    pub find: fn(&mut Finder, &Mesh, &View, Vec3, bool),
}

pub(super) const TOOLS: Tools = Tools {
    prepare: Mesh::prepare_for_cutting,
    keep: View::keep,
    find: Finder::find,
};

/// What [`Finder::find`] works in, kept from mesh to mesh for its memory.
#[derive(Default)]
pub(super) struct Finder {
    /// Each corner of the mesh in clip space; only those marked `DONE` are this mesh's.
    clip: Vec<Vec4>,
    /// For each corner, the planes it is beyond, and the two marks above.
    bits: Vec<u8>,
    /// For each triangle of the mesh, 0 if it is in a run left out, and otherwise `LOOK`
    /// and what to test. (Going through these instead of the runs keeps the mesh's order.)
    marks: Vec<u8>,
    /// The triangles that must be cut or drawn here, in the mesh's order.
    pub(super) found: Vec<Found>,
}

/// A triangle for the CPU to draw.
#[derive(Clone, Copy)]
pub(super) struct Found {
    /// Its number in the mesh.
    pub triangle: u32,
    /// Whether its front is seen.
    pub front: bool,
    /// The planes (bits in the order of [`PLANES`]) that some corner is beyond.
    pub crossed: u8,
}

/// The view, as a mesh is tested against it.
pub(super) struct View {
    /// From the mesh's space to the vector unit's clip space.
    pub to_clip: Mat4,
    /// Which of [`PLANES`] the mesh's ball reaches.
    pub reach: [bool; 6],
    /// Whether the vector unit draws the triangles that are safely inside.
    pub shared: bool,
}

/// 1 if `v` is below zero. (Read off the number's bits, without a jump: the same answer
/// as `v < 0.0` for every number, both zeros included.)
#[inline(always)]
fn below(v: f32) -> u8 {
    (v.to_bits() > 0x8000_0000) as u8
}

/// `a.dot(b)`.
#[inline(always)]
fn dot3(a: Vec3, b: Vec3) -> f32 {
    add(add(mul(a.x, b.x), mul(a.y, b.y)), mul(a.z, b.z))
}

/// `a.dot(b)`.
#[inline(always)]
pub(super) fn dot4(a: Vec4, b: Vec4) -> f32 {
    add(dot3(a.truncate(), b.truncate()), mul(a.w, b.w))
}

/// Once so many triangles have been divided into runs in a frame, no further mesh is until
/// the next: a level that comes into view must not cost one frame all of it.
const A_FRAME: usize = 256;

impl Mesh {
    /// Puts boxes round the triangles for finding the ones to cut, once. Costs five and a
    /// half bytes a triangle. `divided`: how many triangles this was done to this frame;
    /// after [`A_FRAME`] a mesh has to wait, and until then every triangle of it is
    /// tested: the same are found.
    #[optimize(size)]
    fn prepare_for_cutting(&mut self, divided: &mut usize) {
        let count = self.triangles.len();
        if self.runs.is_empty() && *divided < A_FRAME && Runs::suit(count) {
            *divided += count;
            self.runs = Runs::new(self);
        }
    }
}

impl View {
    /// Moves a corner into clip space, and tests it: which of the planes in `tests` it is
    /// beyond (the products with [`PLANES`], less their terms that are zero), and whether
    /// it is `UNSAFE`: beyond a side, or in front of (or a hair behind) the near distance.
    #[inline(never)]
    #[optimize(speed)]
    fn bits(&self, tests: u8, at: Vec3, clip: &mut Vec4) -> u8 {
        *clip = ps2_rt::vu0::mat4_mul_vec4(&self.to_clip, at.extend(1.0));
        let [x, y, z, w] = clip.to_array();
        let mut bits = 0;
        if tests & 1 != 0 {
            bits |= below(add(z, w));
        }
        if tests & HAIR != 0 {
            bits |= below(add(z, mul(w, NEAR_SAFE))) << 7;
        }
        if tests & 2 != 0 {
            bits |= below(sub(w, z)) << 1;
        }
        if tests & SIDES != 0 {
            let side = mul(w, BAND);
            let mut beyond = 0;
            if tests & 1 << 2 != 0 {
                beyond |= below(add(x, side)) << 2;
            }
            if tests & 1 << 3 != 0 {
                beyond |= below(sub(side, x)) << 3;
            }
            if tests & 1 << 4 != 0 {
                beyond |= below(add(y, side)) << 4;
            }
            if tests & 1 << 5 != 0 {
                beyond |= below(sub(side, y)) << 5;
            }
            if beyond != 0 {
                bits |= beyond | UNSAFE;
            }
        }
        bits
    }

    /// Of a bent mesh's triangles, in the vector unit's layout, those that
    /// [`Finder::find`] will look at twice: not beyond one plane, and not safely inside.
    #[optimize(speed)]
    fn keep(&self, corners: &[u128]) -> Vec<u128> {
        let tests = self.tests();
        let mut kept = Vec::new();
        for triangle in corners.as_chunks::<9>().0 {
            let mut clip = Vec4::ZERO;
            let bits = [0, 3, 6].map(|at| {
                let corner = ps2_gs::vu1::corner_position(&triangle[at..]);
                self.bits(tests, corner.into(), &mut clip)
            });
            if !self.skipped(bits) {
                kept.extend_from_slice(triangle);
            }
        }
        kept
    }

    /// Whether a triangle with corners of these bits needs nothing from the CPU: all
    /// three beyond the same plane, so that nothing of it is in view; or all safely
    /// inside, so that the vector unit has drawn it.
    #[inline(always)]
    fn skipped(&self, [a, b, c]: [u8; 3]) -> bool {
        a & b & c & BEYOND != 0 || self.shared && (a | b | c) & UNSAFE == 0
    }

    /// Everything there is to test for: the planes in reach, and `HAIR` with near.
    fn tests(&self) -> u8 {
        let reach = (0..6).fold(0, |bits, n| bits | (self.reach[n] as u8) << n);
        reach | (reach & 1) << 6
    }
}

/// A plane in a mesh's own space, for testing boxes.
#[derive(Clone, Copy)]
struct Side {
    /// A point `p` is `towards · p + offset` inside of it.
    towards: Vec3,
    /// `towards` without its signs.
    along: Vec3,
    offset: f32,
    /// More than rounding can add up to, here and in the test of a single corner.
    slack: f32,
}

impl Side {
    const NONE: Side = Side {
        towards: Vec3::ZERO,
        along: Vec3::ZERO,
        offset: 0.0,
        slack: 0.0,
    };

    /// `plane` as the mesh sees it. `most`: for each of x, y, z and w in clip space, the
    /// largest that the terms of a corner's sum can come to, all with the same sign.
    #[inline(never)]
    #[optimize(size)]
    fn new(plane: Vec4, to_clip: &Mat4, most: Vec4) -> Side {
        // What a step along each of the mesh's axes adds to a corner's distance.
        let towards = Vec3::new(
            dot4(plane, to_clip.x_axis),
            dot4(plane, to_clip.y_axis),
            dot4(plane, to_clip.z_axis),
        );
        Side {
            towards,
            along: towards.abs(),
            offset: dot4(plane, to_clip.w_axis),
            // Moving and testing a corner rounds eight times, each time by less than 2^-22
            // of the largest it can come to; the plane, the box and its test add fewer
            // than 16 more.
            slack: mul(dot4(plane.abs(), most), 1.0 / (1 << 17) as f32),
        }
    }

    /// Whether every corner in the box is certainly beyond this plane, and whether every
    /// one is certainly not.
    #[inline(always)]
    fn test(&self, bounds: &Bounds) -> (bool, bool) {
        let middle = add(dot3(self.towards, bounds.middle), self.offset);
        let reach = add(dot3(self.along, bounds.reach), self.slack);
        (add(middle, reach) < 0.0, sub(middle, reach) > 0.0)
    }
}

/// The lowest and the highest of some points, along each axis.
struct Extent(Vec3, Vec3);

impl Extent {
    const NONE: Extent = Extent(Vec3::MAX, Vec3::MIN);

    // (Once for each corner of a mesh, the first time it is cut: small code, not fast.)
    #[inline(never)]
    #[optimize(size)]
    fn hold(&mut self, point: &Vec3) {
        self.0 = self.0.min(*point);
        self.1 = self.1.max(*point);
    }

    #[inline(never)]
    #[optimize(size)]
    fn bounds(&self) -> Bounds {
        let Extent(low, high) = *self;
        let middle = (low + high) * 0.5;
        Bounds {
            middle,
            reach: (high - middle).max(middle - low),
        }
    }
}

impl Bounds {
    /// What of `tests` is still to be tested for the triangles in this box, or `None` if
    /// they need nothing from the CPU: all beyond one plane, or all safely inside where
    /// the vector unit draws those.
    #[inline(never)]
    #[optimize(speed)]
    fn left(&self, mut tests: u8, sides: &[Side; 7], shared: bool) -> Option<u8> {
        for (n, side) in sides.iter().enumerate() {
            if tests >> n & 1 != 0 {
                let (beyond, inside) = side.test(self);
                // (Being all in front of "a hair behind near" does not put it out of view.)
                if beyond && 1 << n != HAIR {
                    return None;
                }
                if inside {
                    tests &= !(1 << n);
                }
            }
        }
        // (The far plane makes nothing unsafe.)
        (!shared || tests & !2 != 0).then_some(tests)
    }
}

/// Sorts, the smallest first, in little code (a Shell sort): the library's sort is several
/// kilobytes for each kind of thing sorted, and this happens once to a mesh.
#[optimize(speed)]
fn sort(values: &mut [u64]) {
    let mut gap = values.len();
    while gap > 1 {
        gap = (gap * 5 / 11).max(1);
        for i in gap..values.len() {
            let value = values[i];
            let mut at = i;
            while at >= gap && values[at - gap] > value {
                values[at] = values[at - gap];
                at -= gap;
            }
            values[at] = value;
        }
    }
}

/// Ten bits, with two zeros before each.
#[inline(never)]
fn spread(v: u32) -> u32 {
    let v = v & 0x3FF;
    let v = (v | v << 16) & 0x0300_00FF;
    let v = (v | v << 8) & 0x0300_F00F;
    let v = (v | v << 4) & 0x030C_30C3;
    (v | v << 2) & 0x0924_9249
}

/// A mesh's triangles in runs.
#[derive(Default)]
pub(super) struct Runs {
    /// The numbers of the triangles, those of the first run first.
    order: Vec<u16>,
    boxes: Vec<Bounds>,
    /// The boxes round each [`GROUP`] of those.
    groups: Vec<Bounds>,
}

impl Runs {
    /// Divides a mesh's triangles. (Not those of a very small mesh, whose ball has been
    /// tested already, nor of one with more triangles than a `u16` counts.)
    #[inline(never)]
    #[optimize(size)]
    fn new(mesh: &Mesh) -> Runs {
        let (positions, triangles) = (&mesh.positions, &mesh.triangles);
        if !Runs::suit(triangles.len()) {
            return Runs::default();
        }
        // Along a curve that fills space (Morton's: the bits of x, y and z in turn),
        // triangles that follow each other are mostly close together. A triangle's place
        // is the sum of its corners, in 1024 steps across the mesh's ball.
        let low = (mesh.centre - Vec3::splat(mesh.radius)) * 3.0;
        let steps = 1023.0 / (mesh.radius * 6.0).max(1e-6);
        let mut order: Vec<u64> = Vec::with_capacity(triangles.len());
        for (number, triangle) in triangles.iter().enumerate() {
            let [a, b, c] = triangle.map(|corner| positions[corner as usize]);
            let place = |a: f32, b: f32, c: f32, low: f32| {
                spread(mul(sub(add(add(a, b), c), low), steps) as i32 as u32)
            };
            let along = place(a.x, b.x, c.x, low.x) << 2
                | place(a.y, b.y, c.y, low.y) << 1
                | place(a.z, b.z, c.z, low.z);
            order.push((along as u64) << 16 | number as u64);
        }
        sort(&mut order);
        let mut runs = Runs {
            order: Vec::with_capacity(order.len()),
            boxes: Vec::with_capacity(order.len().div_ceil(RUN)),
            groups: Vec::with_capacity(order.len().div_ceil(RUN * GROUP)),
        };
        let (mut small, mut large) = (Extent::NONE, Extent::NONE);
        for (at, entry) in order.iter().enumerate() {
            let number = *entry as u16;
            runs.order.push(number);
            for corner in triangles[number as usize] {
                small.hold(&positions[corner as usize]);
            }
            // The end of a run, and of a group.
            let (so_far, last) = (at + 1, at + 1 == order.len());
            if last || so_far % RUN == 0 {
                large.hold(&small.0);
                large.hold(&small.1);
                runs.boxes.push(small.bounds());
                small = Extent::NONE;
            }
            if last || so_far % (RUN * GROUP) == 0 {
                runs.groups.push(large.bounds());
                large = Extent::NONE;
            }
        }
        runs
    }

    /// Whether a mesh of so many triangles is divided.
    fn suit(triangles: usize) -> bool {
        triangles > RUN && triangles <= 1 << 16
    }

    pub(super) fn is_empty(&self) -> bool {
        self.boxes.is_empty()
    }
}

/// Makes a list of so many of the same byte.
#[inline(never)]
#[optimize(size)]
fn fill(list: &mut Vec<u8>, count: usize, with: u8) {
    list.clear();
    list.resize(count, with);
}

impl Finder {
    /// Where corner `index` of the mesh looked through last is in clip space. Only for
    /// the corners of the triangles in `found`.
    #[inline(always)]
    pub(super) fn clip(&self, index: usize) -> Vec4 {
        self.clip[index]
    }

    /// Lists in `found` the triangles of `mesh` that the CPU must draw: those that are
    /// not wholly beyond one plane, not safely inside where the vector unit draws them
    /// ([`View::shared`]), and not seen from behind (unless `double_sided`).
    #[optimize(speed)]
    fn find(&mut self, mesh: &Mesh, view: &View, eye: Vec3, double_sided: bool) {
        self.found.clear();
        let tests = view.tests();
        // (Not divided into runs: every triangle is looked at.)
        let whole = mesh.runs.is_empty();
        let mark = if whole { LOOK | tests } else { 0 };
        fill(&mut self.marks, mesh.triangles.len(), mark);
        if !whole && !self.mark(mesh, view, tests) {
            return;
        }
        fill(&mut self.bits, mesh.positions.len(), 0);
        if self.clip.len() < mesh.positions.len() {
            self.clip.resize(mesh.positions.len(), Vec4::ZERO);
        }
        for (number, (triangle, &tests)) in mesh.triangles.iter().zip(&self.marks).enumerate() {
            if tests == 0 {
                continue;
            }
            let corners = triangle.map(|corner| {
                let corner = corner as usize;
                let known = self.bits[corner];
                if known != 0 {
                    return known;
                }
                let bits = view.bits(tests, mesh.positions[corner], &mut self.clip[corner]);
                let bits = bits | DONE;
                self.bits[corner] = bits;
                bits
            });
            if view.skipped(corners) {
                continue;
            }
            let corner = mesh.positions[triangle[0] as usize];
            let look = Vec3::new(
                sub(eye.x, corner.x),
                sub(eye.y, corner.y),
                sub(eye.z, corner.z),
            );
            let front = dot3(look, mesh.normals[number]) > 0.0;
            if front || double_sided {
                self.found.push(Found {
                    triangle: number as u32,
                    front,
                    crossed: (corners[0] | corners[1] | corners[2]) & BEYOND,
                });
            }
        }
    }

    /// Marks the triangles of the runs whose boxes may hold one to find. Whether there
    /// are any.
    #[inline(never)]
    #[optimize(size)]
    fn mark(&mut self, mesh: &Mesh, view: &View, tests: u8) -> bool {
        // The planes in reach, in the mesh's space; behind the six, "a hair behind near".
        let mut sides = [Side::NONE; 7];
        let farthest = mesh.centre.abs() + Vec3::splat(mesh.radius);
        let mut most = [0.0; 4];
        let columns = view.to_clip.to_cols_array_2d();
        for (column, far) in columns.iter().zip(farthest.extend(1.0).to_array()) {
            for (most, v) in most.iter_mut().zip(column) {
                *most = add(*most, mul(v.abs(), far));
            }
        }
        for (n, side) in sides.iter_mut().enumerate() {
            if tests >> n & 1 != 0 {
                let hair = Vec4::new(0.0, 0.0, 1.0, NEAR_SAFE);
                let plane = PLANES.get(n).copied().unwrap_or(hair);
                *side = Side::new(plane, &view.to_clip, most.into());
            }
        }
        let runs = &mesh.runs;
        let mut any = false;
        let mut in_group = None;
        for (n, bounds) in runs.boxes.iter().enumerate() {
            if n % GROUP == 0 {
                in_group = runs.groups[n / GROUP].left(tests, &sides, view.shared);
            }
            let Some(tests) = in_group else { continue };
            if let Some(tests) = bounds.left(tests, &sides, view.shared) {
                any = true;
                for &number in runs.order.iter().skip(n * RUN).take(RUN) {
                    self.marks[number as usize] = LOOK | tests;
                }
            }
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render3d::perspective;
    use bevy_math::Quat;

    /// A small number generator, so that every run looks at the same meshes and views.
    struct Numbers(u32);
    impl Numbers {
        fn between(&mut self, low: f32, high: f32) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            low + (high - low) * ((self.0 >> 8) as f32 / (1 << 24) as f32)
        }
        fn point(&mut self, size: f32) -> Vec3 {
            Vec3::from([(); 3].map(|()| self.between(-size, size)))
        }
    }

    /// Hilly ground of 24 by 24 squares, far from its own origin.
    fn ground(numbers: &mut Numbers) -> Mesh {
        let mut positions = Vec::new();
        let mut triangles = Vec::new();
        for z in 0..25u16 {
            for x in 0..25u16 {
                let height = numbers.between(0.0, 2.0);
                positions.push(Vec3::new(x as f32 * 4.0 + 30.0, height, z as f32 * 4.0));
                if x < 24 && z < 24 {
                    let at = z * 25 + x;
                    triangles.extend([[at, at + 25, at + 1], [at + 1, at + 25, at + 26]]);
                }
            }
        }
        Mesh::new(positions, triangles)
    }

    /// Triangles in no order at all, some of them large.
    fn heap(numbers: &mut Numbers) -> Mesh {
        let positions = (0..300).map(|_| numbers.point(20.0)).collect();
        let corner = |numbers: &mut Numbers| numbers.between(0.0, 299.9) as u16;
        let triangles = (0..200)
            .map(|_| [(); 3].map(|()| corner(numbers)))
            .collect();
        Mesh::new(positions, triangles)
    }

    /// What a mesh's triangles come to when every corner is moved and tested, with the
    /// sums written out in full: number, front, planes crossed.
    fn plainly(
        mesh: &Mesh,
        view: &View,
        eye: Vec3,
        double_sided: bool,
    ) -> Vec<(u32, bool, u8, [Vec4; 3])> {
        let outside = |corner: Vec4| {
            let mut bits = 0u8;
            for (n, plane) in PLANES.iter().enumerate() {
                if view.reach[n] && plane.dot(corner) < 0.0 {
                    bits |= 1 << n;
                }
            }
            let hair = view.reach[0] && corner.z + corner.w * NEAR_SAFE < 0.0;
            (bits, bits & 0b11_1100 != 0 || hair)
        };
        let mut found = Vec::new();
        for (i, triangle) in mesh.triangles.iter().enumerate() {
            let at = triangle.map(|corner| mesh.positions[corner as usize]);
            let clip = at.map(|at| view.to_clip * at.extend(1.0));
            let [a, b, c] = clip.map(outside);
            let front = mesh.normals[i].dot(eye - at[0]) > 0.0;
            if a.0 & b.0 & c.0 == 0
                && !(view.shared && !(a.1 || b.1 || c.1))
                && (front || double_sided)
            {
                found.push((i as u32, front, a.0 | b.0 | c.0, clip));
            }
        }
        found
    }

    /// A look from somewhere in or near a mesh. The planes in reach are drawn by lot: the
    /// answer must be the same whichever they are.
    fn view(numbers: &mut Numbers, mesh: &Mesh, shared: bool) -> (View, Vec3) {
        let (centre, radius) = mesh.ball();
        let eye = centre + numbers.point(1.0) * radius * numbers.between(0.0, 1.3);
        let turn = Quat::from_rotation_y(numbers.between(-3.0, 3.0))
            * Quat::from_rotation_x(numbers.between(-1.2, 1.2));
        let (near, far) = (numbers.between(0.05, 2.0), numbers.between(20.0, 300.0));
        // (Depth from -w at the near distance to w at the far one, and the screen in the
        // middle of the chip's 1023 pixels each way, as `ps2_gs::vu1::guard` has it.)
        let guard = Mat4::from_cols(
            Vec4::new(320.0 / 1023.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 256.0 / 1023.0, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 2.0, 0.0),
            Vec4::new(0.0, 0.0, -1.0, 1.0),
        );
        let to_clip = guard
            * perspective(numbers.between(0.5, 1.6), 4.0 / 3.0, near, far)
            * Mat4::from_rotation_translation(turn, eye).inverse();
        let all = numbers.between(0.0, 1.0) < 0.5;
        let reach = [(); 6].map(|()| all || numbers.between(0.0, 1.0) < 0.7);
        (
            View {
                to_clip,
                reach,
                shared,
            },
            eye,
        )
    }

    #[test]
    fn boxes_change_nothing_about_which_triangles_are_found() {
        let mut numbers = Numbers(7);
        let mut finder = Finder::default();
        let (mut some, mut moved, mut corners) = (0, 0, 0);
        for round in 0..60 {
            let mut mesh = match round % 2 {
                0 => ground(&mut numbers),
                _ => heap(&mut numbers),
            };
            // Too much was divided this frame: it stays whole, and is looked through whole.
            mesh.prepare_for_cutting(&mut A_FRAME.clone());
            assert!(mesh.runs.is_empty());
            for look in 0..40 {
                if look == 6 {
                    mesh.prepare_for_cutting(&mut 0);
                    assert_eq!(mesh.runs.boxes.len(), mesh.triangle_count().div_ceil(RUN));
                }
                let (view, eye) = view(&mut numbers, &mesh, look % 3 != 0);
                let double_sided = look % 2 == 0;
                finder.find(&mesh, &view, eye, double_sided);
                let found: Vec<_> = finder
                    .found
                    .iter()
                    .map(|found| {
                        let clip = mesh.triangles[found.triangle as usize]
                            .map(|corner| finder.clip(corner as usize));
                        (found.triangle, found.front, found.crossed, clip)
                    })
                    .collect();
                assert_eq!(found, plainly(&mesh, &view, eye, double_sided));
                some += found.len();
                if round % 2 == 0 && look >= 6 {
                    moved += finder.bits.iter().filter(|bits| **bits != 0).count();
                    corners += finder.bits.len();
                }
            }
        }
        // The views were worth looking through, and the boxes spared most of the corners.
        assert!(some > 10_000, "{some}");
        assert!(moved * 2 < corners, "{moved} of {corners}");
    }

    #[test]
    fn a_bent_mesh_loses_only_triangles_that_are_not_found() {
        let mut numbers = Numbers(11);
        let mut finder = Finder::default();
        let mut some = 0;
        for round in 0..200 {
            let rest = heap(&mut numbers);
            let corners = rest.corners_for_vu1(true);
            let whole = Mesh::from_corners(&corners);
            let (view, eye) = view(&mut numbers, &rest, round % 3 != 0);
            let clips = |finder: &Finder, mesh: &Mesh| -> Vec<_> {
                let clip = |found: &Found| {
                    let triangle = mesh.triangles[found.triangle as usize];
                    (
                        found.front,
                        found.crossed,
                        triangle.map(|corner| finder.clip(corner as usize)),
                        triangle.map(|corner| mesh.uvs[corner as usize]),
                    )
                };
                finder.found.iter().map(clip).collect()
            };
            finder.find(&whole, &view, eye, round % 2 == 0);
            let all = clips(&finder, &whole);
            let kept = Mesh::from_corners(&view.keep(&corners));
            finder.find(&kept, &view, eye, round % 2 == 0);
            assert_eq!(all, clips(&finder, &kept));
            some += all.len();
            assert!(kept.triangle_count() <= whole.triangle_count());
        }
        assert!(some > 1000, "{some}");
    }
}
