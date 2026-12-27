//! Occluders: what stands wholly behind a large solid thing is not drawn. It is still
//! there (its entity is spawned, it moves and animates), but none of its corners are
//! worked on. See `docs/occluders.md`.
//!
//! ```text
//! make-assets.py  makes the two models below
//! assets/   levels/LVL_Street.glb     a street between two rows of six tall blocks,
//!                                     each with the custom property `Occluder`; one
//!                                     with a roof that sticks out (`OccluderMargin`);
//!                                     an arch (no occluder: one sees through it); a
//!                                     silo with a plain box inside it as its occluder
//!                                     (`OccluderOnly`)
//!           characters/CH_Reed.glb    two boxes on two bones, with an animation
//! src/      this file
//! ```
//!
//! Behind the blocks are two yards with 588 crates, a row of 90 bollards (one
//! [`Instances`]), two crates that slide from yard to yard across the street and a
//! reed that sways. From the street nearly all of it is behind a block.
//!
//! The numbers on screen: how many meshes were drawn out of those in view, the
//! triangles handed to the graphics hardware and those of the meshes left out, and how
//! many occluders the frame used.
//!
//! Left stick: walk. Right stick: look. ✕: occlusion off and on. △: up above the
//! street and down again. □: the occluders' boxes as lines, and a line from everything
//! left out to the box that hides it. R1 held: run. (Keyboard and mouse, on the web and
//! in the PC's window: W A S D walk, the mouse looks, Space is ✕, F is △, C is □, E is
//! R1.)
//!
//! On the console and in the tests the camera walks by itself: along the street,
//! looking from side to side, and then to eleven places where the same view is drawn with
//! occlusion on and off and the two pictures are compared. In the PC's window and on
//! the web page the camera is the player's; F1 (or "Play by itself" on the page) starts
//! the walk.
//!
//! Built with `--features=measure`, the camera goes from place to place instead and the
//! run prints the microseconds of a frame with occlusion off and on (`src/measure.rs`).
#![no_std]
#![cfg_attr(feature = "measure", allow(dead_code))]
extern crate alloc;
use alloc::format;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec3;
use bevy_ps2::{
    AnimationPlayer, Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, DrawDistance,
    DrawWithin, FrameStats, Hidden, Instances, Mesh, Mesh3d, Meshes, Occluded, Occluder, Occlusion,
    OcclusionStats, OutOfDrawRange, PropertyApp, Ps2Plugin, Scenes, Skin, Text,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

#[cfg(feature = "measure")]
mod measure;

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 215);
/// The height of the camera's eye above the street, and above it after △.
const EYE: f32 = 1.7;
const ABOVE: f32 = 60.0;
/// Metres the camera walks a frame in the script, and where along the street.
const PACE: f32 = 0.25;
const START: f32 = -95.0;
const END: f32 = 90.0;

// The script, in frames.
/// The walk: from `START` to `END`.
const WALK_FROM: u32 = 12;
const WALK_FRAMES: u32 = ((END - START) / PACE) as u32;
const WALK_TO: u32 = WALK_FROM + WALK_FRAMES;
/// The eleven places: at each, four frames with occlusion on and four with it off.
const PLACES_FROM: u32 = WALK_TO + 4;
const PLACE_FRAMES: u32 = 8;
const PLACES_TO: u32 = PLACES_FROM + PLACES.len() as u32 * PLACE_FRAMES;
/// The first place once more, for a while with occlusion on and as long with it off:
/// the time a frame takes each way.
const TIMED_FROM: u32 = PLACES_TO + 4;
const TIMED_FRAMES: u32 = 120;
/// Frame of the checks.
const CHECK_FRAME: u32 = TIMED_FROM + 2 * TIMED_FRAMES + 2;

/// What is special about a place.
#[derive(Clone, Copy, PartialEq)]
enum Special {
    Nothing,
    /// The game hides the block the camera faces.
    HiddenBlock,
    /// The game has a draw distance of 50 m.
    DrawDistance,
}

/// One place of the eleven: its name, where the camera is, what it looks at, which way is
/// up in the picture, and what is special.
struct Place {
    name: &'static str,
    eye: Vec3,
    look: Vec3,
    up: Vec3,
    with: Special,
}

const fn place(name: &'static str, eye: Vec3, look: Vec3) -> Place {
    Place {
        name,
        eye,
        look,
        up: Vec3::Y,
        with: Special::Nothing,
    }
}

const ALONG: usize = 0;
const NOSE: usize = 6;
const FROM_ABOVE: usize = 7;
const GAME_HID: usize = 8;
const DISTANCE: usize = 9;
const FROM_A_ROOF: usize = 10;
const PLACES: [Place; 11] = [
    place(
        "ALONG THE STREET",
        Vec3::new(START, EYE, 0.0),
        Vec3::new(0.0, EYE, 0.0),
    ),
    place(
        "INTO AN ALLEY",
        Vec3::new(-45.0, EYE, -2.0),
        Vec3::new(-30.0, EYE, 40.0),
    ),
    place(
        "FACING A BLOCK",
        Vec3::new(15.0, EYE, -4.0),
        Vec3::new(15.0, 6.0, 18.0),
    ),
    place(
        "ACROSS A CORNER",
        Vec3::new(30.0, EYE, 2.0),
        Vec3::new(90.0, 3.0, 30.0),
    ),
    // Past the corner of the block whose roof sticks out: the two crates there are
    // seen under the roof, beside the wall.
    place(
        "PAST THE EAVES",
        Vec3::new(27.0, EYE, 2.0),
        Vec3::new(35.0, EYE, 36.0),
    ),
    place(
        "THROUGH THE ARCH",
        Vec3::new(80.0, EYE, 0.0),
        Vec3::new(130.0, 5.0, 0.0),
    ),
    // 60 cm from a wall: the camera's near distance (1 m) cuts the wall away, and what
    // is behind the block shows through it.
    place(
        "NOSE TO A WALL",
        Vec3::new(15.0, EYE, 7.4),
        Vec3::new(15.0, EYE, 18.0),
    ),
    Place {
        name: "FROM ABOVE",
        eye: Vec3::new(0.0, 400.0, 0.0),
        look: Vec3::ZERO,
        up: Vec3::X,
        with: Special::Nothing,
    },
    Place {
        name: "A BLOCK THE GAME HID",
        eye: Vec3::new(15.0, EYE, -4.0),
        look: Vec3::new(15.0, 6.0, 18.0),
        up: Vec3::Y,
        with: Special::HiddenBlock,
    },
    Place {
        name: "WITH A DRAW DISTANCE",
        eye: Vec3::new(44.0, EYE, 0.0),
        look: Vec3::new(130.0, 5.0, 0.0),
        up: Vec3::Y,
        with: Special::DrawDistance,
    },
    // Where △ takes the player's camera: 60 m up, looking down along the street.
    place(
        "FROM A ROOF",
        Vec3::new(-40.0, ABOVE, 0.0),
        Vec3::new(20.0, 0.0, 0.0),
    ),
];
/// The block the camera faces at the third place, hidden by the game at the ninth.
const FACED: &str = "Block.N4";

/// The yards' crates: every 4 m along the street, six rows behind each row of blocks.
const CRATE_ROWS: [f32; 6] = [34.0, 38.0, 42.0, 46.0, 50.0, 54.0];
/// The alleys the two movers slide along, from one yard across the street to the other.
const MOVER_X: [f32; 2] = [-30.0, 30.0];

/// A crate that slides along an alley, from one yard across the street to the other
/// and back; the number is where in its lap it starts.
#[derive(Component)]
struct Mover(u32);

/// The root a reed was spawned under: the one in the north yard (`true`) or the one in
/// an alley.
#[derive(Component)]
struct Reed(bool);

/// A tall thin crate that is always drawn, however far (`DrawWithin::ALWAYS`): the one
/// behind the silo (`true`) or the one in the north yard.
#[derive(Component)]
struct Beacon(bool);

#[derive(Component)]
struct Hud;

/// The player's camera, in the window and on the page.
#[derive(Resource)]
struct Walker {
    at: Vec3,
    /// Which way it looks: round the upright axis (0 is along the street), and up.
    turn: f32,
    tilt: f32,
    above: bool,
    /// Whether the occluders are drawn as lines.
    #[cfg_attr(not(feature = "debug"), allow(dead_code))]
    lines: bool,
}

/// What one frame at one of the places showed.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Shot {
    /// The picture's checksum.
    picture: u32,
    triangles: u32,
    /// Meshes drawn (those in view that were not left out).
    meshes: u32,
    /// Entities and copies left out by occlusion, and the occluders used.
    hidden: u32,
    copies: u32,
    used: u32,
    tested: u32,
    /// Entities that carried the marker.
    marked: u32,
}

/// What happened, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// The walk: frames looked at, and frames in which something was left out.
    walk_frames: u32,
    hiding_frames: u32,
    /// The most entities, copies and occluders of a frame, and the fewest and most
    /// triangles.
    most: [u32; 3],
    triangles: (u32, u32),
    /// Entities left out that were looked at from the camera, and those of which a
    /// corner could be seen past every occluder in use.
    looked_at: u32,
    seen: u32,
    /// Entities left out without the marker, or in view with it and not left out.
    mismarked: u32,
    /// Frames a mover was marked and had moved since the frame before; times one came
    /// back, and times it then was where its rule says.
    moved_unseen: u32,
    returns: u32,
    good_returns: u32,
    last_mover: [(f32, bool); 2],
    /// The reed in the yard: frames its mesh was left out, and of those the frames in
    /// which its animation's time had moved on. The alley's: frames it was left out.
    reed_hidden: u32,
    reed_played: u32,
    reed_time: f32,
    alley_reed_hidden: u32,
    /// Each place, with occlusion on and off.
    shots: [[Shot; 2]; PLACES.len()],
    /// At the places with something special: whether the block or box that must not
    /// be used was, whether the silo and its box were both out of range, and whether
    /// what stands behind them was marked.
    nose_used: bool,
    hid_used: bool,
    far_used: bool,
    silo_out: bool,
    beacon_marked: bool,
    /// Microseconds summed over the timed frames, with occlusion on and off: the
    /// whole frame's work, the part before drawing, and drawing the 3D picture.
    timed: [[u64; 3]; 2],
}

fn main() {
    println!("occluders");
    let mut app = App::new();
    // The frame clock: the walk is the same frame by frame on every machine.
    app.insert_resource(DisplaySettings {
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
    // The custom property `Occluder` of an object in Blender becomes its `Occluder`
    // (with `OccluderMargin` and `OccluderOnly` beside it), `DrawDistance` its
    // `DrawWithin`.
    .property::<Occluder>("Occluder")
    .property::<DrawWithin>("DrawDistance")
    // Occlusion is on.
    .insert_resource(settings())
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup);
    #[cfg(not(feature = "measure"))]
    app.add_systems(Update, (script, control, slide, sway, hud).chain())
        .add_systems(First, (note, checks).chain());
    // (For the times in the documentation only: see `src/measure.rs`.)
    #[cfg(feature = "measure")]
    app.add_systems(Update, (slide, sway))
        .add_plugins(measure::plugin);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, lines);
    }
    app.run();
}

/// The game's occlusion, as it is switched on at the start and again after every time
/// it was off: the defaults. At most eight occluders a frame, each covering a fiftieth
/// of the picture or more, chosen every frame.
fn settings() -> Occlusion {
    Occlusion::new()
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 1.0,
            far: 500.0,
        },
        eye_at(0),
    ));
    commands.insert_resource(Walker {
        at: Vec3::new(START, EYE, 0.0),
        turn: 0.0,
        tilt: 0.0,
        above: false,
        lines: false,
    });
    let level = scenes
        .load_level("Street", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
    scenes.spawn(level, &mut commands);

    // The yards: 588 crates behind the two rows of blocks.
    let cube = meshes.add(Mesh::cube(1.2));
    let crate_at =
        |x: f32, z: f32, colour: Color| (Mesh3d::new(cube, colour), Transform::from_xyz(x, 0.6, z));
    for (row, z) in CRATE_ROWS.iter().enumerate() {
        for column in -24..=24 {
            let x = column as f32 * 4.0;
            let shade = 150 + ((row as i32 * 7 + column * 13).rem_euclid(5) * 20) as u8;
            commands.spawn(crate_at(x, *z, Color(shade, shade - 30, 90)));
            commands.spawn(crate_at(x, -*z, Color(90, shade - 30, shade)));
        }
    }
    // In each alley, four crates that the street can see.
    for alley in [-60.0, -30.0, 0.0, 30.0, 60.0] {
        for z in [-22.0, -15.0, 15.0, 22.0] {
            commands.spawn(crate_at(alley, z, Color(230, 200, 60)));
        }
    }
    // Under the roof that sticks out, beside the wall: seen past the block's corner.
    for z in [36.0, 40.0] {
        commands.spawn(crate_at(35.0, z, Color(240, 90, 200)));
    }
    // Beyond the arch: on the street, and behind the silo.
    for x in [108.0, 114.0, 120.0] {
        commands.spawn(crate_at(x, 2.0, Color(230, 200, 60)));
    }
    for (x, z) in [(148.0, -3.0), (148.0, 3.0), (156.0, 0.0), (160.0, -3.0)] {
        commands.spawn(crate_at(x, z, Color(120, 230, 120)));
    }
    // Two that slide along an alley each, half a lap apart.
    for (start, x) in [0, 200].into_iter().zip(MOVER_X) {
        commands.spawn((Mover(start), crate_at(x + 2.0, 0.0, Color(220, 60, 50))));
    }
    // Two beacons that are always drawn: one behind the silo, one in the north yard.
    let pole = meshes.add(Mesh::cuboid(Vec3::new(1.0, 8.0, 1.0)));
    for (x, z) in [(152.0, 0.0), (60.0, 40.0)] {
        commands.spawn((
            Beacon(x > 100.0),
            Mesh3d::new(pole, Color(255, 140, 30)),
            Transform::from_xyz(x, 4.0, z),
            DrawWithin::ALWAYS,
        ));
    }

    // Ninety bollards from one entity, along the back of the north blocks: each copy
    // is tested by itself.
    let bollard = meshes.add(Mesh::cuboid(Vec3::new(0.3, 1.0, 0.3)));
    let mut bollards = Instances::new(Mesh3d::new(bollard, Color(235, 235, 235)), 90);
    for n in 0..90 {
        bollards.push(Transform::from_xyz(-89.0 + n as f32 * 2.0, 0.5, 32.5));
    }
    commands.spawn(bollards);

    // The reeds: one in the north yard behind a block, one in an alley.
    let reed = scenes
        .load("characters/CH_Reed.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the reed: {error:?}"));
    for (yard, x, z) in [(true, 15.0, 36.0), (false, -30.0, 12.0)] {
        let root = commands
            .spawn((
                Reed(yard),
                Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(2.0)),
            ))
            .id();
        scenes.spawn_under(reed, root, &mut commands);
    }

    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// The frame of the script a frame of the game stands for: after the checks the walk
/// goes round.
fn script_frame(frame: u32) -> u32 {
    if frame <= CHECK_FRAME {
        frame
    } else {
        WALK_FROM + (frame - CHECK_FRAME) % WALK_FRAMES
    }
}

/// Which of the places a frame of the script is at, and how many frames into it.
fn place_of(frame: u32) -> Option<(usize, u32)> {
    (PLACES_FROM..PLACES_TO).contains(&frame).then(|| {
        let since = frame - PLACES_FROM;
        ((since / PLACE_FRAMES) as usize, since % PLACE_FRAMES)
    })
}

/// Whether the script has occlusion on at a frame.
fn on_at(frame: u32) -> bool {
    if let Some((_, into)) = place_of(frame) {
        into < PLACE_FRAMES / 2
    } else if (TIMED_FROM..TIMED_FROM + 2 * TIMED_FRAMES).contains(&frame) {
        frame < TIMED_FROM + TIMED_FRAMES
    } else {
        true
    }
}

/// The camera at one of the places.
fn eye_at_place(number: usize) -> Transform {
    let place = &PLACES[number];
    Transform::from_translation(place.eye).looking_at(place.look, place.up)
}

/// Where the script's camera is at a frame.
fn eye_at(frame: u32) -> Transform {
    if let Some((number, _)) = place_of(frame) {
        return eye_at_place(number);
    }
    if frame >= WALK_TO {
        return eye_at_place(ALONG);
    }
    // The walk: along the middle of the street, looking from side to side, 55 degrees
    // each way, once in 280 frames.
    let step = frame.saturating_sub(WALK_FROM);
    let x = START + step as f32 * PACE;
    let swing = 0.96 * ps2_rt::float::sin(step as f32 * (core::f32::consts::TAU / 280.0));
    let ahead = Vec3::new(ps2_rt::float::cos(swing), 0.0, ps2_rt::float::sin(swing));
    Transform::from_xyz(x, EYE, 0.0).looking_to(ahead, Vec3::Y)
}

/// What the script asks for at a frame: the camera, occlusion on or off, and what is
/// special about a place.
fn script(
    mut commands: Commands,
    stats: Res<FrameStats>,
    occlusion: Option<Res<Occlusion>>,
    distance: Option<Res<DrawDistance>>,
    named: Query<(Entity, &Name, Has<Hidden>)>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    if !bevy_ps2::self_play() {
        return;
    }
    let frame = script_frame(stats.frame);
    if let Ok(mut eye) = cameras.single_mut() {
        *eye = eye_at(frame);
    }
    match (on_at(frame), occlusion.is_some()) {
        (true, false) => commands.insert_resource(settings()),
        (false, true) => commands.remove_resource::<Occlusion>(),
        _ => {}
    }
    let with = place_of(frame).map_or(Special::Nothing, |(number, _)| PLACES[number].with);
    for (entity, name, hidden) in &named {
        if name.as_str() == FACED && hidden != (with == Special::HiddenBlock) {
            if hidden {
                commands.entity(entity).remove::<Hidden>();
            } else {
                commands.entity(entity).insert(Hidden);
            }
        }
    }
    match (with == Special::DrawDistance, distance.is_some()) {
        (true, false) => commands.insert_resource(DrawDistance::new(50.0)),
        (false, true) => commands.remove_resource::<DrawDistance>(),
        _ => {}
    }
}

/// The player's camera: the controller moves it, ✕ switches occlusion, △ lifts it.
fn control(
    mut commands: Commands,
    gamepads: Query<&Gamepad>,
    occlusion: Option<Res<Occlusion>>,
    mut walker: ResMut<Walker>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    if bevy_ps2::self_play() {
        return;
    }
    let (Some(pad), Ok(mut eye)) = (gamepads.iter().next(), cameras.single_mut()) else {
        return;
    };
    if pad.just_pressed(GamepadButton::South) {
        if occlusion.is_some() {
            commands.remove_resource::<Occlusion>();
        } else {
            commands.insert_resource(settings());
        }
    }
    if pad.just_pressed(GamepadButton::North) {
        walker.above = !walker.above;
    }
    if pad.just_pressed(GamepadButton::West) {
        walker.lines = !walker.lines;
    }
    let look = pad.right_stick();
    walker.turn += look.x * 0.04;
    walker.tilt = (walker.tilt + look.y * 0.03).clamp(-1.4, 1.4);
    let mut stick = pad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = pad.dpad();
    }
    let pace = if pad.pressed(GamepadButton::RightTrigger) {
        0.6
    } else {
        0.2
    };
    let (sin, cos) = (
        ps2_rt::float::sin(walker.turn),
        ps2_rt::float::cos(walker.turn),
    );
    let ahead = Vec3::new(cos, 0.0, sin);
    let right = Vec3::new(-sin, 0.0, cos);
    let moved = (ahead * stick.y + right * stick.x) * pace;
    walker.at += moved;
    walker.at.y = if walker.above { ABOVE } else { EYE };
    // From above it looks down at the street, unless told otherwise.
    let tilt = if walker.above {
        (walker.tilt - 0.9).max(-1.5)
    } else {
        walker.tilt
    };
    let level = ps2_rt::float::cos(tilt);
    let towards = Vec3::new(cos * level, ps2_rt::float::sin(tilt), sin * level);
    *eye = Transform::from_translation(walker.at).looking_to(towards, Vec3::Y);
}

/// The occluders' boxes as lines, while □ has switched them on.
#[cfg(feature = "debug")]
#[allow(clippy::too_many_arguments)]
fn lines(
    walker: Res<Walker>,
    occluders: Query<(Entity, &Occluder, &GlobalTransform)>,
    hidden: Query<(&Mesh3d, &GlobalTransform), With<Occluded>>,
    stats: Option<Res<OcclusionStats>>,
    meshes: Res<Meshes>,
    debug: ResMut<bevy_ps2::DebugDraw>,
) {
    if walker.lines && !bevy_ps2::self_play() {
        bevy_ps2::draw_occluders(occluders, hidden, stats, meshes, debug);
    }
}

/// Where a mover is at a frame of its lap: from z = −50 to 50 and back, half a metre a
/// frame. Out in a yard it is behind a block for most of the street; on the street it
/// is in plain sight.
fn mover_z(frame: u32) -> f32 {
    ((frame % 400) as f32 - 200.0).abs() * 0.5 - 50.0
}

/// The frame the movers and the reeds are at: they stand still while the places are
/// compared, so that two pictures of one place show the same world.
fn world_frame(frame: u32) -> u32 {
    if bevy_ps2::self_play() && frame <= CHECK_FRAME {
        frame.min(WALK_TO)
    } else {
        frame
    }
}

/// The movers move every frame, drawn or not.
fn slide(stats: Res<FrameStats>, mut movers: Query<(&Mover, &mut Transform)>) {
    let frame = world_frame(stats.frame);
    for (mover, mut place) in &mut movers {
        place.translation.z = mover_z(frame + mover.0);
    }
}

/// Starts each reed's animation once it has been spawned, and stops it while the
/// places are compared.
fn sway(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    mut reeds: Query<&mut AnimationPlayer, With<Reed>>,
) {
    let still = bevy_ps2::self_play() && (WALK_TO..=CHECK_FRAME).contains(&stats.frame);
    for mut player in &mut reeds {
        if player.playing().is_none()
            && let Some(number) = scenes.animation(player.scene(), "Sway")
        {
            player.play(number);
            player.repeat = true;
        }
        let speed = if still { 0.0 } else { 1.0 };
        if player.speed != speed {
            player.speed = speed;
        }
    }
}

/// The triangles of the meshes occlusion left out of the last frame.
fn triangles_left_out(
    left_out: &OcclusionStats,
    parts: &Query<&Mesh3d>,
    instances: &Query<&Instances>,
    meshes: &Meshes,
) -> u32 {
    let of = |part: &Mesh3d| {
        meshes
            .get(part.mesh)
            .map_or(0, |mesh| mesh.triangle_count() as u32)
    };
    let entities: u32 = left_out
        .undrawn()
        .iter()
        .filter_map(|entity| parts.get(*entity).ok())
        .map(of)
        .sum();
    // (All the copies in this example are of one mesh.)
    let copy = instances
        .iter()
        .next()
        .map_or(0, |instances| of(&instances.mesh));
    entities + left_out.copies * copy
}

fn hud(
    stats: Res<FrameStats>,
    occlusion: Option<Res<Occlusion>>,
    left_out: Option<Res<OcclusionStats>>,
    parts: Query<&Mesh3d>,
    instances: Query<&Instances>,
    meshes: Res<Meshes>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    // While two pictures of a place are compared, the words must be the same in both.
    let frame = stats.frame;
    if bevy_ps2::self_play() && (WALK_TO..=CHECK_FRAME).contains(&frame) {
        let name = place_of(frame).map_or(PLACES[ALONG].name, |(number, _)| PLACES[number].name);
        if text.text != name {
            text.text = name.into();
        }
        return;
    }
    if frame % 5 != 0 {
        return;
    }
    let drawn = stats.profile.vu1_meshes + stats.profile.cpu_meshes;
    text.text = match (occlusion, left_out) {
        (Some(_), Some(left_out)) => format!(
            "OCCLUSION ON  OCCLUDERS {}\nDRAWN {} OF {} MESHES IN VIEW\nTRIANGLES {}, LEFT OUT {}",
            left_out.used,
            drawn,
            drawn + left_out.hidden + left_out.copies,
            stats.triangles,
            triangles_left_out(&left_out, &parts, &instances, &meshes),
        ),
        _ => format!(
            "OCCLUSION OFF\nDRAWN {drawn} OF {drawn} MESHES IN VIEW\nTRIANGLES {}",
            stats.triangles
        ),
    };
}

/// Whether the straight line from `eye` to `point` passes through a box given by its
/// lowest and highest corner.
fn blocked(eye: Vec3, point: Vec3, (low, high): (Vec3, Vec3)) -> bool {
    let (mut enter, mut leave) = (0.0f32, 1.0f32);
    for axis in 0..3 {
        let (from, to) = (eye[axis], point[axis]);
        if (to - from).abs() < 1e-6 {
            if from < low[axis] || from > high[axis] {
                return false;
            }
            continue;
        }
        let (one, other) = (
            (low[axis] - from) / (to - from),
            (high[axis] - from) / (to - from),
        );
        enter = enter.max(one.min(other));
        leave = leave.min(one.max(other));
    }
    enter <= leave
}

/// Notes what the frame before showed and did.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn note(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    display: Res<Display>,
    meshes: Res<Meshes>,
    left_out: Option<Res<OcclusionStats>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    occluders: Query<(&Occluder, &GlobalTransform, Option<&Name>)>,
    parts: Query<(Entity, &Mesh3d, &GlobalTransform, Has<Occluded>, Has<Skin>)>,
    movers: Query<(&Mover, &GlobalTransform, Has<Occluded>)>,
    reeds: Query<(&Reed, &AnimationPlayer)>,
    beacons: Query<(&Beacon, Has<Occluded>)>,
    ranged: Query<(&Name, Has<OutOfDrawRange>)>,
) {
    // (`First` sees the frame before: its picture, its counts, its places.)
    let frame = stats.frame;
    if !(3..=CHECK_FRAME).contains(&frame) || !bevy_ps2::self_play() {
        return;
    }
    let shown = frame - 1;
    let (Ok(eye), Some(left_out)) = (cameras.single(), left_out) else {
        return;
    };
    let eye = eye.translation();
    let story = &mut *story;
    let undrawn = left_out.undrawn();
    let marked = parts.iter().filter(|(.., marked, _)| *marked).count() as u32;

    if (WALK_FROM + 2..WALK_TO).contains(&shown) {
        story.walk_frames += 1;
        story.hiding_frames += (left_out.hidden > 0) as u32;
        let now = [left_out.hidden, left_out.copies, left_out.used];
        for (most, now) in story.most.iter_mut().zip(now) {
            *most = (*most).max(now);
        }
        story.triangles = if story.walk_frames == 1 {
            (stats.triangles, stats.triangles)
        } else {
            (
                story.triangles.0.min(stats.triangles),
                story.triangles.1.max(stats.triangles),
            )
        };
        // Everything left out, looked at from the camera: the line to its middle and
        // to each corner of its mesh's box must pass through one of the boxes in use.
        // (Not the reed: its box is not its pose's.)
        let solids: Vec<(Vec3, Vec3)> = left_out
            .occluders()
            .iter()
            .filter_map(|entity| occluders.get(*entity).ok())
            .map(|(occluder, at, _)| {
                let corners = occluder.in_world(at).corners();
                corners
                    .iter()
                    .fold((corners[0], corners[0]), |(low, high), corner| {
                        (low.min(*corner), high.max(*corner))
                    })
            })
            .collect();
        for (entity, part, at, has_marker, skinned) in &parts {
            let out = undrawn.binary_search(&entity).is_ok();
            story.mismarked += (out && !has_marker) as u32;
            if !out || skinned {
                continue;
            }
            let Some(mesh) = meshes.get(part.mesh) else {
                continue;
            };
            let (low, high) = mesh.corner_box();
            let mut points = [(low + high) * 0.5; 9];
            for (n, point) in points.iter_mut().take(8).enumerate() {
                let pick = |bit: usize, axis: usize| {
                    if n & bit == 0 { low[axis] } else { high[axis] }
                };
                *point = Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2));
            }
            story.looked_at += 1;
            let seen = points.iter().any(|point| {
                let point = at.transform_point(*point);
                !solids.iter().any(|solid| blocked(eye, point, *solid))
            });
            story.seen += seen as u32;
        }
        // The movers: moving while marked, and back where their rule puts them.
        for (mover, at, marked) in &movers {
            let number = (mover.0 > 0) as usize;
            let (x, was_marked) = story.last_mover[number];
            let now = at.translation().z;
            story.moved_unseen += (marked && was_marked && now != x) as u32;
            if was_marked && !marked {
                story.returns += 1;
                story.good_returns += ((now - mover_z(shown + mover.0)).abs() < 1e-3) as u32;
            }
            story.last_mover[number] = (now, marked);
        }
        // The reeds: each one's mesh is the entity with the `Skin`, under its root.
        let yard_time = reeds
            .iter()
            .find(|(reed, _)| reed.0)
            .map_or(0.0, |(_, player)| player.time);
        for (entity, _, at, _, skinned) in &parts {
            if !skinned || undrawn.binary_search(&entity).is_err() {
                continue;
            }
            if at.translation().z > 30.0 {
                story.reed_hidden += 1;
                story.reed_played += (yard_time != story.reed_time) as u32;
            } else {
                story.alley_reed_hidden += 1;
            }
        }
        story.reed_time = yard_time;
    }

    // The places: the last frame with occlusion on, and the last with it off.
    if let Some((number, into)) = place_of(shown)
        && into % (PLACE_FRAMES / 2) == PLACE_FRAMES / 2 - 1
    {
        let on = into < PLACE_FRAMES / 2;
        let shot = Shot {
            picture: Snapshot::take(&display.screen).crc32(),
            triangles: stats.triangles,
            meshes: stats.profile.vu1_meshes + stats.profile.cpu_meshes,
            hidden: left_out.hidden,
            copies: left_out.copies,
            used: left_out.used,
            tested: left_out.tested,
            marked,
        };
        story.shots[number][!on as usize] = shot;
        if on {
            let used = |name: &str| {
                left_out.occluders().iter().any(|entity| {
                    occluders
                        .get(*entity)
                        .is_ok_and(|(.., found)| found.is_some_and(|found| found.as_str() == name))
                })
            };
            match number {
                NOSE => story.nose_used = used(FACED),
                GAME_HID => story.hid_used = used(FACED),
                DISTANCE => {
                    story.far_used = used("Silo.Core");
                    story.silo_out = ranged
                        .iter()
                        .filter(|(name, out)| name.starts_with("Silo") && *out)
                        .count()
                        == 2;
                    story.beacon_marked = beacons.iter().any(|(beacon, marked)| beacon.0 && marked);
                }
                _ => {}
            }
        }
    }

    // The timed frames, the first few of each half left to settle.
    if (TIMED_FROM..TIMED_FROM + 2 * TIMED_FRAMES).contains(&shown) {
        let since = shown - TIMED_FROM;
        if since % TIMED_FRAMES >= 8 {
            let sums = &mut story.timed[(since / TIMED_FRAMES) as usize];
            sums[0] += stats.work_micros as u64;
            sums[1] += stats.profile.late_micros as u64;
            sums[2] += stats.draw_3d_micros as u64;
        }
    }
}

#[allow(clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    named: Query<(&Name, Option<&Occluder>, Has<Mesh3d>, Has<OutOfDrawRange>)>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let find = |name: &str| named.iter().find(|(n, ..)| n.as_str() == name);
    let occluder = |name: &str| find(name).and_then(|(_, occluder, ..)| occluder.copied());

    println!("the same view with occlusion on and off (meshes drawn, triangles):");
    println!(
        "  place                   occluders  tested  left out   meshes on/off   triangles on/off"
    );
    let (mut on_sum, mut off_sum) = (0, 0);
    for (number, (place, [on, off])) in PLACES.iter().zip(story.shots).enumerate() {
        println!(
            "  {:<22}  {:>9}  {:>6}  {:>4}+{:<3}   {:>6} {:>6}   {:>8} {:>8}",
            place.name,
            on.used,
            on.tested,
            on.hidden,
            on.copies,
            on.meshes,
            off.meshes,
            on.triangles,
            off.triangles
        );
        if number < NOSE {
            on_sum += on.triangles;
            off_sum += off.triangles;
        }
    }
    println!(
        "street level, six places: {on_sum} triangles with occlusion, {off_sum} without ({} % fewer)",
        100 - on_sum * 100 / off_sum.max(1)
    );
    println!(
        "the walk: {} to {} triangles a frame; left out at most {} entities and {} copies; at most {} occluders",
        story.triangles.0, story.triangles.1, story.most[0], story.most[1], story.most[2]
    );
    println!(
        "left out on the walk and looked at from the camera: {} things, of which {} could be seen",
        story.looked_at, story.seen
    );
    let mean = |sum: u64| sum / (TIMED_FRAMES as u64 - 8);
    let [on, off] = story.timed;
    println!(
        "microseconds a frame on this machine, {}, on and off: all work {} {}, before drawing {} {}, drawing 3D {} {}",
        PLACES[ALONG].name,
        mean(on[0]),
        mean(off[0]),
        mean(on[1]),
        mean(off[1]),
        mean(on[2]),
        mean(off[2])
    );

    let blocks = named
        .iter()
        .filter(|(name, occluder, ..)| name.starts_with("Block.") && occluder.is_some())
        .count();
    t.check(
        "the Blender property made an occluder of each of the twelve blocks, and of nothing else but the silo's box",
        blocks == 12
            && named.iter().filter(|(_, occluder, ..)| occluder.is_some()).count() == 13
            && occluder("Arch").is_none()
            && occluder("Silo").is_none(),
    );
    t.check(
        "each box was measured from its mesh: 22 by 20 m, from 2 m under the ground to the roof",
        occluder("Block.N1").is_some_and(|block| {
            block.measured()
                && (block.half - Vec3::new(11.0, 12.0, 10.0)).length() < 1e-3
                && (block.centre - Vec3::new(0.0, 10.0, 0.0)).length() < 1e-3
        }),
    );
    t.check(
        "the block with eaves has its margin of 2 m",
        occluder("Block.N5").is_some_and(|block| block.margin == 2.0),
    );
    t.check(
        "the silo's box is an occluder only: its mesh was taken off, the silo's own stays",
        find("Silo.Core").is_some_and(|(_, occluder, has_mesh, _)| {
            occluder.is_some_and(|core| core.measured()) && !has_mesh
        }) && find("Silo").is_some_and(|(.., has_mesh, _)| has_mesh),
    );
    t.check(
        "on the walk, things behind the blocks were left out in nearly every frame",
        story.walk_frames > 700
            && story.hiding_frames * 10 > story.walk_frames * 9
            && story.most[0] > 100
            && story.looked_at > 50_000,
    );
    t.check(
        "nothing left out could be seen: every line to it passes through an occluder",
        story.looked_at > 0 && story.seen == 0,
    );
    t.check(
        "everything left out carries the marker Occluded",
        story.mismarked == 0,
    );
    t.check(
        "never more than eight occluders in a frame",
        story.most[2] <= 8,
    );
    t.check(
        "each bollard of the Instances is left out by itself",
        story.most[1] >= 20 && story.most[1] < 90,
    );
    t.check(
        "a crate goes on sliding while it is left out",
        story.moved_unseen > 300,
    );
    t.check(
        "and comes back where its rule puts it",
        story.returns >= 4 && story.good_returns == story.returns,
    );
    t.check(
        "the reed behind a block is left out by the ball of its pose, and its animation goes on",
        story.reed_hidden > 100 && story.reed_played == story.reed_hidden,
    );
    let same = |number: usize| story.shots[number][0].picture == story.shots[number][1].picture;
    let different: Vec<&str> = (0..PLACES.len())
        .filter(|number| !same(*number))
        .map(|number| PLACES[number].name)
        .collect();
    if !different.is_empty() {
        println!("the picture differs at: {different:?}");
    }
    t.check(
        "at all eleven places the picture is the same to the pixel with occlusion on and off",
        different.is_empty() && story.shots.iter().all(|[on, _]| on.picture != 0),
    );
    t.check(
        "with occlusion off nothing is left out and nothing carries the marker",
        story
            .shots
            .iter()
            .all(|[_, off]| off.hidden == 0 && off.copies == 0 && off.marked == 0),
    );
    t.check(
        "at street level fewer meshes and fewer triangles are drawn at every place",
        (0..NOSE).all(|number| {
            let [on, off] = story.shots[number];
            on.triangles < off.triangles && on.meshes < off.meshes
        }),
    );
    t.check(
        "over the six street-level places, more than half of the triangles are left out",
        on_sum * 2 < off_sum,
    );
    t.check(
        "the meshes not drawn are exactly those left out",
        story
            .shots
            .iter()
            .all(|[on, off]| on.meshes + on.hidden + on.copies == off.meshes),
    );
    let nose = story.shots[NOSE][0];
    t.check(
        "nose to a wall, the camera cuts into the block: it is not used, and what shows through it is drawn",
        !story.nose_used && nose.used > 0,
    );
    let above = story.shots[FROM_ABOVE];
    t.check(
        "from 400 m above no block covers a fiftieth of the picture: none is used, no mesh is tested, all are drawn",
        above[0].used == 0
            && above[0].tested == 0
            && above[0].hidden + above[0].copies == 0
            && above[0].meshes > 700
            && above[0].triangles == above[1].triangles,
    );
    let roof = story.shots[FROM_A_ROOF][0];
    t.check(
        "from a roof the blocks are used and every mesh in view is tested; fewer than half stand behind one",
        roof.used > 0 && roof.tested > 300 && roof.hidden * 2 < roof.tested,
    );
    t.check(
        "a block the game has hidden hides nothing",
        !story.hid_used && story.shots[GAME_HID][0].hidden < story.shots[2][0].hidden,
    );
    t.check(
        "with a draw distance, an occluder out of range hides nothing: the beacon behind the silo is drawn",
        story.silo_out
            && !story.far_used
            && !story.beacon_marked
            && story.shots[DISTANCE][0].used > 0,
    );
    t.report();
}
