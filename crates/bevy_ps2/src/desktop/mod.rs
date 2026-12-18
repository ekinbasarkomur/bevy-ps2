//! PC: what stands in for the TV.
//!
//! Without a window (the default, and what tests use) a frame is just a pause until the next
//! vertical blank would be due: 20 ms for PAL, 16.7 ms for NTSC. `PS2_FAST=1` skips the
//! pause, so tests run as fast as the machine allows; the game still sees one frame per
//! update. `PS2_DUMP=<file.ppm>` writes the picture of every frame to that file (the last
//! frame wins), which is how to look at it on a machine with no display.
use std::time::{Duration, Instant};

static mut NEXT_FRAME: Option<Instant> = None;

pub fn install() {
    ps2_gs::host::set_vsync(vsync);
}

fn vsync() {
    if let Ok(path) = std::env::var("PS2_DUMP") {
        dump(&path);
    }
    if std::env::var_os("PS2_FAST").is_some() {
        return;
    }
    let (_, _, height) = ps2_gs::host::frame();
    let period = Duration::from_micros(if height == 512 { 20_000 } else { 16_667 });
    let now = Instant::now();
    #[allow(static_mut_refs)]
    let next = unsafe { NEXT_FRAME.get_or_insert(now + period) };
    if *next > now {
        std::thread::sleep(*next - now);
    }
    // If we are late, the next frame is due one period from now: no burst to catch up.
    *next = (*next).max(now) + period;
}

/// Writes the current picture as a binary PPM image.
fn dump(path: &str) {
    let (pixels, width, height) = ps2_gs::host::frame();
    let mut out = std::format!("P6\n{width} {height}\n255\n").into_bytes();
    for px in pixels {
        out.extend_from_slice(&px.to_le_bytes()[..3]);
    }
    let _ = std::fs::write(path, out);
}
