//! More video memory than a PS2 has, on a PC and in a browser: an experiment, not a console.
//!
//! A PS2 has 4 MB of video memory, and so has every build unless it is asked for more: a
//! PC or web build can be started with `PS2_VRAM_MB=8`, with `?vram=8` in the page's
//! address, or with `vram_mb = 8` under `[package.metadata.ps2]` in the game's Cargo.toml.
//! This example has that last line, so `./x pc bigvram --test` and `./x web bigvram --test`
//! run it with 8 MB, and `PS2_VRAM_MB=4 ./x pc bigvram --test` as a PS2 would. On a console
//! it is always a PS2. It runs both ways and says which:
//!
//! - with a PS2's 4 MB it loads three textures, as any game could;
//! - with 8 MB or more it loads seventeen, over 4 MB of them: more than a console's whole
//!   video memory. Most then lie past the 4 MB that the graphics chip's registers can name.
//!
//! Either way every texture is shown as a tile, the last 32-bit one also on a ball (so 2D
//! and 3D both draw from it), and the checks read each tile's colour back from the picture.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Color, Display, FrameStats, Mesh, Mesh3d, Meshes, Ps2Plugin, Sprite,
    Text, TextureId,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(18, 20, 34);
const CHECK_FRAME: u32 = 10;
/// Kilobytes of video memory a PS2 has.
const PS2_KB: u32 = 4096;
/// A texture's side in pixels. As 32-bit pixels that is 256 KB a texture, as a palette
/// texture 64 KB and 1 KB of palette.
const SIDE: u32 = 256;
/// Textures loaded with a PS2's video memory, and with more (the last is a palette one).
const FEW: usize = 3;
const MANY: usize = 17;
/// A tile on screen and the gap between two, in pixels.
const TILE: f32 = 56.0;
const STEP: f32 = 64.0;

/// What `setup` found and did, for the checks.
#[derive(Resource)]
struct Loaded {
    /// Free video memory before and after loading, in KB.
    free_before: u32,
    free_after: u32,
    count: usize,
}

fn main() {
    println!("bigvram");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}

/// The colour of texture `index`: every one its own.
fn colour(index: usize) -> (u32, u32, u32) {
    let i = index as u32;
    (40 + i * 12, 230 - i * 11, 60 + i * 37 % 160)
}

/// Texture `index`: its colour, with a darker frame so a tile looks like a picture.
fn picture(index: usize) -> Vec<u32> {
    let (r, g, b) = colour(index);
    let pixel = |r: u32, g: u32, b: u32| r | g << 8 | b << 16 | 0x80 << 24;
    let mut pixels = vec![pixel(r, g, b); (SIDE * SIDE) as usize];
    for y in 0..SIDE {
        for x in 0..SIDE {
            if x.min(y).min(SIDE - 1 - x).min(SIDE - 1 - y) < 24 {
                pixels[(y * SIDE + x) as usize] = pixel(r / 2, g / 2, b / 2);
            }
        }
    }
    pixels
}

/// Where tile `index` is on screen (Bevy coordinates: centre origin, y up): rows of nine.
fn place(index: usize) -> (f32, f32) {
    (
        -256.0 + STEP * (index % 9) as f32,
        150.0 - STEP * (index / 9) as f32,
    )
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, mut display: ResMut<Display>) {
    let total = display.video_memory_kb();
    let free_before = display.free_texture_kb();
    // Which mode this run is in. More than a PS2's memory but not enough for the seventeen
    // textures (5 to 7 MB) is neither: say so and load the few.
    let count = if total >= 2 * PS2_KB { MANY } else { FEW };
    if total == PS2_KB {
        println!("mode: a PS2's 4 MB of video memory ({free_before} KB free for textures)");
    } else {
        println!(
            "mode: {} MB of video memory, more than a PS2's 4: NOT a console ({free_before} KB free for textures)",
            total / 1024
        );
        if count == FEW {
            println!("(the large set of textures needs 8 MB: loading the small one)");
        }
    }

    let mut textures: Vec<TextureId> = Vec::new();
    for index in 0..count {
        let pixels = picture(index);
        textures.push(if index + 1 == count {
            // The last one as a palette texture (it has two colours): its palette is the
            // very last thing in video memory.
            display.load_image(&ps2_image::Image {
                width: SIDE,
                height: SIDE,
                pixels,
            })
        } else {
            display.load_texture(SIDE, SIDE, &pixels)
        });
    }
    let free_after = display.free_texture_kb();
    println!(
        "{count} textures loaded, {} KB of them; {free_after} KB free",
        free_before - free_after
    );

    for (index, texture) in textures.iter().enumerate() {
        let (x, y) = place(index);
        commands.spawn((
            Sprite::new(*texture, Vec2::splat(TILE)),
            Transform::from_xyz(x, y, 1.0),
        ));
    }
    // A ball wrapped in the last 32-bit texture: 3D draws from it by another path than 2D.
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let ball = meshes.add(Mesh::sphere(1.5, 8, 12));
    commands.spawn((
        Mesh3d {
            unlit: true,
            ..Mesh3d::new(ball, Color(255, 255, 255)).textured(textures[count - 2])
        },
        Transform::from_xyz(0.0, -2.0, 0.0),
    ));
    commands.spawn((
        Text::new(
            format!("{} MB VIDEO MEMORY: {count} TEXTURES", total / 1024),
            2,
            Color(230, 230, 240),
        ),
        Transform::from_xyz(0.0, 215.0, 2.0),
    ));
    commands.insert_resource(Loaded {
        free_before,
        free_after,
        count,
    });
}

fn checks(stats: Res<FrameStats>, display: Res<Display>, loaded: Res<Loaded>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    let total = display.video_memory_kb();
    let count = loaded.count;
    // 256 KB for each 32-bit texture; 64 KB and a 1 KB palette for the last.
    let size = (count as u32 - 1) * 256 + 65;
    t.check(
        "free video memory went down by the textures' size",
        loaded.free_before - loaded.free_after == size,
    );
    if count == MANY {
        t.check(
            "the textures alone are more than a PS2's video memory",
            size > PS2_KB && total > PS2_KB,
        );
    } else {
        t.check(
            "the small set of textures fits in what a PS2 has free",
            size < loaded.free_before.min(PS2_KB),
        );
    }
    // Video memory is not RAM: however much there is, none of it comes out of the game's
    // heap, which holds little more here than one picture at a time.
    println!(
        "most RAM in use at once: {} KB",
        ps2_rt::heap::peak() / 1024
    );
    t.check(
        "video memory is not taken from the game's RAM",
        ps2_rt::heap::peak() < 3 * 1024 * 1024,
    );
    t.check(
        "all tiles and the ball are drawn",
        stats.sprites as usize == count && stats.triangles > 50,
    );

    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32) & 0x00FF_FFFF;
    let rgb = |(r, g, b): (u32, u32, u32)| r | g << 8 | b << 16;
    // Every tile shows its own texture: the colour in the middle, the darker frame at the
    // edge. A texture stored over another, or read from the wrong place, fails here.
    let shown = |index: usize| {
        let (x, y) = place(index);
        let (r, g, b) = colour(index);
        let edge = (TILE / 2.0) as i32 - 2;
        at(x as i32, y as i32) == rgb((r, g, b))
            && at(x as i32 - edge, y as i32) == rgb((r / 2, g / 2, b / 2))
    };
    t.check("the first texture shows its colour", shown(0));
    t.check("every texture shows its own colour", (0..count).all(shown));
    t.check(
        "the last texture (a palette one, last in video memory) shows its colour",
        shown(count - 1),
    );
    // The ball's middle, 2 units below the centre: the last 32-bit texture's colour. 3D
    // colours are not exact to the last bit, so a little off is allowed.
    let (r, g, b) = colour(count - 2);
    let ball = at(0, -(2.0 * 41.0) as i32);
    let near = |have: u32, want: u32| have.abs_diff(want) <= 6;
    println!("ball: {:#08x}, its texture: {:#08x}", ball, rgb((r, g, b)));
    t.check(
        "a 3D mesh shows the last 32-bit texture",
        near(ball & 0xFF, r) && near(ball >> 8 & 0xFF, g) && near(ball >> 16 & 0xFF, b),
    );
    t.check(
        "background between the tiles",
        at(-256 + 32, 150) == BACKGROUND.pixel() & 0x00FF_FFFF,
    );

    if total == PS2_KB {
        println!("ran with a PS2's 4 MB of video memory");
    } else {
        println!(
            "ran with {} MB of video memory: an experiment, not a console",
            total / 1024
        );
    }
    println!("framebuffer crc32 = {:#010x}", snap.crc32());
    t.report();
}
