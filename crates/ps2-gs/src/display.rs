//! Video mode and the screen: one 32-bit framebuffer shown on the TV.
use crate::regs::{self, gp};
use crate::{Packet, Rgb, Vertex};
#[cfg(target_arch = "mips64")]
use ps2_sys::kernel;

/// What the graphics chip is told about a [`Corner`]: the values of three of its registers
/// (see [`Screen::ready`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadyCorner {
    st: u64,
    rgbaq: u64,
    xyz: u64,
}

impl ReadyCorner {
    /// The corner under fog: how much of its own colour is left, from 255 (all) to 0.
    #[inline(always)]
    pub fn with_fog(self, left: u8) -> ReadyCorner {
        // The position with fog: depth has 24 bits there, the fog value the top 8.
        ReadyCorner {
            xyz: self.xyz | (left as u64) << 56,
            ..self
        }
    }
}

/// One corner of a shaded 3D triangle (see [`Screen::triangle_3d_shaded`]).
#[derive(Clone, Copy)]
pub struct Corner {
    /// Position in 1/16 pixel from the top-left of the screen.
    pub x: i32,
    /// Down from the top of the screen, in 1/16 pixel.
    pub y: i32,
    /// 0 (farthest) to 65535 (nearest).
    pub depth: u32,
    /// The colour at this corner.
    pub color: Rgb,
    /// 128 is solid, 0 invisible (matters to blended and cut-out triangles).
    pub alpha: u8,
    /// Texture coordinate, 0..1 across and down the texture.
    pub st: (f32, f32),
    /// Clip-space w: the distance from the camera.
    pub w: f32,
}

/// TV standard of the console.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    /// 60 Hz, 640x448.
    Ntsc,
    /// 50 Hz, 640x512.
    Pal,
}

impl Region {
    /// Pictures a second: 50 on a PAL TV, 60 on an NTSC one.
    pub const fn hz(self) -> u32 {
        match self {
            Region::Ntsc => 60,
            Region::Pal => 50,
        }
    }

    /// Reads the region from the console's ROM version string ('E' = Europe = PAL).
    #[cfg(target_arch = "mips64")]
    pub fn detect() -> Self {
        let mut name = [0u8; 16];
        unsafe { ps2_sys::kernel::GetRomName(name.as_mut_ptr() as *mut _) };
        if name[4] == b'E' {
            Region::Pal
        } else {
            Region::Ntsc
        }
    }

    /// PC and web: the region to emulate (PAL unless `PS2_REGION=ntsc`).
    #[cfg(not(target_arch = "mips64"))]
    pub fn detect() -> Self {
        crate::host::region()
    }
}

/// Vertex coordinates are 12.4 fixed point with an offset; the usual convention puts the
/// screen centre at (2048, 2048) so there is room to draw partly off-screen.
pub(crate) const CENTER: i32 = 2048;

/// The screen: interlaced, 32-bit colour, with two framebuffers in video memory.
///
/// Until the first [`Screen::flip`] one buffer is both drawn into and shown. A game calls
/// `flip` once per frame: the finished picture goes on screen and drawing moves to the other
/// buffer, so a half-drawn frame is never visible.
pub struct Screen {
    /// The TV system the screen was set up for: PAL or NTSC.
    pub region: Region,
    /// Width of the picture, in pixels.
    pub width: u32,
    /// Height of the picture, in pixels.
    pub height: u32,
    /// Buffer (0 or 1) the TV shows.
    shown: u32,
    /// Buffer (0 or 1) primitives are drawn into.
    drawing: u32,
    /// Video memory handed out to textures so far, in blocks of 64 pixels.
    pub(crate) texture_blocks_used: u32,
    /// How many of those blocks [`Screen::free_textures`] leaves alone.
    pub(crate) texture_blocks_kept: u32,
    /// PC and web: video memory past a PS2's 4 MB, if the program was started with more.
    #[cfg(not(target_arch = "mips64"))]
    pub(crate) far: crate::texture::Far,
    /// Whether a depth buffer has been set up (see [`Screen::enable_depth`]).
    depth: bool,
    /// While set, textures are taken from this stretch of video memory (the next free
    /// block and the end) instead of the stack: see [`Screen::set_texture_arena`].
    /// (With the function that takes from it, kept here so that a program that never
    /// sets a stretch has none of its code.)
    pub(crate) arena: Option<(u32, u32, crate::texture::TakeFromArena)>,
}

impl Screen {
    /// Resets the GS, sets the TV mode for the console's region and shows the framebuffer.
    pub fn init() -> Self {
        Screen::init_in(Region::detect())
    }

    /// The same with the TV standard chosen by the program instead of read from the
    /// console: a PAL console can put out an NTSC picture (60 Hz, 448 lines) and the other
    /// way round. The TV has to be able to show it: most PAL TVs show 60 Hz, few NTSC
    /// TVs show 50 Hz.
    pub fn init_in(region: Region) -> Self {
        // (BIOS mode number, picture height, x/y position of the picture on the TV signal).
        // Positions are the PS2SDK `graph` defaults for interlaced field mode.
        let (mode, height, dx, dy) = match region {
            Region::Ntsc => (2, 448, 652, 50),
            Region::Pal => (3, 512, 680, 72),
        };
        let screen = Screen {
            region,
            width: 640,
            height,
            shown: 0,
            drawing: 0,
            texture_blocks_used: 0,
            texture_blocks_kept: 0,
            arena: None,
            #[cfg(not(target_arch = "mips64"))]
            far: crate::texture::Far::new(),
            depth: false,
        };

        regs::CSR.write(regs::CSR_RESET);
        regs::CSR.write(0);
        #[cfg(target_arch = "mips64")]
        unsafe {
            ps2_sys::kernel::GsPutIMR(0x7700); // all GS interrupts masked except vertical sync
            ps2_sys::kernel::SetGsCrt(1, mode, 0); // interlaced, field mode
        }
        #[cfg(not(target_arch = "mips64"))]
        {
            let _ = mode;
            crate::host::set_height(height);
        }
        regs::GIF_CTRL.write(1); // reset the GIF
        #[cfg(target_arch = "mips64")]
        vsync::install();

        // Framebuffer: page 0 of video memory, width in units of 64 pixels, format 0 = 32-bit.
        let fbw = (screen.width / 64) as u64;
        regs::DISPFB2.write(fbw << 9);
        // Picture position and size. The GS works in 2560 sub-pixels per line: MAGH = 2560/640 - 1.
        let magh = 2560 / screen.width as u64 - 1;
        regs::DISPLAY2
            .write(dx | dy << 12 | magh << 23 | (2560 - 1) << 32 | (height as u64 - 1) << 44);
        regs::BGCOLOR.write(0);
        // Output circuit 2 on, standard blend settings (PS2SDK default 0x8026 minus unused bits).
        regs::PMODE.write(1 << 1 | 1 << 2 | 1 << 5 | 0x80 << 8);

        // Drawing state.
        let (w, h) = (screen.width as u64, height as u64);
        let mut p = Packet::new();
        p.reg(gp::FRAME_1, fbw << 16) // draw into page 0, 32-bit, no write mask
            .reg(gp::ZBUF_1, regs::ZBUF_NO_WRITE) // no depth buffer until `enable_depth`
            .reg(gp::XYOFFSET_1, offset(w, h))
            .reg(gp::SCISSOR_1, (w - 1) << 16 | (h - 1) << 48)
            .reg(gp::PRMODECONT, 1)
            .reg(gp::COLCLAMP, 1)
            .reg(gp::DTHE, 0)
            .reg(gp::TEST_1, regs::TEST_ALWAYS) // depth test on, "always pass" (the GS requires it on)
            .reg(gp::TEX1_1, 0) // textures: nearest pixel, no smoothing
            .reg(gp::CLAMP_1, 1 | 1 << 2) // texture coordinates clamp at the edges
            .reg(gp::ALPHA_1, regs::ALPHA_SOURCE_OVER);
        p.send();
        screen
    }

    /// Where a buffer starts in video memory, in pages of 2048 pixels (the unit GS registers use).
    pub fn buffer_page(&self, buffer: u32) -> u32 {
        buffer * (self.width * self.height / 2048)
    }

    /// The buffer (0 or 1) currently on screen.
    pub fn shown(&self) -> u32 {
        self.shown
    }

    /// Shows the buffer that was just drawn and directs further drawing to the other one.
    /// Call it right after [`Screen::wait_vsync`], so the switch happens between two pictures.
    pub fn flip(&mut self) {
        self.shown = self.drawing;
        self.drawing = 1 - self.shown;
        let fbw = (self.width / 64) as u64;
        regs::DISPFB2.write(self.buffer_page(self.shown) as u64 | fbw << 9);
        let mut p = Packet::new();
        p.reg(
            gp::FRAME_1,
            self.buffer_page(self.drawing) as u64 | fbw << 16,
        );
        p.send();
    }

    /// Fills the whole screen with one colour. With a depth buffer, also resets it to "far".
    pub fn clear(&self, p: &mut Packet, color: Rgb) {
        if self.depth {
            // The rectangle is drawn at depth 0 (farthest) with depth writes on.
            p.reg(gp::ZBUF_1, self.zbuf(true));
        }
        self.rect(p, 0, 0, self.width as i32, self.height as i32, color);
        if self.depth {
            p.reg(gp::ZBUF_1, self.zbuf(false));
        }
    }

    /// Pages of video memory a 16-bit depth buffer for this screen takes (a page is 8 KB).
    pub(crate) fn depth_pages(&self) -> u32 {
        (self.width * self.height * 2).div_ceil(8192)
    }

    /// Where the depth buffer starts: it takes the last pages of video memory.
    fn depth_page(&self) -> u32 {
        512 - self.depth_pages()
    }

    /// Blocks of video memory (64 pixels each) set aside for the depth buffer, if there is one.
    pub(crate) fn depth_blocks(&self) -> u32 {
        if self.depth {
            self.depth_pages() * 32
        } else {
            0
        }
    }

    /// The ZBUF register value: where the depth buffer is, its format, and whether drawing
    /// updates it.
    pub(crate) fn zbuf(&self, write: bool) -> u64 {
        self.depth_page() as u64 | regs::ZBUF_16S | if write { 0 } else { regs::ZBUF_NO_WRITE }
    }

    /// Sets up a 16-bit depth buffer, needed for 3D ([`Screen::begin_3d`]). It takes the top
    /// 640 KB of video memory (PAL) away from textures, so 2D games should not enable it.
    /// Panics if textures already occupy that space. (The top of a PS2's 4 MB, also when a
    /// PC or web build was started with more: the GS's registers reach no further.)
    pub fn enable_depth(&mut self) {
        if self.depth {
            return;
        }
        let needed = self.depth_pages() * 32;
        // What textures have left at the top of the 4 MB (there is no depth buffer yet).
        let free = 512 * 32 - self.next_texture_block();
        assert!(
            needed <= free,
            "out of video memory: the depth buffer needs {} KB, {} KB free of the PS2's 4 MB",
            needed / 4,
            free / 4
        );
        self.depth = true;
        let mut p = Packet::new();
        p.reg(gp::ZBUF_1, self.zbuf(false));
        p.send();
    }

    /// Whether the screen has a depth buffer.
    pub fn has_depth(&self) -> bool {
        self.depth
    }

    /// Switches to 3D drawing: triangles are hidden by nearer ones already drawn.
    /// Requires [`Screen::enable_depth`].
    pub fn begin_3d(&self, p: &mut Packet) {
        assert!(
            self.depth,
            "begin_3d needs a depth buffer: call enable_depth first"
        );
        p.reg(gp::ZBUF_1, self.zbuf(true))
            .reg(gp::TEST_1, regs::TEST_NEARER);
    }

    /// Switches back to 2D drawing: everything drawn covers what is there, and textures
    /// stop at their edges again.
    pub fn begin_2d(&self, p: &mut Packet) {
        if self.depth {
            p.reg(gp::ZBUF_1, self.zbuf(false));
        }
        p.reg(gp::TEST_1, regs::TEST_ALWAYS)
            .reg(gp::CLAMP_1, 1 | 1 << 2);
    }

    /// Selects the texture that the textured 3D triangles after this are drawn with.
    /// `repeat`: coordinates outside 0..1 tile the texture (otherwise they stop at its edge).
    pub fn bind_texture(&self, p: &mut Packet, texture: &crate::Texture, repeat: bool) {
        p.reg_far(gp::TEX0_1, texture.tex0(), texture.far())
            .reg(gp::CLAMP_1, if repeat { 0 } else { 1 | 1 << 2 });
    }

    /// For the 3D triangles after this: with `Some(least)`, pixels whose alpha (after the
    /// texture is multiplied by the corner colour) is below `least` are left out entirely,
    /// which cuts shapes such as leaves and fences out of a texture. `None` draws every pixel.
    pub fn cutout(&self, p: &mut Packet, least: Option<u8>) {
        p.reg(
            gp::TEST_1,
            regs::TEST_NEARER | least.map_or(0, regs::test_alpha_at_least),
        );
    }

    /// For the 3D triangles after this: whether they write depth. See-through triangles
    /// should not, so that what is behind them still gets drawn.
    pub fn depth_write(&self, p: &mut Packet, on: bool) {
        p.reg(gp::ZBUF_1, self.zbuf(on));
    }

    /// A triangle in 3D with a colour per corner and, optionally, the texture selected with
    /// [`Screen::bind_texture`]. With `blended`, it is mixed over what is already drawn by
    /// its alpha.
    ///
    /// Colours are blended across the triangle (the same colour three times gives a flat
    /// one). With a texture, each corner's `st` says which point of the texture it shows
    /// (0..1 across and down) and the texel is multiplied by the colour, where 128 leaves it
    /// unchanged. Texturing is perspective-correct: `w` is the corner's clip-space w (its
    /// distance from the camera), which the graphics chip uses to avoid the "swimming"
    /// textures of simpler consoles.
    ///
    /// Built into its caller: it is the last step of a loop over triangles.
    #[inline(always)]
    pub fn triangle_3d_shaded(
        &self,
        p: &mut Packet,
        corners: [Corner; 3],
        textured: bool,
        blended: bool,
    ) {
        let [a, b, c] = corners.map(|corner| self.ready(corner));
        self.triangle_3d_ready(p, [&a, &b, &c], textured, blended, false);
    }

    /// Works out what the chip is told about a corner, for
    /// [`Screen::triangle_3d_ready`]: once for all the triangles that share it.
    #[inline(always)]
    pub fn ready(&self, c: Corner) -> ReadyCorner {
        let ox = (CENTER - self.width as i32 / 2) * 16;
        let oy = (CENTER - self.height as i32 / 2) * 16;
        // The chip wants s/w, t/w and 1/w; it divides the first two by the third per pixel.
        let q = 1.0 / c.w;
        let (fx, fy) = ((c.x + ox) as u64 & 0xFFFF, (c.y + oy) as u64 & 0xFFFF);
        ReadyCorner {
            st: (c.st.0 * q).to_bits() as u64 | ((c.st.1 * q).to_bits() as u64) << 32,
            rgbaq: c.color.pixel() as u64 & 0xFF_FFFF
                | (c.alpha as u64) << 24
                | (q.to_bits() as u64) << 32,
            xyz: fx | fy << 16 | (c.depth.min(0xFFFF) as u64) << 32,
        }
    }

    /// [`Screen::triangle_3d_shaded`] from corners that are [`Screen::ready`]; with
    /// `fogged`, [`Screen::triangle_3d_fogged`] from corners with a
    /// [`ReadyCorner::with_fog`].
    #[inline(always)]
    pub fn triangle_3d_ready(
        &self,
        p: &mut Packet,
        [a, b, c]: [&ReadyCorner; 3],
        textured: bool,
        blended: bool,
        fogged: bool,
    ) {
        let mut prim = regs::PRIM_TRIANGLE | regs::PRIM_GOURAUD;
        if blended {
            prim |= regs::PRIM_BLEND;
        }
        let mut xyz = gp::XYZ2;
        if fogged {
            prim |= regs::PRIM_FOG;
            xyz = gp::XYZF2;
        }
        if textured {
            p.regs([
                (gp::PRIM, prim | regs::PRIM_TEXTURED),
                (gp::ST, a.st),
                (gp::RGBAQ, a.rgbaq),
                (xyz, a.xyz),
                (gp::ST, b.st),
                (gp::RGBAQ, b.rgbaq),
                (xyz, b.xyz),
                (gp::ST, c.st),
                (gp::RGBAQ, c.rgbaq),
                (xyz, c.xyz),
            ]);
        } else {
            p.regs([
                (gp::PRIM, prim),
                (gp::RGBAQ, a.rgbaq),
                (xyz, a.xyz),
                (gp::RGBAQ, b.rgbaq),
                (xyz, b.xyz),
                (gp::RGBAQ, c.rgbaq),
                (xyz, c.xyz),
            ]);
        }
    }

    /// [`Screen::triangle_3d`] from corners that are [`Screen::ready`], in the first one's
    /// colour.
    #[inline(always)]
    pub fn triangle_3d_flat(&self, p: &mut Packet, [a, b, c]: [&ReadyCorner; 3]) {
        // (The colour alone: solid, and with the 1/w of something flat on the screen.)
        let color = a.rgbaq & 0xFF_FFFF | rgbaq(Rgb(0, 0, 0));
        p.regs([
            (gp::PRIM, regs::PRIM_TRIANGLE),
            (gp::RGBAQ, color),
            (gp::XYZ2, a.xyz),
            (gp::XYZ2, b.xyz),
            (gp::XYZ2, c.xyz),
        ]);
    }

    /// Sets the colour of fog for the triangles of [`Screen::triangle_3d_fogged`].
    pub fn fog_color(&self, p: &mut Packet, color: Rgb) {
        p.reg(gp::FOGCOL, color.pixel() as u64 & 0xFF_FFFF);
    }

    /// [`Screen::triangle_3d_shaded`] under fog: `fog` says, per corner, how much of its
    /// own colour is left, from 255 (all of it) to 0 (only the fog's colour, set with
    /// [`Screen::fog_color`]). The chip steps the value across the triangle.
    ///
    /// Written from the open documentation of the chip; no picture of it has been measured.
    pub fn triangle_3d_fogged(
        &self,
        p: &mut Packet,
        corners: [Corner; 3],
        fog: [u8; 3],
        textured: bool,
        blended: bool,
    ) {
        let ready = |i: usize| self.ready(corners[i]).with_fog(fog[i]);
        let (a, b, c) = (ready(0), ready(1), ready(2));
        self.triangle_3d_ready(p, [&a, &b, &c], textured, blended, true);
    }

    /// A triangle in 3D, one flat colour. Each corner is (x, y, depth): x and y in 1/16
    /// pixel from the top-left of the screen, depth from 0 (farthest) to 65535 (nearest).
    pub fn triangle_3d(&self, p: &mut Packet, corners: [(i32, i32, u32); 3], color: Rgb) {
        p.reg(gp::PRIM, regs::PRIM_TRIANGLE)
            .reg(gp::RGBAQ, rgbaq(color));
        let ox = (CENTER - self.width as i32 / 2) * 16;
        let oy = (CENTER - self.height as i32 / 2) * 16;
        for (x, y, depth) in corners {
            let (fx, fy) = ((x + ox) as u64 & 0xFFFF, (y + oy) as u64 & 0xFFFF);
            p.reg(gp::XYZ2, fx | fy << 16 | (depth.min(0xFFFF) as u64) << 32);
        }
    }

    /// A filled rectangle from (x0, y0) up to, not including, (x1, y1).
    pub fn rect(&self, p: &mut Packet, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        p.reg(gp::PRIM, regs::PRIM_SPRITE)
            .reg(gp::RGBAQ, rgbaq(color))
            .reg(gp::XYZ2, self.xyz(x0, y0))
            .reg(gp::XYZ2, self.xyz(x1, y1));
    }

    /// How everything blended that is drawn after this is mixed with the picture: one of
    /// [`regs::ALPHA_SOURCE_OVER`] (what the screen starts with, and what all drawing
    /// here expects to find), [`regs::ALPHA_ADD`] and [`regs::ALPHA_SUBTRACT`]. Whoever
    /// changes it puts source-over back when done.
    pub fn blending(&self, p: &mut Packet, alpha: u64) {
        p.reg(gp::ALPHA_1, alpha);
    }

    /// A filled rectangle like [`Screen::rect`], mixed with what is already there by the
    /// mode set with [`Screen::blending`] and by `alpha` (128 = the colour in full).
    #[allow(clippy::too_many_arguments)]
    pub fn rect_blended(
        &self,
        p: &mut Packet,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: Rgb,
        alpha: u8,
    ) {
        let rgba = color.pixel() as u64 & 0xFF_FFFF | (alpha as u64) << 24;
        p.reg(gp::PRIM, regs::PRIM_SPRITE | regs::PRIM_BLEND)
            .reg(gp::RGBAQ, rgba | (1.0f32.to_bits() as u64) << 32)
            .reg(gp::XYZ2, self.xyz(x0, y0))
            .reg(gp::XYZ2, self.xyz(x1, y1));
    }

    /// A triangle with a colour per corner, blended across its surface.
    pub fn triangle(&self, p: &mut Packet, v: [Vertex; 3]) {
        p.reg(gp::PRIM, regs::PRIM_TRIANGLE | regs::PRIM_GOURAUD);
        for v in v {
            p.reg(gp::RGBAQ, rgbaq(v.color))
                .reg(gp::XYZ2, self.xyz(v.x, v.y));
        }
    }

    /// A shaded triangle with corners in sixteenths of a pixel from the top-left of the
    /// screen, each with its own colour and alpha. Not blended: the alpha is written to
    /// the framebuffer as it is.
    pub fn triangle_fine(&self, p: &mut Packet, v: [crate::FineVertex; 3]) {
        p.reg(gp::PRIM, regs::PRIM_TRIANGLE | regs::PRIM_GOURAUD);
        let ox = (CENTER - self.width as i32 / 2) * 16;
        let oy = (CENTER - self.height as i32 / 2) * 16;
        for v in v {
            let color = v.color.pixel() as u64 & 0xFF_FFFF | (v.alpha as u64) << 24;
            let (fx, fy) = ((v.x + ox) as u64 & 0xFFFF, (v.y + oy) as u64 & 0xFFFF);
            p.reg(gp::RGBAQ, color | (1.0f32.to_bits() as u64) << 32)
                .reg(gp::XYZ2, fx | fy << 16);
        }
    }

    /// Waits for the start of the next vertical blank (once per TV field). Blanks that
    /// passed before the call do not count: after a frame that took too long, or after
    /// loading, the next one is as long as any other.
    ///
    /// The thread sleeps until the vertical-blank interrupt wakes it, so other threads get to
    /// run meanwhile. That matters: a loop that only spins would starve ps2link, and the
    /// console could then no longer be reset from the development machine.
    pub fn wait_vsync(&self) {
        #[cfg(target_arch = "mips64")]
        unsafe {
            let sema = vsync::sema();
            // Forget the vertical blanks that already happened, however many: the kernel
            // goes on counting past the semaphore's `max_count` (six were waiting after
            // a program had loaded its drivers). With one left over the wait below would
            // return at once, and the frame would end in the middle of a picture.
            while kernel::PollSema(sema) >= 0 {}
            kernel::WaitSema(sema);
        }
        // PC and web: whoever shows the picture decides what a frame is (see `host::set_vsync`).
        #[cfg(not(target_arch = "mips64"))]
        crate::host::wait_vsync();
    }

    /// Pixel position → the GS's vertex format (X, Y in 12.4 fixed point with offset; Z = 0).
    pub(crate) fn xyz(&self, x: i32, y: i32) -> u64 {
        let fx = ((x + CENTER - self.width as i32 / 2) * 16) as u64 & 0xFFFF;
        let fy = ((y + CENTER - self.height as i32 / 2) * 16) as u64 & 0xFFFF;
        fx | fy << 16
    }
}

fn offset(w: u64, h: u64) -> u64 {
    let ofx = (CENTER as u64 - w / 2) * 16;
    let ofy = (CENTER as u64 - h / 2) * 16;
    ofx | ofy << 32
}

/// Colour register value: R, G, B, alpha 0x80, and Q = 1.0 (only used with textures).
fn rgbaq(c: Rgb) -> u64 {
    c.pixel() as u64 | (1.0f32.to_bits() as u64) << 32
}

/// Vertical-blank interrupt → semaphore, so [`Screen::wait_vsync`] can sleep instead of spin.
#[cfg(target_arch = "mips64")]
mod vsync {
    use core::arch::asm;
    #[cfg(target_arch = "mips64")]
    use ps2_sys::kernel;

    /// Semaphore id; -1 until [`install`] has run. Written once, before the interrupt is enabled.
    static mut SEMA: i32 = -1;

    pub fn sema() -> i32 {
        unsafe { SEMA }
    }

    /// Runs in interrupt context on every vertical blank.
    extern "C" fn on_vblank(_cause: i32) -> i32 {
        unsafe {
            kernel::iSignalSema(SEMA);
            // What PS2SDK's `ExitHandler()` does: `sync` then `ei`, as raw words because the
            // Rust assembler does not know the R5900 encoding of `ei`.
            asm!(
                ".word 0x0000000F",
                ".word 0x42000038",
                options(nomem, nostack)
            );
        }
        0
    }

    pub fn install() {
        if sema() >= 0 {
            return;
        }
        let mut params = kernel::Sema {
            count: 0,
            max_count: 1,
            init_count: 0,
            wait_threads: 0,
            attr: 0,
            option: 0,
        };
        unsafe {
            SEMA = kernel::CreateSema(&mut params);
            kernel::AddIntcHandler(kernel::INTC_VBLANK_START, on_vblank, 0);
            kernel::EnableIntc(kernel::INTC_VBLANK_START);
        }
    }
}
