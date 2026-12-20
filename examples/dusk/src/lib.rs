//! Dusk: a walled yard as the light goes, to show the three cheap ways to a better picture.
//!
//! ```text
//! art/      Yard.blend: the source
//! assets/   levels/LVL_Yard.glb        what you see, with two suns and the camera
//!           collision/COL_Yard.glb     the floor, the platform and the ramp up to it
//! ```
//!
//! - **Baked light.** The yard's materials are Emission shaders in Blender, so the level
//!   is shown exactly as painted: the lamp's warm pool on the paving, the dark foot of
//!   the walls, the paving texture multiplied in. None of it is worked out at run time.
//! - **Coloured lights.** The white ball on the stand, the bouncing ball and the crate
//!   are ordinary lit meshes. The level's two suns (a low orange one, a weaker blue one
//!   from the other side) arrive from Blender as [`Sun`] entities, and the [`Ambient`]
//!   set below adds a dusk-blue sky and a little warm light thrown back by the ground.
//! - **Blob shadows.** The ball and the crate each have a [`BlobShadow`]: a soft dark
//!   patch on whatever floor is under them, the platform and the ramp included, fainter
//!   the higher they are.
//! - **A sky.** A [`Sky`] behind it all: night blue overhead, the last orange at the
//!   horizon.
//!
//! Nothing to steer: the ball circles the yard on its own. The checks run 40 and 100
//! frames in: once with the ball over the paving, once with it over the platform.
#![no_std]
extern crate alloc;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    Ambient, BlobShadow, Camera3d, ClearColor, Color, Display, FrameStats, Mesh, Mesh3d, Meshes,
    Ps2Plugin, SceneId, Scenes, Sky, Sun, Text,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::float::{cos, sin};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const NIGHT: Color = Color(30, 28, 58);
/// The sky: night overhead, the last light at the horizon, dark land below it.
const GLOW: Color = Color(230, 120, 70);
const LAND: Color = Color(24, 20, 30);
/// Light from all around: dusk blue from the sky, a little warmth back from the ground.
const SKY: Color = Color(50, 60, 110);
const GROUND: Color = Color(45, 32, 24);
/// The bouncing ball's radius, the circle it runs on, and how high it bounces.
const BALL: f32 = 0.45;
const CIRCLE: f32 = 4.5;
const BOUNCE: f32 = 0.7;
/// Where the crate hovers.
const CRATE: Vec3 = Vec3::new(5.2, 1.3, -4.6);
/// The white ball on the stand (object "Orb" in the level): its middle and radius.
const ORB: Vec3 = Vec3::new(-1.5, 1.6, 1.0);
const ORB_RADIUS: f32 = 0.7;
/// The top of the platform.
const PLATFORM: f32 = 0.6;
/// The frames the checks look at: the ball over the paving, then over the platform.
const FIRST_LOOK: u32 = 40;
const SECOND_LOOK: u32 = 100;

#[derive(Resource)]
struct Yard {
    level: SceneId,
}

#[derive(Component)]
struct Ball;

#[derive(Component)]
struct Crate;

/// How many times the ball has been moved, and what the checks saw the first time.
#[derive(Resource, Default)]
struct Story {
    step: u32,
    /// The step the picture on screen was drawn from.
    shown: u32,
    first: Option<First>,
    checks: Checks,
}

/// Pixels of the first look, to compare with the second.
struct First {
    under_ball: (u32, u32),
    under_ball_colour: u32,
    on_platform: (u32, u32),
    on_platform_colour: u32,
    quiet: (u32, u32),
    quiet_colour: u32,
}

fn main() {
    println!("dusk");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(NIGHT))
        .insert_resource(Sky::new(NIGHT, GLOW, LAND))
        // This line switches from the one white light to the level's coloured suns.
        .insert_resource(Ambient::new(SKY, GROUND))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (roll, turn))
        .add_systems(bevy_app::First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let level = scenes
        .load_level("Yard", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Yard { level });

    // What moves is lit at run time and has a shadow.
    let ball = meshes.add(Mesh::sphere(BALL, 8, 12));
    commands.spawn((
        Ball,
        Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
        BlobShadow::new(0.6),
        Transform::default(),
    ));
    let cube = meshes.add(Mesh::cube(0.9));
    commands.spawn((
        Crate,
        Mesh3d::new(cube, Color(235, 235, 235)),
        BlobShadow::new(0.9),
        Transform::from_translation(CRATE),
    ));
    let half_h = display.screen.height as f32 / 2.0;
    commands.spawn((
        Text::new("DUSK", 2, Color(255, 220, 160)),
        Transform::from_xyz(-250.0, half_h - 40.0, 1.0),
    ));
}

/// Where the ball is after `step` moves: on its circle, bouncing on the floor under it.
/// Returns its place and the height of that floor.
fn ball_at(step: u32, scenes: &Scenes, yard: &Yard) -> (Vec3, f32) {
    // Timed so that the two looks find it at the top of a bounce: far from the camera
    // over the paving, then over the platform.
    let since = step as f32 - FIRST_LOOK as f32;
    let angle = (-90.0 + since * (130.0 / 60.0)).to_radians();
    let (x, z) = (CIRCLE * cos(angle), CIRCLE * sin(angle));
    let floor = scenes
        .collision(yard.level)
        .and_then(|collision| collision.ground(Vec3::new(x, 10.0, z), 0.0))
        .unwrap_or(0.0);
    let hop = BOUNCE * sin((step as f32 + 10.0) * (core::f32::consts::PI / 20.0)).abs();
    (Vec3::new(x, floor + BALL + hop, z), floor)
}

fn roll(
    mut story: ResMut<Story>,
    scenes: Res<Scenes>,
    yard: Res<Yard>,
    mut ball: Query<&mut Transform, With<Ball>>,
) {
    story.step += 1;
    story.shown = story.step;
    let (place, _) = ball_at(story.step, &scenes, &yard);
    for mut transform in &mut ball {
        transform.translation = place;
    }
}

fn turn(story: Res<Story>, mut crates: Query<&mut Transform, With<Crate>>) {
    let t = story.step as f32;
    for mut transform in &mut crates {
        transform.translation = CRATE + Vec3::Y * (0.6 * sin(t * 0.05));
        transform.rotation = Quat::from_rotation_y(t * 0.03) * Quat::from_rotation_x(t * 0.021);
    }
}

// A Bevy system.
#[allow(clippy::too_many_arguments)]
fn checks(
    display: Res<Display>,
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    yard: Res<Yard>,
    mut story: ResMut<Story>,
    cameras: Query<(&Camera3d, &GlobalTransform)>,
    suns: Query<(&Sun, &GlobalTransform)>,
    shadows: Query<&BlobShadow>,
) {
    if stats.frame != FIRST_LOOK && stats.frame != SECOND_LOOK {
        return;
    }
    let screen = &display.screen;
    let Ok((lens, eye)) = cameras.single() else {
        panic!("the level has no camera");
    };
    // Where a point of the world is on screen, the way the renderer projects it.
    let view = eye.to_matrix().inverse();
    let half = lens.fov_degrees.to_radians() / 2.0;
    let zoom = cos(half) / sin(half);
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    let on_screen = |point: Vec3| {
        let p = view.transform_point3(point);
        let (x, y) = (p.x * zoom / (4.0 / 3.0) / -p.z, p.y * zoom / -p.z);
        ((half_w + x * half_w) as u32, (half_h - y * half_h) as u32)
    };
    let snap = Snapshot::take(screen);
    let rgb = |pixel: u32| {
        (
            (pixel & 0xFF) as i32,
            (pixel >> 8 & 0xFF) as i32,
            (pixel >> 16 & 0xFF) as i32,
        )
    };
    let look = |at: (u32, u32)| snap.pixel(at.0, at.1) & 0xFF_FFFF;
    // The floor a little towards the camera from under the ball: still well inside its
    // shadow, and not hidden by the ball itself.
    let (ball, floor) = ball_at(story.shown, &scenes, &yard);
    let under = on_screen(Vec3::new(ball.x, floor + 0.02, ball.z + 0.15));

    if stats.frame == FIRST_LOOK {
        let mut t = core::mem::take(&mut story.checks);
        println!(
            "frame {}: {} triangles, work {} us (3D {} us), vu1 {}",
            stats.frame,
            stats.triangles,
            stats.work_micros,
            stats.draw_3d_micros,
            display.uses_vu1()
        );
        println!("  {:?}", stats.profile);
        t.check("the yard is drawn", stats.triangles > 600);
        t.check(
            "the level's collision came with it",
            scenes.collision(yard.level).is_some_and(|c| c.len() >= 20),
        );

        // --- Coloured lights from Blender.
        let mut key = None;
        let mut fill = None;
        for (sun, at) in &suns {
            println!(
                "  sun: colour {:?}, brightness {:.2}, shines towards {:.2?}",
                sun.color,
                sun.brightness,
                at.rotation() * Vec3::NEG_Z
            );
            if sun.color.0 > sun.color.2 {
                key = Some((*sun, at.rotation() * Vec3::Z));
            } else {
                fill = Some((*sun, at.rotation() * Vec3::Z));
            }
        }
        t.check("the level's two suns arrived", suns.iter().len() == 2);
        let (Some((key, to_key)), Some((fill, to_fill))) = (key, fill) else {
            t.check("one sun is warm and one is cool", false);
            t.finish();
        };
        t.check("one sun is warm and one is cool", true);
        t.check(
            "the warm sun has Blender's colour and full strength",
            key.color.0 == 255
                && key.color.1 > key.color.2 + 40
                && (key.brightness - 1.0).abs() < 0.01,
        );
        t.check(
            "the cool sun is blue and weaker",
            fill.color.2 == 255 && fill.color.0 < 150 && (0.5..0.95).contains(&fill.brightness),
        );
        // The white ball on the stand: the side towards each sun takes that sun's colour.
        let warm = rgb(look(on_screen(ORB + to_key * ORB_RADIUS)));
        let cool = rgb(look(on_screen(ORB + to_fill * ORB_RADIUS)));
        println!("  the white ball: towards the warm sun {warm:?}, towards the cool sun {cool:?}");
        t.check(
            "a white ball is orange on the side of the warm sun",
            warm.0 > 230 && warm.0 > warm.1 + 30 && warm.1 > warm.2 + 15,
        );
        t.check(
            "and blue on the side of the cool sun",
            cool.2 > 230 && cool.2 > cool.1 + 30 && cool.1 > cool.0 + 15,
        );
        // Its top gets the sky's blue on top of that, its underside the ground's warmth:
        // with no sun on either, the top is bluer than the underside is.
        let above = rgb(look(on_screen(
            ORB + Vec3::new(0.0, 0.97, 0.24) * ORB_RADIUS,
        )));
        println!("  the white ball's top {above:?}");
        t.check(
            "the top of the ball is lit by the sky",
            above.2 > SKY.2 as i32 - 10,
        );

        // --- Baked light: the level is shown as painted, whatever the suns do.
        let panel = rgb(look(on_screen(Vec3::new(2.0, 0.9, -7.97))));
        println!("  the painted panel {panel:?}");
        t.check(
            "a painted colour arrives unchanged",
            (panel.0 - 220).abs() <= 1 && (panel.1 - 140).abs() <= 1 && (panel.2 - 60).abs() <= 1,
        );
        // Middles of paving stones (the stones are a metre wide, their joints darker).
        let by_lamp = rgb(look(on_screen(Vec3::new(-3.5, 0.0, -2.5))));
        let far_off = on_screen(Vec3::new(6.5, 0.0, -2.5));
        let dusk = rgb(look(far_off));
        println!("  the paving by the lamp {by_lamp:?}, far from it {dusk:?}");
        t.check(
            "the lamp's pool of light is painted on the paving",
            by_lamp.0 > by_lamp.2 + 25 && by_lamp.0 > 200,
        );
        t.check(
            "far from the lamp the paving is dusk blue",
            dusk.2 > dusk.0 + 20,
        );

        // --- The sky: the glow sits on the horizon (the row of the screen where a
        // point far away at the camera's own height is seen) and fades into night above.
        let ahead = eye.rotation() * Vec3::NEG_Z;
        let level = Vec3::new(ahead.x, 0.0, ahead.z).normalize();
        let (_, horizon) = on_screen(eye.translation() + level * 10_000.0);
        let (high, low) = (rgb(look((320, 4))), rgb(look((320, horizon - 2))));
        println!("  the sky at the top {high:?}, at the horizon (row {horizon}) {low:?}");
        t.check(
            "the sky glows at the horizon",
            (low.0 - GLOW.0 as i32).abs() < 12 && (low.2 - GLOW.2 as i32).abs() < 12,
        );
        t.check(
            "and turns to night above it",
            high.0 < low.0 - 40 && high.2 - high.0 > low.2 - low.0 + 40,
        );
        // (To within one step: each band is two triangles, and the graphics chip
        // rounds a colour a hair differently on either side of the line between them.)
        let (left, right) = (rgb(look((20, 30))), rgb(look((620, 30))));
        t.check(
            "a row of sky is one colour from side to side",
            (left.0 - right.0).abs() <= 1
                && (left.1 - right.1).abs() <= 1
                && (left.2 - right.2).abs() <= 1,
        );

        // --- Blob shadows.
        t.check("two things have a shadow", shadows.iter().len() == 2);
        t.check("the ball is over the paving", floor == 0.0);
        // Where the ball will be at the second look: over the platform.
        let (later, later_floor) = ball_at(story.shown + SECOND_LOOK - FIRST_LOOK, &scenes, &yard);
        t.check(
            "the ball's way leads over the platform",
            (later_floor - PLATFORM).abs() < 1e-3,
        );
        let on_platform = on_screen(Vec3::new(later.x, later_floor + 0.02, later.z + 0.15));
        story.first = Some(First {
            under_ball: under,
            under_ball_colour: look(under),
            on_platform,
            on_platform_colour: look(on_platform),
            quiet: far_off,
            quiet_colour: look(far_off),
        });
        story.checks = t;
        return;
    }

    // The second look: the ball has moved on to the platform.
    let mut t = core::mem::take(&mut story.checks);
    let Some(first) = &story.first else {
        t.finish();
    };
    t.check(
        "the ball is over the platform",
        (floor - PLATFORM).abs() < 1e-3,
    );
    let darker = |shaded: u32, open: u32| {
        let (shaded, open) = (rgb(shaded), rgb(open));
        shaded.0 < open.0 - 12 && shaded.1 < open.1 - 12 && shaded.2 < open.2 - 12
    };
    let paving_now = look(first.under_ball);
    println!(
        "  the paving under the ball's first place: {:?} then, {:?} now",
        rgb(first.under_ball_colour),
        rgb(paving_now)
    );
    t.check(
        "the ball's shadow darkened the paving under it",
        darker(first.under_ball_colour, paving_now),
    );
    let platform_now = look(first.on_platform);
    println!(
        "  the platform under the ball's second place: {:?} then, {:?} now",
        rgb(first.on_platform_colour),
        rgb(platform_now)
    );
    t.check(
        "the shadow lies on the platform when the ball is over it",
        under == first.on_platform && darker(platform_now, first.on_platform_colour),
    );
    t.check("a shadow keeps its colour's balance: it only darkens", {
        let (shaded, open) = (rgb(first.under_ball_colour), rgb(paving_now));
        // Mixed towards black by one amount: each channel keeps its share, within
        // the rounding of 8-bit colour.
        let kept = |s: i32, o: i32| s * 256 / o.max(1);
        (kept(shaded.0, open.0) - kept(shaded.2, open.2)).abs() < 16
    });
    t.check(
        "paving that nothing passes over is the same picture both times",
        look(first.quiet) == first.quiet_colour,
    );
    println!(
        "frame {}: {} triangles, work {} us (3D {} us)",
        stats.frame, stats.triangles, stats.work_micros, stats.draw_3d_micros
    );
    // The picture is kept beside the program, for comparing the console's with the PC's.
    let bytes: alloc::vec::Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:dusk.raw", &bytes);
    println!("framebuffer crc32 = {:#010x}", snap.crc32());
    t.report();
}
