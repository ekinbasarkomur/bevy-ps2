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

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    crate::println!("PANIC: {info}");
    // Re-initialise the text screen so the message shows whatever video state we were in.
    unsafe { ps2_sys::debug::init_scr() };
    let _ = write!(Screen, "\n\n  PANIC: {info}\n");
    crate::test::finish(101)
}
