//! A software model of the PS2's graphics chip, the Graphics Synthesizer (GS).
//!
//! It takes the same packets a real GS receives and draws them into 4 MB of emulated video
//! memory. The PC and web builds of a game draw through this, so what they show is what the
//! console shows, and a game cannot use more video memory than a PS2 has.
//!
//! Only what `ps2-gs` uses is modelled; anything else panics with a clear message instead
//! of being silently ignored, so a game cannot rely on behaviour the model does not check.
//!
//! Implemented: flat sprites (rectangles) and Gouraud triangles into a 32-bit framebuffer,
//! scissoring, the XY offset, framebuffer selection, the FINISH signal.
//! Not yet: textures, depth test, alpha blending, other pixel formats.
//!
//! Accuracy, checked against framebuffer dumps from a real console: sprites are exact.
//! Triangle coverage is exact; Gouraud colours are within 1 per channel (the console's
//! interpolation is not reproduced bit for bit yet).
#![no_std]
extern crate alloc;
#[cfg(test)]
extern crate std;
use alloc::vec;

/// Video memory of a PS2: 4 MB, as 32-bit words.
pub const VRAM_WORDS: usize = 4 * 1024 * 1024 / 4;

/// General-purpose register numbers (the same values `ps2-gs` puts in packets).
mod gp {
    pub const PRIM: u8 = 0x00;
    pub const RGBAQ: u8 = 0x01;
    pub const XYZ2: u8 = 0x05;
    pub const XYOFFSET_1: u8 = 0x18;
    pub const PRMODECONT: u8 = 0x1A;
    pub const SCISSOR_1: u8 = 0x40;
    pub const DTHE: u8 = 0x45;
    pub const COLCLAMP: u8 = 0x46;
    pub const TEST_1: u8 = 0x47;
    pub const FRAME_1: u8 = 0x4C;
    pub const ZBUF_1: u8 = 0x4E;
    pub const FINISH: u8 = 0x61;
}

/// Privileged register addresses (memory-mapped on the console).
pub mod privileged {
    pub const PMODE: usize = 0x1200_0000;
    pub const DISPFB2: usize = 0x1200_0090;
    pub const DISPLAY2: usize = 0x1200_00A0;
    pub const BGCOLOR: usize = 0x1200_00E0;
    pub const CSR: usize = 0x1200_1000;
}

const CSR_FINISH: u64 = 1 << 1;
const CSR_VSYNC: u64 = 1 << 3;

/// A vertex as the GS holds it: position in 1/16 pixel after the XY offset, and a colour.
#[derive(Clone, Copy, Default)]
struct Vertex {
    x: i32,
    y: i32,
    rgba: u32,
}

/// The emulated graphics chip.
pub struct SoftGs {
    vram: &'static mut [u32],
    // Drawing state.
    frame_page: usize,
    frame_width: usize,
    scissor: (i32, i32, i32, i32), // x0, x1, y0, y1, all inclusive
    offset: (i32, i32),
    prim: u64,
    rgba: u32,
    queue: [Vertex; 3],
    queued: usize,
    // Output state.
    display_page: usize,
    display_width: usize,
    csr: u64,
}

impl Default for SoftGs {
    fn default() -> Self {
        Self::new()
    }
}

impl SoftGs {
    /// A GS with freshly allocated video memory (for tests).
    pub fn new() -> Self {
        Self::with_memory(vec![0; VRAM_WORDS].leak())
    }

    /// A GS using `vram` as its video memory. On a PS2 video memory is separate from main
    /// RAM, so a game's stand-in for it should not come out of the game's heap either.
    pub fn with_memory(vram: &'static mut [u32]) -> Self {
        assert!(
            vram.len() == VRAM_WORDS,
            "softgs: video memory must be exactly 4 MB"
        );
        SoftGs {
            vram,
            frame_page: 0,
            frame_width: 640,
            scissor: (0, 0, 0, 0),
            offset: (0, 0),
            prim: 0,
            rgba: 0,
            queue: [Vertex::default(); 3],
            queued: 0,
            display_page: 0,
            display_width: 640,
            csr: 0,
        }
    }

    /// Runs a packet: one or more GIF tags, each followed by its register writes.
    pub fn run_packet(&mut self, quadwords: &[u128]) {
        let mut i = 0;
        while i < quadwords.len() {
            let tag = quadwords[i];
            i += 1;
            let nloop = (tag & 0x7FFF) as usize;
            let format = (tag >> 58) & 3;
            let nreg = (tag >> 60) & 0xF;
            let descriptors = (tag >> 64) as u64;
            assert!(
                format == 0,
                "softgs: only PACKED GIF tags are modelled (got format {format})"
            );
            assert!(
                nreg == 1 && descriptors & 0xF == 0xE,
                "softgs: only address+data GIF tags are modelled"
            );
            for _ in 0..nloop {
                let q = quadwords[i];
                i += 1;
                self.write_register((q >> 64) as u8, q as u64);
            }
            if tag >> 15 & 1 == 1 {
                break; // end of packet
            }
        }
    }

    /// One general-purpose register write.
    pub fn write_register(&mut self, register: u8, value: u64) {
        match register {
            gp::PRIM => {
                self.prim = value;
                self.queued = 0;
            }
            gp::RGBAQ => self.rgba = value as u32,
            gp::XYZ2 => self.vertex(value),
            gp::XYOFFSET_1 => {
                self.offset = ((value & 0xFFFF) as i32, (value >> 32 & 0xFFFF) as i32)
            }
            gp::SCISSOR_1 => {
                let field = |shift: u32| (value >> shift & 0x7FF) as i32;
                self.scissor = (field(0), field(16), field(32), field(48));
            }
            gp::FRAME_1 => {
                self.frame_page = (value & 0x1FF) as usize;
                self.frame_width = (value >> 16 & 0x3F) as usize * 64;
                assert!(
                    value >> 24 & 0x3F == 0,
                    "softgs: only 32-bit framebuffers are modelled"
                );
                assert!(
                    value >> 32 == 0,
                    "softgs: framebuffer write masks are not modelled"
                );
            }
            gp::FINISH => self.csr |= CSR_FINISH,
            // Settings with one supported value: accept exactly that.
            gp::PRMODECONT => assert!(value & 1 == 1, "softgs: PRMODECONT must be 1"),
            gp::DTHE => assert!(value & 1 == 0, "softgs: dithering is not modelled"),
            gp::COLCLAMP | gp::ZBUF_1 | gp::TEST_1 => {} // no blending or depth buffer yet
            other => panic!("softgs: GS register {other:#04x} is not modelled"),
        }
    }

    /// A write to a memory-mapped privileged register.
    pub fn write_privileged(&mut self, address: usize, value: u64) {
        match address {
            privileged::DISPFB2 => {
                self.display_page = (value & 0x1FF) as usize;
                self.display_width = (value >> 9 & 0x3F) as usize * 64;
            }
            // Writing 1 to a status bit clears it.
            privileged::CSR => self.csr &= !(value & (CSR_FINISH | CSR_VSYNC)),
            privileged::PMODE | privileged::DISPLAY2 | privileged::BGCOLOR => {}
            other => panic!("softgs: privileged register {other:#x} is not modelled"),
        }
    }

    /// A read of a memory-mapped privileged register.
    pub fn read_privileged(&self, address: usize) -> u64 {
        match address {
            privileged::CSR => self.csr,
            other => panic!("softgs: reading privileged register {other:#x} is not modelled"),
        }
    }

    /// The picture on screen: `width * height` pixels, row by row (R, G, B, A from the low byte).
    pub fn displayed(&self, height: usize) -> &[u32] {
        let start = self.display_page * 2048;
        &self.vram[start..start + self.display_width * height]
    }

    pub fn display_width(&self) -> usize {
        self.display_width
    }

    fn vertex(&mut self, xyz: u64) {
        let v = Vertex {
            x: (xyz & 0xFFFF) as i32 - self.offset.0,
            y: (xyz >> 16 & 0xFFFF) as i32 - self.offset.1,
            rgba: self.rgba,
        };
        self.queue[self.queued] = v;
        self.queued += 1;
        let gouraud = self.prim >> 3 & 1 == 1;
        assert!(
            self.prim >> 4 & 0x7F == 0,
            "softgs: textures, fog, blending and antialiasing are not modelled"
        );
        match (self.prim & 7, self.queued) {
            (6, 2) => {
                let [a, b, _] = self.queue;
                self.sprite(a, b);
                self.queued = 0;
            }
            (3, 3) => {
                let [a, b, c] = self.queue;
                self.triangle(a, b, c, gouraud);
                self.queued = 0;
            }
            (6, _) | (3, _) => {}
            (kind, _) => panic!("softgs: primitive type {kind} is not modelled"),
        }
    }

    /// First pixel whose sample point (its integer coordinate) is at or after `v` sixteenths.
    fn first_pixel(v: i32) -> i32 {
        (v + 15) >> 4
    }

    fn put(&mut self, x: i32, y: i32, rgba: u32) {
        let index = self.frame_page * 2048 + y as usize * self.frame_width + x as usize;
        if let Some(pixel) = self.vram.get_mut(index) {
            *pixel = rgba;
        }
    }

    /// A rectangle between two corners: left/top edges are drawn, right/bottom edges are not.
    /// The colour is the second vertex's.
    fn sprite(&mut self, a: Vertex, b: Vertex) {
        let (sx0, sx1, sy0, sy1) = self.scissor;
        let x0 = Self::first_pixel(a.x.min(b.x)).max(sx0);
        let x1 = (Self::first_pixel(a.x.max(b.x)) - 1).min(sx1);
        let y0 = Self::first_pixel(a.y.min(b.y)).max(sy0);
        let y1 = (Self::first_pixel(a.y.max(b.y)) - 1).min(sy1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.put(x, y, b.rgba);
            }
        }
    }

    /// A triangle, with colours blended between the corners when `gouraud` is set.
    fn triangle(&mut self, a: Vertex, b: Vertex, c: Vertex, gouraud: bool) {
        // Twice the signed area, in 1/256 pixel². Zero means a degenerate triangle.
        let edge = |p: Vertex, q: Vertex, x: i64, y: i64| {
            (q.x - p.x) as i64 * (y - p.y as i64) - (q.y - p.y) as i64 * (x - p.x as i64)
        };
        let mut area = edge(a, b, c.x as i64, c.y as i64);
        if area == 0 {
            return;
        }
        // Make the winding consistent so "inside" is always the positive side.
        let (b, c) = if area < 0 { (c, b) } else { (b, c) };
        area = area.abs();
        // Top-left rule: a pixel exactly on an edge belongs to the triangle only if that edge
        // is a top edge or a left edge, so two triangles sharing an edge never both draw it.
        // `r` is the triangle's third corner, which tells us which side the inside is on.
        let top_left = |p: Vertex, q: Vertex, r: Vertex| {
            if p.y == q.y {
                r.y > p.y // horizontal edge: "top" if the rest of the triangle is below it
            } else {
                // "left" if the third corner is to the right of the edge at its own height
                let side = (r.x - p.x) as i64 * (q.y - p.y) as i64
                    - (q.x - p.x) as i64 * (r.y - p.y) as i64;
                (side > 0) == (q.y > p.y)
            }
        };
        let bias = |p: Vertex, q: Vertex, r: Vertex| if top_left(p, q, r) { 0 } else { -1 };
        let (bias_ab, bias_bc, bias_ca) = (bias(a, b, c), bias(b, c, a), bias(c, a, b));

        let (sx0, sx1, sy0, sy1) = self.scissor;
        let x0 = Self::first_pixel(a.x.min(b.x).min(c.x)).max(sx0);
        let x1 = (a.x.max(b.x).max(c.x) >> 4).min(sx1);
        let y0 = Self::first_pixel(a.y.min(b.y).min(c.y)).max(sy0);
        let y1 = (a.y.max(b.y).max(c.y) >> 4).min(sy1);
        let channel = |rgba: u32, shift: u32| (rgba >> shift & 0xFF) as i64;

        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as i64 * 16, y as i64 * 16);
                let wc = edge(a, b, px, py);
                let wa = edge(b, c, px, py);
                let wb = edge(c, a, px, py);
                if wc + bias_ab < 0 || wa + bias_bc < 0 || wb + bias_ca < 0 {
                    continue;
                }
                let rgba = if gouraud {
                    let mix = |shift: u32| {
                        ((wa * channel(a.rgba, shift)
                            + wb * channel(b.rgba, shift)
                            + wc * channel(c.rgba, shift))
                            / area) as u32
                    };
                    mix(0) | mix(8) << 8 | mix(16) << 16 | mix(24) << 24
                } else {
                    c.rgba
                };
                self.put(x, y, rgba);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gs() -> SoftGs {
        let mut gs = SoftGs::new();
        gs.write_register(gp::FRAME_1, 10 << 16);
        gs.write_register(gp::SCISSOR_1, 639 << 16 | 511 << 48);
        gs
    }

    #[test]
    fn sprite_right_and_bottom_edges_are_exclusive() {
        let mut gs = gs();
        gs.write_register(gp::PRIM, 6);
        gs.write_register(gp::RGBAQ, 0x8000_80FF);
        gs.write_register(gp::XYZ2, 40 * 16 | (40 * 16) << 16);
        gs.write_register(gp::XYZ2, 104 * 16 | (72 * 16) << 16);
        let fb = gs.displayed(512);
        assert_eq!(fb[40 * 640 + 40], 0x8000_80FF);
        assert_eq!(fb[71 * 640 + 103], 0x8000_80FF);
        assert_eq!(fb[72 * 640 + 104], 0);
        assert_eq!(fb[40 * 640 + 104], 0);
    }

    /// The triangle of `examples/triangle`, measured on a real console: the horizontal bottom
    /// edge (y = 432) is not drawn, the row above it is, from x = 121 to 519.
    #[test]
    fn triangle_coverage_matches_the_console() {
        let mut gs = gs();
        gs.write_register(gp::PRIM, 3 | 1 << 3);
        for (x, y) in [(320u64, 60u64), (120, 432), (520, 432)] {
            gs.write_register(gp::RGBAQ, 0x80FF_FFFF);
            gs.write_register(gp::XYZ2, x * 16 | (y * 16) << 16);
        }
        let fb = gs.displayed(512);
        let row = |y: usize| {
            (0..640)
                .filter(|x| fb[y * 640 + x] != 0)
                .collect::<std::vec::Vec<_>>()
        };
        assert!(row(432).is_empty());
        assert_eq!((row(431)[0], *row(431).last().unwrap()), (121, 519));
        assert_eq!((row(61)[0], *row(61).last().unwrap()), (320, 320));
        assert!(row(60).is_empty());
        assert_eq!((row(300)[0], *row(300).last().unwrap()), (191, 449));
    }

    #[test]
    fn unmodelled_register_panics() {
        let result = std::panic::catch_unwind(|| gs().write_register(0x06, 0));
        assert!(result.is_err());
    }
}
