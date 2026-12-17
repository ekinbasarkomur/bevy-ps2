//! 3D rendering on the CPU: meshes of flat-coloured triangles, one camera, one light.
//!
//! Spawn a [`Camera3d`] and entities with a [`Mesh3d`], each with a `Transform`. Every frame
//! each triangle is moved into view, lit, clipped and handed to the graphics chip, which
//! hides what is behind other things with a depth buffer. 2D things (quads, sprites, text)
//! are drawn afterwards, on top.
//!
//! Conventions are Bevy's: right-handed, +y up, the camera looks along its −z axis, and a
//! triangle faces you when its corners run counter-clockwise.
//!
//! All vertex maths runs on the PS2's main CPU for now (no vector unit yet), so keep scenes
//! to a few thousand triangles.
use crate::Color;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_math::{Mat4, Vec3, Vec4};
use bevy_transform::components::Transform;
use ps2_gs::{Packet, Screen};

/// Triangles in space. Shared by any number of [`Mesh3d`] entities.
pub struct Mesh {
    pub positions: Vec<Vec3>,
    /// Three indices into `positions` per triangle, counter-clockwise seen from outside.
    pub triangles: Vec<[u16; 3]>,
}

impl Mesh {
    /// A box centred on the origin, `size` along x, y and z.
    pub fn cuboid(size: Vec3) -> Mesh {
        // Corner i has x from bit 0, y from bit 1, z from bit 2 (0 = negative side).
        let positions = (0..8)
            .map(|i| {
                Vec3::new(
                    (i & 1) as f32 - 0.5,
                    (i >> 1 & 1) as f32 - 0.5,
                    (i >> 2 & 1) as f32 - 0.5,
                ) * size
            })
            .collect();
        // Each face as four corners, counter-clockwise from outside: +x, −x, +y, −y, +z, −z.
        let faces = [
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [2, 6, 7, 3],
            [0, 1, 5, 4],
            [4, 5, 7, 6],
            [0, 2, 3, 1],
        ];
        let triangles = faces
            .iter()
            .flat_map(|f| [[f[0], f[1], f[2]], [f[0], f[2], f[3]]])
            .collect();
        Mesh {
            positions,
            triangles,
        }
    }

    /// A cube with edges of length `size`.
    pub fn cube(size: f32) -> Mesh {
        Self::cuboid(Vec3::splat(size))
    }
}

/// A mesh stored in [`Meshes`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeshId(usize);

/// All meshes of the game.
#[derive(Resource, Default)]
pub struct Meshes(Vec<Mesh>);

impl Meshes {
    pub fn add(&mut self, mesh: Mesh) -> MeshId {
        self.0.push(mesh);
        MeshId(self.0.len() - 1)
    }
}

/// Draws a mesh at the entity's `Transform`, in one colour shaded by the [`Light`].
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Mesh3d {
    pub mesh: MeshId,
    pub color: Color,
}

/// The viewpoint. Position and direction come from the entity's `Transform`
/// (`Transform::from_xyz(..).looking_at(target, Vec3::Y)`). The first camera found is used.
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Camera3d {
    /// Vertical field of view in degrees.
    pub fov_degrees: f32,
    /// Nearest and farthest distance drawn. Keep `far / near` small: depth has only 16 bits.
    pub near: f32,
    pub far: f32,
}

impl Default for Camera3d {
    fn default() -> Self {
        Camera3d {
            fov_degrees: 60.0,
            near: 1.0,
            far: 100.0,
        }
    }
}

/// One light shining in a direction, like the sun, plus light that reaches everything.
#[derive(Resource, Clone, Copy)]
pub struct Light {
    /// The direction the light travels in.
    pub direction: Vec3,
    /// Brightness of surfaces the light does not reach, from 0 (black) to 1 (no shading).
    pub ambient: f32,
}

impl Default for Light {
    fn default() -> Self {
        Light {
            direction: Vec3::new(-0.4, -1.0, -0.6),
            ambient: 0.3,
        }
    }
}

/// How far outside the screen a triangle may reach before it is cut, as a multiple of the
/// screen's half-size. The graphics chip's coordinates cover about ±6 screens; beyond that
/// they wrap around.
const GUARD: f32 = 5.0;

/// A TV picture is 4:3 whatever its pixel count (PAL pixels are not square).
const ASPECT: f32 = 4.0 / 3.0;

/// Draws every mesh. Returns the number of triangles sent to the graphics chip.
pub(crate) fn draw_meshes(
    screen: &Screen,
    packet: &mut Packet,
    camera: (&Camera3d, &Transform),
    meshes: &Meshes,
    light: &Light,
    objects: impl Iterator<Item = (Mesh3d, Transform)>,
    clip_space: &mut Vec<Vec4>,
) -> u32 {
    let (lens, eye) = camera;
    let view = eye.to_matrix().inverse();
    let projection = perspective(lens.fov_degrees.to_radians(), ASPECT, lens.near, lens.far);
    let view_projection = projection * view;
    let to_light = -light.direction.normalize_or_zero();
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    let mut drawn = 0;

    screen.begin_3d(packet);
    for (object, transform) in objects {
        let Some(mesh) = meshes.0.get(object.mesh.0) else {
            continue;
        };
        let model = transform.to_matrix();
        let model_view_projection = view_projection * model;
        clip_space.clear();
        clip_space.extend(
            mesh.positions
                .iter()
                .map(|p| model_view_projection * p.extend(1.0)),
        );

        for triangle in &mesh.triangles {
            let [a, b, c] = triangle.map(|i| i as usize);
            // Facing and lighting are worked out in the world, before any perspective.
            let (wa, wb, wc) = (
                model.transform_point3(mesh.positions[a]),
                model.transform_point3(mesh.positions[b]),
                model.transform_point3(mesh.positions[c]),
            );
            let normal = (wb - wa).cross(wc - wa);
            if normal.dot(eye.translation - wa) <= 0.0 {
                continue; // facing away from the camera
            }
            let lit = light.ambient
                + (1.0 - light.ambient) * normal.normalize_or_zero().dot(to_light).max(0.0);
            let shade = |v: u8| (v as f32 * lit + 0.5).min(255.0) as u8;
            let color = ps2_gs::Rgb(
                shade(object.color.0),
                shade(object.color.1),
                shade(object.color.2),
            );

            // Cut away what is behind the camera, beyond the far distance, or far off-screen.
            let mut polygon = Polygon::triangle(clip_space[a], clip_space[b], clip_space[c]);
            for plane in PLANES {
                polygon = polygon.cut(plane);
            }
            // What is left is a flat polygon with 3 to 9 corners: draw it as a fan of triangles.
            let corner = |v: Vec4| {
                let ndc = v.truncate() / v.w;
                let x = ((half_w + ndc.x * half_w) * 16.0 + 0.5) as i32;
                let y = ((half_h - ndc.y * half_h) * 16.0 + 0.5) as i32;
                // Depth 0 is the far plane, 65535 the near plane.
                let depth = ((1.0 - ndc.z) * 65535.0).clamp(0.0, 65535.0) as u32;
                (x, y, depth)
            };
            for i in 1..polygon.len.saturating_sub(1) {
                let corners = [
                    corner(polygon.corners[0]),
                    corner(polygon.corners[i]),
                    corner(polygon.corners[i + 1]),
                ];
                screen.triangle_3d(packet, corners, color);
                drawn += 1;
            }
            if packet.quadwords() > crate::render::PACKET_LIMIT {
                packet.send();
            }
        }
    }
    screen.begin_2d(packet);
    drawn
}

/// The matrix that turns camera space into clip space: right-handed, looking along −z, with
/// depth 0 at `near` and 1 at `far`.
fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / bevy_math::ops::tan(fov_y / 2.0);
    let range = far / (near - far);
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, range, -1.0),
        Vec4::new(0.0, 0.0, range * near, 0.0),
    )
}

/// A plane in clip space: a point is kept when `x*v.x + y*v.y + z*v.z + w*v.w >= 0`.
type Plane = Vec4;

/// Near (z ≥ 0), far (z ≤ w), and the four sides of the guard band.
const PLANES: [Plane; 6] = [
    Vec4::new(0.0, 0.0, 1.0, 0.0),
    Vec4::new(0.0, 0.0, -1.0, 1.0),
    Vec4::new(1.0, 0.0, 0.0, GUARD),
    Vec4::new(-1.0, 0.0, 0.0, GUARD),
    Vec4::new(0.0, 1.0, 0.0, GUARD),
    Vec4::new(0.0, -1.0, 0.0, GUARD),
];

/// A convex polygon in clip space. A triangle cut by six planes has at most nine corners.
#[derive(Clone, Copy)]
struct Polygon {
    corners: [Vec4; 9],
    len: usize,
}

impl Polygon {
    fn triangle(a: Vec4, b: Vec4, c: Vec4) -> Self {
        let mut corners = [Vec4::ZERO; 9];
        corners[..3].copy_from_slice(&[a, b, c]);
        Polygon { corners, len: 3 }
    }

    /// Keeps the part of the polygon on the positive side of `plane`.
    fn cut(self, plane: Plane) -> Polygon {
        let mut out = Polygon {
            corners: [Vec4::ZERO; 9],
            len: 0,
        };
        for i in 0..self.len {
            let (from, to) = (self.corners[i], self.corners[(i + 1) % self.len]);
            let (d_from, d_to) = (plane.dot(from), plane.dot(to));
            if d_from >= 0.0 {
                out.push(from);
            }
            // The edge crosses the plane: add the crossing point.
            if (d_from >= 0.0) != (d_to >= 0.0) {
                out.push(from + (to - from) * (d_from / (d_from - d_to)));
            }
        }
        out
    }

    fn push(&mut self, corner: Vec4) {
        if self.len < self.corners.len() {
            self.corners[self.len] = corner;
            self.len += 1;
        }
    }
}
