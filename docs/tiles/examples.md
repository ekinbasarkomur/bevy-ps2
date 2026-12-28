# The examples `fields` and `streaming`

The two example programs of the chapter [Large worlds](../tiles.md), each read from top
to bottom: what it shows, its source in reading order, what its checks prove, and
changes to try. `fields` is the world in tiles; `streaming` is one level whose objects
and props come and go by distance. A third, larger one is [the city](../city.md).

## The `fields` example

### What it shows

A world streamed in tiles. A runner crosses four tiles of rolling fields, each 128 m a
side, in a straight line. Tiles come in ahead of it and are given back behind it, the
empty tile to the west (the sea) among them. The runner walks across the seams without
a stop or a fall. Rocks and a post are spawned near and despawned far, and a beacon is
loaded at 300 m, spawned at 100 m and drawn in three versions by its distance.

![A red runner on rolling green fields, a post beside it; five lines of text: tile 0 0, 3 tiles, 7 pieces, 1 prop, and what loading took](../images/examples/fields.png)
*`fields` at its 150th frame: the runner has just passed the post, in tile (0, 0).*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc fields --run` |
| In a browser | `./x web fields --run` |
| On a console | `./x ps2 fields --release --run` |
| Its checks | `./x pc fields --test`, `./x web fields --test`, `./x ps2 fields --release --test` |

### Controls

Left stick (W A S D on the keyboard): run, at 16 m a second. Nothing else is read; the
camera follows.

In the PC's window and on the web page the runner is yours and the checks do not run.
F1 (or "Play by itself" on the page) starts the game again with its script. In a test
and on a console the script runs the first 1,800 frames: east to x = 440 m, with a
stop of 60 frames 70 m from the beacon. After that the stick is yours.

### Its assets

Twelve files in `examples/fields/assets/`, all written by
`examples/fields/make-assets.py`, which needs no modelling program:

| File | What it is |
|---|---|
| `levels/LVL_Field_10x20.glb` to `LVL_Field_13x20.glb` | The four tiles: a ground of 8 m squares, three rocks, and in one a block, in one a post's place, in one a beacon's |
| `collision/COL_Field_10x20.glb` to `COL_Field_13x20.glb` | What is walked on: the ground, a skirt 3 m down round its edge, the block |
| `props/PROP_Post.glb` | A post |
| `props/PROP_Beacon.glb`, `PROP_Beacon_LOD1.glb`, `PROP_Beacon_LOD2.glb` | A beacon in three versions |

The script writes each tile around the tile's own middle and takes the ground's height
from one function of the *world's* x and z, so that two tiles have the same heights
where they meet:

From `examples/fields/make-assets.py`, lines 156-162:

```python
    ox, oz = tile[0] * TILE, tile[1] * TILE
    n = int(TILE / STEP)
    positions, uvs, triangles = [], [], []
    for j in range(n + 1):
        for i in range(n + 1):
            x, z = -TILE / 2 + i * STEP, -TILE / 2 + j * STEP
            positions.append((x, height(x + ox, z + oz), z))
```

The skirt is there on purpose. Tiles are often made with a wall going down round the
edge so that no crack shows; to the converter the edge of the ground above such a wall
is a ledge. The example shows that streaming leaves those out
([The seams](../tiles.md#the-seams)). There is no file for tile (−1, 0): that one is
the sea.

To change the world, edit the numbers at the top of the script, run
`python3 examples/fields/make-assets.py`, and build again.

### A tour of the source

All of it is `examples/fields/src/lib.rs`.

**The app.** One plugin, the [`Tiles` resource](../tiles.md#a-world-in-tiles), a
resource `Story` for what the checks look at. `setup` runs once; `run`, `watch` and
`hud` run every frame in that order; `checks` runs first in every frame and acts once.

From `examples/fields/src/lib.rs`, lines 134-138:

```rust
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, watch, hud).chain())
        .add_systems(First, checks)
        .run();
```

**The world's numbers** are constants at the top: the tile's side, the three radii and
the margin.

From `examples/fields/src/lib.rs`, lines 54-56:

```rust
const SPAWN_RADIUS: f32 = 100.0;
const LOAD_RADIUS: f32 = 180.0;
const PROP_RADIUS: f32 = 320.0;
```

A tile is loaded when its square is within 180 m; a prop's file when its object is
within 320 m. The second is larger than the first, and that is worth a thought: a prop
is only known once its tile is in memory, so the beacon's file is read as soon as its
tile arrives, about 303 m away.

**`setup`** spawns the runner (a red box with a [`Character`](../characters.md) in the
game's own `Runner` component), a camera and the line of text. It loads nothing: every
file comes through `Tiles`.

**`run`** is the whole game. It tells the world where the runner is, waits for the tile
under its feet, takes a velocity from the script or the stick, and walks on the
collision of every loaded tile
([the three calls](../tiles.md#a-world-in-tiles)). Then it notes, for the checks,
whether the step was a full stride and how far the feet are from where the height
function says the ground is:

From `examples/fields/src/lib.rs`, lines 219-225:

```rust
    if script && velocity.x == SPEED {
        story.walking_frames += 1;
        if feet.x - before.x < SPEED * STEP * 0.8 {
            story.stops += 1;
        }
        let off = (feet.y - height(feet.x, feet.z)).abs();
        story.off_ground = story.off_ground.max(off);
```

The moves are worked out with a fixed step of a fiftieth of a second, not with the
clock, so that every machine walks the same.

**The part that plays by itself** is in `run` too: while
[`bevy_ps2::self_play()`](../input/more.md#recorded-input-and-games-that-play-by-themselves)
says so, the velocity is "east", except for 60 frames when the runner reaches the point
70 m from the beacon. There it sways 3 m to and fro across that line, to tempt the
beacon's version to flicker:

From `examples/fields/src/lib.rs`, lines 201-206:

```rust
        if story.sway_left > 0 {
            // To and fro across the 70 m line, 3 m each way.
            let phase = (SWAY_FRAMES - story.sway_left) as f32 * 0.2;
            let target = sway_at + 3.0 * bevy_math::ops::sin(phase);
            velocity = Vec3::X * ((target - feet.x) / STEP).clamp(-SPEED, SPEED);
            story.sway_left -= 1;
```

**`watch`** reads the four messages
([What a game is told](../tiles.md#what-a-game-is-told)), asks for ledges along the
seams, and follows two objects by name: the beacon and the post. An object's number is
looked up in its tile's scene:

From `examples/fields/src/lib.rs`, lines 317-319:

```rust
fn beacon_object(tiles: &Tiles, scenes: &Scenes) -> Option<usize> {
    scenes.object_named(tiles.scene_of(BEACON_TILE)?, "Beacon")
}
```

With that number, `tiles.piece(tile, object)` says whether it is spawned and
`tiles.prop_shown(tile, object)` which version is drawn
([Versions by distance](radii.md#versions-by-distance)).

**`hud`** writes the tile the runner is in and figures from
[`TileStats`](../tiles.md#what-it-reports): what there is now, then what loading has taken
so far. These lines are for a run from a disc or a USB stick, which has nowhere to print to:

| On the screen | What it is |
|---|---|
| `LOAD MOST ... US` | the most microseconds one frame spent loading |
| `DEVICE`, `ENGINE` | the longest single question to the device, and the longest part of the engine's own work, in microseconds |
| `HEAP TILE`, `PROP` | the most memory one tile, and one version of a prop, has kept, in bytes |
| `WAITS`, `OVER` | times something waited for a free slot, and times a slot went over its budget: both should stay 0 |

**`checks`** prints one long line of everything measured at frame 1,800, then the checks.

### What it checks

16 checks (`./x pc fields --test`); the program prints each with `ok` or `FAIL`:

- the runner crossed four tiles to the end
- tiles came in (the sea to the west among them) and went again
- never more tiles at once than there are slots
- no frame spent more than its loading budget (4 ms, and one part over)
- no stop at a seam: every running frame moved at least 80% of its stride
- no fall at a seam: the feet stayed on the ground (25 cm)
- no ledge where two tiles meet, and the block's ledge is there
- objects were spawned near and despawned far
- 300 m away the beacon was loaded, its finest version not, and not spawned
- 80 m away the beacon was spawned
- the beacon was drawn coarsest, finer, finest, then coarser and coarsest again
- standing at 70 m and swaying 3 m, its version did not flicker
- the post was spawned, despawned walking away, then given back
- the four tiles draw with one picture of grass: none of it in a tile's own memory
- memory stayed in its budgets
- something was drawn

What they prove, by group:

- **The first four**: tiles are loaded and given back as the runner moves, five in all
  with exactly one of them empty; the slots are never exceeded; and loading is spread
  over frames (a frame may finish the part it began, hence "one part over").
- **Stop, fall, ledge**: many tiles answer as one level. More than a thousand running
  frames each moved a full stride and kept the feet within 25 cm of the height
  function, across three seams; no ledge was found within a metre of a seam, while the
  block in tile (1, 0) kept its real one.
- **Spawned near, despawned far**: at least eight objects came and four went.
- **The four about the beacon**: the two radii and the versions. At 300 m its file is
  in memory, the finest version is not, and it is no entity; at 80 m it is one; the
  versions come in order both ways and hold still at a boundary.
- **The post**: a prop's file is given back once its only object is far, after the
  object itself was despawned.
- **Memory**: no slot went over its heap budget, nothing waited for a slot, no file
  failed, and the textures of a tile fit 16 KB and of a prop 4 KB.

### Ideas to change

The tables of the chapter have more: [the tiles](../tiles.md#try-changing),
[their memory](../tiles.md#try-changing-1) and
[the versions](radii.md#try-changing-2).

| Change | What happens |
|---|---|
| `.spawn_radius(SPAWN_RADIUS)` → `40.0` | The post and the beacon stand up late, 40 m away; of the beacon only the two finer versions are ever seen. 2 checks fail |
| `.load_radius(LOAD_RADIUS)` → `60.0` | Tiles are asked for 60 m ahead; the run still never stops at an edge that is not there. 2 checks fail |

### Uses

### Console status

Run on a console on 27 December 2026 with the files coming through the network: 15 of 15 in
two runs, its worst frame loading for 6,069 and 5,914 microseconds, 60,864 bytes of heap a
tile. Passed again on 28 December, with the loader as it is now. Nothing has been read from a
disc yet. Everything is in `examples/fields/src/lib.rs` and `examples/fields/make-assets.py`.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## The `streaming` example

### What it shows

One level streamed by distance, without tiles (`Tiles::level`). A runner crosses a flat
meadow 640 m long. Its ground is ten objects of 64 m; five crates and a barrel stand
along it. Each object is an entity only within 100 m of the runner, the crates' and the
barrel's files are in memory within 320 m, and two objects have a distance of their
own.

![A blue runner on a flat green meadow, a crate ahead; five lines of text: 4 objects spawned, 2 props in memory, and what loading took](../images/examples/streaming.png)
*`streaming` at its 150th frame: four objects exist, and both prop files are in
memory.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc streaming --run` |
| In a browser | `./x web streaming --run` |
| On a console | `./x ps2 streaming --release --run` |
| Its checks | `./x pc streaming --test`, `./x web streaming --test`, `./x ps2 streaming --release --test` |

### Controls

Left stick (W A S D on the keyboard): run. Nothing else is read.

In the PC's window and on the web page the runner is yours; F1 (or "Play by itself" on
the page) starts the game again with its script. In a test and on a console the script
runs east for the first 2,050 frames, to x = 600 m.

### Its assets

Four files in `examples/streaming/assets/`, written by
`examples/streaming/make-assets.py` with the small glTF writer of the `fields` script:

| File | What it is |
|---|---|
| `levels/LVL_Meadow.glb` | Ten pieces of ground, `Ground.000` to `Ground.009`; five empties `Crate.000` to `Crate.004` and one `Barrel`, each with `PropSpawn` |
| `collision/COL_Meadow.glb` | One flat floor from x = −32 to x = 608, 40 m wide |
| `props/PROP_Crate.glb`, `props/PROP_Barrel.glb` | A crate with a 16 × 16 texture; a barrel in one colour |

The ground is cut into ten objects so that each can be spawned by itself:

From `examples/streaming/make-assets.py`, lines 44-46:

```python
for k in range(PIECES):
    positions, triangles, uvs = ground_piece(-32.0 + PIECE * k)
    glb.node(f"Ground.{k:03}", glb.mesh(f"Ground.{k:03}", positions, triangles, grass, uvs))
```

The collision is not cut: a level's collision is in memory whole. The crate at x = 340
has `SpawnRadius` = 30 and the barrel `LoadRadius` = 200
([the properties](radii.md#the-spawnradius-loadradius-and-proploddistances-properties)).
Run `python3 examples/streaming/make-assets.py` after a change.

### A tour of the source

All of it is `examples/streaming/src/lib.rs`, and it has the shape of `fields`: the
`Tiles` resource in `main` ([quoted here](radii.md#two-radii-loaded-then-spawned)),
then `setup`, `run`, `watch`, `hud` and `checks`.

From `examples/streaming/src/lib.rs`, lines 102-106:

```rust
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, watch, hud).chain())
        .add_systems(First, checks)
        .run();
```

**`setup`** spawns the runner, the camera and the text. It loads nothing.

**`run`** centres the world on the runner, waits for the level
(`tiles.is_loaded(LEVEL)`), and walks on `tiles.collision(&scenes)`. **The part that
plays by itself** is three lines of it:

From `examples/streaming/src/lib.rs`, lines 159-162:

```rust
    if script {
        if feet.x < FINISH {
            velocity = Vec3::X * SPEED;
        }
```

**`watch`** counts the messages and asks, at chosen distances, what exists. A crate 300 m
ahead:

From `examples/streaming/src/lib.rs`, lines 212-216:

```rust
    if (296.0..304.0).contains(&distance(CRATES[3])) {
        story.far_seen = true;
        story.far_loaded = tiles.prop_loaded("Crate", 0);
        story.far_spawned |= up(crates[3]);
    }
```

the crate with its own radius, at twice that radius and well inside it:

From `examples/streaming/src/lib.rs`, lines 220-226:

```rust
    let shy = distance(CRATES[SHY_CRATE]);
    if shy < 2.0 * SHY_RADIUS && story.shy_at_60.is_none() {
        story.shy_at_60 = Some(up(crates[SHY_CRATE]));
    }
    if shy < SHY_RADIUS - 10.0 && story.shy_at_20.is_none() {
        story.shy_at_20 = Some(up(crates[SHY_CRATE]));
    }
```

and the barrel's three moments: spawned, despawned, its file given back. The last is
`!tiles.prop_loaded("Barrel", 0)` after the barrel has gone. It also counts how many of
the ten ground pieces exist at once.

**`hud`** shows how many objects and props there are, and the same figures of loading as
[in `fields`](#the-fields-example) (`HEAP LEVEL` is the level's memory). **`checks`** prints
what was measured at frame 2,050, then the checks.

### What it checks

10 checks (`./x pc streaming --test`); the program prints each with `ok` or `FAIL`:

- the runner crossed the meadow, to the far end, on its ground
- 300 m away a crate's prop was in memory and the crate not spawned
- 80 m away a crate was spawned
- a crate with a spawn radius of its own (30 m) was not there at 60 m, and was at 20 m
- the barrel was spawned, despawned walking away, then its file given back
- only the ground near the runner was spawned (at most 5 of 10 pieces at once)
- every spawn and despawn was told, with the object's number
- memory stayed in its slots and budgets
- no frame spent more than its loading budget (4 ms, and one part over)
- something was drawn

What they prove:

- **Crossed the meadow**: the level's collision is whole although its ground is
  spawned in pieces, and it holds the runner 600 m from the start (the meadow is wider
  than the 64 cells of 4 m of one collision lookup).
- **300 m and 80 m**: the two radii, each at work by itself.
- **The crate at 60 m and 20 m**: an object's own `SpawnRadius` wins over the game's.
- **The barrel**: an object's own `LoadRadius`; as the only object that places
  `PROP_Barrel`, its file leaves when the runner is 200 m (and the margin) away.
- **At most 5 of 10**: a level cut into top-level objects is spawned piece by piece.
- **Told, with the number**: at least 16 spawns and 12 despawns were sent as messages,
  eight or more of them naming a crate.
- **Memory and time**: never more than the two prop slots, no wait, no slot over its
  budget, no failed file; loading stayed within its budget.

### Ideas to change

The tables of the chapter have more: [the two radii](radii.md#try-changing) and
[the properties](radii.md#try-changing-1).

| Change | What happens |
|---|---|
| `.prop_budget(2, 4, 64)` → `(1, 4, 64)` | One prop file in memory at a time, for a crate and a barrel that both want theirs. 2 checks fail |
| `SPAWN_RADIUS` 100 → 200, by `.spawn_radius(200.0)` | Fewer comings and goings (10 pieces go instead of 13), more there at once. 2 checks fail |

### Uses

### Console status

Run on a console on 27 December 2026 with the files coming through the network: 10 of 10,
its worst frame loading for 5,969 microseconds. Its test prints nothing for 41 seconds
there. Not from a disc yet. Everything is in `examples/streaming/src/lib.rs` and
`examples/streaming/make-assets.py` (which reads its helpers from
`examples/fields/make-assets.py`).
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## Related chapters

- [Large worlds](../tiles.md) and [Two radii, and versions by distance](radii.md): the
  chapter these examples belong to.
- [The city, a tour](../city.md): tiles, the two radii and the draw distance in one
  larger example laid out in Blender.
- [Levels of detail](../lod.md): the `lod` example streams a tower in four files.
