//! A program that fails on purpose, to show what a failure looks like.
//!
//! It sets up the screen the way a game does, draws a green rectangle, and then panics.
//! On a console the panic's message must appear on the TV (and on the development
//! machine, if one is listening): a game started from a disc has no other way to say what
//! went wrong. The test's exit status is 101, the status of every panic.
#![no_std]
use ps2_gs::{Packet, Rgb, Screen};
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("oops: drawing, then panicking on purpose");
    let screen = Screen::init();
    let mut packet = Packet::new();
    screen.clear(&mut packet, Rgb(0, 40, 0));
    screen.rect(&mut packet, 220, 180, 420, 300, Rgb(40, 200, 80));
    packet.send_and_finish();
    let frames: [u32; 3] = [1, 2, 3];
    let wanted = frames.len() + frames[0] as usize; // 4: one past the end
    println!("frame {}", frames[wanted]);
}
