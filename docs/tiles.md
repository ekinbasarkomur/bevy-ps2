# Large worlds: tiles, streaming and versions by distance

A [level](levels.md) is loaded whole: everything in it is in memory and every object is
an entity, however far away. That is right for a room or a small island. A world larger
than the console's memory needs more, and one resource,
[`Tiles`](reference.md#tiles), gives it:

1. **Tiles.** The world is cut into squares of a fixed size, each a level of its own.
   Only the tiles near the player are in memory; the others are read from the disc as
   the player comes near and given back as the player goes.
2. **Two radii.** Inside the tiles that are in memory, each object becomes an entity
   only near the player (the *spawn radius*), and each prop file an object places is
   read into memory a good deal further out (the *load radius*), so that it is there by
   the time it is needed.
3. **Versions by distance.** A prop can come in several versions, from the finest to the
   coarsest, each a file. The one drawn depends on its distance, and only the versions
   near that distance are in memory.

![A red runner on rolling green fields, a post beside it; five lines of text: tile 0 0, 3 tiles, 7 pieces, 1 prop, and what loading took](images/examples/fields.png)
*`examples/fields`: the runner in the first of four tiles. Three tiles are in memory,
seven of their objects are entities, and one prop file is loaded.*

```sh
./x pc fields --run       # or: ./x web fields --run, ./x ps2 fields --release --run
```

> **On a console with the files coming through the network only.** All of this chapter passes
> its checks on a PC and in a browser (`fields`, `streaming`, `lod`, `city`); on a console
> they passed with their files read through the network ([what loading costs
> there](#what-loading-costs-on-the-console)). From a disc or a USB stick nothing has run yet.
> What is still to be measured is in [console-todo/tiles.md](../console-todo/tiles.md).

In this chapter:

- [A world in tiles](#a-world-in-tiles): the resource, the three calls a game makes, the
  names of the files, walking across the seams.
- [Tiles in Blender](#tiles-in-blender): one level per square, modelled around its own
  middle.
- [Memory: slots and budgets](#memory-slots-and-budgets): why tiles can leave in any
  order, and what to set.
- [Two radii: loaded, then spawned](tiles/radii.md#two-radii-loaded-then-spawned), with
  [the `SpawnRadius`, `LoadRadius` and `PropLodDistances` properties](tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties).
- [One level streamed by distance](tiles/radii.md#one-level-streamed-by-distance):
  the same radii without tiles.
- [Versions by distance](tiles/radii.md#versions-by-distance): a prop in several files.
- [The `fields` example](tiles/examples.md#the-fields-example) and
  [the `streaming` example](tiles/examples.md#the-streaming-example).

The draw distance, the third distance of a large world, has
[its own chapter](draw-distance.md); [The three distances](distances.md) shows all three
at work in one small city.

## A world in tiles

A world in tiles is many levels laid side by side on a grid. The game says how large a
square is and how the files are named; from then on it only says, every frame, where
the player is. The engine loads the tiles around that point a part at a time, gives
back the ones left behind, and answers collision questions across all the loaded tiles
as if they were one level.

The whole setup is one resource. This is the world of `examples/fields`: four tiles of
128 m in a row.

From `examples/fields/src/lib.rs`, lines 123-133:

```rust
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
```

Line by line:

- `Tiles::new(pattern, size)`: tiles of `TILE` (128) metres a side. `{x}` and `{y}` in
  the pattern are a tile's column and row; `{x:02}` writes at least two digits. A tile's
  files are `levels/LVL_<name>` and `collision/COL_<name>`, as for any level.
- `.origin(10, 20)`: the tile whose middle is the world's origin is called
  `Field_10x20`. Without it that tile would be `Field_00x00`.
- `.limits(low, high)`: only tiles (−1, 0) to (3, 0) exist. Nothing outside is looked
  for.
- `.load_radius(180.0)`: a tile is in memory while its square is within 180 m of the
  player.
- `.spawn_radius`, `.prop_radius`: the two radii for what is *in* the tiles; they are
  the subject of [Two radii](tiles/radii.md#two-radii-loaded-then-spawned).
- `.hysteresis(8.0)`: the margin past every distance, so that nothing comes and goes
  while the player stands at an edge.
- `.tile_budget`, `.prop_budget`: [memory](#memory-slots-and-budgets).

Then the game tells the world where its middle is, every frame, and waits for the
ground before it moves:

From `examples/fields/src/lib.rs`, lines 185-190:

```rust
    let mut feet = at.translation;
    tiles.center_on(feet);
    // Wait for the tile under the feet before moving.
    if !tiles.is_loaded(tiles.tile_at(feet)) {
        return;
    }
```

`center_on` only notes the point. The work is done by the engine at the start of the
next frame, before the game's `Update` systems (`run` in `crates/bevy_ps2/src/tiles.rs`,
an early job), in this order:

1. tiles too far away are given back, with their entities;
2. objects are spawned and despawned by distance, a few each frame, nearest first
   ([Two radii](tiles/radii.md#two-radii-loaded-then-spawned));
3. tiles that should be in memory and are not are read **a part at a time**, nearest
   first, within a time budget (4 ms unless set). A frame never stops for a whole tile.
   These parts are smaller than the ones a [loading screen](levels.md#a-loading-screen)
   counts: one question to the device, or a millisecond or two of the engine's own work
   ([what a part is](#what-loading-costs-on-the-console));
4. then prop files, the same way.

The third call is the one that makes many tiles feel like one level:

From `examples/fields/src/lib.rs`, lines 215-217:

```rust
    feet = runner
        .character
        .walk(tiles.collision(&scenes), feet, velocity, false, STEP);
```

`tiles.collision(&scenes)` is a [`Collision`](collision.md) like a level's. It answers
rays, sweeps, the ground and a [`Character`](characters.md) across every loaded tile.
Each tile's collision is moved to the tile's place when the tile comes in and taken out
when it leaves. `tiles.collision_scene()` is the scene that holds it, for where a level
is named: `examples/city` gives it to its camera, so that the camera does not pass
through walls.

From `examples/city/src/lib.rs`, lines 278-280:

```rust
        if let Some(level) = tiles.collision_scene() {
            behind = behind.walls(level);
        }
```

### What a game is told

Four [messages](lifecycle/messages.md) say what came and went. `fields` counts them:

From `examples/fields/src/lib.rs`, lines 249-255:

```rust
    for tile in loaded.read() {
        story.tiles_in += 1;
        story.sea += tile.scene.is_none() as u32;
    }
    story.tiles_out += unloaded.read().count() as u32;
    story.spawned += spawned.read().count() as u32;
    story.despawned += despawned.read().count() as u32;
```

| Message | Sent when | Fields |
|---|---|---|
| [`TileLoaded`](reference.md#tileloaded) | a tile is in memory and its collision is part of `tiles.collision` | `tile`, `scene` (`None` for a tile without a file) |
| [`TileUnloaded`](reference.md#tileunloaded) | a tile has left; its entities are despawned | `tile` |
| [`PieceSpawned`](reference.md#piecespawned) | a top-level object of a tile has become entities | `tile`, `object`, `root` |
| [`PieceDespawned`](reference.md#piecedespawned) | such an object has been despawned | `tile`, `object`, `root` |

They are written before `Update`, so a system in `Update` reads them in the frame they
were sent. `TileLoaded` is the moment to place what the game itself keeps for a tile.
The scene's places are the tile's own, measured from its middle: add
`tiles.origin_of(tile)` for places in the world.

### A missing file is the sea

A tile inside the limits whose `LVL_` file does not exist is loaded as nothing: no
collision, no objects, and a `TileLoaded` with `scene: None`. It takes no memory slot.
`fields` has one on purpose, the tile west of the start: its limits begin at −1 and its
files at 0. So a world ships only the tiles that have something in them. A tile outside
`limits` is not looked for at all, and neither is one for which a rule given to
`.named` answers `None`.

### The seams

Two things could go wrong where tiles meet, and the engine handles one of them.

**Heights are yours.** Make the ground of two tiles meet at exactly the same heights
along their edge: the same height function (as `fields` does), or the same vertices
([Tiles in Blender](#tiles-in-blender)). Then a character walks across without a bump.

**Ledges are the engine's.** The converter writes grab points for
[climbing](climbing.md) into each tile's `COL_` file, and an edge of the ground along a
tile's border looks to it like a drop. Those are left out when a tile comes in: every
ledge that runs along the tile's square within `seam_margin` (5 cm unless set).
`tiles.ledges()` holds the ledges of every loaded tile, ready for
[`Climb`](climbing/climb.md). `fields` asks it along every seam and at a block that has
a real ledge:

From `examples/fields/src/lib.rs`, lines 262-270:

```rust
    let ledges = tiles.ledges();
    for seam in SEAMS {
        if (feet.x - seam).abs() < 40.0 {
            for z in [-30.0, -10.0, 0.0, 10.0, 30.0] {
                let point = Vec3::new(seam, height(seam, z), z);
                story.seam_ledges += ledges.near(point, 1.0).count() as u32;
            }
        }
    }
```

(For one level without tiles, `scenes.keep_ledges()` before the level is loaded and
then `scenes.ledges(level)` give the level's ledges without reading its file again. No
example does this yet.)

### Naming the tiles

| Setting | What it does | Unless set |
|---|---|---|
| `Tiles::new(pattern, size)` | `{x}` and `{y}` in the pattern are the tile's column and row; `{x:02}` pads with zeros to two digits. A size under 1 m counts as 1 m | |
| `.origin(x, y)` | the numbers in the name of the tile whose middle is the world's origin (for names that count from a corner) | (0, 0) |
| `.flip(flip_x, flip_y)` | names count towards −x, or towards −z ("north" in Blender's top view) | neither |
| `.named(rule)` | your own function from a [`TileCoord`](reference.md#tilecoord) to a name; `None`: the tile does not exist | |
| `.limits(low, high)` | only tiles from `low` to `high`, both included, exist | no limits |

Tile (0, 0)'s middle is the world's origin; tile (x, y)'s is at (x × size, 0, y × size):
columns run along the world's x axis and rows along its z axis. `tiles.tile_at(point)`
and `tiles.origin_of(tile)` do the arithmetic. Each tile's files are made **around the
tile's own middle**. Tiles need not be square in number:
`.limits(TileCoord::new(0, 0), TileCoord::new(9, 2))` is a world 10 tiles wide and 3
deep.

### Which tiles are in memory

Either every tile whose square comes within the **load radius** of the player
(`.load_radius(m)`; one tile's side unless set), or a rectangle around the player's
tile: `.around(1)` keeps the player's tile and one ring, 3 × 3; `.around_xy(2, 1)` keeps
5 × 3. A tile that came in stays until the player is `hysteresis` metres (8 unless set)
past where it came in, so walking to and fro along an edge does not load and unload it
every frame.

### Try changing

Edits to `examples/fields/src/lib.rs`. `./x pc fields --run` to look (F1 lets the
script run), `./x pc fields --test` for the checks, `git checkout examples/fields` to
put the file back.

| Change | What you see | What the checks report |
|---|---|---|
| `.limits(TileCoord::new(-1, 0), ..)` → `TileCoord::new(0, 0)` | Tile (−1, 0), the sea, is now outside the world and is never asked for | 15 passed, 1 failed: "tiles came in (the sea to the west among them) and went again" |
| `.load_radius(LOAD_RADIUS)` → `.around(1)` | The tile the runner is on and its neighbours, however far their edges are: 300 m away the beacon's tile, and so its prop, is not in memory yet | 15 passed, 1 failed: "300 m away the beacon was loaded, its finest version not, and not spawned" |
| `.hysteresis(MARGIN)` → `.hysteresis(MARGIN).seam_margin(-1.0)` | The edges of the tiles are left in as ledges: a character could hang on to the seams | 15 passed, 1 failed: "no ledge where two tiles meet, and the block's ledge is there" |

### Common mistakes

- **The character falls through the world at the start**: it moved before the tile
  under it had come in. Wait for `tiles.is_loaded(tiles.tile_at(feet))`, as above.
- **Nothing is ever loaded**: `center_on` is not called. Streaming starts with the
  first call (`run` in `crates/bevy_ps2/src/tiles.rs` returns while there is no centre).
- **Every tile is the sea**: the names do not match the files. `tiles.name_of(tile)`
  answers the name looked for; the files are `LVL_<that>` and `COL_<that>`.
- **A tile's things stand in the wrong place**: the tile was exported where it lies in
  the big Blender file, not around its own middle.
- **The character trips at a seam**: the two tiles' grounds do not have the same
  heights along the edge.
- **`tiles.collision(&scenes)` is empty in `Startup`**: it is made in the first frame
  that streams, and filled as tiles arrive.

### Used in

Every example in which `Tiles`, `TileLoaded` or `TileUnloaded` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `Tiles` at `examples/city/src/lib.rs` line 169; `TileLoaded` at `examples/city/src/tour.rs` line 37; `TileUnloaded` at line 38 | Eight tiles of 128 m |
| [`fields`](tiles/examples.md#the-fields-example) | `Tiles` at `examples/fields/src/lib.rs` line 124; `TileLoaded` at line 243; `TileUnloaded` at line 244 | Four tiles in a line |
| [`lod`](lod/examples.md#the-lod-example) | `Tiles` at `examples/lod/src/lib.rs` line 89 | One level, streamed by distance |
| [`streaming`](tiles/examples.md#the-streaming-example) | `Tiles` at `examples/streaming/src/lib.rs` line 95 | One level, streamed by distance |

### What it costs

Console status: run on a console with the files coming through the network
([the times](#what-loading-costs-on-the-console)); not from a disc or a USB stick.

- **Nothing when unused.** `Tiles` is a resource whose job is put on the engine's list
  when it is inserted (`enlist` in `crates/bevy_ps2/src/tiles.rs`); a game that never
  names it has none of its code.
- **Each frame**: a look at every loaded tile and at every top-level object of the
  loaded tiles (one distance each), then loading within the time budget.
- A tile that has begun loading finishes before it can be given back.
- Debug drawing of a whole level's collision does not show the tiles' collision
  ([`DebugDraw`](debugging.md) draws near the player as usual).
- A game's own [marks](levels.md#doing-it-by-hand) and streaming do not mix: unload to a
  mark before inserting `Tiles`, not while it streams.
- The world's numbers get coarser far from the origin: 8 km out an `f32` steps by about
  a millimetre. Keep worlds within a few kilometres of the origin.

## Tiles in Blender

A world in tiles is many levels in Blender too, one per square. Nothing about a tile's
file says that it is a tile: it is an ordinary [`LVL_` collection](blender/names.md#lvl_name-collections)
with its [`COL_` collection](blender/names.md#col_name-collections), and the name is
the whole rule.

![A street of the city in Blender's 3D view beside the same street in the game](images/distances/city-blender-game.png)
*`examples/city`: eight tiles laid out side by side in one Blender file, and one of its
streets in the game.*

- **One collection pair per tile**, in one `.blend` or in several, each exported as
  `levels/LVL_<name>.glb` and `collision/COL_<name>.glb` and named by the game's
  pattern: with `Tiles::new("Tile_{x:02}x{y:02}", 512.0)`, tile (3, 7) is
  `LVL_Tile_03x07` and `COL_Tile_03x07`.
- **Model each tile around its own middle.** Tile (0, 0)'s middle is the world's
  origin; tile (3, 7)'s is at x = 3 × 512, z = 7 × 512 in the world, but in its file it
  is at the origin. In one big `.blend`, move a tile's collection to the origin before
  exporting it and back afterwards (or export with a parent empty at the tile's middle
  and its inverse applied). The add-on's export button does not know about tiles: the
  script that builds the city's Blender file does this step by hand.

  From `examples/city/make-city.py`:

  ```python
          shift = middles.get(home.name)
          tops = [thing for thing in home.objects if thing.parent is None] if shift else []
          # ...
          for thing in tops:
              thing.location.x -= shift[0]
              thing.location.y += shift[1]
          # ...
          bpy.ops.export_scene.gltf(filepath=os.path.join(assets, folder, home.name + ".glb"), collection=home.name, use_active_collection=False, **options)
          for thing in tops:
              thing.location.x += shift[0]
              thing.location.y -= shift[1]
  ```

  (`shift` is the tile's middle in the game's plan, x east and z south; Blender's y
  axis is the game's −z, hence the two signs.)

- **Make the edges meet.** The ground of two tiles must have the same heights where
  they meet: build the ground in one piece, then cut it along the tile lines (Knife
  Project, or Bisect once per line), so that both sides share the cut's vertices. A gap
  of a centimetre is enough for a character to trip.
- **Top-level objects are what is spawned.** Each top-level object, with its children,
  is spawned and despawned by distance on its own. Split a tile's ground into a few
  pieces, and put each house or group of trees under one empty.
- **Props are placed by empties.** A copy of a prop in a tile is an empty with
  [`PropSpawn`](levels/placing.md#the-propspawn-property): the tile's file names the
  prop, the prop's own file holds it. On that empty,
  [`SpawnRadius`, `LoadRadius` and `PropLodDistances`](tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties)
  set that copy's own distances.
- **Props in versions** are collections of their own, exported to `props/`:
  `PROP_Tower` (the finest), `PROP_Tower_LOD1`, `PROP_Tower_LOD2`
  ([Versions by distance](tiles/radii.md#versions-by-distance)).
- **Missing tiles are the sea**: export only the tiles that have something in them.

The examples `fields` and `streaming` do not use Blender: a script writes their files
the way Blender's exporter would
([their assets](tiles/examples.md#its-assets)). `examples/city` is the one laid out in
Blender; [its tour](city.md) shows the file.

## Memory: slots and budgets

A level's memory is given back "everything since a [mark](levels.md#the-rule-what-is-unloaded)",
which only works when things leave in the reverse order they came. Tiles and props
leave in any order, so streaming keeps its memory another way:

- **Fixed slots.** There are as many tile slots as tiles can be in memory at once, and
  a set number of prop slots. Each slot has a **stretch of
  [video memory](glossary.md#hardware) of its own**, taken once when streaming starts.
  A tile's textures go into its slot's stretch and are given back with the tile, so
  video memory never has holes.
- **The heap is shared.** Meshes and scenes of what leaves are given back one by one.
  How much each tile and each prop version kept is measured, and a slot over its budget
  is counted (`TileStats::over_budget`; for a tile a line is printed too).
- **Waiting.** When every slot is full and something new is needed, it waits until a
  slot is free (`TileStats::waits`).

How many tile slots: for a rectangle, its tiles and one row more for those coming in
(`.around(1)`: 9 + 3 = 12). For a load radius, the most squares its circle can touch
and one row more. Never more than there are tiles within the limits: `fields`, with
five tiles in its limits, has five slots. `.tile_slots(n)` sets the number.

| Setting | What it sets | Unless set |
|---|---|---|
| `.tile_budget(video_kb, heap_kb)` | a tile slot's video memory, and the heap a tile may keep | 64 KB, 2048 KB |
| `.prop_budget(count, video_kb, heap_kb)` | prop slots, each one's video memory and the heap one may keep | 16, 16 KB, 256 KB |
| `.tile_slots(n)` | how many tiles can be in memory at once | worked out, as above |
| `.budget_micros(us)` | loading time each frame (one part always) | 4000 |
| `.spawns_per_frame(n)` | objects spawned or props swapped each frame | 8 |
| `.hysteresis(m)` | the margin past every distance | 8 m |
| `.preload(m)` | how early a prop's version is read | 10 m |
| `.seam_margin(m)` | how near a tile's edge a ledge along it is left out | 0.05 m |

`tiles.video_kb()` is the video memory streaming takes for good: every tile slot's and
every prop slot's. Check it against `display.free_texture_kb()` before inserting
`Tiles`. The city takes 8 slots of 8 KB and 10 of 4 KB, 104 KB:

From `examples/city/src/lib.rs`, lines 90-94:

```rust
pub(crate) const TILE_VIDEO_KB: u32 = 8;
pub(crate) const TILE_HEAP_KB: u32 = 512;
pub(crate) const PROP_FILES: usize = 10;
pub(crate) const PROP_VIDEO_KB: u32 = 4;
pub(crate) const PROP_HEAP_KB: u32 = 256;
```

### One picture for all tiles

The same grass lies on every tile. Each tile brings its pictures along, so with four tiles in
memory the grass would be there four times, and each slot has to be as large as the tile with the
most pictures. FFNano's island has 197 KB of them: four slots of that size do not fit.

**Call the image `SHARED_...` in Blender** (`SHARED_grass.png`), in every tile that has it. The
converter then writes one file for all, `shared/grass.qoi`. The first tile that needs it loads it
beside the slots, and it stays; the next tile finds it there and does not even read the file.

From `examples/fields/make-assets.py`, lines 223-224:

```python
    # The same picture in every tile (`SHARED_`: in video memory once), in a shade of its own.
    grass = glb.material("Grass", (1.0, 0.55 + 0.15 * tile[0], 1.0), checker(32, (70, 195, 60, 255), (95, 170, 70, 255)), "SHARED_grass")
```

The colour in front of the picture is multiplied with it, so four tiles still have four shades of
green. The check of `fields`:

From `examples/fields/src/lib.rs`, lines 466-467:

```rust
        "the four tiles draw with one picture of grass: none of it in a tile's own memory",
        s.shared == 1 && s.tile_video_kb == 0,
```

- **In Blender it is the file's name that counts**, when the image has a file: the exporter
  takes the name from there. Rename the file, or the path in the image's settings.
- **Props too:** a crate made of the same `SHARED_wood` as the bridge has no picture of its own.
- **They are never given back.** Keep for the tiles alone what only one of them has.
- **They come out of what is free beside the slots**, when the first tile with them loads: leave
  room for them, and take no [mark](levels.md#the-rule-what-is-unloaded) to unload to before they
  are in.
- **Two different pictures with one name:** the build prints `WARNING: two different pictures are
  called SHARED_...` and keeps the last.
- Only tiles and their props share. A level or model you load yourself loads the picture for
  itself.

### What it reports

[`TileStats`](reference.md#tilestats) (`tiles.stats()`) is what the budgets are chosen
by. `fields` puts these of its numbers on the screen. (The line it prints when its checks
run has more, but a game started from a disc or a USB stick has nowhere to print to.)

From `examples/fields/src/lib.rs`, lines 337-359:

```rust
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
```

| Field | What it counts |
|---|---|
| `tiles`, `most_tiles` | tiles in memory now (with a file or without), and the most at once |
| `pieces`, `spawned`, `despawned` | top-level objects that are entities now; spawned and despawned so far |
| `props`, `most_props` | prop versions in memory now, and the most at once |
| `stand_ins`, `swaps` | props drawn in another version than the one for their distance (it was not in yet); version changes so far |
| `parts`, `micros`, `most_micros` | parts of files loaded this frame, the microseconds that took, and the most in one frame |
| `most_device_micros`, `most_part_micros` | the longest single question to the device so far, and the longest part of the engine's own work |
| `tile_heap`, `prop_heap` | the most heap one tile and one prop version have kept, in bytes |
| `tile_video_kb`, `prop_video_kb` | the most video memory one tile's and one prop's textures took |
| `shared` | pictures in memory once for all tiles and props (`SHARED_...`) |
| `waits`, `over_budget` | times something waited for a slot; times a slot's heap budget was exceeded |
| `errors` | files that could not be read or were damaged (a missing tile is not one) |

`tiles.loaded()`, `is_loaded(tile)`, `scene_of(tile)`, `piece(tile, object)`,
`prop_loaded(name, version)`, `prop_shown(tile, object)` and `busy()` say what is where.

**The build report** (`./x pc <game> --report`) helps too: with three levels or more it
names the largest (file size and textures: what a tile slot must hold), and for every
prop in versions it gives the triangles of each, finest to coarsest:

```text
  versions props/PROP_Tower: 4, triangles finest to coarsest 780, 204, 60, 12
  levels: 4; the largest Field_11x20 28 KB with 2 KB of textures, ...
```

### What was measured

On a PC, with the console's budgets enforced (`TileStats`):

| What | Heap | Video memory |
|---|---|---|
| A tile of 128 m, ground on an 8 m grid (512 triangles), rocks, a 32 × 32 texture (`fields`) | 65 KB (59 KB on the console) | 2 KB (now shared: once for all tiles, 0 in a slot) |
| A level of 10 ground pieces and 6 objects, kept for good (`streaming`) | 24 KB | |
| A crate prop (12 triangles, 16 × 16 texture) | 0.7 KB | 2 KB |
| A tower's finest version (about 800 triangles) | 27 KB | 2 KB |
| The city's tiles (8 of 128 m), the largest | 284 KB | 2 KB |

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

### An example budget

A world of 512 m tiles kept as a rectangle of 3 × 3 (12 slots), with fog from 45 m to
95 m and the camera's far plane at 100 m, so a spawn radius of 100 m and props loaded
from 300 m. In outline (no example has these numbers):

```rust
Tiles::new("Tile_{x:02}x{y:02}", 512.0)
    .around(1)
    .spawn_radius(100.0)
    .prop_radius(300.0)
    .tile_budget(128, 1536)      // 12 slots x 128 KB = 1.5 MB of video memory
    .prop_budget(24, 16, 128)
```

Other games pick other numbers; none of these are built in.
[The three distances](distances.md#starting-values) has a table of starting values with
their reasons.

### Try changing

Edits to `examples/fields/src/lib.rs`, as [above](#try-changing).

| Change | What you see | What the checks report |
|---|---|---|
| `.tile_budget(16, 512)` → `(16, 64)` | The program prints, for two of the four tiles, "tile (1, 0) keeps 64 KB of heap, over its budget of 64 KB" (it is a little over; the line rounds down). Everything is still drawn | 15 passed, 1 failed: "memory stayed in its budgets" |
| `.prop_budget(6, 4, 64)` → `(1, 4, 64)` | One prop file at a time: the beacon is only ever seen in one version, and asking for the others in vain is counted: `waits` 1,223 | 13 passed, 3 failed: "300 m away the beacon was loaded, its finest version not, and not spawned", "the beacon was drawn coarsest, finer, finest, then coarser and coarsest again", "memory stayed in its budgets" |

And one to `examples/fields/make-assets.py` (then `python3 examples/fields/make-assets.py`):

| Change | What you see | What the checks report |
|---|---|---|
| `"SHARED_grass"` → `"grass"` | The same picture on the screen, but every tile loads it again, 2 KB in each slot | 15 passed, 1 failed: "the four tiles draw with one picture of grass: none of it in a tile's own memory" |

### Common mistakes

- **`over budget` in the example's line, and a line `tiles: tile (1, 0) keeps 64 KB of
  heap, over its budget of 64 KB`**: the tile is larger than `tile_budget` allows. The
  tile is loaded all the same; the count is there to be noticed. Raise the budget or
  make the tile lighter.
- **The game stops with `out of a stretch of video memory: 32x32 texture needs 2 KB,
  1 KB left (a tile's or a prop's slot: see Tiles)`**: a tile's or a prop's textures do
  not fit its slot's stretch (`take_from_arena` in `crates/ps2-gs/src/texture.rs`).
  Unlike the heap budget, this one cannot be passed. `TileStats::tile_video_kb` and
  `prop_video_kb` say how much the largest took; give the slots that much, or
  [share the pictures](#one-picture-for-all-tiles) that several tiles have.
- **Props appear late, or in a coarse version for long**: too few prop slots
  (`TileStats::waits` counts up). A prop in three versions can need two slots at once
  for one copy, around a distance where its version changes.
- **Other textures no longer fit after `Tiles` is inserted**: the slots' stretches are
  taken for good. Load what stays first, then look at `tiles.video_kb()`.

### Used in

Every example in which `TileStats`, `.tile_budget`, `.prop_budget` or `.stats` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `.tile_budget` at `examples/city/src/lib.rs` line 175; `.prop_budget` at line 176; `.stats` at line 412 | Budgets for tiles and props; its screen and checks read the counts |
| [`fields`](tiles/examples.md#the-fields-example) | `.tile_budget` at `examples/fields/src/lib.rs` line 131; `.prop_budget` at line 132; `.stats` at line 256 | Small budgets that the checks hold it to |
| [`lod`](lod/examples.md#the-lod-example) | `.prop_budget` at `examples/lod/src/lib.rs` line 94; `.stats` at line 268 | Three prop files at a time, for a tower of four |
| [`streaming`](tiles/examples.md#the-streaming-example) | `.tile_budget` at `examples/streaming/src/lib.rs` line 99; `.prop_budget` at line 100; `.stats` at line 253 | Two prop files at a time |

### What it costs

Console status: run on a console with the files coming through the network, not from a disc
or a USB stick. The slots' video memory is taken whether
tiles are in them or not. Nothing is allocated per frame for the spawn queue (it is
kept between frames). Loading time on a console, from a disc, is the number still to be
measured: it decides how much larger than the spawn radius the load radius must be.

## Related chapters

- [Two radii, one level by distance and versions by distance](tiles/radii.md), and
  [the examples `fields` and `streaming`](tiles/examples.md): the rest of this chapter.
- [The three distances](distances.md): load radius, spawn radius and draw distance on
  one worked example, with a table of starting values; [the city, a tour](city.md).
- [Draw distance](draw-distance.md), [Occluders](occluders.md) and
  [Levels of detail](lod.md): what is drawn of what exists.
- [Levels and loading](levels.md): one level at a time, and loading by parts.
- [Collision](collision.md) and [Climbing](climbing.md): what `tiles.collision` and
  `tiles.ledges` are given to.
- [Spawners](workflow/spawners.md) and [Kinds](workflow/kinds.md): what the objects of a
  tile can be.
- [Reference](reference.md#tiles): every call of `Tiles`.
