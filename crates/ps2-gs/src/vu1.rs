//! Vertex work on the PS2's second vector unit (VU1).
//!
//! The main CPU is slow at float maths; VU1 is a small processor built for exactly this.
//! We hand it a [`Batch`]: one matrix and a list of flat-coloured triangles in model space.
//! Its program (`vu/transform.vsm`) multiplies every corner by the matrix, does the
//! perspective divide, converts to the graphics chip's fixed-point format, and sends the
//! finished triangles straight to the chip, without the CPU touching them again.
//!
//! Only triangles that are completely inside the view go this way: cutting triangles at
//! the screen's edge is still done on the CPU.
//!
//! On PC and web, [`reference`] performs the same steps in the same order and the software
//! GS draws the result. The numbers can differ from the console's in the last bit, as with
//! all float maths (see docs/PLATFORMS.md).
//!
//! # How data reaches VU1 (console)
//! Through VIF1, a port with its own tiny command language: "unpack these quadwords into VU1
//! memory at address N", "run the program at address 0", "wait until it has finished". The
//! commands and data travel by DMA channel 1.
use crate::{Rgb, Screen};
use alloc::vec::Vec;

/// Most triangles in one batch: VU1 has 16 KB of memory for input and output together.
pub const MAX_TRIANGLES: usize = 120;

/// Address (in quadwords) where triangle data starts in VU1 memory.
const INPUT: usize = 8;
/// Address (in quadwords) where the program writes its output.
pub const OUTPUT: usize = 512;

/// A matrix and triangles for VU1, laid out exactly as its memory will be.
pub struct Batch {
    /// One quadword per entry: four 32-bit values, x in the lowest bits.
    data: Vec<u128>,
    triangles: usize,
}

fn floats(v: [f32; 4]) -> u128 {
    ints(v.map(f32::to_bits))
}

fn ints(v: [u32; 4]) -> u128 {
    v[0] as u128 | (v[1] as u128) << 32 | (v[2] as u128) << 64 | (v[3] as u128) << 96
}

impl Batch {
    /// Starts a batch. `matrix` takes model space to clip space, as four columns.
    pub fn new(screen: &Screen, matrix: [[f32; 4]; 4]) -> Batch {
        let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
        // Depth 65535 at the near plane, 0 at the far plane; in 1/16ths like x and y.
        let depth = 65535.0 / 16.0;
        // The GS's coordinate system puts the screen centre at 2048. The extra 1/32 rounds
        // to the nearest 1/16 pixel when the program truncates.
        let centre = 2048.0 + 1.0 / 32.0;
        let mut data = Vec::with_capacity(INPUT + MAX_TRIANGLES * 4);
        data.extend(matrix.map(floats));
        data.push(floats([half_w, -half_h, -depth, 0.0])); // scale
        data.push(floats([centre, centre, depth, 0.0])); // offset
        data.push(0); // the GIF tag, filled in when the triangle count is known
        data.push(0); // the triangle count
        Batch { data, triangles: 0 }
    }

    /// Adds a triangle: its colour and three corners in model space.
    pub fn triangle(&mut self, color: Rgb, corners: [[f32; 3]; 3]) {
        assert!(self.triangles < MAX_TRIANGLES, "batch is full");
        // The GS's "packed" colour: one channel per 32-bit slot; alpha 0x80 is opaque.
        self.data
            .push(ints([color.0 as u32, color.1 as u32, color.2 as u32, 0x80]));
        for [x, y, z] in corners {
            self.data.push(floats([x, y, z, 1.0]));
        }
        self.triangles += 1;
    }

    pub fn len(&self) -> usize {
        self.triangles
    }

    pub fn is_empty(&self) -> bool {
        self.triangles == 0
    }

    pub fn is_full(&self) -> bool {
        self.triangles == MAX_TRIANGLES
    }

    /// The batch as VU1's memory will hold it (after [`Batch::finish`]).
    pub fn memory(&self) -> &[u128] {
        &self.data
    }

    /// Fills in the two entries that depend on the triangle count. [`Vu1::draw`] calls it.
    pub fn finish(&mut self) {
        // GIF tag for the output: `triangles` loops, end of packet, set PRIM to "triangle",
        // packed format, four registers per loop: RGBAQ (1), then XYZ2 (5) three times.
        let n = self.triangles as u128;
        self.data[6] = n
            | 1 << 15
            | 1 << 46
            | (crate::regs::PRIM_TRIANGLE as u128) << 47
            | 4 << 60
            | 0x5551 << 64;
        self.data[7] = n;
    }
}

/// What the VU1 program computes, step for step: for PC and web, and as documentation.
/// Takes VU1's input memory and returns the GIF packet the program would send.
pub fn reference(memory: &[u128]) -> Vec<u128> {
    let vector = |q: u128| [0, 32, 64, 96].map(|shift| f32::from_bits((q >> shift) as u32));
    let columns = [
        vector(memory[0]),
        vector(memory[1]),
        vector(memory[2]),
        vector(memory[3]),
    ];
    let (scale, offset) = (vector(memory[4]), vector(memory[5]));
    let count = memory[7] as u32 as usize;
    let mut out = Vec::with_capacity(1 + count * 4);
    out.push(memory[6]);
    for triangle in memory[INPUT..INPUT + count * 4].chunks(4) {
        out.push(triangle[0]); // the colour is copied as it is
        for &corner in &triangle[1..] {
            let v = vector(corner);
            // clip = column0 * x + column1 * y + column2 * z + column3 * w, accumulated in that order.
            let mut clip = [0.0f32; 4];
            for i in 0..4 {
                let mut acc = columns[0][i] * v[0];
                acc += columns[1][i] * v[1];
                acc += columns[2][i] * v[2];
                clip[i] = acc + columns[3][i] * v[3];
            }
            let q = 1.0 / clip[3];
            // screen = offset + (clip * q) * scale, then to 1/16ths, cutting off the fraction.
            let fixed = |i: usize| ((offset[i] + (clip[i] * q) * scale[i]) * 16.0) as i32 as u32;
            out.push(ints([fixed(0), fixed(1), fixed(2), 0]));
        }
    }
    out
}

/// PC and web: "VU1" is the reference above, and its output goes to the software GS.
#[cfg(not(target_arch = "mips64"))]
mod imp {
    use super::Batch;

    pub struct Vu1;

    impl Vu1 {
        pub fn new() -> Option<Vu1> {
            Some(Vu1)
        }

        pub fn draw(&mut self, batch: &mut Batch) -> bool {
            if !batch.is_empty() {
                batch.finish();
                crate::host::gs().run_packet(&super::reference(&batch.data));
            }
            true
        }

        pub fn wait(&mut self) -> bool {
            true
        }

        /// Sends what [`Vu1::draw`] queued (nothing to do here: it is drawn at once).
        pub fn flush(&mut self) -> bool {
            true
        }

        /// For diagnostics (always idle here).
        pub fn status(&self) -> (u32, u32) {
            (0, 0)
        }
    }
}

/// The console: the real VU1.
#[cfg(target_arch = "mips64")]
mod imp {
    use super::Batch;
    use crate::regs::Reg;
    use alloc::vec::Vec;
    use core::ffi::c_void;

    /// The assembled program: one 64-bit instruction per 8 bytes.
    static PROGRAM: &[u8] = include_bytes!("../vu/transform.bin");

    // DMA channel 1 (memory → VIF1): the same three registers as the GIF's channel 2.
    const D1_CHCR: Reg<u32> = Reg::at(0x1000_9000);
    const D1_MADR: Reg<u32> = Reg::at(0x1000_9010);
    const D1_QWC: Reg<u32> = Reg::at(0x1000_9020);
    /// VIF1 status: bits 0-1 what it is doing (0 = idle), bit 2 = VU1 is running.
    const VIF1_STAT: Reg<u32> = Reg::at(0x1000_3C00);
    /// GIF status: bits 10-11 which path is sending to the GS (0 = none), bit 9 = output in progress.
    const GIF_STAT: Reg<u32> = Reg::at(0x1000_3020);

    // VIF commands ("VIFcodes"): the command number is in the top byte.
    const NOP: u32 = 0;
    /// How unpacked data is spread over memory: write 1 quadword, skip 0.
    const STCYCL: u32 = 0x0100_0101;
    /// Wait until the program has finished and its output has gone to the GS.
    const FLUSH: u32 = 0x1100_0000;
    /// Run the program at address 0.
    const MSCAL: u32 = 0x1400_0000;
    /// Load a program: `num` instructions (bits 16-23) at address 0.
    const MPG: u32 = 0x4A00_0000;
    /// Copy `num` quadwords (bits 16-23) of four 32-bit values each to an address (bits 0-9).
    const UNPACK_V4_32: u32 = 0x6C00_0000;

    /// Longest we wait for VU1 before giving up on it, in loop turns (roughly a quarter second).
    const PATIENCE: u32 = 4_000_000;

    pub struct Vu1 {
        /// The VIF packet being sent; kept to reuse its memory.
        packet: Vec<u128>,
        /// VIF commands and data queued by `draw`, sent together by `flush`. Whole quadwords:
        /// commands are padded so that data always starts on a quadword and can be copied as is.
        queued: Vec<u128>,
    }

    /// Waits until `idle` says so. False if it never does: VU1 is stuck.
    fn wait_until(idle: impl Fn() -> bool) -> bool {
        (0..PATIENCE).any(|_| idle())
    }

    impl Vu1 {
        /// Resets VIF1 and VU1 and loads the program. `None` if VU1 does not respond.
        pub fn new() -> Option<Vu1> {
            // The kernel's reset call also switches off interrupt sources that were on (found
            // on a console: the vertical-blank interrupt, after which waiting for the next
            // frame never returned). Note what is enabled, reset, and enable it again.
            const INTC_MASK: Reg<u32> = Reg::at(0x1000_F010);
            let enabled = INTC_MASK.read();
            unsafe {
                ps2_sys::kernel::ResetEE(ps2_sys::kernel::INIT_VU1 | ps2_sys::kernel::INIT_VIF1);
                for source in 0..15 {
                    if enabled >> source & 1 == 1 && INTC_MASK.read() >> source & 1 == 0 {
                        ps2_sys::kernel::EnableIntc(source);
                    }
                }
            }
            let mut vu1 = Vu1 {
                packet: Vec::new(),
                queued: Vec::new(),
            };
            // MPG's data must start on an 8-byte boundary: a NOP in front puts it there.
            let mut words = alloc::vec![NOP, MPG | ((PROGRAM.len() / 8) as u32) << 16];
            words.extend(
                PROGRAM
                    .chunks_exact(4)
                    .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])),
            );
            vu1.send(&words).then_some(vu1)
        }

        /// Sends VIF commands and data by DMA. False if the transfer never finished.
        fn send(&mut self, words: &[u32]) -> bool {
            self.packet.clear();
            for chunk in words.chunks(4) {
                let mut q = [NOP; 4]; // pad the last quadword with NOPs
                q[..chunk.len()].copy_from_slice(chunk);
                self.packet.push(super::ints(q));
            }
            let start = self.packet.as_mut_ptr();
            unsafe {
                // DMA reads RAM directly: write the cache out first.
                ps2_sys::kernel::SyncDCache(
                    start as *mut c_void,
                    start.add(self.packet.len()) as *mut c_void,
                );
            }
            D1_MADR.write(start as u32);
            D1_QWC.write(self.packet.len() as u32);
            D1_CHCR.write(crate::regs::CHCR_FROM_MEMORY | crate::regs::CHCR_START);
            wait_until(|| D1_CHCR.read() & crate::regs::CHCR_START == 0)
        }

        /// Queues a batch: its data and the command to run the program on it. Nothing is
        /// sent until [`Vu1::flush`], so a frame's batches travel in one transfer and the
        /// CPU does not wait on each of them. Always true (kept for symmetry with `flush`).
        pub fn draw(&mut self, batch: &mut Batch) -> bool {
            if batch.is_empty() {
                return true;
            }
            batch.finish();
            // Wait until the previous run has ended *and* the GS has read all of its output
            // (the program's output area is reused, and the GS reads it after the program
            // has stopped), then unpack the batch into VU1 memory from address 0,
            // at most 255 quadwords per command, and start the program. Each command
            // quadword ends with the unpack command, so the data after it is aligned.
            for (i, part) in batch.data.chunks(255).enumerate() {
                let unpack = UNPACK_V4_32 | (part.len() as u32) << 16 | (i * 255) as u32;
                self.queued.push(super::ints(if i == 0 {
                    [FLUSH, STCYCL, NOP, unpack]
                } else {
                    [NOP, NOP, NOP, unpack]
                }));
                self.queued.extend_from_slice(part);
            }
            self.queued.push(super::ints([MSCAL, NOP, NOP, NOP]));
            true
        }

        /// Sends everything queued and waits until VU1 has worked through it.
        /// False if VU1 is stuck.
        pub fn flush(&mut self) -> bool {
            if self.queued.is_empty() {
                return true;
            }
            self.queued.push(super::ints([FLUSH, NOP, NOP, NOP]));
            let start = self.queued.as_mut_ptr();
            unsafe {
                ps2_sys::kernel::SyncDCache(
                    start as *mut c_void,
                    start.add(self.queued.len()) as *mut c_void,
                );
            }
            // The DMA channel counts quadwords in 16 bits: a long queue goes in several
            // transfers (VIF1 carries on where the previous one stopped).
            const MOST: usize = 0x8000;
            let mut sent = true;
            for part in 0..self.queued.len().div_ceil(MOST) {
                let count = (self.queued.len() - part * MOST).min(MOST);
                D1_MADR.write(unsafe { start.add(part * MOST) } as u32);
                D1_QWC.write(count as u32);
                D1_CHCR.write(crate::regs::CHCR_FROM_MEMORY | crate::regs::CHCR_START);
                sent &= wait_until(|| D1_CHCR.read() & crate::regs::CHCR_START == 0);
            }
            self.queued.clear();
            sent
        }

        /// Waits until VU1 has finished and everything it sent has reached the GS.
        pub fn wait(&mut self) -> bool {
            wait_until(|| {
                VIF1_STAT.read() & 0b111 == 0 && GIF_STAT.read() & (0b11 << 10 | 1 << 9) == 0
            })
        }

        /// For diagnostics: the VIF1 and GIF status registers.
        pub fn status(&self) -> (u32, u32) {
            (VIF1_STAT.read(), GIF_STAT.read())
        }

        /// For diagnostics: `count` quadwords of VU1's data memory from address `at`.
        /// VU1's memory is visible to the CPU at 0x1100C000 while VU1 is not running.
        pub fn memory(&self, at: usize, count: usize) -> Vec<u128> {
            let base = 0x1100_C000 as *const u128;
            (0..count)
                .map(|i| unsafe { base.add(at + i).read_volatile() })
                .collect()
        }
    }
}

pub use imp::Vu1;
