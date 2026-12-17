//! Richer 3D: smooth shading, a texture wrapped around a ball, and a mesh built from
//! differently coloured parts. The texture (bands and dots) is generated in code.
//!
//! Smooth and textured triangles are blended by the graphics chip with arithmetic the
//! software model does not reproduce bit for bit, so the checks here allow small colour
//! differences, and there is no reference checksum.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Color, Display, FrameStats, Light, Mesh, Mesh3d, Meshes, Ps2Plugin, Text,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(14, 16, 28);
const CHECK_FRAME: u32 = 20;

#[derive(Component)]
struct Spin(f32);

fn main() {
    println!("models");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .insert_resource(Light {
            direction: Vec3::new(-0.5, -0.6, -1.0),
            ambient: 0.25,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, spin)
        .add_systems(First, checks)
        .run();
}

/// A 64x32 picture to wrap around a ball: horizontal bands of colour with a row of dots.
fn bands() -> Vec<u32> {
    let pixel = |r: u32, g: u32, b: u32| r | g << 8 | b << 16 | 0x80 << 24;
    let mut pixels = Vec::with_capacity(64 * 32);
    for y in 0..32u32 {
        for x in 0..64u32 {
            let band = match y / 4 {
                0 | 7 => pixel(235, 235, 245),
                1 | 6 => pixel(60, 120, 220),
                2 | 5 => pixel(250, 190, 60),
                _ => pixel(220, 70, 60),
            };
            // A dot every 8 texels along the middle.
            let dot = (12..20).contains(&y) && (x % 8 >= 2 && x % 8 < 6) && (14..18).contains(&y);
            pixels.push(if dot { pixel(250, 250, 250) } else { band });
        }
    }
    pixels
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, mut display: ResMut<Display>) {
    let ball = meshes.add(Mesh::sphere(1.6, 10, 16));
    let texture = display.load_texture(64, 32, &bands());
    // A signpost: a pole, a board and a cap, each its own colour, as one mesh.
    let signpost = meshes.add(Mesh::merged(&[
        (
            Mesh::cuboid(Vec3::new(0.3, 3.0, 0.3)),
            Vec3::new(0.0, 0.0, 0.0),
            Color(150, 110, 70),
        ),
        (
            Mesh::cuboid(Vec3::new(2.2, 1.0, 0.2)),
            Vec3::new(0.0, 1.0, 0.2),
            Color(240, 230, 200),
        ),
        (
            Mesh::cuboid(Vec3::new(0.5, 0.2, 0.5)),
            Vec3::new(0.0, 1.6, 0.0),
            Color(200, 60, 50),
        ),
    ]));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    // Left: flat-shaded ball (each face one colour). Middle: the same ball, smooth. Right: textured.
    commands.spawn((
        Mesh3d::new(ball, Color(90, 200, 120)),
        Transform::from_xyz(-4.0, 1.2, 0.0),
        Spin(0.01),
    ));
    commands.spawn((
        Mesh3d::new(ball, Color(90, 200, 120)).smooth(),
        Transform::from_xyz(0.0, 1.2, 0.0),
        Spin(0.01),
    ));
    commands.spawn((
        Mesh3d::new(ball, Color(255, 255, 255))
            .smooth()
            .textured(texture),
        Transform::from_xyz(4.0, 1.2, 0.0),
        Spin(0.02),
    ));
    commands.spawn((
        Mesh3d::new(signpost, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -2.4, 1.0).with_rotation(Quat::from_rotation_y(0.5)),
    ));
    commands.spawn((
        Text::new("FLAT    SMOOTH   TEXTURED", 2, Color(230, 230, 240)),
        Transform::from_xyz(0.0, 215.0, 0.0),
    ));
}

fn spin(stats: Res<FrameStats>, mut spinning: Query<(&mut Transform, &Spin)>) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    for (mut transform, spin) in &mut spinning {
        transform.rotate_y(spin.0);
    }
}

fn checks(stats: Res<FrameStats>, display: Res<Display>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} triangles, work {} us",
        stats.frame, stats.triangles, stats.work_micros
    );
    t.check("triangles are drawn", stats.triangles > 200);

    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32) & 0x00FF_FFFF;
    let channels = |p: u32| [p & 0xFF, p >> 8 & 0xFF, p >> 16 & 0xFF];
    let is_background = |p: u32| p == BACKGROUND.pixel() & 0x00FF_FFFF;
    // Ball centres on screen: x = ±4 world units is about ±164 pixels; y = 1.2 is about 59 up.
    let (left, middle, right, up) = (-164, 0, 164, 59);

    // Greenish: more green than red or blue.
    let green =
        |p: u32| channels(p)[1] > channels(p)[0] + 20 && channels(p)[1] > channels(p)[2] + 20;
    t.check("flat ball is drawn in its colour", green(at(left, up)));
    t.check("smooth ball is drawn in its colour", green(at(middle, up)));
    // Smooth shading: brightness changes gradually along the ball. Count distinct colours on
    // a line across each ball: the flat one has a few steps, the smooth one many.
    let distinct = |cx: i32| {
        let mut seen: Vec<u32> = (-50..50)
            .map(|dx| at(cx + dx, up))
            .filter(|p| !is_background(*p))
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    let (flat_steps, smooth_steps) = (distinct(left), distinct(middle));
    println!("colours across the balls: flat {flat_steps}, smooth {smooth_steps}");
    t.check(
        "smooth shading blends between faces",
        smooth_steps > flat_steps * 2 && smooth_steps > 20,
    );
    // Textured ball: several clearly different band colours from top to bottom.
    let mut hues: Vec<u32> = (-74..74)
        .step_by(4)
        .map(|dy| at(right, up + dy))
        .filter(|p| !is_background(*p))
        .collect();
    let reddish = hues
        .iter()
        .any(|p| channels(*p)[0] > channels(*p)[2] + 60 && channels(*p)[0] > channels(*p)[1] + 40);
    let bluish = hues.iter().any(|p| channels(*p)[2] > channels(*p)[0] + 40);
    hues.dedup();
    t.check(
        "textured ball shows the picture's bands",
        reddish && bluish && hues.len() >= 5,
    );
    // Signpost board (cream) below the middle ball, and its pole (brown) under it.
    let cream = |p: u32| channels(p).iter().all(|c| *c > 120) && channels(p)[0] > channels(p)[2];
    t.check(
        "merged mesh keeps each part's colour",
        cream(at(10, -80)) && !cream(at(0, -150)) && !is_background(at(0, -150)),
    );
    t.check("background between the models", is_background(at(-82, 190)));

    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:models.raw", &bytes);
    println!("framebuffer crc32 = {:#010x}", snap.crc32());
    t.report();
}
