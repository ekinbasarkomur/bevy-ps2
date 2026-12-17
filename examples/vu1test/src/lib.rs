//! The vector unit, step by step: loads the VU1 program, runs it on two triangles, compares
//! what it wrote into its memory with the Rust reference, and checks the picture.
//!
//! Each step prints before it starts, so a problem shows where it happened.
#![no_std]
extern crate alloc;
use ps2_gs::vu1::{Batch, Vu1, reference};
use ps2_gs::{Packet, Rgb, Screen, readback::Snapshot};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Rgb = Rgb(16, 24, 64);

fn main() {
    println!("vu1test");
    let mut t = Checks::new();
    let mut screen = Screen::init();
    screen.enable_depth();
    let mut p = Packet::new();
    screen.clear(&mut p, BACKGROUND);
    screen.begin_3d(&mut p);
    p.send_and_finish();
    println!("screen ready");

    let vu1 = Vu1::new();
    t.check("VU1 accepts its program", vu1.is_some());
    let Some(mut vu1) = vu1 else { t.finish() };
    println!("program loaded, status {:x?}", vu1.status());

    // A matrix that leaves x and y alone and sets w = 1, so clip space is the "−1..1" screen:
    // (−1, −1) is the bottom-left corner. Depth z = 0.5 is the middle of the range.
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let mut batch = Batch::new(&screen, identity);
    batch.triangle(
        Rgb(255, 0, 0),
        [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.0, 0.5, 0.5]],
    );
    batch.triangle(
        Rgb(0, 255, 0),
        [[0.25, 0.25, 0.75], [0.75, 0.25, 0.75], [0.5, 0.75, 0.75]],
    );
    batch.finish();
    let expected = reference(batch.memory());
    println!("running the program on {} triangles", batch.len());
    let ran = vu1.draw(&mut batch) && vu1.flush();
    t.check("VU1 ran the batch", ran);
    let idle = vu1.wait();
    t.check("VU1 and the GS are idle afterwards", idle);
    println!("status after the run {:x?}", vu1.status());

    // What did the program write? (Console only: on PC the reference is the program.)
    #[cfg(target_arch = "mips64")]
    {
        let input = vu1.memory(0, batch.memory().len());
        t.check("VU1 memory holds the batch", input == batch.memory());
        let output = vu1.memory(ps2_gs::vu1::OUTPUT, expected.len());
        let same = output == expected;
        t.check("VU1 output equals the reference", same);
        if !same {
            for (i, (got, want)) in output.iter().zip(&expected).enumerate() {
                if got != want {
                    println!("  output[{i}] = {got:#034x}, reference {want:#034x}");
                }
            }
        }
    }
    let _ = &expected;

    p.send_and_finish();
    println!("drawing finished");
    let snap = Snapshot::take(&screen);
    let (cx, cy) = (screen.width / 2, screen.height / 2);
    t.check(
        "red triangle at the centre",
        snap.pixel(cx, cy) & 0xFF_FFFF == 0x0000FF,
    );
    // The green triangle is nearer (depth 0.75 → smaller stored value means farther; it is
    // drawn at z = 0.75, behind the red one where they overlap, and visible up and to the right).
    t.check(
        "green triangle up and to the right",
        snap.pixel(cx + 160, cy - 128 - 20) & 0xFF_FFFF == 0x00FF00,
    );
    t.check(
        "background elsewhere",
        snap.pixel(10, 10) & 0xFF_FFFF == BACKGROUND.pixel() & 0xFF_FFFF,
    );
    t.finish();
}
