//! Billboards: flat pictures that stand in the 3D world and always face the camera.
//!
//! A tree far away, a pickup, a puff of smoke, a name over a head: a picture is enough
//! for them, as long as it turns with the camera. A [`Billboard`] is a [`Sprite`] with
//! a place in the world: its size is in metres, it shrinks with distance, and it is
//! hidden by whatever stands in front of it.
//!
//! # How it is drawn
//!
//! As one sprite of the graphics chip: an upright rectangle on the screen, at one
//! depth. The CPU works out where the billboard's middle is on screen and how large a
//! metre is there, and sends five register writes. The other way would be two
//! triangles through the mesh path: eighteen quadwords of corners rewritten every
//! frame for the vector unit, which would then work out six corners where one point
//! does. A picture that faces the camera has one depth all over and no perspective
//! across it, which is exactly what a sprite is.
//!
//! What follows from that: a billboard stays upright on the screen when the camera
//! rolls, and it is drawn after all the meshes, see-through ones included.
//!
//! [`Sprite`]: crate::Sprite
use crate::Color;
use crate::camera::View;
use crate::jobs::{self, State};
use crate::render::TextureId;
use crate::sheet::SpriteAnimation;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_gs::{Packet, Screen, Texture};

/// A picture in the 3D world that faces the camera, at the entity's `Transform`.
///
/// ```ignore
/// commands.spawn((
///     // A tree two metres wide and three high, standing on its entity's place.
///     Billboard::new(tree_texture, Vec2::new(2.0, 3.0)).standing(),
///     Transform::from_xyz(4.0, 0.0, -12.0),
/// ));
/// ```
///
/// With a [`SpriteAnimation`] on the same entity (and no `Sprite`), the billboard
/// shows that animation's frames.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
#[require(Transform)]
pub struct Billboard {
    /// The picture it shows.
    pub texture: TextureId,
    /// Width and height in the world, in metres (times the entity's scale).
    pub size: Vec2,
    /// Part of the texture to show, as (left, top, right, bottom) in texels; `None` =
    /// all of it. [`SpriteSheet::region`](crate::SpriteSheet::region) gives a frame's.
    pub region: Option<(u32, u32, u32, u32)>,
    /// Multiplies the texture's colour: white leaves it unchanged.
    pub tint: Color,
    /// 255 = as opaque as the texture says, 0 = invisible.
    pub opacity: u8,
    /// Where the picture is relative to the entity's place, in widths and heights:
    /// (0, 0) centres it there, (0, 0.5) stands it on that point.
    pub offset: Vec2,
    /// Stay upright in the world and turn only about the vertical axis, as a tree
    /// does: seen from above it gets shorter. Otherwise it faces the camera fully and
    /// looks the same from every side, as a spark does.
    pub upright: bool,
    /// Pixels whose alpha (0..=255) is below this are left out and the rest hide what
    /// is behind them: shapes cut out of a texture, in any order. `None` for soft
    /// pictures (smoke, a glow): every pixel is mixed over what is behind it, such
    /// billboards are drawn after the others from the farthest to the nearest, and
    /// they hide nothing.
    pub cutout: Option<u8>,
}

impl Billboard {
    /// The whole texture, `size` metres wide and high, centred on the entity, facing
    /// the camera fully, cut out where the texture is less than half opaque.
    pub fn new(texture: TextureId, size: Vec2) -> Self {
        Billboard {
            texture,
            size,
            region: None,
            tint: Color(255, 255, 255),
            opacity: 255,
            offset: Vec2::ZERO,
            upright: false,
            cutout: Some(128),
        }
    }

    /// Upright, with its bottom edge at the entity's place: a tree, a lamp post, a
    /// character seen from afar.
    pub fn standing(mut self) -> Self {
        (self.upright, self.offset) = (true, Vec2::new(0.0, 0.5));
        self
    }

    /// Shows only this part of the texture (texels: left, top, right, bottom).
    pub fn region(mut self, region: (u32, u32, u32, u32)) -> Self {
        self.region = Some(region);
        self
    }

    /// Mixed softly over what is behind it instead of cut out (see
    /// [`Billboard::cutout`]).
    pub fn soft(mut self) -> Self {
        self.cutout = None;
        self
    }
}

/// A billboard as the renderer gets it: what it looks like, where its entity is, and
/// the entity's scale across and up.
#[derive(Clone, Copy)]
pub(crate) struct Item {
    /// Whose it is, and where that is: what the draw distance looks at.
    pub(crate) entity: Entity,
    billboard: Billboard,
    pub(crate) at: Vec3,
    scale: Vec2,
    /// Filled in while drawing: its rectangle on screen, its distance in front of the
    /// camera and its depth (see [`place`]).
    rect: (i32, i32, i32, i32),
    distance: f32,
    depth: u32,
}

/// The two directions a billboard's picture runs along, in the world: to the right
/// and up, each of length 1. `eye` is the camera's rotation. Facing the camera fully,
/// they are the camera's own right and up. Upright, up is the world's, and right is
/// the camera's right laid flat (looking straight down, when there is no such thing,
/// the camera's own right).
pub(crate) fn basis(eye: Quat, upright: bool) -> (Vec3, Vec3) {
    let right = eye * Vec3::X;
    if !upright {
        return (right, eye * Vec3::Y);
    }
    let flat = Vec3::new(right.x, 0.0, right.z);
    let length = ps2_rt::float::sqrt(flat.length_squared());
    if length < 1e-4 {
        return (right, Vec3::Y);
    }
    (flat / length, Vec3::Y)
}

/// What [`place`] answers.
pub(crate) type Placed = ((i32, i32, i32, i32), f32, u32);

/// Where a billboard is on the screen: its rectangle in pixels from the top left
/// (left, top, right, bottom), its distance in front of the camera, and its depth on
/// the graphics chip's scale. `None` if its middle is nearer than the camera's near
/// distance or beyond the far one.
pub(crate) fn place(view: &View, billboard: &Billboard, at: Vec3, scale: Vec2) -> Option<Placed> {
    let eye = view.eye().rotation;
    let (right, up) = basis(eye, billboard.upright);
    let size = billboard.size * scale;
    let middle = at + right * (billboard.offset.x * size.x) + up * (billboard.offset.y * size.y);
    let clip = view.to_clip * middle.extend(1.0);
    let lens = view.lens();
    if clip.w < lens.near || clip.w > lens.far || clip.w <= 0.0 {
        return None;
    }
    // How many pixels a metre is at that distance, across and up. An upright picture
    // seen from above or below is that much shorter on the screen.
    let half = view.half_size();
    let per_metre = half * view.zoom / clip.w;
    let lean = up.dot(eye * Vec3::Y).abs();
    let (width, height) = (size.x * per_metre.x, size.y * per_metre.y * lean);
    // The 2D convention has y up and (0, 0) in the middle; the chip counts from the
    // top left, downwards.
    let (x, y) = (
        half.x + clip.x / clip.w * half.x,
        half.y - clip.y / clip.w * half.y,
    );
    let round = |v: f32| bevy_math::ops::floor(v + 0.5) as i32;
    // (Far off screen: kept where whole numbers still hold them.)
    let limit = |v: f32| v.clamp(-1.0e6, 1.0e6);
    let rect = (
        round(limit(x - width / 2.0)),
        round(limit(y - height / 2.0)),
        round(limit(x + width / 2.0)),
        round(limit(y + height / 2.0)),
    );
    // Depth as the meshes have it: 65535 at the near distance, 0 at the far one.
    let depth = ((1.0 - clip.z / clip.w) * 65535.0).clamp(0.0, 65535.0) as u32;
    Some((rect, clip.w, depth))
}

fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<Billboard>(&mut world, collect);
}

/// What says how a billboard looks this frame.
type Shown = (
    Entity,
    &'static Billboard,
    &'static GlobalTransform,
    Option<&'static mut SpriteAnimation>,
    Has<crate::Sprite>,
);

/// Hands the renderer every [`Billboard`] for this frame, and moves the sprite
/// animations of billboards on.
fn collect(world: &mut World, state: &mut State, delta: Duration) {
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    extra.draw_billboards = Some(draw);
    let mut items = core::mem::take(&mut extra.billboards);
    items.clear();
    let seconds = delta.as_secs_f32();
    jobs::each::<Shown>(
        world,
        state,
        |(entity, billboard, at, animation, has_sprite)| {
            let mut billboard = *billboard;
            if let Some(mut animation) = animation {
                // (With a `Sprite` on the entity too, the plugin's own system has already
                // moved the animation on this frame.)
                if !has_sprite && !animation.paused && !animation.finished() {
                    animation.advance(seconds);
                }
                billboard.texture = animation.sheet.texture;
                billboard.region = Some(animation.sheet.region(animation.frame()));
            }
            // The entity's scale across and up: the lengths of its first two axes.
            let place = at.affine();
            let scale = Vec2::new(
                ps2_rt::float::sqrt(place.matrix3.x_axis.length_squared()),
                ps2_rt::float::sqrt(place.matrix3.y_axis.length_squared()),
            );
            // Grows until it has held the most billboards there have been at once.
            items.push(Item {
                entity,
                billboard,
                at: place.translation.into(),
                scale,
                rect: (0, 0, 0, 0),
                distance: 0.0,
                depth: 0,
            });
        },
    );
    if let Some(extra) = crate::render::extra(world) {
        extra.billboards = items;
    }
}

/// What draws the billboards: [`draw`].
pub(crate) type Draw = fn(
    &Screen,
    &mut Packet,
    &View,
    &dyn Fn(TextureId) -> Option<(Texture, u32, u32)>,
    &mut Vec<Item>,
) -> (u32, u32);

/// The colour scale of the graphics chip: 128 is "unchanged".
fn half(v: u8) -> u8 {
    v / 2 + (v & 1)
}

/// Draws the frame's billboards over the finished 3D picture. Returns how many were
/// in view, and how many were left out because they were not.
pub(crate) fn draw(
    screen: &Screen,
    packet: &mut Packet,
    view: &View,
    textures: &dyn Fn(TextureId) -> Option<(Texture, u32, u32)>,
    items: &mut Vec<Item>,
) -> (u32, u32) {
    // Out of view ones go; soft ones are put last, the farthest of them first.
    let mut soft = false;
    let all = items.len();
    let (width, height) = (screen.width as i32, screen.height as i32);
    items.retain_mut(|item| {
        let Some(placed) = place(view, &item.billboard, item.at, item.scale) else {
            return false;
        };
        (item.rect, item.distance, item.depth) = placed;
        // Nothing left of it at this distance, or wholly off a side of the screen:
        // gone too, before it is sorted, its texture looked up or anything sent for it.
        if !on_screen(item.rect, width, height) {
            return false;
        }
        soft |= item.billboard.cutout.is_none();
        true
    });
    let culled = (all - items.len()) as u32;
    if soft {
        items.sort_unstable_by(|a, b| {
            let (a_soft, b_soft) = (a.billboard.cutout.is_none(), b.billboard.cutout.is_none());
            a_soft.cmp(&b_soft).then_with(|| {
                if a_soft {
                    b.distance.total_cmp(&a.distance)
                } else {
                    core::cmp::Ordering::Equal
                }
            })
        });
    }
    screen.begin_3d(packet);
    // The texture and kind of the run of sprites being sent.
    let mut run: Option<(TextureId, Option<u8>)> = None;
    let mut drawn = 0;
    for item in items.iter() {
        let billboard = &item.billboard;
        // (A texture that has been unloaded: nothing to show.)
        let Some((texture, width, height)) = textures(billboard.texture) else {
            continue;
        };
        // The alpha the chip tests is the texture's times the billboard's.
        let cutout = billboard.cutout.map(|least| half(least).max(1));
        if run != Some((billboard.texture, cutout)) {
            screen.sprites_3d_begin(packet, &texture, cutout);
            run = Some((billboard.texture, cutout));
        }
        let tint = Color(
            half(billboard.tint.0),
            half(billboard.tint.1),
            half(billboard.tint.2),
        );
        let region = billboard.region.unwrap_or((0, 0, width, height));
        drawn += screen.sprites_3d_add(
            packet,
            item.rect,
            region,
            (false, false),
            item.depth,
            tint,
            half(billboard.opacity),
        ) as u32;
        if packet.quadwords() > crate::render::PACKET_LIMIT {
            packet.send();
            run = None;
        }
    }
    screen.begin_2d(packet);
    (drawn, culled)
}

/// Whether any pixel of a billboard's rectangle (left, top, right, bottom) is on a
/// screen of that size.
fn on_screen(rect: (i32, i32, i32, i32), width: i32, height: i32) -> bool {
    rect.0.max(0) < rect.2.min(width) && rect.1.max(0) < rect.3.min(height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Camera3d;

    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn facing_fully_it_lies_in_the_cameras_own_plane() {
        // A camera looking down and to the side.
        let eye = Transform::from_xyz(3.0, 5.0, 8.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        let (right, up) = basis(eye.rotation, false);
        let forward = eye.rotation * Vec3::NEG_Z;
        assert!((right.length() - 1.0).abs() < 1e-5 && (up.length() - 1.0).abs() < 1e-5);
        assert!(right.dot(up).abs() < 1e-5);
        // Both at right angles to the way the camera looks: the picture faces it.
        assert!(right.dot(forward).abs() < 1e-5 && up.dot(forward).abs() < 1e-5);
        assert!(near(right.cross(up), -forward));
    }

    #[test]
    fn upright_it_turns_about_the_vertical_only() {
        let eye = Transform::from_xyz(3.0, 5.0, 8.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        let (right, up) = basis(eye.rotation, true);
        assert_eq!(up, Vec3::Y);
        assert!(right.y == 0.0 && (right.length() - 1.0).abs() < 1e-5);
        // Still across the camera's line of sight, seen from above.
        let forward = eye.rotation * Vec3::NEG_Z;
        assert!(right.dot(Vec3::new(forward.x, 0.0, forward.z)).abs() < 1e-5);
        // A camera that only turns about the vertical: the same as facing fully.
        let level = Quat::from_rotation_y(0.7);
        let (flat_right, flat_up) = basis(level, true);
        let (full_right, full_up) = basis(level, false);
        assert!(near(flat_right, full_right) && near(flat_up, full_up));
        // Looking straight down there is no "right laid flat" to lose: still length 1.
        let down = Transform::IDENTITY.looking_to(Vec3::NEG_Y, Vec3::NEG_Z);
        let (right, up) = basis(down.rotation, true);
        assert!((right.length() - 1.0).abs() < 1e-4 && up == Vec3::Y);
    }

    #[test]
    fn a_rectangle_wholly_off_the_screen_is_not_one_on_it() {
        // Left, top, right, bottom on a 640 by 448 screen.
        assert!(on_screen((0, 0, 640, 448), 640, 448));
        assert!(on_screen((-50, -50, 1, 1), 640, 448));
        assert!(on_screen((639, 447, 700, 500), 640, 448));
        // Off each side; touching an edge is off.
        assert!(!on_screen((-50, 100, 0, 200), 640, 448));
        assert!(!on_screen((640, 100, 700, 200), 640, 448));
        assert!(!on_screen((100, -30, 200, 0), 640, 448));
        assert!(!on_screen((100, 448, 200, 500), 640, 448));
        // Nothing of it left.
        assert!(!on_screen((100, 100, 100, 200), 640, 448));
    }

    #[test]
    fn what_is_off_the_screen_is_counted_and_not_sent() {
        use crate::{Color, Display, FrameStats, Ps2Plugin, Quad};
        use bevy_app::{App, Startup};
        const WHITE: Color = Color(255, 255, 255);
        const RED: Color = Color(255, 0, 0);
        let mut app = App::new();
        app.add_plugins(Ps2Plugin)
            .add_systems(Startup, |mut commands: Commands| {
                let quad = |color, x: f32, z: f32| {
                    (
                        Quad {
                            size: Vec2::splat(16.0),
                            color,
                        },
                        Transform::from_xyz(x, 0.0, z),
                    )
                };
                // In the middle; and three off the screen, drawn after it. One of
                // them is one turn of the chip's coordinates (4096 pixels) to the
                // right: sent, it lands on the middle.
                commands.spawn(quad(WHITE, 0.0, 0.0));
                commands.spawn(quad(RED, 4096.0, 1.0));
                commands.spawn(quad(RED, -400.0, 1.0));
                commands.spawn((
                    Quad {
                        size: Vec2::splat(16.0),
                        color: RED,
                    },
                    Transform::from_xyz(0.0, 300.0, 1.0),
                ));
                commands.spawn((Camera3d::default(), Transform::IDENTITY));
                // Billboards: in front, off to the left, off above, behind.
                for at in [
                    Vec3::new(0.0, 0.0, -10.0),
                    Vec3::new(-100.0, 0.0, -10.0),
                    Vec3::new(0.0, 100.0, -10.0),
                    Vec3::new(0.0, 0.0, 10.0),
                ] {
                    commands.spawn((picture(), Transform::from_translation(at)));
                }
            });
        app.finish();
        app.cleanup();
        app.update();
        app.update();
        let profile = app.world().resource::<FrameStats>().profile;
        assert_eq!(profile.culled_2d, 2 + 1);
        assert_eq!(profile.culled_billboards, 3);
        assert_eq!(app.world().resource::<FrameStats>().quads, 4);
        let screen = &app.world().resource::<Display>().screen;
        let picture = ps2_gs::readback::Snapshot::take(screen);
        let middle = picture.pixel(screen.width / 2, screen.height / 2);
        assert_eq!(middle, WHITE.pixel(), "{middle:#x}");
    }

    fn view() -> View {
        // Looking along −z from the origin, on a 640 by 448 screen.
        View::of(
            Camera3d::default(),
            Transform::IDENTITY,
            Vec2::new(320.0, 224.0),
            4.0 / 3.0,
        )
    }

    fn picture() -> Billboard {
        Billboard::new(TextureId::for_tests(0), Vec2::new(2.0, 1.0))
    }

    #[test]
    fn it_is_centred_on_its_place_and_shrinks_with_distance() {
        let view = view();
        let (rect, distance, depth) =
            place(&view, &picture(), Vec3::new(0.0, 0.0, -10.0), Vec2::ONE).unwrap();
        assert_eq!(distance, 10.0);
        // Centred on the middle of the screen.
        assert_eq!(rect.0 + rect.2, 640);
        assert_eq!(rect.1 + rect.3, 448);
        // What `View::world_to_screen` says of its edges.
        let edge = view.world_to_screen(Vec3::new(1.0, 0.5, -10.0)).unwrap();
        assert!(
            (rect.2 as f32 - (320.0 + edge.x)).abs() <= 1.0,
            "{rect:?} {edge:?}"
        );
        assert!(
            (rect.1 as f32 - (224.0 - edge.y)).abs() <= 1.0,
            "{rect:?} {edge:?}"
        );
        // Twice as far: half as large, and farther in depth.
        let (far, _, far_depth) =
            place(&view, &picture(), Vec3::new(0.0, 0.0, -20.0), Vec2::ONE).unwrap();
        assert!(((rect.2 - rect.0) - 2 * (far.2 - far.0)).abs() <= 1);
        assert!(far_depth < depth);
        // The entity's scale counts.
        let (wide, ..) = place(
            &view,
            &picture(),
            Vec3::new(0.0, 0.0, -10.0),
            Vec2::new(2.0, 1.0),
        )
        .unwrap();
        // (Each edge is on a whole pixel: up to one pixel out, doubled.)
        assert!(((wide.2 - wide.0) - 2 * (rect.2 - rect.0)).abs() <= 2);
        assert_eq!(wide.3 - wide.1, rect.3 - rect.1);
    }

    #[test]
    fn behind_the_camera_or_too_far_it_is_not_drawn() {
        let view = view();
        assert!(place(&view, &picture(), Vec3::new(0.0, 0.0, 10.0), Vec2::ONE).is_none());
        assert!(place(&view, &picture(), Vec3::new(0.0, 0.0, -0.5), Vec2::ONE).is_none());
        assert!(place(&view, &picture(), Vec3::new(0.0, 0.0, -150.0), Vec2::ONE).is_none());
    }

    #[test]
    fn standing_puts_its_foot_on_its_place() {
        let view = view();
        let at = Vec3::new(2.0, -1.0, -10.0);
        let (rect, ..) = place(&view, &picture().standing(), at, Vec2::ONE).unwrap();
        let foot = view.world_to_screen(at).unwrap();
        assert!(
            (rect.3 as f32 - (224.0 - foot.y)).abs() <= 1.0,
            "{rect:?} {foot:?}"
        );
        assert!(((rect.0 + rect.2) as f32 / 2.0 - (320.0 + foot.x)).abs() <= 1.0);
    }

    #[test]
    fn upright_it_is_shorter_seen_from_above() {
        // A camera 10 m up and 10 m back, looking down at 45 degrees.
        let eye = Transform::from_xyz(0.0, 10.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y);
        let view = View::of(Camera3d::default(), eye, Vec2::new(320.0, 224.0), 4.0 / 3.0);
        let mut tree = picture();
        let (full, ..) = place(&view, &tree, Vec3::ZERO, Vec2::ONE).unwrap();
        tree.upright = true;
        let (flat, ..) = place(&view, &tree, Vec3::ZERO, Vec2::ONE).unwrap();
        assert_eq!(flat.2 - flat.0, full.2 - full.0);
        let ratio = (flat.3 - flat.1) as f32 / (full.3 - full.1) as f32;
        assert!(
            (ratio - core::f32::consts::FRAC_1_SQRT_2).abs() < 0.05,
            "{ratio}"
        );
    }
}
