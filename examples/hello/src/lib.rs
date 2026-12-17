//! The smallest PS2 program: print a line and report success.
#![no_std]
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("hello from rust on the PS2");
    ps2_rt::test::finish(0);
}
