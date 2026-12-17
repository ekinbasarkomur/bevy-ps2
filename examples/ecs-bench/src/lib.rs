//! How much does Bevy cost on the PS2? Measures frame time and memory of Bevy's `App` and ECS:
//! empty, then with 1000 and 5000 moving entities.
//!
//! Budget for reference: one frame at 60 Hz is 16 667 µs, at 50 Hz (PAL) 20 000 µs.
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use ps2_rt::{heap, println, test::Checks, time};

ps2_rt::entry!(main);

#[derive(Component)]
struct Position(f32, f32);

#[derive(Component)]
struct Velocity(f32, f32);

/// The typical game system: read one component, write another, for every entity.
fn movement(mut query: Query<(&mut Position, &Velocity)>) {
    for (mut pos, vel) in &mut query {
        pos.0 += vel.0;
        pos.1 += vel.1;
    }
}

/// Average cost of one `app.update()` in microseconds, over `frames` frames.
fn frame_micros(app: &mut App, frames: u32) -> u32 {
    time::micros(time::measure(|| {
        for _ in 0..frames {
            app.update();
        }
    })) / frames
}

fn main() {
    println!("ecs-bench");
    let mut t = Checks::new();
    let heap_start = heap::used();

    let mut app = App::new();
    let create = time::micros(time::measure(|| app.update())); // first update builds the schedules
    println!(
        "App::new + first update: {create} us, heap {} KB",
        (heap::used() - heap_start) / 1024
    );
    let empty = frame_micros(&mut app, 100);
    println!("empty App::update: {empty} us/frame");

    app.add_systems(Update, movement);
    let mut previous = 0;
    for total in [1000u32, 5000] {
        let spawn = time::micros(time::measure(|| {
            for i in previous..total {
                app.world_mut()
                    .spawn((Position(i as f32, 0.0), Velocity(1.0, 0.5)));
            }
        }));
        app.update();
        let frame = frame_micros(&mut app, 50);
        println!(
            "{total} entities: spawn {} us each, update {frame} us/frame ({} ns per entity), heap {} KB",
            spawn / (total - previous),
            (frame.saturating_sub(empty)) * 1000 / total,
            (heap::used() - heap_start) / 1024
        );
        previous = total;
    }

    // The system really ran: 1 first update + 50 measured frames for everyone, and the first
    // 1000 entities also lived through the 1000-entity round (1 + 50 more).
    let world = app.world_mut();
    let mut query = world.query::<&Position>();
    let count = query.iter(world).count();
    let moved = query.iter(world).all(|p| p.1 == 25.5 || p.1 == 51.0);
    t.check("5000 entities exist", count == 5000);
    t.check("movement system updated every entity", moved);
    t.check("empty frame fits a 60 Hz budget", empty < 16_667);
    t.finish();
}
