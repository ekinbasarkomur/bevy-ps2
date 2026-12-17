//! Atomics for a CPU that has none.
//!
//! The PS2's CPU lacks the `ll`/`sc` instructions that atomic types are built on. The target
//! therefore offers only the simple half of `core::sync::atomic`: types up to 32 bits with
//! `load` and `store`, and nothing that reads and writes in one step (`fetch_add`,
//! `compare_exchange`, ...). This module supplies both halves:
//!
//! - **load/store**: the compiler calls `__atomic_load_N` / `__atomic_store_N`. On one core an
//!   aligned read or write of up to 32 bits is a single instruction and cannot be interrupted
//!   half-way, so these are plain reads and writes.
//! - **everything else**: crates that need it (Bevy does) use `portable-atomic`, which asks a
//!   `critical-section` implementation to make the operation uninterruptible. Ours turns
//!   interrupts off for those few instructions, which is enough on one core.
//!   `DIntr`/`EIntr` are PS2SDK kernel calls.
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

macro_rules! load_store {
    ($ty:ty, $load:ident, $store:ident) => {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $load(ptr: *const $ty, _ordering: i32) -> $ty {
            unsafe { ptr.read_volatile() }
        }

        #[unsafe(no_mangle)]
        unsafe extern "C" fn $store(ptr: *mut $ty, value: $ty, _ordering: i32) {
            unsafe { ptr.write_volatile(value) }
        }
    };
}

load_store!(u8, __atomic_load_1, __atomic_store_1);
load_store!(u16, __atomic_load_2, __atomic_store_2);
load_store!(u32, __atomic_load_4, __atomic_store_4);
