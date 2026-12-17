//! Runtime for Rust programs on the PS2 (Emotion Engine).
//!
//! Depend on this crate and you get:
//! - [`entry!`]    — declares your `fn main()` as the program entry point
//! - [`print!`] / [`println!`] — text to stdout (shown by ps2client on the Pi)
//! - a heap        — `alloc` works: `Box`, `Vec`, `String`
//! - a panic handler — prints the message on stdout and on the TV, then reports a failed test
//! - hardware `f32` — see [`float`]
//! - atomics       — see [`atomics`]
//! - [`fs`]        — read and write whole files (`host:`, `mc0:`, `mass:` ...)
//! - [`time`]      — CPU cycle counter for measuring
//! - [`test`]      — pass/fail protocol read by `~/ps2/bin/ps2-test`
#![no_std]
#![feature(asm_experimental_arch)]

pub mod atomics;
pub mod float;
pub mod fs;
pub mod heap;
mod panic;
pub mod print;
pub mod test;
pub mod time;

/// Declares the program entry point. PS2SDK's startup code (crt0) calls C `main`;
/// this macro defines it and calls your function.
///
/// ```ignore
/// ps2_rt::entry!(main);
/// fn main() { ps2_rt::println!("hi"); }
/// ```
#[macro_export]
macro_rules! entry {
    ($f:path) => {
        #[unsafe(export_name = "main")]
        pub extern "C" fn __ps2_entry(_argc: i32, _argv: *const *const u8) -> i32 {
            let f: fn() = $f;
            f();
            $crate::sleep_forever()
        }
    };
}

/// Parks the program. Returning from `main` would hand control back to ps2link's loader.
pub fn sleep_forever() -> ! {
    loop {
        unsafe { ps2_sys::kernel::SleepThread() };
    }
}
