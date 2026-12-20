//! Lantern: a night walk past a ledge and down some stairs, to show three small things
//! that make a 3D picture sit better. Everything is made in code; there are no files.
//!
//! - **A picture as the sky.** A [`SkyPicture`]: a strip of hills, stars and one red
//!   tower, 256x64 texels, drawn at two screen pixels a texel over the [`Sky`]'s
//!   colours. It slides sideways as the camera turns and comes round five times in a
//!   full turn.
//! - **A shadow that follows the ground.** The white ball has a
//!   [`BlobShadow::fitted`]: at the platform's edge its shadow is cut off instead of
//!   hanging over the drop, and on the stairs it lies on two treads in two pieces.
//! - **A point light.** The small yellow ball carries a [`PointLight`]. The crate it is
//!   near gets its warm light on the side that faces it; the crate far away does not.
//!   The level itself is baked (unlit) and takes no light from it.
//!
//! Nothing to steer. The checks look five times, 20 frames apart: twice with the
//! camera turned (for the sky), then with the ball parked, at the ledge and on the
//! stairs. After that the ball walks the stairs, the lantern circles its crate and the
//! camera sways, for as long as you watch. In the PC's window and on the web page the
//! show is the same, and the checks do not look.
#![no_std]
// The script's `match`es are read from the top: each arm is "up to this step".
#![allow(clippy::match_overlapping_arm)]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Ambient, BlobShadow, Camera3d, ClearColor, Collision, Color, Display, FrameStats, Image, Mesh,
    Mesh3d, Meshes, PointLight, Ps2Plugin, SceneId, Scenes, Sky, SkyPicture, Sun, Text, View,
};
use bevy_time::{Time, TimeUpdateStrategy};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::float::{cos, sin};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// The sky's colours: night overhead, a dusk purple at the horizon, dark land below.
const NIGHT: Color = Color(20, 24, 60);
const GLOW: Color = Color(96, 72, 112);
const LAND: Color = Color(14, 14, 22);

/// The sky picture's size in texels, and how many screen pixels a texel covers.
const PICTURE: (u32, u32) = (256, 64);
const SCALE: u32 = 2;
/// How many times the picture comes round in a full turn of the camera.
const REPEATS: u32 = 5;

/// Where the camera stands, and how far down it looks (degrees).
const EYE: Vec3 = Vec3::new(0.0, 3.4, 7.5);
const LOOK_DOWN: f32 = 15.0;

/// The platform with the ledge: its top, and the edge the ball walks up to (+x side).
const PLATFORM_TOP: f32 = 1.6;
const LEDGE: f32 = -1.5;
/// The stairs go down towards the camera (+z): the top tread ends here, and each
/// tread is this deep and this much lower than the one before. The ball walks down
/// their middle.
const TOP_TREAD: f32 = 0.9;
const TOP_TREAD_END: f32 = -2.0;
const STAIRS_MIDDLE: f32 = 2.0;
const TREAD: f32 = 0.9;
const RISER: f32 = 0.3;

/// The ball: its radius, how high its middle hovers over the ground, and its shadow.
const BALL: f32 = 0.45;
const HOVER: f32 = 0.7;
const SHADOW: f32 = 0.9;
/// The shadow has faded away this far below the ball: the floor under the ledge,
/// 2.3 m down, gets none.
const SHADOW_REACH: f32 = 2.0;
/// How far the ball stands from an edge when it is looked at: a little less than half
/// its shadow's radius, so that the shadow reaches well over it.
const FROM_EDGE: f32 = 0.375;

/// The two crates, and where the lantern is when it lights the first.
const CRATE: f32 = 0.8;
const NEAR_CRATE: Vec3 = Vec3::new(2.6, 0.4, 2.0);
const FAR_CRATE: Vec3 = Vec3::new(-3.6, 0.4, 2.2);
const LANTERN_AWAY: Vec3 = Vec3::new(-0.5, 1.0, -5.5);
const LANTERN_BY_CRATE: Vec3 = Vec3::new(1.4, 1.0, 3.1);
const LANTERN_RANGE: f32 = 4.0;

/// The frames the checks look at: the camera turned by 100 pixels' worth, then by a
/// fifth of a turn; straight ahead with the ball parked; the ball at the ledge and the
/// lantern by its crate; the ball on the stairs.
const LOOK_TURNED: u32 = 20;
const LOOK_ROUND: u32 = 40;
const LOOK_PARKED: u32 = 60;
const LOOK_LEDGE: u32 = 80;
const LOOK_STAIRS: u32 = 100;
/// How far the first look is turned, in pixels of sky.
const TURNED: i32 = 100;

#[derive(Component)]
struct Ball;

#[derive(Component)]
struct Lantern;

#[derive(Component)]
struct Eye;

/// What the checks keep from one look to the next.
#[derive(Resource, Default)]
struct Story {
    /// How many frames have been set up: the picture on screen shows this one.
    step: u32,
    /// The level's collision, as the scene it was handed over as.
    level: Option<SceneId>,
    /// Video memory the sky picture took, in kilobytes.
    picture_kb: u32,
    /// The sky at the sample points, with the camera turned and a fifth of a turn round.
    turned: Vec<u32>,
    round: Vec<u32>,
    /// The picture with the ball parked, to compare the later ones with.
    parked: Option<Snapshot>,
    checks: Checks,
}

fn main() {
    println!("lantern");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(LAND))
        .insert_resource(Sky::new(NIGHT, GLOW, LAND))
        // Coloured lights: a point light is one of them.
        .insert_resource(Ambient::new(Color(36, 44, 84), Color(28, 24, 20)))
        // A fixed clock, one PAL frame a frame: the script below counts frames, and
        // anything that reads `Time` sees the same on every platform.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, script)
        .add_systems(First, checks)
        .run();
}

/// One texel of the sky picture (`0xAABBGGRR`, alpha 0x80 solid, 0 clear): hills in
/// sixteen shades from left to right, a red tower in the middle, stars above, and
/// clear sky between them for the [`Sky`]'s own colours to show through. The left and
/// right edges fit together.
fn texel(u: u32, v: u32) -> u32 {
    let solid = |r: u32, g: u32, b: u32| 0x8000_0000 | b << 16 | g << 8 | r;
    // A zigzag between 0 and `height` that repeats every `period` texels.
    let zigzag = |u: u32, period: u32, height: u32| {
        let along = u % period;
        along.min(period - along) * height * 2 / period
    };
    let ridge = 26 + zigzag(u, 128, 12) + zigzag(u + 11, 32, 5);
    if (128..130).contains(&u) && (12..ridge).contains(&v) {
        return solid(255, 60, 40);
    }
    if v >= ridge {
        let (band, deep) = (u / 16, (v >= ridge + 8) as u32);
        return solid(
            30 + band * 5 + deep * 10,
            30 + band * 2 + deep * 8,
            70 + band * 6 + deep * 12,
        );
    }
    if (u * 7919 + v * 104_729 + u * v * 31) % 97 == 0 {
        return solid(230, 230, 255);
    }
    0
}

/// A box from `low` to `high`, shown as it is (baked): its top in `colour`, its sides
/// darker. Its top is added to `floors`, for the level's collision.
fn block(
    commands: &mut Commands,
    meshes: &mut Meshes,
    floors: &mut Vec<[Vec3; 3]>,
    (low, high): (Vec3, Vec3),
    colour: Color,
) {
    let shade = |share: u32| {
        let part = |v: u8| (v as u32 * share / 100) as u8;
        Color(part(colour.0), part(colour.1), part(colour.2))
    };
    // Two triangles a face: +x, −x, top, bottom, +z, −z.
    let faces = [
        shade(70),
        shade(55),
        colour,
        shade(40),
        shade(80),
        shade(50),
    ];
    let colours = faces.iter().flat_map(|face| [*face, *face]).collect();
    let mesh = meshes.add(Mesh::cuboid(high - low).with_face_colors(colours));
    let mut part = Mesh3d::new(mesh, Color(255, 255, 255));
    part.unlit = true;
    commands.spawn((part, Transform::from_translation((low + high) / 2.0)));
    // The top, as two triangles that are anticlockwise seen from above.
    let corner = |x: f32, z: f32| Vec3::new(x, high.y, z);
    floors.push([
        corner(low.x, low.z),
        corner(low.x, high.z),
        corner(high.x, high.z),
    ]);
    floors.push([
        corner(low.x, low.z),
        corner(high.x, high.z),
        corner(high.x, low.z),
    ]);
}

fn setup(
    mut commands: Commands,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut scenes: ResMut<Scenes>,
    mut story: ResMut<Story>,
) {
    // The sky picture. At most 256 colours, so it is stored with a palette.
    let free = display.free_texture_kb();
    let pixels = (0..PICTURE.0 * PICTURE.1)
        .map(|i| texel(i % PICTURE.0, i / PICTURE.0))
        .collect();
    let picture = display.load_image(&Image {
        width: PICTURE.0,
        height: PICTURE.1,
        pixels,
    });
    story.picture_kb = free - display.free_texture_kb();
    commands.insert_resource(SkyPicture {
        scale: SCALE,
        repeats: Some(REPEATS),
        ..SkyPicture::new(picture)
    });

    // The level: a floor, a platform with a ledge, and three stairs down towards +z.
    let mut floors = Vec::new();
    let mut add = |low: Vec3, high: Vec3, colour: Color| {
        block(&mut commands, &mut meshes, &mut floors, (low, high), colour);
    };
    add(
        Vec3::new(-7.0, -0.5, -16.0),
        Vec3::new(7.0, 0.0, 5.0),
        Color(120, 130, 150),
    );
    add(
        Vec3::new(-5.0, 0.0, -3.5),
        Vec3::new(LEDGE, PLATFORM_TOP, -0.5),
        Color(170, 150, 140),
    );
    for stair in 0..3 {
        let from = if stair == 0 {
            -3.5
        } else {
            TOP_TREAD_END + (stair - 1) as f32 * TREAD
        };
        add(
            Vec3::new(STAIRS_MIDDLE - 1.2, 0.0, from),
            Vec3::new(
                STAIRS_MIDDLE + 1.2,
                TOP_TREAD - stair as f32 * RISER,
                TOP_TREAD_END + stair as f32 * TREAD,
            ),
            Color(150, 160, 140),
        );
    }
    // Blob shadows find their ground in the collision of the levels there are.
    story.level = Some(scenes.add_collision(Collision::from_triangles(floors)));

    // What moves is lit while the game runs: moonlight from one sun, and the lantern.
    commands.spawn((
        Sun {
            color: Color(120, 140, 255),
            brightness: 0.5,
        },
        Transform::default().looking_to(Vec3::new(-0.3, -1.0, -0.4), Vec3::Y),
    ));
    let ball = meshes.add(Mesh::sphere(BALL, 8, 12));
    commands.spawn((
        Ball,
        Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
        // Laid over the ground point by point: cut at a ledge, in pieces down a stair.
        BlobShadow {
            darkness: 255,
            reach: SHADOW_REACH,
            ..BlobShadow::new(SHADOW).fitted()
        },
        Transform::default(),
    ));
    let cube = meshes.add(Mesh::cube(CRATE));
    for place in [NEAR_CRATE, FAR_CRATE] {
        commands.spawn((
            Mesh3d::new(cube, Color(200, 200, 200)),
            Transform::from_translation(place),
        ));
    }
    let flame = meshes.add(Mesh::sphere(0.15, 6, 8));
    let mut glow = Mesh3d::new(flame, Color(255, 220, 120));
    glow.unlit = true;
    commands.spawn((
        Lantern,
        glow,
        PointLight {
            brightness: 2.0,
            ..PointLight::new(Color(255, 170, 60), LANTERN_RANGE)
        },
        Transform::default(),
    ));

    commands.spawn((Eye, Camera3d::default(), Transform::default()));
    let half = Vec2::new(
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    commands.spawn((
        Text::new("LANTERN", 2, Color(255, 220, 160)),
        Transform::from_xyz(-half.x + 90.0, -half.y + 40.0, 1.0),
    ));
}

/// How far the camera is turned to the right at a step, in radians.
fn yaw_at(step: u32) -> f32 {
    let pixel = core::f32::consts::TAU / (PICTURE.0 * SCALE * REPEATS) as f32;
    match step {
        0..=LOOK_TURNED => TURNED as f32 * pixel,
        ..=LOOK_ROUND => core::f32::consts::TAU / REPEATS as f32,
        ..=LOOK_STAIRS => 0.0,
        // Afterwards it sways a little from side to side.
        _ => 0.35 * sin((step - LOOK_STAIRS) as f32 * 0.02),
    }
}

/// Where the ball is at a step, on the ground (its middle hovers above this).
fn ball_at(step: u32) -> Vec3 {
    match step {
        // Parked on the open floor.
        0..=LOOK_PARKED => Vec3::new(0.0, 0.0, 2.5),
        // On the platform, just before its ledge.
        ..=LOOK_LEDGE => Vec3::new(LEDGE - FROM_EDGE, PLATFORM_TOP, -2.0),
        // On the top tread, just before the first step down.
        ..=LOOK_STAIRS => Vec3::new(STAIRS_MIDDLE, TOP_TREAD, TOP_TREAD_END - FROM_EDGE),
        // Afterwards: down the stairs and back, for as long as anyone watches.
        _ => {
            let along = 0.5 - 0.5 * cos((step - LOOK_STAIRS) as f32 * 0.025);
            let z = TOP_TREAD_END - FROM_EDGE + along * 3.2;
            let down = bevy_math::ops::floor((z - TOP_TREAD_END) / TREAD + 1.0).clamp(0.0, 3.0);
            Vec3::new(STAIRS_MIDDLE, TOP_TREAD - down * RISER, z)
        }
    }
}

/// Where the lantern is at a step.
fn lantern_at(step: u32) -> Vec3 {
    match step {
        0..=LOOK_PARKED => LANTERN_AWAY,
        ..=LOOK_STAIRS => LANTERN_BY_CRATE,
        // Afterwards it circles its crate.
        _ => {
            let angle = 2.4 + (step - LOOK_STAIRS) as f32 * 0.03;
            NEAR_CRATE + Vec3::new(1.63 * cos(angle), 0.6, 1.63 * sin(angle))
        }
    }
}

/// Moves everything to where the next frame shows it.
// A Bevy system.
#[allow(clippy::type_complexity)]
fn script(
    time: Res<Time>,
    mut story: ResMut<Story>,
    mut eye: Query<&mut Transform, (With<Eye>, Without<Ball>, Without<Lantern>)>,
    mut ball: Query<&mut Transform, (With<Ball>, Without<Lantern>)>,
    mut lantern: Query<&mut Transform, With<Lantern>>,
) {
    // The clock moves 20 ms a frame: this counts frames.
    story.step = (time.elapsed_secs() * 50.0 + 0.5) as u32;
    let step = story.step;
    for mut eye in &mut eye {
        // Turned to the right about the world's up, then tipped down.
        *eye = Transform::from_translation(EYE).with_rotation(
            Quat::from_rotation_y(-yaw_at(step)) * Quat::from_rotation_x(-LOOK_DOWN.to_radians()),
        );
    }
    for mut ball in &mut ball {
        ball.translation = ball_at(step) + Vec3::Y * HOVER;
    }
    for mut lantern in &mut lantern {
        lantern.translation = lantern_at(step);
    }
}

/// The sky's sample points: screen columns and rows, all above the horizon and clear
/// of everything in the level (which is all below the camera's own height).
fn samples() -> impl Iterator<Item = (u32, u32)> {
    [30, 60, 76, 100, 130]
        .into_iter()
        .flat_map(|y| (0..27).map(move |i| (110 + i * 20, y)))
}

fn rgb(pixel: u32) -> (i32, i32, i32) {
    (
        (pixel & 0xFF) as i32,
        (pixel >> 8 & 0xFF) as i32,
        (pixel >> 16 & 0xFF) as i32,
    )
}

fn checks(
    display: Res<Display>,
    stats: Res<FrameStats>,
    view: Res<View>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    mut looked: Local<u32>,
) {
    if !bevy_ps2::self_play() {
        return;
    }
    let step = story.step;
    let looks = [
        LOOK_TURNED,
        LOOK_ROUND,
        LOOK_PARKED,
        LOOK_LEDGE,
        LOOK_STAIRS,
    ];
    if !looks.contains(&step) || *looked == step {
        return;
    }
    *looked = step;
    let screen = &display.screen;
    let snap = Snapshot::take(screen);
    let look = |at: (u32, u32)| snap.pixel(at.0, at.1) & 0xFF_FFFF;
    // Where a point of the world is on screen, in pixels from the top left.
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    let on_screen = |point: Vec3| {
        let at = view.world_to_screen(point).unwrap_or(Vec2::ZERO);
        ((half_w + at.x) as u32, (half_h - at.y) as u32)
    };
    let darker = |now: u32, before: u32| {
        let (now, before) = (rgb(now), rgb(before));
        now.0 < before.0 - 12 && now.1 < before.1 - 12 && now.2 < before.2 - 12
    };

    // --- The sky, with the camera turned: only noted, to compare with the straight look.
    if step == LOOK_TURNED {
        story.turned = samples()
            .map(|(x, y)| look((x - TURNED as u32, y)))
            .collect();
        return;
    }
    if step == LOOK_ROUND {
        story.round = samples().map(look).collect();
        return;
    }

    let mut t = core::mem::take(&mut story.checks);
    if step == LOOK_PARKED {
        println!(
            "frame {}: {} triangles, work {} us (3D {} us), vu1 {}",
            stats.frame,
            stats.triangles,
            stats.work_micros,
            stats.draw_3d_micros,
            display.uses_vu1()
        );
        println!("  {:?}", stats.profile);
        t.check("the level is drawn", stats.triangles > 100);

        // --- A picture as the sky.
        println!(
            "  the sky picture ({}x{}, 8-bit) took {} KB of video memory",
            PICTURE.0, PICTURE.1, story.picture_kb
        );
        t.check(
            "a 256x64 picture with a palette takes 17 KB of video memory",
            story.picture_kb == 17,
        );
        // The row of the screen the horizon is on, and so the strip's top; looking
        // straight along −z the middle of the picture is in the middle of the screen.
        let down = LOOK_DOWN.to_radians();
        let horizon = (half_h - sin(down) / cos(down) * 1.732_050_8 * half_h + 0.5) as i32;
        let (wide, high) = ((PICTURE.0 * SCALE) as i32, (PICTURE.1 * SCALE) as i32);
        let (left, top) = (half_w as i32 - wide / 2, horizon - high);
        println!("  the horizon is on row {horizon}: the strip's top is row {top}");
        let texel_at = |(x, y): (u32, u32)| {
            let u = (x as i32 - left).rem_euclid(wide) / SCALE as i32;
            let v = (y as i32 - top) / SCALE as i32;
            texel(u as u32, v as u32)
        };
        let solid: Vec<(u32, u32)> = samples().filter(|at| texel_at(*at) != 0).collect();
        let clear: Vec<(u32, u32)> = samples().filter(|at| texel_at(*at) == 0).collect();
        println!(
            "  {} sample points on the picture, {} on clear sky",
            solid.len(),
            clear.len()
        );
        t.check(
            "the samples cover hills and clear sky",
            solid.len() > 40 && clear.len() > 20,
        );
        t.check(
            "every solid texel is on screen exactly, two pixels to a texel",
            solid.iter().all(|&(x, y)| {
                let colour = texel_at((x, y)) & 0xFF_FFFF;
                // The other pixel of the same texel, across and down.
                let beside = (left + ((x as i32 - left) ^ 1)) as u32;
                let under = (top + ((y as i32 - top) ^ 1)) as u32;
                look((x, y)) == colour && look((beside, under)) == colour
            }),
        );
        let tower = (half_w as u32 + 1, (top + 20 * SCALE as i32) as u32);
        println!("  the tower in the middle: {:?}", rgb(look(tower)));
        t.check(
            "the middle of the picture is in the middle of the screen",
            look(tower) == texel(128, 20) & 0xFF_FFFF && rgb(look(tower)).0 == 255,
        );
        // Clear texels show the sky's own colours: one colour along a row (to within
        // a step, as the bands are two triangles each), brighter towards the horizon.
        let rows_agree = clear.iter().all(|&(x, y)| {
            let first = clear.iter().find(|at| at.1 == y).unwrap();
            let (a, b) = (rgb(look((x, y))), rgb(look(*first)));
            (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1 && (a.2 - b.2).abs() <= 1
        });
        let (above, low) = (rgb(look((600, 4))), rgb(look(*clear.last().unwrap())));
        println!("  the sky above the strip {above:?}, through it lower down {low:?}");
        t.check(
            "between the stars the sky's own colours show through",
            rows_agree && low.0 > above.0 + 10 && above.2 > above.0 + 20,
        );
        t.check(
            "above the strip there is only the sky",
            top > 4 && above.2 > above.0 + 20,
        );
        // Turned 100 pixels' worth to the right, the picture was 100 pixels further left.
        let now: Vec<u32> = samples().map(look).collect();
        // (The picture's own texels exactly; the sky's colours between them to within
        // a step, as above.)
        let same_sky = |a: &[u32], b: &[u32]| {
            samples().zip(a.iter().zip(b)).all(|(at, (a, b))| {
                let (c, d) = (rgb(*a), rgb(*b));
                let close = (c.0 - d.0).abs() <= 1 && (c.1 - d.1).abs() <= 1 && c.2 == d.2;
                a == b || (texel_at(at) == 0 && close)
            })
        };
        t.check(
            "turning the camera slides the picture by whole pixels",
            story.turned.len() == now.len() && same_sky(&story.turned, &now),
        );
        let moved = samples()
            .filter(|&(x, y)| texel_at((x, y)) != texel_at((x - TURNED as u32, y)))
            .count();
        t.check("and that is a different part of the picture", moved > 40);
        t.check(
            "a fifth of a turn on, the picture has come round",
            story.round == now,
        );
        story.parked = Some(snap);
        story.checks = t;
        return;
    }

    let Some(parked) = &story.parked else {
        t.finish();
    };
    let before = |at: (u32, u32)| parked.pixel(at.0, at.1) & 0xFF_FFFF;
    let ball = ball_at(step);
    let ground = story
        .level
        .and_then(|level| scenes.collision(level))
        .and_then(|level| level.ground(ball + Vec3::Y * HOVER, 0.0));
    // A point of the ground a little to the side from under the ball, along the edge
    // it stands at: well inside its shadow, and not hidden by the ball.
    let under = on_screen(
        ball + match step {
            LOOK_LEDGE => Vec3::new(0.0, 0.02, FROM_EDGE),
            _ => Vec3::new(-FROM_EDGE, 0.02, 0.0),
        },
    );

    if step == LOOK_LEDGE {
        // --- The shadow at the ledge.
        t.check(
            "the ball is over the platform",
            ground == Some(PLATFORM_TOP),
        );
        println!(
            "  the platform under the ball: {:?} before, {:?} now",
            rgb(before(under)),
            rgb(look(under))
        );
        t.check(
            "its shadow lies on the platform",
            darker(look(under), before(under)),
        );
        // Past the edge a flat shadow would hang in the air, in front of the
        // platform's side. (0.15 m past the edge.)
        let past = FROM_EDGE + 0.15;
        let air = on_screen(ball + Vec3::new(past, 0.02, FROM_EDGE));
        let below = on_screen(Vec3::new(ball.x + past, 0.02, ball.z + FROM_EDGE));
        println!(
            "  past the ledge: {:?} before, {:?} now; the floor below: {:?} before, {:?} now",
            rgb(before(air)),
            rgb(look(air)),
            rgb(before(below)),
            rgb(look(below))
        );
        t.check(
            "nothing of it hangs in the air past the ledge",
            look(air) == before(air),
        );
        t.check(
            "and the floor far below gets none",
            look(below) == before(below),
        );

        // --- The lantern by its crate.
        // The middle of each crate's side towards the camera.
        let face = |place: Vec3| on_screen(place + Vec3::Z * (CRATE / 2.0));
        let (near, far) = (face(NEAR_CRATE), face(FAR_CRATE));
        let (dim, lit) = (rgb(before(near)), rgb(look(near)));
        println!("  the crate by the lantern: {dim:?} before, {lit:?} with it");
        t.check(
            "the lantern brightens the crate near it",
            lit.0 > dim.0 + 60,
        );
        t.check(
            "with its own warm colour",
            lit.0 - dim.0 > lit.1 - dim.1 + 15 && lit.1 - dim.1 > lit.2 - dim.2 + 15,
        );
        println!(
            "  the crate far away: {:?} before, {:?} now",
            rgb(before(far)),
            rgb(look(far))
        );
        t.check(
            "the crate out of its range is as it was",
            look(far) == before(far),
        );
        // The top of the lit crate faces up, the lantern is only a little above it.
        let top = on_screen(NEAR_CRATE + Vec3::Y * (CRATE / 2.0));
        let (dim_top, lit_top) = (rgb(before(top)), rgb(look(top)));
        t.check(
            "a side that faces the lantern less gets less of it",
            lit_top.0 > dim_top.0 && lit_top.0 - dim_top.0 < lit.0 - dim.0,
        );
        let floor = on_screen(Vec3::new(1.9, 0.0, 3.0));
        t.check(
            "the baked floor beside the lantern takes no light from it",
            look(floor) == before(floor),
        );
        story.checks = t;
        return;
    }

    // --- The shadow on the stairs.
    t.check("the ball is on the top tread", ground == Some(TOP_TREAD));
    println!(
        "  the top tread under the ball: {:?} before, {:?} now",
        rgb(before(under)),
        rgb(look(under))
    );
    t.check(
        "its shadow lies on the top tread",
        darker(look(under), before(under)),
    );
    // The next tread down, 0.15 m past the step.
    let lower = on_screen(ball + Vec3::new(0.0, 0.02 - RISER, FROM_EDGE + 0.15));
    println!(
        "  the next tread down: {:?} before, {:?} now",
        rgb(before(lower)),
        rgb(look(lower))
    );
    t.check(
        "and on the next tread down, as a piece of its own",
        darker(look(lower), before(lower)),
    );
    // The tread after that is out of the shadow's reach sideways.
    let beyond = on_screen(ball + Vec3::new(0.0, 0.02 - 2.0 * RISER, 1.5));
    t.check(
        "the tread beyond its rim is as it was",
        look(beyond) == before(beyond),
    );
    let ledge = on_screen(ball_at(LOOK_LEDGE) + Vec3::new(0.0, 0.02, FROM_EDGE));
    t.check(
        "the platform is as it was now that the ball has left it",
        look(ledge) == before(ledge),
    );
    println!(
        "frame {}: {} triangles, work {} us (3D {} us)",
        stats.frame, stats.triangles, stats.work_micros, stats.draw_3d_micros
    );
    println!("  {:?}", stats.profile);
    // The picture is kept beside the program, for comparing the console's with the PC's.
    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:lantern.raw", &bytes);
    // (On a PC and the web this is the picture of the software model of the graphics
    // chip; a console prints the checksum of its own.)
    println!(
        "framebuffer crc32 = {:#010x} (the software model's, on a PC and the web)",
        snap.crc32()
    );
    t.report();
}
