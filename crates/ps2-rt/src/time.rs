//! Measuring time with a cycle counter.
//!
//! On the PS2 this is the CPU's real cycle counter. On PC and web it is the wall clock
//! converted to PS2 cycles, so code that measures *elapsed time* behaves the same. It says
//! nothing about how long the PS2's CPU would need for the same work: a PC is far faster.

/// CPU clock of the PS2: cycles per second.
pub const CYCLES_PER_SECOND: u32 = 294_912_000;

/// The cycle counter. It wraps around every ~14.5 seconds, so subtract two readings with
/// `wrapping_sub` and keep measurements shorter than that.
#[cfg(target_arch = "mips64")]
pub fn cycles() -> u32 {
    let c: u32;
    // COP0 register 9, "Count".
    unsafe { core::arch::asm!("mfc0 $8, $9", out("$8") c, options(nomem, nostack)) };
    c
}

/// PC and web: time advances by exactly one TV frame per frame, however fast or slow the
/// machine is, so a game sees the timing it would see on a console that holds its frame rate.
/// Within a frame the wall clock is used, capped just below one frame.
#[cfg(not(target_arch = "mips64"))]
pub fn cycles() -> u32 {
    let to_cycles = |nanos: u64| (nanos as u128 * CYCLES_PER_SECOND as u128 / 1_000_000_000) as u64;
    let now = clock_nanos();
    let total = match unsafe { FRAMES } {
        // Before the first frame boundary there is no frame length to cap by.
        None => to_cycles(now),
        Some(f) => f.base + to_cycles(now.saturating_sub(f.started)).min(f.period as u64 - 1),
    };
    total as u32
}

/// Where the frame-based clock stands (PC and web).
#[cfg(not(target_arch = "mips64"))]
#[derive(Clone, Copy)]
struct Frames {
    /// Cycles at the last frame boundary.
    base: u64,
    /// Wall clock at the last frame boundary.
    started: u64,
    /// Cycles per frame.
    period: u32,
}

#[cfg(not(target_arch = "mips64"))]
static mut FRAMES: Option<Frames> = None;

/// PC and web: called once per frame, at the vertical blank. `hz` is the TV's frame rate.
#[cfg(not(target_arch = "mips64"))]
pub fn frame_boundary(hz: u32) {
    let period = CYCLES_PER_SECOND / hz;
    let now = clock_nanos();
    unsafe {
        let base = match FRAMES {
            None => cycles() as u64,
            Some(f) => f.base,
        };
        FRAMES = Some(Frames {
            base: base + period as u64,
            started: now,
            period,
        });
    }
}

/// Nanoseconds since the program started (PC).
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
fn clock_nanos() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// Nanoseconds since the page loaded (web): the standard library has no clock there, so the
/// page's JavaScript supplies one.
#[cfg(target_arch = "wasm32")]
fn clock_nanos() -> u64 {
    #[link(wasm_import_module = "ps2")]
    unsafe extern "C" {
        fn ps2_now_ms() -> f64;
    }
    (unsafe { ps2_now_ms() } * 1_000_000.0) as u64
}

/// Runs `f` and returns how many cycles it took.
pub fn measure(f: impl FnOnce()) -> u32 {
    let start = cycles();
    f();
    cycles().wrapping_sub(start)
}

/// Cycles → microseconds.
pub fn micros(cycles: u32) -> u32 {
    (cycles as u64 * 1_000_000 / CYCLES_PER_SECOND as u64) as u32
}
