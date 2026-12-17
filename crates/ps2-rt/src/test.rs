//! Pass/fail protocol for `~/ps2/bin/ps2-test`.
//!
//! A test program ends by printing one line `PS2TEST status=N` (0 = pass). The runner
//! on the Pi stops at that line and uses N as its exit code. A panic reports 101.

/// Prints the result line and parks the program.
pub fn finish(status: u32) -> ! {
    crate::println!("PS2TEST status={status}");
    crate::sleep_forever()
}

/// Counts checks, so one program can run many and report once.
pub struct Checks {
    pub passed: u32,
    pub failed: u32,
}

impl Checks {
    pub const fn new() -> Self {
        Self {
            passed: 0,
            failed: 0,
        }
    }

    /// Records one check and prints its name with ok/FAIL.
    pub fn check(&mut self, name: &str, ok: bool) {
        if ok {
            self.passed += 1;
            crate::println!("  ok    {name}");
        } else {
            self.failed += 1;
            crate::println!("  FAIL  {name}");
        }
    }

    /// Prints the totals and the result line. Status = number of failed checks.
    pub fn finish(self) -> ! {
        self.report();
        crate::sleep_forever()
    }

    /// Like [`Checks::finish`], but returns so the program can keep running (e.g. an interactive demo).
    pub fn report(self) {
        crate::println!("{} passed, {} failed", self.passed, self.failed);
        crate::println!("PS2TEST status={}", self.failed);
    }
}
