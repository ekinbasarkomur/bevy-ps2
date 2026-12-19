//! Embers: particles from the engine's [`Emitter`], in 2D and in 3D.
//!
//! What is on screen while the checks run:
//!
//! - bottom left, a **fountain** of sparks (2D): 100 new ones a second;
//! - bottom right, a **burst** of 40 soft dots thrown out on demand (2D, with a
//!   picture), and beside the fountain a **one-shot** burst whose entity removes
//!   itself when its last particle has died;
//! - along the top, particles that stand still, for reading pixels back: one alone,
//!   two on the same spot (twice as bright: particles are added to the picture), one
//!   with a picture, one mixed the ordinary way (`Blend::Over`), and an emitter that
//!   was asked for more particles than it can hold;
//! - in 3D, a **wall** with a particle behind it (hidden) and one in front (shown), a
//!   pane of **glass** with a particle behind it and one in front (mixed in the right
//!   order), one over the background whose size is checked, and a small **fire**.
//!
//! While the checks run every frame counts as a fiftieth of a second whatever the clock
//! says (Bevy's `TimeUpdateStrategy`), so the particles are the same, one for one, on
//! every machine and in every run. After the picture has been checked the example
//! measures what 200, 500 and 1000 particles cost, in 2D and in 3D, and prints it.
//! Then the scene comes back and the clock runs again. That is on the console and in the
//! tests; in the PC's window and on the web page there are no checks and no
//! measurements: the clock runs and the controller is the player's from the start. F1
//! (or "Play by itself" on the page) starts it again as the tests run it.
//!
//! Left stick or d-pad: move the fountain. ✕: a burst. (Keyboard, on the web and in the
//! PC's window: A D or left and right arrows, Space.)
//!
//! Particles are added to the picture (`Blend::Add`). On a PC and the web that
//! arithmetic is the software model's, taken from the graphics chip's public
//! documentation: it has NOT been measured on a console yet (see `docs/effects.md`).
#![no_std]
extern crate alloc;
use alloc::format;
use alloc::vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    AlphaMode, Blend, Camera3d, ClearColor, Color, Display, Emitter, FrameStats, Mesh, Mesh3d,
    MeshId, Meshes, Ps2Plugin, Spread, SpriteSheet, Text,
};
use bevy_time::{Time, TimeUpdateStrategy};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::float::{cos, sin};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const DARK: Color = Color(10, 10, 18);
/// A spark's colour as it cools.
const HEAT: [Color; 4] = [
    Color(255, 255, 230),
    Color(255, 190, 80),
    Color(220, 70, 40),
    Color(60, 20, 24),
];
/// The particles that stand still.
const EMBER: Color = Color(60, 40, 20);
const SMOKE: Color = Color(90, 90, 100);
const GLOW: Color = Color(100, 80, 200);
/// The picture's solid half.
const ORANGE: Color = Color(200, 100, 50);
const WALL: Color = Color(60, 40, 20);
const GLASS: Color = Color(220, 220, 255);

/// The camera: at this distance in front of the wall, looking straight at it.
const EYE: f32 = 8.0;
const FOV: f32 = 50.0;

/// Where the still particles are, in the 2D world.
const ALONE_AT: Vec2 = Vec2::new(-60.0, 225.0);
const PAIR_AT: Vec2 = Vec2::new(-20.0, 225.0);
const PICTURE_AT: Vec2 = Vec2::new(40.0, 225.0);
const SMOKE_AT: Vec2 = Vec2::new(100.0, 225.0);
/// And in the 3D one.
const WALL_AT: Vec3 = Vec3::new(3.0, 1.5, 0.0);
const HIDDEN_AT: Vec3 = Vec3::new(2.6, 1.5, -1.0);
const SHOWN_AT: Vec3 = Vec3::new(3.0, 1.5, 1.0);
const OPEN_AT: Vec3 = Vec3::new(1.2, 1.5, 0.0);
const GLASS_AT: Vec3 = Vec3::new(-3.0, 1.5, 2.0);
const BEHIND_GLASS_AT: Vec3 = Vec3::new(-3.2, 1.5, 1.0);
const BEFORE_GLASS_AT: Vec3 = Vec3::new(-2.8, 1.5, 3.0);
/// Width and height of a still particle in 3D, in metres.
const STILL_SIZE: f32 = 0.5;

/// The script. Frame numbers are frames shown so far. Every emitter has taken as many
/// steps, the first of them without any time in it (Bevy's clock starts with the first
/// frame): bursts start in it, and what a rate earns starts with the second.
const EARLY: u32 = 10;
const BURST: u32 = 30;
const AFTER_BURST: u32 = 31;
const LOOK: u32 = 40;
const LATER: u32 = 62;
/// Then the measurements start.
const MEASURE: u32 = 64;
/// Checksum of the picture at `LOOK` at 640x512 AS THE SOFTWARE MODEL DRAWS IT. Not a
/// console's: the model's arithmetic for adding is from documentation and has not been
/// measured on a console yet.
const MODEL_CRC32: u32 = 0xe2eb_94a1;

/// What is measured, one after the other: 2D or 3D, and how many particles.
const RUNS: [(bool, u32); 6] = [
    (false, 200),
    (false, 500),
    (false, 1000),
    (true, 200),
    (true, 500),
    (true, 1000),
];
/// A run lets things settle for this many frames, then measures for this many.
const SETTLE: u32 = 3;
const MEASURED: u32 = 8;

#[derive(Component)]
struct Fountain;
#[derive(Component)]
struct Burster;
#[derive(Component)]
struct OneShot;
#[derive(Component)]
struct Fire;
#[derive(Component)]
struct Crowd;
/// The emitter a measurement uses: the 2D one or the 3D one.
#[derive(Component)]
struct Measured(bool);
#[derive(Component)]
struct Meter;

/// What `setup` made that the scene is built from.
#[derive(Resource, Clone, Copy)]
struct Parts {
    sheet: SpriteSheet,
}

#[derive(Resource, Default)]
struct Story {
    checks: Checks,
    /// Which of `RUNS` is being measured, and for how many frames so far.
    run: usize,
    frames: u32,
    /// Microseconds so far in this run: moving the particles, and drawing them.
    step: u32,
    draw: u32,
    /// The checks are done and the game is the player's.
    free: bool,
}

fn main() {
    println!("embers");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        .init_resource::<Story>()
        // The script's clock: one PAL frame a frame. `control` hands time back.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_systems(Startup, setup)
        .add_systems(Update, (control, meter).chain())
        .add_systems(First, checks)
        .run();
}

/// The particles' picture, 16 by 8: two frames of 8 by 8. The first is half solid
/// orange and half nothing (for reading back); the second a soft round dot.
fn picture() -> [u32; 128] {
    core::array::from_fn(|i| {
        let (x, y) = ((i % 16) as i32, (i / 16) as i32);
        if x < 4 {
            ORANGE.pixel()
        } else if x < 8 {
            0x00FF_FFFF
        } else {
            // Twice the distance from the middle of the frame, squared: 2 to 98.
            let (dx, dy) = (2 * (x - 8) - 7, 2 * y - 7);
            let alpha = (0x80 - (dx * dx + dy * dy) * 3).max(0) as u32;
            0x00FF_FFFF | alpha << 24
        }
    })
}

/// A flat panel facing the camera.
fn panel(width: f32, height: f32) -> Mesh {
    let (x, y) = (width / 2.0, height / 2.0);
    Mesh::new(
        vec![
            Vec3::new(-x, -y, 0.0),
            Vec3::new(x, -y, 0.0),
            Vec3::new(x, y, 0.0),
            Vec3::new(-x, y, 0.0),
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    )
}

/// A mesh shown in exactly its own colour: no light on it.
fn unlit(mesh: MeshId, color: Color) -> Mesh3d {
    let mut part = Mesh3d::new(mesh, color);
    part.unlit = true;
    part
}

/// An emitter whose `count` particles stand still in one colour and never die.
fn still(mut emitter: Emitter, count: u32, color: Color) -> Emitter {
    emitter.rate = 0.0;
    emitter.lifetime = (10_000.0, 10_000.0);
    emitter.velocity = Vec3::ZERO;
    emitter.spread = Spread::None;
    emitter.color(color, color);
    emitter.burst(count);
    emitter
}

fn setup(mut commands: Commands, mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let half_h = display.screen.height as f32 / 2.0;
    let texture = display.load_texture(16, 8, &picture());
    let parts = Parts {
        sheet: SpriteSheet::grid(texture, 8, 8, 2, 1),
    };
    commands.insert_resource(parts);
    commands.spawn((
        Camera3d {
            fov_degrees: FOV,
            near: 1.0,
            far: 30.0,
        },
        Transform::from_xyz(0.0, 0.0, EYE),
    ));
    let wall = meshes.add(panel(2.0, 2.0));
    commands.spawn((unlit(wall, WALL), Transform::from_translation(WALL_AT)));
    let pane = meshes.add(panel(1.2, 1.2));
    let mut glass = unlit(pane, GLASS);
    glass.alpha_mode = AlphaMode::Blend;
    glass.opacity = 128;
    commands.spawn((glass, Transform::from_translation(GLASS_AT)));
    commands.spawn((
        Text::new("EMBERS", 2, Color(200, 205, 230)),
        Transform::from_xyz(-250.0, half_h - 22.0, 9.0),
    ));
    commands.spawn((
        Meter,
        Text::new("", 1, Color(200, 205, 230)),
        Transform::from_xyz(120.0, -half_h + 16.0, 9.0),
    ));
    // The two emitters the measurements use: empty, and so not drawn, until then.
    let mut flat = still(Emitter::new_2d(1000), 0, EMBER);
    flat.area = Vec3::new(280.0, 200.0, 0.0);
    flat.size = (4.0, 4.0);
    flat.velocity = Vec3::new(4.0, 6.0, 0.0);
    flat.spread = Spread::Box(Vec3::new(4.0, 4.0, 0.0));
    flat.gravity = Vec3::new(0.0, -2.0, 0.0);
    commands.spawn((Measured(false), flat, Transform::from_xyz(0.0, 0.0, 5.0)));
    let mut deep = still(Emitter::new_3d(1000), 0, EMBER);
    deep.area = Vec3::new(3.0, 2.0, 2.0);
    deep.size = (0.06, 0.06);
    deep.velocity = Vec3::new(0.02, 0.03, 0.0);
    deep.spread = Spread::Box(Vec3::splat(0.02));
    deep.gravity = Vec3::new(0.0, -0.01, 0.0);
    commands.spawn((Measured(true), deep, Transform::default()));
    populate(&mut commands, parts, half_h);
}

/// Makes every emitter of the scene.
fn populate(commands: &mut Commands, parts: Parts, half_h: f32) {
    // --- 2D. A fountain: 100 sparks a second, each for 0.99 seconds.
    let mut fountain = Emitter::new_2d(128);
    fountain.rate = 100.0;
    fountain.lifetime = (0.99, 0.99);
    fountain.velocity = Vec3::new(0.0, 330.0, 0.0);
    fountain.spread = Spread::Cone(12.0);
    fountain.speed = (0.8, 1.2);
    fountain.gravity = Vec3::new(0.0, -520.0, 0.0);
    fountain.size = (6.0, 2.0);
    fountain.colors = HEAT;
    commands.spawn((
        Fountain,
        fountain,
        Transform::from_xyz(-200.0, -half_h + 26.0, 5.0),
    ));
    // Soft dots thrown out in every direction when asked for, slowing down as they go.
    let mut burster = Emitter::new_2d(64);
    burster.rate = 0.0;
    burster.lifetime = (0.59, 0.59);
    burster.velocity = Vec3::new(0.0, 260.0, 0.0);
    burster.spread = Spread::Cone(180.0);
    burster.speed = (0.4, 1.0);
    burster.drag = 2.0;
    burster.size = (20.0, 8.0);
    burster.color(Color(120, 160, 255), Color(20, 20, 120));
    burster.texture = Some((parts.sheet, 1));
    commands.spawn((Burster, burster, Transform::from_xyz(190.0, -150.0, 5.0)));
    // A burst that is made, plays and is gone, entity and all.
    let mut pop = Emitter::new_2d(20);
    pop.lifetime = (0.39, 0.39);
    pop.velocity = Vec3::new(0.0, 90.0, 0.0);
    pop.spread = Spread::Cone(180.0);
    pop.size = (5.0, 1.0);
    pop.color(Color(140, 255, 160), Color(0, 60, 20));
    commands.spawn((
        OneShot,
        Emitter::burst_once(pop, 20),
        Transform::from_xyz(-60.0, -180.0, 5.0),
    ));
    // Still ones, for reading back: one, two on one spot, one with the picture, and
    // one mixed the ordinary way at half strength.
    let square = |count: u32, color: Color| {
        let mut emitter = still(Emitter::new_2d(4), count, color);
        emitter.size = (16.0, 16.0);
        emitter
    };
    commands.spawn((
        square(1, EMBER),
        Transform::from_translation(ALONE_AT.extend(5.0)),
    ));
    commands.spawn((
        square(2, EMBER),
        Transform::from_translation(PAIR_AT.extend(5.0)),
    ));
    let mut framed = square(1, Color(255, 255, 255));
    framed.size = (32.0, 32.0);
    framed.texture = Some((parts.sheet, 0));
    commands.spawn((framed, Transform::from_translation(PICTURE_AT.extend(5.0))));
    let mut smoke = square(1, SMOKE);
    smoke.opacity = (128, 128);
    commands.spawn((
        smoke,
        Blend::Over,
        Transform::from_translation(SMOKE_AT.extend(5.0)),
    ));
    // Asked for 100, room for 16: the rest are left out.
    let mut crowd = still(Emitter::new_2d(16), 100, EMBER);
    crowd.area = Vec3::new(30.0, 16.0, 0.0);
    crowd.size = (3.0, 3.0);
    commands.spawn((Crowd, crowd, Transform::from_xyz(250.0, 225.0, 5.0)));

    // --- 3D. Still ones behind and in front of the wall and the glass, and in the open.
    for at in [
        HIDDEN_AT,
        SHOWN_AT,
        OPEN_AT,
        BEHIND_GLASS_AT,
        BEFORE_GLASS_AT,
    ] {
        let mut emitter = still(Emitter::new_3d(1), 1, GLOW);
        emitter.size = (STILL_SIZE, STILL_SIZE);
        commands.spawn((emitter, Transform::from_translation(at)));
    }
    // A small fire: soft dots that rise, shrink and cool.
    let mut fire = Emitter::new_3d(96);
    fire.rate = 60.0;
    fire.lifetime = (0.5, 0.9);
    fire.velocity = Vec3::new(0.0, 1.8, 0.0);
    fire.spread = Spread::Cone(18.0);
    fire.area = Vec3::new(0.25, 0.0, 0.25);
    fire.size = (0.5, 0.1);
    fire.colors = [
        Color(120, 110, 90),
        Color(120, 70, 20),
        Color(90, 20, 10),
        Color(20, 4, 4),
    ];
    fire.texture = Some((parts.sheet, 1));
    commands.spawn((Fire, fire, Transform::from_xyz(0.0, -1.2, 0.0)));
}

/// The script's one event, and afterwards the controller: the stick moves the
/// fountain, ✕ asks for a burst.
fn control(
    stats: Res<FrameStats>,
    story: Res<Story>,
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut clock: ResMut<TimeUpdateStrategy>,
    mut bursters: Query<&mut Emitter, With<Burster>>,
    mut fountains: Query<&mut Transform, With<Fountain>>,
) {
    if !story.free {
        if stats.frame == BURST
            && let Ok(mut burster) = bursters.single_mut()
        {
            burster.burst(40);
        }
        return;
    }
    if !matches!(*clock, TimeUpdateStrategy::Automatic) {
        *clock = TimeUpdateStrategy::Automatic;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut steer = gamepad.left_stick().x;
    if steer.abs() < 0.2 {
        steer = gamepad.dpad().x; // a worn stick never rests exactly at the centre
    }
    if let Ok(mut fountain) = fountains.single_mut() {
        fountain.translation.x =
            (fountain.translation.x + steer * 300.0 * time.delta_secs()).clamp(-280.0, 280.0);
    }
    if gamepad.just_pressed(GamepadButton::South)
        && let Ok(mut burster) = bursters.single_mut()
    {
        burster.burst(40);
    }
}

/// Twice a second, once the checks are done: how many particles, and what they cost.
fn meter(stats: Res<FrameStats>, story: Res<Story>, mut meters: Query<&mut Text, With<Meter>>) {
    if !story.free || stats.frame % 25 != 0 {
        return;
    }
    if let Ok(mut text) = meters.single_mut() {
        text.text = format!(
            "{} PARTICLES  STEP {} US  DRAW {} US",
            stats.particles, stats.profile.particle_step_micros, stats.profile.particle_draw_micros
        );
    }
}

type Rgb = (i32, i32, i32);

fn rgb(color: Color) -> Rgb {
    (color.0 as i32, color.1 as i32, color.2 as i32)
}

/// What the graphics chip's blend formula gives for one pixel: `source` with `alpha`
/// (128 is 1.0) added to `under`, or (`over`) mixed over it. Per channel, with the
/// product shifted down by 7 bits and the result kept within 0..=255.
fn mixed(over: bool, source: Rgb, alpha: i32, under: Rgb) -> Rgb {
    let channel = |s: i32, d: i32| {
        let product = if over { s - d } else { s } * alpha;
        ((product >> 7) + d).clamp(0, 255)
    };
    (
        channel(source.0, under.0),
        channel(source.1, under.1),
        channel(source.2, under.2),
    )
}

type Emitters<'w, 's> = (
    Query<'w, 's, &'static Emitter, With<Fountain>>,
    Query<'w, 's, &'static Emitter, With<Burster>>,
    Query<'w, 's, &'static Emitter, With<OneShot>>,
    Query<'w, 's, &'static Emitter, With<Fire>>,
    Query<'w, 's, &'static Emitter, With<Crowd>>,
    Query<'w, 's, (Entity, &'static Emitter), Without<Measured>>,
);

/// The two emitters of the measurements are none of the scene's.
type NotOfTheScene = (
    Without<Fountain>,
    Without<Burster>,
    Without<OneShot>,
    Without<Fire>,
    Without<Crowd>,
);

fn checks(
    mut commands: Commands,
    display: Res<Display>,
    stats: Res<FrameStats>,
    parts: Option<Res<Parts>>,
    mut story: ResMut<Story>,
    (fountains, bursters, one_shots, fires, crowds, scene): Emitters,
    mut measured: Query<(&Measured, &mut Emitter), NotOfTheScene>,
) {
    let Some(parts) = parts else { return };
    if story.free {
        return;
    }
    if !bevy_ps2::self_play() {
        // A person plays: no checks, and the clock and the controller are theirs at once.
        story.free = true;
        return;
    }
    let live = |emitter: Result<&Emitter, _>| emitter.map_or(usize::MAX, |emitter| emitter.live());
    let frame = stats.frame;
    let screen = &display.screen;
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    let mut t = core::mem::take(&mut story.checks);
    if frame == EARLY {
        t.check(
            "100 a second, two a frame: 18 sparks after 9 frames of time",
            live(fountains.single()) == 18,
        );
        t.check(
            "the one-shot burst is all there at once",
            live(one_shots.single()) == 20,
        );
        t.check(
            "the fire, 60 a second: 10 whole ones after 9 frames of time",
            live(fires.single()) == 10,
        );
        t.check(
            "nothing comes from an emitter with no rate until it is asked",
            live(bursters.single()) == 0,
        );
    }
    if frame == AFTER_BURST {
        t.check(
            "a burst on demand: 40 at once",
            live(bursters.single()) == 40,
        );
    }
    if frame == LOOK {
        let snap = Snapshot::take(screen);
        let crc = snap.crc32();
        println!(
            "frame {}: {} particles, step {} us, draw {} us, work {} us",
            frame,
            stats.particles,
            stats.profile.particle_step_micros,
            stats.profile.particle_draw_micros,
            stats.work_micros
        );
        let look = |at: (u32, u32)| {
            let pixel = snap.pixel(at.0, at.1);
            (
                (pixel & 0xFF) as i32,
                (pixel >> 8 & 0xFF) as i32,
                (pixel >> 16 & 0xFF) as i32,
            )
        };
        let alive: usize = scene.iter().map(|(_, emitter)| emitter.live()).sum();
        println!("    {alive} particles alive");
        t.check(
            "every particle alive was sent to the graphics chip",
            stats.particles as usize == alive,
        );
        let mut same = |what: &str, got: Rgb, want: Rgb| {
            if got != want {
                println!("    {what}: {got:?}, expected {want:?}");
            }
            t.check(what, got == want);
        };
        same(
            "78 sparks after 39 frames of time",
            (live(fountains.single()) as i32, 0, 0),
            (78, 0, 0),
        );
        same(
            "the one-shot emitter has removed itself",
            (one_shots.iter().len() as i32, 0, 0),
            (0, 0, 0),
        );
        same(
            "an emitter asked for more than it holds keeps to what it holds",
            (live(crowds.single()) as i32, 0, 0),
            (16, 0, 0),
        );

        // --- 2D. Where a thing at (x, y) of the 2D world is on screen.
        let flat = |at: Vec2, dx: f32| ((half_w + at.x + dx) as u32, (half_h - at.y) as u32);
        let dark = rgb(DARK);
        let once = mixed(false, rgb(EMBER), 128, dark);
        same("the background", look(flat(ALONE_AT, 20.0)), dark);
        same(
            "a particle is added to what is behind it",
            look(flat(ALONE_AT, 0.0)),
            once,
        );
        same(
            "two on one spot are twice as bright",
            look(flat(PAIR_AT, 0.0)),
            mixed(false, rgb(EMBER), 128, once),
        );
        same(
            "a particle with a picture adds its picture",
            look(flat(PICTURE_AT, -8.0)),
            mixed(false, rgb(ORANGE), 128, dark),
        );
        same(
            "and nothing where the picture is empty",
            look(flat(PICTURE_AT, 8.0)),
            dark,
        );
        same(
            "with Blend::Over a particle is mixed the ordinary way",
            look(flat(SMOKE_AT, 0.0)),
            mixed(true, rgb(SMOKE), 64, dark),
        );

        // --- 3D. Where a point of the world is on screen, the way the renderer projects it.
        let half = FOV.to_radians() / 2.0;
        let zoom = cos(half) / sin(half);
        let on_screen = |point: Vec3, right: f32, down: f32| {
            let depth = EYE - point.z;
            let (x, y) = (point.x * zoom / (4.0 / 3.0) / depth, point.y * zoom / depth);
            (
                (half_w + x * half_w + right) as u32,
                (half_h - y * half_h + down) as u32,
            )
        };
        let (wall, glow) = (rgb(WALL), rgb(GLOW));
        same("the wall", look(on_screen(WALL_AT, 0.0, 40.0)), wall);
        same(
            "a particle behind the wall is not drawn",
            look(on_screen(HIDDEN_AT, 0.0, 0.0)),
            wall,
        );
        same(
            "a particle in front of the wall is added to it",
            look(on_screen(SHOWN_AT, 0.0, 0.0)),
            mixed(false, glow, 128, wall),
        );
        let open = mixed(false, glow, 128, dark);
        same(
            "a particle in the open is added to the background",
            look(on_screen(OPEN_AT, 0.0, 0.0)),
            open,
        );
        // Half a metre at 8 metres: 32 pixels wide and 34 high on this screen.
        let wide = STILL_SIZE * zoom / (4.0 / 3.0) / EYE * half_w;
        let high = STILL_SIZE * zoom / EYE * half_h;
        same(
            "its size on screen is its size in the world seen from that far: inside",
            look(on_screen(OPEN_AT, wide / 2.0 - 3.0, high / 2.0 - 3.0)),
            open,
        );
        same(
            "and just outside, to the side",
            look(on_screen(OPEN_AT, wide / 2.0 + 3.0, 0.0)),
            dark,
        );
        same(
            "and just outside, below",
            look(on_screen(OPEN_AT, 0.0, high / 2.0 + 3.0)),
            dark,
        );
        // The glass is see-through too: what is behind it is drawn before it, and
        // what is in front of it after.
        let pane = mixed(true, rgb(GLASS), 64, dark);
        same("the glass", look(on_screen(GLASS_AT, 0.0, 40.0)), pane);
        same(
            "a particle behind the glass is seen through it",
            look(on_screen(BEHIND_GLASS_AT, 0.0, 0.0)),
            mixed(true, rgb(GLASS), 64, open),
        );
        same(
            "a particle in front of the glass is added on top of it",
            look(on_screen(BEFORE_GLASS_AT, 0.0, 0.0)),
            mixed(false, glow, 128, pane),
        );
        println!(
            "framebuffer crc32 = {crc:#010x} (the software model's picture; not confirmed on a console)"
        );
        // The model's own number, so that a PC and a browser are known to draw the
        // same particles. A console is not held to it until the blend arithmetic has
        // been measured there.
        if screen.height == 512 && !cfg!(target_arch = "mips64") {
            t.check(
                "the picture is the software model's reference",
                crc == MODEL_CRC32,
            );
        }
    }
    if frame == LATER {
        t.check(
            "the fountain holds at 100: as many die as are born",
            live(fountains.single()) == 100,
        );
        t.check("the burst has burnt out", live(bursters.single()) == 0);
    }
    // --- What particles cost: the scene goes, and one emitter holds 200, 500 and 1000.
    if frame == MEASURE {
        for (entity, _) in &scene {
            commands.entity(entity).despawn();
        }
    }
    if frame > MEASURE {
        let (three_d, count) = RUNS[story.run];
        for (which, mut emitter) in &mut measured {
            if story.frames == 0 {
                emitter.clear();
                if which.0 == three_d {
                    emitter.burst(count);
                }
            } else if which.0 == three_d && story.frames == SETTLE {
                t.check(
                    "all of an emitter's particles are alive and drawn",
                    emitter.live() == count as usize && stats.particles == count,
                );
            }
        }
        if story.frames >= SETTLE {
            story.step += stats.profile.particle_step_micros;
            story.draw += stats.profile.particle_draw_micros;
        }
        story.frames += 1;
        if story.frames == SETTLE + MEASURED {
            println!(
                "cost: {} particles in {}: step {} us, draw {} us a frame",
                count,
                if three_d { "3D" } else { "2D" },
                story.step / MEASURED,
                story.draw / MEASURED
            );
            (story.frames, story.step, story.draw) = (0, 0, 0);
            story.run += 1;
        }
        if story.run == RUNS.len() {
            // Done: the scene comes back, and the clock and the controller are the player's.
            for (_, mut emitter) in &mut measured {
                emitter.clear();
            }
            populate(&mut commands, *parts, half_h);
            story.free = true;
            t.report(); // the test runner stops here; the embers keep glowing
            return;
        }
    }
    story.checks = t;
}
