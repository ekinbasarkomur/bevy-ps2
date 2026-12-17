//! Diagnostic: lists the threads alive on the console and their priorities.
//!
//! ps2link keeps threads running next to the program so the console can be reset over the
//! network. This shows which priorities they use, which decides the priority a program must
//! run at so that it can never starve them.
#![no_std]
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("threads");
    #[cfg(target_arch = "mips64")]
    unsafe {
        use ps2_sys::kernel::{GetThreadId, ReferThreadStatus, ThreadStatus};
        let me = GetThreadId();
        for id in 0..256 {
            let mut status: ThreadStatus = core::mem::zeroed();
            if ReferThreadStatus(id, &mut status) >= 0 && status.status != 0 {
                println!(
                    "thread {id:2}{} status {:#04x} priority {:3} (initial {:3}) entry {:p} stack {} KB",
                    if id == me { " (this program)" } else { "" },
                    status.status,
                    status.current_priority,
                    status.initial_priority,
                    status.func,
                    status.stack_size / 1024
                );
            }
        }
    }
    ps2_rt::test::finish(0);
}
