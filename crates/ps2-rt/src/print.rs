//! `print!` / `println!` → C `printf` → ps2link → ps2client on the Pi.
use core::ffi::c_char;
use core::fmt::{self, Write};

/// Writes to stdout through PS2SDK's `printf`.
pub struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        // printf needs a NUL-terminated string, so copy in chunks.
        for chunk in s.as_bytes().chunks(255) {
            let mut buf = [0u8; 256];
            buf[..chunk.len()].copy_from_slice(chunk);
            unsafe { ps2_sys::libc::printf(c"%s".as_ptr(), buf.as_ptr() as *const c_char) };
        }
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    let _ = Stdout.write_fmt(args);
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::print::_print(core::format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => {{ $crate::print::_print(core::format_args!($($arg)*)); $crate::print!("\n"); }};
}
