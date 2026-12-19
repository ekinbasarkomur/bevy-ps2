//! A fountain of sparks: a particle effect made of small [`Quad`]s.
//!
//! This is how far plain quads go, one entity for each spark. (The engine has a particle
//! system now, `Emitter`, with no entity per particle: see `examples/embers`.)
//! Each spark is an entity with a `Quad`, a `Transform` and a [`Spark`] (its velocity and
//! age). One system moves them all, pulls them down, cools their colour from white
//! through orange to a dull red, and sends a burnt-out spark back to the nozzle as a new
//! one, so nothing is spawned or despawned while the fountain runs.
//!
//! What it costs: every spark is one component update on the CPU and one rectangle for
//! the graphics chip. `examples/quads` measured 502 quads with three systems at 2.8 ms a
//! frame on a console; this example's own numbers have **not** been measured on one. It
//! starts with 240 sparks and lets you change that, with the frame's work time on screen
//! (only meaningful on a PS2: a PC is far faster).
//!
//! Left stick or d-pad left/right: move the nozzle. ✕: a burst. D-pad up/down: more or
//! fewer sparks (40 to 400). (Keyboard, on the web and in the PC's window: arrows,
//! A and D, Space.)
//!
//! The controller is ignored for the first [`CHECK_FRAME`] frames, while the nozzle sways
//! by itself and the automatic checks run. In the PC's window and on the web page it
//! waits for the player instead; F1 (or "Play by itself" on the page) starts it again,
//! playing by itself.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad, Rng, Text};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const DARK: Color = Color(10, 10, 18);
/// A spark's colour as it cools, youngest first.
const HEAT: [Color; 5] = [
    Color(255, 255, 230),
    Color(255, 220, 110),
    Color(255, 150, 50),
    Color(220, 70, 40),
    Color(110, 36, 44),
];
/// Seconds a spark lasts.
const LIFE: f32 = 1.6;
/// Pixels a second, each second, downwards.
const GRAVITY: f32 = 520.0;
const START: usize = 240;
const LEAST: usize = 40;
const MOST: usize = 400;
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 150;

#[derive(Component)]
struct Spark {
    /// Pixels a second.
    velocity: Vec2,
    /// Seconds since it left the nozzle.
    age: f32,
}

#[derive(Component)]
struct Meter;

/// Where the sparks come from and how many there should be.
#[derive(Resource)]
struct Fountain {
    nozzle: Vec2,
    wanted: usize,
    /// A burst was asked for: every spark is thrown out again at once, in all directions.
    burst: bool,
}

/// A new spark's velocity: upwards in a narrow fan, or any way at all for a burst. The
/// dice are the engine's [`Rng`], seeded in `main`: the same sequence in every run.
fn launch(rng: &mut Rng, burst: bool) -> Vec2 {
    if burst {
        let turn = rng.next_f32() * core::f32::consts::TAU;
        let speed = 120.0 + rng.next_f32() * 260.0;
        Vec2::new(ps2_rt::float::cos(turn), ps2_rt::float::sin(turn)) * speed
    } else {
        Vec2::new(
            (rng.next_f32() - 0.5) * 220.0,
            330.0 + rng.next_f32() * 170.0,
        )
    }
}

fn main() {
    println!("sparks");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        .insert_resource(Rng::new(0x1234_ABCD))
        .add_systems(Startup, setup)
        .add_systems(Update, (control, resize, fly, meter).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, display: Res<Display>) {
    let half_height = display.screen.height as f32 / 2.0;
    commands.insert_resource(Fountain {
        nozzle: Vec2::new(0.0, -half_height + 60.0),
        wanted: START,
        burst: false,
    });
    commands.spawn((
        Meter,
        Text::new("", 2, Color(200, 205, 230)),
        Transform::from_xyz(0.0, half_height - 22.0, 1.0),
    ));
}

/// The nozzle follows the stick; the buttons ask for a burst or another number of sparks.
fn control(
    stats: Res<FrameStats>,
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut fountain: ResMut<Fountain>,
) {
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: sway left and right, and one burst a second in.
        fountain.nozzle.x = 180.0 * ps2_rt::float::sin(stats.frame as f32 * 0.05);
        fountain.burst = stats.frame == 50;
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut steer = gamepad.left_stick().x;
    if steer.abs() < 0.2 {
        steer = gamepad.dpad().x; // a worn stick never rests exactly at the centre
    }
    fountain.nozzle.x =
        (fountain.nozzle.x + steer * 300.0 * time.delta_secs()).clamp(-280.0, 280.0);
    fountain.burst = gamepad.just_pressed(GamepadButton::South);
    if gamepad.just_pressed(GamepadButton::DPadUp) {
        fountain.wanted = (fountain.wanted + 40).min(MOST);
    }
    if gamepad.just_pressed(GamepadButton::DPadDown) {
        fountain.wanted = (fountain.wanted - 40).max(LEAST);
    }
}

/// Makes or removes sparks until there are as many as wanted. Only here are entities
/// spawned and despawned: when the number changes, not every frame.
fn resize(
    mut commands: Commands,
    fountain: Res<Fountain>,
    mut rng: ResMut<Rng>,
    sparks: Query<Entity, With<Spark>>,
) {
    let have = sparks.iter().count();
    for surplus in sparks.iter().take(have.saturating_sub(fountain.wanted)) {
        commands.entity(surplus).despawn();
    }
    for _ in have..fountain.wanted {
        // Ages spread over a whole life, so the fountain flows evenly from the start
        // instead of in one clump.
        let age = rng.next_f32() * LIFE;
        let velocity = launch(&mut rng, false);
        commands.spawn((
            Spark { velocity, age },
            Quad {
                size: Vec2::splat(6.0),
                color: HEAT[0],
            },
            Transform::from_xyz(fountain.nozzle.x, fountain.nozzle.y, 0.0),
        ));
    }
}

/// Moves every spark, cools it, and starts a burnt-out one again at the nozzle.
fn fly(
    time: Res<Time>,
    fountain: Res<Fountain>,
    mut rng: ResMut<Rng>,
    mut sparks: Query<(&mut Spark, &mut Transform, &mut Quad)>,
) {
    // A long frame must not fling sparks across the screen.
    let dt = time.delta_secs().min(0.05);
    let burst = fountain.burst;
    for (mut spark, mut at, mut quad) in &mut sparks {
        spark.age += dt;
        if spark.age >= LIFE || burst {
            // A burst throws every spark out anew but leaves its age alone: they still
            // burn out one after another, and the fountain flows evenly afterwards.
            if !burst {
                spark.age = 0.0;
            }
            spark.velocity = launch(&mut rng, burst);
            at.translation.x = fountain.nozzle.x;
            at.translation.y = fountain.nozzle.y + if burst { 200.0 } else { 0.0 };
        }
        spark.velocity.y -= GRAVITY * dt;
        at.translation.x += spark.velocity.x * dt;
        at.translation.y += spark.velocity.y * dt;
        // Cooler and smaller with age: five steps of colour, 6 pixels down to 2.
        let spent = spark.age / LIFE;
        quad.color = HEAT[((spent * HEAT.len() as f32) as usize).min(HEAT.len() - 1)];
        quad.size = Vec2::splat(6.0 - 4.0 * spent);
    }
}

/// Twice a second: how many sparks, and how long the last frame's work took.
fn meter(
    stats: Res<FrameStats>,
    fountain: Res<Fountain>,
    mut meters: Query<&mut Text, With<Meter>>,
) {
    if stats.frame % 25 != 0 {
        return;
    }
    if let Ok(mut text) = meters.single_mut() {
        text.text = format!(
            "{} SPARKS   WORK {}.{} MS",
            fountain.wanted,
            stats.work_micros / 1000,
            stats.work_micros % 1000 / 100
        );
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    fountain: Option<Res<Fountain>>,
    sparks: Query<(&Spark, &Transform, &Quad)>,
) {
    let Some(fountain) = fountain else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} quads, work {} us (2D {} us)",
        stats.frame, stats.quads, stats.work_micros, stats.draw_2d_micros
    );
    t.check(
        "there are as many sparks as asked for, all drawn",
        sparks.iter().count() == START && stats.quads == START as u32 && stats.texts == 1,
    );
    t.check(
        "no spark outlives its time",
        sparks
            .iter()
            .all(|(spark, ..)| spark.age >= 0.0 && spark.age < LIFE + 0.05),
    );
    // In 1.6 seconds a spark cannot get further than this from where the nozzle can be.
    t.check(
        "sparks stay near the fountain",
        sparks
            .iter()
            .all(|(_, at, _)| at.translation.x.abs() < 800.0 && at.translation.y.abs() < 1400.0),
    );
    let above = sparks
        .iter()
        .filter(|(_, at, _)| at.translation.y > fountain.nozzle.y + 40.0)
        .count();
    t.check("most sparks are in the air", above > START / 2);
    t.check(
        "sparks of every heat are on screen",
        HEAT.iter()
            .all(|heat| sparks.iter().any(|(_, _, quad)| quad.color == *heat)),
    );
    t.check(
        "a spark shrinks as it cools",
        sparks
            .iter()
            .all(|(_, _, quad)| quad.size.x <= 6.0 && quad.size.x >= 1.9),
    );
    if cfg!(target_arch = "mips64") {
        let period = if display.screen.height == 512 {
            20_000
        } else {
            16_667
        };
        t.check("a frame's work fits the frame", stats.work_micros < period);
    }
    t.report(); // the test runner stops here; the fountain keeps running
}
