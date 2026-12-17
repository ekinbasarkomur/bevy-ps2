//! File access: write a file on the development machine over ps2link, read it back, compare.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

fn main() {
    println!("files");
    let mut t = Checks::new();
    let path = "host:files-test.tmp";

    // 10 000 bytes: more than one read chunk, and not a multiple of it.
    let data: Vec<u8> = (0..10_000u32).map(|i| (i * 7 + i / 256) as u8).collect();
    t.check("write host: file", fs::write(path, &data) == Ok(()));
    let back = fs::read(path);
    t.check("read it back", back.is_ok());
    t.check("contents identical", back.as_deref() == Ok(&data[..]));
    t.check(
        "empty file round trip",
        fs::write(path, &[]) == Ok(()) && fs::read(path).as_deref() == Ok(&[][..]),
    );
    t.check(
        "missing file is an error",
        fs::read("host:no-such-file.tmp").is_err(),
    );
    // The console's ROM only exists on a console; elsewhere the device must report an error.
    let rom = fs::read("rom0:ROMVER");
    if cfg!(target_arch = "mips64") {
        t.check(
            "console ROM is readable",
            rom.map(|v| v.len() >= 14).unwrap_or(false),
        );
    } else {
        t.check("a device this machine lacks is an error", rom.is_err());
    }
    t.finish();
}
