//! Leaving out what is certainly out of view while a frame's meshes are listed.
//!
//! The renderer asks each mesh it is handed whether its ball is in view, and skips it if
//! not. In a level most are not, and by then each had been copied into the frame's list
//! (128 bytes) and gone through once or twice more, for nothing. So the same question
//! is asked here first, of the components where they are, with a ball a hair larger:
//! what is left out here the renderer would have skipped, and what is let through it
//! still asks for itself, so the picture and the counts are the same.
use crate::camera::View;
use crate::render3d::Meshes;
use crate::{Mesh3d, transform};
use bevy_math::{Mat4, Vec2, Vec3A};
use bevy_transform::components::GlobalTransform;

/// How much larger the ball is than the renderer's: the two work the same sum out in
/// different ways, and may round it differently.
const LARGER: f32 = 1.001;
/// And by this share of the ball's distance: what rounding does to a place far away.
const ROUNDING: f32 = 1.0e-5;

/// What a frame's camera sees, as far as this question needs it.
pub(crate) struct Sight {
    to_clip: Mat4,
    zoom: Vec2,
    near: f32,
    far: f32,
}

impl Sight {
    pub(crate) fn new(camera: &View) -> Sight {
        let lens = camera.lens();
        Sight {
            to_clip: camera.to_clip,
            zoom: camera.zoom,
            near: lens.near,
            far: lens.far,
        }
    }

    /// Whether any of this mesh at this place could be in view. (Not for a mesh bent by
    /// bones, which has a ball of its own. Yes for a mesh that is not there: the
    /// renderer decides.)
    #[inline]
    pub(crate) fn may_show(&self, meshes: &Meshes, object: &Mesh3d, at: &GlobalTransform) -> bool {
        let Some(mesh) = meshes.get(object.mesh) else {
            return true;
        };
        let place = transform::affine_of(at);
        let middle = ps2_rt::vu0::affine_transform_point3a(place, Vec3A::from(mesh.centre));
        let centre = ps2_rt::vu0::mat4_mul_vec4(&self.to_clip, middle.extend(1.0));
        let turn = &place.matrix3;
        let scale = turn
            .x_axis
            .length_squared()
            .max(turn.y_axis.length_squared())
            .max(turn.z_axis.length_squared());
        let radius = mesh.radius * ps2_rt::float::sqrt(scale) * LARGER
            + (centre.x.abs() + centre.y.abs() + centre.w.abs()) * ROUNDING;
        centre.w + radius > self.near
            && centre.w - radius < self.far
            && centre.x.abs() - radius * self.zoom.x < centre.w + radius
            && centre.y.abs() - radius * self.zoom.y < centre.w + radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Camera3d, Mesh};
    use bevy_math::{Quat, Vec3};
    use bevy_transform::components::Transform;

    /// What is behind, beside or beyond is left out; what touches the edge is not.
    #[test]
    fn only_what_is_out_of_view_is_left_out() {
        let mut meshes = Meshes::default();
        let ball = meshes.add(Mesh::cuboid(Vec3::ONE));
        let lens = Camera3d {
            near: 0.5,
            far: 50.0,
            ..Camera3d::default()
        };
        let eye = Transform::from_xyz(3.0, 1.0, 2.0)
            .with_rotation(Quat::from_rotation_y(core::f32::consts::PI));
        let view = View::of(lens, eye, Vec2::new(320.0, 256.0), 4.0 / 3.0);
        let sight = Sight::new(&view);
        let object = Mesh3d::new(ball, crate::Color(255, 255, 255));
        // It looks along +z.
        let shows = |x: f32, y: f32, z: f32, size: f32| {
            let at = Transform::from_xyz(3.0 + x, 1.0 + y, 2.0 + z).with_scale(Vec3::splat(size));
            sight.may_show(&meshes, &object, &GlobalTransform::from(at))
        };
        assert!(shows(0.0, 0.0, 10.0, 1.0));
        assert!(!shows(0.0, 0.0, -10.0, 1.0));
        assert!(!shows(0.0, 0.0, 60.0, 1.0));
        assert!(!shows(30.0, 0.0, 10.0, 1.0) && !shows(-30.0, 0.0, 10.0, 1.0));
        assert!(!shows(0.0, 30.0, 10.0, 1.0) && !shows(0.0, -30.0, 10.0, 1.0));
        // The same places, reached by something large.
        assert!(shows(0.0, 0.0, -10.0, 30.0) && shows(30.0, 0.0, 10.0, 60.0));
    }
}
