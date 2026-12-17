//! A program that fails on purpose, to show what each kind of failure looks like.
//!
//! It sets up the screen the way a game does, draws a green rectangle, and then fails in
//! the way `assets/oops.txt` names:
//!
//! - `panic`: a Rust panic (an index past the end of an array). Status 101.
//! - `fault`: a read from an address that does not exist, the kind of mistake only
//!   `unsafe` code can make. Status 102 on a console.
//! - `stack`: a call chain that never ends, until the stack is used up. Status 101 on a
//!   console (it is reported as a panic).
//! - `memory`: asking for more memory than a PS2 has. Status 101.
//!
//! On a console each must put its message on the TV (and on the development machine, if
//! one is listening): a game started from a disc has no other way to say what went wrong.
#![no_std]
extern crate alloc;
use ps2_gs::{Packet, Rgb, Screen};
use ps2_rt::println;

ps2_rt::entry!(main);

/// Calls itself without end, using a little more stack each time.
#[allow(unconditional_recursion)]
#[inline(never)]
fn deeper(depth: u32) -> u32 {
    let filler = [depth; 64];
    // Checking as a game's frame loop would, once in a while.
    if depth % 16 == 0 {
        ps2_rt::platform::check_stack();
    }
    deeper(depth + 1) + core::hint::black_box(filler)[3]
}

fn main() {
    let how = ps2_rt::fs::asset("oops.txt").unwrap_or_default();
    let how = core::str::from_utf8(&how).unwrap_or("").trim();
    println!("oops: drawing, then failing on purpose: {how}");
    let screen = Screen::init();
    let mut packet = Packet::new();
    screen.clear(&mut packet, Rgb(0, 40, 0));
    screen.rect(&mut packet, 220, 180, 420, 300, Rgb(40, 200, 80));
    packet.send_and_finish();
    match how {
        "fault" => {
            let nowhere = core::hint::black_box(0x4000_0000usize) as *const u32;
            println!("read {}", unsafe { nowhere.read_volatile() });
        }
        "stack" => println!("depth {}", deeper(0)),
        "memory" => {
            let huge: alloc::vec::Vec<u8> = alloc::vec![1; 40 * 1024 * 1024];
            println!("got {} bytes", core::hint::black_box(huge).len());
        }
        _ => {
            let frames: [u32; 3] = [1, 2, 3];
            let wanted = frames.len() + core::hint::black_box(frames[0]) as usize; // one past the end
            println!("frame {}", frames[wanted]);
        }
    }
}
