//! Field Walk: a world streamed in tiles. A runner crosses four tiles of rolling fields
//! in a straight line, and the world comes and goes around it.
//!
//! - **tiles** ([`Tiles`]): 128 m squares named `Field_10x20` to `Field_13x20`, loaded
//!   when their square comes within 180 m and given back beyond it, a part each frame,
//!   in slots of their own; the tile to the west has no file and is the sea;
//! - **one level** ([`Tiles::collision`]): the runner walks on every loaded tile as on
//!   one level, across the seams, and the ledges where two tiles meet are left out;
//! - **spawning by distance**: each tile's objects become entities within 100 m and go
//!   again beyond it ([`PieceSpawned`], [`PieceDespawned`]);
//! - **props by distance**: the post and the beacon (`PropSpawn`) are loaded within
//!   320 m and given back beyond it; the beacon in three versions, the one drawn and
//!   the ones in memory chosen by its distance (`PropLodDistances = "30,70"`), and the
//!   runner stops for a while right at 70 m without its version flickering.
//!
//! The left stick runs (WASD on a PC and the web). On the console and in the tests, for
//! the first [`CHECK_FRAME`] frames a script runs instead and the checks then look at
//! what happened.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, Character, ClearColor, Color, Display, FrameStats, Mesh, Mesh3d, Meshes,
    PieceDespawned, PieceSpawned, Ps2Plugin, Scenes, Text, TileCoord, TileLoaded, TileUnloaded,
    Tiles,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 230);
/// Seconds a frame: the moves are worked out with this rather than the clock, so that
/// every machine moves the same.
const STEP: f32 = 0.02;
const SPEED: f32 = 16.0;
const TILE: f32 = 128.0;
const START: Vec3 = Vec3::new(-40.0, 0.0, 0.0);
/// Where the run ends.
const FINISH: f32 = 440.0;
/// The beacon, as make-assets.py places it (x, z).
const BEACON: Vec2 = Vec2::new(315.0, 10.0);
/// The tile the beacon is in.
const BEACON_TILE: TileCoord = TileCoord::new(2, 0);
/// Where the second and third versions of the beacon take over, and the margin.
const VERSIONS: [f32; 2] = [30.0, 70.0];
const MARGIN: f32 = 8.0;
/// The runner stops this many frames 70 m from the beacon, swaying 3 m to and fro.
const SWAY_FRAMES: u32 = 60;
const SPAWN_RADIUS: f32 = 100.0;
const LOAD_RADIUS: f32 = 180.0;
const PROP_RADIUS: f32 = 320.0;
const CHECK_FRAME: u32 = 1800;
/// The x of every seam between two tiles with files.
const SEAMS: [f32; 3] = [64.0, 192.0, 320.0];
/// The block with a real ledge, in tile (1, 0): its middle (x, z).
const BLOCK: Vec2 = Vec2::new(145.0, -21.0);

/// The ground's height: the same function as make-assets.py's.
fn height(x: f32, z: f32) -> f32 {
    use bevy_math::ops::{cos, sin};
    1.5 * sin(x / 23.0) + 1.2 * cos(z / 17.0) + 0.8 * sin((x + z) / 41.0)
}

#[derive(Component)]
struct Runner {
    character: Character,
}

#[derive(Component)]
struct Hud;

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    started: Option<u32>,
    walking_frames: u32,
    /// Frames on which the runner moved less than it should have (stopped at a seam).
    stops: u32,
    /// The most the feet were from the ground's height while running, and frames off it.
    off_ground: f32,
    airborne: u32,
    tiles_in: u32,
    tiles_out: u32,
    sea: u32,
    spawned: u32,
    despawned: u32,
    /// Ledges found within a metre of a seam (must stay 0), and near the block.
    seam_ledges: u32,
    block_ledges: u32,
    /// The beacon around 300 m away: loaded (some version), its finest version in
    /// memory, spawned.
    far_seen: bool,
    far_loaded: bool,
    far_finest: bool,
    far_spawned: bool,
    /// Spawned when 80 m away.
    near_spawned: Option<bool>,
    /// The beacon's versions drawn, in the order they came.
    shown: Vec<usize>,
    /// Version changes while swaying at 70 m.
    sway_changes: u32,
    sway_left: u32,
    swayed: bool,
    /// The post: spawned, despawned, then given back (frames).
    post_spawned: Option<u32>,
    post_despawned: Option<u32>,
    post_unloaded: Option<u32>,
    /// Frames with more tiles loaded than there are slots.
    over_slots: u32,
    last_x: f32,
}

fn main() {
    println!("fields");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(
            Tiles::new("Field_{x:02}x{y:02}", TILE)
                .origin(10, 20)
                .limits(TileCoord::new(-1, 0), TileCoord::new(3, 0))
                .load_radius(LOAD_RADIUS)
                .spawn_radius(SPAWN_RADIUS)
                .prop_radius(PROP_RADIUS)
                .hysteresis(MARGIN)
                .tile_budget(16, 512)
                .prop_budget(6, 4, 64),
        )
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, watch, hud).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.7, 0.6)));
    let start = START + Vec3::Y * height(START.x, START.z);
    commands
        .spawn((
            Runner {
                character: Character::default(),
            },
            Transform::from_translation(start),
        ))
        .with_children(|runner| {
            runner.spawn((
                Mesh3d::new(body, Color(200, 60, 50)),
                Transform::from_xyz(0.0, 0.85, 0.0),
            ));
        });
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 300.0,
        },
        Transform::from_translation(start + Vec3::new(-8.0, 4.0, 6.0)),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        // The middle of five lines, clear of the edge a TV cuts off.
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 72.0, 0.0),
    ));
}

fn run(
    mut tiles: ResMut<Tiles>,
    scenes: Res<Scenes>,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    gamepads: Query<&Gamepad>,
    mut runners: Query<(&mut Runner, &mut Transform), Without<Camera3d>>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok((mut runner, mut at)) = runners.single_mut() else {
        return;
    };
    let mut feet = at.translation;
    tiles.center_on(feet);
    // Wait for the tile under the feet before moving.
    if !tiles.is_loaded(tiles.tile_at(feet)) {
        return;
    }
    let script = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let mut velocity = Vec3::ZERO;
    if script {
        story.started.get_or_insert(stats.frame);
        // 70 m from the beacon (10 m to the side of the line), on the way to it.
        let sway_at = BEACON.x - ps2_rt::float::sqrt(VERSIONS[1] * VERSIONS[1] - 100.0);
        if !story.swayed && story.sway_left == 0 && feet.x >= sway_at {
            story.sway_left = SWAY_FRAMES;
            story.swayed = true;
        }
        if story.sway_left > 0 {
            // To and fro across the 70 m line, 3 m each way.
            let phase = (SWAY_FRAMES - story.sway_left) as f32 * 0.2;
            let target = sway_at + 3.0 * bevy_math::ops::sin(phase);
            velocity = Vec3::X * ((target - feet.x) / STEP).clamp(-SPEED, SPEED);
            story.sway_left -= 1;
        } else if feet.x < FINISH {
            velocity = Vec3::X * SPEED;
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        let stick = gamepad.left_stick();
        velocity = Vec3::new(stick.x, 0.0, -stick.y) * SPEED;
    }
    let before = feet;
    feet = runner
        .character
        .walk(tiles.collision(&scenes), feet, velocity, false, STEP);
    at.translation = feet;
    if script && velocity.x == SPEED {
        story.walking_frames += 1;
        if feet.x - before.x < SPEED * STEP * 0.8 {
            story.stops += 1;
        }
        let off = (feet.y - height(feet.x, feet.z)).abs();
        story.off_ground = story.off_ground.max(off);
        if !runner.character.grounded {
            story.airborne += 1;
        }
    }
    story.last_x = feet.x;
    if let Ok(mut camera) = cameras.single_mut() {
        *camera = Transform::from_translation(feet + Vec3::new(-9.0, 5.0, 7.0))
            .looking_at(feet + Vec3::new(4.0, 1.0, 0.0), Vec3::Y);
    }
}

#[allow(clippy::too_many_arguments)]
fn watch(
    tiles: Res<Tiles>,
    scenes: Res<Scenes>,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut loaded: MessageReader<TileLoaded>,
    mut unloaded: MessageReader<TileUnloaded>,
    mut spawned: MessageReader<PieceSpawned>,
    mut despawned: MessageReader<PieceDespawned>,
    runners: Query<&Transform, With<Runner>>,
) {
    for tile in loaded.read() {
        story.tiles_in += 1;
        story.sea += tile.scene.is_none() as u32;
    }
    story.tiles_out += unloaded.read().count() as u32;
    story.spawned += spawned.read().count() as u32;
    story.despawned += despawned.read().count() as u32;
    if tiles.stats().tiles as usize > tiles.slot_count() {
        story.over_slots += 1;
    }
    let Ok(at) = runners.single() else { return };
    let feet = at.translation;
    // Ledges: none along a seam, some on the block.
    let ledges = tiles.ledges();
    for seam in SEAMS {
        if (feet.x - seam).abs() < 40.0 {
            for z in [-30.0, -10.0, 0.0, 10.0, 30.0] {
                let point = Vec3::new(seam, height(seam, z), z);
                story.seam_ledges += ledges.near(point, 1.0).count() as u32;
            }
        }
    }
    if tiles.is_loaded(TileCoord::new(1, 0)) {
        let top = Vec3::new(BLOCK.x + 5.0, height(BLOCK.x, BLOCK.y) + 2.0, BLOCK.y);
        story.block_ledges = story.block_ledges.max(ledges.near(top, 1.0).count() as u32);
    }
    // The beacon.
    let beacon = Vec3::new(BEACON.x, height(BEACON.x, BEACON.y), BEACON.y);
    let distance = (beacon - feet).length();
    let object = beacon_object(&tiles, &scenes);
    let any_version = (0..3).any(|v| tiles.prop_loaded("Beacon", v));
    // (The tile comes in at about 303 m and the beacon's file just after: what counts
    // is how it stands at the last frame round 300 m.)
    if (296.0..304.0).contains(&distance) && tiles.is_loaded(BEACON_TILE) {
        story.far_seen = true;
        story.far_loaded = any_version;
        story.far_finest |= tiles.prop_loaded("Beacon", 0);
        story.far_spawned |= object.is_some_and(|o| tiles.piece(BEACON_TILE, o).is_some());
    }
    if distance < 80.0 && story.near_spawned.is_none() {
        story.near_spawned = Some(object.is_some_and(|o| tiles.piece(BEACON_TILE, o).is_some()));
    }
    if let Some(shown) = object.and_then(|o| tiles.prop_shown(BEACON_TILE, o))
        && story.shown.last() != Some(&shown)
    {
        story.shown.push(shown);
        if story.sway_left > 0 {
            story.sway_changes += 1;
        }
    }
    // The post.
    let post = post_object(&tiles, &scenes);
    let post_up = post.is_some_and(|o| tiles.piece(TileCoord::new(0, 0), o).is_some());
    if post_up && story.post_spawned.is_none() {
        story.post_spawned = Some(stats.frame);
    }
    if !post_up && story.post_spawned.is_some() && story.post_despawned.is_none() {
        story.post_despawned = Some(stats.frame);
    }
    if story.post_despawned.is_some()
        && story.post_unloaded.is_none()
        && !tiles.prop_loaded("Post", 0)
    {
        story.post_unloaded = Some(stats.frame);
    }
}

/// The number of the beacon's object in its tile's scene: the one named "Beacon".
fn beacon_object(tiles: &Tiles, scenes: &Scenes) -> Option<usize> {
    scenes.object_named(tiles.scene_of(BEACON_TILE)?, "Beacon")
}

fn post_object(tiles: &Tiles, scenes: &Scenes) -> Option<usize> {
    scenes.object_named(tiles.scene_of(TileCoord::new(0, 0))?, "Post")
}

fn hud(
    stats: Res<FrameStats>,
    tiles: Res<Tiles>,
    mut texts: Query<&mut Text, With<Hud>>,
    runners: Query<&Transform, With<Runner>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let (Ok(mut text), Ok(at)) = (texts.single_mut(), runners.single()) else {
        return;
    };
    let tile = tiles.tile_at(at.translation);
    let s = tiles.stats();
    // The loading figures are on the screen too: a game started from a disc or a USB stick
    // has nowhere to print to.
    text.text = format!(
        "TILE {} {}  TILES {}  PIECES {}  PROPS {}\n\
         LOAD MOST {} US\n\
         DEVICE {}  ENGINE {}\n\
         HEAP TILE {}  PROP {}\n\
         WAITS {}  OVER {}",
        tile.x,
        tile.y,
        s.tiles,
        s.pieces,
        s.props,
        s.most_micros,
        s.most_device_micros,
        s.most_part_micros,
        s.tile_heap,
        s.prop_heap,
        s.waits,
        s.over_budget
    );
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(stats: Res<FrameStats>, tiles: Res<Tiles>, story: Res<Story>) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let s = tiles.stats();
    let mut t = Checks::new();
    println!(
        "frame {}: ran from frame {:?} to x = {:.1}, {} frames running; tiles in {} (sea {}) out {}, \
         most at once {} of {} slots; pieces spawned {} despawned {}; prop versions most {}; \
         beacon versions {:?}, swayed with {} changes; post spawned {:?} despawned {:?} given back {:?}; \
         seam ledges {}, block ledges {}; feet off the ground at most {:.3} m, airborne {} frames, stops {}; \
         loading at most {} us a frame (longest part: device {} us, engine {} us); heap per tile {} B, per prop {} B; video per tile {} KB, per prop {} KB; \
         waits {}, over budget {}, errors {}; work {} us",
        stats.frame,
        story.started,
        story.last_x,
        story.walking_frames,
        story.tiles_in,
        story.sea,
        story.tiles_out,
        s.most_tiles,
        tiles.slot_count(),
        story.spawned,
        story.despawned,
        s.most_props,
        story.shown,
        story.sway_changes,
        story.post_spawned,
        story.post_despawned,
        story.post_unloaded,
        story.seam_ledges,
        story.block_ledges,
        story.off_ground,
        story.airborne,
        story.stops,
        s.most_micros,
        s.most_device_micros,
        s.most_part_micros,
        s.tile_heap,
        s.prop_heap,
        s.tile_video_kb,
        s.prop_video_kb,
        s.waits,
        s.over_budget,
        s.errors,
        stats.work_micros
    );
    t.check(
        "the runner crossed four tiles to the end",
        story.last_x >= FINISH - 1.0,
    );
    t.check(
        "tiles came in (the sea to the west among them) and went again",
        story.tiles_in >= 5 && story.sea == 1 && story.tiles_out >= 2,
    );
    t.check(
        "never more tiles at once than there are slots",
        story.over_slots == 0 && s.most_tiles as usize <= tiles.slot_count(),
    );
    t.check(
        "no frame spent more than its loading budget (4 ms, and one part over)",
        s.most_micros <= 4000 + 4000,
    );
    t.check(
        "no stop at a seam: every running frame moved at least 80% of its stride",
        story.walking_frames > 1000 && story.stops == 0,
    );
    t.check(
        "no fall at a seam: the feet stayed on the ground (25 cm)",
        story.off_ground < 0.25 && story.airborne == 0,
    );
    t.check(
        "no ledge where two tiles meet, and the block's ledge is there",
        story.seam_ledges == 0 && story.block_ledges > 0,
    );
    t.check(
        "objects were spawned near and despawned far",
        story.spawned >= 8 && story.despawned >= 4,
    );
    t.check(
        "300 m away the beacon was loaded, its finest version not, and not spawned",
        story.far_seen && story.far_loaded && !story.far_finest && !story.far_spawned,
    );
    t.check(
        "80 m away the beacon was spawned",
        story.near_spawned == Some(true),
    );
    t.check(
        "the beacon was drawn coarsest, finer, finest, then coarser and coarsest again",
        story.shown == [2, 1, 0, 1, 2],
    );
    t.check(
        "standing at 70 m and swaying 3 m, its version did not flicker",
        story.swayed && story.sway_left == 0 && story.sway_changes == 0,
    );
    t.check(
        "the post was spawned, despawned walking away, then given back",
        matches!(
            (story.post_spawned, story.post_despawned, story.post_unloaded),
            (Some(a), Some(b), Some(c)) if a < b && b <= c
        ),
    );
    t.check(
        "the four tiles draw with one picture of grass: none of it in a tile's own memory",
        s.shared == 1 && s.tile_video_kb == 0,
    );
    t.check(
        "memory stayed in its budgets",
        s.over_budget == 0
            && s.waits == 0
            && s.errors == 0
            && s.tile_video_kb <= 16
            && s.prop_video_kb <= 4,
    );
    t.check("something was drawn", stats.triangles > 100);
    t.report();
}
