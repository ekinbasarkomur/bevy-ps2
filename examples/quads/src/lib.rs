//! A Bevy game loop on the PS2: 500 bouncing quads and a player square you steer with the
//! controller (d-pad or left stick; ✕ makes it flash).
//!
//! After 150 frames it checks timing, input and the picture, reports, and keeps running.
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BOUNCERS: u32 = 500;
const BACKGROUND: Color = Color(12, 16, 40);
const MARKER: Color = Color(255, 255, 255);
const PLAYER: Color = Color(255, 200, 40);
/// Frame at which the automatic checks run. The controller is ignored until then, so the
/// test picture is the same every run.
const CHECK_FRAME: u32 = 150;
/// Checksum of the test picture on a PAL console (640x512).
const PAL_CRC32: u32 = 0x3d83_e41d;

/// Pixels moved per frame. Fixed per frame (not per second) so the test picture is the same every run.
#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct Player;

/// Half the size of the area quads bounce in, in pixels.
#[derive(Resource)]
struct Arena(Vec2);

fn main() {
    println!("quads");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, (bounce, steer))
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, display: Res<Display>) {
    let half = Vec2::new(
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    commands.insert_resource(Arena(half));

    // A small pseudo-random generator, so every run spawns the same scene.
    let mut seed = 0x2545_F491u32;
    let mut next = move |range: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % range
    };
    for i in 0..BOUNCERS {
        let size = 8.0 + next(12) as f32;
        let position = Vec3::new(
            next(560) as f32 - 280.0,
            next(400) as f32 - 200.0,
            i as f32 * 0.001,
        );
        let velocity = Vec2::new(next(7) as f32 - 3.0, next(7) as f32 - 3.0);
        let color = Color(
            60 + next(180) as u8,
            60 + next(180) as u8,
            60 + next(180) as u8,
        );
        commands.spawn((
            Quad {
                size: Vec2::splat(size),
                color,
            },
            Transform::from_translation(position),
            Velocity(velocity),
        ));
    }
    // A fixed marker in the top-left corner, above everything: the picture check looks for it.
    commands.spawn((
        Quad {
            size: Vec2::new(32.0, 16.0),
            color: MARKER,
        },
        Transform::from_xyz(-half.x + 16.0, half.y - 8.0, 10.0),
    ));
    commands.spawn((
        Player,
        Quad {
            size: Vec2::splat(40.0),
            color: PLAYER,
        },
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
}

fn bounce(arena: Res<Arena>, mut quads: Query<(&mut Transform, &mut Velocity, &Quad)>) {
    for (mut transform, mut velocity, quad) in &mut quads {
        let limit = arena.0 - quad.size / 2.0;
        let p = &mut transform.translation;
        p.x += velocity.0.x;
        p.y += velocity.0.y;
        if p.x.abs() > limit.x {
            p.x = p.x.clamp(-limit.x, limit.x);
            velocity.0.x = -velocity.0.x;
        }
        if p.y.abs() > limit.y {
            p.y = p.y.clamp(-limit.y, limit.y);
            velocity.0.y = -velocity.0.y;
        }
    }
}

fn steer(
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    stats: Res<FrameStats>,
    arena: Res<Arena>,
    mut player: Query<(&mut Transform, &mut Quad), With<Player>>,
) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    let (Some(gamepad), Ok((mut transform, mut quad))) =
        (gamepads.iter().next(), player.single_mut())
    else {
        return;
    };
    let mut direction = gamepad.left_stick();
    if direction.length_squared() < 0.1 {
        direction = Vec2::ZERO; // ignore a stick that does not rest exactly at the centre
    }
    direction.x += gamepad.pressed(GamepadButton::DPadRight) as i32 as f32
        - gamepad.pressed(GamepadButton::DPadLeft) as i32 as f32;
    direction.y += gamepad.pressed(GamepadButton::DPadUp) as i32 as f32
        - gamepad.pressed(GamepadButton::DPadDown) as i32 as f32;
    // Speed in pixels per second: the same on 50 Hz and 60 Hz consoles.
    let step = direction * 240.0 * time.delta_secs();
    let limit = arena.0 - quad.size / 2.0;
    transform.translation.x = (transform.translation.x + step.x).clamp(-limit.x, limit.x);
    transform.translation.y = (transform.translation.y + step.y).clamp(-limit.y, limit.y);
    quad.color = if gamepad.pressed(GamepadButton::South) {
        MARKER
    } else {
        PLAYER
    };
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    display: Res<Display>,
    gamepads: Query<&Gamepad>,
    quads: Query<&Quad>,
) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    let hz = if display.screen.height == 512 { 50 } else { 60 };
    let period = 1_000_000 / hz;
    println!(
        "frame {}: {} quads, work {} us, period {} us ({} Hz), Time {:.3} s, gamepads {}",
        stats.frame,
        stats.quads,
        stats.work_micros,
        stats.period_micros,
        hz,
        time.elapsed_secs(),
        gamepads.iter().count()
    );
    t.check(
        "all quads are drawn",
        stats.quads == BOUNCERS + 2 && quads.iter().count() as u32 == stats.quads,
    );
    // Real time only means something on the console: a PC or a browser is a different machine.
    if cfg!(target_arch = "mips64") {
        t.check(
            "frame work fits the frame period",
            stats.work_micros < period,
        );
    }
    t.check(
        "one frame per vertical blank",
        stats.period_micros.abs_diff(period) < 500,
    );
    // The clock also counts the moment of start-up before the first frame, which depends on
    // the machine: allow for it.
    let expected = CHECK_FRAME as f32 / hz as f32;
    t.check(
        "Time matches the frame count",
        (time.elapsed_secs() - expected).abs() < 0.3,
    );
    t.check(
        "Time delta is one frame",
        (time.delta_secs() - 1.0 / hz as f32).abs() < 0.002,
    );

    let snap = Snapshot::take(&display.screen);
    t.check(
        "marker is on top at the top-left corner",
        snap.pixel(4, 4) == MARKER.pixel() && snap.pixel(30, 14) == MARKER.pixel(),
    );
    t.check(
        "player square is at the centre",
        snap.pixel(320, display.screen.height / 2) == PLAYER.pixel(),
    );
    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if hz == 50 {
        t.check("picture is identical to the reference", crc == PAL_CRC32);
    }
    t.report(); // the test runner stops here; the game keeps running
}
