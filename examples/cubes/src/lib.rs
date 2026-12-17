//! 3D: lit cubes, a camera and a depth buffer.
//!
//! A red cube stands in front of a larger blue one that is drawn *after* it. Without a
//! depth buffer the blue cube would cover the red one; the checks make sure it does not.
//! After the checks the small cubes start to spin.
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

const BACKGROUND: Color = Color(16, 18, 30);
const RED: Color = Color(220, 60, 60);
const BLUE: Color = Color(60, 90, 220);
/// Frame at which the automatic checks run; nothing moves before it.
const CHECK_FRAME: u32 = 20;
/// Checksum of the test picture on a PAL console (640x512), reproduced by the PC and web builds.
const PAL_CRC32: u32 = 0x97fc_3c44;

/// Turns around this axis, this many radians per frame.
#[derive(Component)]
struct Spin(Vec3, f32);

fn main() {
    println!("cubes");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        // Light shining straight along the camera's view: faces towards the camera get their full colour.
        .insert_resource(Light {
            direction: Vec3::new(0.0, 0.0, -1.0),
            ambient: 0.25,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, spin)
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = meshes.add(Mesh::cube(2.0));
    let big = meshes.add(Mesh::cube(6.0));
    let floor = meshes.add(Mesh::cuboid(Vec3::new(14.0, 0.2, 10.0)));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // The red cube in front, spawned (and so drawn) before the blue one behind it.
    commands.spawn((Mesh3d::new(cube, RED), Transform::from_xyz(0.0, 0.0, 0.0)));
    commands.spawn((Mesh3d::new(big, BLUE), Transform::from_xyz(0.0, 0.0, -4.0)));
    commands.spawn((
        Mesh3d::new(floor, Color(70, 110, 80)),
        Transform::from_xyz(0.0, -3.2, -2.0),
    ));

    // Small cubes around the red one, each turned differently, to show shading.
    let turned = |x: f32, y: f32, angle: f32, axis: Vec3| {
        Transform::from_xyz(x, y, 1.5)
            .with_rotation(Quat::from_axis_angle(axis.normalize(), angle))
            .with_scale(Vec3::splat(0.5))
    };
    for (i, (x, y)) in [(-2.6f32, 1.6f32), (2.6, 1.6), (-2.6, -1.6), (2.6, -1.6)]
        .into_iter()
        .enumerate()
    {
        let axis = Vec3::new(1.0, 1.0 + i as f32, 0.5);
        commands.spawn((
            Mesh3d::new(cube, Color(240, 200, 60)),
            turned(x, y, 0.6 + 0.4 * i as f32, axis),
            Spin(axis.normalize(), 0.02 + 0.01 * i as f32),
        ));
    }
    commands.spawn((
        Text::new("3D ON THE PS2", 3, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -215.0, 0.0),
    ));
}

fn spin(stats: Res<FrameStats>, mut spinning: Query<(&mut Transform, &Spin)>) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    for (mut transform, spin) in &mut spinning {
        transform.rotate(Quat::from_axis_angle(spin.0, spin.1));
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(stats: Res<FrameStats>, display: Res<Display>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} triangles, work {} us",
        stats.frame, stats.triangles, stats.work_micros
    );
    // 7 boxes of 12 triangles each, all handed to the vector unit, which drops the
    // triangles facing away by itself (checked in `vu1test` and by the reference picture
    // below). One box reaches past the edge of the view: the vector unit skips its
    // triangles that cross the edge, and the CPU cuts and draws just those, a few more.
    t.check(
        "every box goes to the vector unit; the CPU adds only what crosses the edge",
        stats.triangles >= 7 * 12 && stats.triangles < 7 * 12 + 12,
    );
    t.check("a depth buffer was set up", display.screen.has_depth());
    t.check("vertex work runs on the vector unit", display.uses_vu1());

    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32) & 0x00FF_FFFF;
    // Colours come out of float maths, which the PS2 rounds slightly differently: allow 2 steps.
    let near = |pixel: u32, color: Color| {
        let close =
            |shift: u32, want: u8| ((pixel >> shift & 0xFF) as i32 - want as i32).abs() <= 2;
        close(0, color.0) && close(8, color.1) && close(16, color.2)
    };

    // The red cube's front face is at the centre of the screen, fully lit: its own colour.
    t.check(
        "near cube: front face has its full colour",
        near(at(0, 0), RED),
    );
    t.check(
        "near cube hides the cube drawn after it",
        near(at(40, 30), RED) && near(at(-40, -30), RED),
    );
    // The blue cube is visible to the sides of the red one.
    t.check(
        "far cube shows beside the near one",
        near(at(-100, 0), BLUE) && near(at(100, 0), BLUE),
    );
    t.check(
        "background beyond the cubes",
        near(at(-300, 200), BACKGROUND),
    );
    // The red face is about 59 pixels to each side of the centre: 50 is on it, 70 is past it.
    t.check(
        "near cube has the expected size",
        near(at(50, 0), RED) && near(at(70, 0), BLUE),
    );
    t.check(
        "text is drawn over the 3D scene",
        (0..320).any(|x| at(x - 160, -215) == 0x00FF_FFFF),
    );

    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:cubes.raw", &bytes);
    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if display.screen.height == 512 {
        t.check("picture is identical to the reference", crc == PAL_CRC32);
    }
    t.report();
}
