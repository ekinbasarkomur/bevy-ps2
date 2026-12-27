//! Occluders: what stands wholly behind a large solid thing is not drawn.
//!
//! The edge of the view leaves out what is beside or behind the camera, and the draw
//! distance what is too far. Neither leaves out what is in front of the camera, near
//! enough, and behind a building. This does: the game says which things are large and
//! solid, and what is wholly hidden behind one of them is skipped before any of its
//! corners are worked on. It is still there: its entity is spawned, and it goes on
//! moving, animating, colliding and thinking.
//!
//! - [`Occluder`], a component: a box, in the entity's own space, that nothing can be
//!   seen through from any side. The box of the entity's mesh, or one given in code.
//! - [`Occlusion`], a resource: switches it on, and says how many occluders are used
//!   in a frame. Nothing happens without it, and nothing without an `Occluder`.
//! - [`Occluded`], a marker: on what is not drawn for being behind an occluder.
//! - [`OcclusionStats`], a resource: what the last frame used, tested and left out.
//!
//! How it is decided. Each frame the few occluders that cover most of the picture are
//! taken ([`Occlusion::max_occluders`]). For each, the volume it hides from the camera
//! is a set of planes ([`HiddenVolume`]): one through the camera and each edge of the
//! box's outline as the camera sees it, and the box's sides that face away. A mesh is
//! left out when the ball that holds all of its corners is wholly inside one such
//! volume: inside every plane of the outline, and wholly past one of the far sides.
//! So a thing that shows past an edge is drawn, a thing in front of the box is drawn,
//! and a thing inside the box is drawn. Two occluders never work together: what is
//! half behind one and half behind another is drawn.
//!
//! How it gets to the renderer: the same list [`Hidden`](crate::Hidden) and the draw
//! distance use, which the renderer already looks through. The game's own `Hidden` and
//! the draw distance's [`OutOfDrawRange`] are not touched.
//!
//! A game that uses none of this has none of its code: the two jobs are enlisted from
//! the `on_add` of the resource and of the component (see [`crate::jobs`]), and every
//! function here is `#[inline]` (see the top of `hits.rs` for why).
//!
//! `docs/occluders.md` is the guide.
use crate::camera::{CameraPriority, View};
use crate::draw_distance::{DrawFrom, OutOfDrawRange};
use crate::jobs::{self, State};
use crate::render::Display;
use crate::render3d::{Camera3d, Mesh3d, MeshId, Meshes};
use crate::scene::{Properties, Value};
use crate::skin::Skin;
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::system::{SystemParamItem, SystemState};
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Vec3, Vec3A};
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_rt::float::sqrt;

/// The most occluders a frame can use, whatever [`Occlusion::max_occluders`] says.
pub const MAX_OCCLUDERS: usize = 16;

/// Metres a thing must be inside a hidden volume's planes besides its own radius: room
/// for the rounding of the arithmetic, so that a ball that only touches a plane is
/// drawn.
const SLACK: f32 = 0.01;

/// On an entity: a box that nothing can be seen through, from any side. What stands
/// wholly behind it, as the camera sees it, is not drawn (once the game has an
/// [`Occlusion`]).
///
/// ```ignore
/// // A building: the box of its own mesh.
/// commands.spawn((Mesh3d::new(tower, GREY), place, Occluder::from_mesh()));
/// // A hill, which is not a box: a box inside it, given by its half sizes.
/// commands.spawn((Transform::from_xyz(0.0, 4.0, -60.0), Occluder::new(Vec3::new(30.0, 4.0, 12.0))));
/// ```
///
/// The box is in the entity's own space: it moves, turns and grows with the entity, so
/// a sliding gate or a lorry can be one. It must be solid: whatever is drawn in its
/// place must fill it from every side. A box around something with a hole (an arch, a
/// fence, a building on stilts, a mesh with see-through parts) hides what can be seen
/// through the hole. When in doubt make the box smaller: one inside the thing is
/// always right, [`Occluder::margin`] takes a little off every side.
///
/// An occluder is not used while its entity is not drawn itself: with
/// [`Hidden`](crate::Hidden) on it or above it, or with [`OutOfDrawRange`].
///
/// From Blender: the custom property `Occluder` on an object, with `OccluderMargin`
/// and `OccluderOnly` beside it. The game registers it once:
/// `app.property::<Occluder>("Occluder")`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Occluder {
    /// Half the box's size along the entity's own x, y and z, before the entity's scale.
    pub half: Vec3,
    /// The middle of the box, in the entity's own space.
    pub centre: Vec3,
    /// Metres taken off each side of the box, in the world: for a thing with thin
    /// parts that stick out (eaves, a sign, a balcony), so that they hide nothing.
    pub margin: f32,
    /// Where the box comes from.
    source: Source,
}

/// Where an [`Occluder`]'s box comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// It is what `half` and `centre` say.
    Given,
    /// Still to be taken from the entity's mesh.
    Mesh,
    /// The same, and the mesh is then taken off the entity.
    MeshOnly,
}

impl Occluder {
    /// A box of these half sizes around the entity's origin.
    #[inline]
    pub fn new(half: Vec3) -> Self {
        Occluder {
            half,
            centre: Vec3::ZERO,
            margin: 0.0,
            source: Source::Given,
        }
    }

    /// The box that holds every corner of the entity's own mesh (its [`Mesh3d`]). It
    /// is measured once, the first time the engine looks at the occluder; until then
    /// (one frame) the occluder hides nothing. Right for a mesh that is a box, or
    /// nearly; for anything else give a box that fits inside it.
    #[inline]
    pub fn from_mesh() -> Self {
        Occluder {
            source: Source::Mesh,
            ..Occluder::new(Vec3::ZERO)
        }
    }

    /// With the middle of the box here, in the entity's own space, instead of at its
    /// origin.
    #[inline]
    pub fn at(mut self, centre: Vec3) -> Self {
        self.centre = centre;
        self
    }

    /// With this many metres taken off each side.
    #[inline]
    pub fn margin(mut self, metres: f32) -> Self {
        self.margin = metres;
        self
    }

    /// For [`Occluder::from_mesh`]: the mesh is only there to give the box. Once the
    /// box has been measured the [`Mesh3d`] is taken off the entity, so it is never
    /// drawn. For a simple box modelled inside a hill or a block of houses.
    #[inline]
    pub fn only(mut self) -> Self {
        if self.source == Source::Mesh {
            self.source = Source::MeshOnly;
        }
        self
    }

    /// Whether the box is known: always, but for a [`Occluder::from_mesh`] the engine
    /// has not looked at yet.
    #[inline]
    pub fn measured(&self) -> bool {
        self.source == Source::Given
    }

    /// The box in the world, for an entity at `at`, with the margin taken off.
    #[inline]
    pub fn in_world(&self, at: &GlobalTransform) -> OccluderBox {
        let place = at.affine();
        let mut half = [
            place.matrix3.x_axis * self.half.x,
            place.matrix3.y_axis * self.half.y,
            place.matrix3.z_axis * self.half.z,
        ];
        if self.margin > 0.0 {
            for half in &mut half {
                let length = sqrt(half.length_squared());
                *half *= ((length - self.margin) / length.max(1e-6)).max(0.0);
            }
        }
        OccluderBox {
            centre: place.transform_point3a(Vec3A::from(self.centre)),
            half,
        }
    }
}

impl crate::FromProperty for Occluder {
    /// `Occluder` switched on (see [`Value::is_on`]: anything but 0 and `off`): the box
    /// of the object's mesh. `OccluderMargin` beside it is the margin in metres;
    /// `OccluderOnly`, switched on, takes the mesh off, see [`Occluder::only`].
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        if !value.is_on() {
            return None;
        }
        let occluder =
            Occluder::from_mesh().margin(all.number("OccluderMargin").unwrap_or(0.0).max(0.0));
        Some(if all.on("OccluderOnly") {
            occluder.only()
        } else {
            occluder
        })
    }
}

/// An [`Occluder`]'s box where it is in the world: its middle, and from there to the
/// middle of three of its sides. (After an entity's turn and scale the three need not
/// be at right angles, nor of one length.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OccluderBox {
    /// The middle.
    pub centre: Vec3A,
    /// From the middle to the middle of the sides at +x, +y and +z of the entity.
    pub half: [Vec3A; 3],
}

/// The sides of a box as seen from one place.
struct Sides {
    /// Out of the box through the side at + of each axis, of length 1.
    normal: [Vec3A; 3],
    /// How far each of those sides is from the middle, along its normal.
    reach: [f32; 3],
    /// A quarter of each side's area.
    area: [f32; 3],
    /// How far the eye is from the middle along each normal.
    eye: [f32; 3],
}

impl OccluderBox {
    /// The eight corners.
    #[inline]
    pub fn corners(&self) -> [Vec3; 8] {
        let mut corners = [Vec3::ZERO; 8];
        for (n, corner) in corners.iter_mut().enumerate() {
            let side = |bit: usize, axis: usize| {
                if n & bit == 0 {
                    -self.half[axis]
                } else {
                    self.half[axis]
                }
            };
            *corner = Vec3::from(self.centre + side(1, 0) + side(2, 1) + side(4, 2));
        }
        corners
    }

    /// `None`: the box is flat, there is nothing behind it.
    #[inline]
    fn sides(&self, eye: Vec3A) -> Option<Sides> {
        let mut sides = Sides {
            normal: [Vec3A::ZERO; 3],
            reach: [0.0; 3],
            area: [0.0; 3],
            eye: [0.0; 3],
        };
        let to_eye = eye - self.centre;
        for axis in 0..3 {
            let across = self.half[(axis + 1) % 3].cross(self.half[(axis + 2) % 3]);
            let area = sqrt(across.length_squared());
            if area < 1e-9 {
                return None;
            }
            let mut normal = across / area;
            let mut reach = normal.dot(self.half[axis]);
            if reach < 0.0 {
                (normal, reach) = (-normal, -reach);
            }
            if reach < 1e-5 {
                return None;
            }
            sides.normal[axis] = normal;
            sides.reach[axis] = reach;
            sides.area[axis] = area;
            sides.eye[axis] = normal.dot(to_eye);
        }
        Some(sides)
    }

    /// About how much of the picture the box covers, seen from `eye`: 0 from inside
    /// it, 1 for all of the picture. `zoom` is how much a distance at depth 1 grows on
    /// screen, across times up. What the occluders of a frame are chosen by.
    #[inline]
    fn share_of_picture(&self, eye: Vec3A, zoom: f32) -> f32 {
        let Some(sides) = self.sides(eye) else {
            return 0.0;
        };
        // Each side that faces the eye, by its area as the eye sees it.
        let mut facing = 0.0;
        for axis in 0..3 {
            let outside = sides.eye[axis].abs() - sides.reach[axis];
            if outside > 0.0 {
                facing += sides.area[axis] * outside;
            }
        }
        let apart = (eye - self.centre).length_squared();
        let apart = apart * sqrt(apart);
        (facing * zoom / apart.max(1e-6)).min(1.0)
    }

    /// The volume the box hides from `eye`. `None` when it hides nothing: the eye is
    /// inside the box, or nearer to it than `clearance` metres (give the distance from
    /// a camera to the corners of its near plane: nearer than that, the camera cuts
    /// into the thing and sees through it), or right on the line of one of its edges.
    #[inline]
    pub fn hidden_from(&self, eye: Vec3, clearance: f32) -> Option<HiddenVolume> {
        let eye = Vec3A::from(eye);
        let sides = self.sides(eye)?;
        // Which side of each pair faces the eye: +1, −1, or 0 for neither (the eye is
        // between the two).
        let mut facing = [0i8; 3];
        let mut outside = 0.0f32;
        for axis in 0..3 {
            let beyond = sides.eye[axis].abs() - sides.reach[axis];
            if beyond > 0.0 {
                facing[axis] = if sides.eye[axis] > 0.0 { 1 } else { -1 };
            }
            outside = outside.max(beyond);
        }
        if outside < clearance.max(1e-3) {
            return None;
        }
        let mut volume = HiddenVolume {
            normal: [Vec3A::ZERO; PLANES],
            offset: [0.0; PLANES],
            edges: 0,
            planes: 0,
        };
        // The outline: every edge between a side that faces the eye and one that does
        // not. A plane through the eye and the edge, the box on its inner side.
        let to_box = self.centre - eye;
        for along in 0..3 {
            let (a, b) = ((along + 1) % 3, (along + 2) % 3);
            for (side_a, side_b) in [(1i8, 1i8), (1, -1), (-1, 1), (-1, -1)] {
                if (facing[a] == side_a) == (facing[b] == side_b) {
                    continue;
                }
                let to_edge = to_box + self.half[a] * side_a as f32 + self.half[b] * side_b as f32;
                let mut normal = to_edge.cross(self.half[along]);
                let length = normal.length_squared();
                if length <= 1e-10 * to_edge.length_squared() * self.half[along].length_squared() {
                    return None;
                }
                normal /= sqrt(length);
                if normal.dot(to_box) < 0.0 {
                    normal = -normal;
                }
                volume.push(normal, -normal.dot(eye));
            }
        }
        volume.edges = volume.planes;
        // The far sides: every side the eye is not in front of.
        for axis in 0..3 {
            let normal = sides.normal[axis];
            let middle = normal.dot(self.centre);
            if facing[axis] != 1 {
                volume.push(normal, -middle - sides.reach[axis]);
            }
            if facing[axis] != -1 {
                volume.push(-normal, middle - sides.reach[axis]);
            }
        }
        Some(volume)
    }
}

/// The most planes a hidden volume has: six edges in the outline of a box seen from a
/// corner, and five sides the eye is not in front of when it faces one.
const PLANES: usize = 11;

/// What a box hides from one place: the part of the world wholly behind it. Made by
/// [`OccluderBox::hidden_from`]; [`HiddenVolume::hides`] asks whether a ball is in it.
///
/// ```ignore
/// let wall = Occluder::new(Vec3::new(5.0, 3.0, 0.5)).in_world(&GlobalTransform::IDENTITY);
/// let volume = wall.hidden_from(Vec3::new(0.0, 1.0, 10.0), 0.1).unwrap();
/// assert!(volume.hides(Vec3::new(0.0, 1.0, -10.0), 1.0)); // behind the wall
/// assert!(!volume.hides(Vec3::new(0.0, 1.0, 5.0), 1.0)); // in front of it
/// ```
#[derive(Clone, Copy, Debug)]
pub struct HiddenVolume {
    /// Each plane: its normal, of length 1, towards the inside, and what to add to a
    /// point's distance along the normal to get how far inside the point is.
    normal: [Vec3A; PLANES],
    offset: [f32; PLANES],
    /// The first `edges` are the outline's: a hidden thing is inside every one. The
    /// rest, up to `planes`, are the far sides: it is past at least one.
    edges: u8,
    planes: u8,
}

impl HiddenVolume {
    #[inline]
    fn push(&mut self, normal: Vec3A, offset: f32) {
        let at = self.planes as usize;
        if at < PLANES {
            (self.normal[at], self.offset[at]) = (normal, offset);
            self.planes += 1;
        }
    }

    /// Whether a ball is wholly hidden: nothing of it can be seen from where the
    /// volume was made for. A ball that only touches the edge of the volume is not.
    #[inline]
    pub fn hides(&self, centre: Vec3, radius: f32) -> bool {
        self.holds(Vec3A::from(centre), radius)
    }

    #[inline]
    fn holds(&self, centre: Vec3A, radius: f32) -> bool {
        let radius = radius + SLACK;
        let (edges, planes) = (self.edges as usize, self.planes as usize);
        for plane in 0..edges {
            if self.normal[plane].dot(centre) + self.offset[plane] < radius {
                return false;
            }
        }
        (edges..planes).any(|plane| self.normal[plane].dot(centre) + self.offset[plane] >= radius)
    }
}

/// Occlusion for the whole game: insert it to switch it on, change it at any time,
/// remove it to switch it off (everything is drawn again in the same frame).
///
/// ```ignore
/// commands.insert_resource(Occlusion::new());
/// // Or with other numbers: the four largest only, chosen again every eighth frame.
/// commands.insert_resource(Occlusion::new().max_occluders(4).every(8));
/// ```
///
/// What it covers: every [`Mesh3d`] (skinned ones by the ball of their pose this
/// frame) and every copy of an [`Instances`](crate::Instances) on its own. Not
/// billboards, shadows, particles or lights: those are drawn as before.
///
/// It pays where large things stand close to the camera: at street level between
/// buildings, inside a walled yard, in a canyon. It does not pay in open country or
/// from high above, where nothing stands behind anything: every mesh is then tested
/// for nothing. Remove the resource there.
///
/// Not run on a console yet.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Occlusion {
    /// How many occluders a frame uses at most: those that cover most of the picture.
    /// Every mesh in view is tested against each, so this is what the cost grows with.
    /// At most [`MAX_OCCLUDERS`].
    pub max_occluders: u8,
    /// The share of the picture an occluder must cover to be used at all, 0 to 1:
    /// with 0.02, a fiftieth of the screen. One that covers little hides little.
    pub min_screen_size: f32,
    /// The occluders are chosen once in this many frames; in between, the same ones
    /// are used from where they and the camera are now. 1 chooses every frame. Worth
    /// raising in a level with hundreds of occluders.
    pub every: u8,
    /// Where things are hidden from. Anything but [`DrawFrom::Camera`] leaves out what
    /// the camera can see: it is for looking, from a second camera, at what the game's
    /// own camera would leave out.
    pub from: DrawFrom,
}

impl Default for Occlusion {
    #[inline]
    fn default() -> Self {
        Occlusion::new()
    }
}

impl Occlusion {
    /// Eight occluders at most, each covering a fiftieth of the picture or more,
    /// chosen every frame, hidden from the camera.
    #[inline]
    pub fn new() -> Self {
        Occlusion {
            max_occluders: 8,
            min_screen_size: 0.02,
            every: 1,
            from: DrawFrom::Camera,
        }
    }

    /// At most this many occluders a frame.
    #[inline]
    pub fn max_occluders(mut self, count: u8) -> Self {
        self.max_occluders = count;
        self
    }

    /// Only occluders that cover at least this share of the picture.
    #[inline]
    pub fn min_screen_size(mut self, share: f32) -> Self {
        self.min_screen_size = share;
        self
    }

    /// The occluders are chosen once in `frames` frames.
    #[inline]
    pub fn every(mut self, frames: u8) -> Self {
        self.every = frames;
        self
    }

    /// Hidden from here instead of from the camera (for looking at what is left out).
    #[inline]
    pub fn from(mut self, from: DrawFrom) -> Self {
        self.from = from;
        self
    }
}

/// On an entity with a [`Mesh3d`] that is not drawn because it is wholly behind an
/// [`Occluder`]: put on and taken off by the engine.
///
/// ```ignore
/// // Enemies behind a wall think a little less.
/// fn think(enemies: Query<&mut Enemy, Without<Occluded>>) { .. }
/// ```
///
/// It is looked at again every frame the entity is in view and in range. While the
/// entity is out of view or out of the draw distance it is not tested, and keeps the
/// marker it had: nobody saw it then either. Removing it by hand does nothing lasting.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Occluded;

/// What occlusion did in the last frame. A resource the engine inserts the first time
/// a game uses an [`Occlusion`] or an [`Occluder`].
#[derive(Resource, Default)]
pub struct OcclusionStats {
    /// Occluders used in the last frame.
    pub used: u32,
    /// Occluders looked at the last time they were chosen from.
    pub known: u32,
    /// Meshes and copies tested against the occluders: those in view and in range.
    pub tested: u32,
    /// Entities left out of the last frame for being behind an occluder.
    pub hidden: u32,
    /// Copies of [`Instances`](crate::Instances) left out.
    pub copies: u32,
    /// Frames counted, for [`Occlusion::every`].
    frame: u32,
    /// Entities that carry [`Occluded`], in view or not.
    marked: u32,
    /// The occluders chosen, the one that covers most first.
    chosen: Vec<Entity>,
    /// Those of them in use this frame, and what each hides.
    occluders: Vec<Entity>,
    volumes: Vec<HiddenVolume>,
    /// The entities left out, in the order of their numbers.
    list: Vec<Entity>,
    /// The markers to change this frame (kept to reuse its memory).
    marks: Vec<(Entity, bool)>,
    /// Occluders whose box is still to be taken from their mesh.
    unmeasured: Vec<Entity>,
    /// Choose again next frame, whatever [`Occlusion::every`] says.
    again: bool,
}

impl OcclusionStats {
    /// The occluders used in the last frame, the one that covers most of the picture
    /// first.
    #[inline]
    pub fn occluders(&self) -> &[Entity] {
        &self.occluders
    }

    /// What each of [`OcclusionStats::occluders`] hid, in the same order.
    #[inline]
    pub fn volumes(&self) -> &[HiddenVolume] {
        &self.volumes
    }

    /// The entities not drawn for being behind an occluder, in the order of their
    /// numbers.
    #[inline]
    pub fn undrawn(&self) -> &[Entity] {
        &self.list
    }
}

/// The first [`Occlusion`] or [`Occluder`] of a game puts the two jobs on the plugin's
/// late list: one before the others, one after them all (the draw distance's included,
/// which is why that one's rank is one less).
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late_first::<Occluded>(&mut world, jobs::BEND, clear);
    jobs::enlist_late_first::<Occlusion>(&mut world, u8::MAX, occlude);
}

/// Empties the renderer's list of what is not drawn, before the job of
/// [`Hidden`](crate::Hidden) fills it (in a game without a `Hidden`, nothing else
/// would empty it).
#[inline]
fn clear(world: &mut World, _: &mut State, _: Duration) {
    if let Some(extra) = crate::render::extra(world) {
        extra.hidden.clear();
    }
}

/// A mesh's ball in the world: its centre, and its radius by the largest of the
/// entity's three scales.
#[inline]
fn ball_in_world(at: &GlobalTransform, (centre, radius): (Vec3, f32)) -> (Vec3A, f32) {
    let place = at.affine();
    let turn = place.matrix3;
    let scale = sqrt(
        turn.x_axis
            .length_squared()
            .max(turn.y_axis.length_squared())
            .max(turn.z_axis.length_squared()),
    );
    (
        place.translation + turn * Vec3A::from(centre),
        radius * scale,
    )
}

/// The edge of the view, as planes in the world: near, then the four sides.
struct Edge {
    normal: [Vec3A; 5],
    offset: [f32; 5],
}

impl Edge {
    /// For a camera at `eye` whose picture grows by `zoom` (across, up) at depth 1.
    #[inline]
    fn new(eye: &Transform, near: f32, zoom: (f32, f32)) -> Edge {
        let right = Vec3A::from(eye.rotation * Vec3::X);
        let up = Vec3A::from(eye.rotation * Vec3::Y);
        let ahead = Vec3A::from(eye.rotation * Vec3::NEG_Z);
        let across = 1.0 / sqrt(zoom.0 * zoom.0 + 1.0);
        let upright = 1.0 / sqrt(zoom.1 * zoom.1 + 1.0);
        let normal = [
            ahead,
            (ahead - right * zoom.0) * across,
            (ahead + right * zoom.0) * across,
            (ahead - up * zoom.1) * upright,
            (ahead + up * zoom.1) * upright,
        ];
        let from = Vec3A::from(eye.translation);
        let mut offset = normal.map(|normal| -normal.dot(from));
        offset[0] -= near;
        Edge { normal, offset }
    }

    /// Whether any of a ball may be in view. (Never "no" for a ball that is.)
    #[inline]
    fn reaches(&self, centre: Vec3A, radius: f32) -> bool {
        (0..5).all(|plane| self.normal[plane].dot(centre) + self.offset[plane] > -radius)
    }
}

/// Every mesh, with what says whether it is tested.
type Parts<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlobalTransform,
        &'static Mesh3d,
        Has<Occluded>,
        Has<OutOfDrawRange>,
        Has<Skin>,
    ),
>;

/// What [`occlude`] reads. Nothing here is changed through it: the job takes what it
/// changes out of the world first, so that it can read the game's meshes beside these.
/// (Every query here is of a type nothing else in the engine asks for: see
/// docs/inside/program-size.md, "One piece a crate".)
type Reading<'w, 's> = (
    Option<Res<'w, Occlusion>>,
    Option<Res<'w, View>>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static Camera3d,
            &'static GlobalTransform,
            Option<&'static CameraPriority>,
            Has<Occluded>,
        ),
    >,
    Query<
        'w,
        's,
        (
            Entity,
            &'static Occluder,
            &'static GlobalTransform,
            Has<Occluded>,
            Has<OutOfDrawRange>,
        ),
    >,
    Parts<'w, 's>,
);

/// What the job changes of the renderer's: the copies of meshes and the list of what
/// is not drawn, taken out of the [`Display`] for the while; and what it reads there:
/// the meshes bent this frame, and the shape of the TV's picture.
struct Lists {
    objects: Vec<(Mesh3d, GlobalTransform, Entity)>,
    hidden: Vec<Entity>,
    bent: Vec<crate::skin::Bent>,
    aspect: f32,
    /// Where things are hidden from, when that is not the camera.
    elsewhere: Option<Vec3>,
}

/// The job: chooses the frame's occluders, marks what is wholly behind one with
/// [`Occluded`], and takes it out of what the renderer is handed this frame. It runs
/// after every other late job, so the camera is where this frame is drawn from, and
/// what the game hid or the draw distance left out is already listed.
fn occlude(world: &mut World, state: &mut State, _: Duration) {
    if !world.contains_resource::<OcclusionStats>() {
        world.insert_resource(OcclusionStats::default());
    }
    // What is changed, out of the world: the renderer's lists and the counts.
    let Some(mut display) = world.get_resource_mut::<Display>() else {
        return;
    };
    let display = display.bypass_change_detection();
    let mut lists = Lists {
        objects: core::mem::take(&mut display.extra.objects),
        hidden: core::mem::take(&mut display.extra.hidden),
        bent: core::mem::take(&mut display.extra.bent),
        aspect: display.aspect().ratio(),
        elsewhere: None,
    };
    display.extra.drop_hidden = Some(crate::render3d::drop_hidden);
    let mut stats = match world.get_resource_mut::<OcclusionStats>() {
        Some(mut stats) => core::mem::take(stats.bypass_change_detection()),
        None => OcclusionStats::default(),
    };
    // (Looked up here and not by a query of the job's: each kind of query is some ten
    // kilobytes of program.)
    lists.elsewhere = match world.get_resource::<Occlusion>().map(|game| game.from) {
        Some(DrawFrom::Entity(entity)) => world
            .get::<GlobalTransform>(entity)
            .map(GlobalTransform::translation),
        Some(DrawFrom::Point(point)) => Some(point),
        _ => None,
    };
    // The rest is only read, the game's meshes beside it.
    let reading = state.get_or_insert_with(|| Box::new(SystemState::<Reading>::new(world)));
    if let Some(reading) = reading.downcast_mut::<SystemState<Reading>>()
        && let Some(meshes) = world.get_resource::<Meshes>()
        && let Ok(params) = reading.get(world)
    {
        occlude_with(params, meshes, &mut stats, &mut lists);
    }
    // The markers that changed. (An entity despawned this frame: nothing.)
    let mut marks = core::mem::take(&mut stats.marks);
    for (entity, hide) in marks.drain(..) {
        if let Ok(mut entity) = world.get_entity_mut(entity) {
            if hide {
                entity.insert(Occluded);
            } else {
                entity.remove::<Occluded>();
            }
        }
    }
    stats.marks = marks;
    // The boxes still to be taken from meshes: used from the next frame on.
    let mut unmeasured = core::mem::take(&mut stats.unmeasured);
    for entity in unmeasured.drain(..) {
        stats.again |= measure(world, entity);
    }
    stats.unmeasured = unmeasured;
    // And everything back where it was taken from.
    if let Some(mut display) = world.get_resource_mut::<Display>() {
        let display = display.bypass_change_detection();
        display.extra.objects = lists.objects;
        display.extra.hidden = lists.hidden;
        display.extra.bent = lists.bent;
    }
    if let Some(mut kept) = world.get_resource_mut::<OcclusionStats>() {
        *kept.bypass_change_detection() = stats;
    }
}

/// Gives an [`Occluder::from_mesh`] the box of its entity's mesh. `false` while the
/// entity has no mesh yet.
#[inline]
fn measure(world: &mut World, entity: Entity) -> bool {
    let Some(part) = world.get::<Mesh3d>(entity).copied() else {
        return false;
    };
    let Some((low, high)) = world
        .get_resource::<Meshes>()
        .and_then(|meshes| meshes.get(part.mesh))
        .map(|mesh| mesh.corner_box())
    else {
        return false;
    };
    let Some(mut occluder) = world.get_mut::<Occluder>(entity) else {
        return false;
    };
    let only = occluder.source == Source::MeshOnly;
    occluder.half = (high - low) * 0.5;
    occluder.centre = (high + low) * 0.5;
    occluder.source = Source::Given;
    if only && let Ok(mut entity) = world.get_entity_mut(entity) {
        entity.remove::<Mesh3d>();
    }
    true
}

#[inline]
fn occlude_with(
    (game, view, cameras, occluders, parts): SystemParamItem<Reading>,
    meshes: &Meshes,
    stats: &mut OcclusionStats,
    lists: &mut Lists,
) {
    stats.occluders.clear();
    stats.volumes.clear();
    stats.list.clear();
    (stats.used, stats.tested, stats.hidden, stats.copies) = (0, 0, 0, 0);
    // The camera this frame is drawn from: what the cameras' job has left, or else the
    // one the renderer will pick.
    let camera = view.and_then(|view| view.next).or_else(|| {
        crate::camera::pick(cameras.iter().map(|(entity, lens, at, priority, _)| {
            (
                priority.map_or(0, |priority| priority.0),
                entity,
                (*lens, at.compute_transform()),
            )
        }))
    });
    let (Some(game), Some((lens, eye))) = (game, camera) else {
        // Switched off, or nothing to see from: everything is drawn again.
        unmark_all(&parts, stats);
        return;
    };
    let projection = crate::render3d::perspective(
        lens.fov_degrees.to_radians(),
        lists.aspect,
        lens.near,
        lens.far,
    );
    let zoom = (projection.x_axis.x, projection.y_axis.y);
    // Nearer to a box than the corners of the near plane are to the camera, the
    // camera may cut into what the box stands for.
    let clearance = lens.near * sqrt(1.0 + 1.0 / (zoom.0 * zoom.0) + 1.0 / (zoom.1 * zoom.1));
    // Where from, and the edge of the view: only what the camera itself sees is worth
    // testing. (Hidden from somewhere else, everything is tested.)
    let (from, edge) = match lists.elsewhere {
        None => (eye.translation, Some(Edge::new(&eye, lens.near, zoom))),
        Some(point) => (point, None),
    };
    let eye = Vec3A::from(from);
    let in_view = |centre: Vec3A, radius: f32| {
        edge.as_ref()
            .is_none_or(|edge| edge.reaches(centre, radius))
    };

    // Choosing: every `every` frames, and at once when the settings have changed.
    let frame = stats.frame;
    stats.frame = frame.wrapping_add(1);
    let most = (game.max_occluders as usize).min(MAX_OCCLUDERS);
    if stats.again || game.is_changed() || frame.is_multiple_of(game.every.max(1) as u32) {
        stats.again = false;
        let mut best = [(0.0f32, Entity::PLACEHOLDER); MAX_OCCLUDERS];
        let mut count = 0;
        stats.known = 0;
        for (entity, occluder, at, occluded, far) in &occluders {
            stats.known += 1;
            if !occluder.measured() {
                stats.unmeasured.push(entity);
                continue;
            }
            // One that is not drawn hides nothing; one that is itself hidden by an
            // occluder hides nothing more than that one does.
            if far || occluded || lists.hidden.binary_search(&entity).is_ok() {
                continue;
            }
            let placed = occluder.in_world(at);
            let [a, b, c] = placed.half;
            let radius = sqrt(3.0 * (a.length_squared() + b.length_squared() + c.length_squared()));
            if !in_view(placed.centre, radius) {
                continue;
            }
            let share = placed.share_of_picture(eye, zoom.0 * zoom.1);
            if share <= 0.0 || share < game.min_screen_size {
                continue;
            }
            // Into the list of the best so far, the largest first.
            let mut at = count.min(most);
            while at > 0 && best[at - 1].0 < share {
                at -= 1;
            }
            if at < most {
                let last = count.min(most - 1);
                best.copy_within(at..last, at + 1);
                best[at] = (share, entity);
                count = (count + 1).min(most);
            }
        }
        stats.chosen.clear();
        stats
            .chosen
            .extend(best[..count].iter().map(|(_, entity)| *entity));
    }
    // What each of the chosen hides from where the camera is now.
    for &entity in &stats.chosen {
        let Ok((_, occluder, at, _, far)) = occluders.get(entity) else {
            continue;
        };
        if far || !occluder.measured() || lists.hidden.binary_search(&entity).is_ok() {
            continue;
        }
        if let Some(volume) = occluder
            .in_world(at)
            .hidden_from(Vec3::from(eye), clearance)
        {
            stats.occluders.push(entity);
            stats.volumes.push(volume);
        }
    }
    stats.used = stats.volumes.len() as u32;
    if stats.volumes.is_empty() {
        unmark_all(&parts, stats);
        return;
    }
    let volumes = &stats.volumes[..];
    let hides =
        |centre: Vec3A, radius: f32| volumes.iter().any(|volume| volume.holds(centre, radius));

    // Every mesh in view and in range, by its ball.
    let (mut tested, mut marked) = (0, 0);
    for (entity, at, part, was, far, skinned) in &parts {
        marked += was as u32;
        if far {
            continue;
        }
        // (A mesh bent by bones: the ball of this frame's pose, which the bones' job
        // has left. Without one, it is not bent this frame and nothing is known.)
        let ball = if skinned {
            lists
                .bent
                .binary_search_by_key(&entity, |bent| bent.0)
                .ok()
                .map(|found| (lists.bent[found].2, lists.bent[found].3))
        } else {
            meshes.get(part.mesh).map(|mesh| mesh.ball())
        };
        let Some(ball) = ball else {
            continue;
        };
        let (centre, radius) = ball_in_world(at, ball);
        if !in_view(centre, radius) {
            continue;
        }
        tested += 1;
        let hide = hides(centre, radius);
        if hide != was {
            stats.marks.push((entity, hide));
            marked = if hide { marked + 1 } else { marked - 1 };
        }
        if hide {
            stats.list.push(entity);
        }
    }
    stats.marked = marked;
    jobs::in_entity_order(&mut stats.list, |entity| *entity);

    // The copies of `Instances`, each by its own ball. (No marker: a copy is no entity.)
    let before = lists.objects.len();
    if before > 0 {
        let mut known: Option<(MeshId, (Vec3, f32))> = None;
        lists.objects.retain(|(part, at, _)| {
            let ball = match known {
                Some((mesh, ball)) if mesh == part.mesh => ball,
                _ => {
                    let ball = meshes
                        .get(part.mesh)
                        .map_or((Vec3::ZERO, f32::INFINITY), |mesh| mesh.ball());
                    known = Some((part.mesh, ball));
                    ball
                }
            };
            let (centre, radius) = ball_in_world(at, ball);
            if !radius.is_finite() || !in_view(centre, radius) {
                return true;
            }
            tested += 1;
            !hides(centre, radius)
        });
    }
    stats.copies = (before - lists.objects.len()) as u32;
    stats.tested = tested;
    stats.hidden = stats.list.len() as u32;
    // Onto the list of what is not drawn, beside what the game has hidden and what is
    // too far.
    if !stats.list.is_empty() {
        lists.hidden.extend_from_slice(&stats.list);
        jobs::in_entity_order(&mut lists.hidden, |entity| *entity);
        lists.hidden.dedup();
    }
}

/// Takes the marker off everything that carries it: nothing is hidden this frame.
#[inline]
fn unmark_all(parts: &Parts, stats: &mut OcclusionStats) {
    if stats.marked > 0 {
        for (entity, _, _, was, ..) in parts {
            if was {
                stats.marks.push((entity, false));
            }
        }
        stats.marked = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromProperty;
    use bevy_math::{Mat3A, Quat};

    /// A wall 10 m wide, 6 m high and 1 m thick, standing on the origin across x.
    fn wall() -> OccluderBox {
        Occluder::new(Vec3::new(5.0, 3.0, 0.5))
            .at(Vec3::new(0.0, 3.0, 0.0))
            .in_world(&GlobalTransform::IDENTITY)
    }

    const EYE: Vec3 = Vec3::new(0.0, 1.5, 10.0);

    /// Whether the straight line from `eye` to `point` passes through the box.
    fn blocked(placed: &OccluderBox, eye: Vec3A, point: Vec3A) -> bool {
        let into = Mat3A::from_cols(placed.half[0], placed.half[1], placed.half[2]).inverse();
        let (from, to) = (into * (eye - placed.centre), into * (point - placed.centre));
        let (mut enter, mut leave) = (0.0f32, 1.0f32);
        for axis in 0..3 {
            let (a, b) = (from[axis], to[axis]);
            if (a - b).abs() < 1e-9 {
                if a.abs() > 1.0 {
                    return false;
                }
                continue;
            }
            let (one, other) = ((-1.0 - a) / (b - a), (1.0 - a) / (b - a));
            enter = enter.max(one.min(other));
            leave = leave.min(one.max(other));
        }
        enter <= leave
    }

    /// Numbers from 0 to 1 that are the same on every machine.
    struct Dice(u32);

    impl Dice {
        fn roll(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 8) as f32 / 16_777_216.0
        }

        fn between(&mut self, low: f32, high: f32) -> f32 {
            low + (high - low) * self.roll()
        }

        fn point(&mut self, reach: f32) -> Vec3 {
            Vec3::new(
                self.between(-reach, reach),
                self.between(-reach, reach),
                self.between(-reach, reach),
            )
        }
    }

    #[test]
    fn what_is_wholly_behind_is_hidden() {
        let volume = wall().hidden_from(EYE, 0.1).unwrap();
        assert!(volume.hides(Vec3::new(0.0, 1.5, -10.0), 1.0));
        assert!(volume.hides(Vec3::new(3.0, 2.0, -4.0), 0.5));
        // However far: the volume has no far end. (What is past the camera's far
        // distance is not drawn anyway, and neither is an occluder out there: what
        // stands behind it on the same line of sight is farther still.)
        assert!(volume.hides(Vec3::new(0.0, 1.5, -10_000.0), 50.0));
    }

    #[test]
    fn what_is_in_front_or_inside_is_not() {
        let volume = wall().hidden_from(EYE, 0.1).unwrap();
        // Between the eye and the wall, on the line to its middle.
        assert!(!volume.hides(Vec3::new(0.0, 1.5, 5.0), 0.5));
        // Right in front of the wall, and half sunk into its front.
        assert!(!volume.hides(Vec3::new(0.0, 1.5, 1.2), 0.5));
        assert!(!volume.hides(Vec3::new(0.0, 1.5, 0.5), 0.3));
        // Inside it: a door set into the wall is drawn.
        assert!(!volume.hides(Vec3::new(0.0, 1.5, 0.0), 0.2));
        // Half out of its back.
        assert!(!volume.hides(Vec3::new(0.0, 1.5, -0.6), 0.3));
        // Clear of its back: hidden.
        assert!(volume.hides(Vec3::new(0.0, 1.5, -0.9), 0.3));
        // Behind the eye.
        assert!(!volume.hides(Vec3::new(0.0, 1.5, 20.0), 0.5));
    }

    #[test]
    fn what_shows_past_an_edge_is_not_hidden() {
        let volume = wall().hidden_from(EYE, 0.1).unwrap();
        // From 10 m in front, 10 m behind the wall, its shadow is 20 m wide: a ball of
        // 1 m is hidden with its middle up to a little under 9 m from the line, shows
        // past the edge from there to 11 m, and is in plain sight beyond.
        let behind = |x: f32| volume.hides(Vec3::new(x, 1.5, -10.0), 1.0);
        assert!(behind(8.5) && behind(-8.5));
        assert!(!behind(9.5) && !behind(-9.5));
        assert!(!behind(10.5) && !behind(12.0));
        // The same over the top: the eye is 1.5 m up, the wall 6 m high.
        let above = |y: f32| volume.hides(Vec3::new(0.0, y, -10.0), 1.0);
        assert!(above(9.0) && !above(10.0) && !above(12.0));
        // And under the wall's foot there is nothing to see past: the ground is the
        // game's to stand it on. A ball that reaches below the foot is not hidden.
        assert!(!volume.hides(Vec3::new(0.0, -1.0, -10.0), 1.0));
    }

    #[test]
    fn from_inside_or_too_near_nothing_is_hidden() {
        let placed = wall();
        // Inside the box.
        assert!(placed.hidden_from(Vec3::new(0.0, 3.0, 0.0), 0.1).is_none());
        assert!(placed.hidden_from(Vec3::new(4.9, 0.1, 0.4), 0.1).is_none());
        // 30 cm in front of it with a clearance of 50 cm: the camera's near plane
        // would cut into the wall.
        assert!(placed.hidden_from(Vec3::new(0.0, 1.5, 0.8), 0.5).is_none());
        assert!(placed.hidden_from(Vec3::new(0.0, 1.5, 0.8), 0.2).is_some());
        // A box with no thickness is no box.
        let flat = Occluder::new(Vec3::new(5.0, 3.0, 0.0)).in_world(&GlobalTransform::IDENTITY);
        assert!(flat.hidden_from(EYE, 0.1).is_none());
    }

    #[test]
    fn a_wall_that_runs_on_behind_the_camera_still_hides() {
        // A wall 200 m long beside the camera, which stands at its middle, 3 m from
        // it: half of the wall is behind the camera whichever way it looks.
        let long = Occluder::new(Vec3::new(0.5, 4.0, 100.0))
            .at(Vec3::new(0.0, 4.0, 0.0))
            .in_world(&GlobalTransform::IDENTITY);
        let volume = long.hidden_from(Vec3::new(3.5, 1.5, 0.0), 0.5).unwrap();
        // Behind the wall: ahead, level and behind the camera alike.
        for z in [-40.0, 0.0, 40.0] {
            assert!(volume.hides(Vec3::new(-6.0, 1.5, z), 1.0));
        }
        // On the camera's own side of it.
        for z in [-40.0, 0.0, 40.0] {
            assert!(!volume.hides(Vec3::new(6.0, 1.5, z), 1.0));
        }
        // Past the wall's end and still behind it: the line of sight meets the wall
        // 44 m along. Far enough past the end, it goes round.
        assert!(volume.hides(Vec3::new(-6.0, 1.5, 140.0), 1.0));
        assert!(!volume.hides(Vec3::new(-6.0, 1.5, 400.0), 1.0));
    }

    #[test]
    fn the_box_turns_and_grows_with_its_entity() {
        // The wall turned a quarter about the upright axis, twice as high, and moved.
        let at = GlobalTransform::from(
            Transform::from_xyz(20.0, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_y(core::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(1.0, 2.0, 1.0)),
        );
        let placed = Occluder::new(Vec3::new(5.0, 3.0, 0.5))
            .at(Vec3::new(0.0, 3.0, 0.0))
            .in_world(&at);
        assert!((placed.centre - Vec3A::new(20.0, 6.0, 0.0)).length() < 1e-4);
        // It now runs along z, from −5 to 5, and is 12 m high.
        let volume = placed.hidden_from(Vec3::new(10.0, 1.5, 0.0), 0.1).unwrap();
        assert!(volume.hides(Vec3::new(30.0, 1.5, 0.0), 1.0));
        assert!(volume.hides(Vec3::new(30.0, 20.0, 8.0), 1.0));
        assert!(!volume.hides(Vec3::new(30.0, 1.5, 11.5), 1.0));
        assert!(!volume.hides(Vec3::new(15.0, 1.5, 0.0), 1.0));
        // Where it stood before there is nothing now.
        assert!(!volume.hides(Vec3::new(0.0, 1.5, -10.0), 1.0));
    }

    #[test]
    fn a_margin_takes_metres_off_every_side() {
        let at = GlobalTransform::from(Transform::from_scale(Vec3::splat(2.0)));
        let placed = Occluder::new(Vec3::new(5.0, 3.0, 1.0))
            .margin(0.5)
            .in_world(&at);
        // 10, 6 and 2 m after the scale; half a metre less each.
        let lengths = placed.half.map(|half| half.length());
        assert!((lengths[0] - 9.5).abs() < 1e-4);
        assert!((lengths[1] - 5.5).abs() < 1e-4);
        assert!((lengths[2] - 1.5).abs() < 1e-4);
        // A margin larger than the box leaves nothing, and nothing is hidden.
        let gone = Occluder::new(Vec3::new(5.0, 3.0, 0.2))
            .margin(0.5)
            .in_world(&GlobalTransform::IDENTITY);
        assert!(gone.hidden_from(EYE, 0.1).is_none());
    }

    #[test]
    fn nothing_hidden_can_be_seen() {
        // Boxes of every size, turned, stretched and slanted; eyes and balls all
        // round them. Whenever a ball is called hidden, the straight line from the
        // eye to its middle and to points all over its surface passes through the box.
        let mut dice = Dice(2026);
        let (mut hidden, mut volumes) = (0, 0);
        for _ in 0..400 {
            let turn = Quat::from_euler(
                bevy_math::EulerRot::YXZ,
                dice.between(-3.0, 3.0),
                dice.between(-1.5, 1.5),
                dice.between(-3.0, 3.0),
            );
            let parent = GlobalTransform::from(
                Transform::from_rotation(Quat::from_rotation_z(dice.between(-1.0, 1.0)))
                    .with_scale(Vec3::new(1.0, dice.between(0.5, 2.0), 1.0)),
            );
            let child = Transform::from_translation(dice.point(10.0))
                .with_rotation(turn)
                .with_scale(Vec3::new(
                    dice.between(0.5, 3.0),
                    dice.between(0.5, 3.0),
                    dice.between(0.5, 3.0),
                ));
            let at = parent.mul_transform(child);
            let placed = Occluder::new(Vec3::new(
                dice.between(0.5, 6.0),
                dice.between(0.5, 6.0),
                dice.between(0.5, 6.0),
            ))
            .at(dice.point(2.0))
            .in_world(&at);
            for _ in 0..8 {
                let eye = Vec3::from(placed.centre) + dice.point(40.0);
                let Some(volume) = placed.hidden_from(eye, 0.2) else {
                    assert!(
                        !blocked(&placed, Vec3A::from(eye), Vec3A::from(eye))
                            || placed.sides(Vec3A::from(eye)).is_some()
                    );
                    continue;
                };
                volumes += 1;
                for _ in 0..60 {
                    // Mostly on the far side of the box from the eye, where the
                    // hidden ones are.
                    let away = (Vec3::from(placed.centre) - eye) * dice.between(0.2, 3.0);
                    let centre = Vec3::from(placed.centre) + away + dice.point(8.0);
                    let radius = dice.between(0.1, 3.0);
                    if !volume.hides(centre, radius) {
                        continue;
                    }
                    hidden += 1;
                    assert!(blocked(&placed, Vec3A::from(eye), Vec3A::from(centre)));
                    for _ in 0..24 {
                        let out = dice.point(1.0).normalize_or_zero() * radius;
                        let point = Vec3A::from(centre + out);
                        assert!(
                            blocked(&placed, Vec3A::from(eye), point),
                            "seen: {point:?} of a ball at {centre:?} from {eye:?} past {placed:?}"
                        );
                        // And it is behind the box, not in it.
                        let into = Mat3A::from_cols(placed.half[0], placed.half[1], placed.half[2])
                            .inverse();
                        let inside = into * (point - placed.centre);
                        assert!(inside.abs().max_element() > 1.0);
                    }
                }
            }
        }
        // (Not for nothing: thousands of balls were hidden.)
        assert!(volumes > 2000 && hidden > 5000, "{volumes} {hidden}");
    }

    #[test]
    fn nearer_and_larger_covers_more_of_the_picture() {
        let placed = wall();
        let zoom = 1.3 * 1.73;
        let share = |z: f32| placed.share_of_picture(Vec3A::new(0.0, 3.0, z), zoom);
        assert!(share(5.0) > share(20.0) && share(20.0) > share(80.0));
        // 60 square metres 80 m away, on a screen about 123 by 92 m wide there:
        // a little over half a hundredth of it.
        assert!((share(80.0) - 0.0053).abs() < 0.001, "{}", share(80.0));
        // Seen end on it is a tenth as wide.
        let end_on = placed.share_of_picture(Vec3A::new(80.0, 3.0, 0.0), zoom);
        assert!(end_on < share(80.0) * 0.15);
        // From inside, nothing; never more than all of the picture.
        assert_eq!(
            placed.share_of_picture(Vec3A::new(0.0, 3.0, 0.0), zoom),
            0.0
        );
        assert!(share(0.6) <= 1.0);
    }

    #[test]
    fn the_edge_of_the_view_is_where_the_camera_says() {
        // Looking along −z from the origin: 60 degrees upright, on a 4:3 screen.
        let eye = Transform::IDENTITY;
        let edge = Edge::new(&eye, 1.0, (1.299, 1.732));
        let reaches =
            |x: f32, y: f32, z: f32, radius: f32| edge.reaches(Vec3A::new(x, y, z), radius);
        assert!(reaches(0.0, 0.0, -10.0, 0.5));
        // Behind the camera, and nearer than its near distance.
        assert!(!reaches(0.0, 0.0, 10.0, 0.5));
        assert!(!reaches(0.0, 0.0, -0.2, 0.5));
        assert!(reaches(0.0, 0.0, -0.2, 1.0));
        // At 10 m the picture is 7.7 m to each side and 5.77 m up and down.
        assert!(reaches(7.0, 0.0, -10.0, 0.1) && !reaches(8.5, 0.0, -10.0, 0.1));
        assert!(reaches(8.5, 0.0, -10.0, 1.0));
        assert!(reaches(0.0, -5.0, -10.0, 0.1) && !reaches(0.0, -6.5, -10.0, 0.1));
        // A camera turned round sees the other way.
        let back = Transform::from_rotation(Quat::from_rotation_y(core::f32::consts::PI));
        let edge = Edge::new(&back, 1.0, (1.299, 1.732));
        assert!(edge.reaches(Vec3A::new(0.0, 0.0, 10.0), 0.5));
        assert!(!edge.reaches(Vec3A::new(0.0, 0.0, -10.0), 0.5));
    }

    #[test]
    fn the_blender_property_makes_the_box_of_the_mesh() {
        let none = Properties(Vec::new());
        let made =
            |value: f32, all: &Properties| Occluder::from_property(&Value::Number(value), all);
        assert_eq!(made(1.0, &none), Some(Occluder::from_mesh()));
        assert_eq!(made(0.0, &none), None);
        let with = |name: &str, value: f32| {
            Properties(alloc::vec![(
                alloc::string::String::from(name),
                Value::Number(value)
            )])
        };
        assert_eq!(
            made(1.0, &with("OccluderMargin", 0.4)),
            Some(Occluder::from_mesh().margin(0.4))
        );
        assert_eq!(
            made(1.0, &with("OccluderOnly", 1.0)),
            Some(Occluder::from_mesh().only())
        );
        assert_eq!(
            made(1.0, &with("OccluderOnly", 0.0)),
            Some(Occluder::from_mesh())
        );
        // On and off by the one rule for every switch.
        let text = |word: &str| Value::Text(alloc::string::String::from(word));
        assert_eq!(
            Occluder::from_property(&text("on"), &none),
            Some(Occluder::from_mesh())
        );
        assert_eq!(Occluder::from_property(&text("off"), &none), None);
        // A box from a mesh is not known until it has been measured; `only` is for
        // those alone.
        assert!(!Occluder::from_mesh().measured());
        assert!(Occluder::new(Vec3::ONE).measured());
        assert_eq!(Occluder::new(Vec3::ONE).only(), Occluder::new(Vec3::ONE));
    }
}
