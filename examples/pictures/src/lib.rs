//! Pictures from files: loads QOI images at run time and draws them.
//!
//! The files are in `assets/` (drawn by `make-assets.py`) and are read as `host:<name>`:
//! over the network on a console, from the run folder on a PC, preloaded by the page on the
//! web. One picture is also built into the program with `include_bytes!`, which needs no
//! file access at all.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_ps2::{
    ClearColor, Color, Display, FrameStats, Image, ImageError, Ps2Plugin, Sprite, Text,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(24, 20, 36);
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 20;
/// Checksum of the test picture on a PAL console (640x512), reproduced by the PC and web builds.
const PAL_CRC32: u32 = 0xdd66_5415;

/// What happened while loading, for the checks.
#[derive(Resource, Default)]
struct Loaded {
    files: u32,
    sizes_ok: bool,
    missing_is_error: bool,
    garbage_is_error: bool,
}

fn main() {
    println!("pictures");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Loaded>()
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut display: ResMut<Display>, mut loaded: ResMut<Loaded>) {
    let mut load = |display: &mut Display, name: &str| match display.load_image_file(name) {
        Ok(texture) => {
            loaded.files += 1;
            Some(texture)
        }
        Err(error) => {
            println!("could not load {name}: {error:?}");
            None
        }
    };
    let hills = load(&mut display, "host:hills.qoi");
    let lantern = load(&mut display, "host:lantern.qoi");
    let shade = load(&mut display, "host:shade.qoi");
    // The same lantern, built into the program instead of read from a file.
    let built_in = Image::from_qoi(include_bytes!("../assets/lantern.qoi"))
        .map(|image| display.load_image(&image));

    loaded.sizes_ok = hills.map(|t| display.texture_size(t)) == Some((100, 60))
        && lantern.map(|t| display.texture_size(t)) == Some((48, 64))
        && shade.map(|t| display.texture_size(t)) == Some((8, 8));
    loaded.missing_is_error = matches!(
        display.load_image_file("host:no-such-picture.qoi"),
        Err(ImageError::File(_))
    );
    loaded.garbage_is_error = Image::from_qoi(b"this is not a picture").is_err();
    println!(
        "video memory free for textures: {} KB",
        display.free_texture_kb()
    );

    if let Some(hills) = hills {
        // 100x60 shown at 4x: a picture whose sides are not powers of two.
        commands.spawn((
            Sprite::new(hills, Vec2::new(400.0, 240.0)),
            Transform::from_xyz(0.0, 60.0, 0.0),
        ));
    }
    if let (Some(lantern), Some(shade)) = (lantern, shade) {
        for (i, x) in [-120.0f32, 0.0, 120.0].into_iter().enumerate() {
            // A soft shadow under each lantern, then the lantern itself.
            commands.spawn((
                Sprite::new(shade, Vec2::new(72.0, 24.0)),
                Transform::from_xyz(x + 6.0, -8.0, 1.0),
            ));
            let scale = 1.0 + i as f32;
            commands.spawn((
                Sprite::new(lantern, Vec2::new(48.0, 64.0) * scale),
                Transform::from_xyz(x, 60.0, 2.0),
            ));
        }
    }
    if let Ok(built_in) = built_in {
        commands.spawn((
            Sprite::new(built_in, Vec2::new(48.0, 64.0)),
            Transform::from_xyz(-260.0, -150.0, 2.0),
        ));
    }
    commands.spawn((
        Text::new("PICTURES FROM FILES", 3, Color(255, 240, 200)),
        Transform::from_xyz(0.0, -110.0, 3.0),
    ));
    commands.spawn((
        Text::new("hills.qoi  lantern.qoi  shade.qoi", 1, Color(160, 170, 210)),
        Transform::from_xyz(0.0, -150.0, 3.0),
    ));
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(stats: Res<FrameStats>, display: Res<Display>, loaded: Res<Loaded>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} sprites, work {} us",
        stats.frame, stats.sprites, stats.work_micros
    );
    t.check("three picture files loaded", loaded.files == 3);
    t.check("pictures keep their own sizes", loaded.sizes_ok);
    t.check("a missing file is an error", loaded.missing_is_error);
    t.check(
        "a file that is not a picture is an error",
        loaded.garbage_is_error,
    );
    t.check(
        "everything is drawn",
        stats.sprites == 8 && stats.texts == 2,
    );

    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    // Screen position of a point given in Bevy coordinates (centre origin, y up); colour only.
    let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32) & 0x00FF_FFFF;
    let rgb = |r: u32, g: u32, b: u32| r | g << 8 | b << 16;

    // Hills picture: 400x240 centred on (0, 60). Its top-left pixel is sky (40, 60, 140).
    t.check(
        "hills: top-left sky colour",
        at(-199, 179) == rgb(40, 60, 140),
    );
    // Its bottom-right pixel is the near hill: row 59 of the picture, green 110 - (59 - 46).
    t.check(
        "hills: bottom-right hill colour",
        at(198, -58) == rgb(30, 97, 60),
    );
    t.check(
        "hills: no padding shows outside the picture",
        at(202, 60) == rgb(24, 20, 36) && at(0, -62) == rgb(24, 20, 36),
    );
    // The built-in lantern at (-260, -150), 1:1: its cord is at picture (23..24, 0..7).
    t.check(
        "built-in lantern: cord colour",
        at(-260 - 24 + 23, -150 + 32 - 2) == rgb(90, 70, 50),
    );
    t.check(
        "built-in lantern: transparent corner",
        at(-260 - 24 + 1, -150 + 32 - 1) == rgb(24, 20, 36),
    );

    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:pictures.raw", &bytes);
    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if display.screen.height == 512 && PAL_CRC32 != 0 {
        t.check("picture is identical to the reference", crc == PAL_CRC32);
    }
    t.report();
}
