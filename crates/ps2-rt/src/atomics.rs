//! Atomics for a CPU that has none.
//!
//! The PS2's CPU lacks the `ll`/`sc` instructions that atomic types are built on, so the
//! target declares "no atomics" and `core::sync::atomic` types do not exist. Crates that
//! need atomics (Bevy does) use the `portable-atomic` crate instead, which asks a
//! `critical-section` implementation to make each operation uninterruptible.
//!
//! This is that implementation: the PS2 has one core, so turning interrupts off for the
//! few instructions of the operation is enough. `DIntr`/`EIntr` are PS2SDK kernel calls.
use critical_section::{Impl, RawRestoreState, set_impl};
use ps2_sys::kernel::{DIntr, EIntr};

struct InterruptsOff;
set_impl!(InterruptsOff);

unsafe impl Impl for InterruptsOff {
    /// Returns whether interrupts were on, so nested sections restore correctly.
    unsafe fn acquire() -> RawRestoreState {
        unsafe { DIntr() != 0 }
    }
    unsafe fn release(were_enabled: RawRestoreState) {
        if were_enabled {
            unsafe { EIntr() };
        }
    }
}
