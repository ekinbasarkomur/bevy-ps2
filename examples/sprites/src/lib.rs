//! Textures and text: sprites at several sizes, tints and opacities, and the built-in font.
//! The art is generated in code (a gem and a checker pattern), so the example needs no files.
//!
//! After the checks, the big gem follows the controller and the counter runs.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::Vec2;
use bevy_ps2::{ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad, Sprite, Text};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(20, 24, 48);
const PANEL: Color = Color(200, 60, 60);
/// Frame at which the automatic checks run; nothing moves before it.
const CHECK_FRAME: u32 = 30;
/// Checksum of the test picture on a PAL console (640x512), reproduced by the PC and web builds.
const PAL_CRC32: u32 = 0x8ed3_48e4;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Counter;

fn main() {
    println!("sprites");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, play)
        .add_systems(First, checks)
        .run();
}

/// A pixel as the graphics chip stores it: alpha 0x80 is opaque, 0 transparent.
const fn pixel(r: u32, g: u32, b: u32, a: u32) -> u32 {
    r | g << 8 | b << 16 | a << 24
}

/// A 32x32 gem: a diamond with four shaded faces and a dark outline, on a transparent background.
fn gem() -> Vec<u32> {
    let mut pixels = vec![0u32; 32 * 32];
    for y in 0..32i32 {
        for x in 0..32i32 {
            // Distance from the centre in "diamond" terms; the centre sits between pixels.
            let (dx, dy) = (2 * x - 31, 2 * y - 31);
            let d = dx.abs() + dy.abs();
            if d > 31 {
                continue;
            }
            pixels[(y * 32 + x) as usize] = if d > 27 {
                pixel(16, 40, 70, 0x80)
            } else {
                // Light comes from the top left: each quarter gets its own brightness.
                match (dx < 0, dy < 0) {
                    (true, true) => pixel(170, 240, 255, 0x80),
                    (false, true) => pixel(90, 200, 240, 0x80),
                    (true, false) => pixel(60, 150, 220, 0x80),
                    (false, false) => pixel(30, 90, 170, 0x80),
                }
            };
        }
    }
    pixels
}

/// A 16x16 checker of 4x4 squares, fully opaque.
fn checker() -> Vec<u32> {
    (0..16 * 16)
        .map(|i| {
            if (i % 16 / 4 + i / 16 / 4) % 2 == 0 {
                pixel(240, 240, 240, 0x80)
            } else {
                pixel(60, 60, 60, 0x80)
            }
        })
        .collect()
}

fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let gem = display.load_texture(32, 32, &gem());
    let checker = display.load_texture(16, 16, &checker());
    println!(
        "video memory free for textures: {} KB",
        display.free_texture_kb()
    );

    // A red panel for the gems to overlap, so transparency is visible.
    commands.spawn((
        Quad {
            size: Vec2::new(200.0, 120.0),
            color: PANEL,
        },
        Transform::from_xyz(-160.0, 96.0, 0.0),
    ));

    // Gems at 1x, 2x and 3x; then tinted; then half transparent.
    for (i, scale) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        commands.spawn((
            Sprite::new(gem, Vec2::splat(32.0 * scale)),
            Transform::from_xyz(-240.0 + 80.0 * i as f32, 96.0, 1.0),
        ));
    }
    let tinted = Sprite {
        tint: Color(255, 120, 60),
        ..Sprite::new(gem, Vec2::splat(64.0))
    };
    commands.spawn((tinted, Transform::from_xyz(40.0, 96.0, 1.0)));
    let ghost = Sprite {
        opacity: 128,
        ..Sprite::new(gem, Vec2::splat(96.0))
    };
    commands.spawn((ghost, Transform::from_xyz(-70.0, 60.0, 2.0)));

    // The checker at 6x, and one quarter of it at the same size.
    commands.spawn((
        Sprite::new(checker, Vec2::splat(96.0)),
        Transform::from_xyz(160.0, 96.0, 1.0),
    ));
    let quarter = Sprite {
        region: Some((0, 0, 8, 8)),
        ..Sprite::new(checker, Vec2::splat(96.0))
    };
    commands.spawn((quarter, Transform::from_xyz(264.0, 96.0, 1.0)));

    // Text at three sizes.
    commands.spawn((
        Text::new("BEVY ON THE PS2", 3, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -40.0, 3.0),
    ));
    commands.spawn((
        Text::new("Textures, text & blending: 100%", 2, Color(255, 210, 80)),
        Transform::from_xyz(0.0, -90.0, 3.0),
    ));
    commands.spawn((
        Text::new("d-pad or stick moves the gem", 1, Color(150, 170, 220)),
        Transform::from_xyz(0.0, -130.0, 3.0),
    ));
    commands.spawn((
        Counter,
        Text::new("FRAME 0000", 2, Color(120, 255, 160)),
        Transform::from_xyz(0.0, -190.0, 3.0),
    ));

    commands.spawn((
        Player,
        Sprite::new(gem, Vec2::splat(64.0)),
        Transform::from_xyz(0.0, 190.0, 4.0),
    ));
}

/// After the checks: the player gem follows the controller and the counter shows the frame.
fn play(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut player: Query<&mut Transform, With<Player>>,
    mut counter: Query<&mut Text, With<Counter>>,
) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    if let Ok(mut text) = counter.single_mut() {
        text.text = format!("FRAME {:04}", stats.frame % 10_000);
    }
    let (Some(gamepad), Ok(mut transform)) = (gamepads.iter().next(), player.single_mut()) else {
        return;
    };
    let mut direction = gamepad.left_stick();
    if direction.length_squared() < 0.1 {
        direction = gamepad.dpad();
    }
    transform.translation.x = (transform.translation.x + direction.x * 4.0).clamp(-288.0, 288.0);
    transform.translation.y = (transform.translation.y + direction.y * 4.0).clamp(-224.0, 224.0);
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(stats: Res<FrameStats>, display: Res<Display>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} quads, {} sprites, {} texts, work {} us",
        stats.frame, stats.quads, stats.sprites, stats.texts, stats.work_micros
    );
    t.check(
        "everything is drawn",
        (stats.quads, stats.sprites, stats.texts) == (1, 8, 4),
    );

    let snap = Snapshot::take(&display.screen);
    // Keep the raw picture (RGBA, row by row) so pictures from different platforms can be compared.
    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:sprites.raw", &bytes);
    let half_h = display.screen.height as i32 / 2;
    // Screen position of a point given in Bevy coordinates (centre origin, y up).
    let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32);
    let opaque = |r, g, b| pixel(r, g, b, 0x80);
    // Colour only. A blended sprite also writes its own alpha into the picture, so where a
    // transparent texel was "drawn" the colour is unchanged but the stored alpha is 0.
    let rgb = |p: u32| p & 0x00FF_FFFF;

    // 16 lines above the bottom edge, wherever that is (a PAL screen has 512 lines, an
    // NTSC one 448).
    t.check("background", at(-300, 16 - half_h) == BACKGROUND.pixel());
    // 1x gem at (-240, 96): its top-left face is just up and left of its centre.
    t.check(
        "1x gem: top-left face colour",
        at(-242, 98) == opaque(170, 240, 255),
    );
    t.check(
        "1x gem: bottom-right face colour",
        at(-238, 94) == opaque(30, 90, 170),
    );
    t.check(
        "gem corners are transparent (panel shows through)",
        rgb(at(-255, 111)) == rgb(PANEL.pixel()),
    );
    // 3x gem at (-80, 96): 96 pixels wide, outline at its left tip.
    t.check("3x gem: scaled outline", at(-124, 97) == opaque(16, 40, 70));
    // Tinted gem at (40, 96): top-left face colour times the tint (120/255 and 60/255, rounded as the chip does).
    t.check(
        "tint multiplies the texture colour",
        at(36, 100) == opaque(170, (240 * 60) >> 7, (255 * 30) >> 7),
    );
    // Checker at (160, 96), 6x: first square is light, the next one dark.
    t.check(
        "checker: light then dark square",
        at(113, 143) == opaque(240, 240, 240) && at(137, 143) == opaque(60, 60, 60),
    );
    // The quarter region shows 2x2 squares at 12x: its centre is where four squares meet.
    t.check(
        "region: a quarter of the checker, enlarged",
        at(264 - 1, 96 + 1) == opaque(240, 240, 240) && at(264 + 1, 96 + 1) == opaque(60, 60, 60),
    );
    // Half-transparent gem (centre (-70, 60), 96 wide) over the panel: at (-95, 50) only the
    // panel is behind it, and the gem shows its bottom-left face. Halfway between the two.
    let mix =
        |texture: u32, under: u32| (((texture as i32 - under as i32) * 64) >> 7) + under as i32;
    let expected = pixel(
        mix(60, 200) as u32,
        mix(150, 60) as u32,
        mix(220, 60) as u32,
        0x40,
    );
    t.check(
        "half-transparent sprite blends with what is behind it",
        at(-95, 50) == expected,
    );
    // Text: the first letter "B" of the 3x headline starts with a filled pixel block.
    let (w, _) = ps2_gs::Font::measure("BEVY ON THE PS2", 3);
    t.check(
        "text is drawn",
        at(-w / 2 + 3 + 1, -40 + 12 - 1) == opaque(255, 255, 255)
            && rgb(at(-w / 2 + 1, -40 + 12 - 1)) == rgb(BACKGROUND.pixel()),
    );

    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if display.screen.height == 512 && PAL_CRC32 != 0 {
        t.check("picture is identical to the reference", crc == PAL_CRC32);
    }
    t.report(); // the test runner stops here; the demo keeps running
}
