//! A measuring program: draws one textured triangle after another and writes each picture
//! to the development machine (`texel_00.raw`, `texel_01.raw`, ...), so that which point of
//! a texture a real console takes for each pixel can be worked out exactly and built into
//! the software model of the graphics chip (`ps2-softgs`).
//!
//! The texture is 256 by 256 and every point of it says where it is: its red is its
//! column, its green its row. A picture therefore shows, pixel by pixel, the texture point
//! the chip chose. The corners are grey 128, which leaves a texture's colours as they are.
//!
//! Each file is the whole screen, 640 pixels a row, four bytes a pixel (red, green, blue,
//! alpha). `texels.txt` lists what was drawn in each: positions in sixteenths of a pixel,
//! then the texture coordinates and the distance (w) of each corner as the bits of the
//! `f32` numbers, so that nothing is lost in printing.
//!
//! On a PC the same program writes what the software model draws, into the folder it was
//! run from: comparing the two sets of files shows where the model is still wrong.
#![no_std]
extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use ps2_gs::{Corner, Packet, Rgb, Screen, readback::Snapshot};
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Rgb = Rgb(16, 24, 64);
const SIZE: u32 = 256;

/// A corner: position in pixels plus sixteenths, texture point in texture points (not
/// 0..1) plus 256ths of one, and its distance.
#[allow(clippy::too_many_arguments)]
fn at(x: i32, fx: i32, y: i32, fy: i32, u: i32, fu: i32, v: i32, fv: i32, w: f32) -> Corner {
    Corner {
        x: x * 16 + fx,
        y: y * 16 + fy,
        depth: 0,
        color: Rgb(128, 128, 128),
        alpha: 0x80,
        st: (
            (u as f32 + fu as f32 / 256.0) / SIZE as f32,
            (v as f32 + fv as f32 / 256.0) / SIZE as f32,
        ),
        w,
    }
}

/// A corner on whole pixels and whole texture points, at distance 1.
fn flat(x: i32, y: i32, u: i32, v: i32) -> Corner {
    at(x, 0, y, 0, u, 0, v, 0, 1.0)
}

fn main() {
    println!("texels");
    let mut screen = Screen::init();
    let pixels: Vec<u32> = (0..SIZE * SIZE)
        .map(|i| (i % SIZE) | (i / SIZE) << 8 | 0x40 << 16 | 0x80 << 24)
        .collect();
    let texture = screen.upload(SIZE, SIZE, &pixels);

    let far = |c: Corner, w: f32| Corner { w, ..c };
    let moved = |t: [Corner; 3], dx: i32, dy: i32| {
        t.map(|c| Corner {
            x: c.x + dx,
            y: c.y + dy,
            ..c
        })
    };
    let slid = |t: [Corner; 3], du: f32, dv: f32| {
        t.map(|c| Corner {
            st: (c.st.0 + du / SIZE as f32, c.st.1 + dv / SIZE as f32),
            ..c
        })
    };
    // One texture point per pixel, right-angled at the top-left: pixel (100+i, 100+j)
    // should show texture point (i, j) if a pixel takes the point under its centre... or
    // under its corner. That is the first thing to find out.
    let one_to_one = [
        flat(100, 100, 0, 0),
        flat(356, 100, 256, 0),
        flat(100, 356, 0, 256),
    ];
    let other_half = [
        flat(356, 356, 256, 256),
        flat(100, 356, 0, 256),
        flat(356, 100, 256, 0),
    ];
    // A general triangle with the texture stretched unevenly over it.
    let general = [
        flat(320, 60, 128, 0),
        flat(120, 432, 0, 255),
        flat(520, 432, 255, 255),
    ];
    let big = [
        flat(40, 30, 10, 20),
        flat(600, 200, 250, 40),
        flat(200, 480, 60, 240),
    ];

    let mut cases: Vec<(&str, [Corner; 3])> = Vec::new();
    // 0-9 (A): one texture point per pixel.
    cases.extend([
        ("A1 one to one", one_to_one),
        ("A2 one to one, other half", other_half),
        (
            "A3 one to one, corners b c a",
            [one_to_one[1], one_to_one[2], one_to_one[0]],
        ),
        (
            "A4 one to one, corners a c b",
            [one_to_one[0], one_to_one[2], one_to_one[1]],
        ),
        ("A5 texture slid 1/2 point", slid(one_to_one, 0.5, 0.5)),
        ("A6 texture slid 1/4 point", slid(one_to_one, 0.25, 0.25)),
        (
            "A7 texture slid 15/16 point",
            slid(one_to_one, 0.9375, 0.9375),
        ),
        (
            "A8 texture slid -1/16 point across only",
            slid(one_to_one, -0.0625, 0.0),
        ),
        ("A9 triangle moved 8/16 pixel", moved(one_to_one, 8, 8)),
        ("A10 triangle moved 1/16 pixel", moved(one_to_one, 1, 1)),
    ]);
    // 10-17 (B): stretched and squeezed.
    cases.extend([
        ("B1 general", general),
        (
            "B2 general, corners c a b",
            [general[2], general[0], general[1]],
        ),
        (
            "B3 general moved 5/16 across, 11/16 down",
            moved(general, 5, 11),
        ),
        ("B4 big", big),
        (
            "B5 four pixels per texture point",
            [
                flat(100, 100, 0, 0),
                flat(500, 100, 100, 0),
                flat(100, 500, 0, 100),
            ],
        ),
        (
            "B6 two texture points per pixel",
            [
                flat(100, 100, 0, 0),
                flat(228, 100, 256, 0),
                flat(100, 228, 0, 256),
            ],
        ),
        (
            "B7 three pixels per texture point, off-grid",
            [
                at(50, 3, 40, 9, 7, 100, 9, 30, 1.0),
                at(590, 12, 90, 1, 187, 20, 19, 200, 1.0),
                at(210, 5, 470, 14, 60, 77, 149, 5, 1.0),
            ],
        ),
        (
            "B8 texture turned a quarter",
            [
                flat(100, 100, 0, 256),
                flat(356, 100, 0, 0),
                flat(100, 356, 256, 256),
            ],
        ),
    ]);
    // 18-27 (C): corners at different distances. The chip is sent s/w, t/w and 1/w and
    // divides per pixel.
    cases.extend([
        (
            "C1 one to one, far corner twice as far",
            [one_to_one[0], far(one_to_one[1], 2.0), one_to_one[2]],
        ),
        (
            "C2 one to one, distances 1 2 4",
            [
                one_to_one[0],
                far(one_to_one[1], 2.0),
                far(one_to_one[2], 4.0),
            ],
        ),
        (
            "C3 one to one, all at distance 3",
            one_to_one.map(|c| far(c, 3.0)),
        ),
        (
            "C4 one to one, all at distance 100",
            one_to_one.map(|c| far(c, 100.0)),
        ),
        (
            "C5 general, distances 1 1.5 8",
            [general[0], far(general[1], 1.5), far(general[2], 8.0)],
        ),
        (
            "C6 general, distances 20 1 1",
            [far(general[0], 20.0), general[1], general[2]],
        ),
        (
            "C7 big, distances 0.5 3 40",
            [far(big[0], 0.5), far(big[1], 3.0), far(big[2], 40.0)],
        ),
        (
            "C8 big moved 7/16, distances 2 2.5 3",
            moved([far(big[0], 2.0), far(big[1], 2.5), far(big[2], 3.0)], 7, 7),
        ),
        (
            "C9 a floor: near edge at 1, far edge at 16",
            [
                flat(20, 480, 0, 255),
                flat(620, 480, 255, 255),
                far(flat(320, 200, 128, 0), 16.0),
            ],
        ),
        (
            "C10 a floor, other order",
            [
                far(flat(320, 200, 128, 0), 16.0),
                flat(620, 480, 255, 255),
                flat(20, 480, 0, 255),
            ],
        ),
    ]);
    // 28-31 (D): past the texture's edges (it is clamped, not repeated).
    cases.extend([
        (
            "D1 one to one, texture slid by -40",
            slid(one_to_one, -40.0, -40.0),
        ),
        (
            "D2 one to one, texture slid by +40",
            slid(one_to_one, 40.0, 40.0),
        ),
        (
            "D3 small",
            [
                flat(300, 200, 10, 10),
                flat(310, 200, 20, 10),
                flat(300, 210, 10, 20),
            ],
        ),
        (
            "D4 thin",
            [
                flat(100, 100, 0, 0),
                flat(500, 104, 255, 30),
                flat(300, 110, 128, 200),
            ],
        ),
    ]);

    let mut list = String::new();
    let mut written = 0;
    // A probe file that starts with "PRBO" (probes only) skips the pictures above.
    let file = fs::read("host:probes.bin").unwrap_or_default();
    if file.starts_with(b"PRBO") {
        cases.clear();
    }
    for (number, (name, corners)) in cases.iter().enumerate() {
        let mut p = Packet::new();
        screen.clear(&mut p, BACKGROUND);
        screen.bind_texture(&mut p, &texture, false);
        screen.triangle_3d_shaded(&mut p, *corners, true, false);
        p.send_and_finish();
        let snap = Snapshot::take(&screen);
        let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        if fs::write(&format!("host:texel_{number:02}.raw"), &bytes).is_ok() {
            written += 1;
        }
        list += &format!("texel_{number:02}.raw  {name}:");
        for c in corners {
            // What the chip is sent: s/w, t/w and 1/w.
            let q = 1.0 / c.w;
            list += &format!(
                "  ({},{}) s{:08x} t{:08x} q{:08x}",
                c.x,
                c.y,
                (c.st.0 * q).to_bits(),
                (c.st.1 * q).to_bits(),
                q.to_bits()
            );
        }
        list += "\n";
        println!("{number:02} {name}");
    }
    if !cases.is_empty() {
        let _ = fs::write("host:texels.txt", list.as_bytes());
    }
    let probes = probes(&screen, &texture, &file);
    let mut t = Checks::new();
    t.check("every picture was written", written == cases.len());
    t.check("every probe picture was written", probes);
    t.finish();
}

/// Further pictures, described by a file instead of by this program, so that a new
/// question can be put to the console without building again. `probes.bin` (optional, read
/// from where the program was started) is little-endian 32-bit words: "PRB1" or "PRBO", the number
/// of pictures, then for each picture the number of triangles and for each triangle three
/// corners of five words: x and y in sixteenths of a pixel, then the bits of the `f32`
/// numbers s/w, t/w and 1/w exactly as they go to the chip. Picture n is written to
/// `probe_NNN.raw`. True if there was no file, or every picture was written.
fn probes(screen: &Screen, texture: &ps2_gs::Texture, file: &[u8]) -> bool {
    use ps2_gs::regs::{self, gp};
    if file.is_empty() {
        return true;
    }
    let mut words = file
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    let magic = words.next().unwrap_or(0).to_le_bytes();
    if &magic != b"PRB1" && &magic != b"PRBO" {
        return false;
    }
    let pictures = words.next().unwrap_or(0);
    let ox = (2048 - screen.width as i32 / 2) * 16;
    let oy = (2048 - screen.height as i32 / 2) * 16;
    let mut written = 0;
    for number in 0..pictures {
        // The top bit of the count: the texture repeats instead of stopping at its edges.
        let count = words.next().unwrap_or(0);
        let (triangles, repeat) = (count & 0x7FFF_FFFF, count >> 31 == 1);
        let mut p = Packet::new();
        screen.clear(&mut p, BACKGROUND);
        screen.bind_texture(&mut p, texture, repeat);
        p.reg(
            gp::PRIM,
            regs::PRIM_TRIANGLE | regs::PRIM_GOURAUD | regs::PRIM_TEXTURED,
        );
        for _ in 0..triangles * 3 {
            let mut word = || words.next().unwrap_or(0);
            let (x, y, s, t, q) = (word() as i32, word() as i32, word(), word(), word());
            p.reg(gp::ST, s as u64 | (t as u64) << 32);
            p.reg(gp::RGBAQ, 0x8080_8080 | (q as u64) << 32);
            let (fx, fy) = ((x + ox) as u64 & 0xFFFF, (y + oy) as u64 & 0xFFFF);
            p.reg(gp::XYZ2, fx | fy << 16);
        }
        p.send_and_finish();
        let snap = Snapshot::take(screen);
        let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        if fs::write(&format!("host:probe_{number:03}.raw"), &bytes).is_ok() {
            written += 1;
        }
        println!("probe {number:03}: {triangles} triangles");
    }
    written == pictures
}
