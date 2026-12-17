//! Time source for Bevy.
//!
//! Bevy asks "how long since start?" through a function we register. We answer from the CPU's
//! cycle counter. That counter is 32 bits and wraps every ~14.5 s, so each call adds the
//! cycles since the previous call to a 64-bit total. Bevy calls at least once per frame,
//! far more often than the wrap period.
use bevy_platform::time::Instant;
use core::time::Duration;
use ps2_rt::time::{CYCLES_PER_SECOND, cycles};

/// (cycle counter at the last call, total cycles so far). Only touched from the main thread.
static mut CLOCK: (u32, u64) = (0, 0);

fn elapsed() -> Duration {
    let total = unsafe {
        let now = cycles();
        CLOCK.1 += now.wrapping_sub(CLOCK.0) as u64;
        CLOCK.0 = now;
        CLOCK.1
    };
    let per_second = CYCLES_PER_SECOND as u64;
    let nanos = (total % per_second) * 1_000_000_000 / per_second;
    Duration::new(total / per_second, nanos as u32)
}

pub fn install() {
    unsafe {
        CLOCK = (cycles(), 0);
        Instant::set_elapsed(elapsed);
    }
}
