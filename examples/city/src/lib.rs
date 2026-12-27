//! City: the three distances at work, in a small city laid out in Blender.
//!
//! Everything in a large world is governed by three distances from the player, each
//! smaller than the one before:
//!
//! - **the load radius** (228 m here): the tiles of the world, and the files of the
//!   props placed in them, are in memory inside it ([`Tiles`]);
//! - **the spawn radius** (100 m, or an object's own `SpawnRadius`): inside it an
//!   object of a loaded tile is an entity: it moves, thinks, can be asked about;
//! - **the draw distance** (80 m, or a thing's own `DrawDistance`): inside it the
//!   entity is drawn ([`DrawDistance`], [`DrawWithin`]).
//!
//! What is what is said in Blender (`art/City.blend`, made by `make-city.py`), and
//! each kind of thing is one file in `src/kinds/`:
//!
//! | Kind | Spawned within | Drawn within | |
//! |---|---|---|---|
//! | `Building` | 220 m | always | three levels of detail, made three ways |
//! | `Car` | 120 m | 40 m | drives round its block, drawn or not |
//! | `Bin` | 40 m | 30 m | one in the square: 90 m and 70 m, set on that copy |
//! | `Lamp` | 100 m | 45 m | its glow, a billboard: 70 m, set in code |
//! | `Pedestrian` | 60 m (its spawner) | 35 m, set in code | bones; they rest out of range |
//! | `Ground` | 100 m | 80 m, piece by piece | each tile's, in pieces of 64, 32 or 16 m |
//! | `Player` | made in code | always | |
//!
//! The numbers on screen are counted every frame: entities alive, meshes drawn, too
//! far, out of view, triangles, buildings at each level of detail, tiles and objects
//! in the world, and how many cars are driving where nobody sees them.
//!
//! Left stick: walk (R1 held: run). Right stick: look round. ✕: jump. D-pad left and
//! right: the draw distance (40, 60, 80, 120 m, off). D-pad up: the size of the
//! ground's pieces (64, 32, 16 m). D-pad down: fog on and off. (Keyboard and mouse:
//! W A S D, the mouse, E, Space and the arrow keys.)
//!
//! On the console and in the tests a script takes the player along the long street
//! (`src/tour.rs`), and the checks then look at what happened. In the PC's window and
//! on the web page the player is yours from the start; F1 (or "Play by itself" on the
//! page) starts the tour.
//!
//! Built with `--features=measure`, the player stands still instead and the run prints
//! the microseconds of a frame for each setting (`src/measure.rs`).
#![no_std]
#![cfg_attr(feature = "measure", allow(dead_code))]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec3;
use bevy_ps2::{
    Ambient, Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, DrawDistance,
    DrawDistanceStats, DrawWithin, Fog, FollowCamera, FrameStats, Hidden, KindCommands, Mesh3d,
    Meshes, MoveRelativeTo, OutOfDrawRange, Port, Properties, PropertyApp, Ps2Plugin, Scenes, Sky,
    Spawner, Sun, Text, TileCoord, Tiles,
};
use bevy_transform::components::Transform;
use ps2_rt::println;

pub mod kinds;
#[cfg(feature = "measure")]
mod measure;
#[cfg(feature = "shots")]
mod shots;
mod tour;
use kinds::{Bin, Building, Car, Glow, GlowTexture, Ground, Lamp, Pedestrian, PieceSize, Player};

ps2_rt::entry!(main);

// -- The distances ---------------------------------------------------------------------
/// The side of a tile, in metres.
const TILE: f32 = 128.0;
/// The game's spawn radius: an object without a `SpawnRadius` of its own is an entity
/// within this distance of the player. A little above the draw distance.
const SPAWN_RADIUS: f32 = 100.0;
/// The load radius: the spawn radius and one tile more, so that a tile is in memory
/// before anything in it has to be spawned.
const LOAD_RADIUS: f32 = SPAWN_RADIUS + TILE;
/// The draw distances the d-pad steps through, in metres; 0 is off. The game starts
/// with [`START_DRAW`].
pub(crate) const DRAW: [f32; 5] = [40.0, 60.0, 80.0, 120.0, 0.0];
const START_DRAW: usize = 2;
/// A thing is left out this share past its distance and drawn again this share inside.
pub(crate) const SLACK: f32 = 0.1;
/// The sizes of the ground's pieces the d-pad steps through, in metres.
pub(crate) const PIECES: [u32; 3] = [64, 32, 16];
const START_PIECES: usize = 1;

/// The memory the world may take, in kilobytes: the tiles' textures and heap, the
/// prop files' number, textures and heap.
pub(crate) const TILE_VIDEO_KB: u32 = 8;
pub(crate) const TILE_HEAP_KB: u32 = 512;
pub(crate) const PROP_FILES: usize = 10;
pub(crate) const PROP_VIDEO_KB: u32 = 4;
pub(crate) const PROP_HEAP_KB: u32 = 256;

const SKY_TOP: Color = Color(96, 140, 200);
const HAZE: Color = Color(176, 196, 214);
#[cfg(not(feature = "measure"))]
pub(crate) const START: Vec3 = Vec3::new(0.0, 0.0, 5.0);
#[cfg(feature = "measure")]
pub(crate) const START: Vec3 = measure::CORNER;

/// What the d-pad has chosen.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Settings {
    /// Which of [`DRAW`].
    pub draw: usize,
    /// Which of [`PIECES`].
    pub pieces: usize,
    pub fog: bool,
}

/// Settings from the places in [`DRAW`] and [`PIECES`], and the fog.
pub(crate) const fn with(draw: usize, pieces: usize, fog: bool) -> Settings {
    Settings { draw, pieces, fog }
}

/// What the game starts with.
pub(crate) const START_SETTINGS: Settings = Settings {
    draw: START_DRAW,
    pieces: START_PIECES,
    fog: true,
};

impl Settings {
    fn distance(&self) -> f32 {
        DRAW[self.draw]
    }
}

/// The fog that goes with a draw distance: it begins at half of it and has closed at
/// nine tenths, just inside where things come back (the distance less its slack).
/// With the distance off, a thin haze far away.
fn fog_for(distance: f32) -> Fog {
    if distance > 0.0 {
        Fog::new(HAZE, distance * 0.5, distance * 0.9)
    } else {
        Fog::new(HAZE, 120.0, 400.0)
    }
}

#[derive(Component)]
struct Hud;

fn main() {
    println!("city");
    let mut app = App::new();
    app
        // The frame clock: every run moves by the same steps on every machine.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        // The kinds: each brings its fields, its setup and its systems.
        .add_kind::<Building>()
        .add_kind::<Car>()
        .add_kind::<Bin>()
        .add_kind::<Lamp>()
        .add_kind::<Pedestrian>()
        .add_kind::<Ground>()
        .add_kind::<Player>()
        // Two properties that become the engine's components by a rule: an object's
        // own draw distance, and a spawner.
        .property::<DrawWithin>("DrawDistance")
        .property::<Spawner>("Spawner")
        // The world: eight tiles of 128 m called City_0x0 to City_3x1.
        .insert_resource(
            Tiles::new("City_{x}x{y}", TILE)
                .limits(TileCoord::new(0, 0), TileCoord::new(3, 1))
                .load_radius(LOAD_RADIUS)
                .spawn_radius(SPAWN_RADIUS)
                // What the world may take: the eight tiles' textures and heap, then
                // ten prop files' (in kilobytes).
                .tile_budget(TILE_VIDEO_KB, TILE_HEAP_KB)
                .prop_budget(PROP_FILES, PROP_VIDEO_KB, PROP_HEAP_KB),
        )
        .insert_resource(ClearColor(HAZE))
        .insert_resource(START_SETTINGS)
        .insert_resource(PieceSize(PIECES[START_PIECES]))
        .init_resource::<Counts>()
        // Each block's coarser versions (`Block_LOD1`, and the rotunda's made by the
        // converter) become a `Lod` on the block when it is spawned.
        .add_systems(Update, bevy_ps2::lods_from_names)
        .add_systems(Startup, setup);
    #[cfg(not(feature = "measure"))]
    app.add_systems(Update, (arrive, follow, keys, apply, count, hud).chain())
        // The tour and the checks: `src/tour.rs`.
        .add_plugins(tour::plugin);
    // (For the times in the documentation only: see `src/measure.rs`.)
    #[cfg(feature = "measure")]
    app.add_systems(Update, (arrive, follow, apply).chain())
        .add_plugins(measure::plugin);
    // (For the documentation's pictures only: see `src/shots.rs`.)
    #[cfg(feature = "shots")]
    app.add_plugins(shots::plugin);
    app.run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    settings: Res<Settings>,
) {
    // The far distance is well past everything: nothing here is left out by it.
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 600.0,
        },
        Transform::from_translation(START + Vec3::new(-7.0, 3.2, 0.0))
            .looking_at(START + Vec3::Y, Vec3::Y),
    ));
    commands.insert_resource(Sky::new(SKY_TOP, HAZE, HAZE));
    commands.insert_resource(Ambient::new(Color(150, 160, 175), Color(90, 90, 80)));
    commands.spawn((
        Sun::new(Color(255, 244, 225)),
        Transform::default().looking_to(Vec3::new(-0.45, -0.8, -0.4), Vec3::Y),
    ));
    // The two distances that are the game's own. (The third, the spawn radius, is in
    // `Tiles` above.) Skins out of range rest: no pedestrian is bent to its bones
    // while nobody sees it.
    commands.insert_resource(
        DrawDistance::new(settings.distance())
            .hysteresis(SLACK)
            .resting_skins(),
    );
    commands.insert_resource(fog_for(settings.distance()));
    // What is made before the first tile comes in: the glow of the lamps, and the
    // figure of the player and the pedestrians.
    commands.insert_resource(GlowTexture(display.load_texture(8, 8, &glow_pixels())));
    if let Err(error) = scenes.load("characters/CH_Walker.scn", &mut display, &mut meshes) {
        println!("CH_Walker: {error:?}");
    }
    commands.spawn((
        Hud,
        Text::new("", 1, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 36.0, 0.0),
    ));
}

/// A lamp's glow: bright in the middle, nothing at the rim.
fn glow_pixels() -> [u32; 64] {
    let mut pixels = [0u32; 64];
    for (n, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = ((n % 8) as f32 - 3.5, (n / 8) as f32 - 3.5);
        let far = (x * x + y * y) / 14.0;
        if far < 1.0 {
            let alpha = (128.0 * (1.0 - far)) as u32;
            *pixel = (alpha << 24) | 0x00ff_ffff;
        }
    }
    pixels
}

/// Makes the player once the tile it stands on has come in: before that there is no
/// ground to stand on. The player is a kind like the others, made in code.
pub(crate) fn arrive(
    mut commands: Commands,
    tiles: Res<Tiles>,
    players: Query<(), With<Player>>,
    cameras: Query<Entity, With<Camera3d>>,
) {
    if !players.is_empty() || !tiles.is_loaded(tiles.tile_at(START)) {
        return;
    }
    let player = commands.spawn_kind(
        "Player",
        Transform::from_translation(START),
        Properties::default(),
    );
    if let Ok(camera) = cameras.single() {
        let mut behind = FollowCamera::new(player).at(7.0, 3.2).stick(Port::ONE);
        behind.look_height = 1.4;
        if let Some(level) = tiles.collision_scene() {
            behind = behind.walls(level);
        }
        commands.entity(camera).insert(behind);
        // "Up" on the stick is away from the camera.
        commands.entity(player).insert(MoveRelativeTo(camera));
    }
}

/// The world is centred on the player: tiles are loaded, and objects spawned, round it.
fn follow(mut tiles: ResMut<Tiles>, players: Query<&Transform, With<Player>>) {
    tiles.center_on(players.single().map_or(START, |at| at.translation));
}

/// The d-pad: left and right step the draw distance, up the size of the ground's
/// pieces, down switches the fog.
fn keys(gamepads: Query<&Gamepad>, mut settings: ResMut<Settings>, tour: Res<tour::Story>) {
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    if tour.scripted() {
        return;
    }
    let mut now = *settings;
    if pad.just_pressed(GamepadButton::DPadRight) {
        now.draw = (now.draw + 1) % DRAW.len();
    }
    if pad.just_pressed(GamepadButton::DPadLeft) {
        now.draw = (now.draw + DRAW.len() - 1) % DRAW.len();
    }
    if pad.just_pressed(GamepadButton::DPadUp) {
        now.pieces = (now.pieces + 1) % PIECES.len();
    }
    if pad.just_pressed(GamepadButton::DPadDown) {
        now.fog = !now.fog;
    }
    if now != *settings {
        *settings = now;
    }
}

/// Puts the settings to work when they change: the draw distance, the fog that goes
/// with it, and which ground shows.
pub(crate) fn apply(mut commands: Commands, settings: Res<Settings>, mut size: ResMut<PieceSize>) {
    if !settings.is_changed() || settings.is_added() {
        return;
    }
    let distance = settings.distance();
    if distance > 0.0 {
        commands.insert_resource(
            DrawDistance::new(distance)
                .hysteresis(SLACK)
                .resting_skins(),
        );
    } else {
        // Off: only what has a `DrawWithin` of its own is still limited.
        commands.remove_resource::<DrawDistance>();
    }
    if settings.fog {
        commands.insert_resource(fog_for(distance));
    } else {
        commands.remove_resource::<Fog>();
    }
    if size.0 != PIECES[settings.pieces] {
        size.0 = PIECES[settings.pieces];
    }
}

// -- The numbers on screen ---------------------------------------------------------------
/// What there is and what was drawn, counted every frame.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub(crate) struct Counts {
    /// Entities alive, of any sort.
    pub alive: u32,
    /// Meshes the game shows (not hidden by it), and of those: too far to draw, out
    /// of the camera's view, and drawn.
    pub meshes: u32,
    pub too_far: u32,
    pub out_of_view: u32,
    pub drawn: u32,
    /// Triangles handed to the graphics hardware.
    pub triangles: u32,
    /// Buildings showing their finest, middle and coarsest version.
    pub detail: [u32; 3],
    /// Tiles in memory, objects of them that are entities, prop files in memory.
    pub tiles: u32,
    pub objects: u32,
    pub props: u32,
    /// Cars there are, and those of them driving out of draw range.
    pub cars: u32,
    pub cars_unseen: u32,
    /// Pedestrians there are, and those whose skin rests.
    pub walkers: u32,
    pub resting: u32,
    /// Billboards (the lamps' glows) there are, and drawn.
    pub glows: u32,
    pub glows_drawn: u32,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn count(
    stats: Res<FrameStats>,
    tiles: Res<Tiles>,
    left_out: Option<Res<DrawDistanceStats>>,
    mut counts: ResMut<Counts>,
    all: Query<Entity>,
    meshes: Query<Entity, With<Mesh3d>>,
    parents: Query<&ChildOf>,
    hidden: Query<(), With<Hidden>>,
    too_far: Query<(), With<OutOfDrawRange>>,
    buildings: Query<&Building>,
    cars: Query<Has<OutOfDrawRange>, With<Car>>,
    walkers: Query<(), With<Pedestrian>>,
    glows: Query<(), With<Glow>>,
) {
    let mut now = Counts {
        alive: all.iter().len() as u32,
        triangles: stats.triangles,
        out_of_view: stats.profile.culled_meshes,
        ..Counts::default()
    };
    // A mesh the game has hidden (the grounds in the other piece sizes: `Hidden` on
    // an object hides its pieces too) does not count. The draw distance marks each
    // mesh by itself: every piece of the ground has its own distance.
    for entity in &meshes {
        if !tour::marked(entity, &parents, &hidden) {
            now.meshes += 1;
            now.too_far += too_far.contains(entity) as u32;
        }
    }
    now.drawn = now.meshes.saturating_sub(now.too_far + now.out_of_view);
    for building in &buildings {
        now.detail[building.detail.min(2)] += 1;
    }
    let world = tiles.stats();
    (now.tiles, now.objects, now.props) = (world.tiles, world.pieces, world.props);
    for unseen in &cars {
        now.cars += 1;
        now.cars_unseen += unseen as u32;
    }
    now.walkers = walkers.iter().len() as u32;
    now.resting = left_out.map_or(0, |left_out| left_out.resting);
    now.glows = glows.iter().len() as u32;
    now.glows_drawn = stats.billboards;
    *counts = now;
}

fn hud(
    stats: Res<FrameStats>,
    counts: Res<Counts>,
    settings: Res<Settings>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let c = *counts;
    let draw = match settings.distance() {
        0.0 => "OFF".into(),
        metres => format!("{metres:.0} M"),
    };
    text.text = format!(
        "ALIVE {}  MESHES {}  DRAWN {}  TOO FAR {}  OUT OF VIEW {}\n\
         TRIANGLES {}  BUILDINGS FINE {} MIDDLE {} COARSE {}\n\
         TILES {}  OBJECTS {}  PROP FILES {}\n\
         CARS {} UNSEEN {}  WALKERS {} RESTING {}  GLOWS {} DRAWN {}\n\
         DRAW {}  FOG {}  PIECES {} M",
        c.alive,
        c.meshes,
        c.drawn,
        c.too_far,
        c.out_of_view,
        c.triangles,
        c.detail[0],
        c.detail[1],
        c.detail[2],
        c.tiles,
        c.objects,
        c.props,
        c.cars,
        c.cars_unseen,
        c.walkers,
        c.resting,
        c.glows,
        c.glows_drawn,
        draw,
        if settings.fog { "ON" } else { "OFF" },
        PIECES[settings.pieces],
    );
}
