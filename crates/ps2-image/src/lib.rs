//! Images for PS2 games.
//!
//! [`Image`] holds pixels the way the PS2's graphics chip wants them, ready to upload as a
//! texture. [`Image::from_qoi`] reads a QOI file: a small, lossless image format with a
//! public-domain specification (<https://qoiformat.org>), simple enough to decode quickly on
//! the console. Convert PNG and other formats with `tools/img2qoi.py`.
//!
//! This crate is plain logic with no platform code: the same decoder runs on the console,
//! a PC and the web. The QOI decoder and encoder here are written from the specification.
//!
//! ```
//! use ps2_image::Image;
//!
//! // A 2x1 picture: an opaque red pixel and a transparent one (alpha 0x80 is opaque).
//! let picture = Image { width: 2, height: 1, pixels: vec![0x8000_00FF, 0] };
//! let file = picture.to_qoi();
//! let back = Image::from_qoi(&file).unwrap();
//! assert_eq!(back.pixels, picture.pixels);
//! // Textures have power-of-two sides, and are at least 4 wide: the picture is padded.
//! assert_eq!(back.padded_to_power_of_two().width, 4);
//! ```
#![no_std]
extern crate alloc;
use alloc::{vec, vec::Vec};

/// An image in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// `width * height` pixels, row by row from the top. Each is `0xAABBGGRR` where alpha
    /// 0x80 is opaque and 0 is transparent (the graphics chip's convention).
    pub pixels: Vec<u32>,
}

/// Why a file could not be read as an image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The file does not start with the QOI signature.
    NotQoi,
    /// Width or height is zero or larger than [`MAX_SIDE`].
    BadSize,
    /// The file ends before all pixels are described.
    Truncated,
}

/// Largest width or height accepted. Far more than a PS2 texture can use, and it bounds the
/// memory a damaged file can make the decoder allocate.
pub const MAX_SIDE: u32 = 1024;

const SIGNATURE: &[u8; 4] = b"qoif";
const HEADER: usize = 14;
/// Every QOI file ends with these 8 bytes.
const END: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 1];

/// A pixel while decoding: 8-bit red, green, blue, alpha.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Rgba(u8, u8, u8, u8);

impl Rgba {
    /// Position in the 64-entry table of recently seen pixels.
    fn slot(self) -> usize {
        (self.0 as usize * 3 + self.1 as usize * 5 + self.2 as usize * 7 + self.3 as usize * 11)
            % 64
    }

    /// The graphics chip's pixel: alpha 0..=255 becomes 0..=128.
    fn to_gs(self) -> u32 {
        let alpha = (self.3 as u32).div_ceil(2);
        self.0 as u32 | (self.1 as u32) << 8 | (self.2 as u32) << 16 | alpha << 24
    }

    /// The inverse of [`Rgba::to_gs`] (alpha 128 → 255).
    fn from_gs(pixel: u32) -> Self {
        let alpha = ((pixel >> 24) * 2).min(255) as u8;
        Rgba(pixel as u8, (pixel >> 8) as u8, (pixel >> 16) as u8, alpha)
    }
}

impl Image {
    /// Decodes a QOI file.
    pub fn from_qoi(file: &[u8]) -> Result<Image, Error> {
        if file.len() < HEADER || &file[..4] != SIGNATURE {
            return Err(Error::NotQoi);
        }
        let word =
            |at: usize| u32::from_be_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]]);
        let (width, height) = (word(4), word(8));
        if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
            return Err(Error::BadSize);
        }

        let count = (width * height) as usize;
        let mut pixels = Vec::with_capacity(count);
        let mut seen = [Rgba(0, 0, 0, 0); 64];
        let mut px = Rgba(0, 0, 0, 255);
        let mut data = file[HEADER..].iter().copied();
        let mut next = || data.next().ok_or(Error::Truncated);

        while pixels.len() < count {
            let byte = next()?;
            let mut run = 1;
            match byte {
                // Full colour, alpha unchanged.
                0xFE => px = Rgba(next()?, next()?, next()?, px.3),
                // Full colour and alpha.
                0xFF => px = Rgba(next()?, next()?, next()?, next()?),
                // A recently seen pixel, by table position.
                0x00..=0x3F => px = seen[byte as usize],
                // A small difference from the previous pixel: 2 bits per channel, −2..=1.
                0x40..=0x7F => {
                    let d = |shift: u8| (byte >> shift & 3).wrapping_sub(2);
                    px = Rgba(
                        px.0.wrapping_add(d(4)),
                        px.1.wrapping_add(d(2)),
                        px.2.wrapping_add(d(0)),
                        px.3,
                    );
                }
                // A larger difference: green −32..=31, red and blue relative to green −8..=7.
                0x80..=0xBF => {
                    let second = next()?;
                    let dg = (byte & 0x3F).wrapping_sub(32);
                    let dr = dg.wrapping_add((second >> 4).wrapping_sub(8));
                    let db = dg.wrapping_add((second & 0xF).wrapping_sub(8));
                    px = Rgba(
                        px.0.wrapping_add(dr),
                        px.1.wrapping_add(dg),
                        px.2.wrapping_add(db),
                        px.3,
                    );
                }
                // The previous pixel repeated 1..=62 times.
                0xC0..=0xFD => run = (byte & 0x3F) as usize + 1,
            }
            seen[px.slot()] = px;
            for _ in 0..run.min(count - pixels.len()) {
                pixels.push(px.to_gs());
            }
        }
        Ok(Image {
            width,
            height,
            pixels,
        })
    }

    /// Encodes the image as a QOI file. (Alpha is stored as 0..=255, so an image read back
    /// with [`Image::from_qoi`] is identical.)
    pub fn to_qoi(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER + self.pixels.len() * 2 + END.len());
        out.extend_from_slice(SIGNATURE);
        out.extend_from_slice(&self.width.to_be_bytes());
        out.extend_from_slice(&self.height.to_be_bytes());
        out.extend_from_slice(&[4, 0]); // 4 channels, sRGB colour space

        let mut seen = [Rgba(0, 0, 0, 0); 64];
        let mut previous = Rgba(0, 0, 0, 255);
        let mut run = 0u8;
        for (i, &pixel) in self.pixels.iter().enumerate() {
            let px = Rgba::from_gs(pixel);
            if px == previous {
                run += 1;
                if run == 62 || i == self.pixels.len() - 1 {
                    out.push(0xC0 | (run - 1));
                    run = 0;
                }
                continue;
            }
            if run > 0 {
                out.push(0xC0 | (run - 1));
                run = 0;
            }
            let slot = px.slot();
            if seen[slot] == px {
                out.push(slot as u8);
            } else if px.3 != previous.3 {
                out.extend_from_slice(&[0xFF, px.0, px.1, px.2, px.3]);
            } else {
                let (dr, dg, db) = (
                    px.0.wrapping_sub(previous.0) as i8,
                    px.1.wrapping_sub(previous.1) as i8,
                    px.2.wrapping_sub(previous.2) as i8,
                );
                let (dr_dg, db_dg) = (dr.wrapping_sub(dg), db.wrapping_sub(dg));
                if (-2..=1).contains(&dr) && (-2..=1).contains(&dg) && (-2..=1).contains(&db) {
                    out.push(0x40 | ((dr + 2) as u8) << 4 | ((dg + 2) as u8) << 2 | (db + 2) as u8);
                } else if (-32..=31).contains(&dg)
                    && (-8..=7).contains(&dr_dg)
                    && (-8..=7).contains(&db_dg)
                {
                    out.extend_from_slice(&[
                        0x80 | (dg + 32) as u8,
                        ((dr_dg + 8) as u8) << 4 | (db_dg + 8) as u8,
                    ]);
                } else {
                    out.extend_from_slice(&[0xFE, px.0, px.1, px.2]);
                }
            }
            seen[slot] = px;
            previous = px;
        }
        out.extend_from_slice(&END);
        out
    }

    /// The image as palette indices plus a palette, if it has at most 256 different
    /// colours; `None` if it has more. A palette image takes a quarter of the video memory.
    pub fn indexed(&self) -> Option<(Vec<u8>, [u32; 256])> {
        // A small hash table from colour to palette index: `slots` holds index + 1.
        const SLOTS: usize = 1024;
        let mut slots = [0u16; SLOTS];
        let mut palette = [0u32; 256];
        let mut used = 0;
        let mut indices = Vec::with_capacity(self.pixels.len());
        for &pixel in &self.pixels {
            let mut slot = (pixel.wrapping_mul(0x9E37_79B1) >> 22) as usize % SLOTS;
            let index = loop {
                match slots[slot] {
                    0 => {
                        if used == 256 {
                            return None;
                        }
                        palette[used] = pixel;
                        used += 1;
                        slots[slot] = used as u16;
                        break used - 1;
                    }
                    n if palette[n as usize - 1] == pixel => break n as usize - 1,
                    _ => slot = (slot + 1) % SLOTS,
                }
            };
            indices.push(index as u8);
        }
        Some((indices, palette))
    }

    /// The same picture on a canvas whose sides are powers of two (as textures must be),
    /// with the picture in the top-left corner and transparent pixels around it.
    pub fn padded_to_power_of_two(&self) -> Image {
        let (width, height) = (
            self.width.next_power_of_two().max(4),
            self.height.next_power_of_two(),
        );
        if (width, height) == (self.width, self.height) {
            return self.clone();
        }
        let mut pixels = vec![0u32; (width * height) as usize];
        for y in 0..self.height {
            let from = (y * self.width) as usize;
            let to = (y * width) as usize;
            pixels[to..to + self.width as usize]
                .copy_from_slice(&self.pixels[from..from + self.width as usize]);
        }
        Image {
            width,
            height,
            pixels,
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    /// A picture that exercises every kind of QOI instruction: runs, small and large
    /// differences, repeats of earlier colours, and alpha changes.
    fn sample() -> Image {
        let (width, height) = (37u32, 21u32);
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let p = match (x / 6 + y / 5) % 5 {
                    0 => 0x8010_2030,                                    // flat run
                    1 => 0x8000_0000 | x | (x + y) << 8 | (2 * y) << 16, // smooth gradient
                    2 => 0x8000_0000 | ((x * 53 + y * 97) & 0xFF_FFFF),  // noise
                    3 => (x * 3 % 129) << 24 | 0x00FF_8040,              // changing alpha
                    _ => 0,                                              // transparent
                };
                pixels.push(p);
            }
        }
        Image {
            width,
            height,
            pixels,
        }
    }

    #[test]
    fn encode_then_decode_gives_the_same_picture() {
        let image = sample();
        let file = image.to_qoi();
        assert!(
            file.len() < image.pixels.len() * 4,
            "the sample should compress"
        );
        assert_eq!(Image::from_qoi(&file), Ok(image));
    }

    /// A file written by hand from the specification: 2x2 pixels using a full-colour
    /// instruction, a run, and a small difference.
    #[test]
    fn decodes_a_hand_written_file() {
        let mut file = std::vec![b'q', b'o', b'i', b'f', 0, 0, 0, 2, 0, 0, 0, 2, 4, 0];
        file.extend_from_slice(&[0xFE, 100, 150, 200]); // (100, 150, 200), opaque
        file.push(0xC0); // the same pixel once more
        file.push(0x40 | (3 << 4) | (2 << 2)); // red +1, green 0, blue −2
        file.extend_from_slice(&[0xFF, 1, 2, 3, 0]); // (1, 2, 3), transparent
        file.extend_from_slice(&END);
        let image = Image::from_qoi(&file).unwrap();
        assert_eq!(
            image.pixels,
            [0x80C8_9664, 0x80C8_9664, 0x80C6_9665, 0x0003_0201]
        );
    }

    #[test]
    fn damaged_files_are_errors_not_crashes() {
        let file = sample().to_qoi();
        assert_eq!(Image::from_qoi(b"not an image at all"), Err(Error::NotQoi));
        assert_eq!(Image::from_qoi(&file[..10]), Err(Error::NotQoi));
        assert_eq!(
            Image::from_qoi(&file[..file.len() / 2]),
            Err(Error::Truncated)
        );
        let mut huge = file.clone();
        huge[4..8].copy_from_slice(&100_000u32.to_be_bytes());
        assert_eq!(Image::from_qoi(&huge), Err(Error::BadSize));
    }

    #[test]
    fn padding_keeps_the_picture_in_the_corner() {
        let image = sample();
        let padded = image.padded_to_power_of_two();
        assert_eq!((padded.width, padded.height), (64, 32));
        assert_eq!(padded.pixels[0], image.pixels[0]);
        assert_eq!(
            padded.pixels[(20 * 64 + 36) as usize],
            image.pixels[(20 * 37 + 36) as usize]
        );
        assert_eq!(padded.pixels[37], 0);
        assert_eq!(padded.pixels[(21 * 64) as usize], 0);
    }
}
