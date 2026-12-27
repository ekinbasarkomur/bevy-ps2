//! The memory card in slot 1, through PS2SDK's `libmc` (console only).
//!
//! The C library's file calls reach the card too, and [`crate::fs`] uses them for
//! reading, writing and listing. This is for what they cannot do: say how the card is,
//! and delete a file with a true answer (with the driver in the console's ROM the C
//! library reports success for a file that is not there).
//!
//! Paths are the ones of [`crate::fs`]: `mc0:/FOLDER/name`.
use crate::fs::{Error, MAX_PATH};
use core::ffi::{c_char, c_int};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use ps2_sys::mc;

/// A memory card hands out room in pieces of this many bytes.
const CLUSTER: u32 = 1024;

/// What [`info`] says about the card.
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

/// Waits for the call that was just sent (`sent` is what sending it returned) and gives
/// its result: negative for an error.
fn answer(sent: c_int) -> c_int {
    let mut result = 0;
    if sent != 0 || unsafe { mc::mcSync(0, core::ptr::null_mut(), &mut result) } < 0 {
        return -1;
    }
    result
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

/// Asks how the card is.
pub fn info() -> State {
    if !connect() {
        return State::Unknown;
    }
    let (mut kind, mut free, mut format) = (0, 0, 0);
    let sent = unsafe { mc::mcGetInfo(0, 0, &mut kind, &mut free, &mut format) };
    if sent != 0 {
        return State::Unknown;
    }
    match answer(sent) {
        // 0: the card that was there before; -1: one put in since the last question.
        0 | -1 => State::Ready(free.max(0) as u32 * CLUSTER),
        mc::MC_UNFORMATTED => State::Unformatted,
        _ => State::Missing,
    }
}

/// Deletes a file. One that is not there is an error.
pub fn remove(path: &str) -> Result<(), Error> {
    let name = name(path)?;
    if !connect() {
        return Err(Error(-1));
    }
    match answer(unsafe { mc::mcDelete(0, 0, name.as_ptr() as *const c_char) }) {
        code if code < 0 => Err(Error(code)),
        _ => Ok(()),
    }
}
