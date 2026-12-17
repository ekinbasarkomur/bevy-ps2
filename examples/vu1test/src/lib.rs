//! The vector unit, step by step: loads the VU1 program, runs it on eight triangles (two
//! plain ones, one lit at an angle, one facing away, three that reach outside what can be
//! drawn, one that crosses the far distance), compares what it wrote into its memory with
//! the Rust reference, and checks the picture.
//!
//! Each step prints before it starts, so a problem shows where it happened.
#![no_std]
extern crate alloc;
use ps2_gs::vu1::{Batch, Setup, Vu1, corner, reference};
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

    // The program wants positions in "guard" clip space (see `ps2_gs::vu1::guard`). Used
    // on its own as the matrix, the guard maps plain coordinates so that x and y from −1
    // to 1 span the screen ((−1, −1) is the bottom-left corner) and z from 0 (near) to 1
    // (far) spans the depth range: z = 0.5 is the middle.
    let identity = ps2_gs::vu1::guard(&screen);
    // Light straight at the viewer's side of things (+z), no ambient light, colours on
    // the full 0..255 scale, single-sided.
    let setup = Setup {
        matrix: identity,
        to_light: [0.0, 0.0, 1.0],
        ambient: 0.0,
        double_sided: false,
        base: [255.0, 255.0, 255.0, 128.0],
        texture: None,
        cutout: None,
        see_through: false,
        skip_outside: true,
    };
    let mut batch = Batch::new(&screen, &setup);
    // A triangle from three positions, one normal and one colour (0..1 per channel).
    let triangle = |positions: [[f32; 3]; 3], normal: [f32; 3], color: [f32; 3]| {
        let mut data = alloc::vec::Vec::new();
        for (i, position) in positions.into_iter().enumerate() {
            let st = [i as f32 * 0.25, 1.0 - i as f32 * 0.5];
            data.extend(corner(
                position,
                normal,
                st,
                [color[0], color[1], color[2], 1.0],
            ));
        }
        data
    };
    // Red, facing the light fully. Counter-clockwise seen from the viewer.
    batch.triangles(&triangle(
        [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.0, 0.5, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
    ));
    // Green, up and to the right.
    batch.triangles(&triangle(
        [[0.25, 0.25, 0.75], [0.75, 0.25, 0.75], [0.5, 0.75, 0.75]],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
    ));
    // Blue, bottom left, its surface turned 60 degrees from the light: half as bright.
    batch.triangles(&triangle(
        [[-0.9, -0.9, 0.5], [-0.6, -0.9, 0.5], [-0.75, -0.6, 0.5]],
        [0.0, 0.8660254, 0.5],
        [0.0, 0.0, 1.0],
    ));
    // White, bottom right, listed clockwise: it faces away and must not be drawn.
    batch.triangles(&triangle(
        [[0.6, -0.9, 0.5], [0.75, -0.6, 0.5], [0.9, -0.9, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ));
    // Yellow, top left, with one corner in front of the near distance (z below 0): the
    // program cannot cut triangles, so it must skip this one whole.
    batch.triangles(&triangle(
        [[-0.9, 0.6, 0.5], [-0.6, 0.6, -0.2], [-0.75, 0.9, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
    ));
    // Magenta, top left as well, wholly beyond the far distance (z above 1): skipped.
    batch.triangles(&triangle(
        [[-0.9, 0.6, 1.5], [-0.6, 0.6, 1.5], [-0.75, 0.9, 1.5]],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
    ));
    // Cyan, top right, with one corner far off to the side (more than 1023 pixels from
    // the centre, where the graphics chip's coordinates end): skipped.
    batch.triangles(&triangle(
        [[0.6, 0.6, 0.5], [9.0, 0.6, 0.5], [0.75, 0.9, 0.5]],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
    ));
    // Orange, top middle, crossing the far distance (one corner beyond it): drawn, with
    // that corner's depth held at the far end.
    batch.triangles(&triangle(
        [[-0.15, 0.6, 0.9], [0.15, 0.6, 0.9], [0.0, 0.9, 1.3]],
        [0.0, 0.0, 1.0],
        [1.0, 0.5, 0.0],
    ));
    batch.finish();
    let expected = reference(batch.memory(), batch.len());
    println!("running the program on {} triangles", batch.len());
    let ran = vu1.draw(&mut batch) && vu1.flush();
    t.check("VU1 ran the batch", ran);
    let idle = vu1.wait();
    t.check("VU1 and the GS are idle afterwards", idle);
    println!("status after the run {:x?}", vu1.status());

    // What did the program write? (Console only: on PC the reference is the program.)
    #[cfg(target_arch = "mips64")]
    {
        // The program writes its output over the triangles; the settings in front of
        // them must still be what was sent.
        let settings = vu1.memory(0, ps2_gs::vu1::OUTPUT);
        t.check(
            "VU1 memory holds the batch's settings",
            settings == batch.memory()[..ps2_gs::vu1::OUTPUT],
        );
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
    // Bottom left: (-0.75, -0.8) in the -1..1 screen.
    let blue = snap.pixel(cx - 240, cy + cy * 8 / 10) & 0xFF_FFFF;
    t.check(
        "a surface turned from the light is half as bright",
        blue & 0xFFFF == 0 && (0x7E..=0x81).contains(&(blue >> 16)),
    );
    t.check(
        "a triangle facing away is not drawn",
        snap.pixel(cx + 240, cy + cy * 8 / 10) & 0xFF_FFFF == BACKGROUND.pixel() & 0xFF_FFFF,
    );
    let background = BACKGROUND.pixel() & 0xFF_FFFF;
    let up = cy * 7 / 10;
    t.check(
        "triangles reaching in front of near, beyond far, or off to the side are skipped",
        snap.pixel(cx - 240, cy - up) & 0xFF_FFFF == background
            && snap.pixel(cx + 220, cy - up) & 0xFF_FFFF == background,
    );
    t.check(
        "a triangle crossing the far distance is still drawn",
        snap.pixel(cx, cy - up) & 0xFF_FFFF == 0x0080FF,
    );
    t.check(
        "background elsewhere",
        snap.pixel(10, 10) & 0xFF_FFFF == BACKGROUND.pixel() & 0xFF_FFFF,
    );
    t.finish();
}
