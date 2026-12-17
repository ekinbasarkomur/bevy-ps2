//! PC and web: the "hardware" is a software model of the GS ([`ps2_softgs`]).
//!
//! Register writes and packets from the rest of this crate land here instead of on real
//! chips. Whoever shows the picture (a window, a web page, a test) reads it with
//! [`frame`] and may install a [`set_vsync`] hook that runs once per frame.
use crate::Region;
use ps2_softgs::SoftGs;

struct Host {
    gs: SoftGs,
    height: usize,
    /// Called by `Screen::wait_vsync`: present the picture and wait for the next frame.
    vsync: Option<fn()>,
}

/// One program, one screen, one thread: the same assumption the PS2 code makes.
static mut HOST: Option<Host> = None;

/// The stand-in for the PS2's 4 MB of video memory. A static, not a heap allocation: on the
/// console video memory is separate from main RAM and must not count against the heap limit.
static mut VRAM: [u32; ps2_softgs::VRAM_WORDS] = [0; ps2_softgs::VRAM_WORDS];

#[allow(static_mut_refs)]
fn host() -> &'static mut Host {
    unsafe {
        HOST.get_or_insert_with(|| Host {
            gs: SoftGs::with_memory(&mut VRAM),
            height: 512,
            vsync: None,
        })
    }
}

pub(crate) fn gs() -> &'static mut SoftGs {
    &mut host().gs
}

pub(crate) fn set_height(height: u32) {
    host().height = height as usize;
}

/// The TV standard to emulate. PAL by default; on a PC, `PS2_REGION=ntsc` selects NTSC.
pub(crate) fn region() -> Region {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("PS2_REGION").is_ok_and(|v| v.eq_ignore_ascii_case("ntsc")) {
        return Region::Ntsc;
    }
    Region::Pal
}

pub(crate) fn wait_vsync() {
    if let Some(hook) = host().vsync {
        hook();
    }
}

/// Installs the function that runs at every vertical blank (once per frame): typically it
/// copies [`frame`] to a window and sleeps until the next frame is due.
pub fn set_vsync(hook: fn()) {
    host().vsync = Some(hook);
}

/// The picture on screen right now: (pixels, width, height). Each pixel is R, G, B, A from
/// the low byte; alpha is the GS's (0x80 = opaque), not a display alpha.
pub fn frame() -> (&'static [u32], usize, usize) {
    let host = host();
    (
        host.gs.displayed(host.height),
        host.gs.display_width(),
        host.height,
    )
}

/// Web: the page's JavaScript reads the picture through these to copy it to its canvas.
#[cfg(target_arch = "wasm32")]
mod web {
    /// Pointer to `width * height` RGBA pixels (alpha is the GS's, so the page forces it opaque).
    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_frame_pixels() -> *const u32 {
        super::frame().0.as_ptr()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_frame_width() -> u32 {
        super::frame().1 as u32
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_frame_height() -> u32 {
        super::frame().2 as u32
    }
}
