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
mod pace;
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
    pace::install();
    // (Not in this crate's own tests: nothing there runs a window's events.)
    #[cfg(all(feature = "window", not(test)))]
    window::install();
}

fn vsync() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    let frame = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
    let (came, last) = (Instant::now(), pace::last());
    let mut line = pace::Line::default();
    #[cfg(all(feature = "window", not(test)))]
    if frame == 1 {
        hurry();
    }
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
    line.show = pace::micros(came.elapsed());
    if std::env::var_os("PS2_FAST").is_none() {
        let (_, _, height) = ps2_gs::host::frame();
        let period = Duration::from_micros(if height == 512 { 20_000 } else { 16_667 });
        let now = Instant::now();
        #[allow(static_mut_refs)]
        let next = unsafe { NEXT_FRAME.get_or_insert(now + period) };
        if *next > now {
            wait_until(*next);
            line.sleep = pace::micros(now.elapsed());
            line.over = pace::micros(next.elapsed());
        }
        // If we are late, the next frame is due one period from now: no burst to catch up.
        *next = (*next).max(now) + period;
    }
    let due = Instant::now();
    #[cfg(all(feature = "window", not(test)))]
    window::shown();
    if let Some(last) = last {
        line.game = pace::micros(came - last);
        line.present = pace::micros(due.elapsed());
        pace::note(line);
    }
}

/// Waits until `due`, to within a few hundredths of a millisecond.
///
/// A sleep alone ends when the system gets round to it, 2 ms late on average on a busy
/// Mac and 10 ms at worst: in a window that is a picture shown a refresh too late, now and
/// then, for no fault of the game's. So the last of the wait is spent awake, and only where
/// somebody is watching: without a window the time to the hundredth matters to nobody.
fn wait_until(due: Instant) {
    /// How long before the time to be awake.
    const AWAKE: Duration = Duration::from_micros(if cfg!(feature = "window") { 2_000 } else { 0 });
    let left = due.saturating_duration_since(Instant::now());
    if left > AWAKE {
        std::thread::sleep(left - AWAKE);
    }
    // (Not `yield_now`: macOS then lowers the thread's priority for up to 10 ms.)
    while Instant::now() < due {
        std::hint::spin_loop();
    }
}

/// Tells macOS that somebody is watching what this thread does: it is then woken on time
/// and kept off the slow cores. (Elsewhere, nothing.)
#[cfg(all(feature = "window", not(test)))]
fn hurry() {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            // <pthread/qos.h>
            fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
        }
        const USER_INTERACTIVE: u32 = 0x21;
        // SAFETY: it only changes how this thread is scheduled; a refusal changes nothing.
        unsafe { pthread_set_qos_class_self_np(USER_INTERACTIVE, 0) };
    }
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
