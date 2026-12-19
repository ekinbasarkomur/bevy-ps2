//! Pebble Rally: a small 3D racing game.
//!
//! Three laps around a circuit against three computer drivers. Built only with bevy-ps2:
//! the same code runs on a PS2, a PC and the web.
//!
//! Controls: ✕ or d-pad up accelerate, □, ○ or d-pad down brake and reverse, left stick or
//! d-pad steer, START restarts.
//! (Keyboard, on the web and in the PC's window: arrows drive, A and D also steer, Space
//! also accelerates, C or V also brake, Enter restarts.)
//!
//! How it is put together:
//! - [`track`]: the circuit as a list of short road pieces;
//! - [`car`]: how a car moves, bumps, and how the computer drives one;
//! - this file: the scene (road, ground, posts, trees, cars), the race rules, the camera,
//!   the on-screen display and the sounds.
#![no_std]
extern crate alloc;

mod car;
mod track;

use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Audio, Camera3d, ClearColor, Color, Display, FrameStats, Light, Mesh3d, Meshes, Ps2Plugin,
    SceneId, Scenes, Sound, SoundId, Text, Voice,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use car::{Car, Controls, Driver};
use ps2_rt::{println, test::Checks};
use track::Track;

ps2_rt::entry!(main);

const LAPS: u32 = 3;
const SKY: Color = Color(120, 180, 235);
const WHITE: Color = Color(255, 255, 255);
/// Seconds of "3, 2, 1" before the start.
const COUNTDOWN: f32 = 3.0;
/// Frame at which the automatic checks run (about 9 seconds in: the computer cars are racing).
const CHECK_FRAME: u32 = 450;

#[derive(Resource)]
struct Circuit(Track);

/// The state of the race.
#[derive(Resource, Default)]
struct Race {
    /// Seconds since the countdown began; the race starts at [`COUNTDOWN`].
    clock: f32,
    /// The whole second of the countdown last announced with a beep.
    announced: i32,
    /// The player's place when they finished (1 = won).
    result: Option<usize>,
}

impl Race {
    fn started(&self) -> bool {
        self.clock >= COUNTDOWN
    }
    /// Seconds of racing so far.
    fn time(&self) -> f32 {
        (self.clock - COUNTDOWN).max(0.0)
    }
}

#[derive(Resource)]
struct Sounds {
    low: SoundId,
    high: SoundId,
    bump: SoundId,
    lap: SoundId,
    engine: Option<Voice>,
    engine_sound: SoundId,
}

#[derive(Component)]
struct Player;

/// Which line of the on-screen display a text entity is.
#[derive(Component, PartialEq)]
enum Hud {
    Lap,
    Place,
    Speed,
    Clock,
    Message,
}

fn main() {
    println!("rally");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(Light {
            direction: Vec3::new(-0.5, -1.0, -0.3),
            ambient: 0.45,
        })
        .init_resource::<Race>()
        .add_systems(Startup, (load_level, build_world, build_sounds).chain())
        .add_systems(
            Update,
            (
                steer_player,
                steer_computers,
                drive,
                bump,
                paint_cars,
                place_cars,
                follow,
                display,
                engine_sound,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

// ---------------------------------------------------------------- the scene

/// The colour a car's body is painted. The car model's "Body" object is white.
#[derive(Component)]
struct Paint(Color);

/// The car model, loaded once and spawned for each car.
#[derive(Resource)]
struct CarModel(SceneId);

/// Loads what was exported from `art/`: the level (LVL_Circuit with its posts, trees and
/// sign, and COL_Circuit) and the car (CH_Car). The road's centre line is read from the
/// level's `Waypoint` objects, in the order of their numbers.
fn load_level(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let level = scenes.load_level("Circuit", &mut display, &mut meshes);
    let car = scenes.load("characters/CH_Car.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(car)) = (level, car) else {
        // A panic's message is shown on the TV: a game started from a disc has no other
        // way to say that one of its files is missing or damaged.
        panic!("could not load the level or the car: {level:?} {car:?}");
    };
    let mut waypoints: Vec<(f32, Vec2)> = scenes
        .objects(level)
        .filter_map(|(_, at, properties)| {
            let number = properties.number("Waypoint")?;
            Some((number, Vec2::new(at.translation.x, at.translation.z)))
        })
        .collect();
    waypoints.sort_by(|a, b| a.0.total_cmp(&b.0));
    let centres = waypoints.into_iter().map(|(_, centre)| centre).collect();
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Circuit(Track::from_centres(centres)));
    commands.insert_resource(CarModel(car));
}

fn build_world(
    mut commands: Commands,
    scenes: Res<Scenes>,
    car_model: Res<CarModel>,
    circuit: Res<Circuit>,
    display: Res<Display>,
) {
    let track = &circuit.0;

    // The cars, two by two behind the line. The player starts last. Each is an entity
    // of the game's own with the car model's objects as its children.
    let line = track.piece(0);
    let heading = ps2_rt::float::atan2(line.along.y, line.along.x);
    let grid = |slot: usize| {
        line.centre - line.along * (5.0 + 5.5 * (slot / 2) as f32)
            + line.left * if slot % 2 == 0 { 2.0 } else { -2.0 }
    };
    let start_piece = track.len() - 2;
    let rivals = [
        (Color(60, 110, 230), 0.97, 1.8),
        (Color(240, 200, 50), 0.92, -1.8),
        (Color(60, 190, 110), 0.86, 0.3),
    ];
    for (slot, (color, skill, lane)) in rivals.into_iter().enumerate() {
        let car = commands
            .spawn((
                Transform::IDENTITY,
                Paint(color),
                Car::new(grid(slot), heading, start_piece),
                Driver { skill, lane },
            ))
            .id();
        scenes.spawn_under(car_model.0, car, &mut commands);
    }
    let car = commands
        .spawn((
            Transform::IDENTITY,
            Paint(Color(225, 55, 50)),
            Car::new(grid(3), heading, start_piece),
            Player,
        ))
        .id();
    scenes.spawn_under(car_model.0, car, &mut commands);

    commands.spawn((
        Camera3d {
            fov_degrees: 62.0,
            near: 1.0,
            far: 150.0,
        },
        Transform::from_xyz(-20.0, 6.0, 0.0),
    ));

    // The on-screen display.
    // Rows of text sit just inside the top and bottom edges, wherever those are: a PAL
    // screen is 512 lines tall, an NTSC one 448.
    let edge = display.screen.height as f32 / 2.0 - 24.0;
    let text = |s: &str, scale: i32| Text::new(s, scale, WHITE);
    commands.spawn((
        Hud::Lap,
        text("LAP 1/3", 2),
        Transform::from_xyz(-240.0, edge, 0.0),
    ));
    commands.spawn((
        Hud::Place,
        text("PLACE 4/4", 2),
        Transform::from_xyz(232.0, edge, 0.0),
    ));
    commands.spawn((
        Hud::Clock,
        text("0:00.0", 2),
        Transform::from_xyz(0.0, edge, 0.0),
    ));
    commands.spawn((
        Hud::Speed,
        text("0 KM/H", 2),
        Transform::from_xyz(232.0, -edge, 0.0),
    ));
    commands.spawn((
        Hud::Message,
        text("PEBBLE RALLY", 4),
        Transform::from_xyz(0.0, 90.0, 0.0),
    ));
}

fn build_sounds(mut commands: Commands, mut audio: ResMut<Audio>) {
    let sounds = Sounds {
        low: audio.add(Sound::tone(440, 180, 190)),
        high: audio.add(Sound::tone(880, 500, 200)),
        bump: audio.add(Sound::noise(160, 200)),
        lap: audio.add(Sound::tone(1320, 140, 170)),
        engine: None,
        engine_sound: audio.add(Sound::tone(85, 400, 150)),
    };
    commands.insert_resource(sounds);
}

// ---------------------------------------------------------------- driving

/// Reads the controller into the player's car; START begins a new race.
fn steer_player(
    gamepads: Query<&Gamepad>,
    mut player: Query<&mut Car, With<Player>>,
    race: Res<Race>,
    mut commands: Commands,
) {
    let (Some(gamepad), Ok(mut car)) = (gamepads.iter().next(), player.single_mut()) else {
        return;
    };
    if gamepad.just_pressed(GamepadButton::Start) && race.started() {
        commands.insert_resource(Race::default());
        commands.queue(restart);
        return;
    }
    let mut steer = gamepad.left_stick().x;
    if steer.abs() < 0.25 {
        steer = gamepad.pressed(GamepadButton::DPadRight) as i32 as f32
            - gamepad.pressed(GamepadButton::DPadLeft) as i32 as f32;
    }
    // The d-pad drives too: up accelerates, down brakes. On a keyboard (the web page and
    // the PC's window, where the arrows are the d-pad) that is how one expects to drive.
    let brake = gamepad.pressed(GamepadButton::West)
        || gamepad.pressed(GamepadButton::East)
        || gamepad.pressed(GamepadButton::DPadDown);
    let throttle = gamepad.pressed(GamepadButton::South) || gamepad.pressed(GamepadButton::DPadUp);
    car.controls = Controls {
        throttle: throttle as i32 as f32,
        brake: brake as i32 as f32,
        steer,
    };
}

/// Puts every car back on the starting grid.
fn restart(world: &mut World) {
    let (line, count) = {
        let track = &world.resource::<Circuit>().0;
        (*track.piece(0), track.len())
    };
    let heading = ps2_rt::float::atan2(line.along.y, line.along.x);
    let mut query = world.query::<(&mut Car, Option<&Player>)>();
    let mut slot = 0;
    for (mut car, player) in query.iter_mut(world) {
        let place = if player.is_some() { 3 } else { slot };
        if player.is_none() {
            slot += 1;
        }
        let position = line.centre - line.along * (5.0 + 5.5 * (place / 2) as f32)
            + line.left * if place % 2 == 0 { 2.0 } else { -2.0 };
        *car = Car::new(position, heading, count - 2);
    }
}

fn steer_computers(circuit: Res<Circuit>, mut cars: Query<(&mut Car, &Driver)>) {
    for (mut car, driver) in &mut cars {
        car.controls = driver.drive(&car, &circuit.0);
    }
}

/// Moves every car and keeps the race's clock, laps and finishing order.
fn drive(
    time: Res<Time>,
    circuit: Res<Circuit>,
    mut race: ResMut<Race>,
    mut cars: Query<(&mut Car, Option<&Player>)>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
) {
    // A long frame (a hiccup) must not fling the cars: never step more than 1/20 s.
    let dt = time.delta_secs().min(0.05);
    race.clock += dt;
    // Beep on each second of the countdown, higher on "go".
    let second = race.clock as i32;
    if second > race.announced && second <= COUNTDOWN as i32 {
        race.announced = second;
        audio.play(
            if second == COUNTDOWN as i32 {
                sounds.high
            } else {
                sounds.low
            },
            255,
        );
    }
    if !race.started() {
        return;
    }
    let now = race.time();
    let finished_before = cars
        .iter()
        .filter(|(car, _)| car.finished.is_some())
        .count();
    let mut finished_now = 0;
    for (mut car, player) in &mut cars {
        let lap_before = car.lap;
        if car.finished.is_some() {
            // Over the line: roll to a stop.
            car.controls = Controls {
                throttle: 0.0,
                brake: 0.6,
                steer: 0.0,
            };
        }
        car.step(&circuit.0, dt);
        // Cars start just behind the line: the first crossing begins lap 1.
        if car.lap > lap_before && car.lap > 1 && player.is_some() {
            audio.play(sounds.lap, 255);
        }
        if car.lap > LAPS && car.finished.is_none() {
            car.finished = Some(now);
            finished_now += 1;
            if player.is_some() {
                race.result = Some(finished_before + finished_now);
            }
        }
    }
}

/// Cars that touch push each other away.
fn bump(mut cars: Query<&mut Car>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    let mut pairs = cars.iter_combinations_mut();
    while let Some([mut a, mut b]) = pairs.fetch_next() {
        let hit = car::collide(&mut a, &mut b);
        if hit > 2.0 {
            audio.play(sounds.bump, (hit * 20.0).min(255.0) as u8);
        }
    }
}

/// A turn by `angle` radians about a unit `axis`, built with the fast sine and cosine.
fn about(axis: Vec3, angle: f32) -> Quat {
    let (s, c) = (
        ps2_rt::float::sin(angle / 2.0),
        ps2_rt::float::cos(angle / 2.0),
    );
    Quat::from_xyzw(axis.x * s, axis.y * s, axis.z * s, c)
}

/// Puts each car's model where its car is, leaning with the forces on it.
/// Gives each car's "Body" its car's colour, once, when the model's parts appear.
fn paint_cars(
    paints: Query<&Paint>,
    mut bodies: Query<(&Name, &ChildOf, &mut Mesh3d), Added<Mesh3d>>,
) {
    for (name, parent, mut body) in &mut bodies {
        if name.as_str() == "Body"
            && let Ok(paint) = paints.get(parent.parent())
        {
            body.color = paint.0;
        }
    }
}

fn place_cars(mut cars: Query<(&Car, &mut Transform)>) {
    for (car, mut transform) in &mut cars {
        transform.translation = Vec3::new(car.position.x, 0.0, car.position.y);
        // The model faces +x; turning about the upright axis by −heading points it along the car.
        transform.rotation =
            about(Vec3::Y, -car.heading) * about(Vec3::X, car.roll) * about(Vec3::Z, car.pitch);
    }
}

/// The camera follows behind and above the player's car, easing towards its place.
fn follow(
    player: Query<&Car, With<Player>>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
    mut settled: Local<bool>,
) {
    let (Ok(car), Ok(mut camera)) = (player.single(), camera.single_mut()) else {
        return;
    };
    let forward = car.forward();
    let behind = car.position - forward * 8.5;
    let wanted = Vec3::new(behind.x, 3.6, behind.y);
    // Jump there the first time, glide afterwards.
    let glide = if *settled { 0.14 } else { 1.0 };
    *settled = true;
    let position = camera.translation + (wanted - camera.translation) * glide;
    let ahead = car.position + forward * 6.0;
    *camera =
        Transform::from_translation(position).looking_at(Vec3::new(ahead.x, 1.0, ahead.y), Vec3::Y);
}

// ---------------------------------------------------------------- display and sound

fn ordinal(place: usize) -> &'static str {
    ["1ST", "2ND", "3RD", "4TH"][place.clamp(1, 4) - 1]
}

fn display(
    race: Res<Race>,
    circuit: Res<Circuit>,
    cars: Query<(&Car, Option<&Player>)>,
    mut lines: Query<(&Hud, &mut Text)>,
) {
    let Some((player, _)) = cars.iter().find(|(_, p)| p.is_some()) else {
        return;
    };
    // The player's place: one more than the number of cars further round (or already finished).
    let mine = player.progress(&circuit.0);
    let ahead = cars
        .iter()
        .filter(|(car, p)| {
            p.is_none()
                && (car.finished.is_some() && player.finished.is_none()
                    || car.finished.is_none()
                        && player.finished.is_none()
                        && car.progress(&circuit.0) > mine)
        })
        .count();
    let place = race.result.unwrap_or(ahead + 1);
    let time = player.finished.unwrap_or(race.time());
    for (line, mut text) in &mut lines {
        let new = match line {
            Hud::Lap => format!("LAP {}/{}", player.lap.clamp(1, LAPS), LAPS),
            Hud::Place => format!("PLACE {}/4", place),
            Hud::Speed => format!("{:3} KM/H", (player.speed().abs() * 3.6) as u32),
            Hud::Clock => format!("{}:{:04.1}", time as u32 / 60, time % 60.0),
            Hud::Message => {
                if let Some(result) = race.result {
                    format!(
                        "{}!\n\nSTART: AGAIN",
                        if result == 1 {
                            "YOU WIN"
                        } else {
                            ordinal(result)
                        }
                    )
                } else if race.clock < COUNTDOWN {
                    format!("{}", (COUNTDOWN - race.clock) as u32 + 1)
                } else if race.time() < 1.0 {
                    "GO!".into()
                } else {
                    "".into()
                }
            }
        };
        if text.text != new {
            text.text = new;
        }
    }
}

/// A hum that rises with the player's speed.
fn engine_sound(
    player: Query<&Car, With<Player>>,
    mut audio: ResMut<Audio>,
    mut sounds: ResMut<Sounds>,
) {
    let Ok(car) = player.single() else { return };
    if sounds.engine.is_none() {
        sounds.engine = audio.play_looped(sounds.engine_sound, 110);
    }
    if let Some(engine) = sounds.engine {
        let revs = car.speed().abs() / car::TOP_SPEED;
        audio.set_pitch(engine, 700 + (revs * 2300.0) as u32);
        audio.set_volume(engine, 80 + (car.controls.throttle * 60.0) as u8);
    }
}

// ---------------------------------------------------------------- automatic checks

/// Runs once: by now the computer cars should be well into their first lap, on the road,
/// and the frame should fit its time budget. (The checks assume nobody is holding the
/// controller, as in an automatic test; when someone is playing they are simply printed.)
fn checks(
    stats: Res<FrameStats>,
    race: Res<Race>,
    circuit: Res<Circuit>,
    display: Res<Display>,
    cars: Query<(&Car, Option<&Driver>)>,
    mut slowest: Local<u32>,
) {
    if stats.frame > 60 && stats.frame < CHECK_FRAME {
        *slowest = (*slowest).max(stats.work_micros);
    }
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    let hz = if display.screen.height == 512 { 50 } else { 60 };
    println!(
        "frame {}: race time {:.1} s, {} triangles, work {} us (3D {} us, 2D {} us; slowest {} us), vu1 {}",
        stats.frame,
        race.time(),
        stats.triangles,
        stats.work_micros,
        stats.draw_3d_micros,
        stats.draw_2d_micros,
        *slowest,
        display.uses_vu1()
    );
    t.check("four cars are on the grid", cars.iter().count() == 4);
    t.check("the race has started", race.started());
    let rivals: Vec<&Car> = cars
        .iter()
        .filter(|(_, driver)| driver.is_some())
        .map(|(car, _)| car)
        .collect();
    for (i, car) in rivals.iter().enumerate() {
        println!(
            "  computer car {i}: piece {} of {}, lap {}, {:.0} km/h, on grass: {}",
            car.piece,
            circuit.0.len(),
            car.lap,
            car.speed() * 3.6,
            car.on_grass
        );
    }
    t.check(
        "the computer cars are racing",
        rivals
            .iter()
            .all(|car| car.piece > 8 && car.piece < circuit.0.len() - 4 && car.speed() > 8.0),
    );
    t.check(
        "the computer cars keep to the road",
        rivals.iter().all(|car| !car.on_grass),
    );
    t.check(
        "the better driver is ahead",
        rivals[0].progress(&circuit.0) > rivals[2].progress(&circuit.0),
    );
    let player = cars
        .iter()
        .find(|(_, driver)| driver.is_none())
        .map(|(car, _)| car);
    t.check(
        "the player's car waits for the player",
        player.is_some_and(|car| car.speed().abs() < 0.5),
    );
    t.check(
        "the scene is being drawn",
        stats.triangles > 100 && stats.texts == 5,
    );
    // Only a console's timing means anything (a PC is far faster; see docs/PLATFORMS.md).
    // And only an optimised build's: debug builds are for finding mistakes, not for speed.
    if cfg!(target_arch = "mips64") && !cfg!(debug_assertions) {
        t.check(
            "every frame fits its time budget",
            *slowest < 1_000_000 / hz,
        );
    }
    t.report();
}
