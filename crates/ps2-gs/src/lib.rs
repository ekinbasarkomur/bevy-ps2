//! The PS2's graphics chip, the Graphics Synthesizer (GS), driven from Rust.
//!
//! How drawing works on the PS2:
//! 1. The GS has 4 MB of video memory. A *framebuffer* is a region of it that we draw into
//!    and that the TV output circuit reads from.
//! 2. The CPU never draws pixels. It builds a [`Packet`]: a list of "write value V to GS
//!    register R" commands (set a colour, set a vertex, ...).
//! 3. The packet is handed to the GS by DMA: hardware that copies memory to the GS on its
//!    own while the CPU continues.
//! 4. Writing the last vertex of a primitive makes the GS rasterise it.
//! 5. Images ([`Texture`]) are uploaded into the same video memory and drawn as sprites;
//!    [`Font`] is a built-in one for text.
//!
//! This crate is written from the public hardware documentation (ps2tek) with PS2SDK's
//! `graph`/`draw` libraries as a reference for known-good register values. It calls three
//! PS2SDK kernel functions (video-mode BIOS call, interrupt mask, cache sync); everything
//! else is direct register access.
//!
//! On PC and web the same code runs against a software model of the GS (see [`host`]), so a
//! game draws the same picture there and is held to the same 4 MB of video memory (unless
//! it is started with more on purpose, for experiments: see [`host`]).
#![no_std]
#![cfg_attr(target_arch = "mips64", feature(asm_experimental_arch))]
extern crate alloc;
#[cfg(not(target_arch = "mips64"))]
extern crate std;

mod display;
pub mod font;
#[cfg(not(target_arch = "mips64"))]
pub mod host;
mod packet;
pub mod readback;
pub mod regs;
mod texture;
pub mod vu1;

pub use display::{Corner, ReadyCorner, Region, Screen};
pub use font::Font;
pub use packet::Packet;
pub use texture::{Texture, TextureMark};

/// A colour, 8 bits per channel. Alpha 0x80 means "fully opaque" on the GS.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// The pixel value as stored in a 32-bit framebuffer (alpha 0x80).
    pub const fn pixel(self) -> u32 {
        self.0 as u32 | (self.1 as u32) << 8 | (self.2 as u32) << 16 | 0x80 << 24
    }
}

/// A 2D point in sixteenths of a pixel (the graphics chip's own unit), with a colour and
/// an alpha (0x80 = solid). For measuring and for drawing that needs positions between
/// pixels; see [`Screen::triangle_fine`].
#[derive(Clone, Copy)]
pub struct FineVertex {
    /// From the left of the screen, in sixteenths of a pixel.
    pub x: i32,
    /// From the top of the screen, in sixteenths of a pixel.
    pub y: i32,
    /// The colour at this point.
    pub color: Rgb,
    /// How solid it is: 0x80 is solid, 0 invisible.
    pub alpha: u8,
}

/// A 2D point in pixels, with a colour.
#[derive(Clone, Copy)]
pub struct Vertex {
    /// From the left of the screen, in pixels.
    pub x: i32,
    /// From the top of the screen, in pixels.
    pub y: i32,
    /// The colour at this point.
    pub color: Rgb,
}
