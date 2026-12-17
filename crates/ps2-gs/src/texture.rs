//! Textures: images in video memory that sprites are drawn from.
//!
//! A texture is uploaded once ([`Screen::upload`]) and then referred to by its [`Texture`]
//! handle. Pixels are 32-bit: R, G, B and alpha, where alpha 0x80 is opaque and 0 is fully
//! transparent (the GS's convention). Width and height must be powers of two, up to 256.
//!
//! Video memory is 4 MB in total. The two screen buffers come first; textures are placed
//! after them, one after another, and are never freed (yet). Running out is a panic, the
//! same on every platform.
use crate::regs::gp;
use crate::{Packet, Rgb, Screen};

/// A texture in video memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texture {
    /// Where it starts, in blocks of 64 pixels (the unit the GS's TBP field uses).
    block: u32,
    pub width: u32,
    pub height: u32,
}

/// Video memory in blocks of 64 pixels: 4 MB / 256 bytes.
const VRAM_BLOCKS: u32 = 16384;
/// A page is 32 blocks (64x32 pixels). Textures are given whole pages: inside a page the GS
/// scatters blocks in a fixed pattern, so a partly used page cannot safely be shared.
const PAGE_BLOCKS: u32 = 32;

impl Texture {
    /// Buffer width in units of 64 pixels (the GS's TBW field); at least 1.
    fn buffer_width(&self) -> u32 {
        self.width.div_ceil(64).max(1)
    }

    /// The TEX0 register value that selects this texture: nearest-pixel sampling comes from
    /// TEX1; here: address, width, 32-bit format, size as powers of two, "texture has alpha",
    /// and "multiply by the vertex colour" (0x80 = unchanged).
    pub(crate) fn tex0(&self) -> u64 {
        self.block as u64
            | (self.buffer_width() as u64) << 14
            | (self.width.trailing_zeros() as u64) << 26
            | (self.height.trailing_zeros() as u64) << 30
            | 1 << 34
    }
}

impl Screen {
    /// Blocks of video memory not yet used by the screen buffers and textures.
    pub fn free_texture_blocks(&self) -> u32 {
        VRAM_BLOCKS - self.depth_blocks() - self.next_texture_block()
    }

    fn next_texture_block(&self) -> u32 {
        // Textures start after the two screen buffers (a page is 2048 pixels = 32 blocks).
        self.texture_blocks_used + self.buffer_page(2) * PAGE_BLOCKS
    }

    /// Copies an image into video memory. `pixels` holds `width * height` pixels, row by row.
    pub fn upload(&mut self, width: u32, height: u32, pixels: &[u32]) -> Texture {
        assert!(
            width.is_power_of_two() && height.is_power_of_two(),
            "texture size must be powers of two"
        );
        assert!(
            (4..=256).contains(&width) && height <= 256,
            "texture size must be 4..=256 by 1..=256"
        );
        assert!(
            pixels.len() == (width * height) as usize,
            "pixel count does not match the texture size"
        );
        let texture = Texture {
            block: self.next_texture_block(),
            width,
            height,
        };
        let blocks = texture.buffer_width() * height.div_ceil(32) * PAGE_BLOCKS;
        assert!(
            blocks <= self.free_texture_blocks(),
            "out of video memory: {width}x{height} texture needs {} KB, {} KB free of the PS2's 4 MB",
            blocks / 4,
            self.free_texture_blocks() / 4
        );
        self.texture_blocks_used += blocks;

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
        let color =
            tint.0 as u64 | (tint.1 as u64) << 8 | (tint.2 as u64) << 16 | (alpha as u64) << 24;
        // Texture coordinates are in 1/16 texel. The GS reads the texture at each pixel's
        // top-left corner, with coordinates that come out a hair too small (see `ps2-softgs`),
        // so a pixel that should start a new texel would still show the previous one. Moving
        // the coordinates by half a pixel's worth of texels makes every pixel read the texel
        // under its centre instead, which is exact at any size.
        let centre = |texels: u32, pixels: i32| (texels * 8) as i32 / pixels.abs().max(1);
        let (cu, cv) = (
            centre(src.2 - src.0, dst.2 - dst.0),
            centre(src.3 - src.1, dst.3 - dst.1),
        );
        let uv =
            |u: u32, v: u32| ((u * 16) as i32 + cu) as u64 | (((v * 16) as i32 + cv) as u64) << 16;
        p.reg(gp::TEX0_1, texture.tex0())
            .reg(
                gp::PRIM,
                crate::regs::PRIM_SPRITE
                    | crate::regs::PRIM_TEXTURED
                    | crate::regs::PRIM_BLEND
                    | crate::regs::PRIM_UV,
            )
            .reg(gp::RGBAQ, color | (1.0f32.to_bits() as u64) << 32)
            .reg(gp::UV, uv(src.0, src.1))
            .reg(gp::XYZ2, self.xyz(dst.0, dst.1))
            .reg(gp::UV, uv(src.2, src.3))
            .reg(gp::XYZ2, self.xyz(dst.2, dst.3));
    }
}
