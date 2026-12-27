//! The memory card in slot 1, through PS2SDK's `libmc` (console only).
//!
//! The C library's file calls reach the card too, but they stop the game until the card
//! is done, which for a small save is most of a second. The card's own service takes a
//! call and answers when it is done: a [`Task`] writes a whole file that way while the
//! game goes on. The service also gives true answers where the C library does not:
//! deleting a file that is not there is an error here, and "done" there with the driver
//! in the console's ROM.
//!
//! What the service is asked at once ([`read`], [`info`], [`remove`]) may come while a
//! task is under way: it waits for the one call the card is busy with, not for the task.
//! [`crate::fs`] does not look out for a task when it reads, writes or opens `mc0:` (a look
//! there would put this whole module into every game that reads a file): use this module
//! for the card, or wait until nothing is [`running`].
//!
//! Paths are the ones of [`crate::fs`]: `mc0:/FOLDER/name`.
use crate::fs::{Error, MAX_PATH};
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use ps2_sys::mc;

/// A memory card hands out room in pieces of this many bytes.
const CLUSTER: u32 = 1024;

/// What [`info`] and [`state`] say about the card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// A formatted card with this many bytes free.
    Ready(u32),
    /// No card, or one that cannot be read.
    Missing,
    /// A card that has never been formatted.
    Unformatted,
    /// The driver gave no answer.
    Unknown,
}

/// Loads the card's drivers from the console's ROM, once. Loaders such as ps2link and OPL
/// have usually loaded them already, and loading them again does no harm. The file calls
/// for `mc0:` need this too.
pub fn load_driver() {
    static DONE: AtomicBool = AtomicBool::new(false);
    // (Load, then store: the PS2's CPU has no atomic swap, and one thread runs games.)
    if !DONE.load(Relaxed) {
        DONE.store(true, Relaxed);
        unsafe {
            ps2_sys::sif::SifInitRpc(0);
            for module in [c"rom0:SIO2MAN", c"rom0:MCMAN", c"rom0:MCSERV"] {
                ps2_sys::sif::SifLoadModule(module.as_ptr(), 0, core::ptr::null());
            }
        }
    }
}

/// Connects to the card's service, once; false if it does not answer.
fn connect() -> bool {
    static ASKED: AtomicBool = AtomicBool::new(false);
    static CONNECTED: AtomicBool = AtomicBool::new(false);
    load_driver();
    if !ASKED.load(Relaxed) {
        ASKED.store(true, Relaxed);
        CONNECTED.store(unsafe { mc::mcInit(mc::MC_TYPE_MC) } >= 0, Relaxed);
    }
    CONNECTED.load(Relaxed)
}

/// `mc0:/FOLDER/name` as libmc wants it: without the device, NUL-terminated.
fn name(path: &str) -> Result<[u8; MAX_PATH + 1], Error> {
    let path = path.strip_prefix("mc0:").ok_or(Error(-1))?;
    if path.len() > MAX_PATH || path.as_bytes().contains(&0) {
        return Err(Error(-1));
    }
    let mut name = [0; MAX_PATH + 1];
    name[..path.len()].copy_from_slice(path.as_bytes());
    Ok(name)
}

/// Whether a call to the card's service is under way, and the answer of one that has
/// ended before anybody asked for it. The service does one call at a time. (Only
/// touched from the main thread, like the rest of this module.)
static mut SENT: bool = false;
static mut ANSWER: Option<c_int> = None;

/// Sends a call; its answer comes from [`check`]. A call that cannot be sent has failed.
fn send(call: impl FnOnce() -> c_int) {
    let sent = call() == 0;
    unsafe {
        SENT = sent;
        ANSWER = if sent { None } else { Some(-1) };
    }
}

/// Takes the answer that was kept.
fn kept() -> Option<c_int> {
    unsafe { (&raw mut ANSWER).replace(None) }
}

/// The answer of the call under way, or `None` while the card is still busy with it.
fn check() -> Option<c_int> {
    unsafe {
        if SENT {
            let mut result = 0;
            match mc::mcSync(1, core::ptr::null_mut(), &mut result) {
                0 => return None,
                1 => ANSWER = Some(result),
                _ => ANSWER = Some(-1),
            }
            SENT = false;
        }
        // Nothing under way and nothing kept: nothing to wait for either.
        Some(kept().unwrap_or(-1))
    }
}

/// Waits for the call under way, if there is one, and keeps its answer for whoever sent
/// it: another call can be sent then.
fn settle() -> Option<c_int> {
    unsafe {
        if SENT {
            ANSWER = Some(wait());
        }
        kept()
    }
}

/// Waits for the answer of the call just sent.
fn wait() -> c_int {
    loop {
        if let Some(answer) = check() {
            return answer;
        }
        core::hint::spin_loop();
    }
}

/// Does something with the card at once, between two calls of a [`Task`] that is under
/// way: waits for the call the card is busy with, and gives the task its answer after.
pub(crate) fn between<T>(work: impl FnOnce() -> T) -> T {
    let kept = settle();
    let done = work();
    unsafe { ANSWER = kept };
    done
}

/// A memory card can only do one thing at a time, and most of what it does takes far
/// longer than a frame. A `Task` does one whole piece of work, such as writing a file,
/// call by call, and never waits: [`begin`] starts it and [`poll`], asked once a frame,
/// moves it on. One task at a time.
#[derive(Clone, Copy)]
pub enum Task<'a> {
    /// How the card is; the answer goes through [`state`].
    Info,
    /// The size of a file in bytes; negative if there is none.
    Size(&'a str),
    /// Creates a folder; negative if it is there already.
    MakeDir(&'a str),
    /// Creates or replaces a file. 0 when it is whole on the card.
    Write(&'a str, &'a [u8]),
}

/// Where a task is: which call has been sent.
#[derive(Clone, Copy)]
enum Stage {
    /// A call whose answer is the task's.
    Only,
    /// Opening a file to find its size.
    OpenToRead,
    Seek(c_int),
    /// Its size is known, and [`begin_read`]'s function goes on with it.
    More(c_int, More),
    /// Opening a file to write it.
    OpenToWrite,
    Write(c_int),
    /// Closing it: the task's result if that goes well.
    Close(c_int),
}

/// Goes on with an open file: takes the last call's answer, and sends the next call or
/// gives the task's result.
type More = fn(c_int, c_int) -> Option<c_int>;

struct Running {
    stage: Stage,
    /// What is left to be written.
    data: *const u8,
    left: usize,
    /// What comes after a file's size. A pointer, so that only a program that calls
    /// [`begin_read`] has the code.
    more: Option<More>,
}

static mut RUNNING: Option<Running> = None;
/// The file of the last [`begin_read`], until somebody takes it.
static mut READ_IN: Option<ReadIn> = None;
/// Where the card's service puts what [`Task::Info`] asks for: kind, free room, format.
static mut INFO: [c_int; 3] = [0; 3];
/// What was to be done when the program ends, before [`finish_task`] was added to it.
static mut BEFORE_EXIT: Option<fn()> = None;

/// Creates it if it is missing, empties it, for writing: the C library's flags, which are
/// the card driver's own too.
const REPLACE: c_int = 0x0200 | 0x0400 | 0x0002;
const READ: c_int = 0x0001;

/// Starts a task. Any task still running is waited for, and its answer lost.
///
/// # Safety
/// The bytes of a [`Task::Write`] are read while the task runs: they must stay where they
/// are, unchanged, until [`poll`] has given the answer.
pub unsafe fn begin(task: Task) {
    while running() {
        poll();
    }
    let mut run = Running {
        stage: Stage::Only,
        data: core::ptr::null(),
        left: 0,
        more: None,
    };
    let path = match task {
        Task::Info => Ok([0; MAX_PATH + 1]),
        Task::Size(path) | Task::MakeDir(path) | Task::Write(path, _) => name(path),
    };
    let connected = connect();
    // A program that ends in the middle would leave half a file, or an answer on its way
    // into memory that is no longer its own.
    unsafe {
        static mut HOOKED: bool = false;
        if !HOOKED {
            HOOKED = true;
            BEFORE_EXIT = crate::platform::on_exit(finish_task);
        }
    }
    send(|| {
        let Ok(path) = path else { return -1 };
        if !connected {
            return -1;
        }
        let path = path.as_ptr() as *const c_char;
        match task {
            Task::Info => send_info(),
            Task::MakeDir(_) => unsafe { mc::mcMkDir(0, 0, path) },
            Task::Size(_) => {
                run.stage = Stage::OpenToRead;
                unsafe { mc::mcOpen(0, 0, path, READ) }
            }
            Task::Write(_, data) => {
                run.stage = Stage::OpenToWrite;
                (run.data, run.left) = (data.as_ptr(), data.len());
                unsafe { mc::mcOpen(0, 0, path, REPLACE) }
            }
        }
    });
    if let (Task::Info, false) = (task, connected) {
        unsafe { ANSWER = Some(NO_SERVICE) };
    }
    unsafe { RUNNING = Some(run) };
}

/// Whether a task is under way.
pub fn running() -> bool {
    #[allow(static_mut_refs)]
    unsafe {
        RUNNING.is_some()
    }
}

/// Moves the task on as far as the card has come. Its answer once it is done (negative
/// for an error), `None` before that.
pub fn poll() -> Option<c_int> {
    #[allow(static_mut_refs)]
    let Some(run) = (unsafe { &mut RUNNING }) else {
        return Some(-1);
    };
    loop {
        let answer = check()?;
        let close = |run: &mut Running, fd: c_int, result: c_int| {
            run.stage = Stage::Close(result);
            send(|| unsafe { mc::mcClose(fd) });
        };
        let result = match run.stage {
            Stage::Only => answer,
            Stage::OpenToRead | Stage::OpenToWrite if answer < 0 => answer,
            Stage::OpenToRead => {
                run.stage = Stage::Seek(answer);
                send(|| unsafe { mc::mcSeek(answer, 0, 2) });
                continue;
            }
            Stage::Seek(fd) => {
                match run.more {
                    Some(more) if answer > 0 => {
                        run.stage = Stage::More(fd, more);
                        more(fd, answer);
                    }
                    _ => close(run, fd, answer),
                }
                continue;
            }
            Stage::More(fd, more) => {
                if let Some(result) = more(fd, answer) {
                    close(run, fd, result);
                }
                continue;
            }
            Stage::OpenToWrite | Stage::Write(_) => {
                let fd = match run.stage {
                    Stage::Write(fd) => {
                        // Nothing written: the card is full, or gone.
                        if answer <= 0 {
                            close(run, fd, answer.min(-1));
                            continue;
                        }
                        let done = (answer as usize).min(run.left);
                        run.data = unsafe { run.data.add(done) };
                        run.left -= done;
                        fd
                    }
                    _ => answer,
                };
                if run.left == 0 {
                    close(run, fd, 0);
                } else {
                    run.stage = Stage::Write(fd);
                    let (data, left) = (run.data, run.left as c_int);
                    send(|| unsafe { mc::mcWrite(fd, data.cast(), left) });
                }
                continue;
            }
            // What the driver still held back is written on closing: that can fail too.
            Stage::Close(result) if result == 0 => answer.min(0),
            Stage::Close(result) => result,
        };
        unsafe { RUNNING = None };
        return Some(result);
    }
}

/// A file on its way into memory.
struct ReadIn {
    lines: Vec<Line>,
    size: usize,
    /// The call for the bytes has been sent.
    asked: bool,
}

/// Starts reading a whole file, as [`begin`] starts a task. [`poll`]'s answer is its
/// size, negative if there is none; the bytes come from [`take_read`].
pub fn begin_read(path: &str) {
    // It begins like the question for the size, and goes on from there.
    unsafe { begin(Task::Size(path)) };
    #[allow(static_mut_refs)]
    unsafe {
        READ_IN = None;
        if let Some(run) = &mut RUNNING {
            run.more = Some(read_on);
        }
    }
}

/// The calls of [`begin_read`] once the size is known: back to the start, then the bytes.
fn read_on(fd: c_int, answer: c_int) -> Option<c_int> {
    #[allow(static_mut_refs)]
    let file = unsafe { &mut READ_IN };
    match file {
        None => {
            let size = answer as usize;
            let mut lines = Vec::new();
            lines.resize(size.div_ceil(64), Line([0; 64]));
            *file = Some(ReadIn {
                lines,
                size,
                asked: false,
            });
            send(|| unsafe { mc::mcSeek(fd, 0, 0) });
            None
        }
        Some(read) if !read.asked && answer >= 0 => {
            read.asked = true;
            let (into, size) = (read.lines.as_mut_ptr(), read.size as c_int);
            send(|| unsafe { mc::mcRead(fd, into.cast(), size) });
            None
        }
        // All of it, or it has not been read.
        Some(read) if read.asked && answer == read.size as c_int => Some(answer),
        Some(_) => {
            *file = None;
            Some(-1)
        }
    }
}

/// The bytes of the file that the last [`begin_read`] read. Empty if they have been taken.
pub fn take_read() -> Vec<u8> {
    match unsafe { (&raw mut READ_IN).replace(None) } {
        Some(read) => bytes(&read.lines, read.size).to_vec(),
        None => Vec::new(),
    }
}

/// When the program ends: lets the task under way end, so that a file being written is
/// whole. A card that has not answered for ten seconds is given up: the program ends.
fn finish_task() {
    use crate::time::{CYCLES_PER_SECOND, cycles};
    let started = cycles();
    while running() && cycles().wrapping_sub(started) < 10 * CYCLES_PER_SECOND {
        poll();
    }
    if let Some(before) = unsafe { BEFORE_EXIT } {
        before();
    }
}

/// [`Task::Info`]'s answer if the card's service is not there.
const NO_SERVICE: c_int = c_int::MIN;

fn send_info() -> c_int {
    let info = &raw mut INFO;
    unsafe {
        INFO = [0; 3];
        let info = info.cast::<c_int>();
        mc::mcGetInfo(0, 0, info, info.add(1), info.add(2))
    }
}

/// What the answer of a [`Task::Info`] says about the card.
pub fn state(answer: c_int) -> State {
    match answer {
        // 0: the card that was there before; -1: one put in since the last question.
        0 | -1 => State::Ready(unsafe { INFO[1] }.max(0) as u32 * CLUSTER),
        mc::MC_UNFORMATTED => State::Unformatted,
        NO_SERVICE => State::Unknown,
        _ => State::Missing,
    }
}

/// Asks how the card is, and waits for the answer.
pub fn info() -> State {
    if !connect() {
        return State::Unknown;
    }
    between(|| {
        send(send_info);
        state(wait())
    })
}

/// Deletes a file. One that is not there is an error.
pub fn remove(path: &str) -> Result<(), Error> {
    let name = name(path)?;
    if !connect() {
        return Err(Error(-1));
    }
    between(|| {
        send(|| unsafe { mc::mcDelete(0, 0, name.as_ptr() as *const c_char) });
        match wait() {
            code if code < 0 => Err(Error(code)),
            _ => Ok(()),
        }
    })
}

/// The unit in which the CPU's cache holds memory. What the I/O processor writes into
/// memory by itself must not share one with anything else.
#[derive(Clone, Copy)]
#[repr(align(64))]
#[allow(dead_code)] // read as plain bytes, by `bytes`
struct Line([u8; 64]);

/// The first `count` bytes of some lines.
fn bytes(lines: &[Line], count: usize) -> &[u8] {
    let count = count.min(lines.len() * 64);
    unsafe { core::slice::from_raw_parts(lines.as_ptr().cast(), count) }
}

/// Reads a whole file into memory. (For a small file that is three calls to the card's
/// service, where the C library's way takes five and is about three times as slow.)
pub fn read(path: &str) -> Result<Vec<u8>, Error> {
    let name = name(path)?;
    if !connect() {
        return Err(Error(-1));
    }
    between(|| {
        send(|| unsafe { mc::mcOpen(0, 0, name.as_ptr() as *const c_char, READ) });
        let fd = wait();
        if fd < 0 {
            return Err(Error(fd));
        }
        let mut data = Vec::new();
        // 1 KB is enough for most saves; a longer one goes on in larger pieces.
        let mut lines = alloc::vec![Line([0; 64]); 16];
        let result = loop {
            let size = lines.len() * 64;
            send(|| unsafe { mc::mcRead(fd, lines.as_mut_ptr().cast(), size as c_int) });
            let got = wait();
            if got < 0 {
                break Err(Error(got));
            }
            let got = (got as usize).min(size);
            data.extend_from_slice(bytes(&lines, got));
            if got < size {
                break Ok(());
            }
            if size < 8192 {
                lines.resize(128, Line([0; 64]));
            }
        };
        send(|| unsafe { mc::mcClose(fd) });
        wait();
        result.map(|()| data)
    })
}
