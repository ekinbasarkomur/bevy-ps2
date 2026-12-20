//! PC and web: the "hardware" is a software model of the GS ([`ps2_softgs`]).
//!
//! Register writes and packets from the rest of this crate land here instead of on real
//! chips. Whoever shows the picture (a window, a web page, a test) reads it with
//! [`frame`] and may install a [`set_vsync`] hook that runs once per frame.
//!
//! Video memory is a PS2's 4 MB. For trying things a PS2 could not hold (more or larger
//! textures) a program can be started with more: `PS2_VRAM_MB=8 ./x pc game --run`, or
//! `?vram=8` in the page's address; whole megabytes from 4 to [`MAX_VRAM_MB`]. It says so
//! when it starts: what fits then proves nothing about the console. This is not hardware a
//! PS2 could have had: the GS's registers name video memory in 14 bits of 256-byte blocks
//! (textures) and 9 bits of 8 KB pages (screen and depth buffers), 4 MB exactly. So the
//! screen and depth buffers stay in the first 4 MB, and a texture past them is named with
//! bits that only the software GS reads (see [`ps2_softgs::SoftGs::write_register_far`]).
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

/// Megabytes of video memory a PS2 has.
pub const PS2_VRAM_MB: u32 = 4;
/// The most megabytes of video memory a program can be started with. Not a hardware
/// number (that is 4): room enough for experiments, small enough for a browser.
pub const MAX_VRAM_MB: u32 = (ps2_softgs::MAX_VRAM_WORDS / (1024 * 1024 / 4)) as u32;

/// Megabytes of video memory to start with.
static mut VRAM_MB: u32 = PS2_VRAM_MB;

/// Pretends the machine has `megabytes` of video memory instead of a PS2's 4: whole
/// megabytes, 4 to [`MAX_VRAM_MB`]. Anything else is refused with a line that says so, and
/// the size stays what it was. Call before the screen is set up: later is too late, and
/// is refused too.
///
/// Returns whether the size was taken.
#[allow(static_mut_refs)]
pub fn set_vram_megabytes(megabytes: u32) -> bool {
    if unsafe { HOST.is_some() } {
        say("video memory cannot change once the screen is set up: ask before the game starts");
        return false;
    }
    if !(PS2_VRAM_MB..=MAX_VRAM_MB).contains(&megabytes) {
        say(&alloc::format!(
            "video memory cannot be {megabytes} MB: whole megabytes from {PS2_VRAM_MB} (a PS2's) to {MAX_VRAM_MB}. Staying at {} MB",
            vram_megabytes()
        ));
        return false;
    }
    unsafe { VRAM_MB = megabytes };
    if megabytes != PS2_VRAM_MB {
        say(&alloc::format!(
            "Video memory set to {megabytes} MB (a PS2 has {PS2_VRAM_MB}): what fits now may not fit on the console"
        ));
    }
    true
}

/// Megabytes of video memory in use: 4 unless the program was started with more.
pub fn vram_megabytes() -> u32 {
    unsafe { VRAM_MB }
}

/// PC: `PS2_VRAM_MB=8` in the environment asks for more video memory. Read once, when the
/// screen is first used.
#[cfg(not(target_arch = "wasm32"))]
fn vram_from_environment() {
    if let Ok(value) = std::env::var("PS2_VRAM_MB") {
        match value.trim().parse() {
            Ok(megabytes) => {
                set_vram_megabytes(megabytes);
            }
            Err(_) => say(&alloc::format!(
                "PS2_VRAM_MB={value} is not a number of megabytes: whole megabytes from {PS2_VRAM_MB} (a PS2's) to {MAX_VRAM_MB}. Staying at {PS2_VRAM_MB} MB"
            )),
        }
    }
}

/// The video memory: the static for a PS2's 4 MB (so the default is what it always was),
/// otherwise zeroed memory from the system itself. Not from Rust's allocator, which is the
/// game's counted heap (`ps2_rt::heap`): video memory is not RAM, and must not use it up.
#[allow(static_mut_refs)]
fn memory() -> &'static mut [u32] {
    let megabytes = vram_megabytes();
    if megabytes == PS2_VRAM_MB {
        return unsafe { &mut VRAM };
    }
    let words = megabytes as usize * (1024 * 1024 / 4);
    let layout = core::alloc::Layout::array::<u32>(words).unwrap();
    // Safety: the layout is not empty; the memory is zeroed, never freed and handed out once.
    unsafe {
        let start = std::alloc::GlobalAlloc::alloc_zeroed(&std::alloc::System, layout);
        assert!(
            !start.is_null(),
            "this machine has no {megabytes} MB to spare for video memory"
        );
        core::slice::from_raw_parts_mut(start.cast(), words)
    }
}

/// One line to whoever runs the program: its terminal, or the page.
fn say(text: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    std::println!("{text}");
    #[cfg(target_arch = "wasm32")]
    {
        // The page's text output, the one `ps2-rt` prints through.
        #[link(wasm_import_module = "ps2")]
        unsafe extern "C" {
            fn ps2_print(text: *const u8, len: usize);
        }
        unsafe { ps2_print(text.as_ptr(), text.len()) };
        unsafe { ps2_print(b"\n".as_ptr(), 1) };
    }
}

#[allow(static_mut_refs)]
fn host() -> &'static mut Host {
    unsafe {
        HOST.get_or_insert_with(|| {
            #[cfg(not(target_arch = "wasm32"))]
            vram_from_environment();
            Host {
                gs: SoftGs::with_memory(memory()),
                height: 512,
                vsync: None,
            }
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

/// Whether the game draws its picture for a 16:9 TV. The picture has the same pixels
/// either way; a TV set to wide stretches them, and so must whoever shows the picture here.
static WIDE: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Says that the picture is meant for a 16:9 screen (`true`) or a 4:3 one, from now on.
pub fn set_wide(wide: bool) {
    WIDE.store(wide, core::sync::atomic::Ordering::Relaxed);
}

/// Whether the picture is to be shown at 16:9 instead of 4:3 (see [`set_wide`]). Unlike
/// the rest of this module it can be asked from any thread.
pub fn wide() -> bool {
    WIDE.load(core::sync::atomic::Ordering::Relaxed)
}

/// Web: the page's JavaScript reads the picture through these to copy it to its canvas.
#[cfg(target_arch = "wasm32")]
mod web {
    /// The page calls this before starting the game when its address says `?vram=<MB>`.
    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_set_vram_mb(megabytes: u32) {
        super::set_vram_megabytes(megabytes);
    }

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

    /// 1 when the picture is to be shown at 16:9, 0 for 4:3. A page that does not know
    /// this export shows 4:3, as every page did before there was a choice.
    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_frame_wide() -> u32 {
        super::wide() as u32
    }
}
