//! Reading and writing whole files.
//!
//! Paths start with a device name: `host:name` is a file on the development machine (in the
//! folder ps2client was started from), `mc0:/DIR/name` the memory card, `mass:/name` a USB
//! stick, `cdrom0:\NAME;1` the disc. Uses PS2SDK's libc for now.
extern crate alloc;
use alloc::vec::Vec;
use core::ffi::{c_char, c_int};
use ps2_sys::libc;

/// A file operation failed. Holds the (negative) code the C library returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub i32);

/// Longest path accepted, in bytes.
pub const MAX_PATH: usize = 255;

fn open(path: &str, flags: c_int) -> Result<c_int, Error> {
    if path.len() > MAX_PATH || path.as_bytes().contains(&0) {
        return Err(Error(-1));
    }
    // C wants a NUL-terminated string.
    let mut buf = [0u8; MAX_PATH + 1];
    buf[..path.len()].copy_from_slice(path.as_bytes());
    let fd = unsafe { libc::open(buf.as_ptr() as *const c_char, flags, 0o644) };
    if fd < 0 { Err(Error(fd)) } else { Ok(fd) }
}

/// Reads a whole file into memory.
pub fn read(path: &str) -> Result<Vec<u8>, Error> {
    let fd = open(path, libc::O_RDONLY)?;
    let mut data = Vec::new();
    let mut chunk = [0u8; 4096];
    let result = loop {
        let n = unsafe { libc::read(fd, chunk.as_mut_ptr().cast(), chunk.len() as u32) };
        match n {
            0 => break Ok(data),
            n if n < 0 => break Err(Error(n)),
            n => data.extend_from_slice(&chunk[..n as usize]),
        }
    };
    unsafe { libc::close(fd) };
    result
}

/// Creates (or replaces) a file with the given contents.
pub fn write(path: &str, data: &[u8]) -> Result<(), Error> {
    let fd = open(path, libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC)?;
    let mut done = 0;
    let result = loop {
        if done == data.len() {
            break Ok(());
        }
        let n =
            unsafe { libc::write(fd, data[done..].as_ptr().cast(), (data.len() - done) as u32) };
        if n <= 0 {
            break Err(Error(n));
        }
        done += n as usize;
    };
    unsafe { libc::close(fd) };
    result
}
