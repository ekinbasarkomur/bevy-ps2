//! `print!` / `println!`. Output goes to ps2client on the PS2, the terminal on a PC and the
//! browser console on the web.
use core::fmt::{self, Write};

/// Standard output of the platform.
pub struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        crate::platform::write(s);
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    let _ = Stdout.write_fmt(args);
}

/// Prints formatted text, like the standard `print!`: to ps2client on the PS2, the
/// terminal on a PC and the browser console on the web.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::print::_print(core::format_args!($($arg)*)) };
}

/// Like [`print!`], with a new line at the end.
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => {{ $crate::print::_print(core::format_args!($($arg)*)); $crate::print!("\n"); }};
}
