//! Controller demo: move a square with the d-pad or left stick; face buttons change its colour.
//! The automatic checks at the start work with or without a controller plugged in.
#![no_std]
use ps2_gs::{Packet, Rgb, Screen};
use ps2_pad::{Buttons, Pad};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Rgb = Rgb(16, 24, 64);
const SIZE: i32 = 48;

fn main() {
    let screen = Screen::init();
    println!("gamepad");
    let mut t = Checks::new();

    let init = ps2_pad::init();
    t.check("drivers load", init.is_ok());
    let pad = Pad::open(0);
    t.check("port 0 opens", pad.is_ok());
    let Ok(pad) = pad else { t.finish() };

    // The driver needs a moment to detect the controller: allow about one second.
    for _ in 0..60 {
        if pad.connected() {
            break;
        }
        screen.wait_vsync();
    }
    println!(
        "controller connected: {} (state {})",
        pad.connected(),
        pad.state()
    );
    t.check("driver reports no fault", !pad.failed());
    if pad.connected() {
        let input = pad.read();
        println!("first reading: {input:?}");
        t.check("a connected controller can be read", input.is_some());
    }
    t.report(); // the test runner stops here; the demo keeps running on the console

    let (w, h) = (screen.width as i32, screen.height as i32);
    let (mut x, mut y) = ((w - SIZE) / 2, (h - SIZE) / 2);
    let mut color = Rgb(255, 255, 255);
    let mut p = Packet::new();
    loop {
        if let Some(input) = pad.read() {
            let b = input.buttons;
            // Stick: ignore small values around the centre (worn sticks never rest at exactly 0).
            let stick = |v: i8| {
                if v.unsigned_abs() > 40 {
                    v as i32 / 24
                } else {
                    0
                }
            };
            x += stick(input.left.0)
                + 4 * (b.pressed(Buttons::RIGHT) as i32 - b.pressed(Buttons::LEFT) as i32);
            y += stick(input.left.1)
                + 4 * (b.pressed(Buttons::DOWN) as i32 - b.pressed(Buttons::UP) as i32);
            x = x.clamp(0, w - SIZE);
            y = y.clamp(0, h - SIZE);
            for (button, c) in [
                (Buttons::CROSS, Rgb(90, 140, 255)),
                (Buttons::CIRCLE, Rgb(255, 70, 70)),
                (Buttons::TRIANGLE, Rgb(60, 220, 120)),
                (Buttons::SQUARE, Rgb(255, 120, 200)),
            ] {
                if b.pressed(button) {
                    color = c;
                }
            }
        }
        screen.wait_vsync();
        screen.clear(&mut p, BACKGROUND);
        screen.rect(&mut p, x, y, x + SIZE, y + SIZE, color);
        p.send_and_finish();
    }
}
