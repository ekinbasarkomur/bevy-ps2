//! A large world streamed in pieces: square tiles of level loaded and unloaded around
//! the player, and the things placed in them spawned, loaded and drawn in finer or
//! coarser versions by their distance.
//!
//! ```ignore
//! app.insert_resource(Tiles::new("Field_{x:02}x{y:02}", 256.0).load_radius(300.0).spawn_radius(100.0));
//!
//! fn follow(mut tiles: ResMut<Tiles>, player: Single<&GlobalTransform, With<Player>>) {
//!     tiles.center_on(player.translation());
//! }
//!
//! fn walk(tiles: Res<Tiles>, scenes: Res<Scenes>, mut player: Single<&mut Character>) {
//!     let collision = tiles.collision(&scenes); // every loaded tile, as one level
//! }
//!
//! fn tile_in(mut loaded: MessageReader<TileLoaded>) {
//!     for tile in loaded.read() { /* place that tile's enemies */ }
//! }
//! ```
//!
//! Three distances decide everything, each with a margin (`hysteresis`) so that standing
//! at one does not make something come and go every frame:
//!
//! - **the load radius**: a tile is read into memory when its square comes within it of
//!   the player, and so is each prop (`PROP_<name>`) its `PropSpawn` objects place; both
//!   are given back beyond it;
//! - **the spawn radius**: each top-level object of a loaded tile (and everything under
//!   it) becomes entities within it and is despawned beyond it; a prop appears with its
//!   object once its file is in;
//! - **the version distances**: a prop made in several versions, `PROP_<name>` (the
//!   finest), `PROP_<name>_LOD1`, `PROP_<name>_LOD2` and so on, is drawn in the one for
//!   its distance, and only the versions near that distance are in memory.
//!
//! Memory is in fixed slots, so that tiles and props can leave in any order: every tile
//! slot and every prop slot has a stretch of video memory of its own (set in kilobytes),
//! taken once when streaming starts, and the meshes and scenes of what leaves are given
//! back one by one. A picture that several of them have (an image called `SHARED_...` in
//! Blender) is loaded once, beside the slots, and stays. The heap is shared; each slot's use is measured ([`TileStats`]) and
//! checked against its budget.
//!
//! Loading goes on a part at a time (a piece of a file, a stretch of a texture, some
//! triangles: see [`crate::scene`]'s `arrive`) within a time budget each frame, nearest
//! first; spawning is a few objects each frame, nearest first.
//!
//! `docs/tiles.md` is the guide.
use crate::grab::{Ledges, PIECE_SHIFT};
use crate::jobs;
use crate::render::Display;
use crate::render3d::Meshes;
use crate::scene::{
    Arriving, Collision, Link, Pieces, SceneError, SceneId, Scenes, SharedPictures,
};
use crate::sweep::{Nearest, SweepHit};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::message::{Message, Messages};
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Vec2, Vec3};
use bevy_transform::components::Transform;
use core::time::Duration;

/// A tile of the grid: its column (`x`, along the world's x axis) and row (`y`, along
/// the world's z axis), counted from the tile whose middle is the world's origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TileCoord {
    pub x: i32,
    pub y: i32,
}

impl TileCoord {
    pub const fn new(x: i32, y: i32) -> Self {
        TileCoord { x, y }
    }
}

/// A tile has come in: it is loaded, its collision is part of [`Tiles::collision`],
/// and its objects will be spawned as the player comes near them. Written before the
/// game's `Update` systems run, in the frame they first see the tile.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TileLoaded {
    pub tile: TileCoord,
    /// The tile's level (for [`Scenes::marker`] and the like; the scene's places are the
    /// tile's own, from its middle: add [`Tiles::origin_of`]). `None` for a tile that
    /// has no file (the sea).
    pub scene: Option<SceneId>,
}

/// A tile has left: its entities are despawned and its memory given back.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileUnloaded {
    pub tile: TileCoord,
}

/// A top-level object of a tile has been spawned (`root`, with the object and
/// everything under it inside), because the player came within its spawn radius.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceSpawned {
    pub tile: TileCoord,
    /// The object's number in the tile's scene (file order, as [`Scenes::object_named`]
    /// counts): with the tile, it names the object for good, so a game can keep what
    /// happened to it (a crate that was broken) and act on it here.
    pub object: usize,
    pub root: Entity,
}

/// A spawned object has been despawned: the player went beyond its spawn radius, or
/// its tile left. `root` no longer exists.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceDespawned {
    pub tile: TileCoord,
    pub object: usize,
    pub root: Entity,
}

/// What streaming has done and holds, for the screen, the tests and choosing budgets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TileStats {
    /// Tiles loaded now (with a file or without), and the most there ever were at once.
    pub tiles: u32,
    pub most_tiles: u32,
    /// Top-level objects spawned now, and spawned and despawned so far.
    pub pieces: u32,
    pub spawned: u32,
    pub despawned: u32,
    /// Prop versions in memory now, and the most at once.
    pub props: u32,
    pub most_props: u32,
    /// Prop versions drawn now that are not the one for their distance (it was not in
    /// yet), and how many version changes there have been.
    pub stand_ins: u32,
    pub swaps: u32,
    /// Parts of files loaded this frame, and the microseconds that took (the most in any
    /// one frame too).
    pub parts: u32,
    pub micros: u32,
    pub most_micros: u32,
    /// The longest single part so far, in microseconds: of the device's (one question to
    /// the disc, the stick or the network: a file opened, a piece read) and of the
    /// engine's own (what was read being worked out).
    pub most_device_micros: u32,
    pub most_part_micros: u32,
    /// The most heap one tile, and one prop version, has kept (bytes), and the most
    /// video memory one tile's and one prop's textures took (kilobytes).
    pub tile_heap: u32,
    pub prop_heap: u32,
    pub tile_video_kb: u32,
    pub prop_video_kb: u32,
    /// Pictures several tiles or props have in common (images called `SHARED_...` in
    /// Blender): in video memory once, outside the slots, and they stay.
    pub shared: u32,
    /// Times a tile or a prop could not be loaded yet because every slot was in use, and
    /// times a slot's heap budget was exceeded.
    pub waits: u32,
    pub over_budget: u32,
    /// Files that could not be read or were damaged (a missing tile is not one: it is
    /// the sea).
    pub errors: u32,
}

/// How a tile's name is made from its place in the grid.
enum Names {
    /// `{x}` and `{y}` (or `{x:02}`, zero-padded to that many digits) in a pattern, after
    /// the grid's axes are turned and its origin moved.
    Pattern {
        pattern: String,
        origin: TileCoord,
        flip: (bool, bool),
    },
    /// The game's own rule: `None` for a tile that does not exist.
    Rule(Box<dyn Fn(TileCoord) -> Option<String> + Send + Sync>),
}

impl Names {
    fn name(&self, tile: TileCoord) -> Option<String> {
        match self {
            Names::Rule(rule) => rule(tile),
            Names::Pattern {
                pattern,
                origin,
                flip,
            } => {
                let x = if flip.0 { -tile.x } else { tile.x } + origin.x;
                let y = if flip.1 { -tile.y } else { tile.y } + origin.y;
                Some(fill(pattern, x, y))
            }
        }
    }
}

/// A pattern with `{x}` and `{y}` (`{x:03}`: at least three digits, zeros in front)
/// filled in.
fn fill(pattern: &str, x: i32, y: i32) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        out.push_str(&rest[..open]);
        let inside = &rest[open + 1..open + close];
        let (key, width) = match inside.split_once(':') {
            Some((key, width)) => (key, width.trim_start_matches('0').parse().unwrap_or(0)),
            None => (inside, 0),
        };
        match key {
            "x" => out.push_str(&format!("{x:0width$}")),
            "y" => out.push_str(&format!("{y:0width$}")),
            _ => out.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// A stretch of video memory and the heap one tile or one prop version has kept.
#[derive(Clone, Copy, Default)]
struct Slot {
    /// Its stretch of video memory (first block, end) and the next free block in it.
    stretch: (u32, u32),
    next: u32,
    used: bool,
    /// Bytes of heap what is in it has kept.
    heap: usize,
}

impl Slot {
    fn new(stretch: (u32, u32)) -> Slot {
        Slot {
            stretch,
            next: stretch.0,
            used: false,
            heap: 0,
        }
    }

    /// Takes the slot for something new: its video memory empty again.
    fn take(&mut self) {
        self.used = true;
        self.next = self.stretch.0;
        self.heap = 0;
    }

    fn video_kb(&self) -> u32 {
        (self.next - self.stretch.0).div_ceil(4)
    }
}

/// A tile that is loaded (or loading).
struct Tile {
    coord: TileCoord,
    slot: Option<usize>,
    scene: Option<SceneId>,
    /// Still being loaded.
    loading: bool,
}

/// What a prop version is doing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Have {
    /// Not loaded.
    Out,
    /// Loading now.
    Coming,
    /// Loaded: the scene, and the prop slot it is in (`None` for a prop the game had
    /// loaded itself, which is never given back by streaming).
    In(SceneId, Option<usize>),
    /// No such file.
    Missing,
}

/// One version of a prop.
#[derive(Clone, Copy)]
struct Version {
    have: Have,
    /// Wanted in memory this frame by some object.
    wanted: bool,
    /// How near the nearest object that wants it is (to load the nearest first).
    nearest: f32,
}

/// A prop the tiles place, with its versions (finest first).
struct Prop {
    name: String,
    versions: Vec<Version>,
}

/// One `PropSpawn` object inside a top-level object.
struct PropUse {
    object: usize,
    /// Its place in the world.
    place: Vec3,
    prop: usize,
    /// Where each version from the second on starts, in metres; beyond `hide`, none.
    starts: Vec<f32>,
    hide: Option<f32>,
    load: f32,
    /// The version for its distance now (with the margin), and the one drawn with the
    /// entity holding it.
    level: usize,
    shown: Option<(usize, Entity)>,
}

/// A top-level object of a loaded tile: what is spawned and despawned as one.
struct Piece {
    tile: TileCoord,
    object: usize,
    /// The ball round its meshes, in the world.
    centre: Vec3,
    radius: f32,
    spawn: f32,
    root: Option<Entity>,
    /// The entity of each object of the tile's scene while spawned (placeholders for
    /// the objects of other pieces).
    entities: Vec<Entity>,
    props: Vec<PropUse>,
}

/// What is being loaded now.
enum Pending {
    Tile {
        coord: TileCoord,
        slot: usize,
        /// Its scene once all of it is in: its objects are what is left.
        scene: Option<SceneId>,
        loading: Arriving,
    },
    Prop {
        prop: usize,
        version: usize,
        slot: usize,
        loading: Arriving,
    },
}

/// A world of square tiles streamed around the player, and the props in them; also one
/// level alone ([`Tiles::level`]) whose props come and go by distance. See the
/// [module documentation](self) and `docs/tiles.md`.
///
/// Every setting has a default; FFNano's world, for example, would be
/// `Tiles::new("Tile_{x:02}x{y:02}", 512.0).around(1)`.
#[derive(Resource)]
#[component(on_add = enlist)]
pub struct Tiles {
    size: f32,
    names: Names,
    around: Option<(i32, i32)>,
    limits: Option<(TileCoord, TileCoord)>,
    load_radius: f32,
    prop_radius: Option<f32>,
    spawn_radius: f32,
    hysteresis: f32,
    preload: f32,
    budget_micros: u32,
    spawns_per_frame: u32,
    tile_slots: Option<usize>,
    tile_video_kb: u32,
    tile_heap_kb: u32,
    prop_slots: usize,
    prop_video_kb: u32,
    prop_heap_kb: u32,
    lod_distances: Vec<f32>,
    prop_lods: Vec<(String, Vec<f32>)>,
    lod_hide: Option<f32>,
    seam_margin: f32,

    centre: Option<Vec3>,
    started: bool,
    /// Tiles the naming rule said do not exist.
    absent: Vec<TileCoord>,
    collision_scene: Option<SceneId>,
    ledges: Ledges,
    slots: Vec<Slot>,
    prop_slots_used: Vec<Slot>,
    tiles: Vec<Tile>,
    props: Vec<Prop>,
    pieces: Vec<Piece>,
    pending: Option<Pending>,
    link: Link,
    shared: SharedPictures,
    stats: TileStats,
    /// Pieces near enough to spawn, nearest first: kept, so as not to allocate every frame.
    queue: Vec<(f32, usize)>,
}

impl Tiles {
    /// A world of tiles `size` metres a side, named by `pattern`: `{x}` and `{y}` are
    /// the tile's column and row, `{x:02}` the same with at least two digits.
    /// `Tiles::new("Tile_{x:02}x{y:02}", 512.0)` loads `LVL_Tile_03x07` (with
    /// `COL_Tile_03x07`) for tile (3, 7). Each tile's files are exported around the
    /// tile's middle; tile (0, 0)'s middle is the world's origin. A tile with no file
    /// is empty (the sea).
    pub fn new(pattern: &str, size: f32) -> Tiles {
        Tiles::with_names(
            Names::Pattern {
                pattern: String::from(pattern),
                origin: TileCoord::default(),
                flip: (false, false),
            },
            size.max(1.0),
        )
    }

    /// One level that is always there, `LVL_<name>` and its `COL_<name>`, with its
    /// objects spawned and its props loaded by distance as in a world of tiles.
    pub fn level(name: &str) -> Tiles {
        let name = String::from(name);
        Tiles::with_names(
            Names::Rule(Box::new(move |tile| {
                (tile == TileCoord::default()).then(|| name.clone())
            })),
            1.0e7,
        )
        .around(0)
    }

    fn with_names(names: Names, size: f32) -> Tiles {
        Tiles {
            size,
            names,
            around: None,
            limits: None,
            load_radius: size,
            prop_radius: None,
            spawn_radius: 100.0,
            hysteresis: 8.0,
            preload: 10.0,
            budget_micros: 4000,
            spawns_per_frame: 8,
            tile_slots: None,
            tile_video_kb: 64,
            tile_heap_kb: 2048,
            prop_slots: 16,
            prop_video_kb: 16,
            prop_heap_kb: 256,
            lod_distances: Vec::new(),
            prop_lods: Vec::new(),
            lod_hide: None,
            seam_margin: 0.05,
            centre: None,
            started: false,
            absent: Vec::new(),
            collision_scene: None,
            ledges: Ledges::default(),
            slots: Vec::new(),
            prop_slots_used: Vec::new(),
            tiles: Vec::new(),
            props: Vec::new(),
            pieces: Vec::new(),
            pending: None,
            link: Link::default(),
            shared: Vec::new(),
            stats: TileStats::default(),
            queue: Vec::new(),
        }
    }

    /// Names tiles by the game's own rule instead of a pattern: `None` for a tile that
    /// does not exist (no file is looked for).
    pub fn named(
        mut self,
        rule: impl Fn(TileCoord) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        self.names = Names::Rule(Box::new(rule));
        self
    }

    /// For a pattern: the number the name gives the tile whose middle is the world's
    /// origin (names that count from a corner: `origin(8, 8)` names tile (0, 0)
    /// `..._08x08`).
    pub fn origin(mut self, x: i32, y: i32) -> Self {
        if let Names::Pattern { origin, .. } = &mut self.names {
            *origin = TileCoord::new(x, y);
        }
        self
    }

    /// For a pattern: names count the other way along x (`flip_x`: towards −x) or along
    /// the rows (`flip_y`: towards −z, "north" in Blender's top view).
    pub fn flip(mut self, flip_x: bool, flip_y: bool) -> Self {
        if let Names::Pattern { flip, .. } = &mut self.names {
            *flip = (flip_x, flip_y);
        }
        self
    }

    /// Keeps a rectangle of tiles loaded instead of those within the load radius: the
    /// player's tile and `rings` around it each way (1: 3 x 3).
    pub fn around(self, rings: i32) -> Self {
        self.around_xy(rings, rings)
    }

    /// [`Tiles::around`] with a different number of rings along x and along the rows.
    pub fn around_xy(mut self, x: i32, y: i32) -> Self {
        self.around = Some((x.max(0), y.max(0)));
        self
    }

    /// Only tiles from `low` to `high` (both included) exist; others are not looked for.
    pub fn limits(mut self, low: TileCoord, high: TileCoord) -> Self {
        self.limits = Some((low, high));
        self
    }

    /// Metres from the player within which tiles are loaded (unless [`Tiles::around`]
    /// is used), and props too unless [`Tiles::prop_radius`] says otherwise. The tile
    /// size unless set.
    pub fn load_radius(mut self, metres: f32) -> Self {
        self.load_radius = metres.max(0.0);
        self
    }

    /// Metres from the player within which props are loaded, if not the load radius (a
    /// `LoadRadius` property on a `PropSpawn` object is its own). A prop is only known
    /// once its tile is loaded: a radius beyond the tiles' sees no further.
    pub fn prop_radius(mut self, metres: f32) -> Self {
        self.prop_radius = Some(metres.max(0.0));
        self
    }

    /// Metres from the player within which a tile's objects are spawned (100 unless
    /// set; a `SpawnRadius` property on an object is its own).
    pub fn spawn_radius(mut self, metres: f32) -> Self {
        self.spawn_radius = metres.max(0.0);
        self
    }

    /// Metres past a distance before what came in at it goes again (8 unless set): the
    /// margin that stops things flickering in and out at the edge.
    pub fn hysteresis(mut self, metres: f32) -> Self {
        self.hysteresis = metres.max(0.0);
        self
    }

    /// Metres before a version's distance at which it is loaded, so it is in memory by
    /// the time it is needed (10 unless set).
    pub fn preload(mut self, metres: f32) -> Self {
        self.preload = metres.max(0.0);
        self
    }

    /// Microseconds of loading each frame at most (4000 unless set; one part always).
    pub fn budget_micros(mut self, micros: u32) -> Self {
        self.budget_micros = micros;
        self
    }

    /// Objects spawned (or props swapped) each frame at most (8 unless set).
    pub fn spawns_per_frame(mut self, count: u32) -> Self {
        self.spawns_per_frame = count.max(1);
        self
    }

    /// Tile slots: how many tiles can be in memory at once. Unless set, as many as the
    /// rectangle or the load radius can ask for, and one row more for those coming in.
    pub fn tile_slots(mut self, count: usize) -> Self {
        self.tile_slots = Some(count.max(1));
        self
    }

    /// The video memory of each tile slot, in kilobytes (64 unless set), and the heap a
    /// tile may keep (2048 KB unless set; over it, [`TileStats::over_budget`] counts).
    pub fn tile_budget(mut self, video_kb: u32, heap_kb: u32) -> Self {
        self.tile_video_kb = video_kb;
        self.tile_heap_kb = heap_kb;
        self
    }

    /// Prop slots: how many prop versions can be in memory at once (16 unless set), the
    /// video memory of each in kilobytes (16) and the heap each may keep (256 KB).
    pub fn prop_budget(mut self, count: usize, video_kb: u32, heap_kb: u32) -> Self {
        self.prop_slots = count;
        self.prop_video_kb = video_kb;
        self.prop_heap_kb = heap_kb;
        self
    }

    /// Where each coarser version of every prop takes over, in metres from the prop:
    /// `[30.0, 80.0]` draws `PROP_<name>` up to 30 m, `PROP_<name>_LOD1` up to 80 m and
    /// `PROP_<name>_LOD2` beyond. Empty (the default): one version. A prop's own
    /// ([`Tiles::prop_lods`]) or its object's `PropLodDistances` property comes first.
    pub fn lod_distances(mut self, metres: &[f32]) -> Self {
        self.lod_distances = metres.to_vec();
        self
    }

    /// [`Tiles::lod_distances`] for the prop `PROP_<name>` alone.
    pub fn prop_lods(mut self, name: &str, metres: &[f32]) -> Self {
        self.prop_lods.push((String::from(name), metres.to_vec()));
        self
    }

    /// Beyond this many metres a prop is not drawn at all (its object's `LodHide`
    /// property comes first). Unless set, props are drawn as far as they are spawned.
    pub fn lod_hide(mut self, metres: f32) -> Self {
        self.lod_hide = Some(metres);
        self
    }

    /// Ledges within this many metres of a tile's edge and along it are left out (0.05
    /// unless set): an edge of the ground where two tiles meet is no ledge.
    pub fn seam_margin(mut self, metres: f32) -> Self {
        self.seam_margin = metres;
        self
    }

    /// Where the player is: call it every frame. The tiles and objects around it are
    /// loaded, spawned and given back before the next frame's `Update`.
    pub fn center_on(&mut self, point: Vec3) {
        self.centre = Some(point);
    }

    /// The tile that holds `point`.
    pub fn tile_at(&self, point: Vec3) -> TileCoord {
        let at = |v: f32| bevy_math::ops::floor(v / self.size + 0.5) as i32;
        TileCoord::new(at(point.x), at(point.z))
    }

    /// Where a tile's middle is in the world: its files' origin.
    pub fn origin_of(&self, tile: TileCoord) -> Vec3 {
        Vec3::new(tile.x as f32 * self.size, 0.0, tile.y as f32 * self.size)
    }

    /// The name the tile's files have (without `LVL_`/`COL_`), or `None` if it does not
    /// exist.
    pub fn name_of(&self, tile: TileCoord) -> Option<String> {
        if let Some((low, high)) = self.limits
            && (tile.x < low.x || tile.y < low.y || tile.x > high.x || tile.y > high.y)
        {
            return None;
        }
        self.names.name(tile)
    }

    /// Whether the tile exists: within the limits, and named (by a rule that may say
    /// `None`). A tile that exists and has no file is the sea.
    fn exists(&self, tile: TileCoord) -> bool {
        if let Some((low, high)) = self.limits
            && (tile.x < low.x || tile.y < low.y || tile.x > high.x || tile.y > high.y)
        {
            return false;
        }
        // (A rule is asked once: what it said no to is remembered, so that nothing is
        // made every frame for the tiles round the edge of the world.)
        !self.absent.contains(&tile)
    }

    /// The scene of a loaded tile (`None` too for the sea).
    pub fn scene_of(&self, tile: TileCoord) -> Option<SceneId> {
        self.tiles
            .iter()
            .find(|t| t.coord == tile && !t.loading)
            .and_then(|t| t.scene)
    }

    /// The side of a tile, in metres.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// What every loaded tile collides with, as one level: for a [`Character`](crate::Character),
    /// rays, sweeps and [`Climb`](crate::Climb). Empty before streaming has started.
    pub fn collision<'a>(&self, scenes: &'a Scenes) -> &'a Collision {
        self.collision_scene
            .and_then(|scene| scenes.collision(scene))
            .unwrap_or(&EMPTY)
    }

    /// The scene that holds [`Tiles::collision`]: name it where a level is named (a
    /// [`FollowCamera`](crate::FollowCamera)'s walls). Blob shadows find its ground by
    /// themselves.
    pub fn collision_scene(&self) -> Option<SceneId> {
        self.collision_scene
    }

    /// The grab points of every loaded tile, without those along the tiles' edges.
    pub fn ledges(&self) -> &Ledges {
        &self.ledges
    }

    /// The tiles loaded now, with their scenes (`None`: no file).
    pub fn loaded(&self) -> impl Iterator<Item = (TileCoord, Option<SceneId>)> + '_ {
        self.tiles
            .iter()
            .filter(|tile| !tile.loading)
            .map(|tile| (tile.coord, tile.scene))
    }

    /// Whether the tile is loaded.
    pub fn is_loaded(&self, tile: TileCoord) -> bool {
        self.tiles.iter().any(|t| t.coord == tile && !t.loading)
    }

    /// The root of a tile's top-level object while it is spawned.
    pub fn piece(&self, tile: TileCoord, object: usize) -> Option<Entity> {
        self.pieces
            .iter()
            .find(|piece| piece.tile == tile && piece.object == object)
            .and_then(|piece| piece.root)
    }

    /// Whether version `version` (0: the finest) of the prop `PROP_<name>` is in memory.
    pub fn prop_loaded(&self, name: &str, version: usize) -> bool {
        self.props
            .iter()
            .find(|prop| prop.name == name)
            .and_then(|prop| prop.versions.get(version))
            .is_some_and(|v| matches!(v.have, Have::In(..)))
    }

    /// For the `PropSpawn` object `object` of a tile: which version of its prop is
    /// drawn (0: the finest), if one is.
    pub fn prop_shown(&self, tile: TileCoord, object: usize) -> Option<usize> {
        self.pieces
            .iter()
            .filter(|piece| piece.tile == tile)
            .flat_map(|piece| &piece.props)
            .find(|used| used.object == object)
            .and_then(|used| used.shown.map(|(version, _)| version))
    }

    /// Whether anything is being loaded, or waits to be.
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    /// What streaming has done and holds.
    pub fn stats(&self) -> TileStats {
        self.stats
    }

    /// The video memory streaming takes for good once started, in kilobytes: every tile
    /// slot's and every prop slot's.
    pub fn video_kb(&self) -> u32 {
        self.slot_count() as u32 * self.tile_video_kb + self.prop_slots as u32 * self.prop_video_kb
    }

    /// How many tile slots there are.
    pub fn slot_count(&self) -> usize {
        if let Some(count) = self.tile_slots {
            return count;
        }
        let (wide, deep) = match self.around {
            Some((x, y)) => (2 * x as usize + 1, 2 * y as usize + 1),
            None => {
                // The most squares a circle of the load radius can touch.
                let across = bevy_math::ops::ceil(2.0 * self.load_radius / self.size) as usize + 1;
                (across, across)
            }
        };
        let mut count = wide * deep + wide.max(deep);
        // No more than there are tiles within the limits.
        if let Some((low, high)) = self.limits {
            let across = (high.x - low.x + 1).max(0) as usize;
            let deep = (high.y - low.y + 1).max(0) as usize;
            count = count.min(across * deep);
        }
        if self.size >= 1.0e6 { 1 } else { count.max(1) }
    }

    /// Whether the tile should be loaded with the player at `centre`: `keep` for one
    /// that is loaded already (it may stay a margin further).
    fn wants(&self, centre: Vec3, tile: TileCoord, keep: bool) -> bool {
        if let Some((x, y)) = self.around {
            // In the rectangle round the player's tile; one that is loaded stays while
            // the player is within the margin of the tile it would be in the rectangle of.
            let inside = |at: Vec3| {
                let here = self.tile_at(at);
                (tile.x - here.x).abs() <= x && (tile.y - here.y).abs() <= y
            };
            if inside(centre) {
                return true;
            }
            let h = self.hysteresis;
            return keep
                && [(h, 0.0), (-h, 0.0), (0.0, h), (0.0, -h)]
                    .iter()
                    .any(|&(dx, dz)| inside(centre + Vec3::new(dx, 0.0, dz)));
        }
        let reach = self.load_radius + if keep { self.hysteresis } else { 0.0 };
        self.square_distance(centre, tile) <= reach
    }

    /// Metres from `point` to the nearest point of the tile's square, seen from above.
    fn square_distance(&self, point: Vec3, tile: TileCoord) -> f32 {
        if self.size >= 1.0e6 {
            return 0.0;
        }
        let middle = self.origin_of(tile);
        let half = self.size * 0.5;
        let dx = ((point.x - middle.x).abs() - half).max(0.0);
        let dz = ((point.z - middle.z).abs() - half).max(0.0);
        ps2_rt::float::sqrt(dx * dx + dz * dz)
    }
}

/// The collision of no tile, before streaming starts.
static EMPTY: Collision = Collision {
    triangles: Vec::new(),
    cells: Vec::new(),
    origin: Vec2::ZERO,
    size: (0, 0),
    cell: crate::scene::CELL,
    pieces: None,
};

fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_early::<Tiles>(&mut world, job);
    world.commands().queue(|world: &mut World| {
        world.init_resource::<Messages<TileLoaded>>();
        world.init_resource::<Messages<TileUnloaded>>();
        world.init_resource::<Messages<PieceSpawned>>();
        world.init_resource::<Messages<PieceDespawned>>();
    });
}

/// The collision of every loaded tile: each tile's, by its slot.
#[derive(Default)]
struct TileCollision {
    parts: Vec<Option<Collision>>,
}

impl TileCollision {
    fn each_part(&self) -> impl Iterator<Item = (usize, &Collision)> {
        self.parts
            .iter()
            .enumerate()
            .filter_map(|(place, part)| part.as_ref().map(|part| (place << PIECE_SHIFT, part)))
    }
}

impl Pieces for TileCollision {
    fn surface(&self, point: Vec3, step: f32, floor: f32) -> Option<(f32, Vec3)> {
        self.each_part()
            .filter_map(|(_, part)| part.surface_raw(point, step, floor))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    fn push_out(&self, centre: Vec3, radius: f32, floor: f32) -> Vec3 {
        self.each_part().fold(centre, |centre, (_, part)| {
            part.push_out_of(centre, radius, floor)
        })
    }

    fn cast(&self, from: Vec3, along: Vec3) -> Option<(f32, Vec3)> {
        self.each_part()
            .filter_map(|(_, part)| part.cast(from, along))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    fn sweep(&self, from: Vec3, to: Vec3, radius: f32, half: f32) -> Option<SweepHit> {
        self.each_part()
            .filter_map(|(base, part)| {
                part.sweep(from, to, radius, half).map(|mut hit| {
                    hit.triangle |= base;
                    hit
                })
            })
            .min_by(|a, b| a.time.total_cmp(&b.time))
    }

    fn closest(&self, point: Vec3, max_distance: f32) -> Option<Nearest> {
        self.each_part()
            .filter_map(|(base, part)| {
                part.closest_point(point, max_distance).map(|mut near| {
                    near.triangle |= base;
                    near
                })
            })
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    fn overlapping(
        &self,
        centre: Vec3,
        radius: f32,
        half: f32,
        each: &mut dyn FnMut(usize) -> bool,
    ) {
        let mut going = true;
        for (base, part) in self.each_part() {
            part.overlapping(centre, radius, half, |number| {
                going = each(number | base);
                going
            });
            if !going {
                return;
            }
        }
    }

    fn triangle(&self, index: usize) -> Option<[Vec3; 3]> {
        let part = self.parts.get(index >> PIECE_SHIFT)?.as_ref()?;
        part.triangle(index & ((1 << PIECE_SHIFT) - 1))
    }

    fn len(&self) -> usize {
        self.each_part().map(|(_, part)| part.len()).sum()
    }

    fn each(&self, each: &mut dyn FnMut(usize, &Collision)) {
        for (base, part) in self.each_part() {
            each(base, part);
        }
    }

    fn as_any(&mut self) -> &mut dyn core::any::Any {
        self
    }
}

impl Collision {
    /// Moves every triangle by `by`.
    fn translate(&mut self, by: Vec3) {
        for triangle in &mut self.triangles {
            for corner in triangle {
                *corner += by;
            }
        }
        self.origin += Vec2::new(by.x, by.z);
    }

    /// The collision of several tiles, empty to begin with.
    fn of_tiles() -> Collision {
        let mut collision = Collision::from_triangles(Vec::new());
        collision.pieces = Some(crate::scene::PiecesBox::new(Box::new(
            TileCollision::default(),
        )));
        collision
    }

    fn tiles_mut(&mut self) -> Option<&mut TileCollision> {
        self.pieces
            .as_mut()?
            .as_any()
            .downcast_mut::<TileCollision>()
    }
}

/// What [`run`] reads and changes.
type Streaming<'w, 's> = (
    Commands<'w, 's>,
    ResMut<'w, Tiles>,
    ResMut<'w, Scenes>,
    ResMut<'w, Display>,
    ResMut<'w, Meshes>,
    (
        ResMut<'w, Messages<TileLoaded>>,
        ResMut<'w, Messages<TileUnloaded>>,
        ResMut<'w, Messages<PieceSpawned>>,
        ResMut<'w, Messages<PieceDespawned>>,
    ),
);

fn job(world: &mut World, state: &mut jobs::State, _: Duration) {
    jobs::with::<Streaming>(
        world,
        state,
        |(commands, tiles, scenes, display, meshes, messages)| {
            run(commands, tiles, scenes, display, meshes, messages)
        },
    );
}

/// The messages streaming writes.
type Out<'a> = (
    &'a mut Messages<TileLoaded>,
    &'a mut Messages<TileUnloaded>,
    &'a mut Messages<PieceSpawned>,
    &'a mut Messages<PieceDespawned>,
);

/// The four kinds of message the tiles send.
type AllMessages<'w> = (
    ResMut<'w, Messages<TileLoaded>>,
    ResMut<'w, Messages<TileUnloaded>>,
    ResMut<'w, Messages<PieceSpawned>>,
    ResMut<'w, Messages<PieceDespawned>>,
);

fn run(
    mut commands: Commands,
    mut tiles: ResMut<Tiles>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut messages: AllMessages,
) {
    messages.0.update();
    messages.1.update();
    messages.2.update();
    messages.3.update();
    let out: Out = (
        &mut messages.0,
        &mut messages.1,
        &mut messages.2,
        &mut messages.3,
    );
    let tiles = &mut *tiles;
    let Some(centre) = tiles.centre else {
        return;
    };
    let (scenes, display, meshes) = (&mut *scenes, &mut *display, &mut *meshes);
    if !tiles.started {
        start(tiles, scenes, display);
    }
    tiles.stats.parts = 0;
    tiles.stats.micros = 0;
    unload_far_tiles(
        tiles,
        centre,
        &mut commands,
        scenes,
        display,
        meshes,
        out.1,
        out.3,
    );
    choose_props(tiles, centre);
    release_unwanted_props(tiles, scenes, display, meshes);
    spawn_and_despawn(tiles, centre, &mut commands, scenes, out.2, out.3);
    load(tiles, centre, scenes, display, meshes, out.0);
    tiles.stats.most_micros = tiles.stats.most_micros.max(tiles.stats.micros);
    tiles.stats.tiles = tiles.tiles.iter().filter(|tile| !tile.loading).count() as u32;
    tiles.stats.most_tiles = tiles.stats.most_tiles.max(tiles.tiles.len() as u32);
    tiles.stats.pieces = tiles
        .pieces
        .iter()
        .filter(|piece| piece.root.is_some())
        .count() as u32;
    let props = tiles
        .props
        .iter()
        .flat_map(|prop| &prop.versions)
        .filter(|v| matches!(v.have, Have::In(..)))
        .count() as u32;
    tiles.stats.props = props;
    tiles.stats.most_props = tiles.stats.most_props.max(props);
}

/// The first frame: the slots' video memory, and the collision every tile goes into.
fn start(tiles: &mut Tiles, scenes: &mut Scenes, display: &mut Display) {
    tiles.started = true;
    tiles.collision_scene = Some(scenes.add_collision(Collision::of_tiles()));
    let count = tiles.slot_count();
    tiles.slots = (0..count)
        .map(|_| Slot::new(display.reserve_texture_stretch(tiles.tile_video_kb)))
        .collect();
    tiles.prop_slots_used = (0..tiles.prop_slots)
        .map(|_| Slot::new(display.reserve_texture_stretch(tiles.prop_video_kb)))
        .collect();
}

#[allow(clippy::too_many_arguments)]
fn unload_far_tiles(
    tiles: &mut Tiles,
    centre: Vec3,
    commands: &mut Commands,
    scenes: &mut Scenes,
    display: &mut Display,
    meshes: &mut Meshes,
    left: &mut Messages<TileUnloaded>,
    despawned: &mut Messages<PieceDespawned>,
) {
    let mut index = 0;
    while index < tiles.tiles.len() {
        let tile = &tiles.tiles[index];
        if tile.loading || tiles.wants(centre, tile.coord, true) {
            index += 1;
            continue;
        }
        unload_tile(
            tiles, index, commands, scenes, display, meshes, left, despawned,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn unload_tile(
    tiles: &mut Tiles,
    index: usize,
    commands: &mut Commands,
    scenes: &mut Scenes,
    display: &mut Display,
    meshes: &mut Meshes,
    left: &mut Messages<TileUnloaded>,
    despawned: &mut Messages<PieceDespawned>,
) {
    let tile = tiles.tiles.swap_remove(index);
    let mut at = 0;
    while at < tiles.pieces.len() {
        if tiles.pieces[at].tile != tile.coord {
            at += 1;
            continue;
        }
        let piece = tiles.pieces.swap_remove(at);
        if let Some(root) = piece.root {
            commands.entity(root).try_despawn();
            despawned.write(PieceDespawned {
                tile: tile.coord,
                object: piece.object,
                root,
            });
            tiles.stats.despawned += 1;
        }
    }
    if let Some(slot) = tile.slot {
        let before = 0;
        if let Some(scene) = tile.scene {
            scenes.release(scene, display, meshes, &tiles.shared);
        }
        if let Some(collision) = tiles
            .collision_scene
            .and_then(|scene| scenes.collision_mut(scene))
            .and_then(Collision::tiles_mut)
            && let Some(part) = collision.parts.get_mut(slot)
        {
            *part = None;
        }
        if let Some(piece) = tiles.ledges.pieces.get_mut(slot) {
            *piece = None;
        }
        let _ = before;
        tiles.slots[slot].used = false;
    }
    left.write(TileUnloaded { tile: tile.coord });
}

/// Which prop versions each object wants in memory, and which it draws.
fn choose_props(tiles: &mut Tiles, centre: Vec3) {
    for prop in &mut tiles.props {
        for version in &mut prop.versions {
            version.wanted = false;
            version.nearest = f32::MAX;
        }
    }
    let (hysteresis, preload) = (tiles.hysteresis, tiles.preload);
    for piece in &mut tiles.pieces {
        for used in &mut piece.props {
            let distance = ps2_rt::float::sqrt((used.place - centre).length_squared());
            used.level = level_at(&used.starts, used.level, distance, hysteresis);
            let versions = &mut tiles.props[used.prop].versions;
            let loaded = |v: &Version| matches!(v.have, Have::In(..) | Have::Coming);
            for (number, version) in versions.iter_mut().enumerate() {
                // The stretch of distances this version is drawn at, a little wider: so
                // it is in by the time it is needed, and not dropped at once after.
                let from = if number == 0 {
                    0.0
                } else {
                    used.starts[number - 1]
                };
                let to = used.starts.get(number).copied().unwrap_or(f32::MAX);
                let to = match used.hide {
                    Some(hide) => to.min(hide),
                    None => to,
                };
                let margin = preload + if loaded(version) { hysteresis } else { 0.0 };
                let load = used.load + if loaded(version) { hysteresis } else { 0.0 };
                if distance + margin >= from && distance - margin <= to && distance <= load {
                    version.wanted = true;
                    version.nearest = version.nearest.min(distance);
                }
            }
        }
    }
}

/// Which version to draw at `distance`, where version `n` (from 1) starts at
/// `starts[n - 1]` and `current` is drawn: a coarser one only from `margin` metres past
/// its start, a finer one only from `margin` inside.
fn level_at(starts: &[f32], current: usize, distance: f32, margin: f32) -> usize {
    let mut level = current.min(starts.len());
    while level < starts.len() && distance >= starts[level] + margin {
        level += 1;
    }
    while level > 0 && distance < starts[level - 1] - margin {
        level -= 1;
    }
    level
}

/// Gives back the prop versions nobody wants and nobody draws.
fn release_unwanted_props(
    tiles: &mut Tiles,
    scenes: &mut Scenes,
    display: &mut Display,
    meshes: &mut Meshes,
) {
    for prop_index in 0..tiles.props.len() {
        for number in 0..tiles.props[prop_index].versions.len() {
            let version = tiles.props[prop_index].versions[number];
            let Have::In(scene, slot) = version.have else {
                continue;
            };
            if version.wanted {
                continue;
            }
            let shown = tiles
                .pieces
                .iter()
                .flat_map(|piece| &piece.props)
                .any(|used| {
                    used.prop == prop_index && used.shown.is_some_and(|(v, _)| v == number)
                });
            if shown {
                continue;
            }
            if let Some(slot) = slot {
                scenes.release(scene, display, meshes, &tiles.shared);
                tiles.prop_slots_used[slot].used = false;
            }
            tiles.props[prop_index].versions[number].have = Have::Out;
        }
    }
}

/// Spawns the objects that came within their spawn radius, despawns those beyond it,
/// and puts in each spawned object's prop the version for its distance.
fn spawn_and_despawn(
    tiles: &mut Tiles,
    centre: Vec3,
    commands: &mut Commands,
    scenes: &mut Scenes,
    spawned: &mut Messages<PieceSpawned>,
    despawned: &mut Messages<PieceDespawned>,
) {
    let hysteresis = tiles.hysteresis;
    tiles.queue.clear();
    for (index, piece) in tiles.pieces.iter_mut().enumerate() {
        let gap =
            (ps2_rt::float::sqrt((piece.centre - centre).length_squared()) - piece.radius).max(0.0);
        match piece.root {
            Some(root) if gap > piece.spawn + hysteresis => {
                commands.entity(root).try_despawn();
                piece.root = None;
                for used in &mut piece.props {
                    used.shown = None;
                }
                despawned.write(PieceDespawned {
                    tile: piece.tile,
                    object: piece.object,
                    root,
                });
                tiles.stats.despawned += 1;
            }
            None if gap <= piece.spawn => tiles.queue.push((gap, index)),
            _ => {}
        }
    }
    tiles.queue.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut budget = tiles.spawns_per_frame;
    for at in 0..tiles.queue.len() {
        if budget == 0 {
            break;
        }
        let index = tiles.queue[at].1;
        let piece = &tiles.pieces[index];
        let Some(scene) = tiles
            .tiles
            .iter()
            .find(|tile| tile.coord == piece.tile)
            .and_then(|tile| tile.scene)
        else {
            continue;
        };
        let origin = tiles.origin_of(piece.tile);
        let root = commands
            .spawn((Transform::from_translation(origin), Name::new("tile piece")))
            .id();
        let entities = scenes.spawn_part(scene, root, commands, Some(piece.object), Some(&[]));
        let piece = &mut tiles.pieces[index];
        piece.root = Some(root);
        piece.entities = entities;
        spawned.write(PieceSpawned {
            tile: piece.tile,
            object: piece.object,
            root,
        });
        tiles.stats.spawned += 1;
        budget -= 1;
    }
    // Props: the version for the distance, or the nearest one there is meanwhile.
    tiles.stats.stand_ins = 0;
    for piece in &mut tiles.pieces {
        if piece.root.is_none() {
            continue;
        }
        for used in &mut piece.props {
            let versions = &tiles.props[used.prop].versions;
            let distance = ps2_rt::float::sqrt((used.place - centre).length_squared());
            let hidden = used.hide.is_some_and(|hide| distance > hide + hysteresis)
                || (used.hide.is_some_and(|hide| distance > hide) && used.shown.is_none());
            let wanted = if hidden {
                None
            } else {
                let have = |v: usize| matches!(versions[v].have, Have::In(..));
                if have(used.level) {
                    Some(used.level)
                } else {
                    // A stand-in: the loaded version nearest to the one wanted.
                    (0..versions.len())
                        .filter(|&v| have(v))
                        .min_by_key(|&v| v.abs_diff(used.level))
                }
            };
            if wanted.is_some_and(|v| v != used.level) {
                tiles.stats.stand_ins += 1;
            }
            if wanted == used.shown.map(|(v, _)| v) {
                continue;
            }
            if budget == 0 {
                continue;
            }
            budget -= 1;
            if let Some((_, child)) = used.shown.take() {
                commands.entity(child).try_despawn();
            }
            let Some(version) = wanted else {
                continue;
            };
            let Have::In(scene, _) = versions[version].have else {
                continue;
            };
            let Some(&holder) = piece.entities.get(used.object) else {
                continue;
            };
            if holder == Entity::PLACEHOLDER {
                continue;
            }
            let child = commands
                .spawn((Transform::IDENTITY, ChildOf(holder), Name::new("prop")))
                .id();
            scenes.spawn_under(scene, child, commands);
            used.shown = Some((version, child));
            tiles.stats.swaps += 1;
        }
    }
}

/// Loads, within the frame's budget: the tile being loaded or the nearest wanted one,
/// then the nearest wanted prop version.
///
/// A question to the device cannot be cut short, so one that would by the last ones'
/// times end too late waits for the next frame, where it is first.
fn load(
    tiles: &mut Tiles,
    centre: Vec3,
    scenes: &mut Scenes,
    display: &mut Display,
    meshes: &mut Meshes,
    loaded: &mut Messages<TileLoaded>,
) {
    let begin = ps2_rt::time::cycles();
    loop {
        if tiles.pending.is_none() && !start_next(tiles, centre, scenes, display, meshes) {
            break;
        }
        let ask = match &tiles.pending {
            Some(Pending::Tile { scene: Some(_), .. }) | None => None,
            Some(Pending::Tile { loading, .. } | Pending::Prop { loading, .. }) => loading.asks(),
        };
        let before = ps2_rt::time::micros(ps2_rt::time::cycles().wrapping_sub(begin));
        if let Some(ask) = ask
            && tiles.stats.parts > 0
            && !tiles.link.fits(ask, before, tiles.budget_micros)
        {
            break;
        }
        step(tiles, scenes, display, meshes, loaded);
        let spent = ps2_rt::time::micros(ps2_rt::time::cycles().wrapping_sub(begin));
        tiles.stats.micros = spent;
        let most = match ask {
            Some(_) => &mut tiles.stats.most_device_micros,
            None => &mut tiles.stats.most_part_micros,
        };
        *most = (*most).max(spent - before);
        if spent >= tiles.budget_micros {
            break;
        }
    }
}

/// Starts loading the nearest tile or prop version wanted and not loaded. False if
/// there is none (or no slot for it).
fn start_next(
    tiles: &mut Tiles,
    centre: Vec3,
    scenes: &mut Scenes,
    display: &mut Display,
    meshes: &mut Meshes,
) -> bool {
    // Tiles first: what is in them cannot be known before.
    let here = tiles.tile_at(centre);
    let (rx, ry) = match tiles.around {
        Some(rings) => rings,
        None => {
            let reach = bevy_math::ops::ceil(tiles.load_radius / tiles.size) as i32 + 1;
            (reach, reach)
        }
    };
    let mut best: Option<(f32, TileCoord)> = None;
    for y in here.y - ry..=here.y + ry {
        for x in here.x - rx..=here.x + rx {
            let coord = TileCoord::new(x, y);
            if tiles.tiles.iter().any(|tile| tile.coord == coord)
                || !tiles.wants(centre, coord, false)
                || !tiles.exists(coord)
            {
                continue;
            }
            let distance = tiles.square_distance(centre, coord);
            if best.is_none_or(|(known, _)| distance < known) {
                best = Some((distance, coord));
            }
        }
    }
    if let Some((_, coord)) = best {
        let Some(name) = tiles.name_of(coord) else {
            if tiles.absent.len() >= 64 {
                tiles.absent.clear();
            }
            tiles.absent.push(coord);
            return true;
        };
        let Some(slot) = tiles.slots.iter().position(|slot| !slot.used) else {
            tiles.stats.waits += 1;
            return false;
        };
        tiles.slots[slot].take();
        tiles.tiles.push(Tile {
            coord,
            slot: Some(slot),
            scene: None,
            loading: true,
        });
        tiles.pending = Some(Pending::Tile {
            coord,
            slot,
            scene: None,
            loading: Arriving::level(&name),
        });
        return true;
    }
    // Then the nearest prop version wanted.
    let mut best: Option<(f32, usize, usize)> = None;
    for (index, prop) in tiles.props.iter().enumerate() {
        for (number, version) in prop.versions.iter().enumerate() {
            if version.wanted
                && version.have == Have::Out
                && best.is_none_or(|(known, _, _)| version.nearest < known)
            {
                best = Some((version.nearest, index, number));
            }
        }
    }
    let Some((_, prop, version)) = best else {
        return false;
    };
    let name = &tiles.props[prop].name;
    let path_name = if version == 0 {
        name.clone()
    } else {
        format!("{name}_LOD{version}")
    };
    // A prop the game loaded itself is used as it is, and never given back here.
    if let Some(scene) = scenes.loaded_path(&format!("props/PROP_{path_name}.scn"))
        && !scenes.can_release(scene)
    {
        tiles.props[prop].versions[version].have = Have::In(scene, None);
        return true;
    }
    let Some(slot) = tiles.prop_slots_used.iter().position(|slot| !slot.used) else {
        tiles.stats.waits += 1;
        return false;
    };
    let _ = (display, meshes);
    tiles.prop_slots_used[slot].take();
    tiles.props[prop].versions[version].have = Have::Coming;
    tiles.pending = Some(Pending::Prop {
        prop,
        version,
        slot,
        loading: Arriving::prop(&path_name),
    });
    true
}

/// Does one part of what is being loaded, in its slot's video memory.
fn step(
    tiles: &mut Tiles,
    scenes: &mut Scenes,
    display: &mut Display,
    meshes: &mut Meshes,
    loaded: &mut Messages<TileLoaded>,
) {
    if let Some(Pending::Tile {
        coord,
        scene: Some(scene),
        ..
    }) = tiles.pending
    {
        tiles.pending = None;
        tiles.stats.parts += 1;
        objects_in(tiles, coord, scene, scenes, meshes);
        loaded.write(TileLoaded {
            tile: coord,
            scene: Some(scene),
        });
        return;
    }
    let budget = tiles.budget_micros;
    let Some(pending) = &mut tiles.pending else {
        return;
    };
    let (loading, slot) = match pending {
        Pending::Tile { loading, slot, .. } => (loading, &mut tiles.slots[*slot]),
        Pending::Prop { loading, slot, .. } => (loading, &mut tiles.prop_slots_used[*slot]),
    };
    let before = ps2_rt::heap::used();
    scenes.stream(display, meshes, true);
    let outer = display.set_texture_stretch(Some((slot.next, slot.stretch.1)));
    let (link, shared) = (&mut tiles.link, &mut tiles.shared);
    let result = loading.step(scenes, display, meshes, shared, link, budget);
    tiles.stats.shared = tiles.shared.len() as u32;
    if let Some((next, _)) = display.set_texture_stretch(outer) {
        slot.next = next;
    }
    scenes.stream(display, meshes, false);
    slot.heap = (slot.heap + ps2_rt::heap::used()).saturating_sub(before);
    tiles.stats.parts += 1;
    let heap = slot.heap;
    let video_kb = slot.video_kb();
    match result {
        Ok(None) => {}
        Ok(Some(scene)) => {
            let pending = tiles.pending.take().unwrap();
            match pending {
                Pending::Tile {
                    coord,
                    slot,
                    loading,
                    ..
                } => {
                    tiles.stats.tile_heap = tiles.stats.tile_heap.max(heap as u32);
                    tiles.stats.tile_video_kb = tiles.stats.tile_video_kb.max(video_kb);
                    if heap > tiles.tile_heap_kb as usize * 1024 {
                        tiles.stats.over_budget += 1;
                        ps2_rt::println!(
                            "tiles: tile ({}, {}) keeps {} KB of heap, over its budget of {} KB",
                            coord.x,
                            coord.y,
                            heap / 1024,
                            tiles.tile_heap_kb
                        );
                    }
                    ground_in(tiles, coord, slot, scene, scenes);
                    tiles.pending = Some(Pending::Tile {
                        coord,
                        slot,
                        scene: Some(scene),
                        loading,
                    });
                }
                Pending::Prop {
                    prop,
                    version,
                    slot,
                    ..
                } => {
                    tiles.stats.prop_heap = tiles.stats.prop_heap.max(heap as u32);
                    tiles.stats.prop_video_kb = tiles.stats.prop_video_kb.max(video_kb);
                    if heap > tiles.prop_heap_kb as usize * 1024 {
                        tiles.stats.over_budget += 1;
                    }
                    tiles.props[prop].versions[version].have = Have::In(scene, Some(slot));
                }
            }
        }
        Err(error) => {
            let pending = tiles.pending.take().unwrap();
            let missing = matches!(error, SceneError::File(_));
            if !missing {
                tiles.stats.errors += 1;
            }
            match pending {
                Pending::Tile { coord, slot, .. } => {
                    // A tile without a file is the sea: its slot is free again. A damaged
                    // one is counted too, and what it had loaded stays in its slot until
                    // the tile leaves.
                    if let Some(tile) = tiles.tiles.iter_mut().find(|tile| tile.coord == coord) {
                        tile.loading = false;
                        tile.slot = (!missing).then_some(slot);
                    }
                    if missing {
                        tiles.slots[slot].used = false;
                    }
                    loaded.write(TileLoaded {
                        tile: coord,
                        scene: None,
                    });
                }
                Pending::Prop {
                    prop,
                    version,
                    slot,
                    ..
                } => {
                    tiles.prop_slots_used[slot].used = false;
                    tiles.props[prop].versions[version].have = Have::Missing;
                }
            }
        }
    }
}

/// A tile's files are in: its collision and its ledges.
fn ground_in(
    tiles: &mut Tiles,
    coord: TileCoord,
    slot: usize,
    scene: SceneId,
    scenes: &mut Scenes,
) {
    let origin = tiles.origin_of(coord);
    // Collision: moved to the tile's place, into the collision of every tile.
    if let Some(mut collision) = scenes.take_collision(scene) {
        collision.translate(origin);
        if let Some(all) = tiles
            .collision_scene
            .and_then(|level| scenes.collision_mut(level))
            .and_then(Collision::tiles_mut)
        {
            if all.parts.len() <= slot {
                all.parts.resize_with(slot + 1, || None);
            }
            all.parts[slot] = Some(collision);
        }
    }
    // Ledges, without those along the tile's edges.
    let mut ledges = Ledges::of_level(scenes, scene);
    if !ledges.is_empty() {
        ledges.translate(origin);
        let half = Vec2::splat(tiles.size * 0.5);
        let middle = Vec2::new(origin.x, origin.z);
        ledges.drop_along_square(middle - half, middle + half, tiles.seam_margin);
    }
    if tiles.ledges.pieces.len() <= slot {
        tiles.ledges.pieces.resize(slot + 1, None);
    }
    tiles.ledges.pieces[slot] = Some(ledges);
}

/// The last part of a tile: its objects. It is loaded from here on.
fn objects_in(
    tiles: &mut Tiles,
    coord: TileCoord,
    scene: SceneId,
    scenes: &Scenes,
    meshes: &Meshes,
) {
    let origin = tiles.origin_of(coord);
    if let Some(tile) = tiles.tiles.iter_mut().find(|tile| tile.coord == coord) {
        tile.loading = false;
        tile.scene = Some(scene);
    }
    // Its top-level objects, to spawn by distance.
    let mut found: Vec<Piece> = Vec::new();
    let spawn_radius = tiles.spawn_radius;
    let load_radius = tiles.prop_radius.unwrap_or(tiles.load_radius);
    // (object, place, prop, versions' distances, hidden beyond, load radius, piece)
    type Wanted = (usize, Vec3, String, Vec<f32>, Option<f32>, f32, usize);
    let mut wanted_props: Vec<Wanted> = Vec::new();
    scenes.top_objects(scene, meshes, |object, place, properties, ball, props| {
        let (centre, radius) = match ball {
            Some((centre, radius)) => (centre, radius),
            None => (place.translation, 0.0),
        };
        let piece = found.len();
        found.push(Piece {
            tile: coord,
            object,
            centre: centre + origin,
            radius,
            spawn: properties.number("SpawnRadius").unwrap_or(spawn_radius),
            root: None,
            entities: Vec::new(),
            props: Vec::new(),
        });
        for (number, at, prop) in props {
            let starts = properties_lods(properties.text("PropLodDistances"));
            let hide = properties.number("LodHide");
            let load = properties.number("LoadRadius").unwrap_or(load_radius);
            wanted_props.push((
                *number,
                at.translation + origin,
                prop.clone(),
                starts,
                hide,
                load,
                piece,
            ));
        }
    });
    for (object, place, name, starts, hide, load, piece) in wanted_props {
        let starts = if !starts.is_empty() {
            starts
        } else if let Some((_, own)) = tiles.prop_lods.iter().find(|(prop, _)| *prop == name) {
            own.clone()
        } else {
            tiles.lod_distances.clone()
        };
        let prop = match tiles.props.iter().position(|known| known.name == name) {
            Some(index) => index,
            None => {
                tiles.props.push(Prop {
                    name,
                    versions: Vec::new(),
                });
                tiles.props.len() - 1
            }
        };
        let versions = &mut tiles.props[prop].versions;
        while versions.len() < starts.len() + 1 {
            versions.push(Version {
                have: Have::Out,
                wanted: false,
                nearest: f32::MAX,
            });
        }
        found[piece].props.push(PropUse {
            object,
            place,
            prop,
            starts,
            hide: hide.or(tiles.lod_hide),
            load,
            level: 0,
            shown: None,
        });
    }
    tiles.pieces.append(&mut found);
}

/// The distances in a `PropLodDistances` property: numbers between commas.
fn properties_lods(text: Option<&str>) -> Vec<f32> {
    text.map(|text| {
        text.split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect()
    })
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_the_pattern_with_its_origin_and_directions() {
        assert_eq!(fill("Tile_{x:02}x{y:02}", 3, 7), "Tile_03x07");
        assert_eq!(fill("T{x}_{y:03}", -2, 5), "T-2_005");
        assert_eq!(fill("{z} and {x", 1, 2), "{z} and {x");
        let tiles = Tiles::new("F_{x:02}_{y:02}", 100.0)
            .origin(8, 8)
            .flip(false, true);
        assert_eq!(
            tiles.name_of(TileCoord::new(0, 0)).as_deref(),
            Some("F_08_08")
        );
        assert_eq!(
            tiles.name_of(TileCoord::new(2, 3)).as_deref(),
            Some("F_10_05")
        );
        let tiles = tiles.limits(TileCoord::new(-1, -1), TileCoord::new(1, 1));
        assert_eq!(tiles.name_of(TileCoord::new(2, 0)), None);
        let ruled =
            Tiles::new("", 64.0).named(|tile| (tile.x >= 0).then(|| format!("R{}", tile.x)));
        assert_eq!(ruled.name_of(TileCoord::new(4, 9)).as_deref(), Some("R4"));
        assert_eq!(ruled.name_of(TileCoord::new(-1, 0)), None);
    }

    #[test]
    fn places_and_tiles_agree() {
        let tiles = Tiles::new("{x}", 512.0);
        assert_eq!(
            tiles.tile_at(Vec3::new(255.0, 0.0, -255.0)),
            TileCoord::new(0, 0)
        );
        assert_eq!(
            tiles.tile_at(Vec3::new(257.0, 9.0, -257.0)),
            TileCoord::new(1, -1)
        );
        assert_eq!(
            tiles.origin_of(TileCoord::new(-2, 3)),
            Vec3::new(-1024.0, 0.0, 1536.0)
        );
        assert_eq!(
            tiles.square_distance(Vec3::new(0.0, 0.0, 0.0), TileCoord::new(1, 0)),
            256.0
        );
    }

    #[test]
    fn a_rectangle_keeps_a_tile_a_margin_longer() {
        let tiles = Tiles::new("{x}", 100.0).around(1).hysteresis(10.0);
        let centre = Vec3::new(51.0, 0.0, 0.0); // just into tile (1, 0)
        assert!(tiles.wants(centre, TileCoord::new(0, 0), false));
        assert!(!tiles.wants(centre, TileCoord::new(-1, 0), false));
        // Loaded already: kept while within 10 m of the edge it was crossed at.
        assert!(tiles.wants(centre, TileCoord::new(-1, 0), true));
        assert!(!tiles.wants(Vec3::new(61.0, 0.0, 0.0), TileCoord::new(-1, 0), true));
        assert_eq!(tiles.slot_count(), 12);
        assert_eq!(Tiles::new("{x}", 100.0).around_xy(2, 0).slot_count(), 10);
        assert_eq!(Tiles::level("One").slot_count(), 1);
        let limited = Tiles::new("{x}", 128.0)
            .load_radius(180.0)
            .limits(TileCoord::new(-1, 0), TileCoord::new(3, 0));
        assert_eq!(limited.slot_count(), 5);
    }

    #[test]
    fn versions_change_only_past_their_distance_and_its_margin() {
        let starts = [30.0, 70.0];
        assert_eq!(level_at(&starts, 0, 10.0, 8.0), 0);
        assert_eq!(level_at(&starts, 0, 37.0, 8.0), 0);
        assert_eq!(level_at(&starts, 0, 38.0, 8.0), 1);
        assert_eq!(level_at(&starts, 1, 23.0, 8.0), 1);
        assert_eq!(level_at(&starts, 1, 21.9, 8.0), 0);
        assert_eq!(level_at(&starts, 0, 500.0, 8.0), 2);
        assert_eq!(level_at(&[], 0, 500.0, 8.0), 0);
        assert_eq!(properties_lods(Some("30, 70 ,x,120")), [30.0, 70.0, 120.0]);
    }

    /// A flat square of ground from `low` to `high` (x, z) at height `y`.
    fn floor(low: Vec2, high: Vec2, y: f32) -> Collision {
        let (a, b, c, d) = (
            Vec3::new(low.x, y, low.y),
            Vec3::new(high.x, y, low.y),
            Vec3::new(low.x, y, high.y),
            Vec3::new(high.x, y, high.y),
        );
        Collision::from_triangles(alloc::vec![[a, c, b], [b, c, d]])
    }

    #[test]
    fn the_collision_of_several_tiles_answers_as_one_level() {
        let mut all = Collision::of_tiles();
        {
            let parts = all.tiles_mut().unwrap();
            parts.parts.resize_with(3, || None);
            let mut east = floor(Vec2::new(-50.0, -50.0), Vec2::new(50.0, 50.0), 1.0);
            east.translate(Vec3::new(100.0, 0.0, 0.0));
            parts.parts[0] = Some(floor(Vec2::new(-50.0, -50.0), Vec2::new(50.0, 50.0), 1.0));
            parts.parts[2] = Some(east);
        }
        assert_eq!(all.len(), 4);
        // The ground on both sides of the seam at x = 50.
        assert_eq!(all.ground(Vec3::new(49.9, 2.0, 0.0), 0.5), Some(1.0));
        assert_eq!(all.ground(Vec3::new(50.1, 2.0, 0.0), 0.5), Some(1.0));
        assert_eq!(all.ground(Vec3::new(160.0, 2.0, 0.0), 0.5), None);
        // A ray down in the second tile, and the triangle numbers carry the slot.
        let hit = all
            .ray(Vec3::new(120.0, 5.0, 3.0), Vec3::NEG_Y, 10.0)
            .unwrap();
        assert!((hit.distance - 4.0).abs() < 1e-4);
        let sweep = all
            .sweep_ball(Vec3::new(120.0, 3.0, 3.0), Vec3::new(120.0, 0.0, 3.0), 0.5)
            .unwrap();
        assert_eq!(sweep.triangle >> PIECE_SHIFT, 2);
        assert!(all.triangle(sweep.triangle).is_some());
        assert!(all.overlap_ball(Vec3::new(10.0, 1.2, 0.0), 0.5));
        let mut found = Vec::new();
        all.overlap_ball_into(Vec3::new(50.0, 1.2, 0.0), 0.5, &mut found);
        assert!(
            found.iter().any(|n| n >> PIECE_SHIFT == 0)
                && found.iter().any(|n| n >> PIECE_SHIFT == 2)
        );
        // A character walks across the seam without stopping or falling.
        let mut character = crate::Character::default();
        let mut feet = Vec3::new(40.0, 1.0, 0.0);
        for _ in 0..100 {
            feet = character.walk(&all, feet, Vec3::X * 5.0, false, 0.02);
        }
        assert!(
            (feet.x - 50.0).abs() < 0.1 && (feet.y - 1.0).abs() < 1e-3,
            "{feet:?}"
        );
        // A tile leaves: its ground is gone.
        all.tiles_mut().unwrap().parts[2] = None;
        assert_eq!(all.ground(Vec3::new(120.0, 2.0, 0.0), 0.5), None);
    }

    #[test]
    fn ledges_along_a_tile_edge_are_left_out() {
        use crate::grab::Ledge;
        use bevy_math::Vec3A;
        let ledge = |a: Vec3, b: Vec3| Ledge {
            start: Vec3A::from(a),
            end: Vec3A::from(b),
            out: Vec3A::X,
        };
        let mut ledges = Ledges::from_ledges(
            alloc::vec![
                ledge(Vec3::new(50.0, 1.0, -10.0), Vec3::new(50.0, 1.0, 10.0)),
                ledge(Vec3::new(10.0, 2.0, -3.0), Vec3::new(10.0, 2.0, 3.0)),
            ],
            4.0,
        );
        let before = ledges.len();
        let dropped = ledges.drop_along_square(Vec2::splat(-50.0), Vec2::splat(50.0), 0.05);
        assert!(dropped > 0 && ledges.len() < before);
        assert!(ledges.near(Vec3::new(50.0, 1.0, 0.0), 1.0).next().is_none());
        assert!(ledges.near(Vec3::new(10.0, 2.0, 0.0), 1.0).next().is_some());
        // As one piece of several: numbers carry the slot and find the ledge again.
        let mut all = Ledges::default();
        all.pieces = alloc::vec![None, Some(ledges)];
        let near = all.nearest(Vec3::new(10.0, 2.0, 0.0), 1.0).unwrap();
        assert_eq!(near.ledge >> PIECE_SHIFT, 1);
        assert!(all.get(near.ledge).is_some());
    }
}
