//! Packets: lists of GS register writes and image data, sent by DMA.
//!
//! Memory layout is a sequence of *quadwords* (16 bytes). A packet is one or more blocks,
//! each starting with a "GIF tag" that says what follows:
//! - **register writes** ("address + data" format): each quadword is `data` (low 8 bytes) and
//!   the register number (high 8 bytes);
//! - **image data**: raw pixels for a texture upload.
use crate::regs::{self, gp};
use alloc::vec::Vec;
#[cfg(target_arch = "mips64")]
use core::ffi::c_void;

/// Most quadwords one GIF tag can announce.
const TAG_LIMIT: usize = 0x7FFF;

/// A growable list of GS commands.
pub struct Packet {
    /// `u128` is one quadword and is 16-byte aligned, which DMA requires.
    q: Vec<u128>,
    /// Position of the register-write tag still being filled, if any.
    open: Option<usize>,
    /// Register writes since the last send.
    writes: usize,
    /// Position of the most recent tag of any kind.
    last_tag: usize,
}

impl Default for Packet {
    fn default() -> Self {
        Self::new()
    }
}

impl Packet {
    /// An empty packet.
    pub fn new() -> Self {
        Self {
            q: Vec::new(),
            open: None,
            writes: 0,
            last_tag: 0,
        }
    }

    /// Adds several register writes: what as many calls of [`Packet::reg`] would add, in
    /// a fraction of the time on a console. For the innermost loop of drawing.
    #[inline(always)]
    pub fn regs<const N: usize>(&mut self, writes: [(u8, u64); N]) -> &mut Self {
        match self.open {
            Some(tag) if self.q.len() - tag - 1 + N <= TAG_LIMIT => {
                self.q
                    .extend(writes.map(|(reg, value)| value as u128 | (reg as u128) << 64));
                self.q[tag] += N as u128;
                self.writes += N;
            }
            // The first writes, or a new tag on the way: one after the other.
            _ => {
                for (reg, value) in writes {
                    self.reg(reg, value);
                }
            }
        }
        self
    }

    /// Adds "write `value` to general register `reg`".
    pub fn reg(&mut self, reg: u8, value: u64) -> &mut Self {
        let tag = match self.open {
            Some(tag) if self.q.len() - tag - 1 < TAG_LIMIT => tag,
            _ => {
                // A register-write tag: FLG (bits 58-59) = 0 "packed", NREG (bits 60-63) = 1
                // register per loop, REGS (bits 64-67) = 0xE "address + data". NLOOP (bits
                // 0-14), the number of writes, is filled in as they are added.
                self.q.push(1 << 60 | 0xE << 64);
                self.last_tag = self.q.len() - 1;
                self.open = Some(self.q.len() - 1);
                self.q.len() - 1
            }
        };
        self.q.push(value as u128 | (reg as u128) << 64);
        self.q[tag] += 1;
        self.writes += 1;
        self
    }

    /// Like [`Packet::reg`] for a write that names a texture, which off-console may lie
    /// past a PS2's 4 MB of video memory: `far` is the part of its address that the
    /// register has no bits for (see `Texture::far`). It travels in the quadword's top 32
    /// bits, which a console ignores; there it is always 0 and this is `reg`.
    pub(crate) fn reg_far(&mut self, reg: u8, value: u64, far: u32) -> &mut Self {
        self.reg(reg, value);
        #[cfg(not(target_arch = "mips64"))]
        if far != 0 {
            *self.q.last_mut().unwrap() |= (far as u128) << 96;
        }
        #[cfg(target_arch = "mips64")]
        let _ = far;
        self
    }

    /// Adds raw 32-bit pixels for an upload that the preceding register writes have set up.
    /// The pixel count must be a multiple of 4 (one quadword holds four).
    pub fn image(&mut self, pixels: &[u32]) -> &mut Self {
        assert!(
            pixels.len() % 4 == 0,
            "image data must be a whole number of quadwords"
        );
        self.open = None;
        for chunk in pixels.chunks(TAG_LIMIT * 4) {
            // An image tag: FLG = 2, NLOOP = quadwords of data.
            self.q.push((chunk.len() / 4) as u128 | 2 << 58);
            self.last_tag = self.q.len() - 1;
            for px in chunk.as_chunks::<4>().0 {
                self.q.push(
                    px[0] as u128
                        | (px[1] as u128) << 32
                        | (px[2] as u128) << 64
                        | (px[3] as u128) << 96,
                );
            }
        }
        self
    }

    /// Adds raw 8-bit pixels (palette indices) for an upload; sixteen go in a quadword, and
    /// the last one is padded with zeros.
    pub fn image_bytes(&mut self, pixels: &[u8]) -> &mut Self {
        self.open = None;
        for chunk in pixels.chunks(TAG_LIMIT * 16) {
            self.q.push(chunk.len().div_ceil(16) as u128 | 2 << 58);
            self.last_tag = self.q.len() - 1;
            for px in chunk.chunks(16) {
                let mut bytes = [0u8; 16];
                bytes[..px.len()].copy_from_slice(px);
                self.q.push(u128::from_le_bytes(bytes));
            }
        }
        self
    }

    /// Number of register writes since the last send. A packet with none may still
    /// hold image data: see [`is_empty`](Self::is_empty).
    pub fn writes(&self) -> usize {
        self.writes
    }

    /// Size in quadwords (tags, writes and image data); 0 exactly when the packet
    /// [is empty](Self::is_empty). (It used to count register writes only, so a packet
    /// of nothing but image data had a length of 0 and was not empty. That count is
    /// [`writes`](Self::writes) now.)
    pub fn len(&self) -> usize {
        self.q.len()
    }

    /// True when the packet holds nothing to send: no register write and no image data.
    pub fn is_empty(&self) -> bool {
        self.q.is_empty()
    }

    /// Size in quadwords (tags, writes and image data): the same as [`len`](Self::len).
    pub fn quadwords(&self) -> usize {
        self.q.len()
    }

    /// Sends the packet to the GS and waits until the transfer has finished.
    pub fn send(&mut self) {
        if self.q.is_empty() {
            return;
        }
        // Mark the last tag "end of packet" (EOP, bit 15). Without it the GS's input port
        // stays mid-packet after the transfer, which blocks everything else that talks to the
        // GS (framebuffer readback hangs, for one).
        self.q[self.last_tag] |= 1 << 15;
        self.transfer();
        self.q.clear();
        self.open = None;
        self.writes = 0;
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
        // The DMA channel counts quadwords in 16 bits, so a large packet (a 512x512 32-bit
        // image is 65536 quadwords of pixels alone) goes in several transfers. The GS does
        // not mind where the cuts fall: it carries on mid-tag in the next transfer.
        const MOST: usize = 0x8000;
        let mut sent = 0;
        while sent < self.q.len() {
            let count = (self.q.len() - sent).min(MOST);
            wait_dma();
            regs::D2_MADR.write(unsafe { start.add(sent) } as u32);
            regs::D2_QWC.write(count as u32);
            regs::D2_CHCR.write(regs::CHCR_FROM_MEMORY | regs::CHCR_START);
            sent += count;
        }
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
        let finished = (0..PATIENCE).any(|_| regs::CSR.read() & regs::CSR_FINISH != 0);
        assert!(
            finished,
            "the graphics chip did not finish drawing (it is waiting for data that never came)"
        );
    }
}

/// Longest any wait for the graphics hardware lasts, in loop turns (seconds on a console).
/// Hardware that has not answered by then never will; failing loudly beats hanging.
const PATIENCE: u32 = 50_000_000;

/// Waits until DMA channel 2 is idle.
#[cfg(target_arch = "mips64")]
fn wait_dma() {
    let idle = (0..PATIENCE).any(|_| regs::D2_CHCR.read() & regs::CHCR_START == 0);
    assert!(
        idle,
        "the graphics chip stopped accepting data (DMA channel 2 is stuck)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packet_has_no_length_exactly_when_it_is_empty() {
        let mut packet = Packet::new();
        assert!(packet.is_empty());
        assert_eq!((packet.len(), packet.writes()), (0, 0));
        // Image data alone: nothing was written to a register, and it is not empty.
        // (`len` used to be 0 here.)
        packet.image(&[0; 8]);
        assert!(!packet.is_empty());
        assert_eq!(packet.writes(), 0);
        assert_eq!(packet.len(), 3); // a tag and two quadwords of pixels
        assert_eq!(packet.len(), packet.quadwords());
        // Register writes: a tag for the run, and one quadword each.
        let mut packet = Packet::new();
        packet.reg(0x3f, 0).reg(0x3f, 0);
        assert!(!packet.is_empty());
        assert_eq!((packet.len(), packet.writes()), (3, 2));
    }

    #[test]
    fn several_writes_at_once_are_the_same_packet_as_one_by_one() {
        let writes: [(u8, u64); 7] = core::array::from_fn(|i| (i as u8, i as u64 * 0x1_0001));
        // Past the longest tag, so that a new one is opened in the middle of some seven.
        let (mut together, mut apart) = (Packet::new(), Packet::new());
        for _ in 0..TAG_LIMIT / 7 + 3 {
            together.regs(writes);
            for (reg, value) in writes {
                apart.reg(reg, value);
            }
        }
        assert_eq!(together.writes(), apart.writes());
        assert!(together.q == apart.q);
        assert_eq!(together.q.len(), together.writes() + 2);
    }
}
