//! Register addresses and bit layouts. Source: ps2tek (public hardware documentation).
//!
//! Two kinds of GS registers:
//! - *privileged*: memory-mapped, written directly by the CPU (video output setup, status);
//! - *general*: written only through packets (drawing state, vertices). The constants in
//!   [`gp`] are their numbers inside a packet.

/// A memory-mapped hardware register.
#[derive(Clone, Copy)]
pub struct Reg<T>(usize, core::marker::PhantomData<T>);

impl<T: Copy + Bits> Reg<T> {
    /// The register at this address.
    pub const fn at(addr: usize) -> Self {
        Self(addr, core::marker::PhantomData)
    }

    /// PS2: a volatile read of the real register.
    #[cfg(target_arch = "mips64")]
    pub fn read(self) -> T {
        unsafe { core::ptr::read_volatile(self.0 as *const T) }
    }

    /// PS2: a volatile write to the real register.
    #[cfg(target_arch = "mips64")]
    pub fn write(self, v: T) {
        unsafe { core::ptr::write_volatile(self.0 as *mut T, v) }
    }

    /// PC and web: the software GS answers. DMA and GIF registers have no state there
    /// (packets are handed over directly), so they read as idle and ignore writes.
    #[cfg(not(target_arch = "mips64"))]
    pub fn read(self) -> T {
        if self.0 >> 24 == 0x12 {
            T::from_bits(crate::host::gs().read_privileged(self.0))
        } else {
            T::from_bits(0)
        }
    }

    /// PC and web: the software GS takes writes to its own registers; others are ignored.
    #[cfg(not(target_arch = "mips64"))]
    pub fn write(self, v: T) {
        if self.0 >> 24 == 0x12 {
            crate::host::gs().write_privileged(self.0, v.bits());
        }
    }
}

/// Register contents as raw bits.
pub trait Bits {
    /// The value as the register's raw bits.
    fn bits(self) -> u64;
    /// The value these raw bits stand for.
    fn from_bits(bits: u64) -> Self;
}

impl Bits for u32 {
    fn bits(self) -> u64 {
        self as u64
    }
    fn from_bits(bits: u64) -> Self {
        bits as u32
    }
}

impl Bits for u64 {
    fn bits(self) -> u64 {
        self
    }
    fn from_bits(bits: u64) -> Self {
        bits
    }
}

// --- GS privileged registers (64-bit) ---
/// Which of the two output circuits are on, and how they are blended.
pub const PMODE: Reg<u64> = Reg::at(0x1200_0000);
/// Output circuit 2: which framebuffer to show.
pub const DISPFB2: Reg<u64> = Reg::at(0x1200_0090);
/// Output circuit 2: where on the TV and how big.
pub const DISPLAY2: Reg<u64> = Reg::at(0x1200_00A0);
/// Colour of the area outside the picture.
pub const BGCOLOR: Reg<u64> = Reg::at(0x1200_00E0);
/// Status/control. Bit 1 = FINISH seen, bit 3 = vertical sync seen (write 1 to clear), bit 9 = reset.
pub const CSR: Reg<u64> = Reg::at(0x1200_1000);
/// [`CSR`] bit 1: the GS has reached a FINISH.
pub const CSR_FINISH: u64 = 1 << 1;
/// [`CSR`] bit 3: a vertical sync has been seen. Write 1 to clear.
pub const CSR_VSYNC: u64 = 1 << 3;
/// [`CSR`] bit 9: write 1 to reset the GS.
pub const CSR_RESET: u64 = 1 << 9;

// --- GIF: the port packets enter the GS through ---
/// Write 1 to reset the GIF.
pub const GIF_CTRL: Reg<u32> = Reg::at(0x1000_3000);

// --- DMA channel 2 (memory → GIF) ---
/// Control: bit 0 = direction (1 = from memory), bit 8 = start/busy.
pub const D2_CHCR: Reg<u32> = Reg::at(0x1000_A000);
/// Address of the data.
pub const D2_MADR: Reg<u32> = Reg::at(0x1000_A010);
/// Length in quadwords (16-byte units).
pub const D2_QWC: Reg<u32> = Reg::at(0x1000_A020);
/// [`D2_CHCR`] bit 0: the transfer goes from memory to the GIF.
pub const CHCR_FROM_MEMORY: u32 = 1 << 0;
/// [`D2_CHCR`] bit 8: write 1 to start; reads 1 while the transfer is busy.
pub const CHCR_START: u32 = 1 << 8;

/// GS general-purpose register numbers (used inside packets).
pub mod gp {
    /// Primitive type and attributes; starts a new primitive.
    pub const PRIM: u8 = 0x00;
    /// Vertex colour.
    pub const RGBAQ: u8 = 0x01;
    /// Vertex texture coordinate for 3D: S and T as floats, already divided by depth.
    pub const ST: u8 = 0x02;
    /// Vertex texture coordinate, in 1/16 texel.
    pub const UV: u8 = 0x03;
    /// Vertex position with a fog value in its top byte (and 24 bits of depth); adds the
    /// vertex like XYZ2.
    pub const XYZF2: u8 = 0x04;
    /// Which texture to draw from, and how it combines with the vertex colour.
    pub const TEX0_1: u8 = 0x06;
    /// Texture wrapping (repeat or clamp).
    pub const CLAMP_1: u8 = 0x08;
    /// Texture filtering.
    pub const TEX1_1: u8 = 0x14;
    /// Vertex position; writing it adds the vertex and draws when the primitive is complete.
    pub const XYZ2: u8 = 0x05;
    /// Offset added to vertex coordinates.
    pub const XYOFFSET_1: u8 = 0x18;
    /// 1 = primitive attributes come from PRIM.
    pub const PRMODECONT: u8 = 0x1A;
    /// The colour of fog: red, green and blue from the low byte.
    pub const FOGCOL: u8 = 0x3D;
    /// Tells the GS that texture memory changed.
    pub const TEXFLUSH: u8 = 0x3F;
    /// Drawing is clipped to this rectangle.
    pub const SCISSOR_1: u8 = 0x40;
    /// How a blended pixel is mixed with the pixel already there.
    pub const ALPHA_1: u8 = 0x42;
    /// Dithering on/off.
    pub const DTHE: u8 = 0x45;
    /// Clamp colours instead of wrapping.
    pub const COLCLAMP: u8 = 0x46;
    /// Pixel tests (alpha, depth).
    pub const TEST_1: u8 = 0x47;
    /// Which framebuffer to draw into.
    pub const FRAME_1: u8 = 0x4C;
    /// Depth buffer settings.
    pub const ZBUF_1: u8 = 0x4E;
    /// Image transfer: source and destination buffers.
    pub const BITBLTBUF: u8 = 0x50;
    /// Image transfer: positions inside the buffers.
    pub const TRXPOS: u8 = 0x51;
    /// Image transfer: width and height.
    pub const TRXREG: u8 = 0x52;
    /// Image transfer: direction; writing it starts the transfer.
    pub const TRXDIR: u8 = 0x53;
    /// Raises the FINISH flag in CSR when the GS reaches it.
    pub const FINISH: u8 = 0x61;
}

/// PRIM values.
pub const PRIM_TRIANGLE: u64 = 3;
/// PRIM value: a sprite, a rectangle given by two corners.
pub const PRIM_SPRITE: u64 = 6;
/// PRIM bit: interpolate vertex colours (Gouraud shading).
pub const PRIM_GOURAUD: u64 = 1 << 3;
/// PRIM bit: draw from the current texture.
pub const PRIM_TEXTURED: u64 = 1 << 4;
/// PRIM bit: mix each pixel with the fog colour (FOGCOL) by the vertices' fog values.
pub const PRIM_FOG: u64 = 1 << 5;
/// PRIM bit: blend with the pixel already there (see ALPHA_1).
pub const PRIM_BLEND: u64 = 1 << 6;
/// PRIM bit: texture coordinates come from the UV register (texels), not from ST (0..1).
pub const PRIM_UV: u64 = 1 << 8;
/// TEST_1 value: depth test on, every pixel passes (2D drawing).
pub const TEST_ALWAYS: u64 = 1 << 16 | 1 << 17;
/// TEST_1 value: depth test on, a pixel passes if it is at least as near as the one already
/// there (larger Z = nearer).
pub const TEST_NEARER: u64 = 1 << 16 | 2 << 17;
/// ZBUF_1 format field for a 16-bit depth buffer that pairs with a 32-bit framebuffer (PSMZ16S).
pub const ZBUF_16S: u64 = 0xA << 24;
/// ZBUF_1 bit: do not write depth.
pub const ZBUF_NO_WRITE: u64 = 1 << 32;
/// ALPHA_1 holds four 2-bit selectors A, B, C, D (bits 0-1, 2-3, 4-5, 6-7) for the
/// chip's blend formula, per colour channel `((A - B) * C >> 7) + D`: A, B and D are the
/// source colour (0), the destination colour (1) or zero (2); C is the source alpha (0),
/// the destination alpha (1) or the fixed value in bits 32-39 (2). Alpha 0x80 is 1.0.
///
/// ALPHA_1 value for ordinary transparency: source over destination by source alpha,
/// `(Cs - Cd) * As + Cd`.
pub const ALPHA_SOURCE_OVER: u64 = 0x44;
/// ALPHA_1 value for additive blending (glows, fire, sparks): `(Cs - 0) * As + Cd`, the
/// source times its alpha on top of what is there.
pub const ALPHA_ADD: u64 = 2 << 2 | 1 << 6;
/// ALPHA_1 value for subtractive blending (dark smoke, shade): `(0 - Cs) * As + Cd`, the
/// source times its alpha taken away from what is there.
pub const ALPHA_SUBTRACT: u64 = 2 | 1 << 6;
/// TEST_1 bits for a cut-out: also drop every pixel whose alpha is below `least`
/// (alpha test on, "greater or equal", failing pixels change nothing).
pub const fn test_alpha_at_least(least: u8) -> u64 {
    1 | 5 << 1 | (least as u64) << 4
}
