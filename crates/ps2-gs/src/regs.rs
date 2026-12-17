//! Register addresses and bit layouts. Source: ps2tek (public hardware documentation).
//!
//! Two kinds of GS registers:
//! - *privileged*: memory-mapped, written directly by the CPU (video output setup, status);
//! - *general*: written only through packets (drawing state, vertices). The constants in
//!   [`gp`] are their numbers inside a packet.
use core::ptr::{read_volatile, write_volatile};

/// A memory-mapped hardware register.
#[derive(Clone, Copy)]
pub struct Reg<T>(*mut T);

impl<T: Copy> Reg<T> {
    pub const fn at(addr: usize) -> Self {
        Self(addr as *mut T)
    }
    pub fn read(self) -> T {
        unsafe { read_volatile(self.0) }
    }
    pub fn write(self, v: T) {
        unsafe { write_volatile(self.0, v) }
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
pub const CSR_FINISH: u64 = 1 << 1;
pub const CSR_VSYNC: u64 = 1 << 3;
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
pub const CHCR_FROM_MEMORY: u32 = 1 << 0;
pub const CHCR_START: u32 = 1 << 8;

/// GS general-purpose register numbers (used inside packets).
pub mod gp {
    /// Primitive type and attributes; starts a new primitive.
    pub const PRIM: u8 = 0x00;
    /// Vertex colour.
    pub const RGBAQ: u8 = 0x01;
    /// Vertex position; writing it adds the vertex and draws when the primitive is complete.
    pub const XYZ2: u8 = 0x05;
    /// Offset added to vertex coordinates.
    pub const XYOFFSET_1: u8 = 0x18;
    /// 1 = primitive attributes come from PRIM.
    pub const PRMODECONT: u8 = 0x1A;
    /// Drawing is clipped to this rectangle.
    pub const SCISSOR_1: u8 = 0x40;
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
    /// Raises the FINISH flag in CSR when the GS reaches it.
    pub const FINISH: u8 = 0x61;
}

/// PRIM values.
pub const PRIM_TRIANGLE: u64 = 3;
pub const PRIM_SPRITE: u64 = 6;
/// PRIM bit: interpolate vertex colours (Gouraud shading).
pub const PRIM_GOURAUD: u64 = 1 << 3;
