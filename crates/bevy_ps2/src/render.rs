//! 2D rendering: every entity with a [`Quad`] and a `Transform` becomes a filled rectangle.
use crate::Color;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_transform::components::Transform;
use ps2_gs::{Packet, Screen};
use ps2_rt::time;

/// A filled rectangle, centred on the entity's `Transform` translation.
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Quad {
    /// Width and height in pixels.
    pub size: Vec2,
    pub color: Color,
}

/// The colour the screen is cleared to before each frame.
#[derive(Resource, Clone, Copy)]
pub struct ClearColor(pub Color);

impl Default for ClearColor {
    fn default() -> Self {
        ClearColor(ps2_gs::Rgb(0, 0, 0))
    }
}

/// The screen and the packet being built for the current frame.
#[derive(Resource)]
pub struct Display {
    pub screen: Screen,
    packet: Packet,
}

impl Display {
    pub(crate) fn new() -> Self {
        Display {
            screen: Screen::init(),
            packet: Packet::new(),
        }
    }
}

/// Timing of the previous frame, for on-screen meters and tests.
#[derive(Resource, Default, Clone, Copy)]
pub struct FrameStats {
    /// Frames presented so far.
    pub frame: u32,
    /// Microseconds of work (all systems + drawing) in the last frame, not counting the
    /// wait for the vertical blank. Must stay under the frame period to hold full frame rate.
    pub work_micros: u32,
    /// Microseconds from the previous vertical blank to the last one: the real frame period.
    pub period_micros: u32,
    /// Rectangles drawn in the last frame.
    pub quads: u32,
    /// Cycle counter when the last frame was presented.
    presented_at: u32,
}

/// A GIF tag holds at most 32 767 register writes; send the packet before it gets there.
const PACKET_LIMIT: usize = 32_000;

/// Builds and sends the frame: clear, then every quad from back to front.
pub fn draw(
    mut display: ResMut<Display>,
    clear: Res<ClearColor>,
    quads: Query<(&Quad, &Transform)>,
    mut stats: ResMut<FrameStats>,
    mut order: Local<Vec<(f32, i32, i32, i32, i32, Color)>>,
) {
    let Display { screen, packet } = &mut *display;
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);

    order.clear();
    for (quad, transform) in &quads {
        let t = transform.translation;
        let (w, h) = (
            quad.size.x * transform.scale.x,
            quad.size.y * transform.scale.y,
        );
        // Bevy: origin at the centre, y up. Screen: origin top-left, y down.
        let x0 = (half_w + t.x - w / 2.0) as i32;
        let y0 = (half_h - t.y - h / 2.0) as i32;
        order.push((t.z, x0, y0, x0 + w as i32, y0 + h as i32, quad.color));
    }
    // Stable sort: quads with the same z keep their order.
    order.sort_by(|a, b| a.0.total_cmp(&b.0));

    screen.clear(packet, clear.0);
    for &(_, x0, y0, x1, y1, color) in order.iter() {
        screen.rect(packet, x0, y0, x1, y1, color);
        if packet.len() > PACKET_LIMIT {
            packet.send();
        }
    }
    packet.send_and_finish();
    stats.quads = order.len() as u32;
}

/// Ends the frame: sleep until the vertical blank, then put the finished picture on screen.
pub fn present(mut display: ResMut<Display>, mut stats: ResMut<FrameStats>) {
    let work_done = time::cycles();
    display.screen.wait_vsync();
    display.screen.flip();
    // PC and web: the clock moves one TV frame per frame (see `ps2_rt::time`).
    #[cfg(not(target_arch = "mips64"))]
    time::frame_boundary(if display.screen.height == 512 { 50 } else { 60 });
    let now = time::cycles();
    if stats.frame > 0 {
        stats.work_micros = time::micros(work_done.wrapping_sub(stats.presented_at));
        stats.period_micros = time::micros(now.wrapping_sub(stats.presented_at));
    }
    stats.presented_at = now;
    stats.frame += 1;
}
