//! Pass/fail protocol for the test runners (`./x ps2|pc|web <example> --test`).
//!
//! A test program ends by printing one line `PS2TEST status=N` (0 = pass). The runner stops
//! at that line and uses N as its exit code. A panic reports 101. The protocol is the same
//! on the console, on a PC and on the web, so one test checks all three.

/// Prints the result line and ends the program.
pub fn finish(status: u32) -> ! {
    crate::println!("PS2TEST status={status}");
    crate::platform::exit(status)
}

/// Counts checks, so one program can run many and report once.
pub struct Checks {
    /// How many checks passed so far.
    pub passed: u32,
    /// How many checks failed so far.
    pub failed: u32,
}

impl Default for Checks {
    fn default() -> Self {
        Self::new()
    }
}

impl Checks {
    /// No checks yet.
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

    /// Prints the totals and the result line, then ends the program. Status = failed checks.
    pub fn finish(self) -> ! {
        crate::println!("{} passed, {} failed", self.passed, self.failed);
        finish(self.failed)
    }

    /// Like [`Checks::finish`], but returns so the program can keep running (e.g. an interactive demo).
    pub fn report(self) {
        crate::println!("{} passed, {} failed", self.passed, self.failed);
        crate::println!("PS2TEST status={}", self.failed);
    }
}
