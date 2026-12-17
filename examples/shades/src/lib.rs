//! A measuring program: draws one shaded triangle after another and writes each picture to
//! the development machine (`shade_00.raw`, `shade_01.raw`, ...), so that the way a real
//! console blends colours across a triangle can be worked out exactly and built into the
//! software model of the graphics chip (`ps2-softgs`).
//!
//! Each file is the whole screen, 640 pixels a row, four bytes a pixel (red, green, blue,
//! alpha). The triangles differ in one thing at a time: the order the corners are sent in,
//! size, position by a pixel or a few, shape, and the colours at the corners.
//! `shades.txt` lists what was drawn in each file.
//!
//! On a PC the same program writes what the software model draws, into the folder it was
//! run from: comparing the two sets of files shows where the model is still wrong.
#![no_std]
extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use ps2_gs::{Packet, Rgb, Screen, Vertex, readback::Snapshot};
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Rgb = Rgb(16, 24, 64);
const RED: Rgb = Rgb(255, 0, 0);
const GREEN: Rgb = Rgb(0, 255, 0);
const BLUE: Rgb = Rgb(0, 0, 255);

fn corner(x: i32, y: i32, color: Rgb) -> Vertex {
    Vertex { x, y, color }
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
    let shift = |v: Vertex, dx: i32, dy: i32| corner(v.x + dx, v.y + dy, v.color);
    let mut cases: Vec<(&str, [Vertex; 3])> = alloc::vec![
        // The same triangle with its corners sent in each of the six orders.
        ("order abc", [a, b, c]),
        ("order acb", [a, c, b]),
        ("order bac", [b, a, c]),
        ("order bca", [b, c, a]),
        ("order cab", [c, a, b]),
        ("order cba", [c, b, a]),
        // Moved by a few pixels: is anything tied to the screen in steps of 8 by 2?
        (
            "moved 1,0",
            [shift(a, 1, 0), shift(b, 1, 0), shift(c, 1, 0)]
        ),
        (
            "moved 3,0",
            [shift(a, 3, 0), shift(b, 3, 0), shift(c, 3, 0)]
        ),
        (
            "moved 0,1",
            [shift(a, 0, 1), shift(b, 0, 1), shift(c, 0, 1)]
        ),
        (
            "moved 5,1",
            [shift(a, 5, 1), shift(b, 5, 1), shift(c, 5, 1)]
        ),
        // Upside down: the two top corners level, the point at the bottom.
        (
            "upside down",
            [
                corner(120, 60, RED),
                corner(520, 60, GREEN),
                corner(320, 432, BLUE)
            ],
        ),
        // 256 by 256 with a square corner: its area is a power of two.
        (
            "square corner 256",
            [
                corner(64, 64, RED),
                corner(320, 64, GREEN),
                corner(64, 320, BLUE)
            ],
        ),
        // No two corners level: a top, a middle and a bottom corner.
        (
            "three heights",
            [
                corner(100, 80, RED),
                corner(500, 200, GREEN),
                corner(220, 430, BLUE)
            ],
        ),
        (
            "three heights, other way",
            [
                corner(540, 80, RED),
                corner(140, 200, GREEN),
                corner(420, 430, BLUE)
            ],
        ),
        // Small, and nearly the whole screen.
        (
            "small",
            [
                corner(300, 200, RED),
                corner(280, 236, GREEN),
                corner(330, 240, BLUE)
            ],
        ),
        (
            "large",
            [
                corner(320, 8, RED),
                corner(8, 440, GREEN),
                corner(632, 440, BLUE)
            ],
        ),
    ];
    // Corner colours other than "all or nothing".
    cases.push((
        "mixed colours",
        [
            corner(320, 60, Rgb(200, 100, 50)),
            corner(120, 432, Rgb(30, 220, 128)),
            corner(520, 432, Rgb(90, 10, 240)),
        ],
    ));
    cases.push((
        "one colour",
        [
            corner(320, 60, Rgb(77, 77, 77)),
            corner(120, 432, Rgb(77, 77, 77)),
            corner(520, 432, Rgb(77, 77, 77)),
        ],
    ));

    let mut list = String::new();
    let mut written = 0;
    for (number, (name, corners)) in cases.iter().enumerate() {
        let mut p = Packet::new();
        screen.clear(&mut p, BACKGROUND);
        screen.triangle(&mut p, *corners);
        p.send_and_finish();
        let snap = Snapshot::take(&screen);
        let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        if fs::write(&format!("host:shade_{number:02}.raw"), &bytes).is_ok() {
            written += 1;
        }
        let v = corners;
        list += &format!(
            "shade_{number:02}.raw  {name}: ({},{}) {:?}  ({},{}) {:?}  ({},{}) {:?}\n",
            v[0].x, v[0].y, v[0].color, v[1].x, v[1].y, v[1].color, v[2].x, v[2].y, v[2].color
        );
        println!("{number:02} {name}");
    }
    let _ = fs::write("host:shades.txt", list.as_bytes());
    let mut t = Checks::new();
    t.check("every picture was written", written == cases.len());
    t.finish();
}
