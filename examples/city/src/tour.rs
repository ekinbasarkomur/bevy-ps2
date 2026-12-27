//! The tour, and the checks.
//!
//! A script takes the player east along the long street, quickly (50 m a second, so
//! that the test is short), and stops four times. On the way it notes what the three
//! distances did; when it is over, the checks look at the notes.
//!
//! 1. **The start** (x = 0). A bin 48 m ahead does not exist yet: a bin is spawned
//!    within 40 m. The orange bin in the square, 80 m ahead, does: its marker says 90.
//! 2. **The square** (x = 96). The round hall shows its finest version.
//! 3. **The corner** (x = 215). The draw distance is switched off and on, and the
//!    ground changes its pieces, with the triangles counted each time. Then the
//!    script waits for a car it overtook: the car kept driving while it was too far
//!    to draw, and comes back into sight where the clock says it must be.
//! 4. **The end** (x = 310). The first tiles have been unloaded; the tower that was a
//!    coarse box from the start is in its finest version.
//!
//! The notes are taken in `First`: what the last frame drew, the marks the draw
//! distance left and where everything was then all belong to the same frame there.
use crate::kinds::{Bin, Building, Car, Glow, GlowTexture, Ground, Pedestrian, Player};
use crate::{Counts, DRAW, PIECES, SLACK, START, START_SETTINGS, Settings, with};
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryFilter;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Billboard, Camera3d, Color, Display, DrawDistanceStats, DrawWithin, FrameStats, Hidden, Lod,
    Mesh, Mesh3d, Meshes, MoveIntent, MoveRelativeTo, OutOfDrawRange, PieceDespawned, PieceSpawned,
    Scenes, Sprite, TileCoord, TileLoaded, TileUnloaded, Tiles, View,
};
use bevy_time::{Time, Virtual};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Story>()
        .add_message::<TileLoaded>()
        .add_message::<TileUnloaded>()
        .add_message::<PieceSpawned>()
        .add_message::<PieceDespawned>()
        .add_systems(Update, tour.after(crate::arrive).before(crate::apply))
        .add_systems(First, (note, hidden_behind, checks).chain());
}

// -- The script ----------------------------------------------------------------------------
/// How fast the script takes the player along, in metres a second.
const TOUR_SPEED: f32 = 50.0;
/// The frame by which the tour must be over: if it is not, the checks say so.
const LAST_FRAME: u32 = 1500;

/// What happens at a place of the route.
enum Stop {
    /// Nothing: on to the next.
    Pass,
    /// Stands for so many seconds.
    Look(f32),
    /// The same, and then with the clock standing until the world round the player is in:
    /// a console that reads through the network takes seconds.
    Load(f32),
    /// Counts the triangles with each of [`MEASURES`].
    Measure,
    /// Waits for a car that was lost from sight to come back.
    Car,
}

/// Where to (x and z), and what happens there.
const ROUTE: [(f32, f32, Stop); 8] = [
    (START.x, START.z, Stop::Load(0.6)),
    (88.0, 5.0, Stop::Pass),
    (96.0, 18.0, Stop::Look(0.4)),
    (106.0, 5.0, Stop::Pass),
    // (Until the camera has come to rest behind the player.)
    (215.0, 5.0, Stop::Look(1.5)),
    (215.0, 5.0, Stop::Measure),
    (215.0, 5.0, Stop::Car),
    (310.0, 5.0, Stop::Look(0.4)),
];

/// Which of [`DRAW`] is "off".
const OFF: usize = DRAW.len() - 1;
/// The settings the triangles are counted with at the corner. (The numbers are the
/// places in `DRAW` and `PIECES`.)
const MEASURES: [Settings; 8] = [
    with(OFF, 1, true), // no draw distance, pieces of 32 m
    with(2, 1, true),   // 80 m, 32 m: what the game starts with
    with(2, 1, false),  // the same without fog
    with(2, 0, true),   // 80 m, pieces of 64 m
    with(2, 2, true),   // 80 m, pieces of 16 m
    with(1, 1, true),   // 60 m
    with(3, 1, true),   // 120 m
    with(0, 1, true),   // 40 m
];

/// One count at the corner.
#[derive(Clone, Copy, Default, Debug)]
struct Measured {
    triangles: u32,
    drawn: u32,
    too_far: u32,
}

/// The script: the player goes from place to place of [`ROUTE`]. It writes the same
/// `MoveIntent` the controller does.
#[allow(clippy::too_many_arguments)]
fn tour(
    mut commands: Commands,
    time: Res<Time>,
    stats: Res<FrameStats>,
    counts: Res<Counts>,
    tiles: Res<Tiles>,
    mut clock: ResMut<Time<Virtual>>,
    glow: Res<GlowTexture>,
    mut story: ResMut<Story>,
    mut settings: ResMut<Settings>,
    mut players: Query<(Entity, &mut Player, &mut MoveIntent, &Transform)>,
    cameras: Query<Entity, With<Camera3d>>,
) {
    if story.done.is_some() || !bevy_ps2::self_play() || cfg!(feature = "shots") {
        return;
    }
    let now = time.elapsed_secs();
    let Ok((entity, mut player, mut intent, at)) = players.single_mut() else {
        // The first tile is not in yet. The game's clock waits for a slow device, here and
        // at the first stop, as behind a loading screen: the cars, which go by it, are
        // then where they are on a machine that loads fast.
        if now >= 0.1 {
            clock.pause();
        }
        return;
    };
    if story.started.is_none() {
        story.started = Some(stats.frame);
        clock.unpause();
        (story.arrived, story.since) = (true, now);
        player.scripted = true;
        story.own_speed = intent.run_speed;
        intent.run_speed = TOUR_SPEED;
        // The script says where to in the world's own directions.
        commands.entity(entity).remove::<MoveRelativeTo>();
        // For the report only: a 2D picture off the right side of the screen, to see
        // whether it is counted as drawn.
        commands.spawn((
            Sprite {
                texture: glow.0,
                size: Vec2::splat(16.0),
                region: None,
                tint: Color(255, 255, 255),
                opacity: 255,
            },
            Transform::from_xyz(2000.0, 0.0, 0.0),
        ));
    }
    story.quiet = if tiles.busy() { 0 } else { story.quiet + 1 };
    let Some((x, z, stop)) = ROUTE.get(story.stop) else {
        // Over: the player is the controller's again.
        story.done = Some(stats.frame);
        player.scripted = false;
        intent.stop();
        intent.run_speed = story.own_speed;
        if let Ok(camera) = cameras.single() {
            commands.entity(entity).insert(MoveRelativeTo(camera));
        }
        return;
    };
    if !story.arrived {
        intent.run = true;
        // (One step at this speed is 1 m: nearer than that is there.)
        if intent.head_for(at.translation, Vec3::new(*x, 0.0, *z)) > 1.2 {
            return;
        }
        if matches!(stop, Stop::Pass) {
            story.stop += 1;
            return;
        }
        intent.stop();
        (story.arrived, story.since, story.phase) = (true, now, 0);
    }
    let waited = now - story.since;
    let over = match stop {
        Stop::Pass => true,
        Stop::Look(seconds) => waited >= *seconds,
        Stop::Load(seconds) => {
            // (A tile that has just come in asks for its props a frame later.)
            let ready = waited >= *seconds && story.quiet >= 5;
            match waited >= *seconds && !ready {
                true => clock.pause(),
                false => clock.unpause(),
            }
            ready
        }
        Stop::Measure => {
            // The game's clock stands still meanwhile, so that every count is of the
            // same view and the same world: a piece of ground at the edge would come and
            // go with the camera, and a pedestrian walk out of range.
            let done = measure(&mut story, &mut settings, &counts);
            if done {
                clock.unpause();
            } else if !clock.is_paused() {
                clock.pause();
            }
            done
        }
        Stop::Car => story.car_back.is_some() || waited >= 5.0,
    };
    if over {
        if !matches!(stop, Stop::Car) {
            // Before going on: how much of what is drawn here is behind a building?
            story.look_behind = Some((story.stop, true));
        }
        story.stop += 1;
        story.arrived = false;
    }
}

/// Counts the triangles with one of [`MEASURES`] after another; true when all are
/// done. Each is come to from "off", so that every count starts from the same place:
/// a thing in the slack round the distance stays as it was, drawn.
fn measure(story: &mut Story, settings: &mut Settings, counts: &Counts) -> bool {
    let Some(wanted) = MEASURES.get(story.measure) else {
        *settings = START_SETTINGS;
        return true;
    };
    match story.phase {
        // (While the draw distance is off for the first count: look behind the
        // buildings without it too.)
        5 if story.measure == 0 => story.look_behind = Some((story.stop, false)),
        0 => *settings = with(OFF, wanted.pieces, wanted.fog),
        2 => *settings = *wanted,
        // (Four frames later: the count on screen is of the frame before the last.)
        6 => {
            story.measured[story.measure] = Measured {
                triangles: counts.triangles,
                drawn: counts.drawn,
                too_far: counts.too_far,
            };
            story.measure += 1;
            story.phase = 0;
            return false;
        }
        _ => {}
    }
    story.phase += 1;
    false
}

// -- The notes -------------------------------------------------------------------------------
/// What happened to one bin.
#[derive(Default, Debug)]
struct BinStory {
    /// Whether it existed when the tour began.
    at_start: Option<bool>,
    /// Its own draw distance, as its `DrawWithin` has it.
    within: f32,
    /// How far the player was when it was first there, and when it was gone again.
    spawned_at: Option<f32>,
    gone_at: Option<f32>,
    /// Frames it was there without being drawn, before it first was.
    undrawn_frames: u32,
    /// How far the camera was when it was first drawn.
    drawn_at: Option<f32>,
}

/// One car, followed.
struct Track {
    car: Entity,
    /// Whether it has been drawn at all.
    seen: bool,
    /// Whether it was too far to draw in the last frame, and how far it has driven
    /// since it last was drawn.
    out: bool,
    unseen: f32,
    last: Vec3,
}

/// A car that was drawn, went out of range and came back.
#[derive(Clone, Copy, Debug)]
struct CarBack {
    /// Metres it drove unseen.
    unseen: f32,
    /// Metres between where it is and where the clock says it must be.
    off: f32,
    /// How far from the camera it came back.
    far: f32,
}

/// What was drawn at a stop, and how much of it was behind buildings.
#[derive(Clone, Copy, Debug)]
struct Behind {
    stop: usize,
    /// Whether the draw distance was on.
    limited: bool,
    meshes: u32,
    triangles: u32,
    hidden_meshes: u32,
    hidden_triangles: u32,
}

/// Everything the tour has noted.
#[derive(Resource, Default)]
pub(crate) struct Story {
    /// The frames the tour began and ended.
    started: Option<u32>,
    done: Option<u32>,
    /// The place of [`ROUTE`] the player is going to or standing at, and since when.
    stop: usize,
    arrived: bool,
    since: f32,
    own_speed: f32,
    /// The counting at the corner.
    measure: usize,
    phase: u32,
    measured: [Measured; MEASURES.len()],
    /// A stop to look behind the buildings at, in the next frame.
    look_behind: Option<(usize, bool)>,
    behind: Vec<Behind>,
    // The tiles.
    tiles_in: u32,
    tiles_out: u32,
    spawned: u32,
    despawned: u32,
    /// Frames in a row without anything being loaded.
    quiet: u32,
    noted_start: bool,
    far_tile_at_start: bool,
    first_tile_at_end: Option<bool>,
    // The bins: the one by itself, the square's orange one and the plain one beside it.
    watched: BinStory,
    square: BinStory,
    plain: BinStory,
    // The buildings: each version the two towers and the hall showed, with the
    // distance at which it came (from the player for a tower, from the camera for
    // the hall).
    tower: Vec<(usize, f32)>,
    other_tower: Vec<(usize, f32)>,
    hall: Vec<(usize, f32)>,
    /// Buildings with a `Lod` looked at, and those at a level their distance forbids.
    lods_checked: u32,
    lods_wrong: u32,
    /// Things with a draw distance of their own looked at, and those drawn or left
    /// out against it.
    limits_checked: u32,
    limits_wrong: u32,
    /// The draw distances set in code, as found: a lamp's glow and a pedestrian.
    glow_within: f32,
    walker_within: f32,
    // The cars.
    tracks: Vec<Track>,
    car_back: Option<CarBack>,
    cars_checked: u32,
    car_off_most: f32,
    unseen_most: f32,
    cars_unseen_most: u32,
    // Out of view: frames in which this example's own count of the meshes outside the
    // camera's view was the engine's, and was not; the most of each sort at once.
    view_same: u32,
    view_differs: u32,
    pieces_out_most: u32,
    others_out_most: u32,
    /// Glows off the sides of the screen (in range, in front of the camera), summed
    /// over the frames, and the frames in which the engine's count of billboards
    /// drawn was not the number on the screen.
    glows_off_side: u32,
    glows_on_screen: u32,
    glow_count_differs: u32,
    glows_too_far_most: u32,
    /// What the engine counted as 2D sprites, with one, off the screen.
    sprites_counted: u32,
    walkers_most: u32,
    resting_most: u32,
    reported: bool,
}

impl Story {
    /// Whether the script has the player (and the settings) just now.
    pub(crate) fn scripted(&self) -> bool {
        self.started.is_some() && self.done.is_none()
    }
}

/// The camera, as the renderer's view test has it.
struct Lens {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    zoom: Vec2,
    near: f32,
    far: f32,
    half: Vec2,
}

impl Lens {
    fn new(view: &View, display: &Display) -> Lens {
        let (eye, lens) = (view.eye(), view.lens());
        let zoom = 1.0 / bevy_math::ops::tan(lens.fov_degrees.to_radians() / 2.0);
        Lens {
            eye: eye.translation,
            right: eye.rotation * Vec3::X,
            up: eye.rotation * Vec3::Y,
            forward: eye.rotation * Vec3::NEG_Z,
            zoom: Vec2::new(zoom / display.aspect().ratio(), zoom),
            near: lens.near,
            far: lens.far,
            half: view.half_size(),
        }
    }

    /// A point as the camera has it: across and up (scaled so that the edge of the
    /// screen is where they equal the depth), and the depth.
    fn clip(&self, point: Vec3) -> Vec3 {
        let from_eye = point - self.eye;
        Vec3::new(
            from_eye.dot(self.right) * self.zoom.x,
            from_eye.dot(self.up) * self.zoom.y,
            from_eye.dot(self.forward),
        )
    }

    /// Whether a ball may be in view: the renderer's own test, which leaves a mesh out
    /// before any of its triangles is looked at.
    fn sees(&self, centre: Vec3, radius: f32) -> bool {
        let at = self.clip(centre);
        at.z + radius > self.near
            && at.z - radius < self.far
            && at.x.abs() - radius * self.zoom.x < at.z + radius
            && at.y.abs() - radius * self.zoom.y < at.z + radius
    }

    /// A billboard of `size` metres at `point`: `None` if the engine does not place
    /// it (nearer than near, farther than far), else whether any of it is on screen.
    fn billboard(&self, point: Vec3, size: Vec2) -> Option<bool> {
        let at = self.clip(point);
        if at.z < self.near || at.z > self.far {
            return None;
        }
        let middle = Vec2::new(at.x, at.y) / at.z * self.half;
        let reach = size / 2.0 * self.zoom / at.z * self.half;
        Some(middle.x.abs() - reach.x < self.half.x && middle.y.abs() - reach.y < self.half.y)
    }
}

/// The ball round a mesh where its entity is: the middle and the radius.
fn ball(at: &GlobalTransform, mesh: &Mesh) -> (Vec3, f32) {
    let (centre, radius) = mesh.ball();
    let place = at.affine();
    let scale = place
        .matrix3
        .x_axis
        .length_squared()
        .max(place.matrix3.y_axis.length_squared())
        .max(place.matrix3.z_axis.length_squared());
    (
        place.transform_point3(centre),
        radius * ps2_rt::float::sqrt(scale),
    )
}

/// Whether an entity, or anything it is under, has a mark.
pub(crate) fn marked<F: QueryFilter>(
    entity: Entity,
    parents: &Query<&ChildOf>,
    marks: &Query<(), F>,
) -> bool {
    marks.contains(entity)
        || parents
            .iter_ancestors(entity)
            .any(|above| marks.contains(above))
}

fn near(a: Vec3, x: f32, z: f32) -> bool {
    (a.x - x).abs() < 2.0 && (a.z - z).abs() < 2.0
}

/// Notes one frame of a bin's life: `found` is its own draw distance and whether it
/// is too far to draw, if it exists.
fn note_bin(story: &mut BinStory, found: Option<(f32, bool)>, from_player: f32, from_eye: f32) {
    match found {
        Some((within, out)) => {
            story.within = within;
            story.spawned_at.get_or_insert(from_player);
            if story.drawn_at.is_none() {
                if out {
                    story.undrawn_frames += 1;
                } else {
                    story.drawn_at = Some(from_eye);
                }
            }
        }
        None if story.spawned_at.is_some() => {
            story.gone_at.get_or_insert(from_player);
        }
        None => {}
    }
}

/// Pushes a version a building shows, if it is not the last one noted.
fn note_version(seen: &mut Vec<(usize, f32)>, version: usize, far: f32) {
    if seen.last().is_none_or(|last| last.0 != version) {
        seen.push((version, far));
    }
}

/// Where the bins and buildings the notes are about stand (x and z).
const WATCHED_BIN: (f32, f32) = (48.0, 7.0);
const SQUARE_BIN: (f32, f32) = (80.0, 11.0);
const PLAIN_BIN: (f32, f32) = (76.0, 11.0);
const HALL: (f32, f32) = (96.0, 32.0);
const TOWER: (f32, f32) = (288.0, -32.0);
const OTHER_TOWER: (f32, f32) = (352.0, 32.0);
/// Where the blocks and the hall change version, in metres (as `make-city.py` has it).
const LOD_AT: [f32; 2] = [27.0, 53.0];

type Things<'w, 's> = (
    Query<'w, 's, &'static Transform, With<Player>>,
    Query<
        'w,
        's,
        (
            &'static GlobalTransform,
            &'static DrawWithin,
            Has<OutOfDrawRange>,
        ),
        With<Bin>,
    >,
    Query<
        'w,
        's,
        (
            &'static GlobalTransform,
            &'static Building,
            Option<&'static Lod>,
        ),
    >,
    Query<
        'w,
        's,
        (
            Entity,
            &'static Car,
            &'static Transform,
            &'static GlobalTransform,
            Has<OutOfDrawRange>,
        ),
    >,
    Query<
        'w,
        's,
        (
            &'static GlobalTransform,
            &'static DrawWithin,
            Has<OutOfDrawRange>,
            Has<Glow>,
            Has<Pedestrian>,
        ),
    >,
);

type Drawn<'w, 's> = (
    Query<'w, 's, (Entity, &'static GlobalTransform, &'static Mesh3d)>,
    Query<'w, 's, &'static ChildOf>,
    Query<'w, 's, (), With<Hidden>>,
    Query<'w, 's, (), With<OutOfDrawRange>>,
    Query<'w, 's, (), With<Ground>>,
    Query<
        'w,
        's,
        (
            &'static GlobalTransform,
            &'static Billboard,
            Has<OutOfDrawRange>,
        ),
        With<Glow>,
    >,
);

/// Notes what the frame before showed and did.
#[allow(clippy::too_many_arguments)]
fn note(
    time: Res<Time>,
    stats: Res<FrameStats>,
    counts: Res<Counts>,
    tiles: Res<Tiles>,
    meshes: Res<Meshes>,
    display: Res<Display>,
    view: Option<Res<View>>,
    left_out: Option<Res<DrawDistanceStats>>,
    mut story: ResMut<Story>,
    mut messages: (
        MessageReader<TileLoaded>,
        MessageReader<TileUnloaded>,
        MessageReader<PieceSpawned>,
        MessageReader<PieceDespawned>,
    ),
    (players, bins, buildings, cars, limited): Things,
    (shown, parents, hidden, too_far, grounds, glows): Drawn,
) {
    let story = &mut *story;
    story.tiles_in += messages.0.read().count() as u32;
    story.tiles_out += messages.1.read().count() as u32;
    story.spawned += messages.2.read().count() as u32;
    story.despawned += messages.3.read().count() as u32;
    let (Some(view), Ok(player)) = (view, players.single()) else {
        return;
    };
    if story.started.is_none() {
        return;
    }
    if story.done.is_some() {
        // The end: is the tile the tour began on still in memory?
        story
            .first_tile_at_end
            .get_or_insert(tiles.is_loaded(TileCoord::new(0, 0)));
        return;
    }
    let lens = Lens::new(&view, &display);
    let (feet, eye) = (player.translation, lens.eye);

    // The bins, found by where they stand.
    let bin_at = |(x, z): (f32, f32)| {
        bins.iter()
            .find(|(at, ..)| near(at.translation(), x, z))
            .map(|(at, within, out)| (within.distance, out, at.translation()))
    };
    for (place, bin) in [
        (WATCHED_BIN, &mut story.watched),
        (SQUARE_BIN, &mut story.square),
        (PLAIN_BIN, &mut story.plain),
    ] {
        let found = bin_at(place);
        let there = Vec3::new(place.0, 0.0, place.1);
        note_bin(
            bin,
            found.map(|(within, out, _)| (within, out)),
            (there - feet).length(),
            (there - eye).length(),
        );
        // When the script leaves the first stop: was the bin there at the start?
        if story.stop >= 1 {
            bin.at_start.get_or_insert(found.is_some());
        }
    }
    if story.stop >= 1 && !story.noted_start {
        story.noted_start = true;
        story.far_tile_at_start = tiles.is_loaded(TileCoord::new(3, 0));
    }

    // The buildings: which version each of the three shows, and whether every block
    // is at a version its distance allows.
    for (at, building, lod) in &buildings {
        let here = at.translation();
        let from_eye = (here - eye).length();
        match lod {
            Some(lod) => {
                if near(here, HALL.0, HALL.1) {
                    note_version(&mut story.hall, lod.level(), from_eye);
                }
                let slack = |metres: f32| metres * lod.hysteresis + 2.0;
                let right = match lod.level() {
                    0 => from_eye <= LOD_AT[0] + slack(LOD_AT[0]),
                    1 => {
                        from_eye >= LOD_AT[0] - slack(LOD_AT[0])
                            && from_eye <= LOD_AT[1] + slack(LOD_AT[1])
                    }
                    _ => from_eye >= LOD_AT[1] - slack(LOD_AT[1]),
                };
                story.lods_checked += 1;
                story.lods_wrong += !right as u32;
            }
            None => {
                let from_player = (here - feet).length();
                if near(here, TOWER.0, TOWER.1) {
                    note_version(&mut story.tower, building.detail, from_player);
                } else if near(here, OTHER_TOWER.0, OTHER_TOWER.1) {
                    note_version(&mut story.other_tower, building.detail, from_player);
                }
            }
        }
    }

    // Everything with a draw distance of its own, however it was set: left out
    // beyond it and drawn within it? (3 m of leeway: things are not points, and move.)
    for (at, within, out, glow, walker) in &limited {
        if glow {
            story.glow_within = within.distance;
        }
        if walker {
            story.walker_within = within.distance;
        }
        if !within.distance.is_finite() {
            continue;
        }
        let far = (at.translation() - eye).length();
        let slack = within.distance * SLACK + within.radius + 3.0;
        story.limits_checked += 1;
        story.limits_wrong += ((out && far < within.distance - slack)
            || (!out && far > within.distance + slack)) as u32;
    }

    // The cars: each is where the clock says, drawn or not; and the first that is
    // drawn again after having been too far is noted.
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    for (entity, car, local, world, out) in &cars {
        let here = world.translation();
        // (The clock may have moved on since the car was put there: either reading.)
        let off = (car.place(now).0 - local.translation)
            .length()
            .min((car.place(now - step).0 - local.translation).length());
        story.cars_checked += 1;
        story.car_off_most = story.car_off_most.max(off);
        let Some(track) = story.tracks.iter_mut().find(|track| track.car == entity) else {
            story.tracks.push(Track {
                car: entity,
                seen: !out,
                out,
                unseen: 0.0,
                last: here,
            });
            continue;
        };
        if out {
            track.unseen += (here - track.last).length();
            story.unseen_most = story.unseen_most.max(track.unseen);
        } else {
            if track.out && track.seen && story.car_back.is_none() {
                story.car_back = Some(CarBack {
                    unseen: track.unseen,
                    off,
                    far: (here - eye).length(),
                });
            }
            (track.seen, track.unseen) = (true, 0.0);
        }
        (track.out, track.last) = (out, here);
    }
    story.cars_unseen_most = story.cars_unseen_most.max(counts.cars_unseen);
    story.walkers_most = story.walkers_most.max(counts.walkers);
    story.resting_most = story.resting_most.max(counts.resting);

    // Out of view: this example's own count of the meshes whose ball is outside the
    // camera's view, against the engine's.
    let (mut pieces_out, mut others_out) = (0, 0);
    for (entity, at, mesh) in &shown {
        if marked(entity, &parents, &hidden) || too_far.contains(entity) {
            continue;
        }
        let Some(mesh) = meshes.get(mesh.mesh) else {
            continue;
        };
        let (centre, radius) = ball(at, mesh);
        if !lens.sees(centre, radius) {
            // A piece of the ground is the ground's object or a child of it.
            if marked(entity, &parents, &grounds) {
                pieces_out += 1;
            } else {
                others_out += 1;
            }
        }
    }
    if pieces_out + others_out == stats.profile.culled_meshes {
        story.view_same += 1;
    } else {
        story.view_differs += 1;
    }
    story.pieces_out_most = story.pieces_out_most.max(pieces_out);
    story.others_out_most = story.others_out_most.max(others_out);

    // The lamps' glows: billboards. How many are off the sides of the screen, and
    // does the engine count those as drawn?
    let (mut on_screen, mut off_side) = (0, 0);
    for (at, billboard, out) in &glows {
        if out {
            continue;
        }
        let place = at.affine();
        let scale = Vec2::new(place.matrix3.x_axis.length(), place.matrix3.y_axis.length());
        match lens.billboard(at.translation(), billboard.size * scale) {
            Some(true) => on_screen += 1,
            Some(false) => off_side += 1,
            None => {}
        }
    }
    story.glows_on_screen += on_screen;
    story.glows_off_side += off_side;
    story.glow_count_differs += (stats.billboards != on_screen) as u32;
    story.glows_too_far_most = story
        .glows_too_far_most
        .max(left_out.map_or(0, |left_out| left_out.billboards));
    story.sprites_counted = stats.sprites;
}

/// For the later work on occluders, at each stop: of the meshes drawn, how many are
/// behind buildings altogether? A mesh counts as hidden if five lines from the camera
/// (to the middle of its ball and to four points of its rim) all meet a building's
/// collision box before they reach the ball. An estimate, on the generous side: five
/// lines are not the whole ball.
#[allow(clippy::too_many_arguments)]
fn hidden_behind(
    mut story: ResMut<Story>,
    tiles: Res<Tiles>,
    scenes: Res<Scenes>,
    meshes: Res<Meshes>,
    display: Res<Display>,
    view: Option<Res<View>>,
    (shown, parents, hidden, too_far, ..): Drawn,
) {
    let (Some((stop, limited)), Some(view)) = (story.look_behind.take(), view) else {
        return;
    };
    let lens = Lens::new(&view, &display);
    let walls = tiles.collision(&scenes);
    let mut found = Behind {
        stop,
        limited,
        meshes: 0,
        triangles: 0,
        hidden_meshes: 0,
        hidden_triangles: 0,
    };
    for (entity, at, mesh) in &shown {
        if marked(entity, &parents, &hidden) || too_far.contains(entity) {
            continue;
        }
        let Some(mesh) = meshes.get(mesh.mesh) else {
            continue;
        };
        let (centre, radius) = ball(at, mesh);
        if !lens.sees(centre, radius) {
            continue;
        }
        let triangles = mesh.triangle_count() as u32;
        found.meshes += 1;
        found.triangles += triangles;
        let to = centre - lens.eye;
        // How far a line goes before it reaches the ball at all.
        let clear = to.length() - radius;
        if clear <= 0.0 {
            continue;
        }
        let side = to.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(to).normalize_or(Vec3::Y);
        let all_meet_a_wall = [Vec3::ZERO, side, -side, up, -up].iter().all(|rim| {
            // (Not below the ground: the ground hides nothing here.)
            let mut point = centre + *rim * radius;
            point.y = point.y.max(0.3);
            walls.ray(lens.eye, point - lens.eye, clear).is_some()
        });
        if all_meet_a_wall {
            found.hidden_meshes += 1;
            found.hidden_triangles += triangles;
        }
    }
    story.behind.push(found);
}

// -- The checks ------------------------------------------------------------------------------
/// With the draw distance at 80 m, at the corner, no more than this share of the
/// triangles drawn without it may be drawn. (Measured: 1,170 of 2,875, which is 0.41.)
const SHARE_AT_80: f32 = 0.5;

/// A number made of all the numbers given: the same in every run, if they are.
fn digest(numbers: &[u32]) -> u32 {
    numbers.iter().fold(0x811c_9dc5, |sum, number| {
        (sum ^ number).wrapping_mul(0x0100_0193)
    })
}

fn checks(
    stats: Res<FrameStats>,
    counts: Res<Counts>,
    tiles: Res<Tiles>,
    mut story: ResMut<Story>,
) {
    if story.reported || !bevy_ps2::self_play() || cfg!(feature = "shots") {
        return;
    }
    // Five frames after the tour, or at the last frame allowed.
    let over = story.done.is_some_and(|done| stats.frame >= done + 5);
    if !over && stats.frame < LAST_FRAME {
        return;
    }
    story.reported = true;
    let s = &*story;
    let world = tiles.stats();
    let m = &s.measured;
    println!(
        "the tour: frames {:?} to {:?}; tiles in {} out {}; objects spawned {} despawned {}",
        s.started, s.done, s.tiles_in, s.tiles_out, s.spawned, s.despawned
    );
    for (name, bin) in [
        ("the bin by itself", &s.watched),
        ("the square's orange bin", &s.square),
        ("the square's plain bin", &s.plain),
    ] {
        println!(
            "{name}: there at the start {:?}; spawned with the player {:.1} m away; {} frames there and not drawn; first drawn {:.1} m from the camera (its distance: {} m); gone again at {:.1} m",
            bin.at_start,
            bin.spawned_at.unwrap_or(-1.0),
            bin.undrawn_frames,
            bin.drawn_at.unwrap_or(-1.0),
            bin.within,
            bin.gone_at.unwrap_or(-1.0)
        );
    }
    println!(
        "versions shown (version, metres): the tower {:?}; the other tower {:?}; the hall {:?}",
        s.tower, s.other_tower, s.hall
    );
    println!(
        "blocks and hall looked at {} times, {} at a wrong version; things with their own draw distance {} times, {} wrong; a glow's is {} m, a pedestrian's {} m",
        s.lods_checked,
        s.lods_wrong,
        s.limits_checked,
        s.limits_wrong,
        s.glow_within,
        s.walker_within
    );
    println!(
        "cars: {:?}; looked at {} times, at most {:.3} m from where the clock says; the longest drive unseen {:.1} m; {} unseen at once",
        s.car_back, s.cars_checked, s.car_off_most, s.unseen_most, s.cars_unseen_most
    );
    for (settings, measured) in MEASURES.iter().zip(m) {
        println!(
            "at the corner, draw distance {:>3} m, pieces of {:>2} m, fog {:<5}: {:>5} triangles, {:>3} meshes drawn, {:>3} too far",
            DRAW[settings.draw],
            PIECES[settings.pieces],
            settings.fog,
            measured.triangles,
            measured.drawn,
            measured.too_far
        );
    }
    println!(
        "out of view: this example's count was the engine's in {} frames and not in {}; most at once: {} pieces of the ground, {} other meshes",
        s.view_same, s.view_differs, s.pieces_out_most, s.others_out_most
    );
    println!(
        "billboards (summed over the frames): {} on screen, {} off its sides; the engine's count of billboards drawn was not the number on screen in {} frames; most left out by distance at once {}",
        s.glows_on_screen, s.glows_off_side, s.glow_count_differs, s.glows_too_far_most
    );
    println!(
        "2D: with one sprite, off the right side of the screen, the engine counts {} sprites",
        s.sprites_counted
    );
    for b in &s.behind {
        println!(
            "behind buildings at stop {}, draw distance {}: {} of {} meshes, {} of {} triangles",
            b.stop,
            if b.limited { "on" } else { "off" },
            b.hidden_meshes,
            b.meshes,
            b.hidden_triangles,
            b.triangles
        );
    }
    println!(
        "pedestrians: {} at once at most, {} resting at once at most",
        s.walkers_most, s.resting_most
    );
    println!(
        "memory: tiles {} B of heap and {} KB of textures (may: {} KB, {} KB); prop files {} at most, {} B of heap and {} KB of textures (may: {}, {} KB, {} KB); over budget {}, errors {}, waits {}",
        world.tile_heap,
        world.tile_video_kb,
        crate::TILE_HEAP_KB,
        crate::TILE_VIDEO_KB,
        world.most_props,
        world.prop_heap,
        world.prop_video_kb,
        crate::PROP_FILES,
        crate::PROP_HEAP_KB,
        crate::PROP_VIDEO_KB,
        world.over_budget,
        world.errors,
        world.waits
    );
    println!("at the end: {:?}", *counts);
    // Whole numbers only: two runs on the same machine must print the same number.
    let mut numbers: Vec<u32> = m
        .iter()
        .flat_map(|m| [m.triangles, m.drawn, m.too_far])
        .collect();
    numbers.extend(
        s.behind
            .iter()
            .flat_map(|b| [b.meshes, b.triangles, b.hidden_meshes, b.hidden_triangles]),
    );
    numbers.extend([
        s.tiles_in,
        s.tiles_out,
        s.spawned,
        s.despawned,
        s.done.unwrap_or(0),
    ]);
    numbers.extend([
        s.lods_checked,
        s.limits_checked,
        s.cars_checked,
        s.view_same,
    ]);
    numbers.extend([
        s.glows_on_screen,
        s.glows_off_side,
        counts.alive,
        counts.triangles,
    ]);
    println!("all of it as one number: {:#010x}", digest(&numbers));

    let mut t = Checks::new();
    t.check("the tour was finished", s.done.is_some());
    // The load radius: tiles come and go as the player crosses the city.
    t.check(
        "at the start the last tiles are not in memory, at the end the first are not",
        !s.far_tile_at_start && s.first_tile_at_end == Some(false),
    );
    t.check(
        "all eight tiles were loaded and two unloaded",
        s.tiles_in == 8 && s.tiles_out >= 2,
    );
    // The spawn radius, from the prop's marker: 40 m for a bin.
    let b = &s.watched;
    t.check("a bin 48 m away does not exist", b.at_start == Some(false));
    t.check(
        "it is spawned when the player is within 40 m",
        b.spawned_at.is_some_and(|far| far > 30.0 && far <= 40.0),
    );
    t.check(
        "it exists for a while without being drawn, and is drawn within 30 m",
        b.undrawn_frames >= 5 && b.drawn_at.is_some_and(|far| far > 20.0 && far <= 30.0),
    );
    t.check(
        "it is gone again beyond 40 m",
        b.gone_at.is_some_and(|far| far > 40.0 && far < 60.0),
    );
    // The copy that sets its own distances, beside one that does not.
    let (own, plain) = (&s.square, &s.plain);
    t.check(
        "the orange bin, 80 m away, exists at the start; the plain one beside it does not",
        own.at_start == Some(true) && plain.at_start == Some(false),
    );
    t.check(
        "the orange bin is drawn from over 60 m, the plain one from under 30 m",
        own.drawn_at.is_some_and(|far| far > 60.0 && far <= 70.0)
            && plain.drawn_at.is_some_and(|far| far > 20.0 && far <= 30.0),
    );
    // The three ways to set a draw distance end as the same component.
    t.check(
        "the prop's 30 m, the copy's 70 m and the code's 70 m and 35 m are all there",
        b.within == 30.0 && own.within == 70.0 && s.glow_within == 70.0 && s.walker_within == 35.0,
    );
    t.check(
        "nothing with a draw distance of its own was drawn beyond it or left out within it",
        s.limits_checked > 5000 && s.limits_wrong == 0,
    );
    // Levels of detail.
    let versions = |seen: &[(usize, f32)]| seen.iter().map(|seen| seen.0).collect::<Vec<_>>();
    t.check(
        "the tower is coarse from far, in between at about 100 m and fine at about 45 m",
        versions(&s.tower) == [2, 1, 0]
            && (90.0..=110.0).contains(&s.tower[1].1)
            && (35.0..=50.0).contains(&s.tower[2].1),
    );
    t.check(
        "the other tower, with its own distances, is still in between at 50 m",
        versions(&s.other_tower) == [2, 1] && (45.0..=60.0).contains(&s.other_tower[1].1),
    );
    t.check(
        "the hall's versions, made by the converter: coarse, in between, fine, and back",
        versions(&s.hall) == [2, 1, 0, 1, 2],
    );
    t.check(
        "every block and the hall showed the version its distance asks for, always",
        s.lods_checked > 5000 && s.lods_wrong == 0,
    );
    // The cars.
    t.check(
        "every car, drawn or not, was where the clock says in every frame",
        s.cars_checked > 1000 && s.car_off_most < 0.01,
    );
    t.check(
        "a car that was too far to draw drove on (over 5 m) and came back into sight in its place",
        s.car_back
            .is_some_and(|back| back.unseen > 5.0 && back.off < 0.01 && back.far < 44.0),
    );
    t.check(
        "cars drove unseen",
        s.cars_unseen_most >= 3 && s.unseen_most > 30.0,
    );
    // What the draw distance saves.
    let (off, on, no_fog) = (m[0], m[1], m[2]);
    t.check(
        "with the draw distance at 80 m, under half the triangles are drawn",
        on.triangles > 100 && (on.triangles as f32) < off.triangles as f32 * SHARE_AT_80,
    );
    t.check(
        "smaller pieces of ground: fewer triangles (64, 32, 16 m)",
        m[3].triangles > on.triangles && on.triangles > m[4].triangles,
    );
    t.check(
        "a shorter distance: fewer triangles (120, 80, 60, 40 m)",
        m[6].triangles > on.triangles
            && on.triangles > m[5].triangles
            && m[5].triangles > m[7].triangles,
    );
    t.check(
        "the fog draws nothing less: the same meshes with and without it",
        no_fog.drawn == on.drawn && no_fog.triangles.abs_diff(on.triangles) * 20 < on.triangles,
    );
    // Out of view.
    t.check(
        "meshes out of the camera's view are counted as that: pieces of the ground and others",
        s.view_same > 300 && s.view_differs <= 2 && s.pieces_out_most > 0 && s.others_out_most > 0,
    );
    // The pedestrians.
    t.check(
        "pedestrians came from their spawners, and rested while not drawn",
        s.walkers_most >= 3 && s.resting_most >= 1,
    );
    // Memory.
    t.check(
        "the world stayed within its memory",
        world.over_budget == 0
            && world.errors == 0
            && world.tile_heap <= crate::TILE_HEAP_KB * 1024
            && world.prop_heap <= crate::PROP_HEAP_KB * 1024
            && world.tile_video_kb <= crate::TILE_VIDEO_KB
            && world.prop_video_kb <= crate::PROP_VIDEO_KB
            && world.most_props as usize <= crate::PROP_FILES,
    );
    t.report();
}
