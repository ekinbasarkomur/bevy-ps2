//! Video mode and the screen: one 32-bit framebuffer shown on the TV.
use crate::regs::{self, gp};
use crate::{Packet, Rgb, Vertex};

/// TV standard of the console.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    /// 60 Hz, 640x448.
    Ntsc,
    /// 50 Hz, 640x512.
    Pal,
}

impl Region {
    /// Reads the region from the console's ROM version string ('E' = Europe = PAL).
    pub fn detect() -> Self {
        let mut name = [0u8; 16];
        unsafe { ps2_sys::kernel::GetRomName(name.as_mut_ptr() as *mut _) };
        if name[4] == b'E' {
            Region::Pal
        } else {
            Region::Ntsc
        }
    }
}

/// Vertex coordinates are 12.4 fixed point with an offset; the usual convention puts the
/// screen centre at (2048, 2048) so there is room to draw partly off-screen.
const CENTER: i32 = 2048;

/// The screen: a framebuffer at the start of video memory, interlaced, 32-bit colour.
pub struct Screen {
    pub region: Region,
    pub width: u32,
    pub height: u32,
}

impl Screen {
    /// Resets the GS, sets the TV mode for the console's region and shows the framebuffer.
    pub fn init() -> Self {
        let region = Region::detect();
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
        };

        regs::CSR.write(regs::CSR_RESET);
        regs::CSR.write(0);
        unsafe {
            ps2_sys::kernel::GsPutIMR(0x7700); // all GS interrupts masked except vertical sync
            ps2_sys::kernel::SetGsCrt(1, mode, 0); // interlaced, field mode
        }
        regs::GIF_CTRL.write(1); // reset the GIF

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
            .reg(gp::ZBUF_1, 1 << 32) // no depth buffer yet: depth writes masked
            .reg(gp::XYOFFSET_1, offset(w, h))
            .reg(gp::SCISSOR_1, (w - 1) << 16 | (h - 1) << 48)
            .reg(gp::PRMODECONT, 1)
            .reg(gp::COLCLAMP, 1)
            .reg(gp::DTHE, 0)
            .reg(gp::TEST_1, 1 << 16 | 1 << 17); // depth test on, "always pass" (the GS requires it on)
        p.send();
        screen
    }

    /// Fills the whole screen with one colour.
    pub fn clear(&self, p: &mut Packet, color: Rgb) {
        self.rect(p, 0, 0, self.width as i32, self.height as i32, color);
    }

    /// A filled rectangle from (x0, y0) up to, not including, (x1, y1).
    pub fn rect(&self, p: &mut Packet, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        p.reg(gp::PRIM, regs::PRIM_SPRITE)
            .reg(gp::RGBAQ, rgbaq(color))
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

    /// Waits for the start of the next vertical blank (once per TV field).
    pub fn wait_vsync(&self) {
        regs::CSR.write(regs::CSR_VSYNC); // clear the flag
        while regs::CSR.read() & regs::CSR_VSYNC == 0 {
            core::hint::spin_loop();
        }
    }

    /// Pixel position → the GS's vertex format (X, Y in 12.4 fixed point with offset; Z = 0).
    fn xyz(&self, x: i32, y: i32) -> u64 {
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
