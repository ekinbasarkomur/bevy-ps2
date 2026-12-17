//! A software model of the PS2's graphics chip, the Graphics Synthesizer (GS).
//!
//! It takes the same packets a real GS receives and draws them into 4 MB of emulated video
//! memory. The PC and web builds of a game draw through this, so what they show is what the
//! console shows, and a game cannot use more video memory than a PS2 has.
//!
//! Only what `ps2-gs` uses is modelled; anything else panics with a clear message instead
//! of being silently ignored, so a game cannot rely on behaviour the model does not check.
//!
//! Implemented: flat and textured sprites (rectangles) with source-over alpha blending,
//! flat, Gouraud and textured triangles, a 16-bit depth buffer, 32-bit and 8-bit palette
//! textures (placed in video memory block by block as on the console), scissoring, the XY
//! offset, framebuffer selection, the FINISH signal, all with a 32-bit framebuffer.
//! Not yet: other blend modes, texture filtering, other pixel formats.
//!
//! Accuracy, checked against framebuffer dumps from a real console: sprites are exact,
//! including textured, enlarged and blended ones. Triangle coverage is exact. Colours
//! shaded across a triangle (Gouraud) are exact: the console's own way of stepping
//! colours was worked out from 52 dumps and is reproduced bit for bit (see `Shading`).
//! Not exact yet: a textured triangle can pick the neighbouring texel at a texel's edge,
//! and depth across a triangle has not been measured.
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
    pub const ST: u8 = 0x02;
    pub const UV: u8 = 0x03;
    pub const TEX0_1: u8 = 0x06;
    pub const CLAMP_1: u8 = 0x08;
    pub const TEX1_1: u8 = 0x14;
    pub const XYZ2: u8 = 0x05;
    pub const XYOFFSET_1: u8 = 0x18;
    pub const PRMODECONT: u8 = 0x1A;
    pub const TEXFLUSH: u8 = 0x3F;
    pub const SCISSOR_1: u8 = 0x40;
    pub const ALPHA_1: u8 = 0x42;
    pub const DTHE: u8 = 0x45;
    pub const COLCLAMP: u8 = 0x46;
    pub const TEST_1: u8 = 0x47;
    pub const FRAME_1: u8 = 0x4C;
    pub const ZBUF_1: u8 = 0x4E;
    pub const BITBLTBUF: u8 = 0x50;
    pub const TRXPOS: u8 = 0x51;
    pub const TRXREG: u8 = 0x52;
    pub const TRXDIR: u8 = 0x53;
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
    /// Depth: larger is nearer.
    z: u32,
    rgba: u32,
    /// Texture coordinate in 1/16 texel.
    u: i32,
    v: i32,
    /// Texture coordinate for 3D, divided by depth: s/w, t/w and 1/w.
    stq: [f32; 3],
}

/// How a real GS blends the corner values across a triangle, measured on a console: 52
/// framebuffer dumps of triangles of different shapes, sizes, positions (including
/// between pixels) and colours, written by `examples/shades`, are reproduced exactly. The GS does not weigh the three corners at each
/// pixel. It starts from one corner (the anchor), steps with one gradient per channel
/// that is made from a reciprocal of the area cut to 8 significant bits, and works in
/// blocks of 8 x 2 pixels: the full gradients (10 fraction bits) reach one reference
/// pixel per block, and the rest of the block is stepped from there with gradients cut
/// to 4 fraction bits.
struct Shading {
    /// The triangle is scanned to the right of the anchor (else to the left) ...
    right: bool,
    /// ... and lies below it (else above).
    down: bool,
    /// The whole pixel beside the anchor, on the side away from the triangle.
    bx: i64,
    by: i64,
    /// First column of the first block.
    start: i64,
    /// Per channel (R, G, B, A): value at (bx, by), gradient per pixel across and down,
    /// and the same two gradients cut to 4 fraction bits. All with 10 fraction bits.
    channel: [[i64; 5]; 4],
}

impl Shading {
    /// `corners` in any order; the triangle must have an area.
    fn new(corners: [Vertex; 3]) -> Shading {
        // Top to bottom. A corner strictly between the other two in height and to the
        // left of the edge joining them makes the GS scan leftward.
        let mut sorted = corners;
        sorted.sort_unstable_by_key(|v| (v.y, v.x));
        let [top, mid, bottom] = sorted;
        let left = top.y < mid.y
            && mid.y < bottom.y
            && (bottom.x - top.x) as i64 * (mid.y - top.y) as i64
                - (bottom.y - top.y) as i64 * (mid.x - top.x) as i64
                > 0;
        let right = !left;
        // The anchor: the leftmost corner when scanning right, the rightmost when scanning
        // left; of two, the upper one.
        let at = (0..3)
            .min_by_key(|&i| {
                let v = corners[i];
                (if right { v.x } else { -v.x }, v.y)
            })
            .unwrap();
        let anchor = corners[at];
        let (p1, p2) = (corners[(at + 1) % 3], corners[(at + 2) % 3]);
        let (ax, ay) = (anchor.x as i64, anchor.y as i64);
        let (e1x, e1y) = (p1.x as i64 - ax, p1.y as i64 - ay);
        let (e2x, e2y) = (p2.x as i64 - ax, p2.y as i64 - ay);
        // 1 / area, cut to 8 significant bits: m / 2^s.
        let signed = e1x * e2y - e1y * e2x;
        let area = signed.abs();
        let s = (64 - area.leading_zeros()) as i64 + 7;
        let m = (1i64 << s) / area;
        let flip = signed.signum();
        // Rounding of magnitudes: toward zero, and away from zero.
        let toward_zero = |v: i64, bits: u32| v.signum() * (v.abs() >> bits);
        let from_zero = |v: i64, bits: u32| v.signum() * ((v.abs() + (1 << bits) - 1) >> bits);
        let down = p1.y > anchor.y || p2.y > anchor.y;
        let bx = if right { ax >> 4 } else { (ax + 15) >> 4 };
        let by = if down { ay >> 4 } else { (ay + 15) >> 4 };
        // Blocks begin at the first whole pair of columns (even, odd) from there on.
        let start = if right {
            bx + (bx & 1)
        } else {
            bx - (1 - (bx & 1))
        };
        let mut channel = [[0i64; 5]; 4];
        for (i, slot) in channel.iter_mut().enumerate() {
            let value = |v: Vertex| (v.rgba >> (8 * i) & 0xFF) as i64;
            let (d1, d2) = (value(p1) - value(anchor), value(p2) - value(anchor));
            let gradient = |n: i64| n.signum() * ((n.abs() * m << 14) >> s);
            let gx = gradient((d1 * e2y - d2 * e1y) * flip);
            let gy = gradient((d2 * e1x - d1 * e2x) * flip);
            // From the anchor's exact position to pixel (bx, by).
            let base = (value(anchor) << 10)
                + from_zero(gx * (bx * 16 - ax), 4)
                + toward_zero(gy * (by * 16 - ay), 4);
            *slot = [
                base,
                gx,
                gy,
                toward_zero(gx, 6) << 6,
                toward_zero(gy, 6) << 6,
            ];
        }
        Shading {
            right,
            down,
            bx,
            by,
            start,
            channel,
        }
    }

    /// The colour (R, G, B, A from the low byte) of pixel (x, y).
    fn at(&self, x: i32, y: i32) -> u32 {
        let (x, y) = (x as i64, y as i64);
        // The block's reference pixel: third column of the block in the scan direction,
        // and the row of the pair (even, odd) that comes first going away from the anchor.
        let xr = if self.right {
            self.start + (x - self.start).div_euclid(8) * 8 + 2
        } else {
            self.start - (self.start - x).div_euclid(8) * 8 - 2
        };
        let yr = if self.down { y & !1 } else { y | 1 };
        let mut rgba = 0;
        for (i, &[base, gx, gy, lx, ly]) in self.channel.iter().enumerate() {
            let v =
                base + gx * (xr - self.bx) + gy * (yr - self.by) + lx * (x - xr) + ly * (y - yr);
            rgba |= ((v >> 10).clamp(0, 255) as u32) << (8 * i);
        }
        rgba
    }
}

/// Pixel formats of textures and image uploads (the GS's PSM numbers).
const PSMCT32: u64 = 0x00;
const PSMT8: u64 = 0x13;

/// Where in a page each block sits, for 32-bit pixels (blocks of 8x8) and 8-bit pixels
/// (blocks of 16x16): `BLOCK_ORDER[row][column]` is the block's number within its page.
/// The GS does not store a page row after row: it scatters its 32 blocks in this order, so
/// what counts as "the first few blocks" of a page is a square corner of it, not a strip.
const BLOCK_ORDER: [[usize; 8]; 4] = [
    [0, 1, 4, 5, 16, 17, 20, 21],
    [2, 3, 6, 7, 18, 19, 22, 23],
    [8, 9, 12, 13, 24, 25, 28, 29],
    [10, 11, 14, 15, 26, 27, 30, 31],
];

/// A buffer of pixels in video memory, as BITBLTBUF and TEX0 describe one.
#[derive(Clone, Copy, Default)]
struct Buffer {
    /// Start, in blocks of 256 bytes.
    block: usize,
    /// Width in units of 64 pixels.
    width: usize,
    /// PSMCT32 or PSMT8.
    format: u64,
}

impl Buffer {
    /// Where pixel (x, y) is: the 32-bit word of video memory and the bit it starts at.
    /// Blocks are placed as on the console; inside a block pixels are kept row after row
    /// (the console shuffles those too, which only matters to a program that reads memory
    /// in a different format than it wrote it, and uploads and textures here never do).
    fn locate(&self, x: usize, y: usize) -> (usize, u32) {
        if self.format == PSMT8 {
            // Pages of 128x64 pixels, blocks of 16x16, four pixels to a word.
            let page = (y >> 6) * (self.width >> 1) + (x >> 7);
            let block = BLOCK_ORDER[y >> 4 & 3][x >> 4 & 7];
            let pixel = (y & 15) * 16 + (x & 15);
            (
                (self.block + page * 32 + block) * 64 + pixel / 4,
                (pixel % 4 * 8) as u32,
            )
        } else {
            // Pages of 64x32 pixels, blocks of 8x8, one pixel to a word.
            let page = (y >> 5) * self.width + (x >> 6);
            let block = BLOCK_ORDER[y >> 3 & 3][x >> 3 & 7];
            (
                (self.block + page * 32 + block) * 64 + (y & 7) * 8 + (x & 7),
                0,
            )
        }
    }
}

/// The texture selected by TEX0.
#[derive(Clone, Copy, Default)]
struct Texture {
    buffer: Buffer,
    width: i32,
    height: i32,
}

/// An image upload in progress (BITBLTBUF/TRXPOS/TRXREG, started by TRXDIR).
#[derive(Clone, Copy, Default)]
struct Transfer {
    buffer: Buffer,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    /// Pixels received so far.
    done: usize,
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
    uv: (i32, i32),
    /// The last ST written, and Q from the last RGBAQ.
    st: (f32, f32),
    q: f32,
    /// Depth buffer: start in video memory (in pixels of 32 bits), or none set up yet.
    depth_start: Option<usize>,
    depth_write: bool,
    /// True: a pixel must be at least as near as the stored one. False: every pixel passes.
    depth_test: bool,
    /// Alpha test: pixels whose alpha is below this are not drawn at all (0 = test off).
    alpha_least: u32,
    /// Texture coordinates outside the texture wrap around (true) or stop at its edge,
    /// across and down.
    repeat: (bool, bool),
    texture: Texture,
    /// The palette of the selected texture, copied from video memory when TEX0 selects it
    /// (as the GS does: changing the palette in memory afterwards has no effect until then).
    palette: [u32; 256],
    transfer: Transfer,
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
            uv: (0, 0),
            st: (0.0, 0.0),
            q: 1.0,
            depth_start: None,
            depth_write: false,
            depth_test: false,
            alpha_least: 0,
            repeat: (false, false),
            texture: Texture::default(),
            palette: [0; 256],
            transfer: Transfer::default(),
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
            match format {
                // Register writes: `nreg` registers per loop, named by 4-bit descriptors.
                0 => {
                    // The tag itself can set PRIM (bit 46 says so; the value is in bits 47-57).
                    if tag >> 46 & 1 == 1 {
                        self.write_register(gp::PRIM, (tag >> 47 & 0x7FF) as u64);
                    }
                    let registers = if nreg == 0 { 16 } else { nreg as usize };
                    for _ in 0..nloop {
                        for r in 0..registers {
                            let q = quadwords[i];
                            i += 1;
                            // Each 32-bit slot of the quadword holds one field.
                            let slot = |n: u32| (q >> (32 * n)) as u32 as u64;
                            match descriptors >> (4 * r) & 0xF {
                                // "Address + data": the quadword names its own register.
                                0xE => self.write_register((q >> 64) as u8, q as u64),
                                // Packed colour: R, G, B, A, one per slot. Q stays what the
                                // last packed texture point set.
                                0x1 => {
                                    self.rgba = (slot(0) & 0xFF
                                        | (slot(1) & 0xFF) << 8
                                        | (slot(2) & 0xFF) << 16
                                        | (slot(3) & 0xFF) << 24)
                                        as u32;
                                }
                                // Packed texture point: S, T and Q as floats.
                                0x2 => {
                                    self.st = (
                                        f32::from_bits(slot(0) as u32),
                                        f32::from_bits(slot(1) as u32),
                                    );
                                    self.q = f32::from_bits(slot(2) as u32);
                                }
                                // Packed position: X, Y (16 bits each), Z (32 bits).
                                // Bit 111 is the "do not draw" flag: the corner is taken
                                // in, but it does not complete a primitive.
                                0x5 => self.vertex(
                                    slot(0) & 0xFFFF | (slot(1) & 0xFFFF) << 16 | slot(2) << 32,
                                    q >> 111 & 1 == 0,
                                ),
                                other => {
                                    panic!("softgs: packed GIF register {other:#x} is not modelled")
                                }
                            }
                        }
                    }
                }
                // Image data: four 32-bit pixels per quadword.
                // 32-bit pixels come four to a quadword, 8-bit ones sixteen.
                2 => {
                    for _ in 0..nloop {
                        let q = quadwords[i];
                        i += 1;
                        if self.transfer.buffer.format == PSMT8 {
                            for n in 0..16 {
                                self.receive_pixel((q >> (8 * n)) as u32 & 0xFF);
                            }
                        } else {
                            for n in 0..4 {
                                self.receive_pixel((q >> (32 * n)) as u32);
                            }
                        }
                    }
                }
                other => panic!("softgs: GIF tag format {other} is not modelled"),
            }
            if tag >> 15 & 1 == 1 {
                assert!(
                    i == quadwords.len(),
                    "softgs: data after the end-of-packet tag"
                );
                return;
            }
        }
        // A real GS is left waiting mid-packet here, and later transfers (such as reading the
        // framebuffer back) hang. Refuse it, so the mistake shows up off-console too.
        panic!("softgs: the packet's last GIF tag is not marked end-of-packet (EOP)");
    }

    /// One general-purpose register write.
    pub fn write_register(&mut self, register: u8, value: u64) {
        match register {
            gp::PRIM => {
                self.prim = value;
                self.queued = 0;
            }
            gp::RGBAQ => {
                self.rgba = value as u32;
                self.q = f32::from_bits((value >> 32) as u32);
            }
            gp::ST => {
                self.st = (
                    f32::from_bits(value as u32),
                    f32::from_bits((value >> 32) as u32),
                )
            }
            gp::UV => self.uv = ((value & 0x3FFF) as i32, (value >> 16 & 0x3FFF) as i32),
            gp::TEX0_1 => {
                let format = value >> 20 & 0x3F;
                assert!(
                    format == PSMCT32 || format == PSMT8,
                    "softgs: only 32-bit and 8-bit palette textures are modelled"
                );
                assert!(
                    value >> 34 & 1 == 1 && value >> 35 & 3 == 0,
                    "softgs: only RGBA textures in MODULATE mode are modelled"
                );
                self.texture = Texture {
                    buffer: Buffer {
                        block: (value & 0x3FFF) as usize,
                        width: (value >> 14 & 0x3F) as usize,
                        format,
                    },
                    width: 1 << (value >> 26 & 0xF),
                    height: 1 << (value >> 30 & 0xF),
                };
                if format == PSMT8 {
                    assert!(
                        self.texture.buffer.width >= 2 && self.texture.buffer.width % 2 == 0,
                        "softgs: an 8-bit texture's buffer width must be a multiple of 128 pixels"
                    );
                    assert!(
                        value >> 51 & 0xF == 0 && value >> 55 & 1 == 0 && value >> 56 & 0x1F == 0,
                        "softgs: only 32-bit palettes in the CSM1 layout at offset 0 are modelled"
                    );
                    assert!(
                        value >> 61 == 1,
                        "softgs: selecting a palette texture must load its palette (CLD = 1)"
                    );
                    // The palette is a 16x16 image of 32-bit pixels. Its entries are not in
                    // order: in every group of 32, entries 8-15 and 16-23 are swapped.
                    let palette = Buffer {
                        block: (value >> 37 & 0x3FFF) as usize,
                        width: 1,
                        format: PSMCT32,
                    };
                    for index in 0..256 {
                        let place = match index & 0x18 {
                            0x08 => index + 8,
                            0x10 => index - 8,
                            _ => index,
                        };
                        let (word, _) = palette.locate(place % 16, place / 16);
                        self.palette[index] = self.vram.get(word).copied().unwrap_or(0);
                    }
                }
            }
            gp::TEX1_1 => assert!(
                value >> 5 & 0xF == 0,
                "softgs: only nearest-pixel texture sampling is modelled"
            ),
            gp::CLAMP_1 => {
                assert!(
                    value & 0b1010 == 0,
                    "softgs: only repeating and clamped texture coordinates are modelled"
                );
                self.repeat = (value & 1 == 0, value >> 2 & 1 == 0);
            }
            gp::ALPHA_1 => assert!(
                value & 0xFF == 0x44,
                "softgs: only source-over alpha blending is modelled"
            ),
            gp::TEXFLUSH => {}
            gp::BITBLTBUF => {
                let format = value >> 56 & 0x3F;
                assert!(
                    format == PSMCT32 || format == PSMT8,
                    "softgs: only 32-bit and 8-bit image uploads are modelled"
                );
                self.transfer.buffer = Buffer {
                    block: (value >> 32 & 0x3FFF) as usize,
                    width: (value >> 48 & 0x3F) as usize,
                    format,
                };
            }
            gp::TRXPOS => {
                self.transfer.x = (value >> 32 & 0x7FF) as usize;
                self.transfer.y = (value >> 48 & 0x7FF) as usize;
            }
            gp::TRXREG => {
                self.transfer.width = (value & 0xFFF) as usize;
                self.transfer.height = (value >> 32 & 0xFFF) as usize;
            }
            gp::TRXDIR => {
                assert!(
                    value & 3 == 0,
                    "softgs: only uploads from the CPU are modelled"
                );
                self.transfer.done = 0;
            }
            gp::XYZ2 => self.vertex(value, true),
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
            gp::COLCLAMP => {} // colours always clamp
            gp::ZBUF_1 => {
                self.depth_write = value >> 32 & 1 == 0;
                if self.depth_write || value & 0x1FF != 0 {
                    assert!(
                        value >> 24 & 0xF == 0xA,
                        "softgs: only the 16-bit depth format PSMZ16S is modelled"
                    );
                    self.depth_start = Some((value & 0x1FF) as usize * 2048);
                }
            }
            gp::TEST_1 => {
                assert!(
                    value >> 14 & 1 == 0,
                    "softgs: destination alpha tests are not modelled"
                );
                // Alpha test: only "at least" with failing pixels dropped entirely.
                self.alpha_least = if value & 1 == 1 {
                    assert!(
                        value >> 1 & 7 == 5 && value >> 12 & 3 == 0,
                        "softgs: only the alpha test \"at least, else drop the pixel\" is modelled"
                    );
                    (value >> 4 & 0xFF) as u32
                } else {
                    0
                };
                assert!(
                    value >> 16 & 1 == 1,
                    "softgs: the depth test must be on (the GS requires it)"
                );
                self.depth_test = match value >> 17 & 3 {
                    1 => false,
                    2 => true,
                    other => panic!("softgs: depth test mode {other} is not modelled"),
                };
            }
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

    fn vertex(&mut self, xyz: u64, draw: bool) {
        let v = Vertex {
            x: (xyz & 0xFFFF) as i32 - self.offset.0,
            y: (xyz >> 16 & 0xFFFF) as i32 - self.offset.1,
            z: (xyz >> 32) as u32,
            rgba: self.rgba,
            u: self.uv.0,
            v: self.uv.1,
            stq: [self.st.0, self.st.1, self.q],
        };
        self.queue[self.queued] = v;
        self.queued += 1;
        let gouraud = self.prim >> 3 & 1 == 1;
        let textured = self.prim >> 4 & 1 == 1;
        let blended = self.prim >> 6 & 1 == 1;
        assert!(
            self.prim >> 5 & 1 == 0 && self.prim >> 7 & 1 == 0,
            "softgs: fog and antialiasing are not modelled"
        );
        let uv_coordinates = self.prim >> 8 & 1 == 1;
        assert!(
            self.prim & 7 != 6 || !textured || uv_coordinates,
            "softgs: sprites need UV coordinates (FST)"
        );
        assert!(
            self.prim & 7 != 3 || !textured || !uv_coordinates,
            "softgs: textured triangles need ST coordinates"
        );
        match (self.prim & 7, self.queued) {
            (6, 2) => {
                let [a, b, _] = self.queue;
                if draw {
                    self.sprite(a, b, textured, blended);
                }
                self.queued = 0;
            }
            (3, 3) => {
                let [a, b, c] = self.queue;
                if draw {
                    self.triangle(a, b, c, gouraud, textured, blended);
                }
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

    /// Draws one pixel if it passes the alpha and depth tests, and records its depth. With
    /// `blended`, it is mixed over the pixel already there by its alpha (0x80 = opaque).
    fn put(&mut self, x: i32, y: i32, z: u32, rgba: u32, blended: bool) {
        if rgba >> 24 < self.alpha_least {
            return;
        }
        let position = y as usize * self.frame_width + x as usize;
        if let Some(start) = self
            .depth_start
            .filter(|_| self.depth_test || self.depth_write)
        {
            // 16-bit depths, two to a 32-bit word of video memory.
            let (word, shift) = (start + position / 2, (position % 2 * 16) as u32);
            let Some(stored) = self.vram.get(word).copied() else {
                return;
            };
            let z = z.min(0xFFFF);
            if self.depth_test && z < (stored >> shift & 0xFFFF) {
                return;
            }
            if self.depth_write {
                self.vram[word] = stored & !(0xFFFF << shift) | z << shift;
            }
        } else {
            assert!(
                !self.depth_test,
                "softgs: depth test without a depth buffer"
            );
        }
        if let Some(pixel) = self.vram.get_mut(self.frame_page * 2048 + position) {
            *pixel = if blended {
                let channel = |rgba: u32, shift: u32| (rgba >> shift & 0xFF) as i32;
                let (under, alpha) = (*pixel, channel(rgba, 24));
                // (source - destination) * alpha / 128 + destination, clamped.
                let mix = |shift: u32| {
                    ((((channel(rgba, shift) - channel(under, shift)) * alpha) >> 7)
                        + channel(under, shift))
                    .clamp(0, 255) as u32
                };
                mix(0) | mix(8) << 8 | mix(16) << 16 | (rgba & 0xFF00_0000)
            } else {
                rgba
            };
        }
    }

    /// One pixel of an image upload arrives.
    fn receive_pixel(&mut self, value: u32) {
        let t = self.transfer;
        if t.done >= t.width * t.height {
            return; // padding after the image
        }
        let (x, y) = (t.x + t.done % t.width, t.y + t.done / t.width);
        let (word, shift) = t.buffer.locate(x, y);
        let mask = if t.buffer.format == PSMT8 { 0xFF } else { !0 };
        if let Some(stored) = self.vram.get_mut(word) {
            *stored = *stored & !(mask << shift) | value << shift;
        }
        self.transfer.done += 1;
    }

    /// A texel; coordinates outside the texture wrap around or stop at its edge (CLAMP).
    fn texel(&self, u: i32, v: i32) -> u32 {
        let t = self.texture;
        let fit = |value: i32, size: i32, repeat: bool| {
            if repeat {
                (value & (size - 1)) as usize // sizes are powers of two
            } else {
                value.clamp(0, size - 1) as usize
            }
        };
        let (u, v) = (
            fit(u, t.width, self.repeat.0),
            fit(v, t.height, self.repeat.1),
        );
        let (word, shift) = t.buffer.locate(u, v);
        let stored = self.vram.get(word).copied().unwrap_or(0);
        if t.buffer.format == PSMT8 {
            self.palette[(stored >> shift & 0xFF) as usize]
        } else {
            stored
        }
    }

    /// A rectangle between two corners: left/top edges are drawn, right/bottom edges are not.
    /// The colour is the second vertex's. With a texture, each pixel takes the texel under
    /// it, multiplied by that colour (0x80 = unchanged); with blending, the result is mixed
    /// over the pixel already there by its alpha (0x80 = opaque).
    fn sprite(&mut self, a: Vertex, b: Vertex, textured: bool, blended: bool) {
        // Order the corners so that `a` is the top-left one; texture coordinates follow.
        let (ax, bx, au, bu) = if a.x <= b.x {
            (a.x, b.x, a.u, b.u)
        } else {
            (b.x, a.x, b.u, a.u)
        };
        let (ay, by, av, bv) = if a.y <= b.y {
            (a.y, b.y, a.v, b.v)
        } else {
            (b.y, a.y, b.v, a.v)
        };
        let (sx0, sx1, sy0, sy1) = self.scissor;
        let x0 = Self::first_pixel(ax).max(sx0);
        let x1 = (Self::first_pixel(bx) - 1).min(sx1);
        let y0 = Self::first_pixel(ay).max(sy0);
        let y1 = (Self::first_pixel(by) - 1).min(sy1);
        let channel = |rgba: u32, shift: u32| (rgba >> shift & 0xFF) as i32;
        // Texture coordinate at a position inside the sprite. The real GS does not divide by
        // the sprite's size: it multiplies by a reciprocal of it that is rounded down. So a
        // size that is a power of two gives exact results, and any other size gives values a
        // hair too small, which moves each change of texel one pixel later. Measured on a
        // console: 16 texels over 96 pixels change at pixels 25, 49, 73 (not 24, 48, 72) and
        // 60 texels over 240 pixels at 5, 9, 13 (not 4, 8, 12), while 32 texels over 64 pixels
        // change exactly at 2, 4, 6. (The 32 fraction bits are a choice; 16 and up all match.)
        let coordinate = |from: i32, to: i32, span: i32, position: i32| {
            let reciprocal = (1i128 << 32) / span.max(1) as i128;
            from + ((position as i128 * (to - from) as i128 * reciprocal) >> 32) as i32
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let mut rgba = b.rgba;
                if textured {
                    // Texture coordinate at this pixel's sample point, in 1/16 texel, then
                    // the texel it falls in.
                    let u = coordinate(au, bu, bx - ax, x * 16 - ax);
                    let v = coordinate(av, bv, by - ay, y * 16 - ay);
                    let texel = self.texel(u >> 4, v >> 4);
                    let modulate = |shift: u32| {
                        ((channel(texel, shift) * channel(b.rgba, shift)) >> 7).min(255) as u32
                    };
                    rgba = modulate(0) | modulate(8) << 8 | modulate(16) << 16 | modulate(24) << 24;
                }
                self.put(x, y, b.z, rgba, blended);
            }
        }
    }

    /// A triangle, with colours blended between the corners when `gouraud` is set.
    fn triangle(
        &mut self,
        a: Vertex,
        b: Vertex,
        c: Vertex,
        gouraud: bool,
        textured: bool,
        blended: bool,
    ) {
        // Twice the signed area, in 1/256 pixel². Zero means a degenerate triangle.
        let edge = |p: Vertex, q: Vertex, x: i64, y: i64| {
            (q.x - p.x) as i64 * (y - p.y as i64) - (q.y - p.y) as i64 * (x - p.x as i64)
        };
        let mut area = edge(a, b, c.x as i64, c.y as i64);
        if area == 0 {
            return;
        }
        // The real GS cannot draw a primitive wider or taller than 2047 pixels: its edge
        // arithmetic wraps and the primitive goes missing (seen on a console: a ground
        // triangle under the camera left a hole). Refuse it here, so it is noticed off-console.
        let extent = |f: fn(&Vertex) -> i32| {
            [a, b, c].iter().map(f).max().unwrap() - [a, b, c].iter().map(f).min().unwrap()
        };
        assert!(
            extent(|v| v.x) <= 2047 * 16 && extent(|v| v.y) <= 2047 * 16,
            "softgs: a triangle spans more than 2047 pixels, which the GS cannot draw; cut it smaller"
        );
        // Without Gouraud shading the whole triangle takes its last corner's colour.
        let flat = c.rgba;
        // With it, colours follow the console's own interpolation.
        let shading = gouraud.then(|| Shading::new([a, b, c]));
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

        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as i64 * 16, y as i64 * 16);
                let wc = edge(a, b, px, py);
                let wa = edge(b, c, px, py);
                let wb = edge(c, a, px, py);
                if wc + bias_ab < 0 || wa + bias_bc < 0 || wb + bias_ca < 0 {
                    continue;
                }
                let rgba = match &shading {
                    Some(shading) => shading.at(x, y),
                    None => flat,
                };
                let rgba = if textured {
                    // s/w, t/w and 1/w are blended across the triangle; dividing the first
                    // two by the third at each pixel gives the perspective-correct point of
                    // the texture. (The console's own arithmetic here is not reproduced bit
                    // for bit: a texel at the very edge of two can differ.)
                    let blend = |i: usize| {
                        (wa as f32 * a.stq[i] + wb as f32 * b.stq[i] + wc as f32 * c.stq[i])
                            / area as f32
                    };
                    let (s, t, q) = (blend(0), blend(1), blend(2));
                    let texture = self.texture;
                    // Round down, also below zero (a repeating texture continues there).
                    let floor = |v: f32| {
                        let whole = v as i32;
                        if whole as f32 > v { whole - 1 } else { whole }
                    };
                    let texel = self.texel(
                        floor(s / q * texture.width as f32),
                        floor(t / q * texture.height as f32),
                    );
                    let part = |shift: u32| {
                        (((texel >> shift & 0xFF) * (rgba >> shift & 0xFF)) >> 7).min(255)
                    };
                    part(0) | part(8) << 8 | part(16) << 16 | part(24) << 24
                } else {
                    rgba
                };
                // Depth is blended between the corners like colour is.
                let z = ((wa * a.z as i64 + wb * b.z as i64 + wc * c.z as i64) / area) as u32;
                self.put(x, y, z, rgba, blended);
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

    /// Uploads a 4x4 texture and draws it 1:1 and at double size.
    #[test]
    fn textured_sprite_copies_and_scales_texels() {
        let mut gs = gs();
        let texels: std::vec::Vec<u32> = (0..16).map(|i| 0x8000_0000 | i * 16).collect();
        let block = 12_000u64;
        let quad = |px: &[u32]| {
            px[0] as u128 | (px[1] as u128) << 32 | (px[2] as u128) << 64 | (px[3] as u128) << 96
        };
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            (block << 32 | 1 << 48) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (4u64 | 4 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            4 | 2 << 58 | 1 << 15,
        ];
        packet.extend(texels.chunks(4).map(quad));
        gs.run_packet(&packet);

        gs.write_register(gp::TEX0_1, block | 1 << 14 | 2 << 26 | 2 << 30 | 1 << 34);
        let draw = |gs: &mut SoftGs, x: u64, y: u64, size: u64| {
            gs.write_register(gp::PRIM, 6 | 1 << 4 | 1 << 8);
            gs.write_register(gp::RGBAQ, 0x8080_8080);
            gs.write_register(gp::UV, 0);
            gs.write_register(gp::XYZ2, x * 16 | (y * 16) << 16);
            gs.write_register(gp::UV, 4 * 16 | (4 * 16) << 16);
            gs.write_register(gp::XYZ2, (x + size) * 16 | ((y + size) * 16) << 16);
        };
        draw(&mut gs, 10, 10, 4);
        draw(&mut gs, 100, 100, 8);
        let fb = gs.displayed(512);
        // 1:1: pixel (10+i, 10+j) is texel (i, j).
        assert_eq!(fb[10 * 640 + 10], texels[0]);
        assert_eq!(fb[13 * 640 + 13], texels[15]);
        assert_eq!(fb[11 * 640 + 12], texels[6]);
        assert_eq!(fb[14 * 640 + 14], 0);
        // 2x: each texel covers a 2x2 block.
        assert_eq!(fb[100 * 640 + 100], texels[0]);
        assert_eq!(fb[101 * 640 + 101], texels[0]);
        assert_eq!(fb[102 * 640 + 102], texels[5]);
        assert_eq!(fb[107 * 640 + 107], texels[15]);
    }

    /// An 8-bit texture: pixels are palette numbers, the palette is a 16x16 image stored in
    /// the GS's shuffled order, and the texture and palette sit in neighbouring blocks.
    #[test]
    fn palette_texture_looks_colours_up() {
        let mut gs = gs();
        let (block, palette_block) = (12_000u64, 12_001u64);
        // An 8x8 texture (one quarter of a 16x16 block) whose pixel value is 8 * y + x + 4.
        let pixels: std::vec::Vec<u8> = (0..64).map(|i| i + 4).collect();
        // Colour n is 0x80000000 | n, placed where the GS expects it.
        let mut palette = [0u32; 256];
        for n in 0..256u32 {
            let place = match n & 0x18 {
                0x08 => n + 8,
                0x10 => n - 8,
                _ => n,
            };
            palette[place as usize] = 0x8000_0000 | n;
        }
        let quad = |px: &[u32]| {
            px[0] as u128 | (px[1] as u128) << 32 | (px[2] as u128) << 64 | (px[3] as u128) << 96
        };
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            (block << 32 | 2 << 48 | PSMT8 << 56) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (8u64 | 8 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            4 | 2 << 58,
        ];
        packet.extend(
            pixels
                .chunks(16)
                .map(|c| u128::from_le_bytes(c.try_into().unwrap())),
        );
        packet.extend([
            4 | 1 << 60 | 0xE << 64,
            (palette_block << 32 | 1 << 48) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (16u64 | 16 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            64 | 2 << 58 | 1 << 15,
        ]);
        packet.extend(palette.chunks(4).map(quad));
        gs.run_packet(&packet);

        gs.write_register(
            gp::TEX0_1,
            block
                | 2 << 14
                | PSMT8 << 20
                | 3 << 26
                | 3 << 30
                | 1 << 34
                | palette_block << 37
                | 1 << 61,
        );
        gs.write_register(gp::PRIM, 6 | 1 << 4 | 1 << 8);
        gs.write_register(gp::RGBAQ, 0x8080_8080);
        gs.write_register(gp::UV, 0);
        gs.write_register(gp::XYZ2, 10 * 16 | (10 * 16) << 16);
        gs.write_register(gp::UV, 8 * 16 | (8 * 16) << 16);
        gs.write_register(gp::XYZ2, 18 * 16 | (18 * 16) << 16);
        let fb = gs.displayed(512);
        for (x, y) in [(0, 0), (7, 0), (3, 1), (0, 2), (7, 7)] {
            assert_eq!(
                fb[(10 + y) * 640 + 10 + x],
                0x8000_0000 | (8 * y + x + 4) as u32
            );
        }
    }

    /// Measured on a console: 16 texels stretched over 96 pixels change at pixels 25, 49, 73
    /// (one later than exact division would give; 96 is not a power of two).
    #[test]
    fn enlarged_sprite_changes_texel_where_the_console_does() {
        let mut gs = gs();
        // A 16x4 texture whose texel value is its column number.
        let texels: std::vec::Vec<u32> = (0..64).map(|i| 0x8000_0000 | (i % 16)).collect();
        let block = 12_000u64;
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            (block << 32 | 1 << 48) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (16u64 | 4 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            16 | 2 << 58 | 1 << 15,
        ];
        packet.extend(texels.chunks(4).map(|px| {
            px[0] as u128 | (px[1] as u128) << 32 | (px[2] as u128) << 64 | (px[3] as u128) << 96
        }));
        gs.run_packet(&packet);
        gs.write_register(gp::TEX0_1, block | 1 << 14 | 4 << 26 | 2 << 30 | 1 << 34);
        gs.write_register(gp::PRIM, 6 | 1 << 4 | 1 << 8);
        gs.write_register(gp::RGBAQ, 0x8080_8080);
        gs.write_register(gp::UV, 0);
        gs.write_register(gp::XYZ2, 0);
        gs.write_register(gp::UV, 16 * 16 | (4 * 16) << 16);
        gs.write_register(gp::XYZ2, 96 * 16 | (4 * 16) << 16);
        let fb = gs.displayed(512);
        // Texels 0-3, 4-7, ... form four groups; find where the group changes.
        let changes: std::vec::Vec<usize> = (1..96)
            .filter(|&x| (fb[x] & 0xFF) / 4 != (fb[x - 1] & 0xFF) / 4)
            .collect();
        assert_eq!(changes, [25, 49, 73]);
    }

    /// Half-transparent white over black is mid grey; alpha 0 leaves the pixel alone.
    #[test]
    fn blending_mixes_by_source_alpha() {
        let mut gs = gs();
        gs.write_register(gp::ALPHA_1, 0x44);
        let rect = |gs: &mut SoftGs, rgba: u64, blend: u64| {
            gs.write_register(gp::PRIM, 6 | blend << 6);
            gs.write_register(gp::RGBAQ, rgba);
            gs.write_register(gp::XYZ2, 0);
            gs.write_register(gp::XYZ2, 8 * 16 | (8 * 16) << 16);
        };
        rect(&mut gs, 0x8000_0000, 0);
        rect(&mut gs, 0x40FF_FFFF, 1);
        assert_eq!(gs.displayed(512)[0], 0x407F_7F7F);
        rect(&mut gs, 0x0000_FF00, 1);
        assert_eq!(gs.displayed(512)[0] & 0x00FF_FFFF, 0x007F_7F7F);
    }

    /// A far triangle drawn after a near one must not cover it; 2D drawing ignores depth.
    #[test]
    fn depth_buffer_hides_what_is_behind() {
        let mut gs = gs();
        let zbuf = |write: u64| 400 | 0xA << 24 | (1 - write) << 32;
        let triangle = |gs: &mut SoftGs, z: u64, rgba: u64| {
            gs.write_register(gp::PRIM, 3);
            gs.write_register(gp::RGBAQ, rgba);
            for (x, y) in [(0u64, 0u64), (64, 0), (0, 64)] {
                gs.write_register(gp::XYZ2, x * 16 | (y * 16) << 16 | z << 32);
            }
        };
        // Clear depth to "far" with a sprite, as `Screen::clear` does.
        gs.write_register(gp::ZBUF_1, zbuf(1));
        gs.write_register(gp::TEST_1, 1 << 16 | 1 << 17);
        gs.write_register(gp::PRIM, 6);
        gs.write_register(gp::RGBAQ, 0x8000_0000);
        gs.write_register(gp::XYZ2, 0);
        gs.write_register(gp::XYZ2, 640 * 16 | (512 * 16) << 16);
        // 3D: near (red), then far (green) over the same pixels.
        gs.write_register(gp::TEST_1, 1 << 16 | 2 << 17);
        triangle(&mut gs, 40_000, 0x8000_00FF);
        triangle(&mut gs, 10_000, 0x8000_FF00);
        assert_eq!(gs.displayed(512)[10 * 640 + 10], 0x8000_00FF);
        // Nearer still (blue) does cover it.
        triangle(&mut gs, 50_000, 0x80FF_0000);
        assert_eq!(gs.displayed(512)[10 * 640 + 10], 0x80FF_0000);
        // 2D: depth writes off, every pixel passes.
        gs.write_register(gp::ZBUF_1, zbuf(0));
        gs.write_register(gp::TEST_1, 1 << 16 | 1 << 17);
        triangle(&mut gs, 0, 0x80FF_FFFF);
        assert_eq!(gs.displayed(512)[10 * 640 + 10], 0x80FF_FFFF);
    }

    /// Found on a real console: a packet without the end-of-packet mark draws fine but
    /// leaves the GS waiting, and the next framebuffer readback hangs.
    #[test]
    fn packet_without_end_mark_is_refused() {
        let finish = |eop: u128| {
            std::vec![
                1 | eop << 15 | 1 << 60 | 0xE << 64,
                (gp::FINISH as u128) << 64
            ]
        };
        gs().run_packet(&finish(1));
        assert!(std::panic::catch_unwind(|| gs().run_packet(&finish(0))).is_err());
    }

    #[test]
    fn unmodelled_register_panics() {
        let result = std::panic::catch_unwind(|| gs().write_register(0x0A, 0));
        assert!(result.is_err());
    }
}
