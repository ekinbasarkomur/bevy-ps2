//! PS2 panic handler: message to stdout and to the TV, then a failed-test marker.
//! (On PC and web the standard library's handler runs; see `platform::start` for the web.)
use core::ffi::c_char;
use core::fmt::{self, Write};

/// Writes to the TV through PS2SDK's debug text screen.
struct Screen;

impl Write for Screen {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for chunk in s.as_bytes().chunks(127) {
            let mut buf = [0u8; 128];
            buf[..chunk.len()].copy_from_slice(chunk);
            unsafe { ps2_sys::debug::scr_printf(c"%s".as_ptr(), buf.as_ptr() as *const c_char) };
        }
        Ok(())
    }
}

/// Shows a message on the TV, whatever video state the program was in.
pub(crate) fn on_screen(message: fmt::Arguments) {
    unsafe { ps2_sys::debug::init_scr() };
    let _ = Screen.write_fmt(message);
}

/// Set once a panic is being reported, so that a second failure while reporting (out of
/// memory, say) ends the program instead of going round in circles.
static mut REPORTING: bool = false;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    if unsafe { REPORTING } {
        crate::platform::park();
    }
    unsafe { REPORTING = true };
    // The TV first: a game started from a disc has nowhere else to say what went wrong,
    // and the network link may be the thing that failed.
    on_screen(format_args!("\n\n  PANIC: {info}\n"));
    crate::println!("PANIC: {info}");
    crate::test::finish(101)
}
