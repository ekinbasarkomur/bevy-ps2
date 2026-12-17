//! A measuring program: draws one shaded triangle after another and writes each picture to
//! the development machine (`shade_00.raw`, `shade_01.raw`, ...), so that the way a real
//! console blends colours across a triangle can be worked out exactly and built into the
//! software model of the graphics chip (`ps2-softgs`).
//!
//! Each file is the whole screen, 640 pixels a row, four bytes a pixel (red, green, blue,
//! alpha). The triangles differ in one thing at a time: the order the corners are sent in,
//! size, position by a pixel or a fraction of one, shape, and the colours at the corners.
//! `shades.txt` lists what was drawn in each file, with positions in sixteenths of a pixel.
//!
//! On a PC the same program writes what the software model draws, into the folder it was
//! run from: comparing the two sets of files shows where the model is still wrong.
#![no_std]
extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use ps2_gs::{FineVertex, Packet, Rgb, Screen, readback::Snapshot};
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Rgb = Rgb(16, 24, 64);
const RED: Rgb = Rgb(255, 0, 0);
const GREEN: Rgb = Rgb(0, 255, 0);
const BLUE: Rgb = Rgb(0, 0, 255);
/// The three colours used where a case wants "colours other than all or nothing".
const MIXED: [Rgb; 3] = [Rgb(200, 100, 50), Rgb(30, 220, 128), Rgb(90, 10, 240)];

/// A corner at a whole pixel plus sixteenths of a pixel, solid.
fn at(x: i32, fx: i32, y: i32, fy: i32, color: Rgb) -> FineVertex {
    FineVertex {
        x: x * 16 + fx,
        y: y * 16 + fy,
        color,
        alpha: 0x80,
    }
}

fn corner(x: i32, y: i32, color: Rgb) -> FineVertex {
    at(x, 0, y, 0, color)
}

fn main() {
    println!("shades");
    let screen = Screen::init();
    // The first triangle is the one `examples/triangle` draws.
    let (a, b, c) = (
        corner(320, 60, RED),
        corner(120, 432, GREEN),
        corner(520, 432, BLUE),
    );
    // Moved by sixteenths of a pixel.
    let shift = |v: FineVertex, dx: i32, dy: i32| FineVertex {
        x: v.x + dx,
        y: v.y + dy,
        ..v
    };
    let moved = |t: [FineVertex; 3], dx: i32, dy: i32| t.map(|v| shift(v, dx, dy));
    let general = [
        corner(100, 80, RED),
        corner(500, 200, GREEN),
        corner(220, 430, BLUE),
    ];
    let other_way = [
        corner(540, 80, RED),
        corner(140, 200, GREEN),
        corner(420, 430, BLUE),
    ];
    let rgb = |p: [(i32, i32); 3]| {
        [
            corner(p[0].0, p[0].1, RED),
            corner(p[1].0, p[1].1, GREEN),
            corner(p[2].0, p[2].1, BLUE),
        ]
    };
    let mut cases: Vec<(&str, [FineVertex; 3])> = alloc::vec![
        // 00-05: the same triangle with its corners sent in each of the six orders.
        ("order abc", [a, b, c]),
        ("order acb", [a, c, b]),
        ("order bac", [b, a, c]),
        ("order bca", [b, c, a]),
        ("order cab", [c, a, b]),
        ("order cba", [c, b, a]),
        // 06-09: moved by whole pixels.
        ("moved 1,0", moved([a, b, c], 16, 0)),
        ("moved 3,0", moved([a, b, c], 48, 0)),
        ("moved 0,1", moved([a, b, c], 0, 16)),
        ("moved 5,1", moved([a, b, c], 80, 16)),
        // 10-15: other shapes and sizes.
        ("upside down", rgb([(120, 60), (520, 60), (320, 432)])),
        ("square corner 256", rgb([(64, 64), (320, 64), (64, 320)])),
        ("three heights", general),
        ("three heights, other way", other_way),
        ("small", rgb([(300, 200), (280, 236), (330, 240)])),
        ("large", rgb([(320, 8), (8, 440), (632, 440)])),
        // 16-17: other colours.
        (
            "mixed colours",
            [
                corner(320, 60, MIXED[0]),
                corner(120, 432, MIXED[1]),
                corner(520, 432, MIXED[2]),
            ],
        ),
        (
            "one colour",
            [
                corner(320, 60, Rgb(77, 77, 77)),
                corner(120, 432, Rgb(77, 77, 77)),
                corner(520, 432, Rgb(77, 77, 77)),
            ],
        ),
        // 18-23 (A): odd positions for the corner the colours are worked out from.
        (
            "A1 leftward, odd x",
            rgb([(541, 80), (141, 200), (421, 430)])
        ),
        (
            "A2 leftward, odd x by 3",
            rgb([(543, 80), (143, 200), (423, 430)])
        ),
        (
            "A3 downward, odd y",
            rgb([(120, 61), (520, 61), (320, 433)])
        ),
        (
            "A4 downward, odd y, general",
            rgb([(100, 81), (500, 201), (220, 431)])
        ),
        (
            "A5 leftward and downward, odd",
            rgb([(541, 81), (141, 201), (421, 431)])
        ),
        (
            "A6 leftward and upward, odd",
            rgb([(331, 241), (301, 201), (281, 237)])
        ),
        // 24-31 (B): two or three corners that could each be the starting one.
        (
            "B1 top-left or bottom-right",
            rgb([(100, 100), (400, 400), (180, 330)])
        ),
        (
            "B2 top-right or bottom-left",
            rgb([(400, 100), (100, 400), (320, 330)])
        ),
        ("B3 same x, left", rgb([(64, 64), (64, 320), (320, 200)])),
        ("B4 same x, right", rgb([(320, 64), (320, 320), (64, 200)])),
        (
            "B5 square corner top-right",
            rgb([(320, 64), (64, 64), (320, 320)])
        ),
        (
            "B6 square corner bottom-left",
            rgb([(64, 320), (64, 64), (320, 320)])
        ),
        (
            "B7 square corner bottom-right",
            rgb([(320, 320), (64, 320), (320, 64)])
        ),
        (
            "B8 diagonal, other side",
            rgb([(100, 100), (400, 400), (330, 180)])
        ),
    ];
    // 32 (C): alpha that differs from corner to corner, colours mixed.
    cases.push((
        "C alpha ramp",
        [
            FineVertex {
                alpha: 0x80,
                ..corner(320, 60, MIXED[0])
            },
            FineVertex {
                alpha: 0x00,
                ..corner(120, 432, MIXED[1])
            },
            FineVertex {
                alpha: 0x40,
                ..corner(520, 432, MIXED[2])
            },
        ],
    ));
    // 33-44 (D): corners off whole pixels, by sixteenths.
    cases.extend([
        ("D1 x by 1/16", moved([a, b, c], 1, 0)),
        ("D2 x by 8/16", moved([a, b, c], 8, 0)),
        ("D3 x by 15/16", moved([a, b, c], 15, 0)),
        ("D4 y by 1/16", moved([a, b, c], 0, 1)),
        ("D5 y by 8/16", moved([a, b, c], 0, 8)),
        ("D6 y by 15/16", moved([a, b, c], 0, 15)),
        ("D7 both by 8/16", moved([a, b, c], 8, 8)),
        ("D8 other way, both by 8/16", moved(other_way, 8, 8)),
        (
            "D9 three fractions",
            [
                at(320, 3, 60, 5, RED),
                at(120, 9, 432, 14, GREEN),
                at(520, 12, 432, 2, BLUE),
            ],
        ),
        (
            "D10 three fractions, general, mixed",
            [
                at(100, 7, 80, 11, MIXED[0]),
                at(500, 2, 200, 13, MIXED[1]),
                at(220, 10, 430, 4, MIXED[2]),
            ],
        ),
        (
            "D11 far corner off-grid",
            [
                corner(120, 432, RED),
                corner(520, 432, GREEN),
                at(320, 0, 60, 8, BLUE),
            ],
        ),
        (
            "D12 anchor off-grid in x",
            [
                at(120, 8, 432, 0, RED),
                corner(520, 432, GREEN),
                corner(320, 60, BLUE),
            ],
        ),
    ]);
    // 45-51 (E): extremes.
    cases.extend([
        ("E1 area 100", rgb([(300, 200), (310, 200), (300, 210)])),
        ("E2 area 9", rgb([(300, 200), (303, 200), (300, 203)])),
        ("E3 very thin", rgb([(100, 100), (500, 104), (300, 110)])),
        ("E4 tall sliver", rgb([(300, 100), (304, 100), (302, 400)])),
        (
            "E5 corners off-screen",
            rgb([(-100, 50), (700, 250), (200, 600)]),
        ),
        (
            "E7a full-screen half",
            [
                corner(0, 0, MIXED[0]),
                corner(639, 0, MIXED[1]),
                corner(0, 511, MIXED[2]),
            ],
        ),
        (
            "E7b full-screen other half",
            [
                corner(639, 511, MIXED[0]),
                corner(0, 511, MIXED[2]),
                corner(639, 0, MIXED[1]),
            ],
        ),
    ]);

    let mut list = String::new();
    let mut written = 0;
    for (number, (name, corners)) in cases.iter().enumerate() {
        let mut p = Packet::new();
        screen.clear(&mut p, BACKGROUND);
        screen.triangle_fine(&mut p, *corners);
        p.send_and_finish();
        let snap = Snapshot::take(&screen);
        let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        if fs::write(&format!("host:shade_{number:02}.raw"), &bytes).is_ok() {
            written += 1;
        }
        let v = corners;
        list += &format!("shade_{number:02}.raw  {name}:");
        for v in v {
            list += &format!(
                "  ({},{}) Rgb({}, {}, {}) a{}",
                v.x, v.y, v.color.0, v.color.1, v.color.2, v.alpha
            );
        }
        list += "\n";
        println!("{number:02} {name}");
    }
    let _ = fs::write("host:shades.txt", list.as_bytes());
    let mut t = Checks::new();
    t.check("every picture was written", written == cases.len());
    t.finish();
}
