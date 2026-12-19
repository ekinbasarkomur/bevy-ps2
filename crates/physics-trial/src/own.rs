//! The project's own prototype engine: `experiments/sim-mini` of the physics report,
//! copied here and changed only where [`Backend`] needs it (the last block of this file,
//! the imports, and the crate attributes, which now sit at the top of `lib.rs`). It exists
//! to be measured, not to be shipped.
//!
//! What it has: balls and boxes; a static triangle mesh in a bounding-volume tree (ray casts
//! and box queries); sort-and-sweep broad phase; ball-ball, ball-box, box-box (separating
//! axes, then clipping) and ball-mesh contacts; sequential impulses with warm starting and
//! friction, 8 iterations; islands that fall asleep.
//!
//! What it does not have, and the report says so: box-mesh contacts are the box's eight
//! corners against the triangles' planes (right on floors and slopes, wrong on a mesh's
//! outward edges); no capsules, hulls, joints, continuous collision or triggers.
//!
//! Arithmetic is `f32` add, subtract, multiply, divide and square root only, in a fixed
//! order: no maths library, no `f64`.
use crate::{Backend, BodySpec, Ground};
use alloc::vec::Vec;
use core::ops::{Add, Mul, Neg, Sub};

// ---- maths ------------------------------------------------------------------------------
/// Square root on the console's FPU: the same instruction word as bevy-ps2's
/// `ps2_rt::float::sqrt` (`sqrt.s $f0, $f12`).
#[cfg(target_arch = "mips64")]
#[inline(always)]
fn sqrt(a: f32) -> f32 {
    let r: f32;
    unsafe {
        core::arch::asm!(".word 0x460C0004", out("$f0") r, in("$f12") a, options(pure, nomem, nostack))
    };
    r
}
#[cfg(not(target_arch = "mips64"))]
#[inline(always)]
fn sqrt(a: f32) -> f32 {
    core::f32::math::sqrt(a)
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
impl Add for V3 {
    type Output = V3;
    #[inline(always)]
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    #[inline(always)]
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    #[inline(always)]
    fn mul(self, s: f32) -> V3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}
impl Neg for V3 {
    type Output = V3;
    #[inline(always)]
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}
impl V3 {
    const ZERO: V3 = v3(0.0, 0.0, 0.0);
    #[inline(always)]
    fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline(always)]
    fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    fn len2(self) -> f32 {
        self.dot(self)
    }
    fn get(self, i: usize) -> f32 {
        [self.x, self.y, self.z][i]
    }
    fn min(self, o: V3) -> V3 {
        v3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    fn max(self, o: V3) -> V3 {
        v3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
}

/// A rotation as three columns: the body's own axes in the world.
#[derive(Clone, Copy)]
struct M3([V3; 3]);
impl M3 {
    #[inline(always)]
    fn mul(&self, v: V3) -> V3 {
        self.0[0] * v.x + self.0[1] * v.y + self.0[2] * v.z
    }
    /// The transpose times `v`: a world vector in the body's own axes.
    #[inline(always)]
    fn tmul(&self, v: V3) -> V3 {
        v3(self.0[0].dot(v), self.0[1].dot(v), self.0[2].dot(v))
    }
}

#[derive(Clone, Copy)]
struct Quat {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}
impl Quat {
    fn matrix(self) -> M3 {
        let Quat { x, y, z, w } = self;
        let (x2, y2, z2) = (x + x, y + y, z + z);
        let (xx, yy, zz, xy, xz, yz, wx, wy, wz) = (
            x * x2,
            y * y2,
            z * z2,
            x * y2,
            x * z2,
            y * z2,
            w * x2,
            w * y2,
            w * z2,
        );
        M3([
            v3(1.0 - yy - zz, xy + wz, xz - wy),
            v3(xy - wz, 1.0 - xx - zz, yz + wx),
            v3(xz + wy, yz - wx, 1.0 - xx - yy),
        ])
    }
    /// Turns by angular velocity `w` for `dt`.
    fn integrate(self, w: V3, dt: f32) -> Quat {
        let h = dt * 0.5;
        let q = Quat {
            x: self.x + h * (w.x * self.w + w.y * self.z - w.z * self.y),
            y: self.y + h * (w.y * self.w + w.z * self.x - w.x * self.z),
            z: self.z + h * (w.z * self.w + w.x * self.y - w.y * self.x),
            w: self.w - h * (w.x * self.x + w.y * self.y + w.z * self.z),
        };
        let inv = 1.0 / sqrt(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
        Quat {
            x: q.x * inv,
            y: q.y * inv,
            z: q.z * inv,
            w: q.w * inv,
        }
    }
}

// ---- the level: triangles in a tree of boxes -------------------------------------------
#[derive(Clone, Copy)]
struct Node {
    low: V3,
    high: V3,
    /// Inner node: index of the first child (the second follows it). Leaf: first triangle.
    first: u32,
    /// 0 for an inner node, else the number of triangles of a leaf.
    count: u32,
}

pub struct Mesh {
    triangles: Vec<[V3; 3]>,
    nodes: Vec<Node>,
}

impl Mesh {
    pub fn new(triangles: Vec<[V3; 3]>) -> Mesh {
        let mut mesh = Mesh {
            triangles,
            nodes: Vec::new(),
        };
        let count = mesh.triangles.len();
        mesh.nodes.push(Node {
            low: V3::ZERO,
            high: V3::ZERO,
            first: 0,
            count: 0,
        });
        mesh.build(0, 0, count);
        mesh
    }

    /// Median split along the longest side of the triangles' centres; leaves of up to 4.
    fn build(&mut self, node: usize, first: usize, count: usize) {
        let (mut low, mut high) = (
            v3(f32::MAX, f32::MAX, f32::MAX),
            v3(f32::MIN, f32::MIN, f32::MIN),
        );
        let (mut clow, mut chigh) = (low, high);
        for t in &self.triangles[first..first + count] {
            for c in t {
                low = low.min(*c);
                high = high.max(*c);
            }
            let centre = t[0] + t[1] + t[2];
            clow = clow.min(centre);
            chigh = chigh.max(centre);
        }
        self.nodes[node] = Node {
            low,
            high,
            first: first as u32,
            count: count as u32,
        };
        if count <= 4 {
            return;
        }
        let size = chigh - clow;
        let axis = if size.x >= size.y && size.x >= size.z {
            0
        } else if size.y >= size.z {
            1
        } else {
            2
        };
        let half = count / 2;
        self.triangles[first..first + count].select_nth_unstable_by(half, |a, b| {
            (a[0] + a[1] + a[2])
                .get(axis)
                .total_cmp(&(b[0] + b[1] + b[2]).get(axis))
        });
        let child = self.nodes.len();
        let empty = Node {
            low: V3::ZERO,
            high: V3::ZERO,
            first: 0,
            count: 0,
        };
        self.nodes.push(empty);
        self.nodes.push(empty);
        self.nodes[node].first = child as u32;
        self.nodes[node].count = 0;
        self.build(child, first, half);
        self.build(child + 1, first + half, count - half);
    }

    /// Calls `found` for every triangle whose leaf box overlaps the box `low..high`.
    fn overlapping(&self, low: V3, high: V3, mut found: impl FnMut(&[V3; 3])) {
        let mut stack = [0u32; 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let node = &self.nodes[stack[top] as usize];
            if node.low.x > high.x
                || node.high.x < low.x
                || node.low.y > high.y
                || node.high.y < low.y
                || node.low.z > high.z
                || node.high.z < low.z
            {
                continue;
            }
            if node.count > 0 {
                for t in &self.triangles[node.first as usize..(node.first + node.count) as usize] {
                    found(t);
                }
            } else {
                stack[top] = node.first;
                stack[top + 1] = node.first + 1;
                top += 2;
            }
        }
    }

    /// The first hit of the ray `origin + t * dir` for `t` in 0..`max`.
    pub fn ray(&self, origin: V3, dir: V3, max: f32) -> Option<f32> {
        // One over each direction part, with a large stand-in where the ray runs along a side
        // (the console has no infinity).
        let inv = |d: f32| if d.abs() > 1e-12 { 1.0 / d } else { 1e30 };
        let inverse = [inv(dir.x), inv(dir.y), inv(dir.z)];
        let from = [origin.x, origin.y, origin.z];
        // Where the ray enters a node's box, if it does before `limit` (slabs).
        let enters = |node: &Node, limit: f32| -> Option<f32> {
            let (low, high) = (
                [node.low.x, node.low.y, node.low.z],
                [node.high.x, node.high.y, node.high.z],
            );
            let (mut near, mut far) = (0.0f32, limit);
            for axis in 0..3 {
                let (a, b) = (
                    (low[axis] - from[axis]) * inverse[axis],
                    (high[axis] - from[axis]) * inverse[axis],
                );
                near = near.max(a.min(b));
                far = far.min(a.max(b));
            }
            (near <= far).then_some(near)
        };
        let mut best = max;
        let mut hit = false;
        if enters(&self.nodes[0], best).is_none() {
            return None;
        }
        // Nodes to visit, with where the ray enters each: the nearer child is visited first,
        // and a node the best hit so far already beats is dropped unopened.
        let mut stack = [(0u32, 0.0f32); 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let (index, entry) = stack[top];
            if entry > best {
                continue;
            }
            let node = &self.nodes[index as usize];
            if node.count > 0 {
                for [a, b, c] in
                    &self.triangles[node.first as usize..(node.first + node.count) as usize]
                {
                    // Möller and Trumbore.
                    let (e1, e2) = (*b - *a, *c - *a);
                    let p = dir.cross(e2);
                    let det = e1.dot(p);
                    if det.abs() < 1e-12 {
                        continue;
                    }
                    let inv_det = 1.0 / det;
                    let s = origin - *a;
                    let u = s.dot(p) * inv_det;
                    if !(0.0..=1.0).contains(&u) {
                        continue;
                    }
                    let q = s.cross(e1);
                    let v = dir.dot(q) * inv_det;
                    if v < 0.0 || u + v > 1.0 {
                        continue;
                    }
                    let t = e2.dot(q) * inv_det;
                    if t >= 0.0 && t < best {
                        best = t;
                        hit = true;
                    }
                }
            } else {
                let (left, right) = (node.first, node.first + 1);
                match (
                    enters(&self.nodes[left as usize], best),
                    enters(&self.nodes[right as usize], best),
                ) {
                    (Some(l), Some(r)) => {
                        let (near, far) = if l <= r {
                            ((left, l), (right, r))
                        } else {
                            ((right, r), (left, l))
                        };
                        stack[top] = far;
                        stack[top + 1] = near;
                        top += 2;
                    }
                    (Some(l), None) => {
                        stack[top] = (left, l);
                        top += 1;
                    }
                    (None, Some(r)) => {
                        stack[top] = (right, r);
                        top += 1;
                    }
                    (None, None) => {}
                }
            }
        }
        hit.then_some(best)
    }
}

/// The point of triangle `abc` nearest to `p` (Ericson, Real-Time Collision Detection 5.1.5;
/// the same routine as bevy-ps2's `scene.rs`).
fn closest_point(p: V3, a: V3, b: V3, c: V3) -> V3 {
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
    let scale = 1.0 / (va + vb + vc);
    a + ab * (vb * scale) + ac * (vc * scale)
}

// ---- bodies and contacts ---------------------------------------------------------------
#[derive(Clone, Copy)]
pub enum Shape {
    Ball(f32),
    Box(V3),
}

pub struct Body {
    pub at: V3,
    turn: Quat,
    velocity: V3,
    spin: V3,
    shape: Shape,
    inv_mass: f32,
    /// One over the moment of inertia about each of the body's own axes.
    inv_inertia: V3,
    // Worked out once a step:
    axes: M3,
    low: V3,
    high: V3,
    still: f32,
    asleep: bool,
}

impl Body {
    /// One over the inertia in the world, times `v`.
    #[inline(always)]
    fn inv_inertia_times(&self, v: V3) -> V3 {
        let local = self.axes.tmul(v);
        self.axes.mul(v3(
            local.x * self.inv_inertia.x,
            local.y * self.inv_inertia.y,
            local.z * self.inv_inertia.z,
        ))
    }
}

const NOTHING: u32 = 0xFF_FFFF;

#[derive(Clone, Copy)]
struct Contact {
    /// `a` (or NOTHING for the level), `b`, and which pair of features touch: for matching
    /// with the last step's contacts.
    key: u64,
    a: u32,
    b: u32,
    point: V3,
    /// From `a` to `b`.
    normal: V3,
    depth: f32,
    // Filled in before solving:
    ra: V3,
    rb: V3,
    tangents: [V3; 2],
    mass: [f32; 3],
    bias: f32,
    /// Impulses so far: along the normal and the two tangents.
    impulse: [f32; 3],
}

fn key(a: u32, b: u32, feature: u32) -> u64 {
    ((a as u64) << 40) | ((b as u64) << 16) | feature as u64
}

fn contact(a: u32, b: u32, feature: u32, point: V3, normal: V3, depth: f32) -> Contact {
    Contact {
        key: key(a, b, feature),
        a,
        b,
        point,
        normal,
        depth,
        ra: V3::ZERO,
        rb: V3::ZERO,
        tangents: [V3::ZERO; 2],
        mass: [0.0; 3],
        bias: 0.0,
        impulse: [0.0; 3],
    }
}

const GRAVITY: f32 = -9.81;
const ITERATIONS: usize = 8;
const FRICTION: f32 = 0.5;
const SLOP: f32 = 0.01;
const PUSH_OUT: f32 = 0.2;
const MARGIN: f32 = 0.02;
const SLEEP_SPEED2: f32 = 0.05 * 0.05;
const SLEEP_AFTER: f32 = 0.5;

pub struct World {
    pub mesh: Mesh,
    pub bodies: Vec<Body>,
    /// Bodies in order of the low x of their boxes, kept between steps.
    order: Vec<u32>,
    contacts: Vec<Contact>,
    previous: Vec<Contact>,
    islands: Vec<u32>,
    island_still: Vec<f32>,
}

impl World {
    pub fn new(mesh: Mesh) -> World {
        World {
            mesh,
            bodies: Vec::new(),
            order: Vec::new(),
            contacts: Vec::new(),
            previous: Vec::new(),
            islands: Vec::new(),
            island_still: Vec::new(),
        }
    }

    pub fn add(&mut self, at: V3, shape: Shape, density: f32) {
        let (mass, inertia) = match shape {
            Shape::Ball(r) => {
                let mass = density * 4.188_79 * r * r * r;
                let i = 0.4 * mass * r * r;
                (mass, v3(i, i, i))
            }
            Shape::Box(h) => {
                let mass = density * 8.0 * h.x * h.y * h.z;
                let k = mass / 3.0;
                (
                    mass,
                    v3(
                        k * (h.y * h.y + h.z * h.z),
                        k * (h.x * h.x + h.z * h.z),
                        k * (h.x * h.x + h.y * h.y),
                    ),
                )
            }
        };
        self.order.push(self.bodies.len() as u32);
        self.bodies.push(Body {
            at,
            turn: Quat {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 1.0,
            },
            velocity: V3::ZERO,
            spin: V3::ZERO,
            shape,
            inv_mass: 1.0 / mass,
            inv_inertia: v3(1.0 / inertia.x, 1.0 / inertia.y, 1.0 / inertia.z),
            axes: M3([v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)]),
            low: at,
            high: at,
            still: 0.0,
            asleep: false,
        });
    }

    pub fn awake(&self) -> usize {
        self.bodies.iter().filter(|b| !b.asleep).count()
    }

    pub fn contacts(&self) -> usize {
        self.contacts.len()
    }

    pub fn step(&mut self, dt: f32) {
        // 1. Gravity; each body's axes and box.
        for body in &mut self.bodies {
            if body.asleep {
                continue;
            }
            body.velocity.y += GRAVITY * dt;
            body.axes = body.turn.matrix();
            let reach = match body.shape {
                Shape::Ball(r) => v3(r, r, r),
                Shape::Box(h) => {
                    let m = &body.axes.0;
                    v3(
                        m[0].x.abs() * h.x + m[1].x.abs() * h.y + m[2].x.abs() * h.z,
                        m[0].y.abs() * h.x + m[1].y.abs() * h.y + m[2].y.abs() * h.z,
                        m[0].z.abs() * h.x + m[1].z.abs() * h.y + m[2].z.abs() * h.z,
                    )
                }
            } + v3(MARGIN, MARGIN, MARGIN);
            body.low = body.at - reach;
            body.high = body.at + reach;
        }

        // 2. Pairs whose boxes overlap: sort by low x (nearly sorted already), then sweep.
        core::mem::swap(&mut self.contacts, &mut self.previous);
        self.contacts.clear();
        let bodies = &self.bodies;
        for i in 1..self.order.len() {
            let mut j = i;
            while j > 0
                && bodies[self.order[j - 1] as usize].low.x > bodies[self.order[j] as usize].low.x
            {
                self.order.swap(j - 1, j);
                j -= 1;
            }
        }
        for (i, &first) in self.order.iter().enumerate() {
            let a = &bodies[first as usize];
            for &second in &self.order[i + 1..] {
                let b = &bodies[second as usize];
                if b.low.x > a.high.x {
                    break;
                }
                if (a.asleep && b.asleep)
                    || a.low.y > b.high.y
                    || a.high.y < b.low.y
                    || a.low.z > b.high.z
                    || a.high.z < b.low.z
                {
                    continue;
                }
                let (lower, higher) = if first < second {
                    (first, second)
                } else {
                    (second, first)
                };
                collide(bodies, lower, higher, &mut self.contacts);
            }
        }
        // 3. Bodies against the level.
        for (number, body) in bodies.iter().enumerate() {
            if !body.asleep {
                collide_mesh(&self.mesh, body, number as u32, &mut self.contacts);
            }
        }

        // 4. Carry over last step's impulses for contacts that are still there.
        self.contacts.sort_unstable_by_key(|c| c.key);
        let mut old = 0;
        for c in &mut self.contacts {
            while old < self.previous.len() && self.previous[old].key < c.key {
                old += 1;
            }
            if old < self.previous.len() && self.previous[old].key == c.key {
                c.impulse = self.previous[old].impulse;
            }
        }

        // 5. Prepare: lever arms, tangents, effective masses, the push-out speed.
        let bodies = &mut self.bodies;
        for c in &mut self.contacts {
            let n = c.normal;
            let t1 = if n.x.abs() > 0.57 {
                v3(n.y, -n.x, 0.0)
            } else {
                v3(0.0, n.z, -n.y)
            };
            let t1 = t1 * (1.0 / sqrt(t1.len2()));
            c.tangents = [t1, n.cross(t1)];
            c.rb = c.point - bodies[c.b as usize].at;
            if c.a != NOTHING {
                c.ra = c.point - bodies[c.a as usize].at;
            }
            for (i, axis) in [n, c.tangents[0], c.tangents[1]].into_iter().enumerate() {
                let mut k = 0.0;
                for (body, arm) in [(c.a, c.ra), (c.b, c.rb)] {
                    if body != NOTHING && !bodies[body as usize].asleep {
                        let body = &bodies[body as usize];
                        k += body.inv_mass
                            + body.inv_inertia_times(arm.cross(axis)).cross(arm).dot(axis);
                    }
                }
                c.mass[i] = if k > 0.0 { 1.0 / k } else { 0.0 };
            }
            c.bias = (c.depth - SLOP).max(0.0) * (PUSH_OUT / dt);
            // Warm start.
            let p = n * c.impulse[0] + c.tangents[0] * c.impulse[1] + c.tangents[1] * c.impulse[2];
            apply(bodies, c, p);
        }

        // 6. Sequential impulses.
        for _ in 0..ITERATIONS {
            for c in self.contacts.iter_mut() {
                // Friction first, the normal last: not sinking matters more.
                let limit = FRICTION * c.impulse[0];
                for t in 0..2 {
                    let change = -relative(bodies, c).dot(c.tangents[t]) * c.mass[t + 1];
                    let total = (c.impulse[t + 1] + change).clamp(-limit, limit);
                    apply(bodies, c, c.tangents[t] * (total - c.impulse[t + 1]));
                    c.impulse[t + 1] = total;
                }
                let change = (c.bias - relative(bodies, c).dot(c.normal)) * c.mass[0];
                let total = (c.impulse[0] + change).max(0.0);
                apply(bodies, c, c.normal * (total - c.impulse[0]));
                c.impulse[0] = total;
            }
        }

        // 7. Move; note who is nearly still.
        for body in bodies.iter_mut() {
            if body.asleep {
                continue;
            }
            body.at = body.at + body.velocity * dt;
            body.turn = body.turn.integrate(body.spin, dt);
            body.spin = body.spin * 0.995;
            if body.velocity.len2() + body.spin.len2() < SLEEP_SPEED2 {
                body.still += dt;
            } else {
                body.still = 0.0;
            }
        }

        // 8. Islands: bodies joined by contacts sleep and wake together.
        let count = bodies.len();
        self.islands.clear();
        self.islands.extend(0..count as u32);
        fn root(islands: &mut [u32], mut i: u32) -> u32 {
            while islands[i as usize] != i {
                islands[i as usize] = islands[islands[i as usize] as usize];
                i = islands[i as usize];
            }
            i
        }
        for c in &self.contacts {
            if c.a != NOTHING {
                let (ra, rb) = (root(&mut self.islands, c.a), root(&mut self.islands, c.b));
                if ra != rb {
                    self.islands[ra.max(rb) as usize] = ra.min(rb);
                }
            }
        }
        self.island_still.clear();
        self.island_still.resize(count, f32::MAX);
        for i in 0..count {
            let r = root(&mut self.islands, i as u32) as usize;
            if !bodies[i].asleep {
                self.island_still[r] = self.island_still[r].min(bodies[i].still);
            }
        }
        for i in 0..count {
            let still = self.island_still[self.islands[i] as usize];
            let body = &mut bodies[i];
            if still == f32::MAX {
                continue; // everyone in it is asleep already
            }
            if still > SLEEP_AFTER && !body.asleep {
                body.asleep = true;
                body.velocity = V3::ZERO;
                body.spin = V3::ZERO;
            } else if still == 0.0 && body.asleep {
                body.asleep = false;
                body.still = 0.0;
            }
        }
    }
}

/// Speed of `b` relative to `a` at the contact.
#[inline(always)]
fn relative(bodies: &[Body], c: &Contact) -> V3 {
    let b = &bodies[c.b as usize];
    let mut v = b.velocity + b.spin.cross(c.rb);
    if c.a != NOTHING {
        let a = &bodies[c.a as usize];
        v = v - a.velocity - a.spin.cross(c.ra);
    }
    v
}

/// Applies impulse `p` to `b` and its opposite to `a`. A sleeping body does not move.
#[inline(always)]
fn apply(bodies: &mut [Body], c: &Contact, p: V3) {
    let b = &mut bodies[c.b as usize];
    if !b.asleep {
        b.velocity = b.velocity + p * b.inv_mass;
        b.spin = b.spin + b.inv_inertia_times(c.rb.cross(p));
    }
    if c.a != NOTHING {
        let a = &mut bodies[c.a as usize];
        if !a.asleep {
            a.velocity = a.velocity - p * a.inv_mass;
            a.spin = a.spin - a.inv_inertia_times(c.ra.cross(p));
        }
    }
}

fn collide(bodies: &[Body], a: u32, b: u32, out: &mut Vec<Contact>) {
    let (first, second) = (&bodies[a as usize], &bodies[b as usize]);
    match (first.shape, second.shape) {
        (Shape::Ball(ra), Shape::Ball(rb)) => {
            let between = second.at - first.at;
            let d2 = between.len2();
            let reach = ra + rb;
            if d2 < reach * reach && d2 > 1e-12 {
                let d = sqrt(d2);
                let n = between * (1.0 / d);
                out.push(contact(
                    a,
                    b,
                    0,
                    first.at + n * (ra - (reach - d) * 0.5),
                    n,
                    reach - d,
                ));
            }
        }
        (Shape::Box(h), Shape::Ball(r)) => ball_box(second, first, h, r, b, a, true, out),
        (Shape::Ball(r), Shape::Box(h)) => ball_box(first, second, h, r, a, b, false, out),
        (Shape::Box(ha), Shape::Box(hb)) => box_box(first, ha, second, hb, a, b, out),
    }
}

/// `flip`: the box is the lower-numbered body, so the normal (always from the lower to the
/// higher number) points from the box to the ball.
#[allow(clippy::too_many_arguments)]
fn ball_box(
    ball: &Body,
    cube: &Body,
    h: V3,
    r: f32,
    ball_number: u32,
    box_number: u32,
    flip: bool,
    out: &mut Vec<Contact>,
) {
    let local = cube.axes.tmul(ball.at - cube.at);
    let nearest = v3(
        local.x.clamp(-h.x, h.x),
        local.y.clamp(-h.y, h.y),
        local.z.clamp(-h.z, h.z),
    );
    let away = local - nearest;
    let d2 = away.len2();
    if d2 >= r * r {
        return;
    }
    // `n`: from the box to the ball, in the box's axes.
    let (n, depth) = if d2 > 1e-12 {
        let d = sqrt(d2);
        (away * (1.0 / d), r - d)
    } else {
        // The centre is inside: leave by the nearest face.
        let gaps = [
            h.x - local.x.abs(),
            h.y - local.y.abs(),
            h.z - local.z.abs(),
        ];
        let axis = if gaps[0] <= gaps[1] && gaps[0] <= gaps[2] {
            0
        } else if gaps[1] <= gaps[2] {
            1
        } else {
            2
        };
        let sign = if local.get(axis) < 0.0 { -1.0 } else { 1.0 };
        (
            [v3(sign, 0.0, 0.0), v3(0.0, sign, 0.0), v3(0.0, 0.0, sign)][axis],
            r + gaps[axis],
        )
    };
    let n = cube.axes.mul(n);
    let point = cube.at + cube.axes.mul(nearest);
    if flip {
        out.push(contact(box_number, ball_number, 0, point, n, depth));
    } else {
        out.push(contact(ball_number, box_number, 0, point, -n, depth));
    }
}

/// Two boxes: the 15 separating axes, then either the incident face clipped against the
/// reference face, or the nearest points of two edges (Ericson 4.4.1; Gregorius, GDC 2013
/// and 2015; the same plan as ODE's dBoxBox and qu3e).
fn box_box(a: &Body, ea: V3, b: &Body, eb: V3, an: u32, bn: u32, out: &mut Vec<Contact>) {
    let (ua, ub) = (&a.axes.0, &b.axes.0);
    let (ea, eb) = ([ea.x, ea.y, ea.z], [eb.x, eb.y, eb.z]);
    let mut r = [[0.0f32; 3]; 3];
    let mut abs = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = ua[i].dot(ub[j]);
            abs[i][j] = r[i][j].abs() + 1e-5;
        }
    }
    let between = b.at - a.at;
    let t = [between.dot(ua[0]), between.dot(ua[1]), between.dot(ua[2])];
    // Faces of a, then of b: the axis on which they overlap least.
    let (mut face_gap, mut face) = (f32::MIN, 0);
    for i in 0..3 {
        let gap = t[i].abs() - (ea[i] + eb[0] * abs[i][0] + eb[1] * abs[i][1] + eb[2] * abs[i][2]);
        if gap > 0.0 {
            return;
        }
        if gap > face_gap {
            (face_gap, face) = (gap, i);
        }
    }
    for j in 0..3 {
        let along = t[0] * r[0][j] + t[1] * r[1][j] + t[2] * r[2][j];
        let gap = along.abs() - (eb[j] + ea[0] * abs[0][j] + ea[1] * abs[1][j] + ea[2] * abs[2][j]);
        if gap > 0.0 {
            return;
        }
        if gap > face_gap {
            (face_gap, face) = (gap, 3 + j);
        }
    }
    // Edge of a against edge of b.
    let (mut edge_gap, mut edge) = (f32::MIN, (0, 0));
    for i in 0..3 {
        let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
        for j in 0..3 {
            let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
            let length2 = 1.0 - r[i][j] * r[i][j];
            if length2 < 1e-6 {
                continue; // the edges are parallel: a face axis covers it
            }
            let reach = ea[i1] * abs[i2][j]
                + ea[i2] * abs[i1][j]
                + eb[j1] * abs[i][j2]
                + eb[j2] * abs[i][j1];
            let gap = ((t[i2] * r[i1][j] - t[i1] * r[i2][j]).abs() - reach) / sqrt(length2);
            if gap > 0.0 {
                return;
            }
            if gap > edge_gap {
                (edge_gap, edge) = (gap, (i, j));
            }
        }
    }

    // An edge pair only when it is clearly the lesser overlap: faces give steadier piles.
    if edge_gap > face_gap + 0.005 {
        let (i, j) = edge;
        let mut n = ua[i].cross(ub[j]);
        n = n * (1.0 / sqrt(n.len2()));
        if n.dot(between) < 0.0 {
            n = -n;
        }
        let (mut pa, mut pb) = (a.at, b.at);
        for k in 0..3 {
            if k != i {
                pa = pa + ua[k] * (if n.dot(ua[k]) > 0.0 { ea[k] } else { -ea[k] });
            }
            if k != j {
                pb = pb - ub[k] * (if n.dot(ub[k]) > 0.0 { eb[k] } else { -eb[k] });
            }
        }
        // Nearest points of the lines pa + s ua[i] and pb + u ub[j].
        let w = pa - pb;
        let (bq, d, e) = (r[i][j], ua[i].dot(w), ub[j].dot(w));
        let denominator = 1.0 - bq * bq;
        let s = (bq * e - d) / denominator;
        let u = (e - bq * d) / denominator;
        let point = (pa + ua[i] * s + pb + ub[j] * u) * 0.5;
        out.push(contact(
            an,
            bn,
            0x80 | (i * 3 + j) as u32,
            point,
            n,
            -edge_gap,
        ));
        return;
    }

    // Faces: `reference` owns the face, the other box's most opposed face is cut to fit it.
    let a_is_reference = face < 3;
    let (reference, incident, er, ei, axis) = if a_is_reference {
        (a, b, ea, eb, face)
    } else {
        (b, a, eb, ea, face - 3)
    };
    let (ur, ui) = (&reference.axes.0, &incident.axes.0);
    let towards = incident.at - reference.at;
    let sign = if towards.dot(ur[axis]) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let n = ur[axis] * sign; // out of the reference face
    let (mut most, mut j) = (-1.0, 0);
    for k in 0..3 {
        let facing = n.dot(ui[k]).abs();
        if facing > most {
            (most, j) = (facing, k);
        }
    }
    let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
    let centre = incident.at - ui[j] * (if n.dot(ui[j]) > 0.0 { ei[j] } else { -ei[j] });
    let (side1, side2) = (ui[j1] * ei[j1], ui[j2] * ei[j2]);
    let mut polygon = [V3::ZERO; 8];
    let mut count = 4;
    polygon[..4].copy_from_slice(&[
        centre + side1 + side2,
        centre - side1 + side2,
        centre - side1 - side2,
        centre + side1 - side2,
    ]);
    // Cut by the four sides of the reference face (Sutherland and Hodgman).
    let (k1, k2) = ((axis + 1) % 3, (axis + 2) % 3);
    for (k, side) in [(k1, 1.0f32), (k1, -1.0), (k2, 1.0), (k2, -1.0)] {
        let plane = ur[k] * side;
        let limit = er[k] + plane.dot(reference.at);
        let mut cut = [V3::ZERO; 8];
        let mut kept = 0;
        for v in 0..count {
            let (p, q) = (polygon[v], polygon[(v + 1) % count]);
            let (dp, dq) = (plane.dot(p) - limit, plane.dot(q) - limit);
            if dp <= 0.0 && kept < 8 {
                cut[kept] = p;
                kept += 1;
            }
            if (dp < 0.0) != (dq < 0.0) && dp != dq && kept < 8 {
                cut[kept] = p + (q - p) * (dp / (dp - dq));
                kept += 1;
            }
        }
        polygon = cut;
        count = kept;
        if count == 0 {
            return;
        }
    }
    let face_at = er[axis] + n.dot(reference.at);
    for (v, p) in polygon[..count].iter().enumerate() {
        let depth = face_at - n.dot(*p);
        if depth >= 0.0 {
            let normal = if a_is_reference { n } else { -n };
            out.push(contact(an, bn, (face * 8 + v) as u32, *p, normal, depth));
        }
    }
}

fn collide_mesh(mesh: &Mesh, body: &Body, number: u32, out: &mut Vec<Contact>) {
    match body.shape {
        Shape::Ball(r) => {
            // The deepest contact only: one ball, one contact.
            let mut best: Option<(f32, V3, V3)> = None;
            mesh.overlapping(body.low, body.high, |[a, b, c]| {
                let nearest = closest_point(body.at, *a, *b, *c);
                let away = body.at - nearest;
                let d2 = away.len2();
                if d2 < r * r && d2 > 1e-12 && best.is_none_or(|(known, _, _)| d2 < known) {
                    best = Some((d2, nearest, away));
                }
            });
            if let Some((d2, nearest, away)) = best {
                let d = sqrt(d2);
                out.push(contact(
                    NOTHING,
                    number,
                    0,
                    nearest,
                    away * (1.0 / d),
                    r - d,
                ));
            }
        }
        Shape::Box(h) => {
            // The eight corners against the triangles under them.
            let m = &body.axes.0;
            let mut corners = [V3::ZERO; 8];
            for (i, corner) in corners.iter_mut().enumerate() {
                let s = |bit: usize, v: f32| if i & bit != 0 { v } else { -v };
                *corner = body.at + m[0] * s(1, h.x) + m[1] * s(2, h.y) + m[2] * s(4, h.z);
            }
            let mut deepest = [(0.0f32, V3::ZERO); 8];
            mesh.overlapping(body.low, body.high, |[a, b, c]| {
                let normal = (*b - *a).cross(*c - *a);
                let length2 = normal.len2();
                if length2 < 1e-12 {
                    return;
                }
                let (e0, e1, e2) = (*b - *a, *c - *b, *a - *c);
                for (i, p) in corners.iter().enumerate() {
                    let height = normal.dot(*p - *a); // times the normal's length
                    if height > 0.0 || height * height > 0.25 * length2 {
                        continue; // above the surface, or more than half a metre under it
                    }
                    // Inside the triangle, seen along its normal?
                    if normal.dot(e0.cross(*p - *a)) < 0.0
                        || normal.dot(e1.cross(*p - *b)) < 0.0
                        || normal.dot(e2.cross(*p - *c)) < 0.0
                    {
                        continue;
                    }
                    let length = sqrt(length2);
                    let depth = -height / length;
                    if depth >= deepest[i].0 {
                        deepest[i] = (depth, normal * (1.0 / length));
                    }
                }
            });
            for (i, (depth, normal)) in deepest.into_iter().enumerate() {
                if normal != V3::ZERO {
                    out.push(contact(
                        NOTHING, number, i as u32, corners[i], normal, depth,
                    ));
                }
            }
        }
    }
}

// ---- the trial's back end -------------------------------------------------------------
/// The prototype behind the trial's [`Backend`].
pub struct Own(pub World);

impl Backend for Own {
    const NAME: &'static str = "own";

    fn build(ground: &Ground, bodies: &[BodySpec]) -> Self {
        let corner = |i: u32| {
            let v = ground.vertices[i as usize];
            v3(v[0], v[1], v[2])
        };
        let mut world = World::new(Mesh::new(
            ground
                .triangles
                .iter()
                .map(|t| [corner(t[0]), corner(t[1]), corner(t[2])])
                .collect(),
        ));
        for body in bodies {
            // `World::add` takes a density: the mass over the volume it works out itself.
            let (shape, volume) = match body.shape {
                crate::Shape::Box { half } => {
                    (Shape::Box(v3(half, half, half)), 8.0 * half * half * half)
                }
                crate::Shape::Ball { radius } => {
                    (Shape::Ball(radius), 4.188_79 * radius * radius * radius)
                }
            };
            world.add(
                v3(body.at[0], body.at[1], body.at[2]),
                shape,
                body.mass / volume,
            );
        }
        Own(world)
    }

    fn step(&mut self, dt: f32) {
        self.0.step(dt);
    }

    fn position(&self, body: usize) -> [f32; 3] {
        let at = self.0.bodies[body].at;
        [at.x, at.y, at.z]
    }

    fn rotation(&self, body: usize) -> [f32; 4] {
        let turn = self.0.bodies[body].turn;
        [turn.x, turn.y, turn.z, turn.w]
    }

    fn add_velocity(&mut self, body: usize, change: [f32; 3]) {
        let body = &mut self.0.bodies[body];
        body.velocity = body.velocity + v3(change[0], change[1], change[2]);
        // A sleeping body would not move: wake it, and its island follows in the next step.
        body.asleep = false;
        body.still = 0.0;
    }

    fn awake(&self) -> usize {
        self.0.awake()
    }
}
