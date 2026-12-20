//! A picture as the sky: a wide strip behind everything 3D that slides sideways as the
//! camera turns and up and down as it looks up and down.
//!
//! It is drawn as two or three sprites, one copy of the picture beside the next, so it
//! costs a few register writes and the pixels it fills. Every texel covers a whole
//! number of screen pixels and the strip moves by whole pixels: with the graphics chip's
//! nearest-texel sampling that is exact, so nothing shimmers while the camera turns.
use super::Camera3d;
use crate::render::TextureId;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::Transform;
use ps2_gs::{Packet, Screen};

/// A picture as the sky: a wide strip (hills, clouds, a skyline) drawn behind everything
/// 3D. It slides sideways as the camera turns and comes round again after a full turn;
/// it rises and sinks with the horizon as the camera looks down and up.
///
/// It is drawn over the [`Sky`](super::Sky)'s colours (or the
/// [`ClearColor`](crate::ClearColor)), which show above and below the strip and through
/// its transparent texels. It never hides anything 3D, takes no light and stays level
/// when the camera rolls.
///
/// The strip is flat: it turns with the camera at one speed across the whole screen,
/// which is right in the middle of the screen and a little slow at its sides. That suits
/// what is far away; it is not a sky box.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
#[component(on_add = enlist)]
pub struct SkyPicture {
    /// The picture, loaded like any texture. Its left and right edges should fit
    /// together: they meet where the picture comes round.
    pub texture: TextureId,
    /// Screen pixels per texel, a whole number (0 counts as 1). At 2 a 256x128 picture
    /// is 512 pixels wide and 256 high on screen.
    pub scale: u32,
    /// How many times the picture is seen in one full turn of the camera. `None`: the
    /// whole number that comes nearest to the speed at which the world itself turns
    /// (five for a 256-texel picture at scale 2 and a 60 degree camera).
    pub repeats: Option<u32>,
    /// The row of the picture, in texels from its top, that lies on the horizon.
    /// `None`: its bottom edge.
    pub horizon: Option<u32>,
}

impl SkyPicture {
    /// The picture at two screen pixels a texel, its bottom edge on the horizon.
    pub fn new(texture: TextureId) -> Self {
        SkyPicture {
            texture,
            scale: 2,
            repeats: None,
            horizon: None,
        }
    }
}

/// Where the copies of the picture go on screen this frame, in pixels.
/// The first time a game inserts a [`SkyPicture`], [`show`] goes on the plugin's list
/// of late jobs (see [`crate::jobs`]): a game without one has none of this file's code.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<SkyPicture>(&mut world, show);
}

/// The sky picture's job: hands the renderer the picture as it is this frame (none,
/// once the resource has been removed) and what draws it.
fn show(world: &mut World, _: &mut crate::jobs::State, _: core::time::Duration) {
    let picture = world.get_resource::<SkyPicture>().copied();
    if let Some(extra) = crate::render::extra(world) {
        extra.sky_picture = picture.map(|picture| (picture, draw as super::DrawSkyPicture));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Strip {
    /// The left edge of the first copy: at or left of the screen's left edge, by less
    /// than one copy's width.
    pub x: i32,
    /// The top edge of every copy.
    pub y: i32,
    /// One copy's size on screen.
    pub width: i32,
    pub height: i32,
}

/// How many screen pixels the world moves sideways, in the middle of the screen, while
/// the camera turns once around. (A point straight ahead at distance 1 that is `x` to
/// the side is seen `x * half_width / (tan(fov / 2) * 4/3)` pixels from the middle.)
pub(crate) fn pixels_a_turn(lens: &Camera3d, screen_width: u32, aspect: f32) -> f32 {
    use ps2_rt::float::{cos, sin};
    let half = lens.fov_degrees.to_radians() / 2.0;
    core::f32::consts::TAU * (screen_width as f32 / 2.0) * cos(half) / (sin(half) * aspect)
}

/// How many times the picture is seen in a full turn: what the game asked for, or the
/// whole number nearest to the world's own speed. At least once.
pub(crate) fn repeats(
    picture: &SkyPicture,
    width: u32,
    lens: &Camera3d,
    screen_width: u32,
    aspect: f32,
) -> u32 {
    let one = (width * picture.scale.max(1)).max(1);
    picture
        .repeats
        .unwrap_or((pixels_a_turn(lens, screen_width, aspect) / one as f32 + 0.5) as u32)
        .max(1)
}

/// Where the strip lies for a camera turned `yaw` to the right of −z (in radians) whose
/// horizon is on row `horizon` of the screen. `size` is the picture's in texels.
///
/// Looking along −z, the middle of the picture is in the middle of the screen. Turning
/// right moves it left, by whole pixels, and after `1 / repeats` of a turn the next copy
/// is exactly where the first one was.
pub(crate) fn strip(
    picture: &SkyPicture,
    size: (u32, u32),
    repeats: u32,
    yaw: f32,
    horizon: f32,
    screen_width: u32,
) -> Strip {
    let scale = picture.scale.max(1) as i32;
    let (width, height) = ((size.0 as i32 * scale).max(1), size.1 as i32 * scale);
    // Pixels moved so far: the share of a turn times the pixels in a turn. (Worked out
    // within one turn, so that the number stays small and exact.)
    let turn = width as f32 * repeats.max(1) as f32;
    let share = yaw / core::f32::consts::TAU;
    let share = share - bevy_math::ops::floor(share);
    // (To the nearest pixel, so that a camera looking exactly along an axis, give or
    // take the last bit of its numbers, gets the same pixel on every platform.)
    let moved = bevy_math::ops::floor(share * turn + 0.5) as i32;
    // The first copy: the one that covers the screen's left edge.
    let x = -(moved - (screen_width as i32 / 2 - width / 2)).rem_euclid(width);
    let on_horizon = picture.horizon.map_or(size.1, |row| row.min(size.1)) as i32 * scale;
    // (The horizon can be far off screen, for a camera that looks nearly straight up
    // or down: kept within what the graphics chip can address.)
    let row = bevy_math::ops::floor(horizon.clamp(-4096.0, 4096.0) + 0.5) as i32;
    Strip {
        x,
        y: row - on_horizon,
        width,
        height,
    }
}

/// How far the camera is turned to the right of −z, and the row of the screen its
/// horizon is on (the same row the [`Sky`](super::Sky)'s colours meet at).
pub(crate) fn yaw_and_horizon(lens: &Camera3d, eye: &Transform, screen_height: u32) -> (f32, f32) {
    use ps2_rt::float::{atan2, cos, sin, sqrt};
    let forward = eye.rotation * Vec3::NEG_Z;
    let level = sqrt(forward.x * forward.x + forward.z * forward.z);
    // Looking straight up or down there is no "ahead": the camera's own up, or its
    // opposite, points the way it would look if it tipped back level.
    let ahead = if level > 1e-4 {
        forward
    } else {
        eye.rotation * Vec3::Y * if forward.y > 0.0 { -1.0 } else { 1.0 }
    };
    let yaw = atan2(ahead.x, -ahead.z);
    let pitch = atan2(forward.y, level).clamp(-1.55, 1.55);
    let half = lens.fov_degrees.to_radians() / 2.0;
    let spread = sin(half) / cos(half);
    let half_height = screen_height as f32 / 2.0;
    let horizon = half_height + sin(pitch) / cos(pitch) / spread * half_height;
    (yaw, horizon)
}

/// Draws the [`SkyPicture`] before anything 3D, over the sky's colours: as many copies
/// side by side as the screen is wide. `texture` is the picture's with its size in texels.
pub(crate) fn draw(
    screen: &Screen,
    packet: &mut Packet,
    picture: &SkyPicture,
    (texture, width, height): (&ps2_gs::Texture, u32, u32),
    lens: &Camera3d,
    eye: &Transform,
    // The width over the height of the TV's picture.
    aspect: f32,
) {
    if width == 0 || height == 0 {
        return;
    }
    let (yaw, horizon) = yaw_and_horizon(lens, eye, screen.height);
    let repeats = repeats(picture, width, lens, screen.width, aspect);
    let strip = strip(
        picture,
        (width, height),
        repeats,
        yaw,
        horizon,
        screen.width,
    );
    // Wholly above or below the screen: nothing to draw.
    if strip.y >= screen.height as i32 || strip.y + strip.height <= 0 {
        return;
    }
    // The picture as it is (128 leaves a texel's colour and alpha unchanged).
    screen.sprites_begin(packet, texture, ps2_gs::Rgb(128, 128, 128), 128);
    let mut x = strip.x;
    while x < screen.width as i32 {
        screen.sprites_add(
            packet,
            (x, strip.y, x + strip.width, strip.y + strip.height),
            (0, 0, width, height),
            (false, false),
        );
        x += strip.width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::TAU;

    fn picture() -> SkyPicture {
        SkyPicture {
            texture: TextureId(0),
            scale: 2,
            repeats: Some(5),
            horizon: None,
        }
    }

    /// The strip of a 256x128 picture on a 640-pixel screen.
    fn at(yaw: f32, horizon: f32) -> Strip {
        strip(&picture(), (256, 128), 5, yaw, horizon, 640)
    }

    #[test]
    fn looking_along_minus_z_the_picture_is_centred() {
        let strip = at(0.0, 200.0);
        assert_eq!((strip.width, strip.height), (512, 256));
        // The copy whose middle is at 320 starts at 64; the first copy is one to its left.
        assert_eq!(strip.x, 64 - 512);
        // Its bottom edge is on the horizon.
        assert_eq!(strip.y + strip.height, 200);
    }

    #[test]
    fn turning_right_moves_the_picture_left_by_whole_pixels() {
        // 5 copies of 512 pixels in a turn: 2560 pixels. 100 pixels' worth of yaw.
        let yaw = 100.0 / 2560.0 * TAU;
        // (Wrapped into one copy's width: the copy that slid off is followed by the next.)
        let wrapped = |x: i32| x.rem_euclid(512) - 512;
        assert_eq!(at(yaw, 200.0).x, wrapped(at(0.0, 200.0).x - 100));
        // And turning left moves it right.
        assert_eq!(at(-yaw, 200.0).x, wrapped(at(0.0, 200.0).x + 100));
    }

    #[test]
    fn the_picture_comes_round() {
        // A fifth of a turn on: the next copy is where the first was. (At whole
        // pixels, so that rounding cannot fall either way.)
        for pixels in [0.0, 37.0, 300.0, 1999.0, -640.0] {
            let yaw = pixels / 2560.0 * TAU;
            assert_eq!(at(yaw, 100.0).x, at(yaw + TAU / 5.0, 100.0).x, "yaw {yaw}");
            assert_eq!(at(yaw, 100.0).x, at(yaw - TAU, 100.0).x, "yaw {yaw}");
        }
    }

    #[test]
    fn a_hair_either_side_of_straight_ahead_is_the_same_pixel() {
        assert_eq!(at(1e-7, 0.0), at(0.0, 0.0));
        assert_eq!(at(-1e-7, 0.0), at(0.0, 0.0));
    }

    #[test]
    fn the_first_copy_always_covers_the_left_edge() {
        for step in 0..2000 {
            let strip = at(step as f32 * 0.01 - 10.0, 0.0);
            assert!(strip.x <= 0 && strip.x + strip.width > 0, "{strip:?}");
        }
    }

    #[test]
    fn the_horizon_row_can_be_chosen() {
        let low = SkyPicture {
            horizon: Some(100),
            ..picture()
        };
        let strip = strip(&low, (256, 128), 5, 0.0, 300.4, 640);
        // Row 100 of the picture, 200 pixels down the strip, is on screen row 300.
        assert_eq!(strip.y + 200, 300);
    }

    #[test]
    fn repeats_follow_the_cameras_own_speed_unless_given() {
        let lens = Camera3d::default();
        // 60 degrees up and down on a 4:3 picture 640 pixels wide: 2612 pixels a turn.
        assert!((pixels_a_turn(&lens, 640, 4.0 / 3.0) - 2612.0).abs() < 1.0);
        let free = SkyPicture {
            repeats: None,
            ..picture()
        };
        assert_eq!(repeats(&free, 256, &lens, 640, 4.0 / 3.0), 5);
        assert_eq!(repeats(&free, 512, &lens, 640, 4.0 / 3.0), 3);
        assert_eq!(repeats(&picture(), 512, &lens, 640, 4.0 / 3.0), 5);
        // A picture wider than a whole turn is still seen once.
        let wide = SkyPicture { scale: 8, ..free };
        assert_eq!(repeats(&wide, 512, &lens, 640, 4.0 / 3.0), 1);
    }

    #[test]
    fn yaw_and_horizon_follow_the_camera() {
        let lens = Camera3d::default();
        let level = Transform::IDENTITY;
        let (yaw, horizon) = yaw_and_horizon(&lens, &level, 512);
        assert!(yaw.abs() < 1e-5 && (horizon - 256.0).abs() < 1e-3);
        // Looking along +x is a quarter turn to the right.
        let right = Transform::IDENTITY.looking_to(Vec3::X, Vec3::Y);
        let (yaw, _) = yaw_and_horizon(&lens, &right, 512);
        assert!((yaw - TAU / 4.0).abs() < 1e-4);
        // Looking down 30 degrees with a 60 degree lens: the horizon is the top row.
        let down = Transform::IDENTITY.looking_to(Vec3::new(0.0, -0.5, -0.866_025_4), Vec3::Y);
        let (yaw, horizon) = yaw_and_horizon(&lens, &down, 512);
        assert!(yaw.abs() < 1e-4 && horizon.abs() < 0.01, "{horizon}");
    }
}
