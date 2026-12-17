//! Packets: lists of GS register writes, sent by DMA.
//!
//! Memory layout is a sequence of *quadwords* (16 bytes). The first is a "GIF tag" that
//! says how many register writes follow and in what format. We use the simplest format,
//! "address + data": each following quadword is `data` (low 8 bytes) and the register
//! number (high 8 bytes).
use crate::regs::{self, gp};
use alloc::vec::Vec;
#[cfg(target_arch = "mips64")]
use core::ffi::c_void;

/// A growable list of GS register writes.
pub struct Packet {
    /// `u128` is one quadword and is 16-byte aligned, which DMA requires.
    q: Vec<u128>,
}

impl Packet {
    pub fn new() -> Self {
        // Slot 0 is reserved for the GIF tag, filled in by `send`.
        Self { q: alloc::vec![0] }
    }

    /// Adds "write `value` to general register `reg`".
    pub fn reg(&mut self, reg: u8, value: u64) -> &mut Self {
        self.q.push(value as u128 | (reg as u128) << 64);
        self
    }

    /// Number of register writes so far.
    pub fn len(&self) -> usize {
        self.q.len() - 1
    }

    /// The raw quadwords (tag + writes), e.g. for comparing packets in tests.
    pub fn quadwords(&mut self) -> &[u128] {
        self.write_tag();
        &self.q
    }

    fn write_tag(&mut self) {
        // GIF tag: NLOOP (bits 0-14) = number of writes, EOP (bit 15) = last tag in the packet,
        // FLG (bits 58-59) = 0 "packed", NREG (bits 60-63) = 1 register per loop,
        // REGS (bits 64-67) = 0xE "address + data".
        let nloop = self.len() as u128;
        assert!(nloop < 0x8000, "packet too long for one GIF tag");
        self.q[0] = nloop | 1 << 15 | 1 << 60 | 0xE << 64;
    }

    /// Sends the packet to the GS and waits until the transfer has finished.
    pub fn send(&mut self) {
        if self.len() == 0 {
            return;
        }
        self.write_tag();
        self.transfer();
        self.q.truncate(1);
    }

    /// PS2: hand the packet to the GS by DMA and wait until the transfer has finished.
    #[cfg(target_arch = "mips64")]
    fn transfer(&mut self) {
        let start = self.q.as_mut_ptr();
        unsafe {
            // DMA reads RAM directly, so data still sitting in the CPU cache must be written out first.
            ps2_sys::kernel::SyncDCache(
                start as *mut c_void,
                start.add(self.q.len()) as *mut c_void,
            );
        }
        wait_dma();
        regs::D2_MADR.write(start as u32);
        regs::D2_QWC.write(self.q.len() as u32);
        regs::D2_CHCR.write(regs::CHCR_FROM_MEMORY | regs::CHCR_START);
        wait_dma();
    }

    /// PC and web: the software GS runs the same quadwords.
    #[cfg(not(target_arch = "mips64"))]
    fn transfer(&mut self) {
        crate::host::gs().run_packet(&self.q);
    }

    /// Sends the packet followed by a FINISH marker, and waits until the GS has drawn everything.
    pub fn send_and_finish(&mut self) {
        regs::CSR.write(regs::CSR_FINISH); // clear the flag
        self.reg(gp::FINISH, 0);
        self.send();
        while regs::CSR.read() & regs::CSR_FINISH == 0 {
            core::hint::spin_loop();
        }
    }
}

/// Waits until DMA channel 2 is idle.
#[cfg(target_arch = "mips64")]
fn wait_dma() {
    while regs::D2_CHCR.read() & regs::CHCR_START != 0 {
        core::hint::spin_loop();
    }
}
