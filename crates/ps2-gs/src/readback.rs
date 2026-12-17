//! Reading the framebuffer back from video memory, to check exactly what was drawn.
//!
//! Uses PS2SDK's `ps2_screenshot` for now (the readback path needs the VIF1 port and bus
//! direction switching; to be rewritten in Rust later).
use crate::Screen;
use alloc::vec::Vec;

/// A copy of the framebuffer: `width * height` pixels, 32-bit, row by row from the top.
pub struct Snapshot {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

impl Snapshot {
    /// Reads the picture currently on screen back from video memory.
    pub fn take(screen: &Screen) -> Self {
        let (w, h) = (screen.width, screen.height);
        let mut pixels: Vec<u32> = alloc::vec![0; (w * h) as usize];
        // The PS2SDK routine wants the buffer address in units of 64 pixels (a page is 2048).
        let address = screen.buffer_page(screen.shown()) * 32;
        // Row by row: it handles one transfer of limited size at a time.
        for y in 0..h {
            let row = pixels[(y * w) as usize..].as_mut_ptr();
            unsafe { ps2_sys::debug::ps2_screenshot(row.cast(), address, 0, y, w, 1, 0) };
        }
        Snapshot {
            width: w,
            height: h,
            pixels,
        }
    }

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
