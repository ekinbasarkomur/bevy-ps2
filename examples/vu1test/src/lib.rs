//! The vector unit, step by step: loads the VU1 program, runs it on eight triangles (two
//! plain ones, one lit at an angle, one facing away, three that reach outside what can be
//! drawn, one that crosses the far distance), compares what it wrote into its memory with
//! the Rust reference, and checks the picture. Then the same for the second program,
//! the one with coloured lights, on five triangles of its own.
//!
//! The two programs with fog and moving texture points (`mesh_fog.vsm`,
//! `mesh_lit_fog.vsm`) have their batches here too, compared with their references on a
//! console once the programs are assembled and loaded there; until then that step says
//! that it is skipped. On PC and web the reference is the program, and the step checks
//! nothing.
//!
//! Each step prints before it starts, so a problem shows where it happened.
#![no_std]
extern crate alloc;
use ps2_gs::vu1::{Batch, Fog, Lights, Setup, Vu1, corner, reference, reference_lit};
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
        lights: None,
        fog: None,
        scroll: [0.0; 2],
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

    // The second program: coloured lights. A red light shining from the viewer's side,
    // a dim green one from above, a very strong white one from behind the triangles;
    // blue light from the sky and a little green thrown back by the ground.
    let lights = Lights {
        towards: [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
        colors: [[1.0, 0.0, 0.0], [0.0, 0.5, 0.0], [2.0, 2.0, 2.0]],
        up: [0.0, 1.0, 0.0],
        sky: [0.0, 0.0, 0.5],
        ground: [0.0, 0.25, 0.0],
    };
    let lit_setup = Setup {
        lights: Some(&lights),
        ..setup
    };
    let mut lit = Batch::new(&screen, &lit_setup);
    t.check("a batch with coloured lights knows it", lit.lit());
    // White, left of the middle, facing the red light squarely.
    lit.triangles(&triangle(
        [[-0.9, -0.15, 0.5], [-0.6, -0.15, 0.5], [-0.75, 0.15, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ));
    // White, right of the middle, tilted 60 degrees up: half the red light, most of the
    // green one, more sky than ground.
    lit.triangles(&triangle(
        [[0.78, -0.4, 0.5], [0.98, -0.4, 0.5], [0.88, -0.15, 0.5]],
        [0.0, 0.8660254, 0.5],
        [1.0, 1.0, 1.0],
    ));
    // Orange, below the middle to the left, its surface towards the strong white light:
    // twice full brightness stops at full, and the corner's own colour still applies.
    lit.triangles(&triangle(
        [[-0.5, -0.9, 0.5], [-0.2, -0.9, 0.5], [-0.35, -0.6, 0.5]],
        [0.0, 0.0, -1.0],
        [1.0, 0.5, 0.25],
    ));
    // White, bottom middle, listed clockwise: faces away, not drawn.
    lit.triangles(&triangle(
        [[-0.15, -0.9, 0.5], [0.0, -0.6, 0.5], [0.15, -0.9, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ));
    // White, right of that, one corner far off to the side: skipped.
    lit.triangles(&triangle(
        [[0.25, -0.9, 0.5], [9.0, -0.9, 0.5], [0.4, -0.6, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ));
    lit.finish();
    let expected_lit = reference_lit(lit.memory(), lit.len());
    t.check(
        "the batch says what its program will send",
        lit.expected() == expected_lit,
    );
    println!("running the lit program on {} triangles", lit.len());
    let ran = vu1.draw(&mut lit) && vu1.flush();
    t.check("VU1 ran the lit batch", ran);
    let idle = vu1.wait();
    t.check("VU1 and the GS are idle after the lit batch", idle);
    #[cfg(target_arch = "mips64")]
    {
        let settings = vu1.memory(0, ps2_gs::vu1::LIT_OUTPUT);
        t.check(
            "VU1 memory holds the lit batch's settings",
            settings == lit.memory()[..ps2_gs::vu1::LIT_OUTPUT],
        );
        let output = vu1.memory(ps2_gs::vu1::LIT_OUTPUT, expected_lit.len());
        let same = output == expected_lit;
        t.check("the lit program's output equals the reference", same);
        if !same {
            for (i, (got, want)) in output.iter().zip(&expected_lit).enumerate() {
                if got != want {
                    println!("  lit output[{i}] = {got:#034x}, reference {want:#034x}");
                }
            }
        }
    }

    // The two programs with fog and moving texture points. Depth must differ between
    // corners for fog to differ: this matrix makes a corner's w half a unit more than
    // its z (and the guard keeps doing what it does).
    let [g0, g1, g2, g3] = identity;
    let deep = [
        g0,
        g1,
        [0, 1, 2, 3].map(|i| g2[i] + g3[i]),
        g3.map(|v| v * 0.5),
    ];
    // Where a corner must be put to be seen at (x, y) of the −1..1 screen at depth z.
    let seen_at = |x: f32, y: f32, z: f32| [x * (0.5 + z), y * (0.5 + z), z];
    let fog_setup = Setup {
        matrix: deep,
        // No fog up to w = 0.6, nothing but fog from w = 1.4.
        fog: Some(Fog {
            color: [200, 200, 200],
            start: 0.6,
            end: 1.4,
        }),
        scroll: [0.25, 0.5],
        ..setup
    };
    for lit in [false, true] {
        let setup = Setup {
            lights: lit.then_some(&lights),
            ..fog_setup
        };
        let mut fogged = Batch::new(&screen, &setup);
        // Left of the middle, above the lit triangle: one corner nearer than the fog
        // begins (its value stops at 255), one halfway into it, one beyond its end (0).
        fogged.triangles(&triangle(
            [
                seen_at(-0.95, 0.25, 0.05),
                seen_at(-0.65, 0.25, 0.5),
                seen_at(-0.8, 0.5, 1.0),
            ],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
        ));
        // The same place, listed clockwise: faces away, so its last corner carries
        // the "do not draw" bit and its fog value in one word.
        fogged.triangles(&triangle(
            [
                seen_at(-0.95, 0.25, 0.5),
                seen_at(-0.8, 0.5, 0.5),
                seen_at(-0.65, 0.25, 0.5),
            ],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
        ));
        // One corner far off to the side: skipped.
        fogged.triangles(&triangle(
            [
                seen_at(-0.95, 0.25, 0.5),
                seen_at(9.0, 0.25, 0.5),
                seen_at(-0.8, 0.5, 0.5),
            ],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
        ));
        fogged.finish();
        let expected_fogged = fogged.expected();
        let name = if lit { "mesh_lit_fog" } else { "mesh_fog" };
        if !ps2_gs::vu1::fog_ready() {
            println!(
                "skipped: {name}.vsm is not assembled and loaded yet (see console-todo/fog.md)"
            );
            continue;
        }
        #[cfg(not(target_arch = "mips64"))]
        println!("{name}: here its reference is the program; compared on a console only");
        #[cfg(target_arch = "mips64")]
        {
            println!("running {name} on {} triangles", fogged.len());
            let ran = vu1.draw(&mut fogged) && vu1.flush();
            let idle = vu1.wait();
            let output_at = if lit {
                ps2_gs::vu1::LIT_FOG_OUTPUT
            } else {
                ps2_gs::vu1::FOG_OUTPUT
            };
            let output = vu1.memory(output_at, expected_fogged.len());
            let same = output == expected_fogged;
            let (ran_it, equal) = if lit {
                (
                    "VU1 ran the batch with coloured lights and fog",
                    "the program with coloured lights and fog equals its reference",
                )
            } else {
                (
                    "VU1 ran the batch with fog",
                    "the program with fog equals its reference",
                )
            };
            t.check(ran_it, ran && idle);
            t.check(equal, same);
            if !same {
                for (i, (got, want)) in output.iter().zip(&expected_fogged).enumerate() {
                    if got != want {
                        println!("  {name} output[{i}] = {got:#034x}, reference {want:#034x}");
                    }
                }
            }
        }
        let _ = &expected_fogged;
    }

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
    // The lit triangles. Each channel within one step of what the sums say.
    let close = |pixel: u32, want: (u32, u32, u32)| {
        let near = |got: u32, want: u32| got.abs_diff(want) <= 1;
        near(pixel & 0xFF, want.0)
            && near(pixel >> 8 & 0xFF, want.1)
            && near(pixel >> 16 & 0xFF, want.2)
    };
    let at = |x: f32, y: f32| {
        snap.pixel(
            (cx as f32 + x * cx as f32) as u32,
            (cy as f32 - y * cy as f32) as u32,
        )
    };
    // Red light in full, an eighth of green and a quarter of blue from all around.
    t.check(
        "a lit surface adds its lights' colours to the sky's and the ground's",
        close(at(-0.75, -0.05), (255, 32, 64)),
    );
    // 0.5 red; 0.866 x 0.5 green plus a little; nearly all of the sky's blue.
    t.check(
        "a tilted surface gets each light by how it faces it, and more sky than ground",
        close(at(0.88, -0.3), (128, 115, 119)),
    );
    t.check(
        "light stronger than full stops at full, times the corner's own colour",
        close(at(-0.35, -0.8), (255, 128, 64)),
    );
    t.check(
        "the lit program skips what faces away or reaches outside",
        at(0.0, -0.8) & 0xFF_FFFF == background && at(0.35, -0.8) & 0xFF_FFFF == background,
    );
    t.check(
        "background elsewhere",
        snap.pixel(10, 10) & 0xFF_FFFF == BACKGROUND.pixel() & 0xFF_FFFF,
    );
    t.finish();
}
