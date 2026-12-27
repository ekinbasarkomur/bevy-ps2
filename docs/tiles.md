# Large worlds: tiles, streaming and versions by distance

A level is loaded whole: everything in it is in memory and every object is spawned,
however far away. That is right for a room or a small island. A world larger than the
console's memory needs three more things, and [`Tiles`](reference.md#tiles) gives all
three:

1. **Tiles.** The world is cut into squares of a fixed size, each a level of its own
   (`LVL_` and `COL_` files). Only the tiles near the player are in memory; the others
   are read from the disc as the player comes near and given back as the player goes.
2. **Two radii.** Inside the tiles that are in memory, each object is spawned only near
   the player (the **spawn radius**, 100 m, say), and each prop file an object places is
   read into memory a good deal further out (the **load radius**, 300 or 500 m), so it
   is there by the time it is spawned.
3. **Versions by distance.** A prop can come in as many versions as you like, from the
   finest to the coarsest. The one drawn depends on its distance, and only the versions
   near that distance are in memory.

All three work with one level too (`Tiles::level`), without tiles: the same radii and
versions inside one big level.

**Status:** built and checked on a PC and the web by three examples (`fields`,
`streaming`, `lod`), and run on a console with the files coming through the network
([what loading costs there](#what-loading-costs-on-the-console)). From a disc or a USB
stick it has not run yet. What must still be measured is
in [console-todo/tiles.md](../console-todo/tiles.md).

**Cost when unused:** none. `Tiles` is a resource; its code is linked only into a game
that inserts it.

## 1. A world in tiles

```rust
use bevy_ps2::{Tiles, TileLoaded, Scenes, Character};

App::new()
    .add_plugins(Ps2Plugin)
    // Tiles of 512 m, named Tile_00x00, Tile_01x00 ...; the player's tile and one ring
    // around it (3 x 3) are kept in memory.
    .insert_resource(Tiles::new("Tile_{x:02}x{y:02}", 512.0).around(1))
    .add_systems(Update, (follow, walk, tile_in));

fn follow(mut tiles: ResMut<Tiles>, player: Single<&Transform, With<Player>>) {
    tiles.center_on(player.translation); // every frame: tiles load and leave as it moves
}

fn walk(tiles: Res<Tiles>, scenes: Res<Scenes>, mut player: Single<(&mut Character, &mut Transform)>) {
    // Every loaded tile's collision, as one level: walk across the seams as on one floor.
    let collision = tiles.collision(&scenes);
    // ... character.walk(collision, feet, velocity, jump, step)
}

fn tile_in(mut loaded: MessageReader<TileLoaded>) {
    for message in loaded.read() {
        // message.tile is the tile, message.scene its scene (None for the sea):
        // place that tile's enemies, restore what the game keeps for it.
    }
}
```

What it does each frame, after your `Update`:

- tiles that should be in memory and are not are read **a part at a time**, nearest
  first, within a time budget (4 ms unless set): a frame never stops for a whole tile
  ([what a part is](#what-loading-costs-on-the-console));
- tiles too far away are given back, in any order;
- objects are spawned and despawned by distance (section 2);
- prop files are read and given back by distance (sections 2 and 3).

**A missing file is the sea.** A tile whose `LVL_` file does not exist is loaded as
nothing: no collision, no objects, and a `TileLoaded` with `scene: None`. Tiles outside
`limits` are not looked for at all.

**Collision across tiles.** `tiles.collision(&scenes)` answers rays, sweeps, the ground
and a [`Character`](reference.md#character) across every loaded tile as one level. Make
the ground of two tiles meet at exactly the same heights along their edge (the same
height function, or the same vertices snapped), and the character walks across without
a bump. `tiles.collision_scene()` is the scene that holds it, for a
[`FollowCamera`](reference.md#followcamera)'s walls; blob shadows find it themselves.

**Ledges in the level.** The grab points the converter writes into each tile's `COL_`
file are loaded with the tile: `tiles.ledges()` holds every loaded tile's, ready for
[`Climb`](reference.md#climb) or your own climbing. An edge of the ground along a tile's
border looks like a drop to the converter, so it writes a ledge there; those are left
out (`seam_margin`, 5 cm unless set). For one level without tiles,
`scenes.keep_ledges()` before loading the level, then `scenes.ledges(level)`, gives the
same without reading the file again; `Ledges::load(name)` still works as before.

### Naming

| Setting | What it does | Unless set |
|---|---|---|
| `Tiles::new(pattern, size)` | `{x}` and `{y}` in the pattern are the tile's column and row; `{x:02}` pads with zeros to two digits | — |
| `.origin(x, y)` | the numbers in the name of the tile whose middle is the world's origin (names that count from a corner) | (0, 0) |
| `.flip(flip_x, flip_y)` | names count towards −x, or towards −z ("north" in Blender's top view) | neither |
| `.named(rule)` | your own function from a [`TileCoord`](reference.md#tilecoord) to a name; `None`: the tile does not exist | — |
| `.limits(low, high)` | only tiles from `low` to `high` exist | no limits |

Tile (0, 0)'s middle is the world's origin; tile (x, y)'s is at (x × size, 0, y × size).
Each tile's files are exported **around the tile's middle**: in Blender, model a tile
with its middle at the origin (see [From Blender](BLENDER.md#a-world-in-tiles)).
Tiles need not be square in number: `.limits((0, 0), (9, 2))` is a world 10 tiles wide
and 3 deep, and `.around_xy(2, 1)` keeps 5 × 3 tiles in memory.

### Which tiles are in memory

Either a rectangle around the player's tile (`.around(rings)`, `.around_xy(x, y)`), or
every tile whose square comes within the **load radius** of the player
(`.load_radius(m)`; the default when no rectangle is set). A tile that came in stays
until it is `hysteresis` metres (8 unless set) past where it came in, so walking to and
fro along an edge does not load and unload it every frame.

## 2. Two radii: loaded, then spawned

([The three distances](distances.md) shows these two beside the draw distance, the
third, in one example: a small city where each kind of thing has its own.)

```rust
Tiles::new("Tile_{x:02}x{y:02}", 256.0)
    .load_radius(500.0)   // tiles and prop files within 500 m are in memory
    .spawn_radius(100.0)  // objects within 100 m are entities
```

Each **top-level object** of a tile's level, with everything under it, is spawned when
its bounding ball comes within the spawn radius and despawned when it goes beyond it
plus the margin. A [`PieceSpawned`](reference.md#piecespawned) or
[`PieceDespawned`](reference.md#piecedespawned) message names the tile, the object's
number (its place among the level's objects, the same every time) and the root entity,
so a game can keep what happened to an object (a crate broken, a door opened) while it
is despawned and put it back when it is spawned again.

Each `PropSpawn` object places a prop (`props/PROP_<name>.scn`). The prop's file is read
into memory once the object is within the load radius (or `.prop_radius(m)`, if props
should have their own), so that it is there when the object is spawned; it is given back
once no object within reach needs it. While a prop's file is not in yet, its object is
spawned without it, and the prop appears a few frames later.

**Per object.** Custom properties on an object in Blender override the game's numbers
for that object alone:

| Property | On | Meaning |
|---|---|---|
| `SpawnRadius` | any top-level object | its own spawn radius, in metres |
| `LoadRadius` | a `PropSpawn` object | its own load radius for the prop's file |
| `PropLodDistances` | a `PropSpawn` object | its prop's version distances, as text: `"30,70"` |
| `LodHide` | a `PropSpawn` object | not drawn beyond this many metres |

(`SpawnRadius` here is not the `SpawnScatter` of a [spawner](workflow/spawners.md),
which is how far from itself a spawner puts what it makes.)

**Kinds and properties in a streamed world.** An object or a prop that arrives by
distance is set up like any other: its property rules and its [kind](workflow/kinds.md)
are applied when it is spawned, and again each time it comes back. A value the marker
of a prop sets for its copy reaches the prop's root when the prop arrives
([Copies made in code, and props that arrive later](workflow/overrides.md#copies-made-in-code-and-props-that-arrive-later)).
What a kind remembered is gone when its object is despawned: keep what must last in a
resource.

**Choosing the radii.** The spawn radius is about what is seen: a little beyond the
camera's far plane or the fog's end, so nothing appears in view. The load radius is
about time: the player must not reach the spawn radius before the file is in. At a run
of 8 m/s and a disc that gives about 1 MB a second with its seeks *(not measured for
this project)*, 200 m more than the spawn radius gives 25 seconds of reading. A larger
load radius holds more files at once: `TileStats::most_props` says how many there were.

**For one level.** `Tiles::level("Meadow")` streams the objects and props of one level
the same way: the level itself is always in memory, its objects come and go by the
spawn radius and its props by the load radius.

```rust
app.insert_resource(Tiles::level("Meadow").load_radius(320.0).spawn_radius(100.0));
```

## 3. Versions by distance

A prop in several versions is several files: `PROP_Tower` is the finest, then
`PROP_Tower_LOD1`, `PROP_Tower_LOD2` and so on, as many as you like. The distances where
each takes over are the game's:

```rust
Tiles::level("Lookout")
    .prop_lods("Tower", &[20.0, 45.0, 90.0])  // finest to 20 m, LOD1 to 45 m, LOD2 to 90 m, LOD3 beyond
    .lod_distances(&[30.0, 80.0])             // for every other prop
    .lod_hide(200.0)                          // nothing drawn beyond 200 m
```

An object's `PropLodDistances` property comes first, then `prop_lods`, then
`lod_distances`. With none, a prop has one version.

- **No flicker.** A version changes only `hysteresis` metres past its distance, both
  ways: standing at 45 m and moving a few metres to and fro does not swap it.
- **Only what is needed is in memory.** A version is read `preload` metres (10 unless
  set) before its distance, and given back once it is neither near its distance nor
  drawn. The finest version of a far tower is not in memory.
- **A coarser stand-in.** If the version an object should show is not in yet, the
  nearest version that is in is drawn instead (`TileStats::stand_ins`).
- **Hidden far away.** Beyond `lod_hide` (or the object's `LodHide`) nothing is drawn
  and no version is in memory.

**The files.** Each version is an ordinary prop file made by the converter from its own
collection: `PROP_Tower`, `PROP_Tower_LOD1` ... (see
[From Blender](BLENDER.md#a-world-in-tiles)). Nothing in the file says it is a version;
the name is the whole rule.

**Versions inside one file.** The converter's
[automatic levels of detail](lod.md) write the versions as objects inside the model's
one file (`Tower`, `Tower_LOD1` ... each with a `LodDistance`), the same as versions
made by hand in one collection. A streamed prop made that way works too: with
[`lods_from_names`](reference.md#lods_from_names) added, each copy gets a
[`Lod`](reference.md#lod) when it is spawned, with each version's own smaller texture.
But the file is read whole, so all its versions and textures are in memory while the
prop is: only separate files save memory far away. Both can be used together: separate
files for the big steps, versions inside each file for the small ones.

**Versions inside one model.** For objects that are always in memory, the
[`Lod`](reference.md#lod) component swaps between meshes all in memory; it now takes any
number of meshes (`.then(mesh, distance)` as often as you like) and can hide the object
beyond a distance (`.hide_beyond(m)`). `Rock_LOD1`, `Rock_LOD2` ... objects in a scene
and a `LodHide` property on `Rock` do the same from Blender
([More for models](models.md#2-level-of-detail)).

## 4. Memory: slots and budgets

Tiles and props leave in any order, so memory cannot be given back "since a mark" as a
level's is. Instead:

- **Fixed slots.** There are as many tile slots as tiles can be in memory at once (the
  rectangle, or the most squares the load radius can touch, plus a row coming in;
  `.tile_slots(n)` to set it) and `n` prop slots (`.prop_budget(n, ...)`). Each slot
  has a **stretch of video memory of its own**, taken once when streaming starts: a
  tile's textures go into its slot's stretch and are given back with the tile, so video
  memory never has holes.
- **The heap is shared.** Meshes and scenes of what leaves are given back one by one.
  How much each tile and each prop version kept is measured, and a slot over its budget
  is counted (`TileStats::over_budget`).
- **Waiting.** When every prop slot is full and a new version is needed, it waits until
  a slot is free (`TileStats::waits`).

| Setting | | Unless set |
|---|---|---|
| `.tile_budget(video_kb, heap_kb)` | a tile slot's video memory, and the heap a tile may keep | 64 KB, 2048 KB |
| `.prop_budget(count, video_kb, heap_kb)` | prop slots, each one's video memory and heap | 16, 16 KB, 256 KB |
| `.budget_micros(us)` | loading time each frame (one part always) | 4000 |
| `.spawns_per_frame(n)` | objects spawned or props swapped each frame | 8 |
| `.hysteresis(m)` | the margin past every distance | 8 m |
| `.preload(m)` | how early a version is read | 10 m |

`tiles.video_kb()` is the video memory streaming takes for good; check it against
`Display::free_texture_kb()` before inserting `Tiles`.

**The build report** (`./x pc <game> --report`) helps choose the budgets: with three
levels or more it names the largest (file size and textures: what a tile slot must
hold), and for every prop or object in versions it gives the triangles of each, finest
to coarsest:

```text
  versions props/PROP_Tower: 4, triangles finest to coarsest 780, 204, 60, 12
  levels: 4; the largest Field_11x20 28 KB with 2 KB of textures, ...
```

**Measured** (on a PC, with the console's budgets enforced; `TileStats`):

| What | Heap | Video memory |
|---|---|---|
| A tile of 128 m, ground on an 8 m grid (512 triangles), rocks, a 32 × 32 texture (example `fields`) | 65 KB (59 KB on the console) | 2 KB |
| A level of 10 ground pieces and 6 objects, kept for good (example `streaming`) | 24 KB | — |
| A crate prop (12 triangles, 16 × 16 texture) | 0.7 KB | 2 KB |
| A tower's finest version (about 800 triangles) | 27 KB | 2 KB |

### What loading costs on the console

A part is one of two things:

- **A question to the device:** open a file, go to its end (how long is it?), go back,
  read a piece, close. The game stands still until the answer is there. The length of a
  piece is found while loading: about what the device gives in one and a quarter
  budgets, from 4 KB to 64 KB. A question that would by the last ones' times end too
  late (more than half a budget over) waits for the next frame, where it is first.
- **The engine's own work:** up to 24 KB of a scene file made into meshes, 384 triangles placed
  for the collision, 192 of them put into its grid, 1024 triangles or corners of a
  mesh worked out, 4096 pixels of a picture decoded or looked up in its palette, a
  texture copied to video memory, the scene put together, the tile's ground, its objects.

Measured on a PAL console with the files coming **through the network** (`host:`, as in
development), in microseconds. "Before" is how it was done until 0.13: a whole
file, or 64 KB of it, was one part together with everything made from it.

| `fields`: tiles of 27 KB, 512 triangles | Usual | Worst |
|---|---|---|
| Open a file | 2,850 | 3,340 |
| Ask how long it is (three questions before, two now) | 3,360 before, 2,800 now | 4,360 before |
| Read: up to 526 bytes | 2,900 | 3,900 |
| Read: 17 KB in one go (before) | 11,200 | 12,530 |
| Read: a piece of 4 to 6 KB (now) | 3,400 to 5,200 | 5,700 |
| Close | 1,120 | 1,980 |
| The engine's longest part before: a tile's collision (read and placed, then its grid 3,610) | 5,500 | 5,520 |
| The engine's longest part now: 192 triangles into the grid | 770 | 1,140 |
| **The worst frame before** | | **26,280 to 27,530** |
| **The worst frame now** | | **5,910 to 6,070** |

In the city (tiles of 175 KB, 2,400 triangles) the engine's longest parts were larger, and a
read of 64 KB took 36.6 ms:

| `city` | Before | Now |
|---|---|---|
| A scene file made into meshes | 5,060 | 660 |
| Its meshes worked out | 13,880 | 2,010 |
| A tile's objects found | 1,180 | 1,110 |
| The worst frame | 43,410 | 7,050 (measured with pieces up to 8 KB; they are up to 6 KB now) |

**Whose time it is.** Of all the time `fields` spent loading, at least 86% was the network's before
(290 of 335 ms); in the city 87% is now (1,060 of 1,221 ms). The engine's own share was
split and is now 2 ms a part at most. The network's cannot be made shorter from this
side: one question takes 1.1 to 3.3 ms however small it is, and each kilobyte about half
a millisecond more.

**What it costs in return.** Short frames mean more of them: over the network a tile of
27 KB comes in over about 15 frames, one of 175 KB over 25 to 40, where it was
a few long ones. A larger `budget_micros` gives longer frames and quicker loading (behind a
loading screen, say). If a world must be in before the game starts, wait until
`tiles.busy()` has been false for a few frames, as the city's tour does.

**From a disc or a USB stick nothing has been measured.** Their questions have other
costs: a disc has to find each file first, which can take far longer than a budget and
cannot be cut.

`TileStats::most_device_micros` and `most_part_micros` say, in any game, how long the longest
question and the engine's longest part took.

**What is not cut:** one mesh of a file (one of 3000 triangles would take about 6 ms to
make out of its file, by the times above), a picture of more than 256 colours on its way to video memory, and a file
that was loaded before as a plain scene and needs its collision only.

**An example budget.** FFNano's world: tiles of 512 m, `.around(1)` (9 tiles, 12 slots),
fog from 45 m to 95 m and the camera's far plane at 100 m, so a spawn radius of 100 m
and a load radius of about 300 m:

```rust
Tiles::new("Tile_{x:02}x{y:02}", 512.0)
    .around(1)
    .spawn_radius(100.0)
    .prop_radius(300.0)
    .tile_budget(128, 1536)      // 12 slots x 128 KB = 1.5 MB of video memory
    .prop_budget(24, 16, 128)
```

Other games pick other numbers; none of these are built in.

## 5. What it reports

[`TileStats`](reference.md#tilestats) (`tiles.stats()`): tiles in memory now and at
most, objects spawned now and in all, prop versions in memory now and at most, stand-ins
drawn, parts loaded, loading time this frame and at most, the longest single question to
the device and the engine's longest part, the heap and video memory of
the largest tile and prop version, waits, slots over budget and files that failed.

`tiles.loaded()`, `is_loaded(tile)`, `scene_of(tile)`, `piece(tile, object)`,
`prop_loaded(name, version)` and `prop_shown(tile, object)` say what is where.

## 6. Limits

- Nothing has been measured from a disc or a USB stick. On the console, only reading
  through the network has.
- The game stands still while the device answers one question. A device that needs
  longer than the budget for one makes that frame late.
- A tile that has begun loading finishes before it can be given back.
- Props inside a streamed prop are not loaded.
- Debug drawing of the whole level's collision does not show the tiles' collision
  (`DebugDraw` draws near the player as usual).
- A game's own [`Loading`](reference.md#loading) marks and streaming do not mix: unload
  to a mark before inserting `Tiles`, not while it streams.
- The world's numbers get coarser far from the origin: 8 km out an `f32` steps by about a
  millimetre. Keep worlds within a few kilometres of the origin.

## Examples

| Example | What it checks |
|---|---|
| `fields` | A runner crosses four tiles of 128 m: tiles come in (the sea to the west among them) and go, never more than the slots; no stop or fall at a seam; no ledge where tiles meet; objects spawned near and despawned far; a prop loaded at 300 m but not spawned, spawned at 80 m, drawn coarsest, finer, finest and back, without flicker at 70 m |
| `streaming` | One level, `Tiles::level`: objects spawned within 100 m and despawned beyond; a crate's prop in memory at 300 m while the crate is not spawned; an object with its own `SpawnRadius`; a prop file given back once its only object is far; memory in its slots |
| `lod` | A tower in four version files: the finest not in memory far away, nothing at 200 m, versions in order both ways, no flicker at 45 m; a `Lod` of six meshes hidden beyond 160 m |

(`examples/tiles` is the 2D tile map example, Tile Trot; the world-in-tiles example is
`fields`.)
