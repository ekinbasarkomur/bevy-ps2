//! Reading and writing whole files.
//!
//! Paths start with a device name: `host:name` is a file on the development machine (in the
//! folder ps2client was started from), `mc0:/DIR/name` the memory card, `mass:/name` a USB
//! stick, `cdrom0:\\NAME;1` the disc, `rom0:NAME` the console's ROM.
//!
//! On a PC, `host:name` is `name` in the current folder; other devices report an error, as
//! they would on a console without that device. On the web, `host:` files are the ones the
//! page handed over before the game started (see `web/ps2.js`); they can be read, not written.
extern crate alloc;
use alloc::vec::Vec;

/// A file operation failed. Holds the (negative) code the C library returned, or -1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub i32);

/// Longest path accepted, in bytes.
pub const MAX_PATH: usize = 255;

pub use imp::{File, make_dir, read, write};

/// Opens one of the game's own files by name for reading piece by piece (music, mostly);
/// see [`asset`] for where it is looked for.
pub fn open_asset(name: &str) -> Result<File, Error> {
    File::open(&asset_path(name))
}

/// The full path of one of the game's own files, on the device the game was started from.
fn asset_path(name: &str) -> alloc::string::String {
    use crate::platform::Home;
    use alloc::format;
    match crate::platform::home() {
        Home::Host => format!("host:{name}"),
        Home::Disc => format!("cdrom0:\\{};1", disc_name(name)),
        Home::Usb => format!("mass:{name}"),
    }
}

/// The name an asset has on a disc: eight hex digits of a checksum of its path (FNV-1a,
/// 32 bits, over the lower-case path), a dot, and up to three characters of its
/// extension. `tools/make-iso.sh` names the files the same way.
pub fn disc_name(path: &str) -> alloc::string::String {
    let mut value: u32 = 0x811C_9DC5;
    for byte in path.bytes() {
        value = (value ^ byte.to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193);
    }
    let file = path.rsplit('/').next().unwrap_or(path);
    let extension: alloc::string::String = match file.rfind('.') {
        Some(dot) => file[dot + 1..]
            .chars()
            .take(3)
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .collect(),
        None => alloc::string::String::new(),
    };
    if extension.is_empty() {
        alloc::format!("{value:08X}")
    } else {
        alloc::format!("{value:08X}.{extension}")
    }
}

/// Reads one of the game's own files by name, from wherever the game was started:
/// next to the program during development (`host:`), the disc, or a USB stick. Only that
/// one place is tried: asking a device that is not there can stall a console for seconds.
///
/// `name` is the file's path inside the game's `assets/` folder, with `/` between parts
/// (`levels/LVL_Island.scn`). On a disc, whose names are short and flat, the file is
/// stored under a name worked out from that path (see [`disc_name`]); the disc image
/// builder does the same, so the game never needs to know.
pub fn asset(name: &str) -> Result<Vec<u8>, Error> {
    read(&asset_path(name))
}

#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
mod imp {
    use super::*;

    fn local(path: &str) -> Result<&str, Error> {
        if path.len() > MAX_PATH {
            return Err(Error(-1));
        }
        path.strip_prefix("host:")
            .map(|p| p.trim_start_matches('/'))
            .ok_or(Error(-1))
    }

    /// Reads a whole file into memory.
    pub fn read(path: &str) -> Result<Vec<u8>, Error> {
        std::fs::read(local(path)?).map_err(|_| Error(-1))
    }

    /// Creates (or replaces) a file with the given contents.
    pub fn write(path: &str, data: &[u8]) -> Result<(), Error> {
        std::fs::write(local(path)?, data).map_err(|_| Error(-1))
    }

    /// Creates a folder; one that already exists is not an error.
    pub fn make_dir(path: &str) -> Result<(), Error> {
        std::fs::create_dir_all(local(path)?).map_err(|_| Error(-1))
    }

    /// A file open for reading piece by piece.
    pub struct File(std::fs::File);

    impl File {
        pub fn open(path: &str) -> Result<File, Error> {
            std::fs::File::open(local(path)?)
                .map(File)
                .map_err(|_| Error(-1))
        }

        /// Reads up to `buffer.len()` bytes from where the last read ended; returns how
        /// many arrived (fewer at the end of the file, 0 after it).
        pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
            use std::io::Read;
            let mut done = 0;
            while done < buffer.len() {
                match self.0.read(&mut buffer[done..]) {
                    Ok(0) => break,
                    Ok(n) => done += n,
                    Err(_) => return Err(Error(-1)),
                }
            }
            Ok(done)
        }

        /// Continues reading at `position` bytes from the start of the file.
        pub fn seek(&mut self, position: u32) -> Result<(), Error> {
            use std::io::Seek;
            self.0
                .seek(std::io::SeekFrom::Start(position as u64))
                .map(|_| ())
                .map_err(|_| Error(-1))
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;

    use std::string::String;

    /// Files the page preloaded: (name, contents). They live outside the game's heap, like
    /// files on a disc do on a console: the heap limit is for what the game itself allocates.
    static mut FILES: Vec<(String, &'static [u8])> = Vec::new();

    /// The page reserves `len` bytes to copy a file into. Not counted against the heap limit.
    #[unsafe(no_mangle)]
    pub extern "C" fn ps2_file_buffer(len: usize) -> *mut u8 {
        let layout = core::alloc::Layout::from_size_align(len.max(1), 16).unwrap();
        unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, layout) }
    }

    /// The page registers a file: `name` is what follows `host:`.
    ///
    /// # Safety
    /// Both pointers must come from [`ps2_file_buffer`] and hold the given number of bytes.
    #[unsafe(no_mangle)]
    #[allow(static_mut_refs)]
    pub unsafe extern "C" fn ps2_file_add(
        name: *const u8,
        name_len: usize,
        data: *const u8,
        data_len: usize,
    ) {
        unsafe {
            let name =
                String::from_utf8_lossy(core::slice::from_raw_parts(name, name_len)).into_owned();
            FILES.push((name, core::slice::from_raw_parts(data, data_len)));
        }
    }

    // The page keeps what the game writes (saves) in the browser's storage.
    #[link(wasm_import_module = "ps2")]
    unsafe extern "C" {
        /// Stores `data` under `name`. 0 on success.
        fn ps2_store(name: *const u8, name_len: usize, data: *const u8, data_len: usize) -> i32;
        /// Size in bytes of what is stored under `name`, or -1 if there is nothing.
        fn ps2_stored_size(name: *const u8, name_len: usize) -> i32;
        /// Copies what is stored under `name` to `into` (as many bytes as its size).
        fn ps2_stored_read(name: *const u8, name_len: usize, into: *mut u8);
    }

    fn local(path: &str) -> Result<&str, Error> {
        path.strip_prefix("host:")
            .map(|p| p.trim_start_matches('/'))
            .ok_or(Error(-1))
    }

    /// Reads a file: one the page preloaded, or one the game wrote earlier.
    #[allow(static_mut_refs)]
    pub fn read(path: &str) -> Result<Vec<u8>, Error> {
        let name = local(path)?;
        let files = unsafe { &FILES };
        if let Some((_, data)) = files.iter().find(|(n, _)| n == name) {
            return Ok(data.to_vec());
        }
        let size = unsafe { ps2_stored_size(name.as_ptr(), name.len()) };
        if size < 0 {
            return Err(Error(-1));
        }
        let mut data = alloc::vec![0u8; size as usize];
        unsafe { ps2_stored_read(name.as_ptr(), name.len(), data.as_mut_ptr()) };
        Ok(data)
    }

    /// Writes a file into the browser's storage for this page, where it stays between
    /// visits. Storage is small (a few megabytes for the whole site): it is for saves.
    pub fn write(path: &str, data: &[u8]) -> Result<(), Error> {
        let name = local(path)?;
        match unsafe { ps2_store(name.as_ptr(), name.len(), data.as_ptr(), data.len()) } {
            0 => Ok(()),
            code => Err(Error(code)),
        }
    }

    /// The browser's storage has no folders: names simply contain "/".
    pub fn make_dir(path: &str) -> Result<(), Error> {
        local(path).map(|_| ())
    }

    /// A file open for reading piece by piece: here, a place in a preloaded file.
    pub struct File {
        data: &'static [u8],
        at: usize,
    }

    impl File {
        #[allow(static_mut_refs)]
        pub fn open(path: &str) -> Result<File, Error> {
            let name = path
                .strip_prefix("host:")
                .map(|p| p.trim_start_matches('/'))
                .ok_or(Error(-1))?;
            let files = unsafe { &FILES };
            files
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, data)| File { data, at: 0 })
                .ok_or(Error(-1))
        }

        /// Reads up to `buffer.len()` bytes from where the last read ended; returns how
        /// many arrived (fewer at the end of the file, 0 after it).
        pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
            let count = buffer.len().min(self.data.len() - self.at);
            buffer[..count].copy_from_slice(&self.data[self.at..self.at + count]);
            self.at += count;
            Ok(count)
        }

        /// Continues reading at `position` bytes from the start of the file.
        pub fn seek(&mut self, position: u32) -> Result<(), Error> {
            self.at = (position as usize).min(self.data.len());
            Ok(())
        }
    }
}

#[cfg(target_arch = "mips64")]
mod imp {
    use super::*;
    use core::ffi::{c_char, c_int};
    use ps2_sys::libc;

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

    /// A file open for reading piece by piece. Closed when dropped.
    pub struct File(c_int);

    impl File {
        pub fn open(path: &str) -> Result<File, Error> {
            open(path, libc::O_RDONLY).map(File)
        }

        /// Reads up to `buffer.len()` bytes from where the last read ended; returns how
        /// many arrived (fewer at the end of the file, 0 after it). Each call is a round
        /// trip to the device: ask for a good piece at a time.
        pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
            let mut done = 0;
            while done < buffer.len() {
                let n = unsafe {
                    libc::read(
                        self.0,
                        buffer[done..].as_mut_ptr().cast(),
                        (buffer.len() - done) as u32,
                    )
                };
                match n {
                    0 => break,
                    n if n < 0 => return Err(Error(n)),
                    n => done += n as usize,
                }
            }
            Ok(done)
        }

        /// Continues reading at `position` bytes from the start of the file.
        pub fn seek(&mut self, position: u32) -> Result<(), Error> {
            let at = unsafe { libc::lseek(self.0, position as c_int, 0) };
            if at < 0 { Err(Error(at)) } else { Ok(()) }
        }
    }

    impl Drop for File {
        fn drop(&mut self) {
            unsafe { libc::close(self.0) };
        }
    }

    /// Creates a folder; one that already exists is not an error.
    pub fn make_dir(path: &str) -> Result<(), Error> {
        if path.len() > MAX_PATH || path.as_bytes().contains(&0) {
            return Err(Error(-1));
        }
        let mut buf = [0u8; MAX_PATH + 1];
        buf[..path.len()].copy_from_slice(path.as_bytes());
        // The C library reports "already there" like any other failure: tell them apart
        // by trying to create a file inside... which costs a write; instead accept any
        // failure here and let the first file written into the folder be the judge.
        unsafe { libc::mkdir(buf.as_ptr() as *const c_char, 0o777) };
        Ok(())
    }

    /// Reads a whole file into memory.
    pub fn read(path: &str) -> Result<Vec<u8>, Error> {
        let fd = open(path, libc::O_RDONLY)?;
        // Ask for the size first, so memory is taken once and exactly (growing a buffer
        // piece by piece would need up to three times the file's size for a moment), and
        // the file arrives in as few round trips to the device as possible.
        let size = unsafe {
            let size = libc::lseek(fd, 0, 2);
            libc::lseek(fd, 0, 0);
            size
        };
        if size < 0 {
            unsafe { libc::close(fd) };
            return Err(Error(size));
        }
        let mut data = alloc::vec![0u8; size as usize];
        let mut done = 0;
        let result = loop {
            if done == data.len() {
                break Ok(());
            }
            let n = unsafe {
                libc::read(
                    fd,
                    data[done..].as_mut_ptr().cast(),
                    (data.len() - done) as u32,
                )
            };
            match n {
                0 => break Ok(()), // shorter than announced: keep what there is
                n if n < 0 => break Err(Error(n)),
                n => done += n as usize,
            }
        };
        unsafe { libc::close(fd) };
        data.truncate(done);
        result.map(|()| data)
    }

    /// Creates (or replaces) a file with the given contents.
    pub fn write(path: &str, data: &[u8]) -> Result<(), Error> {
        let fd = open(path, libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC)?;
        let mut done = 0;
        let result = loop {
            if done == data.len() {
                break Ok(());
            }
            let n = unsafe {
                libc::write(fd, data[done..].as_ptr().cast(), (data.len() - done) as u32)
            };
            if n <= 0 {
                break Err(Error(n));
            }
            done += n as usize;
        };
        unsafe { libc::close(fd) };
        result
    }
}
