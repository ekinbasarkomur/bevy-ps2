//! More for models: billboards, level of detail, many copies of a mesh, two animations
//! mixed, animation events and a thing that follows a bone. See `docs/models.md`.
//!
//! ```text
//! art/      Extras.blend: the source
//! assets/   characters/CH_Lumen.glb   the fish of `examples/puppet`, with two events
//!                                     written on its armature as custom properties:
//!                                     `Event.Swim.Beat` and `Event.Roll.Over`
//!           props/PROP_Rock.glb       three objects: `Rock` (320 triangles), `Rock_LOD1`
//!                                     (80, `LodDistance` 12) and `Rock_LOD2` (20, 24)
//!           props/PROP_Crate.glb      the crate of `examples/gallery`
//! src/      this file
//! ```
//!
//! What is on screen:
//!
//! - a field of 120 crates that is one entity ([`Instances`]);
//! - [`Billboard`]s: three upright "trees" (plain magenta cards, so that a check can
//!   find them), a card that faces the camera fully, one inside a box (never seen:
//!   billboards are hidden by what is in front), a soft see-through one, and one that
//!   shows a [`SpriteAnimation`];
//! - a rock that slides away from the camera and back, changing to its coarser meshes
//!   at 12 and 24 metres ([`Lod`], set up from the objects' names by
//!   [`lods_from_names`]);
//! - the fish: "Idle", then "Idle" and "Swim" half and half ([`AnimationBlend::hold`]),
//!   then "Swim", then a cross-fade into "Roll"; its tail's "Beat" and the other events
//!   are counted ([`AnimationEvents`]); a small box rides on its fin
//!   ([`BoneAttachment`]).
//!
//! The first nine seconds are a script, with the automatic checks at its end. In the PC's
//! window and on the web page the same script plays without the checks and the
//! measurement, and nothing is held still at its end; F1 (or "Play by itself" on the
//! page) starts it again as the tests run it. Before
//! reporting, the example measures what 500 copies of the crate cost as 500 entities, as
//! one `Instances` and as one mesh ([`Mesh::repeated`]), and prints all three. Nothing here reads the controller.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    AnimationBlend, AnimationEvent, AnimationEvents, AnimationPlayer, Billboard, BoneAttachment,
    Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, FrameStats, Instances, Lod, Mesh,
    Mesh3d, Meshes, Ps2Plugin, SceneId, Scenes, Skin, SpriteAnimation, SpriteSheet, TextureId,
    View, lods_from_names,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(96, 140, 190);
const GROUND: Color = Color(52, 84, 48);
const BOX: Color = Color(40, 40, 120);
const TREE: Color = Color(255, 0, 255);
const SPARK: Color = Color(0, 255, 255);
const HIDDEN: Color = Color(255, 255, 0);
const FRAME_A: Color = Color(255, 0, 0);
const FRAME_B: Color = Color(0, 0, 255);

/// How much of a card's height is its colour: the 14 texels inside the clear rim of
/// the 16 (see [`card`]).
const CARD_INSIDE: f32 = 14.0 / 16.0;
/// How many rows a card's colour may be off the height it should have, on screen: its
/// two ends are rounded to whole rows (up to one row between them), and so are the
/// edges of its rim inside (up to one more).
const ROWS_OFF: f32 = 2.0;

/// The camera goes round the middle of the scene for this long, from one side to the
/// other; then it stands still.
const ROUND_SECONDS: f32 = 3.0;
/// When the rock sets off, how long it takes there and back, and how far it goes.
const ROCK_START: f32 = 3.0;
const ROCK_SECONDS: f32 = 4.0;
const ROCK_REACH: f32 = 26.0;
/// The fish's script: seconds at which it mixes "Swim" in by half, plays it alone, and
/// fades into "Roll"; and the length of that fade.
const HALF_AT: f32 = 2.0;
const SWIM_AT: f32 = 4.0;
const ROLL_AT: f32 = 6.0;
const FADE_SECONDS: f32 = 0.5;
/// When the checks are made, and how the measurement after them is timed, in frames.
const CHECK_AT: f32 = 8.5;
const SETTLE_FRAMES: u32 = 10;
const MEASURED_FRAMES: u32 = 50;
/// Copies in the measurement.
const COPIES: usize = 500;

/// The script's clock and what it has done so far.
#[derive(Resource, Default)]
struct Script {
    seconds: f32,
    /// How many of the fish's steps have been taken.
    step: u8,
    /// Where the rock starts, and the direction it slides in.
    rock_from: Vec3,
    rock_along: Vec3,
}

/// What the example loaded.
#[derive(Resource)]
struct Loaded {
    fish: SceneId,
    crate_mesh: Mesh3d,
}

#[derive(Component)]
struct Puppet;
/// The root the rock was spawned under.
#[derive(Component)]
struct Slider;
/// The box on the fish's fin.
#[derive(Component)]
struct Rider;
/// A billboard a check looks for, with the colour it must show.
#[derive(Component)]
struct Card(Color);
/// The billboard inside the box.
#[derive(Component)]
struct Inside;
#[derive(Component)]
struct Soft;
#[derive(Component)]
struct Flicker;
/// A copy made for the measurement.
#[derive(Component)]
struct CrateCopy;

/// What the checks note while the script runs.
#[derive(Default)]
struct Seen {
    /// Times the billboards were looked at, and how often every card was found whole.
    looks: u32,
    cards_whole: u32,
    inside_hidden: u32,
    soft_mixed: u32,
    /// The upright cards' height on screen against the facing card's, per look.
    lean: Vec<f32>,
    /// What it should be by the camera's slope, per look, and the least and most
    /// that rounding to whole rows may make the measured one.
    expected: Vec<(f32, f32, f32)>,
    most_billboards: u32,
    flicker: [bool; 2],
    /// The rock: every frame's distance and level, and the triangles drawn at each level.
    rock: Vec<(f32, usize)>,
    triangles_at: [u32; 3],
    /// The fish: the widest its mesh got in each part of the script.
    width: [f32; 3],
    /// Events heard, by name: "Sway", "Beat" before the fade, "Over".
    sway: u32,
    beat: u32,
    over: u32,
    in_step: bool,
    fading: bool,
    /// The box on the fin: the furthest it was from where the fin puts it, and the
    /// lowest and highest it got.
    rider_off: f32,
    rider_range: (f32, f32),
    instances: u32,
    /// The measurement: frames counted, and sums of the frame's work, the part before
    /// drawing after the game's systems, listing, queueing for the vector unit, and the
    /// meshes that went there and that did not.
    frames: u32,
    sums: [u32; 6],
    measured: [[u32; 6]; 2],
    phase: u8,
    /// The checks made so far, kept while the measurement runs.
    checks: Option<Checks>,
}

fn main() {
    println!("extras");
    App::new()
        // The frame clock: the camera's way round is the same frame by frame on every
        // machine, so the billboards are looked at from the same places each run. (With
        // the machine's clock a slow machine skips ahead and looks from elsewhere.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Script>()
        .add_systems(Startup, setup)
        // Every scene spawned gets its `Lod`s from the names of its objects.
        .add_systems(Update, (direct, lods_from_names))
        .add_systems(First, checks)
        .run();
}

/// A picture of one colour with a clear rim one texel wide.
fn card(display: &mut Display, color: Color) -> TextureId {
    let mut pixels = [0u32; 16 * 16];
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (i % 16, i / 16);
        if (1..15).contains(&x) && (1..15).contains(&y) {
            *pixel = color.pixel() & 0xFF_FFFF | 0x80 << 24;
        }
    }
    display.load_texture(16, 16, &pixels)
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut script: ResMut<Script>,
) {
    commands.spawn((Camera3d::default(), eye_at(0.0)));
    let unlit = |mesh, color| Mesh3d {
        unlit: true,
        ..Mesh3d::new(mesh, color)
    };
    let ground = meshes.add(Mesh::cuboid(Vec3::new(80.0, 0.2, 80.0)));
    commands.spawn((unlit(ground, GROUND), Transform::from_xyz(0.0, -0.1, 0.0)));

    // Many copies: the crate's mesh as its scene would draw it, at 120 places.
    let crates = scenes
        .load_prop("Crate", &mut display, &mut meshes)
        .unwrap();
    let crate_mesh = scenes.mesh_named(crates, "Crate").unwrap();
    let mut field = Instances::new(crate_mesh, 120);
    for n in 0..120 {
        let (column, row) = ((n % 12) as f32, (n / 12) as f32);
        field.push(
            Transform::from_xyz(column * 2.0 - 11.0, 0.5, -row * 2.0).with_scale(Vec3::splat(0.5)),
        );
    }
    commands.spawn((field, Transform::from_xyz(0.0, 0.0, -6.0)));

    // Billboards. Three upright ones, standing on the ground like trees.
    let tree = card(&mut display, TREE);
    for x in [-3.0, 0.0, 3.0] {
        commands.spawn((
            Billboard::new(tree, Vec2::new(1.5, 2.5)).standing(),
            Card(TREE),
            Transform::from_xyz(x, 0.0, 2.0),
        ));
    }
    // One that faces the camera fully.
    commands.spawn((
        Billboard::new(card(&mut display, SPARK), Vec2::splat(1.5)),
        Card(SPARK),
        Transform::from_xyz(5.5, 3.5, 0.0),
    ));
    // One in the middle of a box: whatever side it is seen from, the box is in front.
    let cube = meshes.add(Mesh::cube(2.5));
    commands.spawn((unlit(cube, BOX), Transform::from_xyz(-6.5, 1.25, -1.0)));
    commands.spawn((
        Billboard::new(card(&mut display, HIDDEN), Vec2::splat(1.0)),
        Inside,
        Transform::from_xyz(-6.5, 1.25, -1.0),
    ));
    // A soft one, half see-through.
    let white = display.load_texture(8, 8, &[0x80FF_FFFF; 64]);
    let mut soft = Billboard::new(white, Vec2::splat(1.2)).soft();
    soft.opacity = 128;
    commands.spawn((soft, Soft, Transform::from_xyz(-2.5, 0.8, 5.0)));
    // One showing an animation of two frames: red, then blue.
    let mut frames = [0x8000_0000 | FRAME_A.pixel() & 0xFF_FFFF; 16 * 8];
    for (i, pixel) in frames.iter_mut().enumerate() {
        if i % 16 >= 8 {
            *pixel = 0x8000_0000 | FRAME_B.pixel() & 0xFF_FFFF;
        }
    }
    let sheet = SpriteSheet::grid(display.load_texture(16, 8, &frames), 8, 8, 2, 1);
    commands.spawn((
        Billboard::new(sheet.texture, Vec2::splat(1.0)),
        SpriteAnimation::new(sheet, 0, 1, 0.4),
        Flicker,
        Transform::from_xyz(2.0, 0.8, 5.0),
    ));

    // Level of detail: the rock's three objects become one entity with a `Lod`.
    let eye = eye_at(ROUND_SECONDS).translation;
    script.rock_from = Vec3::new(9.0, 0.7, 5.0);
    script.rock_along = ((script.rock_from - eye) * Vec3::new(1.0, 0.0, 1.0)).normalize();
    let place = Transform::from_translation(script.rock_from);
    let rock = scenes
        .spawn_prop("Rock", place, &mut commands, &mut display, &mut meshes)
        .unwrap();
    commands.entity(rock).insert(Slider);

    // The fish, with a second animation to mix in and its events sent.
    let fish = scenes
        .load("characters/CH_Lumen.scn", &mut display, &mut meshes)
        .unwrap();
    // An event declared in code, beside the ones that came from Blender.
    let idle = scenes.animation(fish, "Idle").unwrap();
    scenes.add_animation_event(fish, idle, 1.0, "Sway");
    let puppet = commands
        .spawn((
            Puppet,
            AnimationBlend::new(),
            AnimationEvents::default(),
            Transform::from_xyz(0.0, 4.5, -2.0),
        ))
        .id();
    scenes.spawn_under(fish, puppet, &mut commands);
    // A box that rides on the fin: a little way along the bone.
    let small = meshes.add(Mesh::cube(0.25));
    commands.spawn((
        unlit(small, Color(255, 140, 0)),
        BoneAttachment::new(puppet, "Fin"),
        Rider,
        Transform::from_xyz(0.0, 0.3, 0.0),
    ));
    commands.insert_resource(Loaded { fish, crate_mesh });
}

/// Where the camera is `seconds` into the script: on its way round the scene, 14 m
/// from the middle and 9 m up, from one side (−1 radian) to the other (+1).
fn eye_at(seconds: f32) -> Transform {
    let angle = (seconds / ROUND_SECONDS).clamp(0.0, 1.0) * 2.0 - 1.0;
    let (sin, cos) = (ps2_rt::float::sin(angle), ps2_rt::float::cos(angle));
    Transform::from_xyz(14.0 * sin, 9.0, 14.0 * cos).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y)
}

/// The script: moves the camera and the rock, and tells the fish what to play.
#[allow(clippy::too_many_arguments)]
fn direct(
    time: Res<Time>,
    scenes: Res<Scenes>,
    loaded: Res<Loaded>,
    mut script: ResMut<Script>,
    mut cameras: Query<&mut Transform, (With<Camera3d>, Without<Slider>)>,
    mut sliders: Query<&mut Transform, With<Slider>>,
    mut puppets: Query<(&mut AnimationPlayer, &mut AnimationBlend), With<Puppet>>,
    mut flickers: Query<&mut SpriteAnimation, With<Flicker>>,
) {
    script.seconds += time.delta_secs();
    let now = script.seconds;
    if now <= ROUND_SECONDS + 0.1
        && let Ok(mut eye) = cameras.single_mut()
    {
        *eye = eye_at(now);
    }
    // The rock: out to its farthest and back, at an even pace.
    if let Ok(mut rock) = sliders.single_mut() {
        let part = ((now - ROCK_START) / ROCK_SECONDS).clamp(0.0, 1.0);
        let out = 1.0 - (part * 2.0 - 1.0).abs();
        rock.translation = script.rock_from + script.rock_along * (ROCK_REACH * out);
    }
    let Ok((mut player, mut blend)) = puppets.single_mut() else {
        return;
    };
    let number = |name: &str| scenes.animation(loaded.fish, name).unwrap_or(0);
    // Once the checks are due, everything that moves is held at a fixed moment, so
    // that the last picture is the same on every run (a PC's frames are not all
    // exactly as long as each other).
    if now >= CHECK_AT && bevy_ps2::self_play() {
        if player.speed != 0.0 {
            (player.speed, player.time) = (0.0, 0.5);
        }
        if let Ok(mut flicker) = flickers.single_mut()
            && !flicker.paused
        {
            flicker.restart();
            flicker.paused = true;
        }
        return;
    }
    let due = [0.0, HALF_AT, SWIM_AT, ROLL_AT];
    while let Some(at) = due.get(script.step as usize)
        && now >= *at
    {
        match script.step {
            0 => {
                player.play(number("Idle"));
            }
            // Half "Idle", half "Swim", the two kept in step.
            1 => {
                blend.in_step = true;
                blend.hold(number("Swim"), 0.5);
            }
            2 => {
                blend.clear();
                blend.in_step = false;
                player.play(number("Swim"));
            }
            _ => {
                blend.cross_fade(number("Roll"), FADE_SECONDS);
            }
        }
        script.step += 1;
    }
}

/// A point of the world as a pixel of the picture, if it is on the screen.
fn pixel_at(view: &View, snap: &Snapshot, point: Vec3) -> Option<u32> {
    let at = view.world_to_screen(point)?;
    let half = view.half_size();
    let (x, y) = (half.x + at.x, half.y - at.y);
    (x >= 0.0 && y >= 0.0 && x < half.x * 2.0 && y < half.y * 2.0)
        .then(|| snap.pixel(x as u32, y as u32) & 0xFF_FFFF)
}

/// Notes what the frame before showed; makes the checks at the end of the script, then
/// the measurement, then reports.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn checks(
    mut commands: Commands,
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    mut meshes: ResMut<Meshes>,
    view: Res<View>,
    (script, loaded): (Option<Res<Script>>, Option<Res<Loaded>>),
    (cards, inside, soft, flicker): (
        Query<(&Billboard, &Card, &GlobalTransform)>,
        Query<&GlobalTransform, With<Inside>>,
        Query<&GlobalTransform, With<Soft>>,
        Query<&GlobalTransform, With<Flicker>>,
    ),
    (rocks, drawn_names): (
        Query<(&Lod, &Mesh3d, &GlobalTransform)>,
        Query<&Name, With<Mesh3d>>,
    ),
    (puppets, skins, riders, places): (
        Query<(&AnimationPlayer, &AnimationBlend), With<Puppet>>,
        Query<&Skin>,
        Query<
            (
                &Transform,
                &GlobalTransform,
                &BoneAttachment,
                Option<&ChildOf>,
            ),
            With<Rider>,
        >,
        Query<&GlobalTransform>,
    ),
    (copies, fields): (Query<Entity, With<CrateCopy>>, Query<&Instances>),
    mut events: MessageReader<AnimationEvent>,
    mut seen: Local<Seen>,
) {
    let (Some(script), Some(loaded)) = (script, loaded) else {
        return;
    };
    let now = script.seconds;
    if stats.frame < 2 || seen.phase == 9 || !bevy_ps2::self_play() {
        return;
    }
    let seen = &mut *seen;

    // ------------------------------------------------ the measurement, after the checks
    if seen.phase >= 1 {
        seen.instances = seen.instances.max(stats.instances);
        seen.frames += 1;
        if seen.frames > SETTLE_FRAMES {
            let p = stats.profile;
            let frame = [
                stats.work_micros,
                p.late_micros,
                p.collect_micros,
                p.vu1_queue_micros,
                p.vu1_meshes,
                p.culled_meshes + p.cpu_meshes,
            ];
            for (sum, value) in seen.sums.iter_mut().zip(frame) {
                *sum += value;
            }
        }
        if seen.frames < SETTLE_FRAMES + MEASURED_FRAMES {
            return;
        }
        let means = seen.sums.map(|sum| sum / MEASURED_FRAMES);
        (seen.frames, seen.sums) = (0, [0; 6]);
        if seen.phase < 3 {
            seen.measured[seen.phase as usize - 1] = means;
            for copy in &copies {
                commands.entity(copy).despawn();
            }
            if seen.phase == 1 {
                // The same copies again, as one entity.
                let mut field = Instances::new(loaded.crate_mesh, COPIES);
                for n in 0..COPIES {
                    field.push(copy_place(n));
                }
                commands.spawn((field, CrateCopy));
            } else {
                // And once more as one mesh: every copy's triangles, laid out once.
                let places: Vec<Transform> = (0..COPIES).map(copy_place).collect();
                let all = meshes
                    .get(loaded.crate_mesh.mesh)
                    .unwrap()
                    .repeated(&places);
                let part = Mesh3d {
                    mesh: meshes.add(all),
                    ..loaded.crate_mesh
                };
                commands.spawn((part, CrateCopy));
            }
            seen.phase += 1;
            return;
        }
        let line = |what: &str, m: [u32; 6]| {
            println!(
                "{COPIES} crates as {what}: work {} us a frame (after the game's systems {}, \
                 listing {}, queueing {}); {} meshes to the vector unit, {} cut or out of view",
                m[0], m[1], m[2], m[3], m[4], m[5]
            );
        };
        line("entities", seen.measured[0]);
        line("one Instances", seen.measured[1]);
        line("one mesh", means);
        let mut t = seen.checks.take().unwrap_or_default();
        t.check(
            "500 copies were drawn from one entity, and as one mesh",
            seen.instances == 120 + COPIES as u32
                && fields.iter().count() == 1
                && stats.triangles > COPIES as u32 * 12,
        );
        println!(
            "framebuffer crc32 = {:#010x}",
            Snapshot::take(&display.screen).crc32()
        );
        t.report();
        seen.phase = 9;
        return;
    }

    // ------------------------------------------------ what the frame before showed
    let snap_due = (now >= 0.5 && seen.looks == 0)
        || (now >= 1.5 && seen.looks == 1)
        || (now >= 2.5 && seen.looks == 2);
    // The animated billboard is looked at every few frames, the others three times on
    // the camera's way round.
    if snap_due || (now < ROUND_SECONDS && stats.frame % 4 == 0) {
        let snap = Snapshot::take(&display.screen);
        if let Ok(at) = flicker.single() {
            match pixel_at(&view, &snap, at.translation()) {
                Some(pixel) if pixel == FRAME_A.pixel() & 0xFF_FFFF => seen.flicker[0] = true,
                Some(pixel) if pixel == FRAME_B.pixel() & 0xFF_FFFF => seen.flicker[1] = true,
                _ => {}
            }
        }
        if snap_due {
            seen.looks += 1;
            let eye = view.eye();
            let (right, up) = (eye.rotation * Vec3::X, eye.rotation * Vec3::Y);
            // Every card shows its colour at its middle and most of the way to each
            // of its four edges: it is turned to the camera, wherever that is.
            let mut whole = true;
            // Per metre of height, the upright card's and the facing card's: measured,
            // expected, and how far rounding may move the measured one.
            let mut heights = ([0.0; 3], [0.0; 3]);
            for (billboard, card, at) in &cards {
                let size = billboard.size;
                let (across, along) = if billboard.upright {
                    (Vec3::new(right.x, 0.0, right.z).normalize(), Vec3::Y)
                } else {
                    (right, up)
                };
                let middle = at.translation() + along * (billboard.offset.y * size.y);
                for (x, y) in [
                    (0.0, 0.0),
                    (-0.38, 0.0),
                    (0.38, 0.0),
                    (0.0, -0.38),
                    (0.0, 0.38),
                ] {
                    let point = middle + across * (x * size.x) + along * (y * size.y);
                    whole &= pixel_at(&view, &snap, point) == Some(card.0.pixel() & 0xFF_FFFF);
                }
                // How tall it is on screen for each metre of its height: the column of
                // its colour through its middle.
                if let Some(at) = view.world_to_screen(middle) {
                    let half = view.half_size();
                    let x = (half.x + at.x) as u32;
                    let rows = (0..display.screen.height)
                        .filter(|&y| snap.pixel(x, y) & 0xFF_FFFF == card.0.pixel() & 0xFF_FFFF)
                        .count() as f32;
                    let depth = (middle - eye.translation).dot(eye.rotation * Vec3::NEG_Z);
                    // What the engine draws: a sprite as tall as a card facing the camera
                    // at the middle's distance (the column through the middle, from one
                    // end to the other along the camera's up: both ends at that
                    // distance), times how much the card's own up leans away from the
                    // camera's. Of that, the colour is the inside of the rim.
                    let half_height = up * (size.y / 2.0);
                    let facing = match (
                        view.world_to_screen(middle + half_height),
                        view.world_to_screen(middle - half_height),
                    ) {
                        (Some(top), Some(bottom)) => top.y - bottom.y,
                        _ => 0.0,
                    };
                    let expected = facing * along.dot(up).abs() * CARD_INSIDE;
                    let per_metre = |rows: f32| rows * depth / size.y;
                    let height = [per_metre(rows), per_metre(expected), per_metre(ROWS_OFF)];
                    if billboard.upright {
                        heights.0 = height;
                    } else {
                        heights.1 = height;
                    }
                }
            }
            seen.cards_whole += whole as u32;
            let ((upright, facing), (u, f)) = (heights, (heights.0[2], heights.1[2]));
            seen.lean.push(upright[0] / facing[0]);
            seen.expected.push((
                upright[1] / facing[1],
                (upright[1] - u) / (facing[1] + f),
                (upright[1] + u) / (facing[1] - f),
            ));
            // The one inside the box is behind the box's side: the box's colour.
            if let Ok(at) = inside.single() {
                let pixel = pixel_at(&view, &snap, at.translation());
                seen.inside_hidden += (pixel == Some(BOX.pixel() & 0xFF_FFFF)) as u32;
            }
            // The soft one is mixed with the ground behind it: lighter than the
            // ground in every channel, and not white.
            if let Some(pixel) = soft
                .single()
                .ok()
                .and_then(|at| pixel_at(&view, &snap, at.translation()))
            {
                let channels = |pixel: u32| [pixel & 0xFF, pixel >> 8 & 0xFF, pixel >> 16 & 0xFF];
                let ground = channels(GROUND.pixel());
                let mixed = channels(pixel)
                    .iter()
                    .zip(ground)
                    .all(|(&now, ground)| now > ground + 40 && now < 215);
                seen.soft_mixed += mixed as u32;
            }
        }
    }
    seen.most_billboards = seen.most_billboards.max(stats.billboards);
    seen.instances = seen.instances.max(stats.instances);

    // The rock: how far it was from the camera when its mesh was chosen, and which.
    if let Ok((lod, _, at)) = rocks.single()
        && now > ROCK_START
    {
        let distance = at.translation().distance(view.eye().translation);
        seen.rock.push((distance, lod.level()));
        if lod.level() < 3 && seen.triangles_at[lod.level()] == 0 {
            seen.triangles_at[lod.level()] = stats.triangles;
        }
    }

    // The fish.
    let (Ok((player, blend)), Some(skin)) = (puppets.single(), skins.iter().next()) else {
        return;
    };
    let part = match now {
        _ if now < 0.3 => None,
        _ if now < HALF_AT => Some(0),
        _ if now > HALF_AT + 0.3 && now < SWIM_AT => Some(1),
        _ if now > SWIM_AT + 0.3 && now < ROLL_AT => Some(2),
        _ => None,
    };
    if let (Some(part), Some((low, high))) = (part, skin.bounds()) {
        seen.width[part] = seen.width[part].max(high.x - low.x);
    }
    if part == Some(1) {
        // In step: "Swim" (one second long) is as far through as "Idle" (two) is.
        seen.in_step |= (blend.time - player.time / 2.0).abs() < 1e-3 && blend.weight == 0.5;
    }
    seen.fading |= blend.fading() && blend.weight > 0.0 && blend.weight < 1.0;
    for event in events.read() {
        match scenes.event_name(event) {
            "Sway" => seen.sway += 1,
            "Beat" if now < ROLL_AT => seen.beat += 1,
            "Over" => seen.over += 1,
            _ => {}
        }
    }
    if let Ok((own, at, attachment, _)) = riders.single()
        && let Some(fin) = attachment
            .bone_entity()
            .and_then(|fin| places.get(fin).ok())
        && now > 0.3
    {
        let wanted = fin.transform_point(own.translation);
        seen.rider_off = seen.rider_off.max(at.translation().distance(wanted));
        let height = at.translation().y;
        seen.rider_range = if seen.rider_range == (0.0, 0.0) {
            (height, height)
        } else {
            (
                seen.rider_range.0.min(height),
                seen.rider_range.1.max(height),
            )
        };
    }
    if now < CHECK_AT {
        return;
    }

    // ------------------------------------------------ the checks
    let mut t = Checks::new();
    println!(
        "frame {}: {} billboards, {} copies, {} triangles, work {} us; leans {:?}, \
         expected {:?}",
        stats.frame,
        seen.most_billboards,
        seen.instances,
        stats.triangles,
        stats.work_micros,
        seen.lean,
        seen.expected
    );
    t.check(
        "every card faces the camera all the way round",
        seen.looks == 3 && seen.cards_whole == 3,
    );
    t.check(
        "a billboard behind a mesh is hidden by it",
        seen.inside_hidden == 3,
    );
    t.check(
        "a soft billboard is mixed with what is behind it",
        seen.soft_mixed == 3,
    );
    // The camera looks down at about 30 degrees: an upright card is that much shorter
    // than one that faces it fully (the cosine is 0.87). Each look's measure is within
    // what rounding to whole rows allows of the expected one, and even the most that
    // rounding allows is below 1: a card that turned fully to the camera would fail.
    t.check(
        "an upright billboard is as much shorter seen from above as the camera's slope",
        seen.lean.len() == 3
            && seen.expected.len() == 3
            && seen
                .lean
                .iter()
                .zip(&seen.expected)
                .all(|(lean, (_, low, high))| lean >= low && lean <= high && *high < 1.0),
    );
    t.check(
        "a billboard shows a sprite animation's frames",
        seen.flicker == [true, true],
    );
    t.check("seven billboards are drawn", seen.most_billboards == 7);
    t.check(
        "120 crates are drawn from one entity",
        seen.instances == 120 && fields.iter().count() == 1,
    );

    // The rock: `LodDistance` 12 and 24 in Blender, switched 10% past and inside.
    let level_ok = |&(distance, level): &(f32, usize)| match distance {
        d if d < 10.8 => level == 0,
        d if (13.2..21.6).contains(&d) => level == 1,
        d if d >= 26.4 => level == 2,
        _ => true,
    };
    let switches: Vec<(usize, usize)> = seen
        .rock
        .windows(2)
        .filter(|pair| pair[0].1 != pair[1].1)
        .map(|pair| (pair[0].1, pair[1].1))
        .collect();
    println!(
        "rock: {} frames, from {:.1} m to {:.1} m; switches {:?}; triangles {:?}",
        seen.rock.len(),
        seen.rock.iter().map(|s| s.0).fold(f32::MAX, f32::min),
        seen.rock.iter().map(|s| s.0).fold(0.0, f32::max),
        switches,
        seen.triangles_at
    );
    t.check(
        "the rock's coarser meshes come from its objects' names",
        rocks.iter().count() == 1
            && rocks.single().is_ok_and(|(lod, ..)| {
                let distances: Vec<f32> = lod.levels().iter().map(|level| level.1).collect();
                distances == [0.0, 12.0, 24.0]
            })
            && !drawn_names
                .iter()
                .any(|name| name.as_str().contains("_LOD")),
    );
    t.check(
        "the mesh is swapped at the distances from Blender",
        seen.rock.len() > 100 && seen.rock.iter().all(level_ok),
    );
    t.check(
        "each way once, without flicker",
        switches == [(0, 1), (1, 2), (2, 1), (1, 0)],
    );
    // 320, 80 and 20 triangles.
    t.check(
        "a coarser mesh is fewer triangles drawn",
        seen.triangles_at[0] == seen.triangles_at[1] + 240
            && seen.triangles_at[1] == seen.triangles_at[2] + 60,
    );

    // The fish.
    println!(
        "fish: widest {:?}; events {} {} {}; box off by {:.5}, range {:?}",
        seen.width, seen.sway, seen.beat, seen.over, seen.rider_off, seen.rider_range
    );
    t.check(
        "half and half bends less than swimming and more than idling",
        seen.width[0] + 0.02 < seen.width[1] && seen.width[1] + 0.02 < seen.width[2],
    );
    t.check("the two animations are kept in step", seen.in_step);
    t.check(
        "a cross-fade ends with the new animation playing alone",
        seen.fading
            && !blend.fading()
            && blend.animation().is_none()
            && player.playing() == scenes.animation(loaded.fish, "Roll"),
    );
    t.check(
        "events from Blender and from code are sent once each time",
        seen.sway == 2 && seen.beat == 4 && seen.over == 2,
    );
    t.check(
        "the events from Blender are in the file",
        scenes.animation(loaded.fish, "Swim").is_some_and(|swim| {
            let events: Vec<(f32, &str)> = scenes.animation_events(loaded.fish, swim).collect();
            events == [(0.25, "Beat"), (0.75, "Beat")]
        }),
    );
    t.check(
        "the box follows the fin",
        riders.single().is_ok_and(|(_, _, attachment, parent)| {
            attachment.bone_entity().is_some()
                && parent.map(|parent| parent.parent()) == attachment.bone_entity()
        }) && seen.rider_off < 1e-3
            && seen.rider_range.1 - seen.rider_range.0 > 0.05,
    );
    t.check(
        "the scene is in the picture",
        stats.triangles > 120 * 12 && stats.lod_reduced == 0,
    );
    // Before reporting: the measurement, first with 500 crates as 500 entities.
    for n in 0..COPIES {
        commands.spawn((loaded.crate_mesh, copy_place(n), CrateCopy));
    }
    (seen.phase, seen.frames, seen.checks) = (1, 0, Some(t));
}

/// Where copy `n` of the measurement stands: a block of 25 by 20 over the middle of
/// the scene, all of it in view.
fn copy_place(n: usize) -> Transform {
    let (column, row) = ((n % 25) as f32, (n / 25) as f32);
    Transform::from_xyz(column * 0.6 - 7.2, 3.0, 5.7 - row * 0.6).with_scale(Vec3::splat(0.25))
}
