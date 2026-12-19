//! A 3D load test: a grid of turning meshes, and where each frame's time went.
//!
//! This is the program to run on a console when you want to know what a scene of a
//! certain size costs. It draws a square grid of cubes or balls, each turning, and reads
//! [`FrameStats::profile`]: the time before drawing (in three parts: Bevy's bookkeeping,
//! the game's systems, then animation and transforms), for listing what to draw, for the
//! meshes cut on the main CPU, for handing the rest to the vector unit (VU1), and for
//! waiting until the hardware has drawn them. The numbers
//! are on screen and, once a second, on the console's output as one line:
//!
//! ```text
//! stress: meshes=64 triangles=768 work_us=.. systems_us=.. early_us=.. update_us=.. ...
//! ```
//!
//! **The times only mean something on a PS2.** On a PC or in a browser the same counts
//! are reported (meshes, triangles, how many went which way), but the times are a far
//! faster machine's. No console figures for this program are claimed anywhere: it has
//! not been run on one yet. Measured figures for other scenes are in `CHANGELOG.md`.
//!
//! D-pad up/down: more or fewer meshes (16 to 256). ✕: cubes or balls. △: move the
//! camera in, so that part of the grid leaves the view: meshes wholly outside are
//! skipped and counted as such. (Keyboard, on the web and in the PC's window: arrows,
//! Space, F.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script goes
//! through four set-ups; the automatic checks compare the counts with what was spawned.
//! In the PC's window and on the web page it waits for the player instead; F1 (or "Play
//! by itself" on the page) starts it again, playing by itself.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Color, FrameStats, Mesh, Mesh3d, MeshId, Meshes, Ps2Plugin, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// Meshes along one side of the grid, for each step of the d-pad.
const SIDES: [u32; 7] = [4, 6, 8, 10, 12, 14, 16];
/// The grid is this wide and tall, in metres, whatever the number of meshes.
const GRID: f32 = 9.0;
/// How far the camera is from the grid: with all of it in view, and moved in.
const FAR_VIEW: f32 = 12.5;
const NEAR_VIEW: f32 = 5.0;
/// Frames each of the script's set-ups runs for, and when the checks report.
const STAGE_FRAMES: u32 = 50;
const CHECK_FRAME: u32 = 4 * STAGE_FRAMES;

/// What is being drawn.
#[derive(Resource, Clone, Copy, PartialEq)]
struct Load {
    /// An index into [`SIDES`].
    size: usize,
    balls: bool,
    close: bool,
}

/// The two meshes, and how many triangles each has.
#[derive(Resource)]
struct Shapes {
    cube: (MeshId, u32),
    ball: (MeshId, u32),
}

/// One mesh of the grid, and how fast it turns (radians a second).
#[derive(Component)]
struct Turning(f32);

#[derive(Component)]
enum Label {
    Counts,
    Times,
}

fn main() {
    println!("stress");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(16, 18, 28)))
        .insert_resource(Load {
            size: 0,
            balls: false,
            close: false,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (control, rebuild, turn, report).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = Mesh::cube(1.0);
    let ball = Mesh::sphere(0.6, 6, 8);
    let (cube_triangles, ball_triangles) =
        (cube.triangle_count() as u32, ball.triangle_count() as u32);
    commands.insert_resource(Shapes {
        cube: (meshes.add(cube), cube_triangles),
        ball: (meshes.add(ball), ball_triangles),
    });
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 1.0,
            far: 40.0,
        },
        Transform::from_xyz(0.0, 0.0, FAR_VIEW),
    ));
    // 200 pixels from the middle is inside an NTSC picture (448 lines) as well as a PAL one.
    for (label, y) in [(Label::Counts, 200.0), (Label::Times, -200.0)] {
        commands.spawn((
            label,
            Text::new("", 1, Color(230, 230, 240)),
            Transform::from_xyz(0.0, y, 0.0),
        ));
    }
}

/// The d-pad and buttons change the load; during the first frames the script does.
fn control(stats: Res<FrameStats>, gamepads: Query<&Gamepad>, mut load: ResMut<Load>) {
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: 16 cubes, 64 cubes, 36 balls, and the 36 balls with the camera in.
        let wanted = match stats.frame / STAGE_FRAMES {
            0 => Load {
                size: 0,
                balls: false,
                close: false,
            },
            1 => Load {
                size: 2,
                balls: false,
                close: false,
            },
            2 => Load {
                size: 1,
                balls: true,
                close: false,
            },
            _ => Load {
                size: 1,
                balls: true,
                close: true,
            },
        };
        if *load != wanted {
            *load = wanted;
        }
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    if gamepad.just_pressed(GamepadButton::DPadUp) && load.size + 1 < SIDES.len() {
        load.size += 1;
    }
    if gamepad.just_pressed(GamepadButton::DPadDown) && load.size > 0 {
        load.size -= 1;
    }
    if gamepad.just_pressed(GamepadButton::South) {
        load.balls = !load.balls;
    }
    if gamepad.just_pressed(GamepadButton::North) {
        load.close = !load.close;
    }
}

/// When the load has changed: removes the grid and spawns the new one.
fn rebuild(
    mut commands: Commands,
    load: Res<Load>,
    shapes: Res<Shapes>,
    old: Query<Entity, With<Turning>>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    if !load.is_changed() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if let Ok(mut camera) = cameras.single_mut() {
        camera.translation.z = if load.close { NEAR_VIEW } else { FAR_VIEW };
    }
    let side = SIDES[load.size];
    let spacing = GRID / (side - 1) as f32;
    let (mesh, _) = if load.balls { shapes.ball } else { shapes.cube };
    for row in 0..side {
        for column in 0..side {
            let number = row * side + column;
            // A colour and a speed that depend on the place, so the grid is not uniform.
            let color = Color(
                (60 + 190 * column / side) as u8,
                (60 + 190 * row / side) as u8,
                (220 - 120 * column / side) as u8,
            );
            let mut drawn = Mesh3d::new(mesh, color);
            drawn.smooth = load.balls;
            commands.spawn((
                Turning(0.5 + (number % 7) as f32 * 0.2),
                drawn,
                Transform::from_xyz(
                    column as f32 * spacing - GRID / 2.0,
                    row as f32 * spacing - GRID / 2.0,
                    0.0,
                )
                // Half the spacing wide: neighbours never touch, whatever way they are turned.
                .with_scale(Vec3::splat(spacing * 0.5)),
            ));
        }
    }
}

/// The game's own work each frame: every mesh turns.
fn turn(time: Res<Time>, mut turning: Query<(&Turning, &mut Transform)>) {
    let dt = time.delta_secs();
    for (speed, mut at) in &mut turning {
        at.rotate(Quat::from_euler(
            bevy_math::EulerRot::YXZ,
            speed.0 * dt,
            speed.0 * dt * 0.7,
            0.0,
        ));
    }
}

/// Once a second: the last frame's numbers, on screen and on the output.
fn report(
    stats: Res<FrameStats>,
    load: Res<Load>,
    turning: Query<(), With<Turning>>,
    mut labels: Query<(&Label, &mut Text)>,
) {
    if stats.frame % STAGE_FRAMES != STAGE_FRAMES - 1 {
        return;
    }
    let p = stats.profile;
    let meshes = turning.iter().count();
    println!(
        "stress: meshes={meshes} triangles={} work_us={} systems_us={} early_us={} update_us={} \
         late_us={} collect_us={} cpu_us={} \
         cpu_meshes={} cpu_near_mirrored_side={:?} vu1_queue_us={} vu1_meshes={} vu1_wait_us={} \
         culled={} draw_3d_us={} draw_2d_us={}",
        stats.triangles,
        stats.work_micros,
        p.systems_micros,
        p.early_micros,
        p.update_micros,
        p.late_micros,
        p.collect_micros,
        p.cpu_micros,
        p.cpu_meshes,
        p.cpu_reasons,
        p.vu1_queue_micros,
        p.vu1_meshes,
        p.vu1_wait_micros,
        p.culled_meshes,
        stats.draw_3d_micros,
        stats.draw_2d_micros
    );
    let ms = |micros: u32| format!("{}.{}", micros / 1000, micros % 1000 / 100);
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Counts => format!(
                "{meshes} {}   {} TRIANGLES   VU1 {}   CPU {}   OUT OF VIEW {}",
                if load.balls { "BALLS" } else { "CUBES" },
                stats.triangles,
                p.vu1_meshes,
                p.cpu_meshes,
                p.culled_meshes
            ),
            Label::Times => format!(
                "MS: WORK {}   GAME {}   TRANSFORMS {}   CPU CUT {}   VU1 QUEUE {}   VU1 WAIT {}",
                ms(stats.work_micros),
                ms(p.update_micros),
                ms(p.late_micros),
                ms(p.cpu_micros),
                ms(p.vu1_queue_micros),
                ms(p.vu1_wait_micros)
            ),
        };
    }
}

/// What the last frame of one of the script's set-ups looked like.
#[derive(Clone, Copy, Default)]
struct Stage {
    spawned: u32,
    triangles: u32,
    vu1: u32,
    cpu: u32,
    culled: u32,
}

/// Notes the counts at the end of each set-up; reports at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    shapes: Option<Res<Shapes>>,
    turning: Query<(), With<Turning>>,
    mut stages: Local<[Stage; 4]>,
) {
    let Some(shapes) = shapes else { return };
    if !bevy_ps2::self_play() {
        return;
    }
    if stats.frame > 0 && stats.frame.is_multiple_of(STAGE_FRAMES) && stats.frame <= CHECK_FRAME {
        // `stats` describes the frame just shown: the last one of the set-up before.
        stages[(stats.frame / STAGE_FRAMES - 1) as usize] = Stage {
            spawned: turning.iter().count() as u32,
            triangles: stats.triangles,
            vu1: stats.profile.vu1_meshes,
            cpu: stats.profile.cpu_meshes,
            culled: stats.profile.culled_meshes,
        };
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    let (cube, ball) = (shapes.cube.1, shapes.ball.1);
    println!("a cube has {cube} triangles, a ball {ball}");
    let [small, large, balls, close] = *stages;
    let accounted = |stage: Stage| stage.vu1 + stage.cpu + stage.culled == stage.spawned;
    t.check(
        "16 cubes: every mesh and every triangle is counted",
        small.spawned == 16 && accounted(small) && small.triangles == 16 * cube,
    );
    t.check(
        "64 cubes likewise",
        large.spawned == 64 && accounted(large) && large.triangles == 64 * cube,
    );
    t.check(
        "36 balls likewise",
        balls.spawned == 36 && accounted(balls) && balls.triangles == 36 * ball,
    );
    t.check(
        "with all of the grid in view nothing is skipped or cut on the main CPU",
        [small, large, balls]
            .iter()
            .all(|stage| stage.culled == 0 && stage.cpu == 0),
    );
    t.check(
        "with the camera moved in, meshes outside the view are skipped",
        close.spawned == 36
            && accounted(close)
            && close.culled > 0
            && close.triangles < balls.triangles,
    );
    t.report(); // the test runner stops here; the load is yours to change from now on
}
