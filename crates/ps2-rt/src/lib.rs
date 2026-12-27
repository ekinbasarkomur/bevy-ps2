//! Runtime for Rust programs on the PS2 (Emotion Engine), and its stand-ins on PC and web.
//!
//! Depend on this crate and you get, on every platform:
//! - [`entry!`]    — declares your `fn main()` as the program entry point
//! - [`print!`] / [`println!`] — text to stdout (ps2client on the development machine, the terminal, the browser console)
//! - a heap        — `alloc` works: `Box`, `Vec`, `String`; limited to [`heap::LIMIT`] everywhere
//! - a panic handler — prints the message, then reports a failed test
//! - [`fs`]        — read and write whole files
//! - [`time`]      — a cycle counter for measuring
//! - [`mod@test`]  — the pass/fail protocol read by the test runners
//! - [`vu0`]       — Bevy's vector maths on the console's vector unit 0, glam elsewhere
//!
//! and on the PS2 only: hardware `f32` ([`float`]) and atomics (`atomics`).
//!
//! # One rule set for three platforms
//! A game written against this crate runs on a PS2, a PC and the web. The PC and web
//! versions exist for developing and debugging, so they must not be more forgiving than the
//! console: the heap limit is the same number of bytes on all three, going over it fails the
//! same way, and the stack is as small as the console's ([`platform::STACK_LIMIT`]).
#![no_std]
#![cfg_attr(target_arch = "mips64", feature(asm_experimental_arch))]

extern crate alloc;
#[cfg(not(target_arch = "mips64"))]
extern crate std;

#[cfg(target_arch = "mips64")]
pub mod atomics;
#[cfg(target_arch = "mips64")]
pub mod card;
#[cfg(target_arch = "mips64")]
mod fault;
pub mod float;
pub mod fs;
pub mod heap;
#[cfg(target_arch = "mips64")]
mod panic;
pub mod platform;
pub mod print;
pub mod test;
pub mod time;
pub mod vu0;

/// Declares the program entry point.
///
/// ```ignore
/// ps2_rt::entry!(main);
/// fn main() { ps2_rt::println!("hi"); }
/// ```
///
/// On the PS2 this defines the C `main` that PS2SDK's startup code calls. On PC and web it
/// defines `ps2_main`, which the example's `src/main.rs` (PC) or the web page calls.
#[macro_export]
macro_rules! entry {
    ($f:path) => {
        #[cfg(target_arch = "mips64")]
        #[unsafe(export_name = "main")]
        pub extern "C" fn __ps2_entry(argc: i32, argv: *const *const u8) -> i32 {
            $crate::platform::start(argc, argv);
            let f: fn() = $f;
            f();
            $crate::platform::park()
        }

        #[cfg(not(target_arch = "mips64"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn ps2_main() {
            $crate::platform::run($f);
        }
    };
}

/// Parks the program for good. On the PS2, returning from `main` would hand control back to
/// ps2link's loader; on a PC it ends the process.
pub fn sleep_forever() -> ! {
    platform::park()
}
