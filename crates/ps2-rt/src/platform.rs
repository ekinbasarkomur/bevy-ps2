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

    /// Where the program was started from, as the first letters of its own path:
    /// `h` = `host:` (ps2link), `c` = `cdrom0:` (a disc, or a disc image through OPL),
    /// `m` = `mass:` (USB) or `mc0:`; 0 if the loader did not say.
    static mut STARTED_FROM: [u8; 2] = [0; 2];

    /// Whether the word `self-play` was passed to the program: see [`self_play`].
    static mut SELF_PLAY: bool = false;

    /// Called once by the entry point with what the loader passed to `main`.
    pub fn start(argc: i32, argv: *const *const u8) {
        unsafe {
            use ps2_sys::kernel::{ChangeThreadPriority, GetThreadId};
            ChangeThreadPriority(GetThreadId(), PRIORITY);
            crate::fault::install();
            if argc > 0 && !argv.is_null() && !(*argv).is_null() {
                let path = *argv;
                STARTED_FROM = [
                    (*path).to_ascii_lowercase(),
                    (*path.add(1)).to_ascii_lowercase(),
                ];
                for at in 1..argc as usize {
                    let word = *argv.add(at);
                    if !word.is_null() && core::ffi::CStr::from_ptr(word.cast()) == c"self-play" {
                        SELF_PLAY = true;
                    }
                }
            }
        }
    }

    /// True if the program was started with the word `self-play`, as `./x ps2 <game> --test`
    /// starts it: a test, whether or not a controller is plugged into the console.
    pub fn self_play() -> bool {
        unsafe { SELF_PLAY }
    }

    /// The device the program's own files are on. A game started over the network reads
    /// its assets from the development machine, one started from a disc reads the disc.
    pub fn home() -> super::Home {
        match unsafe { STARTED_FROM } {
            [b'c', b'd'] => super::Home::Disc,
            [b'm', b'a'] => super::Home::Usb,
            _ => super::Home::Host,
        }
    }

    /// Prints text through the console's `printf`: to ps2client.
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

    /// Stops here for good: the console has nowhere to exit to.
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

    /// Runs the game, after setting up where a panic is reported.
    pub fn run(f: fn()) {
        start();
        f();
    }

    /// The page calls this before starting the game when its address says `?ram=<MB>`.
    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_set_ram_mb(megabytes: u32) {
        crate::heap::set_ram_megabytes(megabytes as usize);
    }

    /// Prints text to the browser's console.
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

    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Condvar, Mutex};

    /// What the program's first thread has been asked to do while the game runs.
    static MAIN_JOB: Mutex<Option<fn()>> = Mutex::new(None);
    static MAIN_WAKE: Condvar = Condvar::new();
    static GAME_RUNNING: AtomicBool = AtomicBool::new(true);

    /// Gives the program's first thread something to do while the game runs on its own.
    ///
    /// Some systems (macOS) only let the first thread own a window, and the game is not on
    /// it: see [`run`]. Whoever shows the picture in a window hands its event loop over
    /// with this, before the game starts or from the game itself. The job should return
    /// once [`game_running`] is false. Only the last job given is run.
    pub fn on_main_thread(job: fn()) {
        *MAIN_JOB.lock().unwrap() = Some(job);
        MAIN_WAKE.notify_all();
    }

    /// False once the game's `main` has returned.
    pub fn game_running() -> bool {
        GAME_RUNNING.load(Ordering::Relaxed)
    }

    /// Tells the first thread that the game is over, however its thread ends.
    struct Finished;

    impl Drop for Finished {
        fn drop(&mut self) {
            GAME_RUNNING.store(false, Ordering::Relaxed);
            // Taking the lock first: the first thread is then either before its check of
            // `game_running` or already waiting, never in between.
            drop(MAIN_JOB.lock());
            MAIN_WAKE.notify_all();
        }
    }

    /// Runs the game on a thread whose stack is as small as the console's, so code that
    /// would overflow the stack on a PS2 overflows here too. The calling thread waits for
    /// it, and meanwhile runs a job given with [`on_main_thread`], if one is.
    pub fn run(f: fn()) {
        // PS2_RAM_MB=64: more RAM than a PS2 has, for experiments (see `crate::heap`).
        if let Some(megabytes) = std::env::var("PS2_RAM_MB")
            .ok()
            .and_then(|value| value.parse().ok())
        {
            crate::heap::set_ram_megabytes(megabytes);
        }
        let size = super::STACK_LIMIT * (core::mem::size_of::<usize>() / 4);
        let game = std::thread::Builder::new()
            .name("game".into())
            .stack_size(size)
            .spawn(move || {
                let _finished = Finished;
                f()
            })
            .expect("could not start the game thread");
        let mut job = MAIN_JOB.lock().unwrap();
        while game_running() {
            if let Some(run) = job.take() {
                drop(job);
                run();
                job = MAIN_JOB.lock().unwrap();
            } else {
                job = MAIN_WAKE.wait(job).unwrap();
            }
        }
        drop(job);
        if game.join().is_err() {
            std::process::exit(101);
        }
    }

    /// Prints text to the terminal.
    pub fn write(text: &str) {
        let mut out = std::io::stdout();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }

    /// What to do last, whichever way the program ends through [`exit`].
    static AT_EXIT: Mutex<Option<fn()>> = Mutex::new(None);

    /// Has `last` called once when the program ends through [`exit`] or [`park`], on the
    /// thread that ends it. (A window uses it to say what it showed.)
    pub fn at_exit(last: fn()) {
        *AT_EXIT.lock().unwrap() = Some(last);
    }

    pub fn exit(status: u32) -> ! {
        let last = AT_EXIT.lock().ok().and_then(|mut last| last.take());
        if let Some(last) = last {
            last();
        }
        std::process::exit(status as i32)
    }

    /// Ends the program with status 0, like `exit`.
    pub fn park() -> ! {
        exit(0)
    }
}

/// Where a game's own files are read from; see [`home`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// The development machine (`host:`): ps2link on a console, the current folder on a
    /// PC, the files the page handed over on the web.
    Host,
    /// The disc, or a disc image started by a loader such as OPL (`cdrom0:`).
    Disc,
    /// A USB stick (`mass:`).
    Usb,
}

/// Checks that the stack has not grown past its end; panics with a clear message if it
/// has. A console has nothing that stops a stack from growing into the heap: the
/// program would carry on with damaged memory and fail somewhere unrelated later. The
/// frame loop calls this once a frame. (A PC stops such a program by itself.)
pub fn check_stack() {
    #[cfg(target_arch = "mips64")]
    crate::fault::check_stack();
}

/// Off-console a game's files are always "on the development machine".
#[cfg(not(target_arch = "mips64"))]
pub fn home() -> Home {
    Home::Host
}
#[cfg(target_arch = "mips64")]
pub use imp::home;

#[cfg(not(target_arch = "mips64"))]
pub use imp::run;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub use imp::{at_exit, game_running, on_main_thread};
pub use imp::{park, write};
#[cfg(target_arch = "mips64")]
pub use imp::{self_play, start};

/// What [`on_exit`] registered. Only touched from the main thread.
static mut ON_EXIT: Option<fn()> = None;

/// Registers something to do when the program ends through [`exit`], which is also how
/// a finished test and a panic end: for hardware that would otherwise carry on by
/// itself, such as a controller's motors. One hook; a later call replaces it and gets the
/// one before it back, to be called by the new one.
pub fn on_exit(hook: fn()) -> Option<fn()> {
    #[allow(static_mut_refs)]
    unsafe {
        ON_EXIT.replace(hook)
    }
}

/// Ends the program with `status` (see [`crate::test`]).
pub fn exit(status: u32) -> ! {
    // Taken out first: a hook that fails must not be run again by the panic it causes.
    #[allow(static_mut_refs)]
    if let Some(hook) = unsafe { ON_EXIT.take() } {
        hook();
    }
    imp::exit(status)
}
