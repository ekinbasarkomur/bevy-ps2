//! The few things that differ per platform, in one place. Everything else in this crate is
//! written once on top of these.
//!
//! Three platforms: the PS2 (`target_arch = "mips64"`), the web (`wasm32`) and a PC (the rest).

/// Stack size of a PS2 program (set by PS2SDK's linker script). The PC and web builds run the
/// game on a stack of the same size, doubled on 64-bit machines where every pointer and
/// `usize` on the stack is twice as large.
pub const STACK_LIMIT: usize = 128 * 1024;

#[cfg(target_arch = "mips64")]
mod imp {
    use core::ffi::c_char;

    /// The priority programs run at (1 is the most urgent, 127 the least).
    ///
    /// A program starts at priority 1. ps2link, which stays in memory so the console can be
    /// reset over the network, has its thread at priority 20: a program that loops without
    /// sleeping would starve it, and the console could then only be reset by hand. Running
    /// below ps2link means it can always interrupt us, whatever our code is doing.
    pub const PRIORITY: i32 = 64;

    pub fn start() {
        unsafe {
            use ps2_sys::kernel::{ChangeThreadPriority, GetThreadId};
            ChangeThreadPriority(GetThreadId(), PRIORITY);
        }
    }

    pub fn write(text: &str) {
        // printf needs a NUL-terminated string, so copy in chunks.
        for chunk in text.as_bytes().chunks(255) {
            let mut buf = [0u8; 256];
            buf[..chunk.len()].copy_from_slice(chunk);
            unsafe { ps2_sys::libc::printf(c"%s".as_ptr(), buf.as_ptr() as *const c_char) };
        }
    }

    pub fn exit(_status: u32) -> ! {
        park()
    }

    pub fn park() -> ! {
        loop {
            unsafe { ps2_sys::kernel::SleepThread() };
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use std::string::ToString;

    // Supplied by the page's JavaScript (web/ps2.js) or the Node test runner.
    #[link(wasm_import_module = "ps2")]
    unsafe extern "C" {
        fn ps2_print(text: *const u8, len: usize);
        fn ps2_exit(status: u32);
    }

    /// The browser has no terminal: route panics through `ps2_print`, then report failure.
    fn start() {
        std::panic::set_hook(std::boxed::Box::new(|info| {
            write("PANIC: ");
            write(&info.to_string());
            write("\nPS2TEST status=101\n");
            unsafe { ps2_exit(101) };
        }));
    }

    pub fn run(f: fn()) {
        start();
        f();
    }

    pub fn write(text: &str) {
        unsafe { ps2_print(text.as_ptr(), text.len()) };
    }

    pub fn exit(status: u32) -> ! {
        unsafe { ps2_exit(status) };
        park()
    }

    /// A web page cannot block, so "parking" stops this call with a trap. The runner has
    /// already been told the result through `ps2_exit`.
    pub fn park() -> ! {
        core::arch::wasm32::unreachable()
    }
}

#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
mod imp {
    use std::io::Write;

    /// Runs the game on a thread whose stack is as small as the console's, so code that
    /// would overflow the stack on a PS2 overflows here too.
    pub fn run(f: fn()) {
        let size = super::STACK_LIMIT * (core::mem::size_of::<usize>() / 4);
        let game = std::thread::Builder::new()
            .name("game".into())
            .stack_size(size)
            .spawn(f);
        if game
            .expect("could not start the game thread")
            .join()
            .is_err()
        {
            std::process::exit(101);
        }
    }

    pub fn write(text: &str) {
        let mut out = std::io::stdout();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }

    pub fn exit(status: u32) -> ! {
        std::process::exit(status as i32)
    }

    pub fn park() -> ! {
        std::process::exit(0)
    }
}

#[cfg(not(target_arch = "mips64"))]
pub use imp::run;
#[cfg(target_arch = "mips64")]
pub use imp::start;
pub use imp::{exit, park, write};
