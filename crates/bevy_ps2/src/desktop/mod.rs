//! PC: what stands in for the TV.
//!
//! Without a window (the default, and what tests use) a frame is just a pause until the next
//! vertical blank would be due: 20 ms for PAL, 16.7 ms for NTSC. `PS2_FAST=1` skips the
//! pause, so tests run as fast as the machine allows; the game still sees one frame per
//! update. `PS2_DUMP=<file.ppm>` writes the picture of every frame to that file (the last
//! frame wins), which is how to look at it on a machine with no display; with
//! `PS2_DUMP_FRAME=<n>` as well, only the n-th frame is written.
//!
//! With the crate's `window` feature (what `./x pc <game> --run` builds) every frame is
//! also shown in a window, the keyboard is the controller in port 1 and the game's sound
//! comes out of the speakers: see `window`, [`keys`] and `sound`. The game notices none
//! of it: the frames, their pace and their pixels are the same.
//!
//! `Ps2Plugin` sets this up by itself. A program without the plugin (one that drives
//! `ps2-gs` directly, like `examples/gamepad`) calls [`install`] from its PC `main`.
use std::time::{Duration, Instant};

pub mod keys;
#[cfg(any(feature = "window", test))]
mod picture;
#[cfg(any(feature = "window", test))]
mod recentre;
#[cfg(feature = "window")]
mod sound;
#[cfg(feature = "window")]
mod window;

static mut NEXT_FRAME: Option<Instant> = None;

/// Makes this module the PC's TV: from now on every vertical blank the game waits for
/// goes through it. Calling it again changes nothing.
pub fn install() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if INSTALLED.swap(true, Ordering::Relaxed) {
        return;
    }
    ps2_gs::host::set_vsync(vsync);
    // (Not in this crate's own tests: nothing there runs a window's events.)
    #[cfg(all(feature = "window", not(test)))]
    window::install();
}

fn vsync() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    let frame = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
    if let Ok(path) = std::env::var("PS2_DUMP") {
        // Every frame, or only the one asked for.
        let only = std::env::var("PS2_DUMP_FRAME")
            .ok()
            .and_then(|number| number.parse().ok());
        if only.is_none_or(|only: u64| only == frame) {
            dump(&path);
        }
    }
    #[cfg(all(feature = "window", not(test)))]
    window::show();
    if std::env::var_os("PS2_FAST").is_none() {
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
    #[cfg(all(feature = "window", not(test)))]
    window::shown();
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
