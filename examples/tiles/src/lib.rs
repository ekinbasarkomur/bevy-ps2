//! Tile Trot: a chick walks along a meadow that is wider than the screen.
//!
//! A small side-scrolling scene that shows the 2D parts of the engine working together:
//!
//! - a [`TileMap`] read from text (`level.csv`), with solid tiles the chick stands on and
//!   bumps into ([`TileMap::blocked`]);
//! - a second map of far-off hills made in code, and clouds, that move more slowly than
//!   the meadow ([`Parallax`]) as the [`Camera2d`] follows the chick;
//! - the chick: one [`SpriteSheet`] of four pictures, all facing right, played by a
//!   [`SpriteAnimation`] and mirrored with [`Flip`] when it walks left. The flower on its
//!   head is a child entity and follows it;
//! - a HUD that stays put ([`Parallax::FIXED`]): text in a font made from a picture, with
//!   lower-case letters of their own widths, lined up left and right, wrapped in a box,
//!   with a shadow and an outline ([`TextStyle`]).
//!
//! The art is drawn in code, so the example needs no picture files.
//!
//! Left stick or d-pad: walk. ✕: jump. (Keyboard, on the web and in the PC's window: A D
//! or arrows, Space.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script walks the
//! chick to the wall, where it looks about and turns back. While it does, every frame
//! counts as a fiftieth of a second whatever the clock says (Bevy's
//! `TimeUpdateStrategy`), so that the automatic checks see the same picture, to the
//! pixel, on every machine. Then the clock runs again and the chick is yours. In the
//! PC's window and on the web page the chick is yours and the clock runs from the start;
//! F1 (or "Play by itself" on the page) starts the program again, playing by itself.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Align, Camera2d, ClearColor, Color, Display, Flip, FontId, FrameStats, Image, Parallax,
    Ps2Plugin, Quad, Repeat, SpriteAnimation, SpriteAnimationFinished, SpriteSheet, Text,
    TextStyle, TileMap, VAlign,
};
use bevy_time::{Time, TimeUpdateStrategy};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(120, 190, 240);
const PANEL: Color = Color(30, 40, 80);
const INK: Color = Color(250, 250, 240);
const SHADE: Color = Color(10, 10, 30);
/// One tile is 16 texels in the texture and this many pixels on screen.
const TILE: u32 = 32;
/// The chick is 16 texels in its sheet and this many pixels on screen.
const CHICK: f32 = 48.0;
/// The part of the chick that bumps into things, centred on it: its feet are 21 pixels
/// under its middle.
const BODY: Vec2 = Vec2::new(24.0, 42.0);
/// Pixels a second.
const SPEED: f32 = 150.0;
/// Pixels a second upwards when a jump starts, and pixels a second lost each second.
const JUMP: f32 = 430.0;
const GRAVITY: f32 = 1200.0;
/// Seconds each picture of the walk is shown, and of the look about at a wall.
const WALK_FRAME: f32 = 0.12;
const LOOK_FRAME: f32 = 0.15;
/// The look about: a hop, standing, a hop, standing.
const LOOK: [u32; 4] = [3, 0, 3, 0];
/// The tile numbers the chick cannot pass through: grass, earth and stone.
const SOLID: [u16; 3] = [1, 2, 3];
/// The words in the box.
const HINT: &str = "Stick or d-pad: walk. Cross: jump. The chick looks about when it meets a wall.";
/// The box's width for the words, in pixels.
const HINT_WIDTH: u32 = 284;
/// Frame at which the automatic checks run; a script walks the chick until then.
const CHECK_FRAME: u32 = 300;
/// Checksum of the test picture on a PAL screen (640x512), as the software model of the
/// graphics chip draws it on PC and web, and a console (28 December 2026) the same.
const PAL_CRC32: u32 = 0xce0d_f874;

/// A pixel as the graphics chip stores it: alpha 0x80 is opaque, 0 transparent.
const fn pixel(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16 | 0x80 << 24
}

/// The chick facing right, standing. `k` outline, `y` down, `w` the white of its eye,
/// `o` beak and feet, `.` nothing. The last three rows are the feet, which the walk changes.
const CHICK_ART: [&str; 16] = [
    "................",
    ".......kkkk.....",
    "......kyyyyk....",
    ".....kyyyyyyk...",
    ".....kyyywkyk...",
    ".....kyyyyyyooo.",
    ".....kyyyyyyk...",
    "..k..kyyyyyk....",
    ".kykkyyyyyyk....",
    ".kyyyyyyyyyk....",
    ".kyyyyyyyyyk....",
    "..kyyyyyyyk.....",
    "...kkkkkkk......",
    ".....o...o......",
    "....oo..oo......",
    "................",
];
/// The feet in the two pictures of the walk.
const FEET: [[&str; 2]; 2] = [
    ["....o.....o.....", "...oo....oo....."],
    ["......o.o.......", ".....oo.oo......"],
];

/// The chick's sprite sheet, 64x16: standing, two steps of the walk, and a hop.
fn chick_sheet() -> Vec<u32> {
    let mut sheet = vec![0u32; 64 * 16];
    for frame in 0..4 {
        for y in 0..16 {
            let row = match (frame, y) {
                (1, 13..=14) => FEET[0][y - 13],
                (2, 13..=14) => FEET[1][y - 13],
                // The hop: the whole chick one texel higher.
                (3, 15) => CHICK_ART[15],
                (3, _) => CHICK_ART[y + 1],
                _ => CHICK_ART[y],
            };
            for (x, letter) in row.bytes().enumerate() {
                sheet[y * 64 + frame * 16 + x] = match letter {
                    b'k' => pixel(60, 40, 20),
                    b'y' => DOWN,
                    b'w' => pixel(255, 255, 255),
                    b'o' => pixel(240, 130, 40),
                    _ => continue,
                };
            }
        }
    }
    sheet
}

/// The colour of the chick's down, and of the middle of a flower.
const DOWN: u32 = pixel(250, 210, 70);
const POLLEN: u32 = pixel(255, 240, 120);
const HILL: u32 = pixel(60, 120, 110);

/// One texel of tile number `tile` (1 to 8), as the tile sheet has it: grass, earth,
/// stone, a flower, a hill's inside, a hill's top, a cloud and a signpost.
fn tile_texel(tile: u32, x: u32, y: u32) -> u32 {
    let earth = if (x * 7 + y * 13) % 11 == 0 {
        pixel(100, 70, 40)
    } else {
        pixel(130, 90, 50)
    };
    // Distances from a point, doubled so that a centre can sit between texels.
    let from = |cx: i32, cy: i32| (2 * x as i32 - cx, 2 * y as i32 - cy);
    match tile {
        1 => match y {
            0 => pixel(110, 200, 80),
            1..=3 => pixel(70, 170, 60),
            4 if x % 4 == 1 => pixel(70, 170, 60),
            _ => earth,
        },
        2 => earth,
        3 => {
            if x == 0 || y == 0 || x == 15 || y == 15 {
                pixel(70, 70, 80)
            } else if x == 1 || y == 1 {
                pixel(180, 180, 190)
            } else {
                pixel(140, 140, 150)
            }
        }
        4 => {
            let (dx, dy) = from(15, 10);
            let far = dx * dx + dy * dy;
            if far <= 2 {
                POLLEN
            } else if far <= 40 {
                pixel(230, 60, 80)
            } else if (7..=8).contains(&x) && y >= 8 {
                pixel(50, 140, 50)
            } else {
                0
            }
        }
        5 => HILL,
        6 if y < 2 => pixel(90, 150, 130),
        6 => HILL,
        7 => {
            let (dx, dy) = from(15, 15);
            if dx * dx * 2 + dy * dy * 5 > 15 * 15 * 2 {
                0
            } else if dy > 3 {
                pixel(225, 232, 245)
            } else {
                pixel(255, 255, 255)
            }
        }
        _ => {
            // A board with a point at its right end, on a post.
            let board = (2..=7).contains(&y) && (2..=12).contains(&x);
            let point = (x == 13 && (3..=6).contains(&y)) || (x == 14 && (4..=5).contains(&y));
            if (x, y) == (4, 3) {
                pixel(90, 60, 30)
            } else if board || point {
                pixel(200, 160, 90)
            } else if (7..=8).contains(&x) && y >= 8 {
                pixel(110, 75, 40)
            } else {
                0
            }
        }
    }
}

/// The tile sheet, 64x32: four tiles to a row, two rows.
fn tile_sheet() -> Vec<u32> {
    let mut sheet = vec![0u32; 64 * 32];
    for tile in 1..=8u32 {
        let (left, top) = ((tile - 1) % 4 * 16, (tile - 1) / 4 * 16);
        for y in 0..16 {
            for x in 0..16 {
                sheet[((top + y) * 64 + left + x) as usize] = tile_texel(tile, x, y);
            }
        }
    }
    sheet
}

/// The font's capitals, digits and punctuation, from space to `_`: one row of pixels per
/// byte, top to bottom; bit 4 is the leftmost of the 5 columns. (The built-in font's
/// drawings, which are this project's own.)
#[rustfmt::skip]
const UPPER: [[u8; 7]; 64] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
    [0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00], [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
    [0x04, 0x0F, 0x14, 0x0E, 0x05, 0x1E, 0x04], [0x19, 0x1A, 0x02, 0x04, 0x08, 0x0B, 0x13],
    [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D], [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
    [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02], [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
    [0x00, 0x15, 0x0E, 0x1F, 0x0E, 0x15, 0x00], [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08], [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C], [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
    [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E], [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F], [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
    [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02], [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
    [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E], [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E], [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
    [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00], [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x04, 0x08],
    [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02], [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
    [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08], [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
    [0x0E, 0x11, 0x17, 0x15, 0x17, 0x10, 0x0E], [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
    [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E], [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
    [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C], [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10], [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
    [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C], [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
    [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F], [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
    [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11], [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
    [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10], [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
    [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11], [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
    [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04], [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04], [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
    [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11], [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F], [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
    [0x10, 0x08, 0x08, 0x04, 0x02, 0x02, 0x01], [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
    [0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00], [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
];

/// The rest, from the backtick through the small letters to `~`. Small letters sit on
/// the same line as the capitals (row 6); `g j p q y` hang two rows below it.
#[rustfmt::skip]
const LOWER: [[u8; 9]; 31] = [
    [0x08, 0x04, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // `
    [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F, 0x00, 0x00], // a
    [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E, 0x00, 0x00], // b
    [0x00, 0x00, 0x0E, 0x10, 0x10, 0x11, 0x0E, 0x00, 0x00], // c
    [0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F, 0x00, 0x00], // d
    [0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E, 0x00, 0x00], // e
    [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08, 0x00, 0x00], // f
    [0x00, 0x00, 0x0F, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E], // g
    [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11, 0x00, 0x00], // h
    [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E, 0x00, 0x00], // i
    [0x02, 0x00, 0x06, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C], // j
    [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12, 0x00, 0x00], // k
    [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E, 0x00, 0x00], // l
    [0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11, 0x00, 0x00], // m
    [0x00, 0x00, 0x16, 0x19, 0x11, 0x11, 0x11, 0x00, 0x00], // n
    [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E, 0x00, 0x00], // o
    [0x00, 0x00, 0x1E, 0x11, 0x11, 0x11, 0x1E, 0x10, 0x10], // p
    [0x00, 0x00, 0x0F, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x01], // q
    [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10, 0x00, 0x00], // r
    [0x00, 0x00, 0x0E, 0x10, 0x0E, 0x01, 0x1E, 0x00, 0x00], // s
    [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06, 0x00, 0x00], // t
    [0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D, 0x00, 0x00], // u
    [0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04, 0x00, 0x00], // v
    [0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A, 0x00, 0x00], // w
    [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x00, 0x00], // x
    [0x00, 0x00, 0x11, 0x11, 0x11, 0x11, 0x0F, 0x01, 0x0E], // y
    [0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F, 0x00, 0x00], // z
    [0x02, 0x04, 0x04, 0x08, 0x04, 0x04, 0x02, 0x00, 0x00], // {
    [0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x00], // |
    [0x08, 0x04, 0x04, 0x02, 0x04, 0x04, 0x08, 0x00, 0x00], // }
    [0x00, 0x00, 0x08, 0x15, 0x02, 0x00, 0x00, 0x00, 0x00], // ~
];

/// Width and height of one cell of the font's picture, in texels.
const FONT_CELL: (u32, u32) = (8, 10);

/// The font's picture, 128x60: the 95 characters from space to `~`, sixteen to a row,
/// white, each pushed to the left of its cell so that the engine can measure its width.
fn font_picture() -> Image {
    let (width, height) = (16 * FONT_CELL.0, 6 * FONT_CELL.1);
    let mut pixels = vec![0u32; (width * height) as usize];
    for glyph in 0..95usize {
        let mut rows = [0u8; 9];
        if glyph < 64 {
            rows[..7].copy_from_slice(&UPPER[glyph]);
        } else {
            rows = LOWER[glyph - 64];
        }
        // How many of the 5 columns are empty on the left.
        let all = rows.iter().fold(0, |all, row| all | row);
        let empty = if all == 0 { 0 } else { all.leading_zeros() - 3 };
        let (left, top) = (
            glyph as u32 % 16 * FONT_CELL.0,
            glyph as u32 / 16 * FONT_CELL.1,
        );
        for (y, row) in rows.iter().enumerate() {
            for x in 0..5 - empty {
                if row >> (4 - empty - x) & 1 == 1 {
                    pixels[((top + y as u32) * width + left + x) as usize] = pixel(255, 255, 255);
                }
            }
        }
    }
    Image {
        width,
        height,
        pixels,
    }
}

#[derive(Component, Default)]
struct Chick {
    /// Pixels a second upwards.
    rising: f32,
    grounded: bool,
    /// Pushing against something: set when a step is refused, cleared by the next one made.
    against_wall: bool,
    /// Looking about at a wall, until its animation ends.
    looking: bool,
    /// Pixels walked so far.
    walked: f32,
}

/// The meadow: the map the chick walks on.
#[derive(Component)]
struct Meadow;

/// The hills behind it.
#[derive(Component)]
struct Hills;

#[derive(Component)]
struct Cloud;

/// The flower on the chick's head.
#[derive(Component)]
struct Hat;

/// The text that shows how far the chick has walked.
#[derive(Component)]
struct Walked;

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// -1 left, 1 right.
    walk: f32,
    jump: bool,
}

/// What `setup` made, kept for the other systems and the checks.
#[derive(Resource)]
struct Scene {
    chick: SpriteSheet,
    font: FontId,
    /// Where the chick starts, and comes back to after falling in the pit.
    start: Vec2,
    /// The script has seen the chick finish looking about, and walks it back.
    turned: bool,
    /// Which of the chick's four pictures have been shown.
    shown: [bool; 4],
    /// How often a look about has ended.
    looks: u32,
}

fn main() {
    println!("tiles");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        // The script's clock: one PAL frame a frame. `control` hands time back. A player
        // gets the real clock from the start.
        .insert_resource(if bevy_ps2::self_play() {
            TimeUpdateStrategy::ManualDuration(Duration::from_millis(20))
        } else {
            TimeUpdateStrategy::Automatic
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (control, walk, follow, hud).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let tiles = display.load_texture(64, 32, &tile_sheet());
    let tiles = SpriteSheet::grid(tiles, 16, 16, 4, 2);
    let chick = display.load_texture(64, 16, &chick_sheet());
    let chick = SpriteSheet::grid(chick, 16, 16, 4, 1);
    let font = display.load_font_image(&font_picture(), FONT_CELL);
    let (top, left) = (display.screen.height as f32 / 2.0, -320.0);

    // The meadow, from text. Its bottom edge is the screen's, whatever the screen's height.
    let meadow = TileMap::from_csv(tiles, (TILE, TILE), include_str!("level.csv"))
        .unwrap_or_else(|error| panic!("level.csv: {error:?}"))
        .with_solid(&SOLID);
    let corner = Vec2::new(left, meadow.size().y - top);
    // The grass is two tiles above the bottom; the chick's feet are 21 pixels under its middle.
    let start = Vec2::new(left + 6.5 * TILE as f32, -top + 2.0 * TILE as f32 + 21.0);

    // The hills, made in code: a column of earth-coloured tiles under each top. They
    // follow the camera at half its speed, so they need only be 40 tiles wide.
    let mut hills = TileMap::new(tiles, (TILE, TILE), 40, meadow.rows());
    for column in 0..hills.columns() {
        let height = [3, 4, 5, 5, 4, 3, 2, 3, 4, 6, 6, 5, 3, 2, 2, 3][column as usize % 16];
        let peak = hills.rows() - 2 - height;
        hills.set_tile(column, peak, 6);
        for row in peak + 1..hills.rows() {
            hills.set_tile(column, row, 5);
        }
    }
    commands.spawn((
        Hills,
        hills,
        Parallax(Vec2::new(0.5, 1.0)),
        Transform::from_xyz(corner.x, corner.y, 0.0),
    ));
    commands.spawn((Meadow, meadow, Transform::from_xyz(corner.x, corner.y, 1.0)));
    // Clouds, further off still.
    for (x, y) in [(-150.0, 190.0), (230.0, 215.0), (620.0, 180.0)] {
        commands.spawn((
            Cloud,
            tiles.sprite(6, Vec2::new(96.0, 48.0)),
            Parallax(Vec2::new(0.25, 1.0)),
            Transform::from_xyz(x, top - y, 0.5),
        ));
    }

    // The chick, and the flower on its head: a child, so it goes where the chick goes.
    let hen = commands
        .spawn((
            Chick::default(),
            chick.sprite(0, Vec2::splat(CHICK)),
            SpriteAnimation::new(chick, 0, 0, WALK_FRAME),
            Flip::default(),
            Transform::from_xyz(start.x, start.y, 2.0),
        ))
        .id();
    commands.spawn((
        Hat,
        tiles.sprite(3, Vec2::splat(32.0)),
        Transform::from_xyz(0.0, 38.0, 0.5),
        ChildOf(hen),
    ));

    // Everything from here on is the HUD: it stays put on the screen.
    let hud = |x: f32, y: f32, z: f32| (Parallax::FIXED, Transform::from_xyz(x, top - y, z));
    let words = TextStyle {
        font: Some(font),
        align: Align::Left,
        valign: VAlign::Top,
        ..Default::default()
    };
    commands.spawn((
        Text::new("Tile Trot", 2, INK),
        TextStyle {
            shadow: Some(SHADE),
            ..words
        },
        hud(-310.0, 10.0, 10.0),
    ));
    commands.spawn((
        Walked,
        Text::new("Walked 0000", 2, INK),
        TextStyle {
            align: Align::Right,
            outline: Some(SHADE),
            ..words
        },
        hud(310.0, 10.0, 10.0),
    ));
    // The words in a box: the box is made to fit what the words measure when wrapped.
    let wrapped = TextStyle {
        wrap: HINT_WIDTH,
        ..words
    };
    let (_, height) = display.measure_text(HINT, 2, &wrapped);
    let box_size = Vec2::new(HINT_WIDTH as f32 + 16.0, height as f32 + 16.0);
    commands.spawn((
        Quad {
            size: box_size,
            color: PANEL,
        },
        hud(-312.0 + box_size.x / 2.0, 36.0 + box_size.y / 2.0, 9.0),
    ));
    commands.spawn((Text::new(HINT, 2, INK), wrapped, hud(-304.0, 44.0, 10.0)));

    // A second box: the chick plain and mirrored three ways, a signpost plain and
    // turned right round, and the built-in font lined up left, right and centred.
    commands.spawn((
        Quad {
            size: Vec2::new(256.0, 124.0),
            color: PANEL,
        },
        hud(184.0, 98.0, 9.0),
    ));
    let mirrors = [Flip::default(), Flip::X, Flip::Y, Flip { x: true, y: true }];
    for (place, flip) in mirrors.into_iter().enumerate() {
        commands.spawn((
            chick.sprite(0, Vec2::splat(CHICK)),
            flip,
            hud(80.0 + 56.0 * place as f32, 68.0, 10.0),
        ));
    }
    commands.spawn((tiles.sprite(7, Vec2::splat(32.0)), hud(292.0, 56.0, 10.0)));
    commands.spawn((
        tiles.sprite(7, Vec2::splat(32.0)),
        Flip { x: true, y: true },
        hud(292.0, 92.0, 10.0),
    ));
    let plain = TextStyle {
        valign: VAlign::Top,
        ..Default::default()
    };
    commands.spawn((
        Text::new("LEFT\nALIGNED", 1, INK),
        TextStyle {
            align: Align::Left,
            ..plain
        },
        hud(64.0, 116.0, 10.0),
    ));
    commands.spawn((
        Text::new("RIGHT\nALIGNED LINES", 1, INK),
        TextStyle {
            align: Align::Right,
            ..plain
        },
        hud(304.0, 116.0, 10.0),
    ));
    commands.spawn((
        Text::new("CENTRED\nTOO", 1, INK),
        plain,
        hud(184.0, 136.0, 10.0),
    ));

    commands.insert_resource(Scene {
        chick,
        font,
        start,
        turned: false,
        shown: [false; 4],
        looks: 0,
    });
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
fn control(
    stats: Res<FrameStats>,
    scene: Res<Scene>,
    gamepads: Query<&Gamepad>,
    mut intent: ResMut<Intent>,
    mut clock: ResMut<TimeUpdateStrategy>,
) {
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: to the right until the chick has looked about at the wall, then back.
        intent.walk = if scene.turned { -1.0 } else { 1.0 };
        return;
    }
    if !matches!(*clock, TimeUpdateStrategy::Automatic) {
        *clock = TimeUpdateStrategy::Automatic;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut walk = gamepad.left_stick().x;
    if walk.abs() < 0.3 {
        walk = gamepad.dpad().x; // a worn stick never rests exactly at the centre
    }
    intent.walk = if walk.abs() < 0.3 { 0.0 } else { walk.signum() };
    intent.jump = gamepad.just_pressed(GamepadButton::South);
}

/// Moves the chick: walking, the wall, jumping and falling, and the pictures that go
/// with each.
#[allow(clippy::type_complexity)]
fn walk(
    time: Res<Time>,
    intent: Res<Intent>,
    mut scene: ResMut<Scene>,
    meadows: Query<(&TileMap, &Transform), (With<Meadow>, Without<Chick>)>,
    mut chicks: Query<(
        Entity,
        &mut Transform,
        &mut Chick,
        &mut SpriteAnimation,
        &mut Flip,
    )>,
    mut finished: MessageReader<SpriteAnimationFinished>,
) {
    let (Ok((meadow, meadow_at)), Ok((entity, mut at, mut chick, mut animation, mut flip))) =
        (meadows.single(), chicks.single_mut())
    else {
        return;
    };
    let seconds = time.delta_secs();
    let blocked = |x: f32, y: f32| meadow.blocked(meadow_at, Vec2::new(x, y), BODY);
    scene.shown[animation.frame() as usize % 4] = true;

    // The look about has shown its last picture: back to standing and walking.
    for message in finished.read() {
        if message.entity == entity && chick.looking {
            chick.looking = false;
            (scene.turned, scene.looks) = (!scene.turned, scene.looks + 1);
            *animation = SpriteAnimation::new(scene.chick, 0, 0, WALK_FRAME);
        }
    }

    // Left and right: a step is made whole or not at all.
    let want = if chick.looking { 0.0 } else { intent.walk };
    let (x, mut y) = (at.translation.x, at.translation.y);
    let mut stepped = false;
    if want != 0.0 {
        flip.x = want < 0.0;
        let next = x + want * SPEED * seconds;
        if !blocked(next, y) {
            at.translation.x = next;
            chick.walked += (next - x).abs();
            (stepped, chick.against_wall) = (true, false);
        } else if chick.grounded && !chick.against_wall {
            // Met a wall: look about once, which ends with a message.
            (chick.against_wall, chick.looking) = (true, true);
            *animation = SpriteAnimation::from_list(scene.chick, &LOOK, LOOK_FRAME)
                .with_repeat(Repeat::Once);
        }
    }
    if !chick.looking {
        // Asking for what is already playing changes nothing, so this can be said every frame.
        if stepped {
            animation.play(1, 2);
        } else {
            animation.play(0, 0);
        }
    }

    // Up and down.
    if intent.jump && chick.grounded && !chick.looking {
        chick.rising = JUMP;
    }
    chick.rising -= GRAVITY * seconds;
    let x = at.translation.x;
    let fall = chick.rising * seconds;
    if blocked(x, y + fall) {
        // Something is in the way: go as far as whole pixels allow, and stop.
        let step = fall.signum();
        for _ in 0..fall.abs() as u32 {
            if blocked(x, y + step) {
                break;
            }
            y += step;
        }
        (chick.grounded, chick.rising) = (fall < 0.0, 0.0);
    } else {
        y += fall;
        chick.grounded = false;
    }
    // Into the pit: back to the start.
    if y < scene.start.y - 400.0 {
        (at.translation.x, y) = (scene.start.x, scene.start.y);
    }
    if at.translation.y != y {
        at.translation.y = y;
    }
}

/// The camera keeps the chick in the middle, but does not look past the meadow's ends.
fn follow(
    mut camera: ResMut<Camera2d>,
    chicks: Query<&Transform, With<Chick>>,
    meadows: Query<&TileMap, With<Meadow>>,
) {
    let (Ok(chick), Ok(meadow)) = (chicks.single(), meadows.single()) else {
        return;
    };
    // The meadow starts at the screen's left edge when the camera is at 0.
    let furthest = meadow.size().x - 640.0;
    let x = bevy_math::ops::round(chick.translation.x.clamp(0.0, furthest));
    if camera.position.x != x {
        camera.position.x = x;
    }
}

/// Rewrites the distance when it has changed.
fn hud(chicks: Query<&Chick>, mut labels: Query<&mut Text, With<Walked>>, mut shown: Local<u32>) {
    let (Ok(chick), Ok(mut label)) = (chicks.single(), labels.single_mut()) else {
        return;
    };
    // To the nearest pixel: hundreds of steps of 3 pixels add up to 801 on one machine and
    // to 800.996 on a console, whose sums are cut off instead of rounded.
    let walked = (chick.walked + 0.5) as u32;
    if *shown != walked {
        *shown = walked;
        label.text = format!("Walked {:04}", walked % 10_000);
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    camera: Res<Camera2d>,
    scene: Option<Res<Scene>>,
    meadows: Query<(&TileMap, &Transform), With<Meadow>>,
    hills: Query<(&TileMap, &Transform), With<Hills>>,
    chicks: Query<(&Transform, &Chick, &Flip, &SpriteAnimation)>,
    clouds: Query<&Transform, With<Cloud>>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let (Some(scene), Ok((meadow, meadow_at)), Ok((hills, _)), Ok((at, chick, flip, _))) =
        (scene, meadows.single(), hills.single(), chicks.single())
    else {
        return;
    };
    let mut t = Checks::new();
    let scroll = camera.position.x;
    println!(
        "frame {}: chick at {:.1}, camera at {scroll}, {} tiles, {} sprites, {} texts, work {} us",
        stats.frame, at.translation.x, stats.tiles, stats.sprites, stats.texts, stats.work_micros
    );
    let (top, height) = (
        display.screen.height as f32 / 2.0,
        display.screen.height as i32,
    );

    // The map and its questions.
    t.check(
        "the meadow is read from text: 60 by 16 tiles",
        (meadow.columns(), meadow.rows()) == (60, 16),
    );
    let ground = scene.start.y - 21.0;
    t.check(
        "a point of the world finds its tile: grass under the start, a flower beside it",
        meadow.tile_at(meadow_at, Vec2::new(scene.start.x, ground - 1.0)) == 1
            && meadow.cell_at(meadow_at, Vec2::new(scene.start.x, ground - 1.0)) == Some((6, 14))
            && meadow.tile(3, 13) == 4
            && meadow.tile_at(meadow_at, Vec2::new(5000.0, 0.0)) == 0,
    );
    t.check(
        "grass, earth and stone are solid; flowers and signposts are not",
        meadow.solid_at(meadow_at, Vec2::new(scene.start.x, ground - 1.0))
            && !meadow.solid_at(meadow_at, Vec2::new(-320.0 + 3.5 * 32.0, ground + 16.0))
            && !meadow.is_solid(8)
            && meadow.blocked(meadow_at, Vec2::new(0.0, ground), BODY)
            && !meadow.blocked(meadow_at, Vec2::new(0.0, ground + 21.0), BODY),
    );
    let in_maps = |map: &TileMap| {
        (0..map.rows())
            .flat_map(|row| (0..map.columns()).map(move |column| (column, row)))
            .filter(|(column, row)| map.tile(*column, *row) != 0)
            .count() as u32
    };
    t.check(
        "only the tiles on screen are sent",
        stats.tiles > 100 && stats.tiles < (in_maps(meadow) + in_maps(hills)) / 2,
    );
    t.check(
        "everything is drawn",
        (stats.quads, stats.sprites, stats.texts) == (2, 11, 6),
    );

    // The walk.
    t.check(
        "the script walked the chick to the wall and it turned back",
        scene.turned && scene.looks == 1 && flip.x && at.translation.x < 436.5,
    );
    t.check(
        "the chick stands on the grass",
        chick.grounded && at.translation.y == scene.start.y,
    );
    t.check(
        "the animation showed standing, both steps and the hop",
        scene.shown == [true; 4],
    );
    t.check(
        "the camera followed the chick, on whole pixels",
        scroll > 0.0 && scroll == bevy_math::ops::round(at.translation.x),
    );

    // The picture.
    let snap = Snapshot::take(&display.screen);
    let rgb = |p: u32| p & 0x00FF_FFFF;
    let px = |x: i32, y: i32| snap.pixel(x as u32, y as u32);
    // The chick is drawn where the camera puts it: the middle of its body is down.
    let (left, upper) = (
        (320.0 + (at.translation.x - scroll) - CHICK / 2.0) as i32,
        (top - at.translation.y - CHICK / 2.0) as i32,
    );
    t.check(
        "the chick is in the middle of the screen",
        rgb(px(left + 25, upper + 28)) == rgb(DOWN) && (left - 296).abs() <= 1,
    );
    // The flower is a child of the chick, 38 pixels above its middle and twice its
    // size; the centre of a flower is texel (7, 5) of its 16.
    let (hat_left, hat_upper) = (
        (320.0 + (at.translation.x - scroll) - 16.0) as i32,
        (top - (at.translation.y + 38.0) - 16.0) as i32,
    );
    t.check(
        "a child sprite follows its parent",
        rgb(px(hat_left + 15, hat_upper + 11)) == rgb(POLLEN),
    );
    // The meadow has moved by the camera's position: the earth at the bottom left of the
    // screen is the texel the map says is there.
    let earth = |x: i32| {
        let across = x + scroll as i32;
        tile_texel(2, (across % 32 / 2) as u32, 13)
    };
    t.check(
        "the meadow scrolls with the camera, texel for texel",
        (0..640)
            .step_by(7)
            .filter(|x| meadow.tile(((x + scroll as i32) / 32) as u32, 15) == 2)
            .all(|x| px(x, height - 5) == earth(x)),
    );
    // The hills have moved half as far. Along a line through them, where the meadow has
    // nothing: sky where the hills' map is empty, hill where it is not.
    let row = 10;
    let y = row * 32 + 20 + (height - 512);
    let mut seen = (0, 0);
    let mut wrong = 0;
    for x in (0..640).step_by(4) {
        if meadow.tile(((x + scroll as i32) / 32) as u32, row as u32) != 0 {
            continue;
        }
        let across = x + bevy_math::ops::round(scroll * 0.5) as i32;
        let expected = match hills.tile((across / 32) as u32, row as u32) {
            0 => {
                seen.0 += 1;
                SKY.pixel()
            }
            _ => {
                seen.1 += 1;
                HILL
            }
        };
        wrong += (px(x, y) != expected) as u32;
    }
    t.check(
        "the hills scroll at half the camera's speed",
        wrong == 0 && seen.0 > 20 && seen.1 > 20,
    );
    // A cloud has moved a quarter as far: its middle is white.
    t.check(
        "the clouds scroll at a quarter of the camera's speed",
        clouds.iter().count() == 3
            && clouds
                .iter()
                .map(|cloud| {
                    (
                        (320.0 + cloud.translation.x) as i32
                            - bevy_math::ops::round(scroll * 0.25) as i32,
                        (top - cloud.translation.y) as i32,
                    )
                })
                .filter(|(x, _)| (0..640).contains(x))
                .all(|(x, y)| rgb(px(x, y)) == 0x00FF_FFFF),
    );
    // The HUD has not moved at all. Screen position of a point given as the HUD gives
    // them: x from the middle, y down from the top.
    let hud = |x: i32, y: i32| px(320 + x, y);
    t.check(
        "the HUD stays put: its boxes are where they were put",
        hud(-310, 38) == PANEL.pixel()
            && hud(60, 40) == PANEL.pixel()
            && hud(308, 156) == PANEL.pixel(),
    );

    // Mirrors. The four chicks are 48 pixels square, 56 apart; each mirrored one is
    // compared with the plain one, pixel by pixel.
    let chick_at = |place: i32, x: i32, y: i32| hud(80 + 56 * place - 24 + x, 68 - 24 + y);
    let square = |size: i32| (0..size).flat_map(move |y| (0..size).map(move |x| (x, y)));
    t.check(
        "the chick's picture is not its own mirror",
        square(48).any(|(x, y)| chick_at(0, x, y) != chick_at(0, 47 - x, y))
            && square(48).any(|(x, y)| chick_at(0, x, y) != chick_at(0, x, 47 - y)),
    );
    t.check(
        "flip x is the exact mirror, left to right",
        square(48).all(|(x, y)| chick_at(1, x, y) == chick_at(0, 47 - x, y)),
    );
    t.check(
        "flip y is the exact mirror, top to bottom",
        square(48).all(|(x, y)| chick_at(2, x, y) == chick_at(0, x, 47 - y)),
    );
    t.check(
        "flip x and y is the picture turned right round",
        square(48).all(|(x, y)| chick_at(3, x, y) == chick_at(0, 47 - x, 47 - y)),
    );
    // The signposts: a frame from the middle of a sheet, at twice its size.
    let sign =
        |turned: bool, x: i32, y: i32| hud(292 - 16 + x, if turned { 92 } else { 56 } - 16 + y);
    t.check(
        "a frame from the middle of a sheet mirrors exactly too",
        square(32).all(|(x, y)| sign(true, x, y) == sign(false, 31 - x, 31 - y))
            && square(32).any(|(x, y)| sign(false, x, y) != sign(false, 31 - x, y))
            && sign(false, 28, 9) == pixel(200, 160, 90),
    );

    // Text. A white letter in a colour comes out as the chip multiplies it: a hair darker.
    let lettered = |color: Color| {
        let made = |v: u8| (255 * (v as u32 / 2 + (v as u32 & 1))) >> 7;
        pixel(made(color.0), made(color.1), made(color.2))
    };
    // (Colour only: a letter's cell also writes its alpha where the letter has nothing.)
    let (ink, shade, panel) = (rgb(lettered(INK)), rgb(lettered(SHADE)), rgb(PANEL.pixel()));
    let px = |x: i32, y: i32| rgb(px(x, y));
    let hud = |x: i32, y: i32| rgb(hud(x, y));
    let words = TextStyle {
        font: Some(scene.font),
        ..Default::default()
    };
    let plain = TextStyle::default();
    t.check(
        "the built-in font measures 8 pixels a character",
        display.measure_text("ill", 2, &plain) == (48, 16)
            && display.measure_text("two\nlines", 1, &plain) == (40, 16),
    );
    t.check(
        "the picture font has small letters of their own widths",
        display.measure_text("ill", 2, &words).0 < display.measure_text("MMM", 2, &words).0
            && display.measure_text("ill", 2, &words) == (2 * (4 + 4 + 4), 20)
            && display.measure_text("M", 1, &words) == (6, 10),
    );
    let wrapped = TextStyle {
        wrap: HINT_WIDTH,
        ..words
    };
    let (width, tall) = display.measure_text(HINT, 2, &wrapped);
    t.check(
        "long text is wrapped into lines no wider than its box",
        width <= HINT_WIDTH as i32
            && width > HINT_WIDTH as i32 / 2
            && tall >= 3 * 20
            && tall % 20 == 0
            && display.measure_text(HINT, 2, &words).1 == 20,
    );
    // "Tile Trot" starts at (10, 10) at twice its size: the T's bar, and its shadow one
    // font pixel right and down, where the T itself has nothing.
    t.check(
        "a shadow is drawn one font pixel right and down",
        px(10, 10) == ink && px(19, 11) == ink && px(12, 12) == shade,
    );
    // "Walked" ends at 10 pixels from the right edge; its outline is one font pixel around.
    t.check(
        "an outline is drawn around the letters",
        (600..632).any(|x| px(x, 12) == ink)
            && (600..634).any(|x| px(x, 8) == shade)
            && (630..640).all(|x| (8..34).all(|y| px(x, y) != ink)),
    );
    // The built-in font in the second box: lines that start together, lines that end
    // together, and lines centred one over the other.
    t.check(
        "left-aligned lines start at the entity",
        hud(64 + 1, 116) == ink
            && hud(64 + 1, 124 + 3) == ink
            && (116..132).all(|y| (57..65).all(|x| hud(x, y) == panel)),
    );
    t.check(
        "right-aligned lines end at the entity",
        hud(304 - 3, 116) == ink
            && hud(304 - 3, 124) == ink
            && (116..132).all(|y| (304 - 2..312).all(|x| hud(x, y) == panel)),
    );
    t.check(
        "centred lines are centred one by one",
        hud(184 - 28 + 1, 136 + 1) == ink
            && hud(184 - 12 + 1, 144) == ink
            && (144..152).all(|y| (184 - 28..184 - 12 + 1).all(|x| hud(x, y) == panel)),
    );

    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if display.screen.height == 512 && PAL_CRC32 != 0 {
        t.check("picture is identical to the reference", crc == PAL_CRC32);
    }
    t.report(); // the test runner stops here; the chick is yours
}
