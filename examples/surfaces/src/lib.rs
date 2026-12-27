//! Surfaces: the four custom properties of Blender that change how an object is drawn.
//! A small yard made by `make-assets.py` as Blender would export it; nothing in this
//! code says which object glows, flows or stays out of the fog. The file does:
//!
//! - **`Blend` = `add`** on `Glow`, a pane in front of a brown wall: it is added to the
//!   wall (brighter). The pane has two materials, so it is two drawn parts, and both
//!   get [`Blend::Add`];
//! - **`Blend` = `subtract`** on `Shade`: it is taken away from the wall (darker).
//!   `Plain` is the same pane without the property: it covers the wall;
//! - **`ScrollU` = 0.25** on `Water`: its texture slides across, a quarter of its width
//!   a second ([`UvScroll`] with speed (0.25, 0));
//! - **`ScrollV` = −0.5** on `Fall`: its texture slides down, half its height a second
//!   (speed (0, −0.5): below zero is downwards on an upright picture);
//! - **`NoFog` = 1** on `Beacon`, a far post: the game's [`Fog`] leaves it alone
//!   ([`NoFog`]). `Twin`, the same post beside it, fades into the fog.
//!
//! Files: `make-assets.py` writes `assets/levels/LVL_Surfaces.glb` (the values to play
//! with are at its top); `src/lib.rs` is this game. On screen each object has a label
//! made from the components it got, so a change in the file shows there too.
//!
//! Nothing to steer. The level is shown without fog for a moment; frame [`FOG_ON`]
//! inserts the [`Fog`]. The checks read the components the loader gave each object,
//! then pixels: the panes against the blend formula, the two posts before and in the
//! fog, and, every fourth frame, which texel of the water's texture is under one pixel
//! (every texel says where it is: red is its column, green its row). In the PC's window
//! and on the web page the show is the same, and the checks do not look.
//!
//! Adding, taking away, fog and moving textures have NOT been run on a console yet:
//! the pictures and the numbers here are the software model's (see `docs/effects.md`).
#![no_std]
extern crate alloc;
use alloc::{format, string::String};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Blend, Camera3d, ClearColor, Color, Display, Fog, FrameStats, Mesh3d, Meshes, NoFog, Ps2Plugin,
    Scenes, Text, UvScroll,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// The fog, which is also what the screen is cleared to: far things melt into it.
const MIST: Color = Color(168, 178, 190);
/// Where the fog begins and where nothing else is left, in metres from the camera. The
/// panes and the water are nearer than the start; the posts stand between the two.
const START: f32 = 10.0;
const END: f32 = 30.0;
/// The camera: at head height, looking straight along −z.
const EYE: Vec3 = Vec3::new(0.0, 2.0, 0.0);
const FOV: f32 = 60.0;

/// What `make-assets.py` sets (its names in capitals at its top). The checks compare
/// what the loader made with these: change one there, and the check with its name fails
/// until it is changed here too.
const SCROLL_U_OF_WATER: f32 = 0.25;
const SCROLL_V_OF_FALL: f32 = -0.5;
/// The shapes in the file: half the width of a pane, the water (across, along), the
/// fall (across, up), a post (half its depth, half its height), and the texture's side.
const PANE_HALF: f32 = 0.45;
const WATER_HALF: Vec2 = Vec2::new(1.0, 1.5);
const FALL_HALF: Vec2 = Vec2::new(1.0, 1.5);
const POST_HALF: Vec2 = Vec2::new(0.4, 2.0);
const TEXELS: u32 = 16;
/// The texel the checks watch on the water and on the fall: its column and row.
const WATCHED: (u32, u32) = (5, 9);

/// The steps of the checks (one step is one frame).
const LOOK_CLEAR: u32 = 10;
/// The frame the fog is switched on.
pub const FOG_ON: u32 = 11;
const LOOK_FOGGED: u32 = 20;
/// From here to `DONE` the moving textures are watched, every `EVERY`th frame.
const WATCH_FROM: u32 = 24;
const EVERY: u32 = 4;
const DONE: u32 = 120;

/// The level, and where its objects are (read from the file, not written here).
#[derive(Resource)]
struct Yard {
    wall: Vec3,
    glow: Vec3,
    shade: Vec3,
    plain: Vec3,
    water: Vec3,
    fall: Vec3,
    beacon: Vec3,
    twin: Vec3,
}

/// What the checks keep between frames.
#[derive(Resource, Default)]
struct Story {
    /// Updates so far, and the one the picture on screen was drawn from.
    step: u32,
    shown: Option<u32>,
    checks: Checks,
    /// The posts without fog: the beacon and its twin.
    clear: Option<(u32, u32)>,
    /// Seconds that passed from `WATCH_FROM` to `DONE`.
    seconds: f32,
    /// For the water and the fall: the offset the frame before, how far it has gone
    /// since `WATCH_FROM` (turns, either way), how many looks were compared with the
    /// texel expected, how many were right, and which texels were seen (a bit each).
    last: [Vec2; 2],
    turned: [Vec2; 2],
    looks: [u32; 2],
    right: [u32; 2],
    seen: [u32; 2],
}

fn main() {
    println!("surfaces");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(MIST))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (script, labels))
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The level: its objects arrive with the components their properties ask for.
    let level = scenes
        .load_level("Surfaces", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
    let place = |name: &str| {
        scenes
            .marker(level, name)
            .unwrap_or_else(|| panic!("the yard has no object called {name}"))
            .translation
    };
    commands.insert_resource(Yard {
        wall: place("Wall"),
        glow: place("Glow"),
        shade: place("Shade"),
        plain: place("Plain"),
        water: place("Water"),
        fall: place("Fall"),
        beacon: place("Beacon"),
        twin: place("Twin"),
    });
    commands.spawn((
        Camera3d {
            fov_degrees: FOV,
            near: 0.5,
            far: 100.0,
        },
        Transform::from_translation(EYE),
    ));
    let half_h = display.screen.height as f32 / 2.0;
    commands.spawn((
        Text::new("SURFACES", 2, Color(255, 255, 255)),
        Transform::from_xyz(-230.0, half_h - 40.0, 1.0),
    ));
}

/// Switches the fog on after the first look, and counts the seconds the moving textures
/// are watched for.
fn script(mut commands: Commands, time: Res<Time>, mut story: ResMut<Story>) {
    let step = story.step;
    if step == FOG_ON {
        commands.insert_resource(Fog::new(MIST, START, END));
    }
    if step > WATCH_FROM && step <= DONE {
        story.seconds += time.delta_secs();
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

/// What the loader put on the object called `name`: its entity, its mesh, and the three
/// components this example is about.
type Surface<'a> = (
    Entity,
    &'a Name,
    &'a Mesh3d,
    Option<&'a Blend>,
    Option<&'a UvScroll>,
    Has<NoFog>,
);

fn named(
    objects: &Query<Surface>,
    name: &str,
) -> (Entity, Mesh3d, Option<Blend>, Option<UvScroll>, bool) {
    let Some((entity, _, mesh, blend, scroll, no_fog)) =
        objects.iter().find(|object| object.1.as_str() == name)
    else {
        panic!("no object called {name} was spawned");
    };
    (entity, *mesh, blend.copied(), scroll.copied(), no_fog)
}

/// Once, when the level's objects are there: a label at each, made from the components
/// it got. Change a property in `make-assets.py` and the label changes with it.
fn labels(
    mut commands: Commands,
    mut done: Local<bool>,
    display: Res<Display>,
    yard: Res<Yard>,
    objects: Query<Surface>,
) {
    if *done || objects.is_empty() {
        return;
    }
    *done = true;
    let (half_w, half_h) = (
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    let mut label = |text: String, at: Vec3| {
        let (x, y) = on_screen(&display, at);
        commands.spawn((
            Text::new(text, 1, Color(255, 255, 255)),
            Transform::from_xyz(x as f32 - half_w, half_h - y as f32, 1.0),
        ));
    };
    for (name, at) in [
        ("Glow", yard.glow),
        ("Shade", yard.shade),
        ("Plain", yard.plain),
    ] {
        let text = match named(&objects, name).2 {
            Some(Blend::Add) => "ADD",
            Some(Blend::Subtract) => "SUBTRACT",
            Some(Blend::Over) => "OVER",
            None => "PLAIN",
        };
        label(String::from(text), at - Vec3::Y * 1.0);
    }
    for (name, at) in [
        (
            "Water",
            yard.water + Vec3::new(-0.45, 0.0, WATER_HALF.y + 0.15),
        ),
        ("Fall", yard.fall + Vec3::Y * (FALL_HALF.y + 0.25)),
    ] {
        let text = match named(&objects, name).3 {
            Some(scroll) => format!("SCROLL U {} V {}", scroll.speed.x, scroll.speed.y),
            None => String::from("NO SCROLL"),
        };
        label(text, at);
    }
    for (name, at) in [
        ("Beacon", yard.beacon + Vec3::Y * 4.6),
        ("Twin", yard.twin - Vec3::Y * 0.6),
    ] {
        let text = if named(&objects, name).4 {
            "NOFOG"
        } else {
            "FOGGED"
        };
        label(String::from(text), at);
    }
}

type Rgb = (i32, i32, i32);

fn rgb(color: Color) -> Rgb {
    (color.0 as i32, color.1 as i32, color.2 as i32)
}

/// What the graphics chip's blend formula gives for one pixel: `source` with `alpha`
/// (128 is 1.0) mixed with `under`, as in `examples/mixes`. Per channel, the product
/// shifted down by 7 bits and the result kept within 0..=255:
///
/// ```text
/// Add:        source * alpha / 128 + under
/// Subtract:  -source * alpha / 128 + under
/// ```
fn mixed(blend: Blend, source: Rgb, alpha: i32, under: Rgb) -> Rgb {
    let channel = |s: i32, d: i32| {
        let product = match blend {
            Blend::Over => s - d,
            Blend::Add => s,
            Blend::Subtract => -s,
        } * alpha;
        ((product >> 7) + d).clamp(0, 255)
    };
    (
        channel(source.0, under.0),
        channel(source.1, under.1),
        channel(source.2, under.2),
    )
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

/// The texel a pixel at the middle of texel `watched` shows when the texture is moved
/// by `offset`: the offset is added to the texture coordinates, so the pixel shows a
/// texel further on. `None` where the pixel is too near the edge between two texels to
/// say which (the checks skip those looks).
fn texel_under(watched: (u32, u32), offset: Vec2) -> Option<(u32, u32)> {
    let side = TEXELS as f32;
    let at = (Vec2::new(watched.0 as f32 + 0.5, watched.1 as f32 + 0.5) / side + offset) * side;
    let clear = |t: f32| (0.25..0.75).contains(&(t - (t as u32) as f32));
    (clear(at.x) && clear(at.y)).then_some((at.x as u32 % TEXELS, at.y as u32 % TEXELS))
}

/// The shorter way from one offset to the next, in turns: offsets start over at 1.
fn step_between(from: f32, to: f32) -> f32 {
    let step = to - from;
    if step > 0.5 {
        step - 1.0
    } else if step < -0.5 {
        step + 1.0
    } else {
        step
    }
}

fn checks(
    display: Res<Display>,
    stats: Res<FrameStats>,
    yard: Option<Res<Yard>>,
    mut story: ResMut<Story>,
    objects: Query<Surface>,
    parts: Query<(&ChildOf, &Mesh3d, Option<&Blend>), Without<Name>>,
    counts: (Query<&Blend>, Query<&UvScroll>, Query<&NoFog>),
) {
    if !bevy_ps2::self_play() {
        return;
    }
    // The picture on screen was drawn from this step.
    let (Some(shown), Some(yard)) = (story.shown, yard) else {
        return;
    };
    if shown > DONE {
        return;
    }
    let (_, water_mesh, _, water, _) = named(&objects, "Water");
    let (_, _, _, fall, _) = named(&objects, "Fall");
    // How far the two textures have gone since the watching began.
    let offsets = [water, fall].map(|scroll| scroll.map_or(Vec2::ZERO, |scroll| scroll.offset));
    for (i, offset) in offsets.into_iter().enumerate() {
        if shown > WATCH_FROM {
            let last = story.last[i];
            story.turned[i] += Vec2::new(
                step_between(last.x, offset.x),
                step_between(last.y, offset.y),
            );
        }
        story.last[i] = offset;
    }
    let watching = shown >= WATCH_FROM && (shown - WATCH_FROM).is_multiple_of(EVERY);
    if shown != LOOK_CLEAR && shown != LOOK_FOGGED && !watching {
        return;
    }
    let snap = Snapshot::take(&display.screen);
    let look = |at: Vec3| {
        let (x, y) = on_screen(&display, at);
        snap.pixel(x, y) & 0xFF_FFFF
    };
    let split = |pixel: u32| {
        (
            (pixel & 0xFF) as i32,
            (pixel >> 8 & 0xFF) as i32,
            (pixel >> 16 & 0xFF) as i32,
        )
    };
    let own = |color: Color| color.pixel() & 0xFF_FFFF;
    // The middle of each post's front.
    let front = Vec3::new(0.0, POST_HALF.y, POST_HALF.x);
    let (beacon, twin) = (look(yard.beacon + front), look(yard.twin + front));

    if shown == LOOK_CLEAR {
        let mut t = core::mem::take(&mut story.checks);
        println!(
            "frame {}: {} triangles, work {} us (3D {} us), vu1 {}",
            stats.frame,
            stats.triangles,
            stats.work_micros,
            stats.draw_3d_micros,
            display.uses_vu1()
        );
        // --- What the loader made of the properties.
        let (glow_entity, glow_left, glow_blend, ..) = named(&objects, "Glow");
        let mut glow_parts = parts.iter().filter(|part| part.0.parent() == glow_entity);
        let glow_right = glow_parts.next();
        t.check(
            "Blend = add: both drawn parts of Glow (one a material) carry Blend::Add",
            glow_blend == Some(Blend::Add)
                && glow_right.is_some_and(|part| part.2 == Some(&Blend::Add))
                && glow_parts.next().is_none(),
        );
        let (_, shade, shade_blend, ..) = named(&objects, "Shade");
        let (_, plain, plain_blend, ..) = named(&objects, "Plain");
        t.check(
            "Blend = subtract: Shade carries Blend::Subtract",
            shade_blend == Some(Blend::Subtract),
        );
        t.check(
            "ScrollU = 0.25: Water carries a UvScroll with that speed across and none down",
            water.is_some_and(|scroll| scroll.speed == Vec2::new(SCROLL_U_OF_WATER, 0.0)),
        );
        t.check(
            "ScrollV = -0.5: Fall carries a UvScroll with that speed down and none across",
            fall.is_some_and(|scroll| scroll.speed == Vec2::new(0.0, SCROLL_V_OF_FALL)),
        );
        t.check(
            "NoFog = 1: Beacon carries NoFog",
            named(&objects, "Beacon").4,
        );
        t.check(
            "objects without the properties got none of the components",
            plain_blend.is_none()
                && !named(&objects, "Twin").4
                && named(&objects, "Wall").3.is_none()
                && counts.0.iter().len() == 3
                && counts.1.iter().len() == 2
                && counts.2.iter().len() == 1,
        );
        t.check(
            "the water's texture came with the level and repeats",
            water_mesh.texture.is_some() && water_mesh.repeat && water_mesh.unlit,
        );
        // --- The panes, without fog: exactly what the blend formula gives.
        let (_, wall, ..) = named(&objects, "Wall");
        let under = rgb(wall.color);
        let side = Vec3::X * (PANE_HALF / 2.0);
        let mut same = |what: &str, at: Vec3, want: Rgb| {
            let got = split(look(at));
            if got != want {
                println!("    {what}: {got:?}, expected {want:?}");
            }
            t.check(what, got == want);
        };
        same(
            "the wall is its own colour above the panes",
            yard.wall + Vec3::Y * 1.3,
            under,
        );
        let left = mixed(Blend::Add, rgb(glow_left.color), 128, under);
        let right = glow_right.map_or(under, |part| {
            mixed(Blend::Add, rgb(part.1.color), 128, under)
        });
        same(
            "the left half of Glow is the wall plus its colour",
            yard.glow - side,
            left,
        );
        same(
            "the right half of Glow is the wall plus its other colour",
            yard.glow + side,
            right,
        );
        let shaded = mixed(Blend::Subtract, rgb(shade.color), 128, under);
        same("Shade is the wall minus its colour", yard.shade, shaded);
        same(
            "Plain, with no Blend, covers the wall with its own colour",
            yard.plain,
            rgb(plain.color),
        );
        let sum = |c: Rgb| c.0 + c.1 + c.2;
        t.check(
            "so the added pane is brighter than the wall and the subtracted one darker",
            sum(left) > sum(under) && sum(right) > sum(under) && sum(shaded) < sum(under),
        );
        // --- The posts before the fog.
        let (_, post, ..) = named(&objects, "Beacon");
        t.check(
            "without fog Beacon and Twin both show the post's own colour",
            beacon == own(post.color) && twin == beacon,
        );
        story.clear = Some((beacon, twin));
        story.checks = t;
        return;
    }

    if shown == LOOK_FOGGED {
        let mut t = core::mem::take(&mut story.checks);
        let Some(clear) = story.clear else {
            panic!("the look without fog comes first");
        };
        println!("posts without fog {:06x} {:06x}", clear.0, clear.1);
        println!("posts in the fog  {beacon:06x} {twin:06x}");
        // What the documentation of the graphics chip says a pixel is under fog: `f`
        // parts in 256 of its own colour, the rest the fog's (as in `examples/mist`).
        let mist = own(MIST);
        let fog = ps2_gs::vu1::Fog {
            color: [MIST.0, MIST.1, MIST.2],
            start: START,
            end: END,
        };
        let f = fog.at(-(yard.twin.z + POST_HALF.x) - EYE.z) as u32;
        let faded = (0..3)
            .map(|i| {
                let (own, fog) = (clear.1 >> (8 * i) & 0xFF, mist >> (8 * i) & 0xFF);
                ((own * f + fog * (256 - f)) >> 8) << (8 * i)
            })
            .sum::<u32>();
        t.check(
            "in the fog Twin has faded: its own colour and the fog's, mixed by its distance",
            f > 0 && f < 255 && within(twin, faded, 3) && apart(twin, clear.1) > 100,
        );
        t.check(
            "Beacon, with NoFog, has exactly the colour it had without fog",
            beacon == clear.0,
        );
        story.checks = t;
        return;
    }

    // --- The moving textures: which texel does the pixel at the watched texel show?
    let texel = |pixel: u32| ((pixel & 0xFF) / 16, (pixel >> 8 & 0xFF) / 16);
    let part = |n: u32| (n as f32 + 0.5) / TEXELS as f32 * 2.0 - 1.0;
    let (across, along) = (part(WATCHED.0), part(WATCHED.1));
    let spots = [
        // The water lies flat: the top of its picture is its far edge.
        yard.water + Vec3::new(across * WATER_HALF.x, 0.0, along * WATER_HALF.y),
        // The fall stands: the top of its picture is its top.
        yard.fall + Vec3::new(across * FALL_HALF.x, -along * FALL_HALF.y, 0.0),
    ];
    for i in 0..2 {
        let Some(expected) = texel_under(WATCHED, offsets[i]) else {
            continue;
        };
        let seen = texel(look(spots[i]));
        story.looks[i] += 1;
        if seen == expected {
            story.right[i] += 1;
        } else {
            println!(
                "step {shown}, {}: the pixel shows texel {seen:?}, expected {expected:?}",
                ["water", "fall"][i]
            );
        }
        // The water moves along its columns, the fall along its rows.
        story.seen[i] |= 1 << [seen.0, seen.1][i];
    }
    if shown == DONE {
        let mut t = core::mem::take(&mut story.checks);
        let (seconds, turned) = (story.seconds, story.turned);
        println!(
            "in {seconds} s the water's texture went {:?} turns and the fall's {:?}",
            turned[0], turned[1]
        );
        let near = |got: f32, want: f32| (got - want).abs() <= want.abs() * 0.02 + 0.001;
        t.check(
            "the water's texture went across by ScrollU times the seconds, and not down",
            near(turned[0].x, SCROLL_U_OF_WATER * seconds) && turned[0].y == 0.0,
        );
        t.check(
            "the fall's texture went down by ScrollV times the seconds, and not across",
            near(turned[1].y, SCROLL_V_OF_FALL * seconds) && turned[1].x == 0.0,
        );
        println!(
            "looks {:?}, right {:?}, texels seen {:#06x} {:#06x}",
            story.looks, story.right, story.seen[0], story.seen[1]
        );
        t.check(
            "on screen the water shows the texel its offset says, column after column",
            story.looks[0] >= 8
                && story.right[0] == story.looks[0]
                && story.seen[0].count_ones() >= 4,
        );
        t.check(
            "on screen the fall shows the texel its offset says, row after row",
            story.looks[1] >= 8
                && story.right[1] == story.looks[1]
                && story.seen[1].count_ones() >= 4,
        );
        t.check(
            "a hundred frames into the fog Beacon still has its colour, and Twin has not",
            story.clear == Some((beacon, beacon)) && apart(twin, beacon) > 100,
        );
        t.report();
    }
}
