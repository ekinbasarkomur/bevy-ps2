//! A program that hangs on purpose: after reporting, it loops forever without ever sleeping.
//!
//! It exists to prove that a stuck program cannot lock up the console: `./x ps2 spin --test`
//! followed by any other console test must work, because the runtime runs programs at a
//! lower priority than ps2link (see `ps2_rt::platform`). On PC and web it just ends.
#![no_std]
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("spin: reporting, then looping forever");
    println!("PS2TEST status=0");
    #[cfg(target_arch = "mips64")]
    loop {
        core::hint::spin_loop();
    }
}
