//! Measuring time with the CPU's cycle counter.
use core::arch::asm;

/// CPU clock of the PS2: cycles per second.
pub const CYCLES_PER_SECOND: u32 = 294_912_000;

/// The CPU's cycle counter (COP0 register 9, "Count"). It wraps around every ~14.5 seconds,
/// so subtract two readings with `wrapping_sub` and keep measurements shorter than that.
pub fn cycles() -> u32 {
    let c: u32;
    unsafe { asm!("mfc0 $8, $9", out("$8") c, options(nomem, nostack)) };
    c
}

/// Runs `f` and returns how many CPU cycles it took.
pub fn measure(f: impl FnOnce()) -> u32 {
    let start = cycles();
    f();
    cycles().wrapping_sub(start)
}

/// Cycles → microseconds.
pub fn micros(cycles: u32) -> u32 {
    (cycles as u64 * 1_000_000 / CYCLES_PER_SECOND as u64) as u32
}
