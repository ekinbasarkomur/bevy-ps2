//! Mist: fog by distance, and a texture that moves.
//!
//! A row of posts runs away from the camera into mist. The [`Fog`] resource fades every
//! mesh into one colour with distance; that colour is also the [`Sky`]'s horizon, so the
//! far end of the ground melts into the sky. A yellow beacon carries [`NoFog`] and stays
//! as bright as it is. Beside the path lies a pond: its texture slides across it by a
//! [`UvScroll`].
//!
//! Everything is made in code: the ground is a strip of short pieces, because fog is
//! worked out at the corners of triangles and a long triangle would be fogged wrongly in
//! between.
//!
//! Nothing to steer. The checks first look at the scene without fog, then with it, and
//! then move the pond's texture by hand, a sixteenth of a turn at a time, and read the
//! texel under one pixel. In the PC's window and on the web page the show is the same,
//! and the checks do not look.
//!
//! Fog and moving textures have passed on a console. The fog's arithmetic on a PC is
//! taken from the open documentation of the graphics chip, so the picture's checksum there
//! (0xcc39bd58) is not the console's (0xf58a2089).
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Ambient, BlobShadow, Camera3d, ClearColor, Color, Display, Fog, FrameStats, Mesh, Mesh3d,
    Meshes, NoFog, Ps2Plugin, Sky, Text, UvScroll,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// The mist, which is also the sky's horizon: that is what makes the two join.
const MIST: Color = Color(168, 178, 190);
const OVERHEAD: Color = Color(70, 100, 150);
/// Where the mist begins and where nothing else is left, in metres from the camera.
const START: f32 = 8.0;
const END: f32 = 30.0;
/// The camera: at head height, looking straight along −z.
const EYE: Vec3 = Vec3::new(0.0, 2.0, 0.0);
const FOV: f32 = 60.0;
/// How far away each post stands; the last is beyond the mist's end.
const POSTS: [f32; 8] = [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 28.0, 34.0];
/// A post: half a metre wide, three high, 0.4 deep, to the right of the path.
const POST: Vec3 = Vec3::new(0.5, 3.0, 0.4);
const POST_X: f32 = 2.0;
const POST_COLOUR: Color = Color(200, 70, 50);
/// The beacon, left of the path: the same shape, not fogged.
const BEACON: Vec3 = Vec3::new(-2.0, 1.5, -24.0);
const BEACON_COLOUR: Color = Color(255, 220, 40);
const GROUND_COLOUR: Color = Color(70, 110, 60);
/// The pond: from `POND` (its far left corner) `POND_SIZE` metres across and towards
/// the camera, just above the ground. Its texture has 16 texels each way.
const POND: Vec3 = Vec3::new(-3.5, 0.05, -7.0);
const POND_SIZE: f32 = 3.0;
const TEXELS: u32 = 16;
/// The texel the checks watch: its column and row.
const WATCHED: (u32, u32) = (5, 9);

/// The steps of the checks (one step is one frame).
const LOOK_CLEAR: u32 = 10;
const FOG_ON: u32 = 11;
const LOOK_FOGGED: u32 = 20;
/// Until here the pond's texture moves by its speed; then it is placed by hand.
const BY_HAND: u32 = 40;
const ACROSS_STEPS: u32 = 21;
const DOWN_FROM: u32 = BY_HAND + ACROSS_STEPS;
const DOWN_STEPS: u32 = 5;
const BACKWARDS: u32 = DOWN_FROM + DOWN_STEPS;
const DONE: u32 = BACKWARDS + 1;

#[derive(Component)]
struct Pond;

/// What the checks keep between frames.
#[derive(Resource, Default)]
struct Story {
    /// Updates so far, and the one the picture on screen was drawn from.
    step: u32,
    shown: Option<u32>,
    checks: Checks,
    clear: Option<Clear>,
    /// The pond's offset the frame before; how often it started over; how often it moved.
    last_offset: f32,
    wraps: u32,
    moved: u32,
    in_range: bool,
    /// Whether every step by hand showed the texel it should.
    across: bool,
    down: bool,
}

/// Pixels of the look without fog.
struct Clear {
    posts: [u32; 8],
    beacon: u32,
    sky: u32,
    near_ground: u32,
    shadow: u32,
    beside_shadow: u32,
}

fn main() {
    println!("mist");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(MIST))
        .insert_resource(Sky::new(OVERHEAD, MIST, MIST))
        // Coloured lighting for the posts; the ground, the pond and the beacon are baked.
        .insert_resource(Ambient::new(Color(235, 235, 245), Color(120, 120, 110)))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, script)
        .add_systems(bevy_app::First, checks)
        .run();
}

fn setup(mut commands: Commands, mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    commands.spawn((
        Camera3d {
            fov_degrees: FOV,
            near: 0.5,
            far: 100.0,
        },
        Transform::from_translation(EYE),
    ));

    // The ground: 20 pieces of 4 metres, from just in front of the camera to 81 metres.
    let (mut positions, mut triangles) = (Vec::new(), Vec::new());
    for row in 0..=20u16 {
        let z = -1.0 - 4.0 * row as f32;
        positions.extend([Vec3::new(-12.0, 0.0, z), Vec3::new(12.0, 0.0, z)]);
        if row > 0 {
            let at = row * 2;
            triangles.extend([[at - 2, at - 1, at], [at - 1, at + 1, at]]);
        }
    }
    let ground = meshes.add(Mesh::new(positions, triangles));
    let mut ground = Mesh3d::new(ground, GROUND_COLOUR);
    ground.unlit = true;
    commands.spawn((ground, Transform::default()));

    // The posts, lit; the last one has a shadow, which the mist must hide with it.
    let post = meshes.add(Mesh::cuboid(POST));
    for (i, distance) in POSTS.into_iter().enumerate() {
        let mut entity = commands.spawn((
            Mesh3d::new(post, POST_COLOUR),
            Transform::from_xyz(POST_X, POST.y / 2.0, -distance),
        ));
        if i == POSTS.len() - 1 {
            entity.insert(BlobShadow {
                ground: Some(0.0),
                reach: 100.0,
                ..BlobShadow::new(1.2)
            });
        }
    }

    // The beacon: baked, and the fog leaves it alone.
    let mut beacon = Mesh3d::new(post, BEACON_COLOUR);
    beacon.unlit = true;
    commands.spawn((beacon, NoFog, Transform::from_translation(BEACON)));

    // The pond: a square with a texture whose every texel says where it is (red: its
    // column, green: its row), so that the checks can read which one a pixel shows.
    let pixels: Vec<u32> = (0..TEXELS * TEXELS)
        .map(|i| {
            let (column, row) = (i % TEXELS, i / TEXELS);
            0x8040_0000 | (row * 16 + 8) << 8 | (column * 16 + 8)
        })
        .collect();
    let water = display.load_texture(TEXELS, TEXELS, &pixels);
    let far_left = POND;
    let pond = Mesh::new(
        alloc::vec![
            far_left,
            far_left + Vec3::X * POND_SIZE,
            far_left + Vec3::Z * POND_SIZE,
            far_left + Vec3::new(POND_SIZE, 0.0, POND_SIZE),
        ],
        alloc::vec![[0, 2, 1], [1, 2, 3]],
    )
    .with_uvs(alloc::vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
    ]);
    let mut pond = Mesh3d::new(meshes.add(pond), Color(255, 255, 255)).textured(water);
    pond.unlit = true;
    // Three turns of the texture a second across: fast, so that the checks see it start
    // over a few times.
    commands.spawn((
        Pond,
        pond,
        UvScroll::new(Vec2::new(3.0, 0.0)),
        Transform::default(),
    ));

    let half_h = display.screen.height as f32 / 2.0;
    commands.spawn((
        Text::new("MIST", 2, Color(255, 255, 255)),
        Transform::from_xyz(-250.0, half_h - 40.0, 1.0),
    ));
}

/// The pond's offset at a step of the part that is placed by hand, if it is one.
fn by_hand(step: u32) -> Option<Vec2> {
    match step {
        s if s < BY_HAND => None,
        // Across, a sixteenth of a turn at a time: past one whole turn and on.
        s if s < DOWN_FROM => Some(Vec2::new((s - BY_HAND) as f32 / 16.0, 0.0)),
        // Down, a quarter turn at a time, up to exactly one turn.
        s if s < BACKWARDS => Some(Vec2::new(0.0, (s - DOWN_FROM) as f32 / 4.0)),
        // A quarter turn the other way.
        BACKWARDS => Some(Vec2::new(-0.25, 0.0)),
        _ => None,
    }
}

/// Switches the fog on after the first look, and moves the pond's texture by hand later.
fn script(
    mut commands: Commands,
    mut story: ResMut<Story>,
    mut ponds: Query<&mut UvScroll, With<Pond>>,
) {
    let step = story.step;
    if step == FOG_ON {
        commands.insert_resource(Fog::new(MIST, START, END));
    }
    if let Ok(mut scroll) = ponds.single_mut() {
        if let Some(offset) = by_hand(step) {
            *scroll = UvScroll {
                speed: Vec2::ZERO,
                offset,
            };
        } else if step == DONE {
            // From here on the water just flows, slowly, for whoever is watching.
            *scroll = UvScroll::new(Vec2::new(0.15, 0.05));
        }
    }
    story.shown = Some(step);
    story.step += 1;
}

/// Where a point of the world is on screen: the camera looks straight along −z.
fn on_screen(display: &Display, point: Vec3) -> (u32, u32) {
    let half = FOV.to_radians() / 2.0;
    let zoom = ps2_rt::float::cos(half) / ps2_rt::float::sin(half);
    let (half_w, half_h) = (
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    let p = point - EYE;
    let (x, y) = (p.x * zoom / (4.0 / 3.0) / -p.z, p.y * zoom / -p.z);
    ((half_w + x * half_w) as u32, (half_h - y * half_h) as u32)
}

/// How far apart two colours are: the sum over red, green and blue.
fn apart(a: u32, b: u32) -> u32 {
    (0..3)
        .map(|i| (a >> (8 * i) & 0xFF).abs_diff(b >> (8 * i) & 0xFF))
        .sum()
}

/// Whether two colours differ by no more than `by` in each of red, green and blue.
fn within(a: u32, b: u32, by: u32) -> bool {
    (0..3).all(|i| (a >> (8 * i) & 0xFF).abs_diff(b >> (8 * i) & 0xFF) <= by)
}

fn checks(
    display: Res<Display>,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    ponds: Query<&UvScroll, With<Pond>>,
) {
    if !bevy_ps2::self_play() {
        return;
    }
    // The picture on screen was drawn from this step.
    let Some(shown) = story.shown else {
        return;
    };
    if shown > DONE {
        return;
    }
    let Ok(scroll) = ponds.single() else {
        return;
    };
    // While the texture moves by its speed: it must stay within one turn, keep moving,
    // and start over when it gets there.
    if shown == 0 {
        (story.in_range, story.across, story.down) = (true, true, true);
    }
    if shown < BY_HAND {
        let offset = scroll.offset.x;
        story.in_range &= (0.0..1.0).contains(&offset) && scroll.offset.y == 0.0;
        if offset < story.last_offset {
            story.wraps += 1;
        }
        if offset != story.last_offset {
            story.moved += 1;
        }
        story.last_offset = offset;
    }
    let looks = shown == LOOK_CLEAR || shown == LOOK_FOGGED || shown >= BY_HAND;
    if !looks {
        return;
    }
    let screen = &display.screen;
    let snap = Snapshot::take(screen);
    let look = |at: (u32, u32)| snap.pixel(at.0, at.1) & 0xFF_FFFF;
    let mist = MIST.pixel() & 0xFF_FFFF;
    let (half_w, half_h) = (screen.width / 2, screen.height / 2);

    // The middle of each post's front, the beacon's front, a piece of sky, the ground
    // right in front of the camera (cut by the CPU) and far away, and the ground beside
    // the last post: in its shadow, and outside it.
    let front = POST.z / 2.0;
    let posts = POSTS.map(|distance| {
        look(on_screen(
            &display,
            Vec3::new(POST_X, POST.y / 2.0, -distance + front),
        ))
    });
    let beacon = look(on_screen(&display, BEACON + Vec3::Z * front));
    let sky = look((half_w, 40));
    let near_ground = look((half_w - 150, screen.height - 10));
    let far_ground = look(on_screen(&display, Vec3::new(-8.0, 0.0, -60.0)));
    let last = POSTS[POSTS.len() - 1];
    let shadow = look(on_screen(&display, Vec3::new(POST_X - 0.7, 0.0, -last)));
    let beside_shadow = look(on_screen(&display, Vec3::new(POST_X - 2.5, 0.0, -last)));

    if shown == LOOK_CLEAR {
        story.clear = Some(Clear {
            posts,
            beacon,
            sky,
            near_ground,
            shadow,
            beside_shadow,
        });
        return;
    }

    if shown == LOOK_FOGGED {
        let mut t = core::mem::take(&mut story.checks);
        let Some(clear) = story.clear.take() else {
            panic!("the look without fog comes first");
        };
        println!(
            "frame {}: {} triangles, work {} us (3D {} us), vu1 {}",
            stats.frame,
            stats.triangles,
            stats.work_micros,
            stats.draw_3d_micros,
            display.uses_vu1()
        );
        println!("posts without fog {:06x?}", clear.posts);
        println!("posts in the fog  {posts:06x?}");
        t.check(
            "without fog every post has the same colour, and it is not the mist's",
            clear.posts.iter().all(|post| *post == clear.posts[0])
                && apart(clear.posts[0], mist) > 100,
        );
        // (Not exactly the same: with fog switched on, "no fog" is 255 parts in 256.)
        t.check(
            "posts nearer than the fog's start look as they do without it",
            within(posts[0], clear.posts[0], 1) && within(posts[1], clear.posts[1], 1),
        );
        t.check(
            "each post further into the fog is nearer the fog's colour",
            (1..POSTS.len() - 1).all(|i| apart(posts[i + 1], mist) < apart(posts[i], mist)),
        );
        // What the documentation of the graphics chip says a pixel is under fog: `f`
        // parts in 256 of its own colour, the rest the fog's.
        let fog = ps2_gs::vu1::Fog {
            color: [MIST.0, MIST.1, MIST.2],
            start: START,
            end: END,
        };
        let mixed = |colour: u32, f: u32| {
            (0..3)
                .map(|i| {
                    let (own, fog) = (colour >> (8 * i) & 0xFF, mist >> (8 * i) & 0xFF);
                    ((own * f + fog * (256 - f)) >> 8) << (8 * i)
                })
                .sum::<u32>()
        };
        t.check(
            "a post in the fog is its own colour and the fog's, mixed by its distance",
            (2..POSTS.len() - 1).all(|i| {
                let f = fog.at(POSTS[i] - front) as u32;
                f > 0 && f < 255 && within(posts[i], mixed(clear.posts[i], f), 3)
            }),
        );
        t.check(
            "a post beyond the fog's end is the fog's colour and nothing else",
            posts[POSTS.len() - 1] == mist,
        );
        t.check(
            "the ground beyond the fog's end is the fog's colour too",
            far_ground == mist,
        );
        t.check(
            "and so is the sky at the horizon: the two join",
            within(look((half_w - 150, half_h - 2)), mist, 4),
        );
        t.check(
            "the ground at the camera's feet, cut on the CPU, is as it was",
            within(near_ground, clear.near_ground, 1),
        );
        t.check(
            "a mesh with NoFog keeps its colour at any distance",
            beacon == clear.beacon && beacon == BEACON_COLOUR.pixel() & 0xFF_FFFF,
        );
        t.check(
            "the sky is not fogged",
            sky == clear.sky && apart(sky, mist) > 60,
        );
        t.check(
            "a shadow beyond the fog's end has gone with the ground it lay on",
            apart(clear.shadow, clear.beside_shadow) > 40 && shadow == mist,
        );
        t.check(
            "a texture moved by its speed stays within one turn",
            story.in_range,
        );
        story.checks = t;
        return;
    }

    // The pond's texture, placed by hand: which texel does the watched pixel show?
    // (The pond lies nearer than the fog's start, and is fogged like everything else:
    // its colours can be one less than the texture's, which the reading allows for.)
    let texel = |column: u32, row: u32| {
        let spot = POND
            + Vec3::new(
                (column as f32 + 0.5) / TEXELS as f32 * POND_SIZE,
                0.0,
                (row as f32 + 0.5) / TEXELS as f32 * POND_SIZE,
            );
        let pixel = look(on_screen(&display, spot));
        ((pixel & 0xFF) / 16, (pixel >> 8 & 0xFF) / 16)
    };
    let seen = texel(WATCHED.0, WATCHED.1);
    if shown < DOWN_FROM {
        // `k` sixteenths across: the texel `k` columns on, starting over after 16.
        let k = shown - BY_HAND;
        let right = seen == ((WATCHED.0 + k) % TEXELS, WATCHED.1);
        if !right {
            println!("across, step {k}: the pixel shows texel {seen:?}");
        }
        story.across &= right;
    } else if shown < BACKWARDS {
        let k = shown - DOWN_FROM;
        let right = seen == (WATCHED.0, (WATCHED.1 + 4 * k) % TEXELS);
        if !right {
            println!("down, step {k}: the pixel shows texel {seen:?}");
        }
        story.down &= right;
    } else if shown == BACKWARDS {
        let mut t = core::mem::take(&mut story.checks);
        t.check(
            "moved by its speed, the texture started over at least twice and kept moving",
            story.wraps >= 2 && story.moved >= 30,
        );
        t.check(
            "a sixteenth of a turn across moves the picture one texel, past a whole turn too",
            story.across,
        );
        t.check(
            "a quarter turn down moves it four rows, and a whole turn is no move at all",
            story.down,
        );
        t.check(
            "an offset written as a quarter turn backwards is kept as three quarters",
            scroll.offset == Vec2::new(0.75, 0.0) && seen == ((WATCHED.0 + 12) % TEXELS, WATCHED.1),
        );
        // A second texel, to be sure the whole picture moved and not one pixel.
        t.check(
            "the rest of the pond moved with it",
            texel(12, 3) == ((12 + 12) % TEXELS, 3),
        );
        println!(
            "frame {}: {} triangles, work {} us (3D {} us)",
            stats.frame, stats.triangles, stats.work_micros, stats.draw_3d_micros
        );
        // The picture is kept beside the program, for comparing a console's with this
        // one. The checksum is the software model's: fog has not been measured on a
        // console, so the console's may differ until it has.
        let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        let _ = ps2_rt::fs::write("host:mist.raw", &bytes);
        println!(
            "framebuffer crc32 = {:#010x} (the software model's: not measured on a console)",
            snap.crc32()
        );
        t.report();
    }
}
