//! A software model of the PS2's graphics chip, the Graphics Synthesizer (GS).
//!
//! It takes the same packets a real GS receives and draws them into 4 MB of emulated video
//! memory. The PC and web builds of a game draw through this, so what they show is what the
//! console shows, and a game cannot use more video memory than a PS2 has.
//!
//! Only what `ps2-gs` uses is modelled; anything else panics with a clear message instead
//! of being silently ignored, so a game cannot rely on behaviour the model does not check.
//!
//! Implemented: flat and textured sprites (rectangles), flat, Gouraud and textured
//! triangles, alpha blending by the ALPHA register's formula (source-over, additive,
//! subtractive and the other documented settings; see `SoftGs::blend`), a 16-bit depth
//! buffer, 32-bit and 8-bit palette textures (placed in video memory block by block as on
//! the console), scissoring, the XY offset, framebuffer selection, the FINISH signal, all
//! with a 32-bit framebuffer; fog on triangles (from documentation, not measured yet: see
//! `fogged`).
//! Not yet: other pixel formats, mipmaps. Smooth (bilinear) texture sampling is there, with
//! its formula measured on a console, but it is not offered to games: it is reached only
//! when TEX1 asks for it, which nothing in `ps2-gs` or `bevy_ps2` does (see `bilinear`).
//!
//! More video memory than a console has, for experiments off-console: the model can be
//! given up to [`MAX_VRAM_WORDS`] ([`SoftGs::with_memory`]). The GS's registers cannot
//! name a place past 4 MB (a texture's address is 14 bits of 256-byte blocks, a screen
//! buffer's 9 bits of 8 KB pages: 4 MB exactly, both), so the model reads the rest of a
//! texture's address from a place no console looks at: the unused top 32 bits of an
//! "address + data" quadword (see [`SoftGs::write_register_far`]). A packet made for a
//! console has zeros there, and with 4 MB of memory the model is the console's GS.
//!
//! Accuracy, checked against framebuffer dumps from a real console: sprites are exact,
//! including textured, enlarged and blended ones. Triangle coverage is exact. Colours
//! shaded across a triangle (Gouraud) are exact: the console's own way of stepping
//! colours was worked out from 52 dumps and is reproduced bit for bit (see `Shading`).
//! The texel a textured triangle shows at each pixel follows the console's arithmetic as
//! well (see `Texturing`): the 32 dumps of `examples/texels` are reproduced bit for bit.
//! Blending is exact for every setting tried (source-over, additive, subtractive, a fixed
//! and a destination alpha, wrapping colours): `examples/blends`, see `SoftGs::blend`.
//! Not exact yet: the last bit of a texture gradient in about one triangle in twenty; a
//! triangle's texture coordinates at and below zero (see `bilinear`); depth across a
//! triangle, which has not been measured. Fog has not been measured at all: neither how
//! the chip steps a triangle's fog values nor how it rounds the mix.
#![no_std]
extern crate alloc;
#[cfg(test)]
extern crate std;
use alloc::vec;

mod bilinear;

/// Video memory of a PS2: 4 MB, as 32-bit words.
pub const VRAM_WORDS: usize = 4 * 1024 * 1024 / 4;
/// The most video memory the model takes: 64 MB, as 32-bit words. Not a hardware number:
/// a console has [`VRAM_WORDS`], and its registers reach no further.
pub const MAX_VRAM_WORDS: usize = 16 * VRAM_WORDS;

/// General-purpose register numbers (the same values `ps2-gs` puts in packets).
mod gp {
    pub const PRIM: u8 = 0x00;
    pub const RGBAQ: u8 = 0x01;
    pub const ST: u8 = 0x02;
    pub const UV: u8 = 0x03;
    pub const XYZF2: u8 = 0x04;
    pub const TEX0_1: u8 = 0x06;
    pub const CLAMP_1: u8 = 0x08;
    pub const TEX1_1: u8 = 0x14;
    pub const XYZ2: u8 = 0x05;
    pub const XYOFFSET_1: u8 = 0x18;
    pub const PRMODECONT: u8 = 0x1A;
    pub const FOGCOL: u8 = 0x3D;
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

/// The ALPHA register's value for ordinary transparency (source over destination by the
/// source's alpha).
const ALPHA_SOURCE_OVER: u64 = 0x44;
/// Blending: an alpha of `1 << BLEND_SHIFT` (0x80) counts as 1.0, and the product is
/// shifted down by this many bits, rounding towards minus infinity.
/// Measured on a console, for negative products too (`examples/blends`, 28 December
/// 2026).
const BLEND_SHIFT: u32 = 7;
/// Blending with COLCLAMP = 1: a channel stops at these two ends.
/// Measured on a console, for results above 255 and below 0 (`examples/blends`).
const BLEND_LEAST: i32 = 0;
const BLEND_MOST: i32 = 255;
/// Blending with COLCLAMP = 0: only these bits of a channel are kept (it wraps around).
/// Measured on a console (`examples/blends`).
const BLEND_WRAP: i32 = 0xFF;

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
    /// How much of the vertex's own colour is left under fog: 255 all of it, 0 none.
    fog: u8,
}

/// A colour under fog: `f` parts of the colour itself and the rest fog, per channel;
/// alpha is left as it is.
///
/// NOT MEASURED on a console. The mix is the one the open documentation of the chip
/// gives (ps2tek's GS notes, after the GS manual's description of fogging):
/// `(colour * F + fog colour * (0x100 - F)) >> 8`, applied after the texture and before
/// the alpha test and blending. Not known from measurement: whether the chip really
/// divides by 256 and cuts (PCSX2's hardware renderer mixes with F / 255 instead), so
/// with `F` = 255 a channel can come out one lower than it went in here.
fn fogged(rgba: u32, f: u32, fog_color: u32) -> u32 {
    let mix = |shift: u32| {
        (((rgba >> shift & 0xFF) * f + (fog_color >> shift & 0xFF) * (0x100 - f)) >> 8) << shift
    };
    mix(0) | mix(8) | mix(16) | (rgba & 0xFF00_0000)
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
            let gradient = |n: i64| n.signum() * (((n.abs() * m) << 14) >> s);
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

    /// What the pixels of row `y` have in common: per channel, the value at column
    /// `self.bx` of the block's reference row, moved on to this row.
    #[inline]
    fn row(&self, y: i32) -> [i64; 4] {
        let y = y as i64;
        // The row of the pair (even, odd) that comes first going away from the anchor.
        let yr = if self.down { y & !1 } else { y | 1 };
        self.channel
            .map(|[base, _, gy, _, ly]| base + gy * (yr - self.by) + ly * (y - yr))
    }

    /// The colour (R, G, B, A from the low byte) of pixel `x` of the row `row` is from.
    #[inline]
    fn at(&self, row: &[i64; 4], x: i32) -> u32 {
        let x = x as i64;
        // The block's reference pixel: third column of the block in the scan direction.
        // (`& !7`: down to a multiple of 8, for negative numbers too.)
        let xr = if self.right {
            self.start + ((x - self.start) & !7) + 2
        } else {
            self.start - ((self.start - x) & !7) - 2
        };
        let (block, along) = (xr - self.bx, x - xr);
        let mut rgba = 0;
        for (i, (&[_, gx, _, lx, _], row)) in self.channel.iter().zip(row).enumerate() {
            let v = row + gx * block + lx * along;
            rgba |= ((v >> 10).clamp(0, 255) as u32) << (8 * i);
        }
        rgba
    }
}

/// The reciprocal table of the GS's texture divider, measured on a console for all 16384
/// divisors: for the 7 bits after the leading one of a 15-bit divisor, a start value and
/// a slope. (Measured with divisors of 15 bits; that two more bits of the divisor move
/// along the slope as well was found from the perspective dumps of `examples/texels`.)
const RECIPROCAL_START: [u32; 128] = [
    131072, 130055, 129054, 128071, 127099, 126143, 125203, 124274, 123361, 122461, 121574, 120700,
    119836, 118986, 118150, 117323, 116508, 115704, 114913, 114130, 113358, 112599, 111847, 111107,
    110375, 109654, 108943, 108239, 107545, 106861, 106184, 105517, 104858, 104206, 103563, 102927,
    102300, 101680, 101067, 100463, 99865, 99273, 98689, 98113, 97542, 96977, 96421, 95869, 95326,
    94786, 94255, 93727, 93207, 92691, 92182, 91680, 91180, 90688, 90201, 89717, 89240, 88769,
    88302, 87838, 87381, 86928, 86481, 86037, 85599, 85164, 84732, 84307, 83885, 83468, 83055,
    82646, 82241, 81839, 81442, 81049, 80659, 80275, 79892, 79513, 79138, 78766, 78398, 78033,
    77673, 77315, 76960, 76608, 76260, 75914, 75574, 75234, 74898, 74564, 74236, 73908, 73584,
    73264, 72944, 72628, 72316, 72005, 71697, 71393, 71090, 70789, 70493, 70197, 69906, 69615,
    69327, 69042, 68759, 68479, 68200, 67925, 67650, 67378, 67109, 66841, 66577, 66313, 66052,
    65793,
];
const RECIPROCAL_SLOPE: [u8; 128] = [
    254, 250, 246, 243, 239, 235, 232, 228, 225, 222, 219, 216, 212, 209, 207, 204, 201, 198, 196,
    193, 190, 188, 185, 183, 180, 178, 176, 173, 171, 169, 167, 165, 163, 161, 159, 157, 155, 153,
    151, 150, 148, 146, 144, 143, 141, 139, 138, 136, 135, 133, 132, 130, 129, 127, 126, 125, 123,
    122, 121, 119, 118, 117, 116, 114, 113, 112, 111, 110, 109, 108, 106, 105, 104, 103, 102, 101,
    100, 99, 98, 97, 96, 96, 95, 94, 93, 92, 91, 90, 90, 89, 88, 87, 86, 85, 85, 84, 83, 82, 82,
    81, 80, 80, 79, 78, 78, 77, 76, 76, 75, 74, 74, 73, 73, 72, 71, 71, 70, 70, 69, 69, 68, 67, 67,
    66, 66, 65, 65, 64,
];

/// About 2^32 / q for a 17-bit `q` with its top bit set: 17 bits, off by -1..+2. The 7
/// bits after the top one choose the straight piece, the other 9 the place along it.
fn reciprocal(q: i64) -> i64 {
    let (piece, rest) = ((q >> 9) as usize - 128, q & 511);
    (((RECIPROCAL_START[piece] as i64) << 7 | 127) - RECIPROCAL_SLOPE[piece] as i64 * rest) >> 8
}

/// How a real GS finds the texel of each pixel of a textured triangle (S T Q coordinates,
/// nearest sampling), measured on a console (bevy-ps2-research/14-texture-model.md):
/// 1. the nine numbers s/w, t/w, 1/w of the three corners get one exponent, that of the
///    largest, and are cut to whole numbers of 15 bits at it;
/// 2. from one corner (the anchor, as for colours) each is stepped with a gradient per
///    pixel across and down that has 10 fraction bits and is cut toward zero;
///    there are no blocks as there are for colours;
/// 3. at a pixel 2 fraction bits of each are kept, and of S and T at most 15 leading bits;
/// 4. S and T are multiplied by a 17-bit reciprocal of Q from a table of 128 straight pieces.
struct Texturing {
    /// The whole pixel beside the anchor, on the side away from the triangle.
    bx: i64,
    by: i64,
    /// For S, T and Q: value at (bx, by), gradient per pixel across and down (10 fraction bits).
    plane: [[i64; 3]; 3],
}

impl Texturing {
    /// Fraction bits of the gradients, and of those the ones that reach the divider.
    const FRACTION: u32 = 10;
    const KEPT: u32 = 2;
    /// Bits kept of the largest coordinate, and of the S and T that go into the divider.
    const BITS: u32 = 15;

    /// The three numbers of each corner as whole numbers: all nine divided by the same
    /// power of two, the one that leaves the largest with 15 bits, and rounded down.
    fn quantize(corners: [Vertex; 3]) -> [[i64; 3]; 3] {
        // An f32 as sign, a 24-bit whole number and the power of two it is multiplied by.
        let parts = |f: f32| {
            let bits = f.to_bits();
            let (exponent, fraction) = ((bits >> 23 & 0xFF) as i32, (bits & 0x7F_FFFF) as i64);
            let (whole, power) = if exponent == 0 {
                (fraction, -149)
            } else {
                (fraction | 1 << 23, exponent - 150)
            };
            (bits >> 31 == 1, whole, power)
        };
        // The position of the highest set bit among all nine.
        let top = corners
            .iter()
            .flat_map(|c| c.stq)
            .map(parts)
            .filter(|&(_, whole, _)| whole != 0)
            .map(|(_, whole, power)| 63 - whole.leading_zeros() as i32 + power)
            .max();
        let Some(top) = top else {
            return [[0; 3]; 3];
        };
        corners.map(|c| {
            c.stq.map(|f| {
                let (negative, whole, power) = parts(f);
                // whole * 2^power / 2^(top - 14), rounded down.
                let drop = (top - (Self::BITS as i32 - 1) - power).clamp(0, 62) as u32;
                if negative {
                    -((whole + (1 << drop) - 1) >> drop)
                } else {
                    whole >> drop
                }
            })
        })
    }

    /// Whether the gradients of a triangle of this area are the exact ones, cut; for most
    /// areas they are short by one part in 2^20 instead. Known from measurements only:
    /// exact for a power of two, and for 625, 729 or 961 times one.
    fn exact_area(area: i64) -> bool {
        let odd = area >> area.trailing_zeros();
        matches!(odd, 1 | 625 | 729 | 961)
    }

    /// `corners` in any order; the triangle must have an area.
    fn new(corners: [Vertex; 3]) -> Texturing {
        let values = Self::quantize(corners);
        // The anchor and the scan direction, as for colours (see `Shading::new`).
        let mut sorted = corners;
        sorted.sort_unstable_by_key(|v| (v.y, v.x));
        let [top, mid, bottom] = sorted;
        let left = top.y < mid.y
            && mid.y < bottom.y
            && (bottom.x - top.x) as i64 * (mid.y - top.y) as i64
                - (bottom.y - top.y) as i64 * (mid.x - top.x) as i64
                > 0;
        let right = !left;
        let at = (0..3)
            .min_by_key(|&i| {
                let v = corners[i];
                (if right { v.x } else { -v.x }, v.y)
            })
            .unwrap();
        let (i1, i2) = ((at + 1) % 3, (at + 2) % 3);
        let (anchor, p1, p2) = (corners[at], corners[i1], corners[i2]);
        let (ax, ay) = (anchor.x as i64, anchor.y as i64);
        let (e1x, e1y) = (p1.x as i64 - ax, p1.y as i64 - ay);
        let (e2x, e2y) = (p2.x as i64 - ax, p2.y as i64 - ay);
        let signed = e1x * e2y - e1y * e2x;
        let area = signed.abs();
        let flip = signed.signum();
        let exact = Self::exact_area(area);
        let down = p1.y > anchor.y || p2.y > anchor.y;
        let bx = if right { ax >> 4 } else { (ax + 15) >> 4 };
        let by = if down { ay >> 4 } else { (ay + 15) >> 4 };
        // The exact gradient, or that less one part in 2^20; cut toward zero.
        let gradient = |n: i64| {
            let mut size = (n.unsigned_abs() as u128) << (Self::FRACTION + 4);
            if !exact {
                size = (size * ((1 << 20) - 1)) >> 20;
            }
            n.signum() * (size / area as u128) as i64
        };
        let mut plane = [[0i64; 3]; 3];
        for (i, slot) in plane.iter_mut().enumerate() {
            let (d1, d2) = (values[i1][i] - values[at][i], values[i2][i] - values[at][i]);
            let gx = gradient((d1 * e2y - d2 * e1y) * flip);
            let gy = gradient((d2 * e1x - d1 * e2x) * flip);
            // From the anchor's exact place to pixel (bx, by): one sum, rounded down.
            let base = (values[at][i] << Self::FRACTION)
                + ((gx * (bx * 16 - ax) + gy * (by * 16 - ay)) >> 4);
            *slot = [base, gx, gy];
        }
        Texturing { bx, by, plane }
    }

    /// A positive number cut to its 15 leading bits.
    fn leading(value: i64) -> i64 {
        let drop = (64 - value.leading_zeros()).saturating_sub(Self::BITS);
        value >> drop << drop
    }

    /// floor(s / q * 2^size_bits) the way the chip finds it: -2048..=2047, before the
    /// texture's own clamping or wrapping.
    ///
    /// `fine` asks for that many fraction bits as well (the result is then in parts of
    /// a texel). With 0, what was measured. More than 0 is used by the unmeasured
    /// bilinear candidate only (see `bilinear`): the same product, cut later.
    fn divide(s: i64, q: i64, size_bits: u32, fine: u32) -> i32 {
        let (least, most) = (-2048 << fine, (2048 << fine) - 1);
        if q <= 0 {
            return if s >= 0 { most } else { least };
        }
        let s = s.signum() * Self::leading(s.abs());
        // Bring q's top bit to the top of 17 bits.
        let shift = Self::BITS + Self::KEPT - (64 - q.leading_zeros());
        let u = ((s << shift) * reciprocal(q << shift)) >> (30 + Self::KEPT - size_bits - fine);
        u.clamp(least as i64, most as i64) as i32
    }

    /// The texel (u, v) of pixel (x, y) for a texture of 2^width_bits by 2^height_bits,
    /// with `fine` fraction bits (0: the texel's number; see [`Texturing::divide`]).
    fn at(&self, x: i32, y: i32, width_bits: u32, height_bits: u32, fine: u32) -> (i32, i32) {
        let value = |[base, gx, gy]: [i64; 3]| {
            (base + gx * (x as i64 - self.bx) + gy * (y as i64 - self.by))
                >> (Self::FRACTION - Self::KEPT)
        };
        let [s, t, q] = self.plane.map(value);
        (
            Self::divide(s, q, width_bits, fine),
            Self::divide(t, q, height_bits, fine),
        )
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

/// Where a pixel that passed the depth test goes: its word of video memory and, if depth
/// is recorded, the word its depth is in and what that word becomes.
struct Place {
    pixel: usize,
    depth: Option<(usize, u32)>,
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
    /// The fog value of the last position written with one (XYZF2), and the fog's
    /// colour (FOGCOL: R, G, B from the low byte).
    fog: u8,
    fog_color: u32,
    /// Depth buffer: start in video memory (in pixels of 32 bits), or none set up yet.
    depth_start: Option<usize>,
    depth_write: bool,
    /// True: a pixel must be at least as near as the stored one. False: every pixel passes.
    depth_test: bool,
    /// Alpha test: pixels whose alpha is below this are not drawn at all (0 = test off).
    alpha_least: u32,
    /// The ALPHA register: how a blended pixel is mixed with the one already there.
    alpha: u64,
    /// COLCLAMP: a blended channel stops at 0 and 255 (true) or wraps around.
    color_clamp: bool,
    /// Texture coordinates outside the texture wrap around (true) or stop at its edge,
    /// across and down.
    repeat: (bool, bool),
    /// TEX1 asks for smooth sampling. Never set by `ps2-gs` or `bevy_ps2`: it is
    /// measured, but not offered to games (see `bilinear`).
    linear: bool,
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
    ///
    /// A PS2's 4 MB ([`VRAM_WORDS`]), or more for experiments: whole megabytes up to
    /// [`MAX_VRAM_WORDS`]. The screen and depth buffers stay in the first 4 MB (their
    /// registers reach no further); textures can be anywhere.
    pub fn with_memory(vram: &'static mut [u32]) -> Self {
        assert!(
            (VRAM_WORDS..=MAX_VRAM_WORDS).contains(&vram.len())
                && vram.len().is_multiple_of(1024 * 1024 / 4),
            "softgs: video memory must be 4 MB, or whole megabytes up to 64"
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
            fog: 0,
            fog_color: 0,
            depth_start: None,
            depth_write: false,
            depth_test: false,
            alpha_least: 0,
            // What `ps2-gs` sets at start-up, so that a program that never writes the
            // two registers blends as it always did here.
            alpha: ALPHA_SOURCE_OVER,
            color_clamp: true,
            repeat: (false, false),
            linear: false,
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
                                // Its top 32 bits are unused on a console; see
                                // `write_register_far`.
                                0xE => self.write_register_far(
                                    (q >> 64) as u8,
                                    q as u64,
                                    (q >> 96) as u32,
                                ),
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
                                // Packed position with fog: X, Y (16 bits each), then Z
                                // (24 bits) and the fog value (8 bits), each of which
                                // starts at bit 4 of its slot. Bit 111 as above.
                                0x4 => {
                                    self.fog = (slot(3) >> 4 & 0xFF) as u8;
                                    self.vertex(
                                        slot(0) & 0xFFFF
                                            | (slot(1) & 0xFFFF) << 16
                                            | (slot(2) >> 4 & 0xFF_FFFF) << 32,
                                        q >> 111 & 1 == 0,
                                    )
                                }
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
        self.write_register_far(register, value, 0);
    }

    /// One general-purpose register write that can name video memory past 4 MB.
    ///
    /// Not a console's: the GS's address fields are 14 bits of 256-byte blocks, which is
    /// 4 MB and no more. `far` holds the bits above those 14, for the two registers that
    /// name a texture: its low half continues the texture's address (TBP0 of TEX0, DBP of
    /// BITBLTBUF), its high half the palette's (CBP of TEX0). In a packet it is the top 32
    /// bits of the "address + data" quadword, which a console ignores and a program built
    /// for one leaves at zero.
    pub fn write_register_far(&mut self, register: u8, value: u64, far: u32) {
        let far_block = (far as usize & 0xFFFF) << 14;
        let far_palette = (far as usize >> 16) << 14;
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
                        block: (value & 0x3FFF) as usize | far_block,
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
                        block: (value >> 37 & 0x3FFF) as usize | far_palette,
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
            gp::TEX1_1 => {
                assert!(
                    value >> 2 & 7 == 0 && value >> 6 & 7 <= 1,
                    "softgs: mipmaps are not modelled"
                );
                // 0, what `ps2-gs` writes, is nearest-pixel sampling: the measured path.
                // Anything that asks for smoothing gets the smooth formula.
                self.linear = bilinear::CANDIDATE.linear(value);
            }
            gp::CLAMP_1 => {
                assert!(
                    value & 0b1010 == 0,
                    "softgs: only repeating and clamped texture coordinates are modelled"
                );
                self.repeat = (value & 1 == 0, value >> 2 & 1 == 0);
            }
            gp::ALPHA_1 => {
                // Four 2-bit selectors; the value 3 is "reserved" in each of them.
                assert!(
                    (0..4).all(|field| value >> (2 * field) & 3 != 3),
                    "softgs: ALPHA selects a reserved input (3)"
                );
                self.alpha = value;
            }
            gp::TEXFLUSH => {}
            gp::BITBLTBUF => {
                let format = value >> 56 & 0x3F;
                assert!(
                    format == PSMCT32 || format == PSMT8,
                    "softgs: only 32-bit and 8-bit image uploads are modelled"
                );
                self.transfer.buffer = Buffer {
                    block: (value >> 32 & 0x3FFF) as usize | far_block,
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
            // Position with fog: Z has 24 bits here, and the top byte is the fog value.
            gp::XYZF2 => {
                self.fog = (value >> 56) as u8;
                self.vertex(value & 0x00FF_FFFF_FFFF_FFFF, true);
            }
            gp::FOGCOL => self.fog_color = value as u32 & 0xFF_FFFF,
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
            gp::COLCLAMP => self.color_clamp = value & 1 == 1,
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
            fog: self.fog,
        };
        self.queue[self.queued] = v;
        self.queued += 1;
        let gouraud = self.prim >> 3 & 1 == 1;
        let textured = self.prim >> 4 & 1 == 1;
        let blended = self.prim >> 6 & 1 == 1;
        let fogged = self.prim >> 5 & 1 == 1;
        assert!(
            self.prim >> 7 & 1 == 0,
            "softgs: antialiasing is not modelled"
        );
        assert!(
            !fogged || self.prim & 7 == 3,
            "softgs: fog is modelled on triangles only"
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
                    self.triangle(a, b, c, gouraud, textured, blended, fogged);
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

    /// A blended pixel: `source` mixed with `under`, the pixel already there, as the ALPHA
    /// register says. Per colour channel the chip computes
    ///
    /// ```text
    /// ((A - B) * C >> 7) + D
    /// ```
    ///
    /// where the register's four 2-bit fields choose the inputs: A, B and D each from the
    /// source colour (0), the destination colour (1) or zero (2); C from the source's
    /// alpha (0), the destination's alpha (1) or the register's own FIX byte (2). An
    /// alpha of 0x80 is 1.0, and one above it is more than 1.0 (up to almost 2). The
    /// result stops at 0 and 255 with COLCLAMP = 1 and keeps its low 8 bits (wraps
    /// around) with COLCLAMP = 0. The alpha written is the source's.
    ///
    /// Three settings are used by `ps2-gs`:
    /// - 0x44, source-over: `(Cs - Cd) * As + Cd`. MEASURED on a console (blended
    ///   sprites are reproduced exactly).
    /// - 0x48, additive: `(Cs - 0) * As + Cd`.
    /// - 0x42, subtractive: `(0 - Cs) * As + Cd`.
    ///
    /// The formula came from the public GS documentation (ps2tek, and what open-source
    /// emulators do) and was MEASURED on a console on 28 December 2026: `examples/blends`
    /// drew 14 grids of 512 cells there, and not one differs. That covers these settings,
    /// a fixed and a destination alpha, which way a negative product is rounded by the
    /// shift (down), where a result above 255 or below 0 stops, and the wrapping. The
    /// grids are rectangles; a triangle's pixel is blended by the same code here.
    fn blend(&self, source: u32, under: u32) -> u32 {
        let channel = |rgba: u32, shift: u32| (rgba >> shift & 0xFF) as i32;
        let select = |field: u32| self.alpha >> (2 * field) & 3;
        let (a, b, c, d) = (select(0), select(1), select(2), select(3));
        let factor = match c {
            0 => channel(source, 24),
            1 => channel(under, 24),
            _ => (self.alpha >> 32 & 0xFF) as i32,
        };
        let mix = |shift: u32| {
            let input = |selector: u64| match selector {
                0 => channel(source, shift),
                1 => channel(under, shift),
                _ => 0,
            };
            let value = (((input(a) - input(b)) * factor) >> BLEND_SHIFT) + input(d);
            if self.color_clamp {
                value.clamp(BLEND_LEAST, BLEND_MOST) as u32
            } else {
                (value & BLEND_WRAP) as u32
            }
        };
        mix(0) | mix(8) << 8 | mix(16) << 16 | (source & 0xFF00_0000)
    }

    /// Whether a pixel at this depth passes the depth test: if so, where it goes.
    #[inline]
    fn passes(&self, x: i32, y: i32, z: u32) -> Option<Place> {
        let position = y as usize * self.frame_width + x as usize;
        let pixel = self.frame_page * 2048 + position;
        if let Some(start) = self
            .depth_start
            .filter(|_| self.depth_test || self.depth_write)
        {
            // 16-bit depths, two to a 32-bit word of video memory.
            let (word, shift) = (start + position / 2, (position % 2 * 16) as u32);
            let stored = *self.vram.get(word)?;
            let z = z.min(0xFFFF);
            if self.depth_test && z < (stored >> shift & 0xFFFF) {
                return None;
            }
            let depth = stored & !(0xFFFF << shift) | z << shift;
            Some(Place {
                pixel,
                depth: self.depth_write.then_some((word, depth)),
            })
        } else {
            assert!(
                !self.depth_test,
                "softgs: depth test without a depth buffer"
            );
            Some(Place { pixel, depth: None })
        }
    }

    /// Draws one pixel that has passed the depth test, if it passes the alpha test too,
    /// and records its depth. With `blended`, it is mixed with the pixel already there
    /// (see [`SoftGs::blend`]).
    #[inline]
    fn write(&mut self, place: Place, rgba: u32, blended: bool) {
        if rgba >> 24 < self.alpha_least {
            return;
        }
        if let Some((word, depth)) = place.depth {
            self.vram[word] = depth;
        }
        if let Some(under) = self.vram.get(place.pixel).copied() {
            self.vram[place.pixel] = if blended {
                self.blend(rgba, under)
            } else {
                rgba
            };
        }
    }

    /// Records one depth for the pixels `x0..=x1` of row `y`: what [`SoftGs::put`] does to
    /// each, two pixels at a time where it can.
    fn fill_depth(&mut self, start: usize, x0: i32, x1: i32, y: i32, z: u32) {
        let z = z.min(0xFFFF);
        let row = y as usize * self.frame_width;
        let (mut at, end) = (row + x0 as usize, row + x1 as usize + 1);
        while at < end {
            let Some(word) = self.vram.get_mut(start + at / 2) else {
                return;
            };
            if at % 2 == 0 && at + 2 <= end {
                *word = z << 16 | z;
                at += 2;
            } else {
                let shift = (at % 2 * 16) as u32;
                *word = *word & !(0xFFFF << shift) | z << shift;
                at += 1;
            }
        }
    }

    /// The two in one: a pixel whose colour is known already.
    #[inline]
    fn put(&mut self, x: i32, y: i32, z: u32, rgba: u32, blended: bool) {
        if let Some(place) = self.passes(x, y, z) {
            self.write(place, rgba, blended);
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

    /// Four texels mixed, for a coordinate with `bilinear::FINE` fraction bits.
    /// Measured on a console, not offered to games: see `bilinear`. Each of the four is
    /// wrapped or stopped at the texture's edge on its own, and a palette texture's
    /// colours are looked up before they are mixed.
    fn smooth_texel(&self, u: i32, v: i32) -> u32 {
        let candidate = bilinear::CANDIDATE;
        let ((u, across), (v, down)) = (candidate.tap(u), candidate.tap(v));
        candidate.mix(
            [
                self.texel(u, v),
                self.texel(u + 1, v),
                self.texel(u, v + 1),
                self.texel(u + 1, v + 1),
            ],
            across,
            down,
        )
    }

    /// A rectangle between two corners: left/top edges are drawn, right/bottom edges are not.
    /// The colour is the second vertex's. With a texture, each pixel takes the texel under
    /// it, multiplied by that colour (0x80 = unchanged); with blending, the result is mixed
    /// with the pixel already there as the ALPHA register says (see [`SoftGs::blend`]).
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
        let reciprocal = |span: i32| (1i128 << 32) / span.max(1) as i128;
        let (across, down) = (reciprocal(bx - ax), reciprocal(by - ay));
        let coordinate = |from: i32, to: i32, reciprocal: i128, position: i32| {
            from + ((position as i128 * (to - from) as i128 * reciprocal) >> 32) as i32
        };
        // The same coordinate with the fraction bits the bilinear candidate wants: the
        // same product, cut later (so its whole sixteenths are `coordinate`'s).
        let fine = |from: i32, to: i32, reciprocal: i128, position: i32| {
            let more = bilinear::FINE - 4;
            (from << more)
                + ((position as i128 * (to - from) as i128 * reciprocal) >> (32 - more)) as i32
        };
        let place = self.frame_page * 2048;
        // A plain rectangle that looks at no depth (the clearing of the screen is one):
        // whole rows of one colour, and of one depth if it is recorded.
        if !textured && !blended && !self.depth_test && b.rgba >> 24 >= self.alpha_least {
            let depth = self.depth_start.filter(|_| self.depth_write);
            for y in y0..=y1 {
                if x0 > x1 {
                    break;
                }
                if let Some(start) = depth {
                    self.fill_depth(start, x0, x1, y, b.z);
                }
                let row = place + y as usize * self.frame_width;
                let end = (row + x1 as usize + 1).min(self.vram.len());
                if let Some(row) = self.vram.get_mut(row + x0 as usize..end) {
                    row.fill(b.rgba);
                }
            }
            return;
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let mut rgba = b.rgba;
                if textured {
                    // Texture coordinate at this pixel's sample point, in 1/16 texel, then
                    // the texel it falls in.
                    let texel = if self.linear {
                        // Measured, not offered to games (see `bilinear`).
                        self.smooth_texel(
                            fine(au, bu, across, x * 16 - ax),
                            fine(av, bv, down, y * 16 - ay),
                        )
                    } else {
                        let u = coordinate(au, bu, across, x * 16 - ax);
                        let v = coordinate(av, bv, down, y * 16 - ay);
                        self.texel(u >> 4, v >> 4)
                    };
                    let modulate = |shift: u32| {
                        ((channel(texel, shift) * channel(b.rgba, shift)) >> 7).min(255) as u32
                    };
                    rgba = modulate(0) | modulate(8) << 8 | modulate(16) << 16 | modulate(24) << 24;
                }
                self.put(x, y, b.z, rgba, blended);
            }
        }
    }

    /// A triangle, with colours blended between the corners when `gouraud` is set, and
    /// mixed with the fog's colour by the corners' fog values when `fog` is.
    #[allow(clippy::too_many_arguments)]
    fn triangle(
        &mut self,
        a: Vertex,
        b: Vertex,
        c: Vertex,
        gouraud: bool,
        textured: bool,
        blended: bool,
        fog: bool,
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
        // Texture coordinates follow the console's own arithmetic too.
        let texturing = textured.then(|| Texturing::new([a, b, c]));
        // The fog value is stepped across the triangle the way a colour channel is.
        // AN ASSUMPTION, to be measured on a console: the chip may well step it with a
        // precision of its own. (It is stepped whether or not the colours are.)
        let fog = fog.then(|| {
            let as_colour = |v: Vertex| Vertex {
                rgba: v.fog as u32,
                ..v
            };
            Shading::new([as_colour(a), as_colour(b), as_colour(c)])
        });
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

        // Going one pixel to the right adds this much to each of the three (`edge` with x
        // 16 further on), and to the depth's sum of products below.
        let across = |p: Vertex, q: Vertex| -((q.y - p.y) as i64) * 16;
        let (step_c, step_a, step_b) = (across(a, b), across(b, c), across(c, a));
        let (az, bz, cz) = (a.z as i64, b.z as i64, c.z as i64);
        let step_z = step_a * az + step_b * bz + step_c * cz;
        let (step_z, step_rest) = (step_z.div_euclid(area), step_z.rem_euclid(area));
        let texture = self.texture;
        let bits = (
            texture.width.trailing_zeros(),
            texture.height.trailing_zeros(),
        );
        for y in y0..=y1 {
            let (px, py) = (x0 as i64 * 16, y as i64 * 16);
            let wc = edge(a, b, px, py);
            let wa = edge(b, c, px, py);
            let wb = edge(c, a, px, py);
            // The pixels of this row that are inside all three edges: one stretch, found
            // by dividing instead of by asking each pixel of the row.
            let (mut first, mut last) = (0, (x1 - x0) as i64);
            for (value, step) in [
                (wc + bias_ab, step_c),
                (wa + bias_bc, step_a),
                (wb + bias_ca, step_b),
            ] {
                if step > 0 {
                    if value < 0 {
                        first = first.max((-value + step - 1) / step);
                    }
                } else if value < 0 {
                    last = -1;
                } else if step < 0 {
                    last = last.min(value / -step);
                }
            }
            if first > last {
                continue;
            }
            // Depth is blended between the corners like colour is: a sum of products
            // divided by the area, here as a whole part and a rest that are both moved
            // on from pixel to pixel. (Inside the triangle nothing in it is negative.)
            let sum = (wa + step_a * first) * az
                + (wb + step_b * first) * bz
                + (wc + step_c * first) * cz;
            let (mut z, mut rest) = (sum.div_euclid(area), sum.rem_euclid(area));
            let shading_row = shading.as_ref().map(|shading| shading.row(y));
            let fog_row = fog.as_ref().map(|fog| fog.row(y));
            for x in x0 + first as i32..=x0 + last as i32 {
                let here = z as u32;
                (z, rest) = (z + step_z, rest + step_rest);
                if rest >= area {
                    (z, rest) = (z + 1, rest - area);
                }
                // Behind what is there: its colour need not be worked out.
                let Some(depth) = self.passes(x, y, here) else {
                    continue;
                };
                let rgba = match (&shading, &shading_row) {
                    (Some(shading), Some(row)) => shading.at(row, x),
                    _ => flat,
                };
                let rgba = if let Some(texturing) = &texturing {
                    // s/w, t/w and 1/w are stepped across the triangle and the first two
                    // divided by the third at each pixel, which gives the
                    // perspective-correct point of the texture.
                    let texel = if self.linear {
                        // Measured, not offered to games (see `bilinear`).
                        let (u, v) = texturing.at(x, y, bits.0, bits.1, bilinear::FINE);
                        self.smooth_texel(u, v)
                    } else {
                        let (u, v) = texturing.at(x, y, bits.0, bits.1, 0);
                        self.texel(u, v)
                    };
                    let part = |shift: u32| {
                        (((texel >> shift & 0xFF) * (rgba >> shift & 0xFF)) >> 7).min(255)
                    };
                    part(0) | part(8) << 8 | part(16) << 16 | part(24) << 24
                } else {
                    rgba
                };
                let rgba = match (&fog, &fog_row) {
                    (Some(fog), Some(row)) => fogged(rgba, fog.at(row, x) & 0xFF, self.fog_color),
                    _ => rgba,
                };
                self.write(depth, rgba, blended);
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
        gs.write_register(gp::XYZ2, (40 * 16) | ((40 * 16) << 16));
        gs.write_register(gp::XYZ2, (104 * 16) | ((72 * 16) << 16));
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
            gs.write_register(gp::XYZ2, (x * 16) | ((y * 16) << 16));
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
        let texels: std::vec::Vec<u32> = (0..16).map(|i| 0x8000_0000 | (i * 16)).collect();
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
            gs.write_register(gp::XYZ2, (x * 16) | ((y * 16) << 16));
            gs.write_register(gp::UV, (4 * 16) | ((4 * 16) << 16));
            gs.write_register(gp::XYZ2, ((x + size) * 16) | (((y + size) * 16) << 16));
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

    /// Uploads a 4x4 texture for the smooth-sampling tests and selects it. Only red
    /// differs: 0, 160, 32, 255 in the first row, 255, 16, 0, 0 in the second, the
    /// rest 0; alpha is 0x80 everywhere.
    fn smooth_texture(gs: &mut SoftGs) {
        let reds = [0u32, 160, 32, 255, 255, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let block = 12_000u64;
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            (block << 32 | 1 << 48) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (4u64 | 4 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            4 | 2 << 58 | 1 << 15,
        ];
        packet.extend(reds.chunks(4).map(|row| {
            (0..4).fold(0u128, |q, i| {
                q | ((0x8000_0000 | row[i]) as u128) << (32 * i)
            })
        }));
        gs.run_packet(&packet);
        gs.write_register(gp::TEX0_1, block | 1 << 14 | 2 << 26 | 2 << 30 | 1 << 34);
    }

    /// TEX1 with "linear" for enlarging and for reducing, and a fixed level of detail.
    const TEX1_LINEAR: u64 = 1 | 1 << 5 | 1 << 6;

    /// The formula for smooth sampling (measured on a console; see `bilinear`),
    /// on a sprite 16 times the texture's size: one pixel is a sixteenth of a texel, so
    /// pixel 8 looks at the middle of texel 0 and pixel 13 is 5/16 on the way to texel 1.
    #[test]
    fn candidate_smooth_sprite_mixes_four_texels() {
        let mut gs = gs();
        smooth_texture(&mut gs);
        let draw = |gs: &mut SoftGs| {
            gs.write_register(gp::PRIM, 6 | 1 << 4 | 1 << 8);
            gs.write_register(gp::RGBAQ, 0x8080_8080);
            gs.write_register(gp::UV, 0);
            gs.write_register(gp::XYZ2, (100 * 16) | ((100 * 16) << 16));
            gs.write_register(gp::UV, (4 * 16) | ((4 * 16) << 16));
            gs.write_register(gp::XYZ2, (164 * 16) | ((164 * 16) << 16));
        };
        let red = |gs: &SoftGs, x: usize, y: usize| {
            let pixel = gs.displayed(512)[(100 + y) * 640 + 100 + x];
            assert_eq!(pixel >> 8, 0x80_0000, "green, blue and alpha stay");
            pixel & 0xFF
        };
        gs.write_register(gp::TEX1_1, TEX1_LINEAR);
        gs.write_register(gp::CLAMP_1, 1 | 1 << 2);
        draw(&mut gs);
        // The middle of a texel: that texel alone.
        assert_eq!(red(&gs, 8, 8), 0);
        assert_eq!(red(&gs, 24, 8), 160);
        // 5/16 from texel 0 to texel 1: 0 + (160 * 5 >> 4) = 50.
        assert_eq!(red(&gs, 13, 8), 50);
        // 5/16 from texel 1 to texel 2: 160 + (-128 * 5 >> 4) = 120.
        assert_eq!(red(&gs, 29, 8), 120);
        // And 3/16 down: the row below gives 255 + (-239 * 5 >> 4) = 180, so
        // 50 + (130 * 3 >> 4) = 74.
        assert_eq!(red(&gs, 13, 11), 74);
        // Past the middle of the last texel the next one is the same (the edge stops).
        assert_eq!(red(&gs, 60, 8), 255);
        // Before the middle of the first one too.
        assert_eq!(red(&gs, 3, 8), 0);

        // Repeating: the next texel after the last is the first, 255 + (-255 * 4 >> 4) = 191,
        // and the one before the first is the last, 255 + (-255 * 11 >> 4) = 79.
        gs.write_register(gp::CLAMP_1, 0);
        draw(&mut gs);
        assert_eq!(red(&gs, 60, 8), 191);
        assert_eq!(red(&gs, 3, 8), 79);
        assert_eq!(red(&gs, 13, 11), 74);

        // "Linear" for reducing alone changes nothing without mipmaps (the candidate's
        // reading), and TEX1 = 0 is the measured nearest texel again.
        for nearest in [1 | 1 << 6, 0] {
            gs.write_register(gp::TEX1_1, nearest);
            draw(&mut gs);
            assert_eq!(red(&gs, 13, 8), 0);
            assert_eq!(red(&gs, 16, 8), 160);
            assert_eq!(red(&gs, 60, 8), 255);
        }
    }

    /// The same on a triangle, whose coordinates come from the measured divider with
    /// more fraction bits (where the weights come from).
    #[test]
    fn candidate_smooth_triangle_mixes_four_texels() {
        let mut gs = gs();
        smooth_texture(&mut gs);
        gs.write_register(gp::CLAMP_1, 1 | 1 << 2);
        let draw = |gs: &mut SoftGs| {
            gs.write_register(gp::PRIM, 3 | 1 << 3 | 1 << 4);
            for (x, y, s, t) in [
                (100u64, 100u64, 0.0f32, 0.0f32),
                (164, 100, 1.0, 0.0),
                (100, 164, 0.0, 1.0),
            ] {
                gs.write_register(gp::ST, s.to_bits() as u64 | (t.to_bits() as u64) << 32);
                gs.write_register(gp::RGBAQ, 0x8080_8080 | (1.0f32.to_bits() as u64) << 32);
                gs.write_register(gp::XYZ2, (x * 16) | ((y * 16) << 16));
            }
        };
        let red = |gs: &SoftGs, x: usize, y: usize| gs.displayed(512)[(100 + y) * 640 + 100 + x];
        gs.write_register(gp::TEX1_1, TEX1_LINEAR);
        draw(&mut gs);
        assert_eq!(red(&gs, 8, 8), 0x8000_0000);
        assert_eq!(red(&gs, 24, 8), 0x8000_00A0);
        assert_eq!(red(&gs, 13, 8), 0x8000_0032);
        assert_eq!(red(&gs, 29, 8), 0x8000_0078);
        assert_eq!(red(&gs, 13, 11), 0x8000_004A);
        gs.write_register(gp::TEX1_1, 0);
        draw(&mut gs);
        assert_eq!(red(&gs, 13, 8), 0x8000_0000);
        assert_eq!(red(&gs, 16, 8), 0x8000_00A0);
    }

    #[test]
    fn mipmaps_are_refused() {
        // MXL = 1, and a mipmap filter for reducing.
        for tex1 in [1u64 << 2, 2 << 6] {
            let result = std::panic::catch_unwind(|| gs().write_register(gp::TEX1_1, tex1));
            assert!(result.is_err());
        }
    }

    /// Texels of textured triangles measured on a real console with `examples/texels`
    /// (256 x 256 texture): corners as (x, y in sixteenths of a pixel, bits of s/w, t/w, 1/w),
    /// then pixels as (x, y, texel column, texel row). Several of them are not the texel an
    /// exact division would give.
    #[test]
    fn texels_of_a_textured_triangle_match_the_console() {
        type Case = (
            [(i32, i32, u32, u32, u32); 3],
            &'static [(i32, i32, i32, i32)],
        );
        let cases: [Case; 4] = [
            // C3 one to one, all at distance 3
            (
                [
                    (1600, 1600, 0x00000000, 0x00000000, 0x3eaaaaab),
                    (5696, 1600, 0x3eaaaaab, 0x00000000, 0x3eaaaaab),
                    (1600, 5696, 0x00000000, 0x3eaaaaab, 0x3eaaaaab),
                ],
                &[
                    (101, 100, 0, 0),
                    (149, 100, 49, 0),
                    (150, 100, 49, 0),
                    (100, 150, 0, 49),
                    (200, 200, 99, 99),
                ],
            ),
            // D3 small
            (
                [
                    (4800, 3200, 0x3d200000, 0x3d200000, 0x3f800000),
                    (4960, 3200, 0x3da00000, 0x3d200000, 0x3f800000),
                    (4800, 3360, 0x3d200000, 0x3da00000, 0x3f800000),
                ],
                &[(300, 200, 10, 10), (305, 203, 14, 12), (301, 208, 10, 17)],
            ),
            // C7 big, distances 0.5 3 40
            (
                [
                    (640, 480, 0x3da00000, 0x3e200000, 0x40000000),
                    (9600, 3200, 0x3ea6aaaa, 0x3d555555, 0x3eaaaaab),
                    (3200, 7680, 0x3bc00000, 0x3cc00000, 0x3ccccccd),
                ],
                &[(110, 76, 15, 20), (300, 150, 42, 23), (539, 228, 211, 38)],
            ),
            // B7 three pixels per texture point, off-grid
            (
                [
                    (803, 649, 0x3cec7fff, 0x3d11e000, 0x3f800000),
                    (9452, 1441, 0x3f3b1400, 0x3d9e4000, 0x3f800000),
                    (3365, 7534, 0x3e713400, 0x3f150500, 0x3f800000),
                ],
                &[(51, 41, 7, 9), (400, 150, 123, 41), (215, 465, 61, 147)],
            ),
        ];
        for (corners, pixels) in cases {
            let texturing = Texturing::new(corners.map(|(x, y, s, t, q)| Vertex {
                x,
                y,
                z: 0,
                rgba: 0,
                u: 0,
                v: 0,
                stq: [f32::from_bits(s), f32::from_bits(t), f32::from_bits(q)],
                fog: 0,
            }));
            for &(x, y, u, v) in pixels {
                let (got_u, got_v) = texturing.at(x, y, 8, 8, 0);
                assert_eq!(
                    (got_u.clamp(0, 255), got_v.clamp(0, 255)),
                    (u, v),
                    "pixel {x}, {y}"
                );
                // Asking for fraction bits as well (the bilinear candidate does) leaves
                // the whole part what was measured.
                for fine in 1..=bilinear::FINE {
                    let (fine_u, fine_v) = texturing.at(x, y, 8, 8, fine);
                    assert_eq!((fine_u >> fine, fine_v >> fine), (got_u, got_v));
                }
            }
        }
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
        gs.write_register(gp::XYZ2, (10 * 16) | ((10 * 16) << 16));
        gs.write_register(gp::UV, (8 * 16) | ((8 * 16) << 16));
        gs.write_register(gp::XYZ2, (18 * 16) | ((18 * 16) << 16));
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
        gs.write_register(gp::UV, (16 * 16) | ((4 * 16) << 16));
        gs.write_register(gp::XYZ2, (96 * 16) | ((4 * 16) << 16));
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
            gs.write_register(gp::XYZ2, (8 * 16) | ((8 * 16) << 16));
        };
        rect(&mut gs, 0x8000_0000, 0);
        rect(&mut gs, 0x40FF_FFFF, 1);
        assert_eq!(gs.displayed(512)[0], 0x407F_7F7F);
        rect(&mut gs, 0x0000_FF00, 1);
        assert_eq!(gs.displayed(512)[0] & 0x00FF_FFFF, 0x007F_7F7F);
    }

    /// One blended pixel: `under` is drawn solid, then `source` over it with `alpha`
    /// (the ALPHA register) and `clamp` (COLCLAMP).
    fn blended(alpha: u64, clamp: u64, under: u64, source: u64) -> u32 {
        let mut gs = gs();
        gs.write_register(gp::ALPHA_1, alpha);
        gs.write_register(gp::COLCLAMP, clamp);
        for (rgba, blend) in [(under, 0), (source, 1)] {
            gs.write_register(gp::PRIM, 6 | blend << 6);
            gs.write_register(gp::RGBAQ, rgba);
            gs.write_register(gp::XYZ2, 0);
            gs.write_register(gp::XYZ2, (8 * 16) | ((8 * 16) << 16));
        }
        gs.displayed(512)[0]
    }

    const ADD: u64 = 0x48;
    const SUBTRACT: u64 = 0x42;

    // The blend tests below pin down the documented formula, ((A - B) * C >> 7) + D.
    // Only source-over was measured on a console; the rest is from documentation.

    /// Additive: destination + source x alpha, where alpha 0x80 is 1.0.
    #[test]
    fn additive_blending_adds_the_source_times_its_alpha() {
        // Alpha 0x80: the source as it is.
        assert_eq!(blended(ADD, 1, 0x8010_2030, 0x8001_0203), 0x8011_2233);
        // Alpha 0: nothing is added; the alpha written is still the source's.
        assert_eq!(blended(ADD, 1, 0x8010_2030, 0x00FF_FFFF), 0x0010_2030);
        // Alpha 0x40: half, rounded down (0x03 * 0x40 >> 7 = 1, 0x01 * 0x40 >> 7 = 0).
        assert_eq!(blended(ADD, 1, 0x8010_2030, 0x4001_0203), 0x4010_2131);
        // Around 1.0: 0x7F is a hair less (200 * 127 >> 7 = 198), 0x81 a hair more (201).
        assert_eq!(blended(ADD, 1, 0x8000_0000, 0x7F00_00C8) & 0xFF, 198);
        assert_eq!(blended(ADD, 1, 0x8000_0000, 0x8000_00C8) & 0xFF, 200);
        assert_eq!(blended(ADD, 1, 0x8000_0000, 0x8100_00C8) & 0xFF, 201);
        // Alpha 0xFF is almost 2.0: 100 * 255 >> 7 = 199.
        assert_eq!(blended(ADD, 1, 0x8000_0000, 0xFF00_0064) & 0xFF, 199);
    }

    /// Above 255 a channel stops (COLCLAMP = 1) or wraps around (COLCLAMP = 0).
    #[test]
    fn additive_blending_stops_at_white_or_wraps() {
        // 200 + 100 = 300: stops at 255, or wraps to 300 - 256 = 44. The channels that
        // stay in range are the same either way.
        assert_eq!(blended(ADD, 1, 0x8000_10C8, 0x8000_2064), 0x8000_30FF);
        assert_eq!(blended(ADD, 0, 0x8000_10C8, 0x8000_2064), 0x8000_302C);
        // Exactly 255 is in range.
        assert_eq!(blended(ADD, 1, 0x8000_00C8, 0x8000_0037) & 0xFF, 255);
        assert_eq!(blended(ADD, 0, 0x8000_00C8, 0x8000_0037) & 0xFF, 255);
        // The most there can be: 255 + (255 * 255 >> 7) = 763, which wraps to 251.
        assert_eq!(blended(ADD, 1, 0x8000_00FF, 0xFF00_00FF) & 0xFF, 255);
        assert_eq!(blended(ADD, 0, 0x8000_00FF, 0xFF00_00FF) & 0xFF, 251);
    }

    /// Subtractive: destination - source x alpha.
    #[test]
    fn subtractive_blending_takes_the_source_away() {
        assert_eq!(blended(SUBTRACT, 1, 0x8030_2010, 0x8001_0203), 0x802F_1E0D);
        // Alpha 0: nothing is taken away.
        assert_eq!(blended(SUBTRACT, 1, 0x8030_2010, 0x00FF_FFFF), 0x0030_2010);
        // Below 0 a channel stops (COLCLAMP = 1) or wraps around (COLCLAMP = 0):
        // 16 - 32 = -16, which wraps to 240.
        assert_eq!(blended(SUBTRACT, 1, 0x8000_0010, 0x8000_0020) & 0xFF, 0);
        assert_eq!(blended(SUBTRACT, 0, 0x8000_0010, 0x8000_0020) & 0xFF, 240);
        // Exactly 0 is in range.
        assert_eq!(blended(SUBTRACT, 0, 0x8000_0020, 0x8000_0020) & 0xFF, 0);
    }

    /// The product is negative when subtracting, and the shift rounds it down, away
    /// from zero: taking half of 3 away takes 2, where adding half of 3 adds 1.
    #[test]
    fn a_negative_product_is_rounded_down() {
        assert_eq!(blended(ADD, 1, 0x8000_0064, 0x4000_0003) & 0xFF, 101);
        assert_eq!(blended(SUBTRACT, 1, 0x8000_0064, 0x4000_0003) & 0xFF, 98);
        // Alpha 0x7F and 0x81 around 1.0: -200 * 127 >> 7 = -199, -200 * 129 >> 7 = -202.
        assert_eq!(blended(SUBTRACT, 1, 0x8000_00FF, 0x7F00_00C8) & 0xFF, 56);
        assert_eq!(blended(SUBTRACT, 1, 0x8000_00FF, 0x8100_00C8) & 0xFF, 53);
        // Source-over has the same shift (this one was measured on a console):
        // (0 - 3) * 0x40 >> 7 = -2, so 3 becomes 1.
        assert_eq!(blended(0x44, 1, 0x8000_0003, 0x4000_0000) & 0xFF, 1);
    }

    /// The other inputs the register can choose: a fixed alpha, the alpha of the pixel
    /// already there, and the two colours the other way round.
    #[test]
    fn the_alpha_register_chooses_the_inputs() {
        // C = FIX (2): (Cs - 0) * FIX + Cd with FIX = 0x40, whatever the source's alpha.
        let fixed = 0x48 & !0x30 | 2 << 4 | 0x40 << 32;
        assert_eq!(blended(fixed, 1, 0x8000_0010, 0xFF00_0064) & 0xFF, 16 + 50);
        // C = destination alpha (1): the pixel already there says how much is added.
        let by_destination = 0x48 & !0x30 | 1 << 4;
        assert_eq!(
            blended(by_destination, 1, 0x4000_0010, 0xFF00_0064) & 0xFF,
            16 + 50
        );
        // A = Cd, B = Cs, C = As, D = Cs: destination over source, (Cd - Cs) * As + Cs.
        let under_over = 1;
        assert_eq!(
            blended(under_over, 1, 0x8000_00C8, 0x4000_0064) & 0xFF,
            (((200 - 100) * 0x40) >> 7) + 100
        );
        // A = B: the product is nothing and the result is D alone, here zero.
        assert_eq!(blended(2 << 6, 1, 0x80FF_FFFF, 0x80FF_FFFF), 0x8000_0000);
    }

    /// A texture's alpha times the corner's alpha is the alpha that blending uses.
    #[test]
    fn additive_blending_of_a_textured_sprite_uses_the_texture_alpha() {
        let mut gs = gs();
        // Texels: colour 100, alpha 0x80 and alpha 0x40.
        let texels = [0x8000_0064u32, 0x4000_0064, 0, 0];
        let block = 12_000u64;
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            (block << 32 | 1 << 48) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (4u64 | 1 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            1 | 2 << 58 | 1 << 15,
        ];
        packet.push(
            texels[0] as u128
                | (texels[1] as u128) << 32
                | (texels[2] as u128) << 64
                | (texels[3] as u128) << 96,
        );
        gs.run_packet(&packet);
        gs.write_register(gp::TEX0_1, (block | 1 << 14 | 2 << 26) | 1 << 34);
        gs.write_register(gp::ALPHA_1, ADD);
        // A background of 16, then the texture with the corner colour "unchanged" and
        // the corner alpha at a half (0x40).
        gs.write_register(gp::PRIM, 6);
        gs.write_register(gp::RGBAQ, 0x8000_0010);
        gs.write_register(gp::XYZ2, 0);
        gs.write_register(gp::XYZ2, (4 * 16) | (16 << 16));
        gs.write_register(gp::PRIM, 6 | 1 << 4 | 1 << 6 | 1 << 8);
        gs.write_register(gp::RGBAQ, 0x4080_8080);
        gs.write_register(gp::UV, 0);
        gs.write_register(gp::XYZ2, 0);
        gs.write_register(gp::UV, (4 * 16) | (16 << 16));
        gs.write_register(gp::XYZ2, (4 * 16) | (16 << 16));
        let fb = gs.displayed(512);
        // Alpha 0x80 * 0x40 >> 7 = 0x40: half of 100 is added. Then 0x40 * 0x40 >> 7 =
        // 0x20: a quarter. A texel with alpha 0 adds nothing.
        assert_eq!(fb[0], 0x4000_0010 + 50);
        assert_eq!(fb[1], 0x2000_0010 + 25);
        assert_eq!(fb[2], 0x0000_0010);
    }

    #[test]
    #[should_panic(expected = "ALPHA selects a reserved input")]
    fn a_reserved_blend_input_is_refused() {
        gs().write_register(gp::ALPHA_1, 3 << 4);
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
                gs.write_register(gp::XYZ2, (x * 16) | ((y * 16) << 16) | z << 32);
            }
        };
        // Clear depth to "far" with a sprite, as `Screen::clear` does.
        gs.write_register(gp::ZBUF_1, zbuf(1));
        gs.write_register(gp::TEST_1, 1 << 16 | 1 << 17);
        gs.write_register(gp::PRIM, 6);
        gs.write_register(gp::RGBAQ, 0x8000_0000);
        gs.write_register(gp::XYZ2, 0);
        gs.write_register(gp::XYZ2, (640 * 16) | ((512 * 16) << 16));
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

    /// Fog as the documentation describes it (not measured on a console): a corner's fog
    /// value says how much of its own colour is left, and the values are stepped across
    /// the triangle. Alpha is not fogged, and a triangle drawn without the fog bit is not.
    #[test]
    fn fog_mixes_towards_the_fog_colour_by_each_corners_value() {
        let mut gs = gs();
        gs.write_register(gp::FOGCOL, 0x40_80_C0);
        let triangle = |gs: &mut SoftGs, prim: u64, y: u64, f: [u64; 3]| {
            gs.write_register(gp::PRIM, prim);
            gs.write_register(gp::RGBAQ, 0x8000_00FF);
            for (i, (x, dy)) in [(0u64, 0u64), (256, 0), (0, 64)].into_iter().enumerate() {
                gs.write_register(gp::XYZF2, (x * 16) | (((y + dy) * 16) << 16) | f[i] << 56);
            }
        };
        // No fog left at all, all of it, and from none to all across 256 pixels.
        triangle(&mut gs, 3 | 1 << 3 | 1 << 5, 0, [0, 0, 0]);
        triangle(&mut gs, 3 | 1 << 3 | 1 << 5, 100, [255, 255, 255]);
        triangle(&mut gs, 3 | 1 << 3 | 1 << 5, 200, [255, 0, 255]);
        // The fog bit off: the values are ignored.
        triangle(&mut gs, 3 | 1 << 3, 300, [0, 0, 0]);
        let fb = gs.displayed(512);
        assert_eq!(fb[10 * 640 + 10], 0x8040_80C0);
        // (0xFF * 255 + 0xC0 * 1) >> 8 = 0xFE; (0x80 * 1) >> 8 = 0.
        assert_eq!(fb[110 * 640 + 10], 0x8000_00FE);
        assert_eq!(fb[310 * 640 + 10], 0x8000_00FF);
        let red = |x: usize| fb[201 * 640 + x] & 0xFF;
        assert!(red(4) > red(64) && red(64) > red(128) && red(128) > red(200));
        assert!(red(2) >= 0xFC && (0xDC..=0xE0).contains(&red(128)) && red(250) <= 0xC4);
    }

    /// The packed form of a position with fog, as the vector unit's programs send it:
    /// Z and the fog value each start at bit 4 of their slot.
    #[test]
    fn packed_position_with_fog() {
        let mut gs = gs();
        gs.write_register(gp::FOGCOL, 0x00_FF_00);
        let corner = |x: u128, y: u128, f: u128| (x * 16) | ((y * 16) << 32) | (f << 4) << 96;
        gs.run_packet(&[
            3 | 1 << 15 | 1 << 46 | (3 | 1 << 5) << 47 | 1 << 60 | 0x4 << 64,
            corner(0, 0, 128),
            corner(64, 0, 128),
            corner(0, 64, 128),
        ]);
        // (0xFF * 128) >> 8 = 0x7F.
        assert_eq!(gs.displayed(512)[10 * 640 + 10] & 0xFF_FFFF, 0x00_7F_00);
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

    /// A GS with `megabytes` of video memory, set up like [`gs`].
    fn gs_with(megabytes: usize) -> SoftGs {
        let mut gs = SoftGs::with_memory(vec![0; megabytes * 1024 * 1024 / 4].leak());
        gs.write_register(gp::FRAME_1, 10 << 16);
        gs.write_register(gp::SCISSOR_1, 639 << 16 | 511 << 48);
        gs
    }

    /// Uploads a 16x16 8-bit texture and its palette to `block` and `palette` (which may
    /// lie past 4 MB), draws it at (10, 10) and returns the pixel there.
    fn far_palette_texture(gs: &mut SoftGs, block: u64, palette: u64) -> u32 {
        // What does not fit a register's 14 bits goes in the quadword's top 32 bits.
        let write = |register: u8, value: u64, far: u64| {
            value as u128 | (register as u128) << 64 | (far as u128) << 96
        };
        let (low, far) = (|b: u64| b & 0x3FFF, |b: u64| b >> 14);
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            write(
                gp::BITBLTBUF,
                low(block) << 32 | 2 << 48 | PSMT8 << 56,
                far(block)
            ),
            write(gp::TRXPOS, 0, 0),
            write(gp::TRXREG, 16 | 16 << 32, 0),
            write(gp::TRXDIR, 0, 0),
            16 | 2 << 58,
        ];
        packet.extend([0x0707_0707_0707_0707_0707_0707_0707_0707u128; 16]);
        packet.extend([
            4 | 1 << 60 | 0xE << 64,
            write(gp::BITBLTBUF, low(palette) << 32 | 1 << 48, far(palette)),
            write(gp::TRXPOS, 0, 0),
            write(gp::TRXREG, 16 | 16 << 32, 0),
            write(gp::TRXDIR, 0, 0),
            64 | 2 << 58,
        ]);
        // Colour 7 is the one the texture uses; the others stay black.
        packet.extend((0..64).map(|q| if q == 1 { 0x80AB_CDEFu128 << 96 } else { 0 }));
        packet.extend([
            1 | 1 << 60 | 0xE << 64 | 1 << 15,
            write(
                gp::TEX0_1,
                low(block)
                    | 2 << 14
                    | PSMT8 << 20
                    | 4 << 26
                    | 4 << 30
                    | 1 << 34
                    | low(palette) << 37
                    | 1 << 61,
                far(block) | far(palette) << 16,
            ),
        ]);
        gs.run_packet(&packet);
        gs.write_register(gp::PRIM, 6 | 1 << 4 | 1 << 8);
        gs.write_register(gp::RGBAQ, 0x8080_8080);
        gs.write_register(gp::UV, 0);
        gs.write_register(gp::XYZ2, (10 * 16) | ((10 * 16) << 16));
        gs.write_register(gp::UV, (16 * 16) | ((16 * 16) << 16));
        gs.write_register(gp::XYZ2, (26 * 16) | ((26 * 16) << 16));
        gs.displayed(512)[10 * 640 + 10]
    }

    /// With more video memory than a console's, a texture and its palette past 4 MB work,
    /// and they do not land in the first 4 MB (where their 14-bit addresses alone point).
    #[test]
    fn texture_past_four_megabytes_with_more_memory() {
        let mut gs = gs_with(8);
        // Blocks 16384 + 9000 and 16384 * 2 - 4: the last four blocks of the 8 MB.
        let (block, palette) = (16384 + 9000, 2 * 16384 - 4);
        assert_eq!(far_palette_texture(&mut gs, block, palette), 0x80AB_CDEF);
        assert_eq!(gs.vram[(block as usize - 16384) * 64], 0);
        assert_eq!(gs.vram[block as usize * 64], 0x0707_0707);
        assert_eq!(gs.vram[palette as usize * 64 + 7], 0x80AB_CDEF);
    }

    /// The same packet to a GS with a console's 4 MB: there is no memory there, so nothing
    /// is stored and the texture reads as empty. Nothing wraps around into the first 4 MB.
    #[test]
    fn texture_past_four_megabytes_without_the_memory() {
        let mut gs = gs_with(4);
        assert_eq!(far_palette_texture(&mut gs, 16384 + 9000, 2 * 16384 - 4), 0);
        assert!(gs.vram[640 * 512..].iter().all(|word| *word == 0));
    }

    /// The largest memory: its last block can be named and used.
    #[test]
    fn texture_in_the_last_blocks_of_the_largest_memory() {
        let mut gs = gs_with(MAX_VRAM_WORDS * 4 / 1024 / 1024);
        let blocks = (MAX_VRAM_WORDS / 64) as u64;
        assert_eq!(
            far_palette_texture(&mut gs, blocks - 32, blocks - 36),
            0x80AB_CDEF
        );
    }

    #[test]
    #[should_panic(expected = "video memory must be 4 MB, or whole megabytes up to 64")]
    fn less_memory_than_a_console_is_refused() {
        SoftGs::with_memory(vec![0; VRAM_WORDS / 2].leak());
    }

    #[test]
    #[should_panic(expected = "video memory must be 4 MB, or whole megabytes up to 64")]
    fn more_memory_than_the_most_is_refused() {
        SoftGs::with_memory(vec![0; MAX_VRAM_WORDS + 1024 * 1024 / 4].leak());
    }

    /// Two thousand triangles and rectangles of every kind (sizes, edges across the
    /// window, textures, fog, blending, both tests), drawn by dice. The number is from the
    /// version of 28 December 2026 that asked every pixel of a triangle's box whether it is
    /// inside and worked its depth out with a division: finding a row's stretch and moving
    /// the depth along it must give the same video memory to the last bit.
    #[test]
    fn rows_give_what_pixel_by_pixel_gave() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut dice = |sides: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) % sides
        };
        let mut gs = gs();
        gs.write_register(
            gp::XYOFFSET_1,
            ((2048 - 320) * 16) | ((2048 - 256) * 16) << 32,
        );
        // A texture of 64 x 64 dice throws.
        let (block, quads) = (12_000u64, 64 * 64 / 4);
        let mut packet = std::vec![
            4 | 1 << 60 | 0xE << 64,
            (block << 32 | 1 << 48) as u128 | (gp::BITBLTBUF as u128) << 64,
            (gp::TRXPOS as u128) << 64,
            (64u64 | 64 << 32) as u128 | (gp::TRXREG as u128) << 64,
            (gp::TRXDIR as u128) << 64,
            quads | 2 << 58 | 1 << 15,
        ];
        for _ in 0..quads {
            packet.push((0..4).fold(0, |quad, _| quad << 32 | dice(1 << 32) as u128));
        }
        gs.run_packet(&packet);
        gs.write_register(gp::TEX0_1, block | 1 << 14 | 6 << 26 | 6 << 30 | 1 << 34);
        for _ in 0..2_000 {
            gs.write_register(gp::ZBUF_1, 432 | 0xA << 24 | dice(2) << 32);
            let alpha = [0, 0, 1 | 5 << 1 | dice(256) << 4][dice(3) as usize];
            gs.write_register(gp::TEST_1, 1 << 16 | (1 + dice(2)) << 17 | alpha);
            gs.write_register(gp::ALPHA_1, [0x44, 0x48, 0x42][dice(3) as usize]);
            gs.write_register(gp::FOGCOL, dice(1 << 24));
            let triangle = dice(4) != 0;
            let kind = if triangle {
                3 | dice(2) << 3 | dice(2) << 5
            } else {
                6 | 1 << 8
            };
            gs.write_register(gp::PRIM, kind | dice(2) << 4 | dice(2) << 6);
            let size = [8, 60, 400, 1_500][dice(4) as usize];
            let (left, top) = (2_700 + dice(900) - size / 2, 2_800 + dice(760) - size / 2);
            for _ in 0..if triangle { 3 } else { 2 } {
                let mut real =
                    |scale: f32, from: f32| ((dice(1_000) as f32 / scale + from).to_bits()) as u64;
                let (s, t, q) = (real(400.0, -0.6), real(400.0, -0.6), real(500.0, 0.01));
                gs.write_register(gp::ST, s | t << 32);
                gs.write_register(gp::UV, dice(1_024) | dice(1_024) << 16);
                gs.write_register(gp::RGBAQ, dice(1 << 32) | q << 32);
                let x = ((left - 1_000) * 16 + dice(size * 16)) & 0xFFFF;
                let y = ((top - 1_000) * 16 + dice(size * 16)) & 0xFFFF;
                let deepest = [1 << 16, 1 << 24][dice(2) as usize];
                let depth = dice(deepest);
                gs.write_register(gp::XYZ2, x | y << 16 | depth << 32);
            }
        }
        let sum = (gs.vram.iter()).fold(0xCBF2_9CE4_8422_2325u64, |sum, &word| {
            (sum ^ word as u64).wrapping_mul(0x100_0000_01B3)
        });
        assert_eq!(sum, 0x5F35_9272_6000_DD90, "{sum:#018x}");
    }
}
