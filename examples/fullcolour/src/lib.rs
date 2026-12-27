//! Full colour: a picture file named `<picture>.full.png` keeps every colour.
//!
//! The build reduces an ordinary `.png` in `assets/` to at most 255 colours, so that the
//! engine can store it as a palette texture (one byte a pixel, a quarter of the video
//! memory). A picture whose name ends in `.full.png` is left alone: every colour is kept,
//! and it is stored with four bytes a pixel. This example has the SAME picture under both
//! kinds of name, shows the two side by side, and counts.
//!
//! The picture is a smooth gradient of 128 x 128 pixels in which every pixel has its own
//! colour (16,384 colours): red grows to the right, green downwards, blue along the
//! diagonal. On the left it is whole; on the right it is in bands, because 255 colours
//! are not enough for it (the build's reduction leaves this one 192, and moves a pixel's
//! red, green or blue by up to 19 of 255).
//!
//! The files (`make-assets.py` writes both, with the same pixels):
//!
//! | In `assets/`           | The build makes        | The game asks for        |
//! |------------------------|------------------------|--------------------------|
//! | `gradient.full.png`    | `gradient.qoi`         | `"gradient.qoi"`         |
//! | `gradient-reduced.png` | `gradient-reduced.qoi` | `"gradient-reduced.qoi"` |
//!
//! The `.full` is only a word to the build: it is taken out of the name, so the game
//! never writes it (`"gradient.full.qoi"` does not exist, and a check says so). That is
//! also why the two files here cannot be `gradient.full.png` and `gradient.png`: both
//! would become `gradient.qoi`. The build says which kind it made of each:
//!
//! ```text
//! assets: gradient-reduced.png -> gradient-reduced.qoi (128x128, palette)
//! assets: gradient.full.png -> gradient.qoi (128x128, all colours)
//! ```
//!
//! and `./x pc fullcolour --report` lists what each takes in video memory: 64 KB for the
//! full one, 17 KB for the reduced one (16 KB of pixels and 1 KB of palette). The game
//! measures the same two numbers itself, with [`Display::free_texture_kb`] before and
//! after each load.
//!
//! The full picture is exact: every pixel on the screen is the colour `make-assets.py`
//! wrote, with no rounding (QOI stores pictures without loss, and the screen has eight
//! bits for each of red, green and blue). The checks compare all 16,384.
//!
//! Nothing to steer, and nothing moves: the two pictures stand still. In the PC's
//! window and on the web page the show is the same, and the checks do not look.
//!
//! NOT RUN ON A CONSOLE YET: the numbers are those of the PC and web builds, which use
//! the software model of the graphics chip.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_ps2::{ClearColor, Color, Display, FrameStats, ImageError, Ps2Plugin, Sprite, Text};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(16, 16, 24);
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 20;

/// The names the game asks for: what the build made of `gradient.full.png` and of
/// `gradient-reduced.png`.
const FULL: &str = "gradient.qoi";
const REDUCED: &str = "gradient-reduced.qoi";

/// The picture's sides in pixels, as in `make-assets.py`.
const SIDE: u32 = 128;
/// Each picture pixel is shown as a square of this many screen pixels, so that the bands
/// of the reduced picture are easy to see.
const ZOOM: u32 = 2;
/// Where the two pictures' centres are (Bevy coordinates: the screen's middle is 0, 0).
const FULL_AT: (i32, i32) = (-150, 30);
const REDUCED_AT: (i32, i32) = (150, 30);

/// The most colours the build leaves an ordinary picture (`tools/assets.py`): 255, not
/// 256, so that a padded picture's transparent edge still fits in the palette.
const PALETTE_COLOURS: usize = 255;
/// Video memory the two kinds take for 128 x 128 pixels, in kilobytes: four bytes a
/// pixel, and one byte a pixel plus a palette of 256 colours.
const FULL_KB: u32 = 64;
const REDUCED_KB: u32 = 17;

/// The colour `make-assets.py` gave the pixel at `x`, `y`: the same formula.
fn source(x: u32, y: u32) -> u32 {
    rgb(x * 2, y * 2, x + y)
}

fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16
}

/// What happened while loading, for the checks.
#[derive(Resource, Default)]
struct Loaded {
    full_size: Option<(u32, u32)>,
    reduced_size: Option<(u32, u32)>,
    /// Video memory each picture took, in kilobytes.
    full_kb: u32,
    reduced_kb: u32,
    /// Whether asking for the name with `.full` still in it fails.
    full_in_name_is_missing: bool,
}

fn main() {
    println!("fullcolour");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Loaded>()
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut display: ResMut<Display>, mut loaded: ResMut<Loaded>) {
    // Each picture is loaded by the name the build gave it; the video memory that is
    // free is read before and after, which says what the picture took.
    let load = |display: &mut Display, name: &str| {
        let before = display.free_texture_kb();
        let texture = display.load_image_asset(name);
        if let Err(error) = &texture {
            println!("could not load {name}: {error:?}");
        }
        let file = ps2_rt::fs::asset(name).map_or(0, |bytes| bytes.len());
        let took = before - display.free_texture_kb();
        println!("{name}: a file of {file} bytes, {took} KB of video memory");
        (texture.ok(), took)
    };
    let (full, full_kb) = load(&mut display, FULL);
    let (reduced, reduced_kb) = load(&mut display, REDUCED);
    *loaded = Loaded {
        full_size: full.map(|texture| display.texture_size(texture)),
        reduced_size: reduced.map(|texture| display.texture_size(texture)),
        full_kb,
        reduced_kb,
        full_in_name_is_missing: matches!(
            display.load_image_asset("gradient.full.qoi"),
            Err(ImageError::File(_))
        ),
    };

    let shown = Vec2::splat((SIDE * ZOOM) as f32);
    for (texture, at) in [(full, FULL_AT), (reduced, REDUCED_AT)] {
        if let Some(texture) = texture {
            commands.spawn((
                Sprite::new(texture, shown),
                Transform::from_xyz(at.0 as f32, at.1 as f32, 0.0),
            ));
        }
    }
    let label = Color(230, 230, 240);
    let note = Color(150, 160, 190);
    for (text, scale, colour, x, y) in [
        ("ONE PICTURE, TWO FILE NAMES", 2, label, 0, 190),
        ("gradient.full.png", 1, label, FULL_AT.0, -112),
        ("every colour, 64 KB", 1, note, FULL_AT.0, -130),
        ("gradient-reduced.png", 1, label, REDUCED_AT.0, -112),
        ("at most 255 colours, 17 KB", 1, note, REDUCED_AT.0, -130),
    ] {
        commands.spawn((
            Text::new(text, scale, colour),
            Transform::from_xyz(x as f32, y as f32, 1.0),
        ));
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(stats: Res<FrameStats>, display: Res<Display>, loaded: Res<Loaded>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    t.check(
        "both pictures load by the names the build gave them",
        loaded.full_size.is_some() && loaded.reduced_size.is_some(),
    );
    t.check(
        "both have the size of the file, 128 by 128",
        loaded.full_size == Some((SIDE, SIDE)) && loaded.reduced_size == Some((SIDE, SIDE)),
    );
    t.check(
        "the name with .full in it does not exist for the game",
        loaded.full_in_name_is_missing,
    );
    t.check(
        "both pictures and five lines of text are drawn",
        stats.sprites == 2 && stats.texts == 5,
    );

    // What the screen shows of a picture: the colour of each of its pixels, read in the
    // middle of the square of screen pixels that shows it.
    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let half = (SIDE * ZOOM / 2) as i32;
    let read = |at: (i32, i32)| -> Vec<u32> {
        let (left, top) = (320 + at.0 - half, half_h - at.1 - half);
        let mut pixels = Vec::with_capacity((SIDE * SIDE) as usize);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let (sx, sy) = (left as u32 + x * ZOOM + 1, top as u32 + y * ZOOM + 1);
                pixels.push(snap.pixel(sx, sy) & 0x00FF_FFFF);
            }
        }
        pixels
    };
    let colours = |pixels: &[u32]| {
        let mut sorted = pixels.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        sorted.len()
    };
    let wanted: Vec<u32> = (0..SIDE * SIDE)
        .map(|i| source(i % SIDE, i / SIDE))
        .collect();
    // How far a shown pixel is from the source's, as the largest difference in one of
    // red, green and blue.
    let apart = |a: u32, b: u32| {
        (0..3)
            .map(|c| (a >> (c * 8) & 0xFF).abs_diff(b >> (c * 8) & 0xFF))
            .max()
            .unwrap_or(0)
    };

    let full = read(FULL_AT);
    let reduced = read(REDUCED_AT);
    let (full_colours, reduced_colours) = (colours(&full), colours(&reduced));
    let worst = reduced
        .iter()
        .zip(&wanted)
        .map(|(&shown, &source)| apart(shown, source))
        .max()
        .unwrap_or(0);
    let changed = reduced.iter().zip(&wanted).filter(|(a, b)| a != b).count();
    println!(
        "on screen: the full picture has {full_colours} colours, the reduced one {reduced_colours}"
    );
    println!(
        "the reduced picture: {changed} of {} pixels changed colour, by at most {worst} of 255",
        wanted.len()
    );

    t.check(
        "the full picture shows every one of its 16384 colours",
        full_colours == (SIDE * SIDE) as usize,
    );
    t.check(
        "every pixel of the full picture is exactly the colour the script wrote",
        full == wanted,
    );
    t.check(
        "the reduced picture shows at most 255 colours",
        reduced_colours <= PALETTE_COLOURS,
    );
    t.check(
        "the reduced picture still uses most of its palette",
        reduced_colours > 128,
    );
    t.check(
        "the reduced picture is the same gradient, in bands",
        changed > wanted.len() / 2 && worst <= 32,
    );
    t.check(
        "the full picture takes 64 KB of video memory",
        loaded.full_kb == FULL_KB,
    );
    t.check(
        "the reduced picture takes 17 KB, about a quarter",
        loaded.reduced_kb == REDUCED_KB,
    );
    t.check(
        "nothing shows outside the pictures",
        snap.pixel(320, half_h as u32 - 30) & 0x00FF_FFFF == BACKGROUND.pixel() & 0x00FF_FFFF,
    );
    println!("framebuffer crc32 = {:#010x}", snap.crc32());
    t.report();
}
