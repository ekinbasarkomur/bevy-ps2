//! Reading the framebuffer back from video memory, to check exactly what was drawn.
//!
//! On the PS2 this uses PS2SDK's `ps2_screenshot` for now (the readback path needs the VIF1
//! port and bus direction switching; to be rewritten in Rust later). On PC and web it reads
//! the software GS's video memory. The pixels and the checksum mean the same thing on all three.
use crate::Screen;
use alloc::vec::Vec;

/// A copy of the framebuffer: `width * height` pixels, 32-bit, row by row from the top.
pub struct Snapshot {
    /// Width of the picture, in pixels.
    pub width: u32,
    /// Height of the picture, in pixels.
    pub height: u32,
    /// The pixels, 32 bits each, row by row from the top.
    pub pixels: Vec<u32>,
}

impl Snapshot {
    /// Reads the picture currently on screen back from video memory.
    pub fn take(screen: &Screen) -> Self {
        let (w, h) = (screen.width, screen.height);
        // PS2: PS2SDK's routine reads video memory back, one row per transfer. It wants the
        // buffer address in units of 64 pixels (a page is 2048).
        #[cfg(target_arch = "mips64")]
        let pixels = {
            let mut pixels: Vec<u32> = alloc::vec![0; (w * h) as usize];
            let address = screen.buffer_page(screen.shown()) * 32;
            for y in 0..h {
                let row = pixels[(y * w) as usize..].as_mut_ptr();
                unsafe { ps2_sys::debug::ps2_screenshot(row.cast(), address, 0, y, w, 1, 0) };
            }
            pixels
        };
        // PC and web: copy from the software GS's video memory.
        #[cfg(not(target_arch = "mips64"))]
        let pixels: Vec<u32> = crate::host::frame().0.to_vec();
        Snapshot {
            width: w,
            height: h,
            pixels,
        }
    }

    /// The pixel `x` from the left and `y` from the top. `x` must be below the width:
    /// it is not checked, and a larger one reads from the next row. Panics past the
    /// last row.
    pub fn pixel(&self, x: u32, y: u32) -> u32 {
        self.pixels[(y * self.width + x) as usize]
    }

    /// CRC-32 (the common zlib/PNG one) over all pixels, to compare a whole picture with one number.
    pub fn crc32(&self) -> u32 {
        let mut crc = !0u32;
        for px in &self.pixels {
            for byte in px.to_le_bytes() {
                crc ^= byte as u32;
                for _ in 0..8 {
                    crc = if crc & 1 != 0 {
                        crc >> 1 ^ 0xEDB8_8320
                    } else {
                        crc >> 1
                    };
                }
            }
        }
        !crc
    }
}
