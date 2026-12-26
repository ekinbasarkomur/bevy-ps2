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
//! them, one after another, like a stack. [`Screen::free_textures_since`] gives back what
//! was uploaded after a [`Screen::texture_mark`] (a level's textures, say), and
//! [`Screen::free_textures`] everything that is not kept. Memory comes back only from the
//! top of the stack: with 4 MB and textures of every size, holes in the middle would soon
//! be too small for anything. Running out is a panic, the same on every platform.
//!
//! A PC or web build can be started with more video memory than a PS2 has, for experiments
//! (`PS2_VRAM_MB`, `?vram=`; see [`crate::host`]). The first 4 MB are then used exactly as
//! above, and a texture that no longer fits there goes into the memory past them ([`Far`]).
//! The GS's registers cannot name a place past 4 MB, so such a texture's address is
//! completed outside them ([`Texture::far`]): only the software GS understands that.
use crate::regs::gp;
use crate::{Packet, Rgb, Screen};

/// A texture in video memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texture {
    /// Where it starts, in blocks of 256 bytes (the unit the GS's TBP field uses).
    block: u32,
    /// Where its palette starts, for an 8-bit texture.
    palette: Option<u32>,
    /// Width in texels.
    pub width: u32,
    /// Height in texels.
    pub height: u32,
}

/// A PS2's video memory in blocks of 256 bytes: all that the 14 bits of an address in a GS
/// register can name.
const VRAM_BLOCKS: u32 = 16384;

/// PC and web: the video memory past a PS2's 4 MB, when the program was started with more.
/// Textures are placed in it one after another, like in the first 4 MB.
#[cfg(not(target_arch = "mips64"))]
pub(crate) struct Far {
    /// Its size in blocks: 0 unless more video memory was asked for.
    blocks: u32,
    used: u32,
    /// How many of the used blocks [`Screen::free_textures`] leaves alone.
    kept: u32,
}

#[cfg(not(target_arch = "mips64"))]
impl Far {
    pub(crate) fn new() -> Far {
        Far {
            blocks: crate::host::vram_megabytes() * 4096 - VRAM_BLOCKS,
            used: 0,
            kept: 0,
        }
    }
}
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

/// The 14 bits of a block's number that fit a GS register. On a console that is all of it.
#[inline(always)]
fn near(block: u32) -> u64 {
    #[cfg(not(target_arch = "mips64"))]
    return (block % VRAM_BLOCKS) as u64;
    #[cfg(target_arch = "mips64")]
    return block as u64;
}

/// How much video memory textures took at some moment; see [`Screen::texture_mark`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureMark {
    used: u32,
    /// PC and web: the same for the memory past a PS2's 4 MB. Always 0 on a console.
    far: u32,
}

/// Blocks in use after giving back everything above `mark`: never more than are in use
/// (a mark from before an earlier release changes nothing), never fewer than are kept.
fn released(used: u32, kept: u32, mark: u32) -> u32 {
    mark.max(kept).min(used)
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

    /// What this texture's addresses have above the 14 bits that fit a GS register: the
    /// texture's own in the low half, its palette's in the high half. Always 0 on a console
    /// and with a console's 4 MB; see [`Packet::reg_far`].
    #[inline(always)]
    pub(crate) fn far(&self) -> u32 {
        #[cfg(not(target_arch = "mips64"))]
        return self.block >> 14 | (self.palette.unwrap_or(0) >> 14) << 16;
        #[cfg(target_arch = "mips64")]
        0
    }

    /// The TEX0 register value that selects this texture: address, buffer width, format,
    /// size as powers of two, "texture has alpha", "multiply by the vertex colour"
    /// (0x80 = unchanged), and for an 8-bit texture where its palette is and "load it".
    /// (Of an address past 4 MB only the 14 bits a register holds; the rest is in
    /// [`Texture::far`].)
    pub(crate) fn tex0(&self) -> u64 {
        let palette = match self.palette {
            Some(block) => PSMT8 << 20 | near(block) << 37 | 1 << 61,
            None => 0,
        };
        near(self.block)
            | (self.buffer_width() as u64) << 14
            | (self.width.trailing_zeros() as u64) << 26
            | (self.height.trailing_zeros() as u64) << 30
            | 1 << 34
            | palette
    }
}

/// What takes a texture's blocks from a stretch set by [`Screen::set_texture_arena`].
pub(crate) type TakeFromArena = fn(&mut Screen, u32, u32, u32) -> u32;

fn take_from_arena(screen: &mut Screen, blocks: u32, width: u32, height: u32) -> u32 {
    let Some((next, end, _)) = &mut screen.arena else {
        return 0;
    };
    assert!(
        blocks <= *end - *next,
        "out of a stretch of video memory: {width}x{height} texture needs {} KB, {} KB left (a tile's or a prop's slot: see Tiles)",
        blocks.div_ceil(4),
        (*end - *next) / 4
    );
    let start = *next;
    *next += blocks;
    start
}

impl Screen {
    /// Blocks of video memory (256 bytes each) not yet used by the screen buffers and textures.
    pub fn free_texture_blocks(&self) -> u32 {
        #[cfg(not(target_arch = "mips64"))]
        return self.near_free_blocks() + self.far.blocks - self.far.used;
        #[cfg(target_arch = "mips64")]
        self.near_free_blocks()
    }

    /// The free blocks of a PS2's 4 MB: on a console, all there is.
    fn near_free_blocks(&self) -> u32 {
        // With more video memory than a PS2's, the depth buffer's place at the top of the
        // 4 MB is kept free from the start: a 3D game loads its textures before its first
        // camera turns the depth buffer on, and textures have the room past 4 MB to go to.
        #[cfg(not(target_arch = "mips64"))]
        if self.far.blocks > 0 {
            return VRAM_BLOCKS - self.depth_pages() * PAGE_BLOCKS - self.next_texture_block();
        }
        VRAM_BLOCKS - self.depth_blocks() - self.next_texture_block()
    }

    /// All of video memory in blocks of 256 bytes: 16384 (4 MB) on a console, and on a PC
    /// and the web unless the program was started with more.
    pub fn video_memory_blocks(&self) -> u32 {
        #[cfg(not(target_arch = "mips64"))]
        return VRAM_BLOCKS + self.far.blocks;
        #[cfg(target_arch = "mips64")]
        VRAM_BLOCKS
    }

    pub(crate) fn next_texture_block(&self) -> u32 {
        // Textures start after the two screen buffers (a page is 2048 pixels = 32 blocks).
        self.texture_blocks_used + self.buffer_page(2) * PAGE_BLOCKS
    }

    /// Marks every texture uploaded so far as permanent: [`Screen::free_textures`] keeps
    /// them. (The built-in font is uploaded first and kept this way.)
    pub fn keep_textures(&mut self) {
        self.texture_blocks_kept = self.texture_blocks_used;
        #[cfg(not(target_arch = "mips64"))]
        {
            self.far.kept = self.far.used;
        }
    }

    /// Gives back the video memory of every texture uploaded since the last
    /// [`Screen::keep_textures`]. Their [`Texture`] handles must not be used afterwards:
    /// they would show whatever is uploaded next.
    pub fn free_textures(&mut self) {
        self.texture_blocks_used = self.texture_blocks_kept;
        #[cfg(not(target_arch = "mips64"))]
        {
            self.far.used = self.far.kept;
        }
    }

    /// How much video memory textures take now: hand it to
    /// [`Screen::free_textures_since`] later to give back everything uploaded in between.
    pub fn texture_mark(&self) -> TextureMark {
        TextureMark {
            used: self.texture_blocks_used,
            #[cfg(not(target_arch = "mips64"))]
            far: self.far.used,
            #[cfg(target_arch = "mips64")]
            far: 0,
        }
    }

    /// Gives back the video memory of every texture uploaded since `mark` was taken
    /// (never that of kept ones; see [`Screen::keep_textures`]). Their [`Texture`]
    /// handles must not be used afterwards: they would show whatever is uploaded next.
    pub fn free_textures_since(&mut self, mark: TextureMark) {
        self.texture_blocks_used = released(
            self.texture_blocks_used,
            self.texture_blocks_kept,
            mark.used,
        );
        #[cfg(not(target_arch = "mips64"))]
        {
            self.far.used = released(self.far.used, self.far.kept, mark.far);
        }
        #[cfg(target_arch = "mips64")]
        let _ = mark.far;
    }

    /// Takes `blocks` of video memory off the stack of textures for good (until a
    /// [`Screen::free_textures_since`] from before it) and returns the first: a stretch
    /// that [`Screen::set_texture_arena`] can later fill and empty again by itself, in
    /// any order with other stretches. Panics if the memory cannot hold it.
    pub fn reserve_texture_blocks(&mut self, blocks: u32) -> u32 {
        let arena = self.arena.take();
        let start = self.take_blocks(blocks, blocks, 1);
        self.arena = arena;
        start
    }

    /// From now on, until set to `None`, textures are uploaded into the stretch of video
    /// memory from block `next` to block `end` (one made by
    /// [`Screen::reserve_texture_blocks`]), not onto the stack. A texture that does not
    /// fit in what is left of it panics. To empty the stretch, set it again from its start.
    pub fn set_texture_arena(&mut self, arena: Option<(u32, u32)>) {
        self.arena = arena.map(|(next, end)| (next, end, take_from_arena as TakeFromArena));
    }

    /// The stretch textures are uploaded into now, if one is set: its next free block
    /// and its end.
    pub fn texture_arena(&self) -> Option<(u32, u32)> {
        self.arena.map(|(next, end, _)| (next, end))
    }

    /// Takes `blocks` of video memory for a `width` x `height` image, or panics if the
    /// PS2's 4 MB cannot hold it.
    fn take_blocks(&mut self, blocks: u32, width: u32, height: u32) -> u32 {
        if let Some((_, _, take)) = self.arena {
            return take(self, blocks, width, height);
        }
        // PC and web, started with more video memory than a PS2 has: what does not fit the
        // first 4 MB goes past them. (The two parts are not one piece: the depth buffer
        // lies between, so a texture is wholly in one or the other.)
        #[cfg(not(target_arch = "mips64"))]
        if self.far.blocks > 0 && blocks > self.near_free_blocks() {
            let megabytes = (VRAM_BLOCKS + self.far.blocks) / 4096;
            assert!(
                blocks <= self.far.blocks - self.far.used,
                "out of video memory: {width}x{height} texture needs {} KB, {} KB free in one piece of the {megabytes} MB asked for (a PS2 has 4 MB)",
                blocks.div_ceil(4),
                self.near_free_blocks().max(self.far.blocks - self.far.used) / 4
            );
            let start = VRAM_BLOCKS + self.far.used;
            self.far.used += blocks;
            return start;
        }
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
        p.reg_far(
            gp::BITBLTBUF,
            near(texture.block) << 32 | (texture.buffer_width() as u64) << 48,
            texture.block >> 14,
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
        p.reg_far(
            gp::BITBLTBUF,
            near(block) << 32 | (texture.buffer_width() as u64) << 48 | PSMT8 << 56,
            block >> 14,
        )
        .reg(gp::TRXPOS, 0)
        .reg(gp::TRXREG, width as u64 | (height as u64) << 32)
        .reg(gp::TRXDIR, 0)
        .image_bytes(indices)
        // The palette: a 16x16 image of 32-bit pixels.
        .reg_far(
            gp::BITBLTBUF,
            near(palette_block) << 32 | 1 << 48,
            palette_block >> 14,
        )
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
        p.reg_far(gp::TEX0_1, texture.tex0(), texture.far())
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

    /// Starts a run of small rectangles that each have their own colour, alpha and
    /// depth: particles. Follow it with one [`Screen::points_add`] for each. They are
    /// mixed with the picture by the mode set with [`Screen::blending`]; with a texture,
    /// each shows a part of it. Anything else drawn in between ends the run.
    ///
    /// A rectangle of the graphics chip is two corners with one depth and no
    /// perspective, so a particle costs three register writes (colour, corner, corner)
    /// and five with a texture (a texture point before each corner).
    pub fn points_begin(&self, p: &mut Packet, texture: Option<&Texture>) {
        let mut prim = crate::regs::PRIM_SPRITE | crate::regs::PRIM_BLEND;
        if let Some(texture) = texture {
            p.reg_far(gp::TEX0_1, texture.tex0(), texture.far());
            prim |= crate::regs::PRIM_TEXTURED | crate::regs::PRIM_UV;
        }
        p.reg(gp::PRIM, prim);
    }

    /// One rectangle of a run begun with [`Screen::points_begin`].
    ///
    /// `dst` is (x0, y0, x1, y1) in SIXTEENTHS of a pixel from the top-left of the
    /// screen, each between -1700 and 2300 pixels; `depth` runs from 0 (farthest) to
    /// 65535 (nearest), as for a triangle, and is tested against the depth buffer the
    /// way the current settings say. `rgba` is the colour and, in the top byte, the alpha
    /// (128 = in full); with a texture the colour multiplies the texel and 128 leaves it
    /// unchanged. `src` is the part of the texture, in texels, for a run with one.
    pub fn points_add(
        &self,
        p: &mut Packet,
        dst: (i32, i32, i32, i32),
        depth: u32,
        rgba: u32,
        src: Option<(u32, u32, u32, u32)>,
    ) {
        let ox = (crate::display::CENTER - self.width as i32 / 2) * 16;
        let oy = (crate::display::CENTER - self.height as i32 / 2) * 16;
        let corner = |x: i32, y: i32| {
            ((x + ox) as u64 & 0xFFFF)
                | ((y + oy) as u64 & 0xFFFF) << 16
                | (depth.min(0xFFFF) as u64) << 32
        };
        p.reg(gp::RGBAQ, rgba as u64 | (1.0f32.to_bits() as u64) << 32);
        match src {
            None => {
                p.reg(gp::XYZ2, corner(dst.0, dst.1))
                    .reg(gp::XYZ2, corner(dst.2, dst.3));
            }
            Some(src) => {
                let (u0, u1) = texture_span(src.0, src.2, (dst.2 - dst.0) / 16, false);
                let (v0, v1) = texture_span(src.1, src.3, (dst.3 - dst.1) / 16, false);
                p.reg(gp::UV, u0 | v0 << 16)
                    .reg(gp::XYZ2, corner(dst.0, dst.1))
                    .reg(gp::UV, u1 | v1 << 16)
                    .reg(gp::XYZ2, corner(dst.2, dst.3));
            }
        }
    }
}

impl Screen {
    /// Starts a run of sprites that stand in the 3D scene (see [`Screen::sprites_3d_add`]):
    /// each has a depth and is hidden by what is nearer. Call between
    /// [`Screen::begin_3d`] and [`Screen::begin_2d`].
    ///
    /// Every sprite is mixed over the picture by its alpha. With `cutout` its pixels
    /// below that alpha are left out and the rest write their depth, so such sprites
    /// can be drawn in any order; without, no depth is written and the sprites should
    /// come from the farthest to the nearest.
    pub fn sprites_3d_begin(&self, p: &mut Packet, texture: &Texture, cutout: Option<u8>) {
        p.reg_far(gp::TEX0_1, texture.tex0(), texture.far())
            .reg(gp::CLAMP_1, 1 | 1 << 2)
            .reg(
                gp::TEST_1,
                crate::regs::TEST_NEARER | crate::regs::test_alpha_at_least(cutout.unwrap_or(1)),
            )
            .reg(gp::ZBUF_1, self.zbuf(cutout.is_some()))
            .reg(
                gp::PRIM,
                crate::regs::PRIM_SPRITE
                    | crate::regs::PRIM_TEXTURED
                    | crate::regs::PRIM_BLEND
                    | crate::regs::PRIM_UV,
            );
    }

    /// One sprite of a run begun with [`Screen::sprites_3d_begin`]: `dst`, `src` and
    /// `flip` as for [`Screen::sprites_add`], at one `depth` all over (0 is the
    /// farthest, 65535 the nearest), with its own `tint` and `alpha` (128 = unchanged).
    ///
    /// `dst` may reach outside the screen, as far as it likes: the part on the screen
    /// is drawn. (The graphics chip itself cannot be given a corner more than about
    /// 1700 pixels off the screen.) Returns whether anything of it was on the screen.
    #[allow(clippy::too_many_arguments)]
    pub fn sprites_3d_add(
        &self,
        p: &mut Packet,
        dst: (i32, i32, i32, i32),
        src: (u32, u32, u32, u32),
        flip: (bool, bool),
        depth: u32,
        tint: Rgb,
        alpha: u8,
    ) -> bool {
        let (u0, u1) = texture_span(src.0, src.2, dst.2 - dst.0, flip.0);
        let (v0, v1) = texture_span(src.1, src.3, dst.3 - dst.1, flip.1);
        let across = cut_span((dst.0, dst.2), (u0, u1), self.width as i32);
        let down = cut_span((dst.1, dst.3), (v0, v1), self.height as i32);
        let (Some((x0, x1, u0, u1)), Some((y0, y1, v0, v1))) = (across, down) else {
            return false;
        };
        let color =
            tint.0 as u64 | (tint.1 as u64) << 8 | (tint.2 as u64) << 16 | (alpha as u64) << 24;
        let z = (depth.min(0xFFFF) as u64) << 32;
        p.reg(gp::RGBAQ, color | (1.0f32.to_bits() as u64) << 32)
            .reg(gp::UV, u0 | v0 << 16)
            .reg(gp::XYZ2, self.xyz(x0, y0) | z)
            .reg(gp::UV, u1 | v1 << 16)
            .reg(gp::XYZ2, self.xyz(x1, y1) | z);
        true
    }
}

/// The part of a sprite's side that is on a screen `size` pixels wide: the side runs
/// from pixel `ends.0` to `ends.1` and shows the texture from `texture.0` to
/// `texture.1` (in 1/16 texel). Returns the pixels and texture coordinates of what is
/// left, or `None` if nothing is.
fn cut_span(ends: (i32, i32), texture: (u64, u64), size: i32) -> Option<(i32, i32, u64, u64)> {
    let (from, to) = (ends.0.max(0), ends.1.min(size));
    if from >= to {
        return None;
    }
    if (from, to) == ends {
        return Some((from, to, texture.0, texture.1));
    }
    // The texture coordinate at a pixel between the ends, on the straight line the
    // chip itself draws between them.
    let (first, last) = (texture.0 as i64, texture.1 as i64);
    let length = (ends.1 - ends.0) as i64;
    let at = |pixel: i32| (first + (last - first) * (pixel - ends.0) as i64 / length).max(0) as u64;
    Some((from, to, at(from), at(to)))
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

#[cfg(test)]
mod tests {
    #[test]
    fn a_sprite_reaching_off_the_screen_keeps_its_texels_in_place() {
        use super::cut_span;
        // Wholly on the screen: as it was.
        assert_eq!(cut_span((10, 74), (8, 1032), 640), Some((10, 74, 8, 1032)));
        // Wholly off it: nothing.
        assert_eq!(cut_span((-80, -16), (8, 1032), 640), None);
        assert_eq!(cut_span((640, 700), (8, 1032), 640), None);
        // Half off the left edge: the right half of the texture is left.
        assert_eq!(
            cut_span((-32, 32), (0, 1024), 640),
            Some((0, 32, 512, 1024))
        );
        // A quarter off the right edge, far larger than the chip could be given.
        assert_eq!(
            cut_span((-9360, 640), (0, 1600), 640),
            Some((0, 640, 1497, 1600))
        );
        // Mirrored: the texture runs down, and still does.
        assert_eq!(cut_span((-32, 32), (1024, 0), 640), Some((0, 32, 512, 0)));
    }

    use super::*;

    #[test]
    fn video_memory_comes_back_down_to_the_mark() {
        // 100 blocks in use, 10 of them kept; the mark was taken at 40.
        assert_eq!(released(100, 10, 40), 40);
        // A mark below what is kept gives back down to the kept ones only.
        assert_eq!(released(100, 10, 4), 10);
        // A mark from before an earlier, deeper release gives nothing back.
        assert_eq!(released(30, 10, 40), 30);
    }
}
