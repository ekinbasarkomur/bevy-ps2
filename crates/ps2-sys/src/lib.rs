//! Raw FFI declarations for the PS2SDK C libraries (linked by the ps2dev GCC).
//!
//! Hand-written and kept small on purpose: only functions this workspace calls.
//! Signatures follow the PS2SDK headers (`ee/kernel/include/kernel.h`,
//! `ee/debug/include/debug.h`, newlib). ABI: n32, so `int`/`long`/pointers are
//! 32-bit, `long long` is 64-bit in one register, `float` travels in FPU registers.
#![no_std]

use core::ffi::{c_char, c_int, c_uint, c_void};

/// newlib (libc)
pub mod libc {
    use super::*;
    unsafe extern "C" {
        pub fn printf(fmt: *const c_char, ...) -> c_int;
        pub fn memalign(align: c_uint, size: c_uint) -> *mut c_void;
        pub fn free(ptr: *mut c_void);
    }
}

/// EE kernel (libkernel)
pub mod kernel {
    use super::*;
    unsafe extern "C" {
        /// Disable interrupts. Returns non-zero if they were enabled before the call.
        pub fn DIntr() -> c_int;
        /// Enable interrupts. Returns non-zero if they were enabled before the call.
        pub fn EIntr() -> c_int;
        /// Put the current thread to sleep forever (until WakeupThread).
        pub fn SleepThread() -> c_int;
        /// Write the data cache back to RAM for an address range (needed before DMA reads it).
        pub fn SyncDCache(start: *mut c_void, end: *mut c_void);
        /// BIOS call that sets the TV mode. `mode`: 2 = NTSC, 3 = PAL. `field`: 0 = field, 1 = frame.
        pub fn SetGsCrt(interlace: i16, mode: i16, field: i16);
        /// Sets the GS interrupt mask register (not writable directly from user code).
        pub fn GsPutIMR(imr: u64) -> u64;
        /// Copies the console's ROM version string (at least 14 bytes); byte 4 is the region letter.
        pub fn GetRomName(name: *mut c_char) -> *mut c_char;
    }
}

/// On-screen debug text (libdebug)
pub mod debug {
    use super::*;
    unsafe extern "C" {
        pub fn init_scr();
        pub fn scr_printf(fmt: *const c_char, ...);
        /// Reads pixels back from video memory into `dest`. `vram_addr` is in 2048-pixel pages
        /// (the FBP value), `psm` 0 = 32-bit colour. Returns non-zero on success.
        pub fn ps2_screenshot(
            dest: *mut c_void,
            vram_addr: c_uint,
            x: c_uint,
            y: c_uint,
            width: c_uint,
            height: c_uint,
            psm: c_uint,
        ) -> c_int;
    }
}
