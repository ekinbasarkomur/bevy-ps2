//! Meadow Run: one level streamed by distance ([`Tiles::level`]). A runner crosses a
//! meadow 640 m long, and what is in it comes and goes around it.
//!
//! - **the spawn radius** (100 m): each top-level object of the level (ten pieces of
//!   ground, five crates, a barrel) becomes entities within it and is despawned beyond
//!   it, with a margin; the crate with a `SpawnRadius` property of 30 m only appears
//!   much nearer;
//! - **the load radius** (320 m): the props the objects place (`PROP_Crate`,
//!   `PROP_Barrel`) are read into memory within it and given back beyond it; the barrel
//!   has a `LoadRadius` of its own (200 m), and as the only object that places
//!   `PROP_Barrel` its file goes once the runner is that far away;
//! - **memory and time**: each prop in a slot of its own with a fixed stretch of video
//!   memory, never more than the slots; loading a part at a time within 4 ms a frame;
//! - **messages** ([`PieceSpawned`], [`PieceDespawned`]): each with the object's
//!   number, so a game can keep what happened to an object while it is despawned.
//!
//! The left stick runs (WASD on a PC and the web). On the console and in the tests, for
//! the first [`CHECK_FRAME`] frames a script runs instead.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, Character, ClearColor, Color, Display, FrameStats, Mesh, Mesh3d, Meshes,
    PieceDespawned, PieceSpawned, Ps2Plugin, Scenes, Text, TileCoord, Tiles,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(160, 200, 235);
const STEP: f32 = 0.02;
const SPEED: f32 = 16.0;
const START: Vec3 = Vec3::new(-20.0, 0.0, 0.0);
const FINISH: f32 = 600.0;
const SPAWN_RADIUS: f32 = 100.0;
const LOAD_RADIUS: f32 = 320.0;
const MARGIN: f32 = 8.0;
const CHECK_FRAME: u32 = 2050;
/// Where make-assets.py puts the crates (x; 6 m to the side, as the barrel at x = 40).
const CRATES: [f32; 5] = [140.0, 240.0, 340.0, 440.0, 540.0];
const SIDE: f32 = 6.0;
/// The crate with a spawn radius of its own, and that radius.
const SHY_CRATE: usize = 2;
const SHY_RADIUS: f32 = 30.0;
const LEVEL: TileCoord = TileCoord::new(0, 0);

#[derive(Component)]
struct Runner {
    character: Character,
}

#[derive(Component)]
struct Hud;

#[derive(Resource, Default)]
struct Story {
    walking_frames: u32,
    stops: u32,
    /// The most the feet were off the (flat) ground while running: the meadow is wider
    /// than 64 lookup cells of 4 m, and the far end must hold the runner too.
    off_ground: f32,
    spawned: u32,
    despawned: u32,
    /// Messages about the crates: each crate's object number spawned / despawned.
    crate_messages: u32,
    /// Crate 3 (x = 340) about 300 m away: its prop loaded, the crate not spawned.
    far_seen: bool,
    far_loaded: bool,
    far_spawned: bool,
    /// Crate 2 (x = 240) at 80 m: spawned.
    near_spawned: Option<bool>,
    /// The shy crate (30 m) at 60 m: not spawned; at 20 m: spawned.
    shy_at_60: Option<bool>,
    shy_at_20: Option<bool>,
    /// The barrel: spawned, despawned, its file given back (frames).
    barrel_spawned: Option<u32>,
    barrel_despawned: Option<u32>,
    barrel_unloaded: Option<u32>,
    /// The most ground pieces spawned at once.
    most_pieces: u32,
    last_x: f32,
}

fn main() {
    println!("streaming");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(
            Tiles::level("Meadow")
                .load_radius(LOAD_RADIUS)
                .spawn_radius(SPAWN_RADIUS)
                .hysteresis(MARGIN)
                .tile_budget(16, 512)
                .prop_budget(2, 4, 64),
        )
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, watch, hud).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.7, 0.6)));
    commands
        .spawn((
            Runner {
                character: Character::default(),
            },
            Transform::from_translation(START),
        ))
        .with_children(|runner| {
            runner.spawn((
                Mesh3d::new(body, Color(60, 80, 200)),
                Transform::from_xyz(0.0, 0.85, 0.0),
            ));
        });
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 200.0,
        },
        Transform::from_translation(START + Vec3::new(-8.0, 4.0, 6.0)),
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
    if !tiles.is_loaded(LEVEL) {
        return;
    }
    let script = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let mut velocity = Vec3::ZERO;
    if script {
        if feet.x < FINISH {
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
        story.stops += (feet.x - before.x < SPEED * STEP * 0.8) as u32;
        story.off_ground = story.off_ground.max(feet.y.abs());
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
    mut spawned: MessageReader<PieceSpawned>,
    mut despawned: MessageReader<PieceDespawned>,
    runners: Query<&Transform, With<Runner>>,
) {
    let Some(level) = tiles.scene_of(LEVEL) else {
        return;
    };
    let object = |name: &str| scenes.object_named(level, name);
    let crates: [Option<usize>; 5] = core::array::from_fn(|k| object(&format!("Crate.{k:03}")));
    for message in spawned.read() {
        story.spawned += 1;
        story.crate_messages += crates.contains(&Some(message.object)) as u32;
    }
    for message in despawned.read() {
        story.despawned += 1;
        story.crate_messages += crates.contains(&Some(message.object)) as u32;
    }
    let Ok(at) = runners.single() else { return };
    let feet = at.translation;
    let up = |object: Option<usize>| object.is_some_and(|o| tiles.piece(LEVEL, o).is_some());
    let distance = |x: f32| (Vec3::new(x, 0.0, SIDE) - feet).length();
    // Crate 3 (x = 340) seen from about 300 m.
    if (296.0..304.0).contains(&distance(CRATES[3])) {
        story.far_seen = true;
        story.far_loaded = tiles.prop_loaded("Crate", 0);
        story.far_spawned |= up(crates[3]);
    }
    if distance(CRATES[1]) < 80.0 && story.near_spawned.is_none() {
        story.near_spawned = Some(up(crates[1]));
    }
    let shy = distance(CRATES[SHY_CRATE]);
    if shy < 2.0 * SHY_RADIUS && story.shy_at_60.is_none() {
        story.shy_at_60 = Some(up(crates[SHY_CRATE]));
    }
    if shy < SHY_RADIUS - 10.0 && story.shy_at_20.is_none() {
        story.shy_at_20 = Some(up(crates[SHY_CRATE]));
    }
    let barrel = up(object("Barrel"));
    if barrel && story.barrel_spawned.is_none() {
        story.barrel_spawned = Some(stats.frame);
    }
    if !barrel && story.barrel_spawned.is_some() && story.barrel_despawned.is_none() {
        story.barrel_despawned = Some(stats.frame);
    }
    if story.barrel_despawned.is_some()
        && story.barrel_unloaded.is_none()
        && !tiles.prop_loaded("Barrel", 0)
    {
        story.barrel_unloaded = Some(stats.frame);
    }
    let pieces = (0..10)
        .filter(|k| up(object(&format!("Ground.{k:03}"))))
        .count() as u32;
    story.most_pieces = story.most_pieces.max(pieces);
}

fn hud(stats: Res<FrameStats>, tiles: Res<Tiles>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let s = tiles.stats();
    // The loading figures are on the screen too: a game started from a disc or a USB stick
    // has nowhere to print to.
    text.text = format!(
        "SPAWNED {}  PROPS IN MEMORY {}\n\
         LOAD MOST {} US\n\
         DEVICE {}  ENGINE {}\n\
         HEAP LEVEL {}  PROP {}\n\
         WAITS {}  OVER {}",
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

fn checks(stats: Res<FrameStats>, tiles: Res<Tiles>, story: Res<Story>) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let s = tiles.stats();
    let mut t = Checks::new();
    println!(
        "frame {}: ran to x = {:.1}, {} frames, {} stops; spawned {} despawned {} ({} about crates); \
         ground pieces at once at most {}; crate at 300 m: seen {} loaded {} spawned {}; at 80 m spawned {:?}; \
         shy crate at 60 m {:?}, at 20 m {:?}; barrel spawned {:?} despawned {:?} given back {:?}; \
         props in memory at most {}; loading at most {} us a frame (longest part: device {} us, engine {} us); heap per level {} B, per prop {} B; \
         video per prop {} KB; waits {}, over budget {}, errors {}",
        stats.frame,
        story.last_x,
        story.walking_frames,
        story.stops,
        story.spawned,
        story.despawned,
        story.crate_messages,
        story.most_pieces,
        story.far_seen,
        story.far_loaded,
        story.far_spawned,
        story.near_spawned,
        story.shy_at_60,
        story.shy_at_20,
        story.barrel_spawned,
        story.barrel_despawned,
        story.barrel_unloaded,
        s.most_props,
        s.most_micros,
        s.most_device_micros,
        s.most_part_micros,
        s.tile_heap,
        s.prop_heap,
        s.prop_video_kb,
        s.waits,
        s.over_budget,
        s.errors
    );
    t.check(
        "the runner crossed the meadow, to the far end, on its ground",
        story.last_x >= FINISH - 1.0 && story.stops == 0 && story.off_ground < 0.05,
    );
    t.check(
        "300 m away a crate's prop was in memory and the crate not spawned",
        story.far_seen && story.far_loaded && !story.far_spawned,
    );
    t.check(
        "80 m away a crate was spawned",
        story.near_spawned == Some(true),
    );
    t.check(
        "a crate with a spawn radius of its own (30 m) was not there at 60 m, and was at 20 m",
        story.shy_at_60 == Some(false) && story.shy_at_20 == Some(true),
    );
    t.check(
        "the barrel was spawned, despawned walking away, then its file given back",
        matches!(
            (story.barrel_spawned, story.barrel_despawned, story.barrel_unloaded),
            (Some(a), Some(b), Some(c)) if a < b && b < c
        ),
    );
    t.check(
        "only the ground near the runner was spawned (at most 5 of 10 pieces at once)",
        story.most_pieces >= 2 && story.most_pieces <= 5,
    );
    t.check(
        "every spawn and despawn was told, with the object's number",
        story.spawned >= 16 && story.despawned >= 12 && story.crate_messages >= 8,
    );
    t.check(
        "memory stayed in its slots and budgets",
        s.most_props <= 2 && s.over_budget == 0 && s.waits == 0 && s.errors == 0,
    );
    t.check(
        "no frame spent more than its loading budget (4 ms, and one part over)",
        s.most_micros <= 8000,
    );
    t.check("something was drawn", stats.triangles > 10);
    t.report();
}
