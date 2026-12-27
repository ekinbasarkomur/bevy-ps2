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

    /// Reads one row of the picture on screen, `y` from the top: for looking at a few
    /// pixels in a frame that is timed. On the console a whole picture takes 15 ms to
    /// read, a row a 512th of that.
    pub fn row(screen: &Screen, y: u32) -> Vec<u32> {
        assert!(y < screen.height, "row {y} of {}", screen.height);
        let w = screen.width;
        #[cfg(target_arch = "mips64")]
        {
            let mut row: Vec<u32> = alloc::vec![0; w as usize];
            let address = screen.buffer_page(screen.shown()) * 32;
            let into = row.as_mut_ptr().cast();
            unsafe { ps2_sys::debug::ps2_screenshot(into, address, 0, y, w, 1, 0) };
            row
        }
        #[cfg(not(target_arch = "mips64"))]
        {
            let at = (y * w) as usize;
            crate::host::frame().0[at..at + w as usize].to_vec()
        }
    }

    /// The pixel `x` from the left and `y` from the top. Panics if `x` is not below the
    /// width or `y` not below the height. (An `x` past the width used to read from the
    /// next row without a word.)
    pub fn pixel(&self, x: u32, y: u32) -> u32 {
        // One check for both: an `x` off the side asks for a pixel that is not there.
        let at = if x < self.width {
            y as usize * self.width as usize + x as usize
        } else {
            usize::MAX
        };
        self.pixels[at]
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

#[cfg(test)]
mod tests {
    use super::*;

    fn four_by_two() -> Snapshot {
        Snapshot {
            width: 4,
            height: 2,
            pixels: (0..8).collect(),
        }
    }

    #[test]
    fn a_pixel_is_found_by_column_and_row() {
        let snapshot = four_by_two();
        assert_eq!(snapshot.pixel(0, 0), 0);
        assert_eq!(snapshot.pixel(3, 0), 3);
        assert_eq!(snapshot.pixel(0, 1), 4);
        assert_eq!(snapshot.pixel(3, 1), 7);
    }

    #[test]
    #[should_panic]
    fn a_column_past_the_width_is_not_the_next_row() {
        // (It used to be: pixel(4, 0) gave the first pixel of the second row.)
        four_by_two().pixel(4, 0);
    }

    #[test]
    #[should_panic]
    fn a_row_past_the_height_panics() {
        four_by_two().pixel(0, 2);
    }
}
