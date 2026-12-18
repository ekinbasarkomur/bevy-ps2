//! Textures: images in video memory that sprites and meshes are drawn from.
//!
//! A texture is uploaded once ([`Screen::upload`] or [`Screen::upload_indexed`]) and then
//! referred to by its [`Texture`] handle. Width and height must be powers of two.
//!
//! Two formats:
//! - **32-bit**: every pixel is R, G, B and alpha. 4 bytes a pixel.
//! - **8-bit palette**: every pixel is a number that picks one of 256 colours from the
//!   texture's own palette. 1 byte a pixel plus 1 KB for the palette: a quarter of the
//!   memory, which is why almost every PS2 game used it.
//!
//! Alpha follows the GS's convention: 0x80 is opaque and 0 is fully transparent.
//!
//! Video memory is 4 MB in total. The screen buffers come first; textures are placed after
//! them, one after another. [`Screen::free_textures`] gives all of it back at once (between
//! levels, say). Running out is a panic, the same on every platform.
use crate::regs::gp;
use crate::{Packet, Rgb, Screen};

/// A texture in video memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texture {
    /// Where it starts, in blocks of 256 bytes (the unit the GS's TBP field uses).
    block: u32,
    /// Where its palette starts, for an 8-bit texture.
    palette: Option<u32>,
    pub width: u32,
    pub height: u32,
}

/// Video memory in blocks of 256 bytes.
const VRAM_BLOCKS: u32 = 16384;
/// A page is 32 blocks. In 32-bit pixels a page is 64x32 and a block 8x8; in 8-bit pixels
/// a page is 128x64 and a block 16x16.
const PAGE_BLOCKS: u32 = 32;
/// The GS's number for the 8-bit palette format.
const PSMT8: u64 = 0x13;
/// A palette is a 16x16 image of 32-bit pixels: four blocks.
const PALETTE_BLOCKS: u32 = 4;

/// Blocks of video memory an image takes: `page` is the size of a page in its format.
///
/// Inside a page the GS does not store rows one after another. Its 32 blocks follow a
/// zigzag (block 0 top-left, 1 to its right, 2 and 3 below those, 4-7 the next 2x2 to the
/// right, and so on), so an image smaller than a page uses the blocks up to the one under
/// its bottom-right corner. Larger images take whole pages.
fn blocks_for(width: u32, height: u32, page: (u32, u32)) -> u32 {
    if width <= page.0 && height <= page.1 {
        // Column and row of the last block, 8 columns by 4 rows to a page; interleaving
        // their bits (column first) gives that block's number in the zigzag.
        let (column, row) = ((width - 1) * 8 / page.0, (height - 1) * 4 / page.1);
        let spread = |v: u32| v & 1 | (v & 2) << 1 | (v & 4) << 2;
        (spread(column) | spread(row) << 1) + 1
    } else {
        width.div_ceil(page.0) * height.div_ceil(page.1) * PAGE_BLOCKS
    }
}

impl Texture {
    /// Buffer width in units of 64 pixels (the GS's TBW field). An 8-bit texture's must be
    /// a multiple of two, because its pages are 128 pixels wide.
    fn buffer_width(&self) -> u32 {
        let units = self.width.div_ceil(64).max(1);
        if self.palette.is_some() {
            units.next_multiple_of(2)
        } else {
            units
        }
    }

    /// The TEX0 register value that selects this texture: address, buffer width, format,
    /// size as powers of two, "texture has alpha", "multiply by the vertex colour"
    /// (0x80 = unchanged), and for an 8-bit texture where its palette is and "load it".
    pub(crate) fn tex0(&self) -> u64 {
        let palette = match self.palette {
            Some(block) => PSMT8 << 20 | (block as u64) << 37 | 1 << 61,
            None => 0,
        };
        self.block as u64
            | (self.buffer_width() as u64) << 14
            | (self.width.trailing_zeros() as u64) << 26
            | (self.height.trailing_zeros() as u64) << 30
            | 1 << 34
            | palette
    }
}

impl Screen {
    /// Blocks of video memory (256 bytes each) not yet used by the screen buffers and textures.
    pub fn free_texture_blocks(&self) -> u32 {
        VRAM_BLOCKS - self.depth_blocks() - self.next_texture_block()
    }

    fn next_texture_block(&self) -> u32 {
        // Textures start after the two screen buffers (a page is 2048 pixels = 32 blocks).
        self.texture_blocks_used + self.buffer_page(2) * PAGE_BLOCKS
    }

    /// Marks every texture uploaded so far as permanent: [`Screen::free_textures`] keeps
    /// them. (The built-in font is uploaded first and kept this way.)
    pub fn keep_textures(&mut self) {
        self.texture_blocks_kept = self.texture_blocks_used;
    }

    /// Gives back the video memory of every texture uploaded since the last
    /// [`Screen::keep_textures`]. Their [`Texture`] handles must not be used afterwards:
    /// they would show whatever is uploaded next.
    pub fn free_textures(&mut self) {
        self.texture_blocks_used = self.texture_blocks_kept;
    }

    /// Takes `blocks` of video memory for a `width` x `height` image, or panics if the
    /// PS2's 4 MB cannot hold it.
    fn take_blocks(&mut self, blocks: u32, width: u32, height: u32) -> u32 {
        assert!(
            blocks <= self.free_texture_blocks(),
            "out of video memory: {width}x{height} texture needs {} KB, {} KB free of the PS2's 4 MB",
            blocks.div_ceil(4),
            self.free_texture_blocks() / 4
        );
        let start = self.next_texture_block();
        self.texture_blocks_used += blocks;
        start
    }

    fn check_size(width: u32, height: u32) {
        assert!(
            width.is_power_of_two() && height.is_power_of_two(),
            "texture size must be powers of two"
        );
        assert!(
            (4..=512).contains(&width) && height <= 512,
            "texture size must be 4..=512 by 1..=512"
        );
    }

    /// Copies a 32-bit image into video memory. `pixels` holds `width * height` pixels, row
    /// by row, each `0xAABBGGRR`.
    pub fn upload(&mut self, width: u32, height: u32, pixels: &[u32]) -> Texture {
        Self::check_size(width, height);
        assert!(
            pixels.len() == (width * height) as usize,
            "pixel count does not match the texture size"
        );
        let texture = Texture {
            block: self.take_blocks(blocks_for(width, height, (64, 32)), width, height),
            palette: None,
            width,
            height,
        };
        let mut p = Packet::new();
        // Destination: address, buffer width, 32-bit format (bits 32.., 48.., 56..).
        p.reg(
            gp::BITBLTBUF,
            (texture.block as u64) << 32 | (texture.buffer_width() as u64) << 48,
        )
        .reg(gp::TRXPOS, 0) // from (0, 0) to (0, 0)
        .reg(gp::TRXREG, width as u64 | (height as u64) << 32)
        .reg(gp::TRXDIR, 0) // 0 = from the CPU into video memory
        .image(pixels)
        .reg(gp::TEXFLUSH, 0); // the GS caches textures: tell it this memory changed
        p.send();
        texture
    }

    /// Copies an 8-bit palette image into video memory. `indices` holds `width * height`
    /// pixels, row by row, each the number of a colour in `palette` (`0xAABBGGRR` each).
    pub fn upload_indexed(
        &mut self,
        width: u32,
        height: u32,
        indices: &[u8],
        palette: &[u32; 256],
    ) -> Texture {
        Self::check_size(width, height);
        assert!(
            indices.len() == (width * height) as usize,
            "pixel count does not match the texture size"
        );
        let block = self.take_blocks(blocks_for(width, height, (128, 64)), width, height);
        let palette_block = self.take_blocks(PALETTE_BLOCKS, width, height);
        let texture = Texture {
            block,
            palette: Some(palette_block),
            width,
            height,
        };
        // The GS keeps a palette in a shuffled order: in every group of 32 colours, the
        // second and third eights change places.
        let mut shuffled = [0u32; 256];
        for (index, colour) in palette.iter().enumerate() {
            let place = match index & 0x18 {
                0x08 => index + 8,
                0x10 => index - 8,
                _ => index,
            };
            shuffled[place] = *colour;
        }
        let mut p = Packet::new();
        p.reg(
            gp::BITBLTBUF,
            (block as u64) << 32 | (texture.buffer_width() as u64) << 48 | PSMT8 << 56,
        )
        .reg(gp::TRXPOS, 0)
        .reg(gp::TRXREG, width as u64 | (height as u64) << 32)
        .reg(gp::TRXDIR, 0)
        .image_bytes(indices)
        // The palette: a 16x16 image of 32-bit pixels.
        .reg(gp::BITBLTBUF, (palette_block as u64) << 32 | 1 << 48)
        .reg(gp::TRXPOS, 0)
        .reg(gp::TRXREG, 16 | 16 << 32)
        .reg(gp::TRXDIR, 0)
        .image(&shuffled)
        .reg(gp::TEXFLUSH, 0);
        p.send();
        texture
    }

    /// Draws part of a texture as a rectangle, blended over what is already there by the
    /// texture's alpha.
    ///
    /// `dst` is the rectangle on screen as (x0, y0, x1, y1) in pixels, `src` the part of the
    /// texture as (u0, v0, u1, v1) in texels; both include the first corner and exclude the
    /// second. Each texel is multiplied by `tint` (`Rgb(128, 128, 128)` leaves it unchanged,
    /// brighter values brighten up to 2x) and its alpha by `alpha` (128 = unchanged).
    pub fn sprite(
        &self,
        p: &mut Packet,
        texture: &Texture,
        dst: (i32, i32, i32, i32),
        src: (u32, u32, u32, u32),
        tint: Rgb,
        alpha: u8,
    ) {
        self.sprites_begin(p, texture, tint, alpha);
        self.sprites_add(p, dst, src, (false, false));
    }

    /// Starts a run of sprites that share a texture, a tint and an alpha: follow it with
    /// one [`Screen::sprites_add`] for each. A run costs four register writes a sprite
    /// instead of [`Screen::sprite`]'s seven, which is what makes a screen of tiles cheap.
    /// Anything else drawn in between ends the run.
    pub fn sprites_begin(&self, p: &mut Packet, texture: &Texture, tint: Rgb, alpha: u8) {
        let color =
            tint.0 as u64 | (tint.1 as u64) << 8 | (tint.2 as u64) << 16 | (alpha as u64) << 24;
        p.reg(gp::TEX0_1, texture.tex0())
            .reg(
                gp::PRIM,
                crate::regs::PRIM_SPRITE
                    | crate::regs::PRIM_TEXTURED
                    | crate::regs::PRIM_BLEND
                    | crate::regs::PRIM_UV,
            )
            .reg(gp::RGBAQ, color | (1.0f32.to_bits() as u64) << 32);
    }

    /// One sprite of a run begun with [`Screen::sprites_begin`]; `dst` and `src` as for
    /// [`Screen::sprite`]. `flip` mirrors the picture left to right and/or top to bottom
    /// inside the same rectangle.
    pub fn sprites_add(
        &self,
        p: &mut Packet,
        dst: (i32, i32, i32, i32),
        src: (u32, u32, u32, u32),
        flip: (bool, bool),
    ) {
        let (u0, u1) = texture_span(src.0, src.2, dst.2 - dst.0, flip.0);
        let (v0, v1) = texture_span(src.1, src.3, dst.3 - dst.1, flip.1);
        p.reg(gp::UV, u0 | v0 << 16)
            .reg(gp::XYZ2, self.xyz(dst.0, dst.1))
            .reg(gp::UV, u1 | v1 << 16)
            .reg(gp::XYZ2, self.xyz(dst.2, dst.3));
    }
}

/// Texture coordinates, in 1/16 texel, for the two ends of a sprite that shows texels
/// `from..to` over `pixels` pixels.
///
/// The GS reads the texture at each pixel's top-left corner, with coordinates that come
/// out a hair too small (see `ps2-softgs`), so a pixel that should start a new texel
/// would still show the previous one. Moving the coordinates by half a pixel's worth of
/// texels makes every pixel read the texel under its centre instead, which is exact at
/// any size.
///
/// Mirrored, the coordinates run down from `to`, and the same half pixel is taken off
/// instead of added (at least 2/16, to stay clear of the texel above whichever way the
/// chip rounds). A coordinate cannot be negative, so a span that starts at texel 0 ends
/// at 0 and is a hair less steep. Past 8 times enlargement only the first pixel is
/// nudged, which keeps the picture inside its texels but can move a texel's edge by one
/// pixel. In the software model a mirrored sprite is the exact mirror of the plain one
/// up to 8 times enlargement, at whole multiples of its size.
fn texture_span(from: u32, to: u32, pixels: i32, mirrored: bool) -> (u64, u64) {
    let (texels, pixels) = (to - from, pixels.unsigned_abs().max(1));
    let centre = texels * 8 / pixels;
    if !mirrored {
        return (
            ((from * 16) as i32 + centre as i32) as u64,
            ((to * 16) as i32 + centre as i32) as u64,
        );
    }
    let (first, last) = if pixels <= texels * 8 {
        let back = centre.max(2);
        (back, back.min(from * 16))
    } else {
        (1, 0)
    };
    ((to * 16 - first) as u64, (from * 16 - last) as u64)
}
