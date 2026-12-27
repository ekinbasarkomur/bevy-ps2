//! Draw distance: only what is within a set distance of the camera is drawn. What is
//! farther away is still there (its entity is spawned, it moves, animates and can be
//! asked about), but none of its corners are worked on. See `docs/draw-distance.md`.
//!
//! ```text
//! make-assets.py  makes the two models below
//! assets/   lod.toml                  the converter's settings: `DrawCell` = 32 for the level
//!           levels/LVL_Plain.glb      a ground of 512 m by 512 m (8,192 triangles), four
//!                                     times: left whole (`Ground0`) and cut by the
//!                                     converter into pieces of 64, 32 and 16 m; a tower
//!                                     (`DrawDistance` = 400), four pebbles (15) and a
//!                                     beacon (0: always), set by custom properties
//!           characters/CH_Reed.glb    two boxes on two bones, with an animation
//! src/      this file
//! ```
//!
//! The camera flies 400 m across the ground. Around it: 217 crates on a grid, three
//! crates that slide from side to side whether drawn or not, a reed that sways, a row
//! of 100 posts (one [`Instances`]), a row of billboards, smoke far away, and crates
//! with a [`DrawWithin`] of their own. The game's [`DrawDistance`] is 60 m.
//!
//! The numbers on screen: how many meshes are drawn out of how many there are, the
//! triangles handed to the graphics hardware, the distance and the size of the
//! ground's pieces. Before the flight, the same view is measured eight times: each of
//! the four grounds without and with the draw distance; the table is printed.
//!
//! The ground left whole is one mesh: the camera stands on it, so it is at distance 0
//! and all 8,192 triangles are drawn, with or without a draw distance. Cut into
//! pieces, only the pieces within reach are. A piece is drawn whole or not at all.
//!
//! Nothing here reads the controller: the camera's flight is a function of the frame.
//! In the tests the checks come at the end; in the PC's window and on the web page
//! the flight goes on.
//!
//! Built with `--features=measure`, the camera stands still instead and the run prints
//! the microseconds of a frame for each draw distance and size of piece
//! (`src/measure.rs`).
#![no_std]
#![cfg_attr(feature = "measure", allow(dead_code, unused_imports))]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Billboard, BlobShadow, Camera3d, ClearColor, Clock, Color, Display,
    DisplaySettings, DrawDistance, DrawDistanceStats, DrawWithin, Emitter, FrameStats, Hidden,
    Instances, Mesh, Mesh3d, Meshes, OutOfDrawRange, PropertyApp, Ps2Plugin, Scenes, Skin, Text,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};

#[cfg(feature = "measure")]
mod measure;

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 215);
/// The game's draw distance, in metres, and the share of it a thing goes past before
/// it is left out (and comes inside before it is drawn again).
const RADIUS: f32 = 60.0;
const SLACK: f32 = 0.1;
/// The camera's height, and where its flight starts and ends along x.
const HEIGHT: f32 = 4.0;
const START: f32 = -200.0;
const END: f32 = 200.0;
/// Metres the camera flies a frame.
const PACE: f32 = 0.5;

/// The grounds, by the size of their pieces (0: whole), in the order they are measured.
const GROUNDS: [(&str, u32); 4] = [
    ("Ground0", 0),
    ("Ground64", 64),
    ("Ground32", 32),
    ("Ground16", 16),
];
/// The ground shown during the flight.
const FLIGHT_GROUND: usize = 2;

// The script, in frames.
/// The eight measurements: each ground without and with the draw distance, this many
/// frames each, from this frame on.
const MEASURE_FROM: u32 = 12;
const MEASURE_FRAMES: u32 = 12;
/// The flight: from `START` to `END`.
const FLIGHT_FROM: u32 = MEASURE_FROM + 8 * MEASURE_FRAMES + 4;
const FLIGHT_FRAMES: u32 = ((END - START) / PACE) as u32;
const FLIGHT_TO: u32 = FLIGHT_FROM + FLIGHT_FRAMES;
/// Hovering at the edge of one crate's range: first with the crate out, then, after
/// one step nearer, with it in. The camera sways 3 m either way.
const HOVER_FROM: u32 = FLIGHT_TO + 4;
const HOVER_FRAMES: u32 = 40;
const HOVER_TO: u32 = HOVER_FROM + 2 * HOVER_FRAMES;
/// The crate hovered at, and how far the second hover is nearer.
const HOVER_CRATE: Vec3 = Vec3::new(64.0, 1.0, 0.0);
const HOVER_STEP: f32 = 12.0;
/// At the end of the flight's line: the game's own `Hidden` is taken off two crates,
/// then the distance shrinks.
const UNHIDE: u32 = HOVER_TO + 12;
const SHRINK_FROM: u32 = UNHIDE + 10;
const SHRINK_FRAMES: u32 = 10;
const SHRINK: [f32; 3] = [60.0, 40.0, 20.0];
/// Frame of the checks.
const CHECK_FRAME: u32 = SHRINK_FROM + 3 * SHRINK_FRAMES + 2;

/// One of the 217 crates on the grid.
#[derive(Component)]
struct Crate;

/// A crate that slides from side to side, across the camera's line, at this x.
#[derive(Component)]
struct Mover(f32);

/// The root the reed was spawned under.
#[derive(Component)]
struct Reed;

/// A crate with a part in the script, by name.
#[derive(Component, PartialEq, Clone, Copy)]
enum Part {
    /// `DrawWithin::new(150.0)`: seen from far beyond the game's distance.
    Far,
    /// `DrawWithin::new(10.0)`: only up close.
    Near,
    /// `DrawWithin::ALWAYS`.
    Always,
    /// Hidden by the game, at the end of the flight's line: out of range at first, in
    /// range at the end.
    HiddenNear,
    /// Hidden by the game, never in range.
    HiddenFar,
}

#[derive(Component)]
struct Hud;

/// Set once the level has been spawned.
#[derive(Resource)]
struct Ready;

/// What happened, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// Triangles drawn in each of the eight measurements: `[ground][with the distance]`.
    measured: [[u32; 2]; 4],
    /// Whether the whole ground carried the marker while the distance was on.
    whole_marked: bool,
    /// During the flight: frames looked at; meshes and billboards that were out of
    /// range and unmarked, or in range and marked; frames in which more triangles were
    /// drawn than the unmarked meshes have.
    flight_frames: u32,
    wrong_meshes: u32,
    wrong_billboards: u32,
    over_drawn: u32,
    /// The fewest and the most triangles and unmarked meshes of a frame of the flight.
    triangles: (u32, u32),
    drawn: (u32, u32),
    /// Frames in which no piece of the ground under the camera was unmarked.
    no_ground: u32,
    /// Frames in which the posts handed to the renderer were not those within reach.
    wrong_posts: u32,
    /// Frames a mover was marked and had moved since the frame before; times one came
    /// back, and times it then was where its rule says, within range.
    moved_unseen: u32,
    returns: u32,
    good_returns: u32,
    last_mover: [(f32, bool); 3],
    /// The reed: frames its root was marked while its animation's time and its tip
    /// bone's turn went on; the most skins resting at once; frames it was in range and
    /// had its `Skin`.
    reed_time: f32,
    reed_turn: f32,
    played_unseen: u32,
    turned_unseen: u32,
    resting: u32,
    reed_seen: u32,
    /// The most shadows, emitters, posts and billboards left out in a frame.
    most_left_out: [u32; 4],
    /// Whether anything that is always drawn, or the tower, was ever marked.
    always_marked: bool,
    /// Times the hovered crate's marker changed in the first hover, between the hovers
    /// and in the second.
    hover_changes: [u32; 3],
    hover_was: Option<bool>,
    /// Triangles before and after the game's `Hidden` came off, and whether the hidden
    /// crates were marked just before.
    hidden: (u32, u32),
    hidden_marks: (bool, bool),
    /// Triangles at each of the shrinking distances.
    shrunk: [u32; 3],
}

fn main() {
    println!("draw-distance");
    let mut app = App::new();
    app
        // The frame clock: the flight is the same frame by frame on every machine.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (slide, sway));
    #[cfg(not(feature = "measure"))]
    // The custom property `DrawDistance` of an object in Blender becomes its
    // `DrawWithin` (with `DrawRadius` beside it).
    app.property::<DrawWithin>("DrawDistance")
        .add_systems(Update, (script, fly, hud))
        .add_systems(First, (note, checks).chain());
    // (For the times in the documentation only: see `src/measure.rs`.)
    #[cfg(feature = "measure")]
    app.add_plugins(measure::plugin);
    app.run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The camera's far distance is well past the whole ground: nothing in this example
    // is left out by it.
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 1.0,
            far: 800.0,
        },
        eye_at(0),
    ));
    let level = scenes
        .load_level("Plain", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Ready);

    // The crates: every 16 m, seven rows of 31.
    let cube = meshes.add(Mesh::cube(2.0));
    let crate_at =
        |x: f32, z: f32, colour: Color| (Mesh3d::new(cube, colour), Transform::from_xyz(x, 1.0, z));
    for row in -3..=3 {
        for column in -15..=15 {
            let (x, z) = (column as f32 * 16.0, row as f32 * 16.0);
            commands.spawn((Crate, crate_at(x, z, Color(200, 170, 120))));
        }
    }
    // Three that slide across, each with a shadow on the ground.
    for x in [-120.0, 0.0, 120.0] {
        commands.spawn((
            Mover(x),
            crate_at(x, 0.0, Color(220, 60, 50)),
            BlobShadow {
                ground: Some(0.0),
                ..BlobShadow::new(1.6)
            },
        ));
    }
    // Crates with a distance of their own, between the rows of the grid. (The timing
    // run has nothing with a distance of its own: see `src/measure.rs`.)
    let blue = Color(70, 110, 230);
    if cfg!(not(feature = "measure")) {
        commands.spawn((Part::Far, crate_at(8.0, 40.0, blue), DrawWithin::new(150.0)));
        commands.spawn((Part::Near, crate_at(8.0, -8.0, blue), DrawWithin::new(10.0)));
        commands.spawn((Part::Always, crate_at(250.0, 8.0, blue), DrawWithin::ALWAYS));
    }
    // And two the game itself hides.
    let grey = Color(90, 90, 90);
    commands.spawn((Part::HiddenNear, crate_at(215.0, 8.0, grey), Hidden));
    commands.spawn((Part::HiddenFar, crate_at(-200.0, -200.0, grey), Hidden));

    // A hundred posts from one entity: each copy is measured by itself.
    let post = meshes.add(Mesh::cuboid(Vec3::new(0.4, 3.0, 0.4)));
    let mut posts = Instances::new(Mesh3d::new(post, Color(235, 235, 235)), 100);
    for n in 0..100 {
        posts.push(Transform::from_xyz(post_x(n), 1.5, -24.0));
    }
    commands.spawn(posts);

    // Billboards: a row of round bushes.
    let bush = display.load_texture(8, 8, &bush_pixels());
    for n in 0..17 {
        commands.spawn((
            Billboard::new(bush, Vec2::new(3.0, 3.0)).standing(),
            Transform::from_xyz(-200.0 + n as f32 * 25.0, 0.0, 24.0),
        ));
    }
    // Smoke at the far corner: its particles are stepped, and not drawn from here.
    commands.spawn((
        Emitter::new_3d(32),
        Transform::from_xyz(-180.0, 1.0, -200.0),
    ));

    // The reed, under a root of our own that carries its distance: the root gets the
    // marker too, for the game to read.
    let reed = scenes
        .load("characters/CH_Reed.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the reed: {error:?}"));
    let root = commands
        .spawn((
            Reed,
            Transform::from_xyz(170.0, 0.0, 6.0).with_scale(Vec3::splat(2.0)),
        ))
        .id();
    #[cfg(not(feature = "measure"))]
    commands.entity(root).insert(DrawWithin::new(RADIUS));
    scenes.spawn_under(reed, root, &mut commands);

    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// A bush: a green disc, see-through outside it.
fn bush_pixels() -> [u32; 64] {
    let mut pixels = [0u32; 64];
    for (n, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = ((n % 8) as f32 - 3.5, (n / 8) as f32 - 3.5);
        if x * x + y * y < 14.0 {
            *pixel = 0x8030_8040;
        }
    }
    pixels
}

fn post_x(n: u32) -> f32 {
    -247.5 + n as f32 * 5.0
}

/// The frame of the script a frame of the game stands for: in the PC's window and on
/// the web page, the flight goes round after the end.
fn script_frame(frame: u32) -> u32 {
    if frame <= CHECK_FRAME {
        frame
    } else {
        FLIGHT_FROM + (frame - CHECK_FRAME) % FLIGHT_FRAMES
    }
}

/// How far a ball is from the camera when the camera is this far (along x, at its
/// height) from the ball's middle: the hover's distance is found from it.
fn hover_x() -> f32 {
    // The crate's ball has a radius of √3 m; the camera is 3 m above its middle.
    let reach = RADIUS + 1.7321;
    HOVER_CRATE.x - ps2_rt::float::sqrt(reach * reach - 9.0)
}

/// Where the camera is at a frame of the script.
fn eye_at(frame: u32) -> Transform {
    let x = if frame < FLIGHT_FROM {
        START
    } else if frame < FLIGHT_TO {
        START + (frame - FLIGHT_FROM) as f32 * PACE
    } else if frame < HOVER_FROM {
        END
    } else if frame < HOVER_TO {
        // Swaying 3 m either way: 57 to 63 m from the crate, then 12 m nearer.
        let sway = ((frame - HOVER_FROM) % 12) as f32 - 6.0;
        let nearer = if frame < HOVER_FROM + HOVER_FRAMES {
            0.0
        } else {
            HOVER_STEP
        };
        hover_x() + nearer + sway.abs() - 3.0
    } else {
        END
    };
    Transform::from_xyz(x, HEIGHT, 0.0).looking_at(Vec3::new(x + 40.0, 0.0, 0.0), Vec3::Y)
}

fn fly(stats: Res<FrameStats>, mut cameras: Query<&mut Transform, With<Camera3d>>) {
    if let Ok(mut eye) = cameras.single_mut() {
        *eye = eye_at(script_frame(stats.frame));
    }
}

/// Where a mover is at a frame: from −90 to 90 m across the camera's line and back,
/// a metre a frame.
fn mover_z(frame: u32) -> f32 {
    ((frame % 360) as f32 - 180.0).abs() - 90.0
}

/// The movers move every frame, drawn or not.
fn slide(stats: Res<FrameStats>, mut movers: Query<(&Mover, &mut Transform)>) {
    for (mover, mut place) in &mut movers {
        place.translation = Vec3::new(mover.0, 1.0, mover_z(stats.frame));
    }
}

/// Starts the reed's animation once it has been spawned.
fn sway(scenes: Res<Scenes>, mut reeds: Query<&mut AnimationPlayer, With<Reed>>) {
    for mut player in &mut reeds {
        if player.playing().is_none()
            && let Some(number) = scenes.animation(player.scene(), "Sway")
        {
            player.play(number);
            player.repeat = true;
        }
    }
}

/// What the script asks for at a frame: which ground shows, and the draw distance.
fn script(
    mut commands: Commands,
    stats: Res<FrameStats>,
    distance: Option<Res<DrawDistance>>,
    named: Query<(Entity, &Name)>,
    parts: Query<(Entity, &Part)>,
) {
    let frame = script_frame(stats.frame);
    // Which ground, and whether the distance is on.
    let (ground, on) = if frame < MEASURE_FROM {
        (0, false)
    } else if frame < MEASURE_FROM + 8 * MEASURE_FRAMES {
        let step = (frame - MEASURE_FROM) / MEASURE_FRAMES;
        ((step / 2) as usize, step % 2 == 1)
    } else {
        (FLIGHT_GROUND, true)
    };
    // The grounds lie in the same place: the game hides all but one (and their pieces
    // with them, which are their children).
    for (entity, name) in &named {
        if let Some(number) = GROUNDS
            .iter()
            .position(|(ground, _)| name.as_str() == *ground)
        {
            if number == ground {
                commands.entity(entity).remove::<Hidden>();
            } else {
                commands.entity(entity).insert(Hidden);
            }
        }
    }
    // During the flight a quarter of the world is looked at each frame; skinned
    // meshes out of range are not bent.
    let wanted = on.then(|| {
        let shrink = frame.saturating_sub(SHRINK_FROM) / SHRINK_FRAMES;
        let metres = if (SHRINK_FROM..CHECK_FRAME).contains(&frame) {
            SHRINK[(shrink as usize).min(2)]
        } else {
            RADIUS
        };
        let every = if (FLIGHT_FROM..FLIGHT_TO).contains(&frame) {
            4
        } else {
            1
        };
        DrawDistance::new(metres)
            .hysteresis(SLACK)
            .every(every)
            .resting_skins()
    });
    match (wanted, distance) {
        (Some(wanted), Some(now)) => {
            if wanted.distance != now.distance || wanted.every != now.every {
                commands.insert_resource(wanted);
            }
        }
        (Some(wanted), None) => commands.insert_resource(wanted),
        (None, Some(_)) => commands.remove_resource::<DrawDistance>(),
        (None, None) => {}
    }
    if stats.frame == UNHIDE {
        for (entity, part) in &parts {
            if matches!(part, Part::HiddenNear | Part::HiddenFar) {
                commands.entity(entity).remove::<Hidden>();
            }
        }
    }
}

type Drawn<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Mesh3d,
        &'static GlobalTransform,
        Option<&'static DrawWithin>,
        Option<&'static ChildOf>,
        Has<OutOfDrawRange>,
    ),
>;

/// Whether the game itself has hidden a mesh: its entity or the object it is a piece of.
fn hidden_by_game(
    entity: Entity,
    parent: Option<&ChildOf>,
    hidden: &Query<(), With<Hidden>>,
) -> bool {
    hidden.contains(entity) || parent.is_some_and(|parent| hidden.contains(parent.parent()))
}

fn hud(
    stats: Res<FrameStats>,
    distance: Option<Res<DrawDistance>>,
    drawn: Drawn,
    hidden: Query<(), With<Hidden>>,
    named: Query<(&Name, Has<Hidden>)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    // Of the meshes the game shows: how many are in range.
    let (mut total, mut in_range) = (0, 0);
    for (entity, _, _, _, parent, marked) in &drawn {
        if !hidden_by_game(entity, parent, &hidden) {
            total += 1;
            in_range += !marked as u32;
        }
    }
    let cell = GROUNDS
        .iter()
        .find(|(ground, _)| {
            named
                .iter()
                .any(|(name, hidden)| name.as_str() == *ground && !hidden)
        })
        .map_or(0, |(_, cell)| *cell);
    let radius = match distance {
        Some(distance) => format!("{:.0} M", distance.distance),
        None => "OFF".into(),
    };
    text.text = format!(
        "IN RANGE {in_range}/{total}  TRIANGLES {}\nDISTANCE {radius}  PIECES {cell} M",
        stats.triangles
    );
}

/// How far a mesh's ball is from a point, as the engine measures it: 0 inside.
fn gap(eye: Vec3, at: &GlobalTransform, ball: (Vec3, f32)) -> f32 {
    let scale = at.compute_transform().scale.max_element();
    ((at.transform_point(ball.0) - eye).length() - ball.1 * scale).max(0.0)
}

/// Whether a marker is wrong for a thing this far away with this limit: out of range
/// and unmarked, or in range and marked. `late` is how many metres the camera may have
/// moved since the thing was last looked at.
fn wrong(gap: f32, limit: f32, marked: bool, late: f32) -> bool {
    if !limit.is_finite() {
        return marked;
    }
    (gap > limit * (1.0 + SLACK) + late && !marked)
        || (gap < limit * (1.0 - SLACK) - late && marked)
}

/// Notes what the frame before showed and did.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn note(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    meshes: Res<Meshes>,
    distance: Option<Res<DrawDistance>>,
    left_out: Option<Res<DrawDistanceStats>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    drawn: Drawn,
    within: Query<&DrawWithin>,
    named: Query<(&Name, Has<OutOfDrawRange>, Has<Hidden>, Option<&Children>)>,
    billboards: Query<(&GlobalTransform, Has<OutOfDrawRange>), With<Billboard>>,
    movers: Query<(&Mover, &GlobalTransform, Has<OutOfDrawRange>)>,
    reeds: Query<(&AnimationPlayer, Has<OutOfDrawRange>), With<Reed>>,
    (bones, skins, parts, crates, hidden): (
        Query<(&Name, &Transform)>,
        Query<(), With<Skin>>,
        Query<(&Part, Has<OutOfDrawRange>, Has<Hidden>)>,
        Query<(&GlobalTransform, Has<OutOfDrawRange>), With<Crate>>,
        Query<(), With<Hidden>>,
    ),
) {
    let frame = stats.frame;
    if !(2..=CHECK_FRAME).contains(&frame) || !bevy_ps2::self_play() {
        return;
    }
    let (Ok(eye), Some(left_out)) = (cameras.single(), left_out) else {
        return;
    };
    let eye = eye.translation();
    let story = &mut *story;

    // The eight measurements, each at its last frame.
    if (MEASURE_FROM..MEASURE_FROM + 8 * MEASURE_FRAMES).contains(&frame)
        && (frame - MEASURE_FROM) % MEASURE_FRAMES == MEASURE_FRAMES - 1
    {
        let step = ((frame - MEASURE_FROM) / MEASURE_FRAMES) as usize;
        story.measured[step / 2][step % 2] = stats.triangles;
        if step == 1 {
            story.whole_marked = named
                .iter()
                .any(|(name, marked, ..)| name.as_str() == "Ground0" && marked);
        }
    }

    // What is always drawn, and the tower from 400 m, never carry the marker.
    story.always_marked |= named
        .iter()
        .any(|(name, marked, ..)| marked && matches!(name.as_str(), "Beacon" | "Tower"))
        || parts
            .iter()
            .any(|(part, marked, _)| *part == Part::Always && marked);

    // Every mesh's marker against its own distance, and what the frame drew against
    // what was in range. (While the flight looks at a quarter of the world a frame,
    // the camera may have moved four frames since a thing was looked at.)
    let flying = (FLIGHT_FROM + 8..FLIGHT_TO).contains(&frame);
    if let (Some(distance), true) = (distance.as_ref(), flying) {
        let late = distance.every as f32 * PACE + 0.1;
        let (mut unmarked, mut in_range, mut ground_here) = (0, 0, false);
        for (entity, part, at, own, parent, marked) in &drawn {
            let Some(mesh) = meshes.get(part.mesh) else {
                continue;
            };
            let limit = own
                .or_else(|| parent.and_then(|parent| within.get(parent.parent()).ok()))
                .map_or(distance.distance, |within| within.distance);
            let gap = gap(eye, at, mesh.ball());
            story.wrong_meshes += wrong(gap, limit, marked, late) as u32;
            if !marked && !hidden_by_game(entity, parent, &hidden) {
                unmarked += 1;
                in_range += mesh.triangle_count() as u32;
            }
        }
        // The piece of the ground the camera is over: the ground shown has an
        // unmarked piece whose ball the point under the camera is in.
        let under = Vec3::new(eye.x, 0.0, eye.z);
        for (name, _, _, children) in &named {
            if name.as_str() != GROUNDS[FLIGHT_GROUND].0 {
                continue;
            }
            let pieces = children.into_iter().flat_map(|children| children.iter());
            for piece in pieces {
                if let Ok((_, part, at, .., marked)) = drawn.get(piece)
                    && let Some(mesh) = meshes.get(part.mesh)
                {
                    ground_here |= !marked && gap(under, at, mesh.ball()) == 0.0;
                }
            }
        }
        story.no_ground += !ground_here as u32;
        // The posts: those within reach of the camera, and no others.
        let reach = RADIUS * (1.0 + SLACK);
        let posts = |slack: f32| {
            (0..100)
                .filter(|&n| {
                    let apart = Vec3::new(post_x(n), 1.5, -24.0) - eye;
                    apart.length() - 1.5264 <= reach + slack
                })
                .count() as u32
        };
        let kept = stats.instances;
        story.wrong_posts += !(posts(-0.05)..=posts(0.05)).contains(&kept) as u32;
        // What the renderer drew is at most what was in range: the triangles of the
        // unmarked meshes the game shows, and of the posts kept.
        story.over_drawn += (stats.triangles > in_range + kept * 12) as u32;
        // Billboards, measured every frame.
        for (at, marked) in &billboards {
            let gap = (at.translation() - eye).length();
            story.wrong_billboards += wrong(gap, distance.distance, marked, PACE + 0.1) as u32;
        }
        if story.flight_frames > 0 {
            let (low, high) = story.triangles;
            story.triangles = (low.min(stats.triangles), high.max(stats.triangles));
            let (low, high) = story.drawn;
            story.drawn = (low.min(unmarked), high.max(unmarked));
        } else {
            story.triangles = (stats.triangles, stats.triangles);
            story.drawn = (unmarked, unmarked);
        }
        story.flight_frames += 1;
    }
    let most = [
        left_out.shadows,
        left_out.emitters,
        left_out.copies,
        left_out.billboards,
    ];
    for (most, now) in story.most_left_out.iter_mut().zip(most) {
        *most = (*most).max(now);
    }

    // The movers: moving while marked, and back where their rule puts them.
    for (mover, at, marked) in &movers {
        let number = ((mover.0 + 120.0) / 120.0) as usize;
        let (z, was_marked) = story.last_mover[number];
        let now = at.translation();
        story.moved_unseen += (marked && was_marked && now.z != z) as u32;
        // (Only while the distance is on throughout: taking it off brings everything back.)
        if was_marked && !marked && flying {
            story.returns += 1;
            // (`First` sees the place of the frame before.)
            let where_it_should_be = Vec3::new(mover.0, 1.0, mover_z(frame - 1));
            let near = (now - eye).length() - 1.7321 < RADIUS;
            story.good_returns += (near && (now - where_it_should_be).length() < 1e-3) as u32;
        }
        story.last_mover[number] = (now.z, marked);
    }

    // The reed.
    if let Ok((player, marked)) = reeds.single() {
        let turn = bones
            .iter()
            .find(|(name, _)| name.as_str() == "Tip")
            .map_or(0.0, |(_, place)| place.rotation.z);
        if marked {
            story.played_unseen += (player.time != story.reed_time) as u32;
            story.turned_unseen += (turn != story.reed_turn) as u32;
        } else {
            story.reed_seen += !skins.is_empty() as u32;
        }
        (story.reed_time, story.reed_turn) = (player.time, turn);
    }
    story.resting = story.resting.max(left_out.resting);

    // The hover: how often the crate's marker changed.
    if (HOVER_FROM + 2..HOVER_TO).contains(&frame) {
        let marked = crates
            .iter()
            .find(|(at, _)| (at.translation() - HOVER_CRATE).length() < 0.1)
            .map(|(_, marked)| marked);
        let first = HOVER_FROM + HOVER_FRAMES;
        let phase = if frame < first {
            0
        } else if frame < first + 3 {
            1
        } else {
            2
        };
        if let (Some(was), Some(marked)) = (story.hover_was, marked) {
            story.hover_changes[phase] += (was != marked) as u32;
        }
        story.hover_was = marked;
    }

    // The game's own `Hidden`.
    if frame == UNHIDE {
        story.hidden.0 = stats.triangles;
        let marked = |which: Part| {
            parts
                .iter()
                .any(|(part, marked, hidden)| *part == which && marked && hidden)
        };
        let unmarked_hidden = parts
            .iter()
            .any(|(part, marked, hidden)| *part == Part::HiddenNear && !marked && hidden);
        story.hidden_marks = (unmarked_hidden, marked(Part::HiddenFar));
    }
    if frame == UNHIDE + 6 {
        story.hidden.1 = stats.triangles;
    }
    // The shrinking distance: each at its last frame.
    if (SHRINK_FROM..SHRINK_FROM + 3 * SHRINK_FRAMES).contains(&frame)
        && (frame - SHRINK_FROM) % SHRINK_FRAMES == SHRINK_FRAMES - 1
    {
        story.shrunk[((frame - SHRINK_FROM) / SHRINK_FRAMES) as usize] = stats.triangles;
    }
}

#[allow(clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    ready: Option<Res<Ready>>,
    named: Query<(&Name, Option<&DrawWithin>, Option<&Children>, Has<Mesh3d>)>,
    reeds: Query<Has<OutOfDrawRange>, With<Reed>>,
    skins: Query<(), With<Skin>>,
    parts: Query<(&Part, Has<OutOfDrawRange>)>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() || ready.is_none() {
        return;
    }
    let mut t = Checks::new();
    let find = |name: &str| named.iter().find(|(n, ..)| n.as_str() == name);
    let within = |name: &str| find(name).and_then(|(_, within, ..)| within.copied());
    // One mesh on the object itself, the others on its children.
    let pieces = |name: &str| {
        find(name).map_or(0, |(_, _, children, has_mesh)| {
            has_mesh as usize + children.map_or(0, |children| children.len())
        })
    };

    println!("triangles drawn from the start of the flight, looking along the ground:");
    println!("  pieces    without   with a draw distance of {RADIUS} m");
    for ((_, cell), [without, with]) in GROUNDS.iter().zip(story.measured) {
        println!("  {cell:>4} m   {without:>7}   {with:>7}");
    }
    println!(
        "in flight: {} to {} triangles a frame, {} to {} meshes in range; left out at most: {} shadows, {} emitters, {} posts, {} billboards",
        story.triangles.0,
        story.triangles.1,
        story.drawn.0,
        story.drawn.1,
        story.most_left_out[0],
        story.most_left_out[1],
        story.most_left_out[2],
        story.most_left_out[3],
    );

    t.check(
        "the converter cut the ground into 64, 256 and 1,024 pieces, and left one whole",
        [
            pieces("Ground0"),
            pieces("Ground64"),
            pieces("Ground32"),
            pieces("Ground16"),
        ] == [1, 64, 256, 1024],
    );
    t.check(
        "small objects of the level stayed whole",
        pieces("Tower") == 1 && pieces("Pebble1") == 1 && pieces("Beacon") == 1,
    );
    t.check(
        "the Blender property sets the distance: tower 400 m with its radius, pebbles 15 m, beacon always",
        within("Tower") == Some(DrawWithin::new(400.0).with_radius(20.0))
            && within("Pebble3") == Some(DrawWithin::new(15.0))
            && within("Beacon") == Some(DrawWithin::ALWAYS)
            && within("Ground32").is_none(),
    );
    let m = story.measured;
    t.check(
        "the whole ground is one piece: drawn whole with the distance on, the camera standing on it",
        m[0][0] >= 8192 && m[0][1] >= 8192 && !story.whole_marked,
    );
    t.check(
        "in pieces, the draw distance leaves most of the ground's triangles out",
        (1..4).all(|ground| m[ground][1] * 2 < m[ground][0]),
    );
    t.check(
        "the smaller the pieces, the fewer triangles are drawn",
        m[0][1] > m[1][1] && m[1][1] > m[2][1] && m[2][1] > m[3][1],
    );
    t.check(
        "without a draw distance the pieces cost no more triangles than the whole",
        (1..4).all(|ground| m[ground][0] <= m[0][0]),
    );
    t.check(
        "in flight, every mesh out of its range is marked and every mesh in range is not",
        story.flight_frames > 700 && story.wrong_meshes == 0,
    );
    t.check(
        "nothing out of range is drawn: the frame's triangles fit in what is in range",
        story.over_drawn == 0,
    );
    t.check(
        "the piece of ground under the camera is always drawn",
        story.no_ground == 0,
    );
    t.check(
        "triangles drawn stay about the same all the way across the ground",
        story.triangles.0 > 300 && story.triangles.1 < story.triangles.0 * 2,
    );
    t.check(
        "each post of the Instances is kept or left out by itself",
        story.wrong_posts == 0 && story.most_left_out[2] >= 70,
    );
    t.check(
        "billboards out of range are marked and left out",
        story.wrong_billboards == 0 && story.most_left_out[3] >= 10,
    );
    t.check(
        "shadows and particles out of range are left out",
        story.most_left_out[0] >= 2 && story.most_left_out[1] == 1,
    );
    t.check(
        "a mover goes on moving while it is not drawn",
        story.moved_unseen > 500,
    );
    t.check(
        "and comes back where its rule puts it",
        story.returns >= 3 && story.good_returns == story.returns,
    );
    t.check(
        "the reed's animation and bones go on while it is not drawn",
        story.played_unseen > 400 && story.turned_unseen > 400,
    );
    t.check(
        "its skin rested meanwhile, and is back now that it is in range",
        story.resting == 1
            && story.reed_seen > 50
            && reeds.single().is_ok_and(|marked| !marked)
            && skins.iter().len() == 1,
    );
    t.check(
        "hovering at the edge changes nothing: out stays out, one step nearer comes in, in stays in",
        story.hover_changes == [0, 1, 0],
    );
    t.check(
        "a farther, a nearer and an unlimited distance of an entity's own all hold",
        !story.always_marked
            && parts.iter().all(|(part, marked)| match part {
                // From the end of the line: 194 m, 192 m and 50 m away.
                Part::Far | Part::Near => marked,
                Part::Always => !marked,
                _ => true,
            }),
    );
    t.check(
        "what the game hid stayed hidden when it came into range",
        story.hidden_marks == (true, true),
    );
    t.check(
        "taking the game's Hidden off shows the crate in range, and not the one out of range",
        story.hidden.1 == story.hidden.0 + 12,
    );
    t.check(
        "triangles fall as the distance shrinks",
        story.shrunk[0] > story.shrunk[1] && story.shrunk[1] > story.shrunk[2],
    );
    t.report();
}
