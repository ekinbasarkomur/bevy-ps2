//! First picture: a colour-blended triangle and a flat rectangle on a dark blue background.
//! Then reads the framebuffer back and checks pixels exactly.
#![no_std]
extern crate alloc;
use ps2_gs::{Packet, Rgb, Screen, Vertex, readback::Snapshot};
use ps2_rt::{fs, println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Rgb = Rgb(16, 24, 64);
const ORANGE: Rgb = Rgb(255, 128, 0);

fn main() {
    let screen = Screen::init();
    println!(
        "triangle: {:?} {}x{}",
        screen.region, screen.width, screen.height
    );
    let (w, h) = (screen.width as i32, screen.height as i32);

    let mut p = Packet::new();
    screen.clear(&mut p, BACKGROUND);
    screen.triangle(
        &mut p,
        [
            Vertex {
                x: w / 2,
                y: 60,
                color: Rgb(255, 0, 0),
            },
            Vertex {
                x: 120,
                y: h - 80,
                color: Rgb(0, 255, 0),
            },
            Vertex {
                x: w - 120,
                y: h - 80,
                color: Rgb(0, 0, 255),
            },
        ],
    );
    screen.rect(&mut p, 40, 40, 104, 72, ORANGE);
    println!("packet: {} register writes", p.len());
    p.send_and_finish();
    screen.wait_vsync();

    let snap = Snapshot::take(&screen);
    // Keep the raw picture (RGBA, row by row) so pictures from different platforms can be compared.
    let bytes: alloc::vec::Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = fs::write("host:triangle.raw", &bytes);
    let mut t = Checks::new();
    t.check(
        "corner is background",
        snap.pixel(0, 0) == BACKGROUND.pixel(),
    );
    t.check(
        "bottom-right is background",
        snap.pixel(639, screen.height - 1) == BACKGROUND.pixel(),
    );
    t.check(
        "rectangle inside is orange",
        snap.pixel(41, 41) == ORANGE.pixel() && snap.pixel(103, 71) == ORANGE.pixel(),
    );
    t.check(
        "rectangle edge is exclusive",
        snap.pixel(104, 72) == BACKGROUND.pixel(),
    );
    let centre = snap.pixel(320, screen.height * 2 / 3);
    println!("triangle centre pixel = {centre:#010x}");
    t.check(
        "triangle centre is blended, not background",
        centre != BACKGROUND.pixel()
            && centre & 0xFF > 20
            && centre >> 8 & 0xFF > 20
            && centre >> 16 & 0xFF > 20,
    );
    println!("framebuffer crc32 = {:#010x}", snap.crc32());
    t.finish();
}
