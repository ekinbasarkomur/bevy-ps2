//! A measuring program for the graphics chip's blending: it draws grids of blended
//! pixels, reads them back, and compares every one with the formula the software model
//! of the chip (`ps2-softgs`) uses,
//!
//! ```text
//! ((A - B) * C >> 7) + D        per colour channel; alpha 0x80 is 1.0
//! ```
//!
//! which for everything but ordinary transparency is FROM DOCUMENTATION, NOT MEASURED
//! ON A CONSOLE. Run on a console, this program is that measurement: every pixel that
//! comes out differently is listed in `blends.txt`, and each grid is written whole to
//! `blend_<n>.raw` (640 pixels a row, four bytes a pixel: red, green, blue, alpha) on
//! the development machine. On a PC the model is compared with itself, which only shows
//! that the program is sound: every pixel agrees.
//!
//! A grid is one setting of the chip (a "case" below). Its cells are 8 by 8 pixels:
//! eight rows, one for each destination value, and 64 columns, eight source values for
//! each of eight alphas. The values are the ones where a mistake would show: 0, 1,
//! around a half (0x7F, 0x80, 0x81), 0xFF, and a few in between, so that sums go above
//! 255 and differences below 0. Source and destination are grey (the same value in red,
//! green and blue) but for the last case, which checks that the channels do not affect
//! each other.
//!
//! The destination is read back before the blended cells are drawn, so what a cell
//! should become is worked out from what was really there.
#![no_std]
// The loops below count sources, alphas and destinations by number: the numbers name a
// cell on screen and a texel as well as an entry of the three tables.
#![allow(clippy::needless_range_loop)]
extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use ps2_gs::regs::{self, gp};
use ps2_gs::{Packet, Rgb, Screen, Texture, readback::Snapshot};
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

/// Source colours, destination colours and alphas: eight of each.
const SOURCES: [u8; 8] = [0x00, 0x01, 0x03, 0x7F, 0x80, 0x81, 0xC8, 0xFF];
const UNDER: [u8; 8] = [0x00, 0x01, 0x10, 0x7F, 0x80, 0x81, 0xC8, 0xFF];
const ALPHAS: [u8; 8] = [0x00, 0x01, 0x40, 0x7F, 0x80, 0x81, 0xC0, 0xFF];
/// Side of a cell in pixels, and where the grid starts on screen.
const CELL: i32 = 8;
const LEFT: i32 = 64;
const TOP: i32 = 64;
/// The FIX value of the case that uses it.
const FIX: u64 = 0x60;

/// ALPHA selectors: A, B, C, D.
const fn alpha(a: u64, b: u64, c: u64, d: u64) -> u64 {
    a | b << 2 | c << 4 | d << 6
}

/// Where the source's colour and alpha come from.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    /// A plain rectangle: the corner's colour and alpha.
    Corner,
    /// A texture whose texel has the colour and the alpha; the corner leaves both
    /// unchanged (0x80).
    Texel,
    /// A texture whose texel has the colour, solid (0x80); the corner has the alpha.
    TexelColourCornerAlpha,
}

/// What is under the blended cells.
#[derive(Clone, Copy, PartialEq)]
enum Ground {
    /// Solid grey rows: the alpha there is 0x80.
    Rows,
    /// Rows whose alpha differs from column to column (as [`ALPHAS`]), for the case
    /// that blends by the destination's alpha.
    RowsWithAlpha,
}

struct Case {
    name: &'static str,
    /// The ALPHA register.
    alpha: u64,
    /// COLCLAMP: 1 stops at 0 and 255, 0 wraps around.
    clamp: u64,
    source: Source,
    ground: Ground,
    /// Red, green and blue differ (the source's green is its red turned round, and so on).
    coloured: bool,
}

const fn case(name: &'static str, alpha: u64, clamp: u64, source: Source) -> Case {
    Case {
        name,
        alpha,
        clamp,
        source,
        ground: Ground::Rows,
        coloured: false,
    }
}

const OVER: u64 = regs::ALPHA_SOURCE_OVER;
const ADD: u64 = regs::ALPHA_ADD;
const SUBTRACT: u64 = regs::ALPHA_SUBTRACT;

const CASES: [Case; 14] = [
    // The control: ordinary transparency, which the model has from measurements.
    case("00 over, rectangle", OVER, 1, Source::Corner),
    case("01 add, rectangle", ADD, 1, Source::Corner),
    case("02 subtract, rectangle", SUBTRACT, 1, Source::Corner),
    case("03 add, rectangle, wrapping", ADD, 0, Source::Corner),
    case(
        "04 subtract, rectangle, wrapping",
        SUBTRACT,
        0,
        Source::Corner,
    ),
    case("05 over, texture alpha", OVER, 1, Source::Texel),
    case("06 add, texture alpha", ADD, 1, Source::Texel),
    case("07 subtract, texture alpha", SUBTRACT, 1, Source::Texel),
    case(
        "08 add, texture colour, corner alpha",
        ADD,
        1,
        Source::TexelColourCornerAlpha,
    ),
    case(
        "09 subtract, texture colour, corner alpha",
        SUBTRACT,
        1,
        Source::TexelColourCornerAlpha,
    ),
    case(
        "10 add by a fixed alpha (FIX)",
        alpha(0, 2, 2, 1) | FIX << 32,
        1,
        Source::Corner,
    ),
    Case {
        name: "11 add by the destination's alpha",
        alpha: alpha(0, 2, 1, 1),
        clamp: 1,
        source: Source::Corner,
        ground: Ground::RowsWithAlpha,
        coloured: false,
    },
    Case {
        name: "12 add, rectangle, colours",
        alpha: ADD,
        clamp: 1,
        source: Source::Corner,
        ground: Ground::Rows,
        coloured: true,
    },
    Case {
        name: "13 subtract, rectangle, colours",
        alpha: SUBTRACT,
        clamp: 1,
        source: Source::Corner,
        ground: Ground::Rows,
        coloured: true,
    },
];

/// The source colour of column `s` (0..8): grey, or three different values.
fn source_colour(s: usize, coloured: bool) -> Rgb {
    if coloured {
        Rgb(SOURCES[s], SOURCES[7 - s], SOURCES[(s + 3) % 8])
    } else {
        Rgb(SOURCES[s], SOURCES[s], SOURCES[s])
    }
}

fn under_colour(d: usize, coloured: bool) -> Rgb {
    if coloured {
        Rgb(UNDER[d], UNDER[(d + 5) % 8], UNDER[7 - d])
    } else {
        Rgb(UNDER[d], UNDER[d], UNDER[d])
    }
}

/// The cell of source `s`, alpha `a` and destination `d`: its rectangle on screen.
fn cell(s: usize, a: usize, d: usize) -> (i32, i32, i32, i32) {
    let x = LEFT + (a * 8 + s) as i32 * CELL;
    let y = TOP + d as i32 * CELL;
    (x, y, x + CELL, y + CELL)
}

/// What the documented formula makes of one pixel: the model's arithmetic, written out
/// again here so that this program does not depend on the model being right.
fn formula(case: &Case, source: u32, under: u32) -> u32 {
    let channel = |rgba: u32, shift: u32| (rgba >> shift & 0xFF) as i32;
    let select = |field: u32| case.alpha >> (2 * field) & 3;
    let factor = match select(2) {
        0 => channel(source, 24),
        1 => channel(under, 24),
        _ => (case.alpha >> 32 & 0xFF) as i32,
    };
    let mix = |shift: u32| {
        let input = |selector: u64| match selector {
            0 => channel(source, shift),
            1 => channel(under, shift),
            _ => 0,
        };
        let value = (((input(select(0)) - input(select(1))) * factor) >> 7) + input(select(3));
        if case.clamp == 1 {
            value.clamp(0, 255) as u32
        } else {
            (value & 0xFF) as u32
        }
    };
    mix(0) | mix(8) << 8 | mix(16) << 16 | (source & 0xFF00_0000)
}

fn main() {
    println!("blends");
    let mut screen = Screen::init();
    // Texel (s, a) of the first texture has source colour s and alpha a; the second has
    // the same colours, all solid.
    let texels = |alpha_of: &dyn Fn(usize) -> u8| -> Vec<u32> {
        (0..64)
            .map(|i| {
                source_colour(i % 8, false).pixel() & 0xFF_FFFF | (alpha_of(i / 8) as u32) << 24
            })
            .collect()
    };
    let with_alpha = screen.upload(8, 8, &texels(&|a| ALPHAS[a]));
    let solid = screen.upload(8, 8, &texels(&|_| 0x80));

    let mut report = String::new();
    let (mut written, mut wrong_cases, mut wrong_control) = (0, 0, 0);
    for (number, case) in CASES.iter().enumerate() {
        // What is under the cells, drawn with the chip's start-up settings.
        let mut p = Packet::new();
        screen.clear(&mut p, Rgb(0, 0, 0));
        for d in 0..8 {
            let (x0, y0, _, _) = cell(0, 0, d);
            let (_, _, x1, y1) = cell(7, 7, d);
            screen.rect(&mut p, x0, y0, x1, y1, under_colour(d, case.coloured));
        }
        if case.ground == Ground::RowsWithAlpha {
            // Ordinary transparency writes the source's alpha to the screen: a sprite
            // from the texture with alphas leaves each column with its own.
            for d in 0..8 {
                for a in 0..8 {
                    for s in 0..8 {
                        one_texel(&screen, &mut p, &with_alpha, cell(s, a, d), (s, a), 0x80);
                    }
                }
            }
        }
        p.send_and_finish();
        let before = Snapshot::take(&screen);

        // The blended cells.
        let mut p = Packet::new();
        screen.blending(&mut p, case.alpha);
        p.reg(gp::COLCLAMP, case.clamp);
        for d in 0..8 {
            for a in 0..8 {
                for s in 0..8 {
                    let at = cell(s, a, d);
                    match case.source {
                        Source::Corner => screen.rect_blended(
                            &mut p,
                            at.0,
                            at.1,
                            at.2,
                            at.3,
                            source_colour(s, case.coloured),
                            ALPHAS[a],
                        ),
                        Source::Texel => one_texel(&screen, &mut p, &with_alpha, at, (s, a), 0x80),
                        Source::TexelColourCornerAlpha => {
                            one_texel(&screen, &mut p, &solid, at, (s, a), ALPHAS[a])
                        }
                    }
                }
            }
        }
        // Back to what everything else expects.
        screen.blending(&mut p, regs::ALPHA_SOURCE_OVER);
        p.reg(gp::COLCLAMP, 1);
        p.send_and_finish();
        let after = Snapshot::take(&screen);

        let bytes: Vec<u8> = after.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        if fs::write(&format!("host:blend_{number:02}.raw"), &bytes).is_ok() {
            written += 1;
        }
        // Compare the middle of every cell with the formula.
        let mut wrong = 0;
        report += &format!(
            "{}: ALPHA {:#x}, COLCLAMP {}\n",
            case.name, case.alpha, case.clamp
        );
        for d in 0..8 {
            for a in 0..8 {
                for s in 0..8 {
                    let (x, y, _, _) = cell(s, a, d);
                    let (x, y) = ((x + CELL / 2) as u32, (y + CELL / 2) as u32);
                    let colour = source_colour(s, case.coloured).pixel() & 0xFF_FFFF;
                    let source = colour | (ALPHAS[a] as u32) << 24;
                    let under = before.pixel(x, y);
                    let (got, want) = (after.pixel(x, y), formula(case, source, under));
                    if got != want {
                        wrong += 1;
                        report += &format!(
                            "  source {source:08x} on {under:08x}: console {got:08x}, formula {want:08x}\n"
                        );
                    }
                }
            }
        }
        report += &format!("  {wrong} of 512 cells differ from the formula\n");
        println!(
            "{}: {wrong} of 512 cells differ from the formula",
            case.name
        );
        if wrong > 0 {
            wrong_cases += 1;
            // The first and the sixth case are ordinary transparency, measured before.
            if case.alpha == OVER {
                wrong_control += 1;
            }
        }
    }
    let saved = fs::write("host:blends.txt", report.as_bytes()).is_ok();
    let mut t = Checks::new();
    t.check(
        "every picture and the list were written",
        written == CASES.len() && saved,
    );
    t.check(
        "ordinary transparency is as it was measured (the control)",
        wrong_control == 0,
    );
    t.check(
        "every blended pixel is what the documented formula says",
        wrong_cases == 0,
    );
    t.finish();
}

/// One cell from one texel: texel (s, a) of `texture`, with the corner's colour
/// unchanged and its alpha `alpha`.
fn one_texel(
    screen: &Screen,
    p: &mut Packet,
    texture: &Texture,
    at: (i32, i32, i32, i32),
    (s, a): (usize, usize),
    alpha: u8,
) {
    let (s, a) = (s as u32, a as u32);
    screen.sprite(
        p,
        texture,
        at,
        (s, a, s + 1, a + 1),
        Rgb(0x80, 0x80, 0x80),
        alpha,
    );
}
