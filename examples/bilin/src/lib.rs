//! A measuring program for the graphics chip's smooth (bilinear) texture sampling, which
//! the software model of the chip (`ps2-softgs`) has but no game is offered. Its formula
//! (the "candidate") is from open-source descriptions; run on a console on 28 December
//! 2026, this program measured it, and no pixel differs.
//!
//! It draws one small picture ("probe") after another, each twice at the same place:
//!
//! 1. with a tiny texture (4 or 8 texels a side) and the filter under test;
//! 2. with a 512 by 512 texture whose every texel says where it is (red and green are
//!    its column and row, blue their ninth bits), unsmoothed, over the same corners.
//!    The big texture has 64 or 128 texels for each texel of the small one, so the
//!    second picture is the chip's own texture coordinate at every pixel, with 6 or 7
//!    fraction bits. Nobody has to model how the chip steps coordinates to read the
//!    first picture: the second one says it.
//!
//! Both pictures (a window of 256 by 256 pixels, four bytes a pixel: red, green, blue,
//! alpha; the smoothed one first) go to `bilin_NN.raw` on the development machine, and
//! `bilin.txt` lists the textures' contents and what each probe drew.
//! `tools/fit-bilinear.py` reads those files and finds which arithmetic reproduces
//! them. `console-todo/bilinear.md` says what came out.
//!
//! The program also compares every pixel with the candidate itself, written out again
//! below so that it does not depend on the model. On a PC that only shows the program
//! and the model agree (the plumbing); on a console the counts are the first answer.
//! No picture's checksum is kept anywhere: the counts are the reference.
//!
//! Probe families, by the first letter of the name:
//! - C: controls, unsmoothed. They check the method (the two pictures must agree).
//! - T: which four texels, and where the sample point sits (a single bright texel).
//! - W: the weights' width, the rounding and the order of the sums (noise textures).
//! - E: past the edges, stopping and repeating, and the second texel there.
//! - P: a palette texture.
//! - A: the alpha channel, with the alpha test and with blending.
//! - M: which of TEX1's two filters applies (enlarging, reducing; no mipmaps).
//! - F: the corner colour (smooth first, then multiply?).
#![no_std]
extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use ps2_gs::regs::{self, gp};
use ps2_gs::{Packet, Rgb, Screen, Texture, readback::Snapshot};
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

/// The window that is dumped: where it starts on screen and its side, in pixels. No
/// probe draws on its last pixel, which is read as "what was there before".
const LEFT: i32 = 64;
const TOP: i32 = 64;
const WINDOW: i32 = 256;
/// Side of the texture that says where its texels are.
const ADDRESS: u32 = 512;
/// What the screen is cleared to. Its blue has not the bit every address texel has.
const GROUND: Rgb = Rgb(16, 24, 32);
const DRAWN: u32 = 0x40 << 16;

/// TEX1: a fixed level of detail (LCM), a filter for enlarging and one for reducing
/// (0 nearest, 1 linear), and K, the level of detail, in sixteenths.
const fn tex1(lcm: u64, mag: u64, min: u64, k: i64) -> u64 {
    lcm | mag << 5 | min << 6 | ((k & 0xFFF) as u64) << 32
}
/// What a game's smooth texture would set: both filters linear, level of detail fixed
/// at 0 so that distance has no say.
const LINEAR: u64 = tex1(1, 1, 1, 0);
const NEAREST: u64 = 0;

/// The textures, by number.
const IMPULSE: usize = 0;
const FOUR: usize = 1;
const RAMP: usize = 2;
const NOISE: usize = 3;
const PALETTE: usize = 4;
const ALPHA: usize = 5;
const WIDE: usize = 6;
const NAMES: [&str; 7] = [
    "impulse", "four", "ramp", "noise", "palette", "alpha", "wide",
];

/// A small texture: its size and its texels as the chip shows them (a palette
/// texture's after the palette), row by row, `0xAABBGGRR`.
struct Small {
    width: u32,
    height: u32,
    texels: Vec<u32>,
    texture: Texture,
}

#[derive(Clone, Copy)]
enum Shape {
    /// A rectangle: its corners on screen (x0, y0, x1, y1 in sixteenths of a pixel
    /// from the window's corner) and in the texture (u0, v0, u1, v1 in sixteenths of
    /// a texel).
    Sprite([i32; 4], [i32; 4]),
    /// Three corners: x, y in sixteenths of a pixel from the window's corner, u, v in
    /// sixteenths of a texel, and the distance w.
    Triangle([(i32, i32, i32, i32, f32); 3]),
}

#[derive(Clone, Copy)]
struct Probe {
    name: &'static str,
    texture: usize,
    tex1: u64,
    /// Coordinates outside the texture stop at its edge (true) or repeat, across and down.
    stop: (bool, bool),
    /// The corners' colour, `0xAABBGGRR`; 0x80 leaves a channel as it is.
    colour: u32,
    /// Alpha test: pixels with less alpha than this are not drawn (0 = no test).
    least: u8,
    /// Mixed over the ground by its alpha (ordinary transparency, which is measured).
    blend: bool,
    shape: Shape,
}

const fn probe(name: &'static str, texture: usize, shape: Shape) -> Probe {
    Probe {
        name,
        texture,
        tex1: LINEAR,
        stop: (true, true),
        colour: 0x8080_8080,
        least: 0,
        blend: false,
        shape,
    }
}

/// A rectangle from pixels and texels.
const fn sprite(dst: [i32; 4], src: [i32; 4]) -> Shape {
    Shape::Sprite(
        [dst[0] * 16, dst[1] * 16, dst[2] * 16, dst[3] * 16],
        [src[0] * 16, src[1] * 16, src[2] * 16, src[3] * 16],
    )
}

/// A right-angled triangle with its right angle at the window's corner and legs of
/// `side` pixels, over texels `from..to` across and `from_v..to_v` down.
const fn corner(side: i32, (from, to): (i32, i32), (from_v, to_v): (i32, i32)) -> Shape {
    Shape::Triangle([
        (0, 0, from * 16, from_v * 16, 1.0),
        (side * 16, 0, to * 16, from_v * 16, 1.0),
        (0, side * 16, from * 16, to_v * 16, 1.0),
    ])
}

/// The other half of the same square: the right angle away from the window's corner.
const fn other(side: i32, (from, to): (i32, i32)) -> Shape {
    Shape::Triangle([
        (side * 16, side * 16, to * 16, to * 16, 1.0),
        (0, side * 16, from * 16, to * 16, 1.0),
        (side * 16, 0, to * 16, from * 16, 1.0),
    ])
}

fn moved(shape: Shape, dx: i32, dy: i32) -> Shape {
    match shape {
        Shape::Sprite([x0, y0, x1, y1], uv) => {
            Shape::Sprite([x0 + dx, y0 + dy, x1 + dx, y1 + dy], uv)
        }
        Shape::Triangle(c) => Shape::Triangle(c.map(|(x, y, u, v, w)| (x + dx, y + dy, u, v, w))),
    }
}

fn slid(shape: Shape, du: i32, dv: i32) -> Shape {
    match shape {
        Shape::Sprite(xy, [u0, v0, u1, v1]) => {
            Shape::Sprite(xy, [u0 + du, v0 + dv, u1 + du, v1 + dv])
        }
        Shape::Triangle(c) => Shape::Triangle(c.map(|(x, y, u, v, w)| (x, y, u + du, v + dv, w))),
    }
}

fn probes() -> Vec<Probe> {
    // The usual two: the whole 8 by 8 texture at 16 times its size, so that a pixel is
    // a sixteenth of a texel and every weight of 4 bits appears.
    let times16 = sprite([0, 0, 128, 128], [0, 0, 8, 8]);
    let corner16 = corner(128, (0, 8), (0, 8));
    // Past the edges: texels -2..10 (triangles) or 0..12 (rectangles: their
    // coordinates cannot be negative), still 16 pixels a texel.
    let past = sprite([0, 0, 192, 192], [0, 0, 12, 12]);
    let (past_corner, past_other) = (corner(192, (-2, 10), (-2, 10)), other(192, (-2, 10)));
    // Reduced: four texels a pixel (triangles) or about 1.7 (a rectangle's
    // coordinates end at 12 texels here).
    let small_corner = corner(96, (-12, 12), (-12, 12));
    let small = sprite([0, 0, 7, 7], [0, 0, 12, 12]);
    let both = (true, true);
    let neither = (false, false);
    alloc::vec![
        // C: unsmoothed. The two pictures of a probe must agree texel for texel.
        Probe {
            tex1: NEAREST,
            ..probe("C1 control: rectangle, 16 times", RAMP, times16)
        },
        Probe {
            tex1: NEAREST,
            ..probe("C2 control: triangle, 16 times", RAMP, corner16)
        },
        Probe {
            tex1: NEAREST,
            ..probe("C3 control: triangle past the edges", RAMP, past_corner)
        },
        Probe {
            tex1: NEAREST,
            stop: neither,
            ..probe(
                "C4 control: triangle past the edges, repeating",
                RAMP,
                past_other
            )
        },
        // T: one bright texel among dark ones.
        probe("T1 rectangle, 16 times", IMPULSE, times16),
        probe(
            "T2 rectangle moved 5/16 and 11/16 pixel",
            IMPULSE,
            moved(times16, 5, 11)
        ),
        probe(
            "T3 rectangle, texture slid 3/16 and 13/16 texel",
            IMPULSE,
            slid(times16, 3, 13)
        ),
        probe("T4 triangle, 16 times", IMPULSE, corner16),
        probe(
            "T5 triangle moved 5/16 and 11/16 pixel",
            IMPULSE,
            moved(corner16, 5, 11)
        ),
        probe(
            "T6 rectangle, texture 8 by 4",
            WIDE,
            sprite([0, 0, 128, 128], [0, 0, 8, 4])
        ),
        probe(
            "T7 triangle, texture 8 by 4",
            WIDE,
            corner(128, (0, 8), (0, 4))
        ),
        probe(
            "T8 rectangle, one texel a pixel",
            IMPULSE,
            sprite([0, 0, 8, 8], [0, 0, 8, 8])
        ),
        probe(
            "T9 rectangle, one texel a pixel, slid half a texel",
            IMPULSE,
            slid(sprite([0, 0, 8, 8], [0, 0, 8, 8]), 8, 8),
        ),
        // W: every channel of every texel different.
        probe("W1 rectangle, 16 times", NOISE, times16),
        probe(
            "W2 rectangle, 64 times",
            NOISE,
            sprite([0, 0, 192, 192], [2, 2, 5, 5])
        ),
        probe("W3 rectangle, four values, 16 times", FOUR, times16),
        probe("W4 triangle, 16 times", NOISE, corner16),
        probe(
            "W5 triangle, any shape, off the pixel grid",
            NOISE,
            Shape::Triangle([
                (8 * 16 + 3, 4 * 16 + 9, 8, 20, 1.0),
                (200 * 16 + 12, 40 * 16 + 1, 120, 30, 1.0),
                (60 * 16 + 5, 220 * 16 + 14, 40, 125, 1.0),
            ]),
        ),
        probe(
            "W6 triangle, corners at distances 1, 2 and 4",
            NOISE,
            Shape::Triangle([
                (0, 0, 0, 0, 1.0),
                (128 * 16, 0, 128, 0, 2.0),
                (0, 128 * 16, 0, 128, 4.0),
            ]),
        ),
        probe(
            "W7 rectangle, 8 texels over 100 pixels",
            NOISE,
            sprite([0, 0, 100, 100], [0, 0, 8, 8])
        ),
        probe("W8 triangle, the other half", NOISE, other(128, (0, 8))),
        // E: past the edges.
        probe("E1 rectangle, stopping", RAMP, past),
        Probe {
            stop: neither,
            ..probe("E2 rectangle, repeating", RAMP, past)
        },
        Probe {
            stop: (true, false),
            ..probe("E3 rectangle, stopping across, repeating down", RAMP, past)
        },
        probe("E4 triangle, stopping", RAMP, past_corner),
        probe("E5 triangle, stopping, the other half", RAMP, past_other),
        Probe {
            stop: neither,
            ..probe("E6 triangle, repeating", RAMP, past_corner)
        },
        Probe {
            stop: neither,
            ..probe("E7 triangle, repeating, the other half", RAMP, past_other)
        },
        // P: a palette texture (are the colours mixed, or the palette numbers?).
        probe("P1 rectangle, 16 times", PALETTE, times16),
        probe("P2 triangle, 16 times", PALETTE, corner16),
        Probe {
            stop: neither,
            ..probe("P3 rectangle, repeating", PALETTE, past)
        },
        // A: alpha.
        probe("A1 rectangle, alpha written", ALPHA, times16),
        Probe {
            least: 0x40,
            ..probe("A2 rectangle, alpha test at 40", ALPHA, times16)
        },
        Probe {
            blend: true,
            ..probe("A3 rectangle, blended", ALPHA, times16)
        },
        Probe {
            least: 0x80,
            blend: true,
            ..probe("A4 triangle, alpha test at 80, blended", ALPHA, corner16)
        },
        Probe {
            least: 0x21,
            blend: true,
            ..probe(
                "A5 rectangle, noise, alpha test at 21, blended",
                NOISE,
                times16
            )
        },
        // M: which filter. Enlarged unless it says reduced.
        Probe {
            tex1: tex1(1, 1, 0, 0),
            ..probe("M1 linear enlarging, nearest reducing, K 0", NOISE, times16)
        },
        Probe {
            tex1: tex1(1, 0, 1, 0),
            ..probe("M2 nearest enlarging, linear reducing, K 0", NOISE, times16)
        },
        Probe {
            tex1: tex1(1, 1, 0, 16),
            ..probe(
                "M3 linear enlarging, nearest reducing, K +1",
                NOISE,
                times16
            )
        },
        Probe {
            tex1: tex1(1, 0, 1, 16),
            ..probe(
                "M4 nearest enlarging, linear reducing, K +1",
                NOISE,
                times16
            )
        },
        Probe {
            tex1: tex1(1, 0, 1, -16),
            ..probe(
                "M5 nearest enlarging, linear reducing, K -1",
                NOISE,
                times16
            )
        },
        Probe {
            tex1: tex1(0, 1, 0, 0),
            ..probe(
                "M6 triangle, linear enlarging, nearest reducing, level from distance",
                NOISE,
                corner16
            )
        },
        Probe {
            tex1: tex1(0, 0, 1, 0),
            ..probe(
                "M7 triangle, nearest enlarging, linear reducing, level from distance",
                NOISE,
                corner16
            )
        },
        Probe {
            stop: neither,
            ..probe("M8 rectangle reduced, both linear", NOISE, small)
        },
        Probe {
            stop: neither,
            ..probe("M9 triangle reduced, both linear", NOISE, small_corner)
        },
        Probe {
            stop: neither,
            tex1: tex1(0, 1, 0, 0),
            ..probe(
                "M10 triangle reduced, linear enlarging, nearest reducing, level from distance",
                NOISE,
                small_corner
            )
        },
        Probe {
            stop: neither,
            tex1: tex1(0, 0, 1, 0),
            ..probe(
                "M11 triangle reduced, nearest enlarging, linear reducing, level from distance",
                NOISE,
                small_corner
            )
        },
        // F: the corner colour.
        Probe {
            colour: 0x8081_FF40,
            ..probe("F1 rectangle, colour 40 FF 81", NOISE, times16)
        },
        Probe {
            colour: 0x6001_7FC8,
            stop: both,
            ..probe("F2 rectangle, colour C8 7F 01, alpha 60", NOISE, times16)
        },
        Probe {
            colour: 0xFF81_40FF,
            ..probe("F3 triangle, colour FF 40 81, alpha FF", NOISE, corner16)
        },
        Probe {
            colour: 0xFFFF_FFFF,
            ..probe("F4 rectangle, four values, colour FF", FOUR, times16)
        },
    ]
}

/// Numbers that look random and are the same every time.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // The low bits of such a sequence repeat soon: mix the high ones in.
        self.0 ^ self.0 >> 15
    }
}

fn textures(screen: &mut Screen) -> Vec<Small> {
    let rgba = |r: u32, g: u32, b: u32, a: u32| r | g << 8 | b << 16 | a << 24;
    let mut all = Vec::new();
    let mut add = |screen: &mut Screen, width: u32, height: u32, texels: Vec<u32>| {
        let texture = screen.upload(width, height, &texels);
        all.push(Small {
            width,
            height,
            texels,
            texture,
        });
    };
    // One white texel, off the diagonal, among black ones.
    let impulse = (0..64).map(|i| {
        if i == 5 * 8 + 2 {
            0x80FF_FFFF
        } else {
            0x8000_0000
        }
    });
    add(screen, 8, 8, impulse.collect());
    // Four values that share no factor, different in every channel.
    let four = [
        rgba(255, 0, 37, 0x80),
        rgba(0, 255, 200, 0x10),
        rgba(101, 53, 0, 0xFF),
        rgba(7, 131, 255, 0x00),
    ];
    add(
        screen,
        8,
        8,
        (0..64)
            .map(|i| four[(i % 2 + i / 8 % 2 * 2) as usize])
            .collect(),
    );
    // Red rises across, green down, and blue names the texel.
    add(
        screen,
        8,
        8,
        (0..64)
            .map(|i| rgba(i % 8 * 36, i / 8 * 36, i * 3 + 1, 0x80))
            .collect(),
    );
    let mut noise = Noise(0x2026);
    add(screen, 8, 8, (0..64).map(|_| noise.next()).collect());
    // The palette texture comes after the others (it is uploaded differently).
    let alphas = [0x00, 0x80, 0xFF, 0x40, 0x7F, 0x81, 0x20, 0xC0];
    let alpha = (0..64u32).map(|i| {
        rgba(
            200 - i % 8 * 8,
            100 + i / 8 * 8,
            50,
            alphas[((i % 8 + 3 * (i / 8)) % 8) as usize],
        )
    });
    let alpha: Vec<u32> = alpha.collect();
    // 8 by 4: a white texel, and a red and a green one in two corners.
    let wide = (0..32).map(|i| match i {
        13 => 0x80FF_FFFF,
        0 => 0x8000_00FF,
        31 => 0x8000_FF00,
        _ => 0x8000_0000,
    });
    let wide: Vec<u32> = wide.collect();

    // Palette numbers that do not rise evenly, into colours that have nothing to do
    // with their numbers: mixing numbers instead of colours cannot look the same.
    let mut palette = [0u32; 256];
    palette.iter_mut().for_each(|colour| *colour = noise.next());
    let numbers: Vec<u8> = (0..64u32)
        .map(|i| (i % 8 * 37 + i / 8 * 101 + 5) as u8)
        .collect();
    let texture = screen.upload_indexed(8, 8, &numbers, &palette);
    let texels = numbers.iter().map(|n| palette[*n as usize]).collect();
    all.push(Small {
        width: 8,
        height: 8,
        texels,
        texture,
    });
    let mut add = |screen: &mut Screen, width: u32, height: u32, texels: Vec<u32>| {
        let texture = screen.upload(width, height, &texels);
        all.push(Small {
            width,
            height,
            texels,
            texture,
        });
    };
    add(screen, 8, 8, alpha);
    add(screen, 8, 4, wide);
    all
}

/// Fraction bits the address texture gives a coordinate of a texture this wide.
fn fraction_bits(size: u32) -> u32 {
    ADDRESS.trailing_zeros() - size.trailing_zeros()
}

/// Draws a probe's shape. `address`: with the address texture's coordinates, which for
/// a rectangle are the small texture's times the texels it has for each of them.
fn draw(screen: &Screen, p: &mut Packet, probe: &Probe, small: &Small, address: bool) {
    let ox = (2048 - screen.width as i32 / 2 + LEFT) * 16;
    let oy = (2048 - screen.height as i32 / 2 + TOP) * 16;
    let xyz = |x: i32, y: i32| ((x + ox) as u64 & 0xFFFF) | ((y + oy) as u64 & 0xFFFF) << 16;
    let colour = u64::from(if address { 0x8080_8080 } else { probe.colour });
    let blend = if probe.blend && !address {
        regs::PRIM_BLEND
    } else {
        0
    };
    match probe.shape {
        Shape::Sprite([x0, y0, x1, y1], [u0, v0, u1, v1]) => {
            let (su, sv) = if address {
                (fraction_bits(small.width), fraction_bits(small.height))
            } else {
                (0, 0)
            };
            let uv = |u: i32, v: i32| {
                let (u, v) = (u << su, v << sv);
                assert!(
                    (0..0x4000).contains(&u) && (0..0x4000).contains(&v),
                    "a rectangle's coordinates have 14 bits"
                );
                u as u64 | (v as u64) << 16
            };
            p.reg(
                gp::PRIM,
                regs::PRIM_SPRITE | regs::PRIM_TEXTURED | regs::PRIM_UV | blend,
            )
            .reg(gp::RGBAQ, colour | (1.0f32.to_bits() as u64) << 32)
            .reg(gp::UV, uv(u0, v0))
            .reg(gp::XYZ2, xyz(x0, y0))
            .reg(gp::UV, uv(u1, v1))
            .reg(gp::XYZ2, xyz(x1, y1));
        }
        Shape::Triangle(corners) => {
            p.reg(
                gp::PRIM,
                regs::PRIM_TRIANGLE | regs::PRIM_GOURAUD | regs::PRIM_TEXTURED | blend,
            );
            for (x, y, u, v, w) in corners {
                // What the chip is sent: s/w, t/w and 1/w, with s and t from 0 to 1
                // over the texture, whatever its size.
                let q = 1.0 / w;
                let s = u as f32 / (16 * small.width) as f32 * q;
                let t = v as f32 / (16 * small.height) as f32 * q;
                p.reg(gp::ST, s.to_bits() as u64 | (t.to_bits() as u64) << 32)
                    .reg(gp::RGBAQ, colour | (q.to_bits() as u64) << 32)
                    .reg(gp::XYZ2, xyz(x, y));
            }
        }
    }
}

/// The window of a picture, row by row.
fn window(snapshot: &Snapshot) -> Vec<u32> {
    let mut pixels = Vec::with_capacity((WINDOW * WINDOW) as usize);
    for y in TOP..TOP + WINDOW {
        for x in LEFT..LEFT + WINDOW {
            pixels.push(snapshot.pixel(x as u32, y as u32));
        }
    }
    pixels
}

/// About where pixel (x, y) of the window looks in the texture, in sixteenths of a
/// texel: only to tell coordinates apart that differ by whole textures, which the
/// address texture (it repeats) cannot.
fn about(shape: &Shape, x: i32, y: i32) -> (f32, f32) {
    let (px, py) = ((x * 16) as f32, (y * 16) as f32);
    match *shape {
        Shape::Sprite([x0, y0, x1, y1], [u0, v0, u1, v1]) => (
            u0 as f32 + (u1 - u0) as f32 * (px - x0 as f32) / (x1 - x0) as f32,
            v0 as f32 + (v1 - v0) as f32 * (py - y0 as f32) / (y1 - y0) as f32,
        ),
        Shape::Triangle(c) => {
            // Each corner's share of the point, then u/w, v/w and 1/w by those shares.
            let side = |a: usize, b: usize| {
                (c[b].0 - c[a].0) as f32 * (py - c[a].1 as f32)
                    - (c[b].1 - c[a].1) as f32 * (px - c[a].0 as f32)
            };
            let shares = [side(1, 2), side(2, 0), side(0, 1)];
            let (mut u, mut v, mut q) = (0.0, 0.0, 0.0);
            for (share, corner) in shares.iter().zip(c) {
                u += share * corner.2 as f32 / corner.4;
                v += share * corner.3 as f32 / corner.4;
                q += share / corner.4;
            }
            (u / q, v / q)
        }
    }
}

/// The candidate, written out again here so that this program does not depend on the
/// model: half a texel is taken off, the whole part names the first of two texels and
/// the next 4 bits are the weight of the second; each of the four texels is brought
/// into the texture on its own; left and right are mixed first, then upper and lower,
/// each step `a + ((b - a) * w >> 4)`. `u` and `v` have `bits` fraction bits.
fn smoothed(small: &Small, stop: (bool, bool), (u, v): (i32, i32), bits: (u32, u32)) -> u32 {
    let split = |fine: i32, bits: u32| {
        let moved = fine - (1 << (bits - 1));
        (moved >> bits, (moved & ((1 << bits) - 1)) >> (bits - 4))
    };
    let ((u, across), (v, down)) = (split(u, bits.0), split(v, bits.1));
    let step = |a: i32, b: i32, w: i32| a + (((b - a) * w) >> 4);
    let texels = [
        texel(small, stop, u, v),
        texel(small, stop, u + 1, v),
        texel(small, stop, u, v + 1),
        texel(small, stop, u + 1, v + 1),
    ];
    (0..4).fold(0, |rgba, i| {
        let [ul, ur, ll, lr] = texels.map(|t| (t >> (8 * i) & 0xFF) as i32);
        rgba | (step(step(ul, ur, across), step(ll, lr, across), down) as u32) << (8 * i)
    })
}

/// A texel; one outside the texture stops at its edge or wraps around.
fn texel(small: &Small, stop: (bool, bool), u: i32, v: i32) -> u32 {
    let fit = |value: i32, size: u32, stop: bool| {
        if stop {
            value.clamp(0, size as i32 - 1)
        } else {
            value & (size as i32 - 1)
        }
    };
    let (u, v) = (fit(u, small.width, stop.0), fit(v, small.height, stop.1));
    small.texels[(v * small.width as i32 + u) as usize]
}

/// What a pixel becomes once its texel is known: times the corner colour (0x80 leaves
/// it), dropped by the alpha test, mixed over what was there. All three are measured.
fn finished(probe: &Probe, texel: u32, under: u32) -> u32 {
    let channel = |rgba: u32, shift: u32| (rgba >> shift & 0xFF) as i32;
    let times = |shift: u32| ((channel(texel, shift) * channel(probe.colour, shift)) >> 7).min(255);
    let alpha = times(24);
    if alpha < probe.least as i32 {
        return under;
    }
    let mix = |shift: u32| {
        let (source, under) = (times(shift), channel(under, shift));
        let value = if probe.blend {
            (((source - under) * alpha) >> 7) + under
        } else {
            source
        };
        (value.clamp(0, 255) as u32) << shift
    };
    mix(0) | mix(8) | mix(16) | (alpha as u32) << 24
}

fn main() {
    println!("bilin");
    let mut screen = Screen::init();
    let small = textures(&mut screen);
    let address: Vec<u32> = (0..ADDRESS * ADDRESS)
        .map(|i| {
            let (column, row) = (i % ADDRESS, i / ADDRESS);
            (column & 0xFF)
                | (row & 0xFF) << 8
                | DRAWN
                | (column >> 8) << 16
                | (row >> 8) << 17
                | 0x80 << 24
        })
        .collect();
    let address = screen.upload(ADDRESS, ADDRESS, &address);
    let probes = probes();

    let mut list = String::new();
    list += &format!("bilin 1\nwindow {LEFT} {TOP} {WINDOW} {WINDOW}\naddress {ADDRESS}\n");
    for (number, texture) in small.iter().enumerate() {
        list += &format!(
            "texture {number} {} {} {}\n",
            NAMES[number], texture.width, texture.height
        );
        for row in texture.texels.chunks(texture.width as usize) {
            let row: Vec<String> = row.iter().map(|t| format!("{t:08x}")).collect();
            list += &format!("{}\n", row.join(" "));
        }
    }

    let (mut written, mut wrong_controls, mut wrong_probes) = (0, 0, 0);
    for (number, probe) in probes.iter().enumerate() {
        let texture = &small[probe.texture];
        // Where the chip looks: the address texture, unsmoothed, repeating.
        let mut p = Packet::new();
        screen.clear(&mut p, GROUND);
        screen.bind_texture(&mut p, &address, true);
        p.reg(gp::TEX1_1, NEAREST);
        draw(&screen, &mut p, probe, texture, true);
        p.send_and_finish();
        let places = window(&Snapshot::take(&screen));

        // What it shows there with the filter under test.
        let mut p = Packet::new();
        screen.clear(&mut p, GROUND);
        screen.bind_texture(&mut p, &texture.texture, false);
        let mode = |stop: bool| if stop { 1 } else { 0 };
        p.reg(gp::CLAMP_1, mode(probe.stop.0) | mode(probe.stop.1) << 2)
            .reg(gp::TEX1_1, probe.tex1);
        if probe.least > 0 {
            p.reg(
                gp::TEST_1,
                regs::TEST_ALWAYS | regs::test_alpha_at_least(probe.least),
            );
        }
        draw(&screen, &mut p, probe, texture, false);
        // Back to what everything else expects.
        p.reg(gp::TEX1_1, NEAREST)
            .reg(gp::CLAMP_1, 1 | 1 << 2)
            .reg(gp::TEST_1, regs::TEST_ALWAYS);
        p.send_and_finish();
        let shown = window(&Snapshot::take(&screen));

        let file = format!("bilin_{number:02}.raw");
        let bytes: Vec<u8> = shown
            .iter()
            .chain(&places)
            .flat_map(|p| p.to_le_bytes())
            .collect();
        if fs::write(&format!("host:{file}"), &bytes).is_ok() {
            written += 1;
        }

        // Compare with the candidate, pixel by pixel.
        let bits = (fraction_bits(texture.width), fraction_bits(texture.height));
        // The candidate's reading of TEX1 without mipmaps: the filter for enlarging counts.
        let linear = probe.tex1 >> 5 & 1 == 1;
        let ground = shown[(WINDOW * WINDOW - 1) as usize];
        let (mut pixels, mut wrong) = (0, 0);
        let mut first = String::new();
        for y in 0..WINDOW {
            for x in 0..WINDOW {
                let at = (y * WINDOW + x) as usize;
                let (place, got) = (places[at], shown[at]);
                let want = if place & DRAWN == 0 {
                    ground
                } else {
                    pixels += 1;
                    // The address texture repeats: add the whole textures back.
                    let (near_u, near_v) = about(&probe.shape, x, y);
                    let whole = |value: u32, near: f32, bits: u32| {
                        let near = (near * (1 << bits) as f32 / 16.0) as i32;
                        let value = value as i32;
                        value
                            + (near - value + ADDRESS as i32 / 2).div_euclid(ADDRESS as i32)
                                * ADDRESS as i32
                    };
                    let u = whole(place & 0xFF | (place >> 16 & 1) << 8, near_u, bits.0);
                    let v = whole(place >> 8 & 0xFF | (place >> 17 & 1) << 8, near_v, bits.1);
                    let texel = if linear {
                        smoothed(texture, probe.stop, (u, v), bits)
                    } else {
                        texel(texture, probe.stop, u >> bits.0, v >> bits.1)
                    };
                    finished(probe, texel, ground)
                };
                if got != want {
                    wrong += 1;
                    if wrong <= 4 {
                        first += &format!(
                            "# pixel {x} {y}: place {place:08x}, drawn {got:08x}, candidate {want:08x}\n"
                        );
                    }
                }
            }
        }
        let shape = match probe.shape {
            Shape::Sprite(xy, uv) => {
                let numbers: Vec<String> = xy.iter().chain(&uv).map(|n| format!("{n}")).collect();
                format!("shape=sprite geom={}", numbers.join(","))
            }
            Shape::Triangle(corners) => {
                let numbers: Vec<String> = corners
                    .iter()
                    .map(|(x, y, u, v, w)| format!("{x},{y},{u},{v},{:08x}", w.to_bits()))
                    .collect();
                format!("shape=triangle geom={}", numbers.join(","))
            }
        };
        list += &format!(
            "probe n={number:02} file={file} texture={} tex1={:#x} stop={},{} colour={:08x} least={} blend={} {shape} name={}\n",
            probe.texture,
            probe.tex1,
            probe.stop.0 as u8,
            probe.stop.1 as u8,
            probe.colour,
            probe.least,
            probe.blend as u8,
            probe.name
        );
        list += &format!("# {wrong} of {pixels} pixels differ from the candidate\n{first}");
        println!(
            "{number:02} {}: {wrong} of {pixels} pixels differ from the candidate",
            probe.name
        );
        if pixels == 0 {
            // Nothing was drawn where it should have been: the probe itself failed.
            wrong_controls += 1;
        }
        if wrong > 0 {
            if probe.tex1 == NEAREST {
                wrong_controls += 1;
            } else {
                wrong_probes += 1;
            }
        }
    }
    let saved = fs::write("host:bilin.txt", list.as_bytes()).is_ok();
    let mut t = Checks::new();
    t.check(
        "every picture and the list were written",
        written == probes.len() && saved,
    );
    t.check(
        "unsmoothed pictures agree with the places read back (the controls)",
        wrong_controls == 0,
    );
    t.check(
        "every smoothed pixel is what the candidate says",
        wrong_probes == 0,
    );
    t.finish();
}
