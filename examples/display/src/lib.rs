//! Display options: the TV standard, a clock that follows the TV's frames, and a wide
//! screen.
//!
//! The game asks for the frame clock (`Clock::Frame`) before the screen opens: every
//! update then moves `Time` by exactly one TV frame, so the bar at the bottom is at the
//! same place, to the bit, after the same number of frames on every run and every
//! platform, and it covers the same distance in a second at 50 Hz as at 60 Hz.
//!
//! The picture starts at 4:3. After the first checks the game switches to 16:9, as a
//! "wide screen" line in a game's options would: the frame buffer keeps its pixels, the
//! camera sees more to the sides, so the cube's face gets narrower in the buffer and a
//! wide TV stretches it back to a square. The disc is 2D: the game squeezes it itself
//! (`Aspect::squeeze`), or it would look like an egg on a wide TV.
//!
//! On a PC: `PS2_REGION=ntsc ./x pc display --test` runs the same checks at 60 Hz.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Aspect, Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, FrameStats, Light, Mesh,
    Mesh3d, Meshes, Ps2Plugin, Quad, Region, Text, View,
};
use bevy_time::{Fixed, Time};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(16, 18, 30);
const RED: Color = Color(220, 60, 60);
const GOLD: Color = Color(240, 200, 60);
const GREEN: Color = Color(80, 200, 120);

/// The frames whose pictures are checked: the last one at 4:3, and one at 16:9.
const STANDARD_FRAME: u32 = 30;
const WIDE_FRAME: u32 = 70;
/// Checksums of those two pictures on a PAL screen (640x512), the same from the PC
/// (debug and release) and the web builds.
const PAL_CRC32: [u32; 2] = [0x5b06_ff85, 0x1415_3c84];

/// The bar moves this many pixels a second, from here.
const SPEED: f32 = 120.0;
const BAR_START: f32 = -250.0;
/// The disc: where its centre is, its radius, and the height of the strips it is made of.
const DISC_AT: Vec2 = Vec2::new(-200.0, 110.0);
const DISC_RADIUS: f32 = 40.0;
const STRIP: f32 = 4.0;

#[derive(Component)]
struct Bar;

/// One strip of the disc, with its width on a 4:3 screen.
#[derive(Component)]
struct Strip(f32);

#[derive(Component)]
struct Label;

/// What the run has done so far.
#[derive(Resource, Default)]
struct Run {
    /// Times `Update` and `FixedUpdate` have run.
    updates: u32,
    fixed_steps: u32,
    /// Where the bar was when one second of frames had passed.
    after_a_second: Option<f32>,
    /// The cube's face in the 4:3 picture: (width, height) in pixels.
    standard_face: (i32, i32),
    checks: Option<Checks>,
}

fn main() {
    println!("display");
    App::new()
        // Before the plugin: it opens the screen.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        // Light shining along the camera's view: the face towards it has its full colour.
        .insert_resource(Light {
            direction: Vec3::new(0.0, 0.0, -1.0),
            ambient: 0.25,
        })
        .init_resource::<Run>()
        .add_systems(Startup, setup)
        .add_systems(Update, (slide, squeeze, label))
        .add_systems(FixedUpdate, |mut run: ResMut<Run>| run.fixed_steps += 1)
        // After Bevy has moved the clock for the update that is starting.
        .add_systems(First, checks.after(bevy_time::TimeSystems))
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let cube = meshes.add(Mesh::cube(2.0));
    commands.spawn((Mesh3d::new(cube, RED), Transform::IDENTITY));

    // A disc out of strips, each as wide as the circle is at its height.
    let mut y = -DISC_RADIUS + STRIP / 2.0;
    while y < DISC_RADIUS {
        let half = bevy_math::ops::sqrt(DISC_RADIUS * DISC_RADIUS - y * y);
        let width = bevy_math::ops::round(half) * 2.0;
        commands.spawn((
            Quad {
                size: Vec2::new(width, STRIP),
                color: GOLD,
            },
            Transform::from_xyz(DISC_AT.x, DISC_AT.y + y, 1.0),
            Strip(width),
        ));
        y += STRIP;
    }

    commands.spawn((
        Quad {
            size: Vec2::new(24.0, 12.0),
            color: GREEN,
        },
        Transform::from_xyz(BAR_START, -170.0, 1.0),
        Bar,
    ));
    commands.spawn((
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 200.0, 2.0),
        Label,
    ));
}

/// Moves the bar by its speed times the frame's time: the same distance in a second on a
/// 50 Hz screen and on a 60 Hz one, because the frame's time differs.
fn slide(
    time: Res<Time>,
    display: Res<Display>,
    mut run: ResMut<Run>,
    mut bars: Query<&mut Transform, With<Bar>>,
) {
    run.updates += 1;
    let Ok(mut bar) = bars.single_mut() else {
        return;
    };
    bar.translation.x += SPEED * time.delta_secs();
    // The first update has no time behind it; after `hz` more, a second has passed.
    if run.updates == display.hz() + 1 {
        run.after_a_second = Some(bar.translation.x);
    }
}

/// Keeps the disc round on the TV: its strips are narrower in the frame buffer when a
/// wide TV is going to stretch them.
fn squeeze(
    display: Res<Display>,
    mut was: Local<Option<Aspect>>,
    mut strips: Query<(&mut Quad, &Strip)>,
) {
    if *was == Some(display.aspect()) {
        return;
    }
    *was = Some(display.aspect());
    for (mut quad, strip) in &mut strips {
        quad.size.x = strip.0 * display.aspect().squeeze();
    }
}

fn label(
    display: Res<Display>,
    mut was: Local<Option<Aspect>>,
    mut labels: Query<&mut Text, With<Label>>,
) {
    if *was == Some(display.aspect()) {
        return;
    }
    *was = Some(display.aspect());
    if let Ok(mut label) = labels.single_mut() {
        label.text = describe(&display);
    }
}

fn describe(display: &Display) -> alloc::string::String {
    format!(
        "{} {} HZ  {}  {} CLOCK",
        match display.screen.region {
            Region::Pal => "PAL",
            Region::Ntsc => "NTSC",
        },
        display.hz(),
        match display.aspect() {
            Aspect::Standard => "4:3",
            Aspect::Wide => "16:9",
        },
        match display.clock() {
            Clock::Frame => "FRAME",
            Clock::Real => "REAL",
        }
    )
}

/// The first and last column, and the first and last row, of the pixels around
/// (`x`, `y`) that have the colour `of`: a filled shape's width and height there.
fn extent(snap: &Snapshot, x: i32, y: i32, of: Color) -> (i32, i32, i32, i32) {
    let is = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= snap.width as i32 || y >= snap.height as i32 {
            return false;
        }
        let pixel = snap.pixel(x as u32, y as u32);
        // Colours come out of float maths, which a PS2 rounds slightly differently.
        let close =
            |shift: u32, want: u8| ((pixel >> shift & 0xFF) as i32 - want as i32).abs() <= 2;
        close(0, of.0) && close(8, of.1) && close(16, of.2)
    };
    let reach = |dx: i32, dy: i32| {
        let mut steps = 0;
        while is(x + (steps + 1) * dx, y + (steps + 1) * dy) {
            steps += 1;
        }
        steps
    };
    if !is(x, y) {
        return (x, x - 1, y, y - 1);
    }
    (
        x - reach(-1, 0),
        x + reach(1, 0),
        y - reach(0, -1),
        y + reach(0, 1),
    )
}

/// Looks at the picture just shown: at 4:3 on `STANDARD_FRAME`, at 16:9 on `WIDE_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    mut display: ResMut<Display>,
    view: Res<View>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut run: ResMut<Run>,
) {
    let phase = match stats.frame {
        STANDARD_FRAME => 0,
        WIDE_FRAME => 1,
        _ => return,
    };
    let mut t = run.checks.take().unwrap_or_default();
    let aspect = display.aspect();
    println!("frame {}: {}", stats.frame, describe(&display));
    let snap = Snapshot::take(&display.screen);
    let (half_w, half_h) = (
        display.screen.width as i32 / 2,
        display.screen.height as i32 / 2,
    );

    // The cube's front face, two metres square, one metre nearer than its centre.
    let (left, right, top, bottom) = extent(&snap, half_w, half_h, RED);
    let (width, height) = (right - left + 1, bottom - top + 1);
    // Where the engine says its corners are, in 2D coordinates.
    let corner = view
        .world_to_screen(Vec3::new(1.0, 1.0, 1.0))
        .unwrap_or_default();
    println!(
        "  cube face {width} x {height} pixels; expected {:.1} x {:.1}",
        corner.x * 2.0,
        corner.y * 2.0
    );
    let name = |what: &str| format!("{what} at {}", ["4:3", "16:9"][phase]);
    t.check(
        &name("the cube's face is where the view says it is"),
        (width as f32 - corner.x * 2.0).abs() <= 1.5
            && (height as f32 - corner.y * 2.0).abs() <= 1.5,
    );
    // A square face on the TV: the screen's shape times height over width of its pixels.
    let on_tv = width as f32 / height as f32 * aspect.ratio() * display.screen.height as f32
        / display.screen.width as f32;
    println!("  on the TV its width is {on_tv:.3} of its height");
    t.check(
        &name("the cube's face is square on the TV"),
        (on_tv - 1.0).abs() < 0.03,
    );

    // The disc: its widest strip and its height.
    let centre = (
        half_w + DISC_AT.x as i32,
        half_h - DISC_AT.y as i32 - STRIP as i32 / 2,
    );
    let (left, right, top, bottom) = extent(&snap, centre.0, centre.1, GOLD);
    let (wide, high) = (right - left + 1, bottom - top + 1);
    println!("  disc {wide} x {high} pixels");
    t.check(
        &name("the disc is as wide as its squeeze says, and as high as ever"),
        wide == (DISC_RADIUS * 2.0 * aspect.squeeze()) as i32 && high == DISC_RADIUS as i32 * 2,
    );

    if phase == 0 {
        t.check("the game starts at 4:3", aspect == Aspect::Standard);
        t.check(
            "the game got the clock it asked for",
            display.clock() == Clock::Frame,
        );
        run.standard_face = (width, height);
    } else {
        let (was_wide, was_high) = run.standard_face;
        t.check(
            "at 16:9 the face is three quarters as wide in the frame buffer, and as high",
            (width as f32 - was_wide as f32 * 0.75).abs() <= 1.5 && height == was_high,
        );
    }

    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if display.screen.region == Region::Pal {
        t.check(
            &name("picture is identical to the reference"),
            crc == PAL_CRC32[phase],
        );
    }

    if phase == 0 {
        // From the next frame on: a wide screen.
        display.set_aspect(Aspect::Wide);
        run.checks = Some(t);
        return;
    }

    // The clock. One frame of time for every update but the first; the update that is
    // starting now has had its step already.
    let period = Duration::from_nanos(1_000_000_000 / display.hz() as u64);
    let steps = run.updates;
    println!(
        "  {} updates, {} fixed steps, elapsed {:?}, bar at {}",
        run.updates,
        run.fixed_steps,
        time.elapsed(),
        run.after_a_second.unwrap_or(f32::NAN)
    );
    t.check(
        "one update for every frame shown",
        run.updates == stats.frame,
    );
    t.check(
        "time has moved one TV frame per update, exactly",
        time.elapsed() == period * steps && fixed.timestep() == period,
    );
    t.check(
        "FixedUpdate ran once per update after the first",
        run.fixed_steps == run.updates - 1,
    );
    // The same sum the game made: the bar is there to the bit, on every run.
    let mut expected = BAR_START;
    for _ in 0..display.hz() {
        expected += SPEED * period.as_secs_f32();
    }
    t.check(
        "after a second of frames the bar is exactly where the sum puts it",
        run.after_a_second.map(f32::to_bits) == Some(expected.to_bits()),
    );
    t.check(
        "a second moves the bar by its speed, at 50 Hz and at 60 Hz",
        run.after_a_second
            .is_some_and(|x| (x - BAR_START - SPEED).abs() < 0.01),
    );
    t.report();
}
