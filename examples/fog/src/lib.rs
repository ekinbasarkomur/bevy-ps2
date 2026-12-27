//! Fog: fog by distance over a world-sized view, on the vector unit.
//!
//! Nine blocks stand in a fan from 5 to 99.5 metres in front of the camera (which sees to
//! 100), each bigger the further it is, so that all of them cover about the same part of
//! the screen. The [`Fog`] resource is switched on, changed while the program runs
//! (another start, end and colour), taken out again, and finally put back under
//! coloured lights ([`Ambient`]). Each look reads the middle of every block's front and
//! checks it against what the graphics chip's fog makes of the block's own colour.
//!
//! The numbers are only examples: any start, end and colour work the same way. The
//! first fog is a game world's (from 45 to 95 metres, the camera's far end at 100); the
//! second a thick one (10 to 40 metres).
//!
//! On a console the fogged blocks are drawn by the vector unit, with the two programs
//! with fog (`crates/ps2-gs/vu/mesh_fog.vsm`, `mesh_lit_fog.vsm`); on PC and web by their
//! Rust references and the software model of the graphics chip. It passed on a console, with
//! another checksum (0x619d5df7) than the software model's (0x6f0844ce): see
//! `console-todo/fog.md`.
//!
//! Nothing to steer. In the PC's window and on the web page the show is the same, and
//! the checks do not look.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{
    Ambient, Camera3d, ClearColor, Color, Display, Fog, FrameStats, Mesh, Mesh3d, Meshes,
    Ps2Plugin, Text,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// The camera: at head height, looking straight along −z, seeing to 100 metres.
const EYE: Vec3 = Vec3::new(0.0, 2.0, 0.0);
const FOV: f32 = 60.0;
const FAR: f32 = 100.0;
/// How far away each block stands (its middle), and how big it is for its distance.
const DISTANCES: [f32; 9] = [5.0, 20.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 99.5];
const SIZE: f32 = 0.08;
const BLOCK_COLOUR: Color = Color(220, 80, 40);
const BACKGROUND: Color = Color(20, 30, 60);
const GROUND_COLOUR: Color = Color(60, 100, 50);

/// Two fogs: a game world's, and a thick one in another colour.
const WIDE: (Color, f32, f32) = (Color(170, 180, 190), 45.0, 95.0);
const THICK: (Color, f32, f32) = (Color(150, 110, 170), 10.0, 40.0);

/// The steps (one step is one frame): each look is a few frames after a change.
const LOOK_CLEAR: u32 = 10;
const WIDE_ON: u32 = 11;
const LOOK_WIDE: u32 = 20;
const THICK_ON: u32 = 21;
const LOOK_THICK: u32 = 30;
const FOG_OFF: u32 = 31;
const LOOK_OFF: u32 = 40;
const LIGHTS_ON: u32 = 41;
const LOOK_LIGHTS: u32 = 50;

/// What the checks keep between frames.
#[derive(Resource, Default)]
struct Story {
    /// Updates so far, and the one the picture on screen was drawn from.
    step: u32,
    shown: Option<u32>,
    checks: Checks,
    /// The blocks without fog.
    clear: Option<[u32; 9]>,
}

fn main() {
    println!("fog");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, script)
        .add_systems(bevy_app::First, checks)
        .run();
}

/// Where block `i` stands: fanned out across the screen from left to right.
fn block_at(i: usize) -> Vec3 {
    let d = DISTANCES[i];
    Vec3::new(d * (-0.5 + 0.11 * i as f32), EYE.y, -d)
}

fn setup(mut commands: Commands, display: Res<Display>, mut meshes: ResMut<Meshes>) {
    commands.spawn((
        Camera3d {
            fov_degrees: FOV,
            near: 0.5,
            far: FAR,
        },
        Transform::from_translation(EYE),
    ));

    // The ground: short pieces (fog is worked out at the corners of triangles), out to
    // the camera's far end.
    let (mut positions, mut triangles) = (Vec::new(), Vec::new());
    for row in 0..=25u16 {
        let z = -1.0 - 4.0 * row as f32;
        positions.extend([Vec3::new(-60.0, 0.0, z), Vec3::new(60.0, 0.0, z)]);
        if row > 0 {
            let at = row * 2;
            triangles.extend([[at - 2, at - 1, at], [at - 1, at + 1, at]]);
        }
    }
    let ground = meshes.add(Mesh::new(positions, triangles));
    let mut ground = Mesh3d::new(ground, GROUND_COLOUR);
    ground.unlit = true;
    commands.spawn((ground, Transform::default()));

    // The blocks: lit, every front facing the camera, so that without fog all fronts
    // have the same colour.
    let block = meshes.add(Mesh::cuboid(Vec3::ONE));
    for (i, distance) in DISTANCES.into_iter().enumerate() {
        commands.spawn((
            Mesh3d::new(block, BLOCK_COLOUR),
            Transform::from_translation(block_at(i)).with_scale(Vec3::splat(distance * SIZE)),
        ));
    }

    let half_h = display.screen.height as f32 / 2.0;
    commands.spawn((
        Text::new("FOG", 2, Color(255, 255, 255)),
        Transform::from_xyz(-250.0, half_h - 40.0, 1.0),
    ));
}

fn fog_of((color, start, end): (Color, f32, f32)) -> Fog {
    Fog::new(color, start, end)
}

/// Switches the fog on, changes it, takes it out, and puts it back under coloured lights.
fn script(mut commands: Commands, mut story: ResMut<Story>) {
    match story.step {
        WIDE_ON => commands.insert_resource(fog_of(WIDE)),
        // Inserting it again replaces it: a game can change its fog at any time.
        THICK_ON => commands.insert_resource(fog_of(THICK)),
        FOG_OFF => commands.remove_resource::<Fog>(),
        LIGHTS_ON => {
            commands.insert_resource(Ambient::new(Color(235, 235, 245), Color(120, 120, 110)));
            commands.insert_resource(fog_of(THICK));
        }
        _ => {}
    }
    story.shown = Some(story.step);
    story.step += 1;
}

/// Where a point of the world is on screen: the camera looks straight along −z.
fn on_screen(display: &Display, point: Vec3) -> (u32, u32) {
    let half = FOV.to_radians() / 2.0;
    let zoom = ps2_rt::float::cos(half) / ps2_rt::float::sin(half);
    let (half_w, half_h) = (
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    let p = point - EYE;
    let (x, y) = (p.x * zoom / (4.0 / 3.0) / -p.z, p.y * zoom / -p.z);
    ((half_w + x * half_w) as u32, (half_h - y * half_h) as u32)
}

/// How far apart two colours are: the sum over red, green and blue.
fn apart(a: u32, b: u32) -> u32 {
    (0..3)
        .map(|i| (a >> (8 * i) & 0xFF).abs_diff(b >> (8 * i) & 0xFF))
        .sum()
}

/// Whether two colours differ by no more than `by` in each of red, green and blue.
fn within(a: u32, b: u32, by: u32) -> bool {
    (0..3).all(|i| (a >> (8 * i) & 0xFF).abs_diff(b >> (8 * i) & 0xFF) <= by)
}

/// What the documentation of the graphics chip says a pixel is under fog: `f` parts in
/// 256 of its own colour, the rest the fog's.
fn mixed(colour: u32, fog: u32, f: u32) -> u32 {
    (0..3)
        .map(|i| {
            let (own, fog) = (colour >> (8 * i) & 0xFF, fog >> (8 * i) & 0xFF);
            ((own * f + fog * (256 - f)) >> 8) << (8 * i)
        })
        .sum()
}

/// The checks every fogged look makes: blocks nearer than the start as without fog,
/// each further one nearer the fog's colour, a block in the fog mixed by its distance,
/// a block beyond the end the fog's colour and nothing else.
fn fogged_checks(
    t: &mut Checks,
    name: &str,
    fog: (Color, f32, f32),
    blocks: &[u32; 9],
    clear: &[u32; 9],
) {
    let colour = fog.0.pixel() & 0xFF_FFFF;
    let gs = ps2_gs::vu1::Fog {
        color: [fog.0.0, fog.0.1, fog.0.2],
        start: fog.1,
        end: fog.2,
    };
    // The depth of each block's front, which is what fog is measured by.
    let depth = |i: usize| DISTANCES[i] - DISTANCES[i] * SIZE / 2.0;
    let (mut before, mut inside, mut beyond) = (true, true, true);
    let mut fewer = true;
    let mut counted = [0; 3];
    for i in 0..DISTANCES.len() {
        let f = gs.at(depth(i)) as u32;
        if f == 255 {
            counted[0] += 1;
            // (Not exactly the same: with fog switched on, "no fog" is 255 parts in 256.)
            before &= within(blocks[i], clear[i], 1);
        } else if f == 0 {
            counted[2] += 1;
            beyond &= blocks[i] == colour;
        } else {
            counted[1] += 1;
            let want = mixed(clear[i], colour, f);
            if !within(blocks[i], want, 3) {
                println!(
                    "  {name}: block {i} is {:06x}, the mix says {want:06x}",
                    blocks[i]
                );
                inside = false;
            }
        }
        if i > 0 && f < 255 && gs.at(depth(i - 1)) > 0 {
            fewer &= apart(blocks[i], colour) < apart(blocks[i - 1], colour);
        }
    }
    println!("  {name}: blocks before / in / beyond the fog {counted:?}");
    t.check(
        &alloc::format!("{name}: blocks nearer than its start look as without it"),
        before && counted[0] > 0,
    );
    t.check(
        &alloc::format!("{name}: each block further into it is nearer its colour"),
        fewer,
    );
    t.check(
        &alloc::format!(
            "{name}: a block in it is its own colour and the fog's, mixed by its distance"
        ),
        inside && counted[1] > 0,
    );
    t.check(
        &alloc::format!("{name}: a block beyond its end is its colour and nothing else"),
        beyond && counted[2] > 0,
    );
}

fn checks(display: Res<Display>, stats: Res<FrameStats>, mut story: ResMut<Story>) {
    if !bevy_ps2::self_play() {
        return;
    }
    let Some(shown) = story.shown else {
        return;
    };
    if ![LOOK_CLEAR, LOOK_WIDE, LOOK_THICK, LOOK_OFF, LOOK_LIGHTS].contains(&shown) {
        return;
    }
    let screen = &display.screen;
    let snap = Snapshot::take(screen);
    let look = |at: (u32, u32)| snap.pixel(at.0, at.1) & 0xFF_FFFF;
    let blocks: [u32; 9] = core::array::from_fn(|i| {
        let front = block_at(i) + Vec3::Z * (DISTANCES[i] * SIZE / 2.0);
        look(on_screen(&display, front))
    });
    println!("frame {} (step {shown}): blocks {blocks:06x?}", stats.frame);
    println!(
        "  {} triangles, work {} us (3D {} us), vu1 {}",
        stats.triangles,
        stats.work_micros,
        stats.draw_3d_micros,
        display.uses_vu1()
    );
    let mut t = core::mem::take(&mut story.checks);
    match shown {
        LOOK_CLEAR => {
            t.check(
                "without fog every block's front has the same colour, near or far",
                blocks.iter().all(|b| *b == blocks[0])
                    && apart(blocks[0], BACKGROUND.pixel() & 0xFF_FFFF) > 100,
            );
            story.clear = Some(blocks);
        }
        LOOK_WIDE | LOOK_THICK => {
            let clear = story.clear.expect("the look without fog comes first");
            let (name, fog) = if shown == LOOK_WIDE {
                ("the fog from 45 to 95 metres", WIDE)
            } else {
                ("the fog from 10 to 40 metres", THICK)
            };
            fogged_checks(&mut t, name, fog, &blocks, &clear);
        }
        LOOK_OFF => {
            let clear = story.clear.expect("the look without fog comes first");
            t.check(
                "with the fog taken out, every block is as it was before",
                blocks == clear,
            );
        }
        _ => {
            // Under coloured lights the blocks have other colours: the nearest one, before
            // the fog, is the one to compare with.
            let colour = THICK.0.pixel() & 0xFF_FFFF;
            let gs = ps2_gs::vu1::Fog {
                color: [THICK.0.0, THICK.0.1, THICK.0.2],
                start: THICK.1,
                end: THICK.2,
            };
            let f = gs.at(DISTANCES[1] - DISTANCES[1] * SIZE / 2.0) as u32;
            t.check(
                "under coloured lights: a block before the fog is not its colour, one in it is mixed, one beyond is its colour",
                apart(blocks[0], colour) > 60
                    && within(blocks[1], mixed(blocks[0], colour, f), 3)
                    && blocks[3..].iter().all(|b| *b == colour),
            );
            // The picture is kept beside the program, for comparing a console's with
            // this one. The checksum is the software model's.
            let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
            let _ = ps2_rt::fs::write("host:fog.raw", &bytes);
            println!(
                "framebuffer crc32 = {:#010x} (the software model's: not measured on a console)",
                snap.crc32()
            );
            t.report();
            return;
        }
    }
    story.checks = t;
}
