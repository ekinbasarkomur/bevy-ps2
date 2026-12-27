# Two radii, and versions by distance

Part of the chapter [Large worlds](../tiles.md). A tile that is in memory still holds
far more than the player can see. This page is about what happens *inside* the loaded
tiles: each object becomes an entity only near the player, the file of a prop is read
well before that, and a prop made in several versions is drawn in the one that suits
its distance. All of it also works for one ordinary level, without tiles.

## Two radii: loaded, then spawned

Two distances from the player, the larger one first:

- **The load radius.** Inside it the *file* of a prop that an object places is in
  memory. Nothing is drawn and no entity exists yet.
- **The spawn radius.** Inside it the object is an entity, with everything under it:
  it is drawn, it moves, it can be asked about.

The gap between them is time. Reading a file takes a while; a thing must not come into
view before its file is there. ([The three distances](../distances.md) shows these two
beside the draw distance, the third, in one small city.)

The smallest use is `examples/streaming`: one meadow 640 m long with five crates and a
barrel along it.

From `examples/streaming/src/lib.rs`, lines 94-101:

```rust
        .insert_resource(
            Tiles::level("Meadow")
                .load_radius(LOAD_RADIUS)
                .spawn_radius(SPAWN_RADIUS)
                .hysteresis(MARGIN)
                .tile_budget(16, 512)
                .prop_budget(2, 4, 64),
        )
```

`LOAD_RADIUS` is 320 m, `SPAWN_RADIUS` 100 m and `MARGIN` 8 m. The game calls
`tiles.center_on(feet)` every frame, as for [a world in tiles](../tiles.md#a-world-in-tiles),
and that is all its code does about distances. What follows happens by itself:

1. **What is spawned as one.** Each *top-level object* of the level (an object without
   a parent), with everything under it, is one piece. The meadow's ground is ten
   top-level objects of 64 m, so only the ground near the runner exists.
2. **When.** A piece is spawned when the ball round its meshes comes within the spawn
   radius of the player, and despawned when it is beyond the radius plus the margin
   (108 m here). An object without a mesh, such as an empty that places a prop, counts
   as its own place. At most `spawns_per_frame` pieces (8 unless set) are spawned in
   one frame, nearest first, so a piece can appear a few metres inside its radius.
3. **Props.** An object with [`PropSpawn`](../levels/placing.md#the-propspawn-property)
   places a prop (`props/PROP_<name>`). The prop's file is read once such an object is
   within the load radius, and given back once no object within reach needs it. If the
   object is spawned before the file is in, it is spawned without the prop, and the
   prop appears under it a few frames later.

The level's file says where the crates are. The script that writes it stands in for
Blender here:

From `examples/streaming/make-assets.py`, lines 47-52:

```python
for k, x in enumerate(CRATES):
    extras = {"PropSpawn": "Crate"}
    if x == 340.0:
        extras["SpawnRadius"] = 30.0
    glb.node(f"Crate.{k:03}", None, (x, 0.0, 6.0), extras)
glb.node("Barrel", None, (BARREL, 0.0, 6.0), {"PropSpawn": "Barrel", "LoadRadius": 200.0})
```

Five empties place `PROP_Crate` and one places `PROP_Barrel`. Two of them carry a
distance of their own, which the next part explains:
[`SpawnRadius` and `LoadRadius`](#the-spawnradius-loadradius-and-proploddistances-properties).

### Knowing what came and went

A [`PieceSpawned`](../reference.md#piecespawned) or
[`PieceDespawned`](../reference.md#piecedespawned) message names the tile, the object's
number and the root entity. The number is the object's place among the objects of the
level's file, the same every time, so a game can keep what happened to an object (a
crate broken, a door opened) while it is despawned and put it back when it is spawned
again. `streaming` looks up the numbers of its crates by name and counts the messages
about them:

From `examples/streaming/src/lib.rs`, lines 197-202:

```rust
    let object = |name: &str| scenes.object_named(level, name);
    let crates: [Option<usize>; 5] = core::array::from_fn(|k| object(&format!("Crate.{k:03}")));
    for message in spawned.read() {
        story.spawned += 1;
        story.crate_messages += crates.contains(&Some(message.object)) as u32;
    }
```

Asking instead of listening: `tiles.piece(tile, object)` is the root entity while the
object is spawned, and `tiles.prop_loaded("Crate", 0)` says whether the prop's file is
in memory.

From `examples/streaming/src/lib.rs`, lines 209-209:

```rust
    let up = |object: Option<usize>| object.is_some_and(|o| tiles.piece(LEVEL, o).is_some());
```

**Kinds and properties in a streamed world.** An object or a prop that arrives by
distance is set up like any other: its property rules and its
[kind](../workflow/kinds.md) are applied when it is spawned, and again each time it
comes back. A value the marker of a prop sets for its copy reaches the prop's root when
the prop arrives
([Copies made in code, and props that arrive later](../workflow/copies-and-rules.md#copies-made-in-code-and-props-that-arrive-later)).
What a kind remembered is gone when its object is despawned: keep what must last in a
resource.

### One level streamed by distance

`Tiles::level("Meadow")` is the world of one tile that is always there: the level
`LVL_Meadow` with `COL_Meadow`. The level itself stays in memory; its objects come and
go by the spawn radius and its props by the load radius, exactly as in a world of
tiles. The game asks for its collision the same way, and waits for it the same way:

From `examples/streaming/src/lib.rs`, lines 153-156:

```rust
    tiles.center_on(feet);
    if !tiles.is_loaded(LEVEL) {
        return;
    }
```

`LEVEL` is `TileCoord::new(0, 0)`: the one tile. Use this for a level that fits in
memory as a file but has too many objects to keep as entities.

### Choosing the radii

**The spawn radius is about what is seen**: a little beyond the camera's far plane, the
[draw distance](../draw-distance.md) or the fog's end, so that nothing appears in view.

**The load radius is about time**: the player must not reach the spawn radius before
the file is in. At a run of 8 m a second and a disc that gives about 1 MB a second with
its seeks *(not measured for this project)*, 200 m more than the spawn radius gives 25
seconds of reading. A larger load radius holds more files at once:
`TileStats::most_props` says how many there were.

In a world of tiles, a prop is only known once its tile is loaded. `.prop_radius(m)`
gives props a load radius of their own, but one beyond the tiles' reach sees no
further.

### Settings and defaults

| Setting | What it does | Unless set |
|---|---|---|
| `.spawn_radius(m)` | objects within it are entities | 100 m |
| `.load_radius(m)` | tiles within it are in memory, and props too | the tile's side. For `Tiles::level` that is "everywhere": set it, or every prop file is in memory |
| `.prop_radius(m)` | props within it are in memory, if not the load radius | the load radius |
| `.hysteresis(m)` | the margin past every distance before a thing goes again | 8 m |
| `.spawns_per_frame(n)` | pieces spawned, or props put in, each frame | 8 |
| `Tiles::level(name)` | one level that is always there, streamed inside | |

Both radii are measured from the point given to `center_on`, in three dimensions.

### Try changing

Edits to `examples/streaming/src/lib.rs`. `./x pc streaming --run` to look (F1 lets the
script run), `./x pc streaming --test` for the checks, `git checkout examples/streaming`
to put the file back.

| Change | What you see | What the checks report |
|---|---|---|
| `.spawn_radius(SPAWN_RADIUS)` → `200.0` | Up to 8 of the ground's 10 pieces are there at once, not 5 | 8 passed, 2 failed: "only the ground near the runner was spawned (at most 5 of ...", "every spawn and despawn was told, with the object's number" |
| `.load_radius(LOAD_RADIUS)` → `90.0` | Hardly anything: every crate uses the same file, which some crate nearby keeps in memory, and the barrel has a `LoadRadius` of its own | All 10 pass |
| `.prop_budget(2, 4, 64)` → `(1, 4, 64)` | The crate's file and the barrel's take turns in one slot: `waits` counts 838, and the far crate's prop is not ready | 8 passed, 2 failed: "300 m away a crate's prop was in memory and the crate not spawned", "memory stayed in its slots and budgets" |

### Common mistakes

- **Everything in the level appears and disappears at once**: the level is one
  top-level object, or everything hangs under one parent. A piece is a top-level
  object: split the ground, and do not parent the whole level to one empty.
- **A prop pops into view**: the spawn radius is inside what the camera shows. Put it
  a little beyond the draw distance or the fog's end.
- **An object stands there for a moment without its prop**: the load radius is too
  near the spawn radius for the time the file takes.
- **What a crate remembered is gone when the player comes back**: it was despawned and
  spawned again. Keep it by the object's number from `PieceDespawned`.
- **A thing the game needs everywhere is not there** (a boss, a train on a timetable):
  give it a large `SpawnRadius`, or make it in code.

### Used in

Every example in which `.spawn_radius`, `.load_radius`, `.prop_radius`, `PieceSpawned` or
`PieceDespawned` is found (looked for by `tools/doc-page.py index` in every example's
code, asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `.spawn_radius` at `examples/city/src/lib.rs` line 172; `.load_radius` at line 171; `PieceSpawned` at `examples/city/src/tour.rs` line 39; `PieceDespawned` at line 40 | 100 m and 228 m |
| [`fields`](examples.md#the-fields-example) | `.spawn_radius` at `examples/fields/src/lib.rs` line 128; `.load_radius` at line 127; `.prop_radius` at line 129; `PieceSpawned` at line 245; `PieceDespawned` at line 246 | Both, and a third for the props |
| [`lod`](../lod/examples.md#the-lod-example) | `.spawn_radius` at `examples/lod/src/lib.rs` line 91; `.load_radius` at line 90 | 170 m and 250 m |
| [`streaming`](examples.md#the-streaming-example) | `.spawn_radius` at `examples/streaming/src/lib.rs` line 97; `.load_radius` at line 96; `PieceSpawned` at line 190; `PieceDespawned` at line 191 | 100 m and 320 m |

### What it costs

Console status: run on a console by `streaming` and `fields`, with the files coming through
the network. Each frame one distance is worked out
for every top-level object of the loaded tiles, and one for every prop they place;
then at most `spawns_per_frame` spawns. The queue of pieces to spawn is kept between
frames, so nothing is allocated for it per frame. Props inside a streamed prop are not
loaded.

## The `SpawnRadius`, `LoadRadius` and `PropLodDistances` properties

### What it does

Three custom properties that give **one object of a streamed level** its own distances
instead of the game's: how near the player must be for it to exist (`SpawnRadius`), how
near for its prop's file to be in memory (`LoadRadius`), and where its prop's coarser
versions take over (`PropLodDistances`). A bin can exist only up close, a landmark
from far away, and two copies of one tower can change versions at different distances.

### Where to put it in Blender

On a **top-level object** of a level that is streamed (a tile, or the level of
`Tiles::level`): Object tab → Custom Properties → New. `SpawnRadius` and `LoadRadius`
are numbers (type **Float**); `PropLodDistances` is text (type **String**) with commas
between the numbers. `LoadRadius` and `PropLodDistances` only mean something on an
object that places a prop: one with `PropSpawn`.

![The add-on's panel for a copy of PROP_Tower in the tile LVL_City_2x0: PropSpawn Tower, SpawnRadius 220 m, PropLodDistances 50,110](../images/distances/city-tower-copy.png)
*A tower's marker in `examples/city`, in the [add-on's panel](../workflow/addon.md#the-panel):
it exists within 220 m, and its versions change at 50 m and 110 m.*

They belong on the *marker* in the level, not on the prop's root: the level must know
them before the prop's file is read.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `SpawnRadius` | a number, metres | the game's `.spawn_radius` (100 m unless set) | The object, with everything under it, is an entity within this distance of the player |
| `LoadRadius` | a number, metres | the game's `.prop_radius`, or else its `.load_radius` | The file of the prop this object places is in memory within this distance |
| `PropLodDistances` | text: numbers with commas, rising: `30,70` | the game's `.prop_lods` for that prop, or else its `.lod_distances`; with neither, one version | Where each coarser version of the prop takes over: `PROP_<name>` up to 30 m, `_LOD1` up to 70 m, `_LOD2` beyond |

### What it becomes in the game

No component. The values are read when the object's tile comes in and kept in the
[`Tiles`](../reference.md#tiles) resource for as long as the tile is loaded. The
entity, once spawned, also carries them in its
[`Properties`](../reference.md#properties) like any custom property.

### Example

In `examples/streaming`, the level `assets/levels/LVL_Meadow.glb` has two such objects,
written by the lines of `make-assets.py` quoted [above](#two-radii-loaded-then-spawned):

```text
Crate.002:  PropSpawn = Crate    SpawnRadius = 30.0
Barrel:     PropSpawn = Barrel   LoadRadius = 200.0
```

In `examples/fields`, the beacon of tile (2, 0) (`assets/levels/LVL_Field_12x20.glb`):

From `examples/fields/make-assets.py`, lines 235-238:

```python
    for (place, prop, extras) in ((POST, "Post", {}), (BEACON, "Beacon", {"PropLodDistances": "30,70"})):
        x, z = place[0] - ox, place[1] - oz
        if abs(x) <= TILE / 2 and abs(z) <= TILE / 2:
            glb.node(prop, None, (x, height(place[0], place[1]), z), dict(extras, PropSpawn=prop))
```

### The same from code

The game's own numbers are the same three settings for every object at once:

From `examples/fields/src/lib.rs`, lines 127-129:

```rust
                .load_radius(LOAD_RADIUS)
                .spawn_radius(SPAWN_RADIUS)
                .prop_radius(PROP_RADIUS)
```

and for one prop by name, `.prop_lods`, which `examples/lod` uses for its tower:

From `examples/lod/src/lib.rs`, lines 93-93:

```rust
                .prop_lods("Tower", &VERSIONS)
```

There is no call for one object's own radius: that is what the properties are for.

### What the converter and the loader do

1. **Export** (Blender): the custom properties become the node's `extras` in the glTF
   file: `"extras": {"PropSpawn": "Crate", "SpawnRadius": 30.0}`.
2. **Build**: `tools/gltf2scene.py`, function `properties_of`, writes each into the
   scene file as a name with a number or a text. It does not look at these names.
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads them back into the
   object's list of properties.
4. **When the tile comes in**: `tile_in` in `crates/bevy_ps2/src/tiles.rs` goes through
   the tile's top-level objects (`Scenes::top_objects`) and reads
   `properties.number("SpawnRadius")`, `properties.number("LoadRadius")` and
   `properties.text("PropLodDistances")` (split at the commas by `properties_lods`).
   Every frame after that, `spawn_and_despawn` and `choose_props` compare distances
   with what was read.

All three are read from the **top-level object's** properties. A prop's empty that
hangs under another object takes its `LoadRadius` and `PropLodDistances` from that
top-level object, and so does every other prop under it.

### Try changing

Tried on `examples/streaming` and `examples/fields` by changing the line of the asset
script and running it again (`python3 examples/streaming/make-assets.py`, then
`./x pc streaming --test`).

| Change | What you see | What the checks report |
|---|---|---|
| Crate 3: `extras["SpawnRadius"] = 30.0` → `150.0` | It is there at 60 m, sooner than the other crates | 9 passed, 1 failed: "a crate with a spawn radius of its own (30 m) was ..." |
| → `"30"` (text) | A text is no number, so the setting of the code counts: it is there at 60 m like any other crate | 9 passed, 1 failed: "a crate with a spawn radius of its own (30 m) was ..." |
| → `0.0` | The crate is never spawned: nothing is within 0 metres | 8 passed, 2 failed: "a crate with a spawn radius of its own (30 m) was ...", "every spawn and despawn was told, with the object's number" |
| The barrel without its `"LoadRadius": 200.0` | Its file is given back on frame 1215 instead of 840: the load radius of the code, 320 m, counts for it | All 10 pass |

### Common mistakes

- **The property does nothing**: it is on the prop's root (in the `PROP_` collection)
  and not on the marker in the level; or on a child, not on the top-level object; or
  `SpawnRadius` was typed as text.
- **`PropLodDistances` does nothing**: it is a number, not text. One distance is still
  text: `30`, typed into a String property.
- **A bin that is drawn from 70 m does not exist until 40 m**: its draw distance was
  raised and its `SpawnRadius` was not. A thing must exist before it can be drawn.
- **Confusing it with a spawner's reach**: `SpawnRadius` is not the `SpawnScatter` of a
  [spawner](../workflow/spawners.md), which is how far from itself a spawner puts what
  it makes.

### Used in

Every example in which `"SpawnRadius"`, `"LoadRadius"` or `"PropLodDistances"` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `"SpawnRadius"` in `examples/city/assets/levels/LVL_City_0x0.glb`; `"PropLodDistances"` in `examples/city/assets/levels/LVL_City_2x0.glb` | Bins at 40 m, blocks at 220 m; the towers' versions |
| [`fields`](examples.md#the-fields-example) | `"PropLodDistances"` at `examples/fields/make-assets.py` line 235 | The beacon: versions from 30 and 70 m |
| [`streaming`](examples.md#the-streaming-example) | `"SpawnRadius"` at `examples/streaming/make-assets.py` line 50; `"LoadRadius"` at line 52 | One crate that exists only within 30 m; the barrel's file from 200 m |

### Limits and messages

- Console status: `streaming` ran on a console, its files coming through the network.
- The converter and the loader print nothing about them: a value of the wrong type is
  ignored without a word. With the game's list of properties
  (`assets/properties.json`), the converter's [checks](../workflow/checks.md#checks) warn
  about a wrong type.
- `LodHide`, a number on the same object, is the distance beyond which its prop is not
  drawn at all ([Versions by distance](#versions-by-distance); the property itself is
  explained with [levels of detail](../lod.md)).
- An object's own draw distance is a different property, `DrawDistance`
  ([Draw distance](../draw-distance.md)).

## Versions by distance

A tower seen from 200 m does not need its 800 triangles, and it does not need them in
memory either. A prop in several versions is several files: `PROP_Tower` is the finest,
then `PROP_Tower_LOD1`, `PROP_Tower_LOD2` and so on, as many as you like. Streaming
draws the one for the prop's distance and keeps only the versions near that distance in
memory.

Each version is an ordinary prop file made from its own collection. Nothing in a file
says that it is a version: the name is the whole rule. `examples/fields` writes a
beacon three times, as a ball of 16 by 12 squares on a stand, a ball of 8 by 6, and a
bare box:

From `examples/fields/make-assets.py`, lines 263-273:

```python
    for suffix, around, up in (("", 16, 12), ("_LOD1", 8, 6), ("_LOD2", 0, 0)):
        glb = Glb()
        # ...
        glb.write(os.path.join(HERE, "assets", "props", f"PROP_Beacon{suffix}.glb"))
```

Where each version takes over is said in one of three places. The first that says
anything wins:

1. the object's own [`PropLodDistances`](#the-spawnradius-loadradius-and-proploddistances-properties)
   (the beacon's is `30,70`);
2. `.prop_lods("Tower", &[20.0, 45.0, 90.0])` for one prop by name;
3. `.lod_distances(&[30.0, 80.0])` for every other prop.

With none of them a prop has one version. `fields` watches which version of its beacon
is drawn as the runner comes up to it and passes:

From `examples/fields/src/lib.rs`, lines 291-298:

```rust
    if let Some(shown) = object.and_then(|o| tiles.prop_shown(BEACON_TILE, o))
        && story.shown.last() != Some(&shown)
    {
        story.shown.push(shown);
        if story.sway_left > 0 {
            story.sway_changes += 1;
        }
    }
```

`tiles.prop_shown(tile, object)` is the version drawn now, 0 for the finest. The list
ends as `[2, 1, 0, 1, 2]`: coarsest, finer, finest, and back.

What the engine takes care of:

- **No flicker.** A version changes only `hysteresis` metres past its distance, both
  ways. `fields` stops its runner 70 m from the beacon and sways it 3 m to and fro for
  60 frames: the version does not change once.
- **Only what is needed is in memory.** A version is read `preload` metres (10 unless
  set) before the distance where it takes over, and given back once it is neither near
  its distance nor drawn. 300 m from the beacon, `fields` checks that a version is in
  memory and that it is not the finest.
- **A coarser stand-in.** If the version an object should show is not in yet, the
  nearest version that is in is drawn instead (`TileStats::stand_ins`).
- **Hidden far away.** Beyond `.lod_hide(m)`, or the object's own `LodHide`, nothing is
  drawn and no version is in memory.

### Three ways to have versions

| Way | Where the versions are | In memory | Guide |
|---|---|---|---|
| Files of their own: `PROP_Tower`, `PROP_Tower_LOD1` … | one file each | only the versions near the prop's distance | this page |
| Objects in one file: `Tower`, `Tower_LOD1` … made by hand, each with a `LodDistance` | the prop's one file | all of them while the prop is | [Levels of detail](../lod.md) |
| Made by the converter from one model | the prop's one file | all of them while the prop is | [Levels of detail](../lod.md) |

The second and third need the system `lods_from_names` in the game, and work for a
streamed prop too: each copy gets its [`Lod`](../reference.md#lod) when it is spawned.
But a file is read whole, so only separate files save memory far away. Both can be used
together: separate files for the big steps, versions inside each file for the small
ones. `examples/city` has a building of each sort
([Big things](../distances.md#big-things-always-drawn-in-fewer-triangles)).

### Settings and defaults

| Setting | What it does | Unless set |
|---|---|---|
| `.lod_distances(&[m, …])` | where each coarser version of every prop takes over | empty: one version |
| `.prop_lods(name, &[m, …])` | the same for the prop `PROP_<name>` alone | |
| `.lod_hide(m)` | beyond this a prop is not drawn at all | drawn as far as it is spawned |
| `.hysteresis(m)` | a version changes this far past its distance, both ways | 8 m |
| `.preload(m)` | how early a version is read before it is needed | 10 m |
| `.prop_budget(count, video_kb, heap_kb)` | how many versions can be in memory at once, and what each may take | 16, 16 KB, 256 KB |

A version whose file does not exist is simply never drawn: the nearest one that is in
memory stands in for it.

### Try changing

Tried on `examples/fields`: the first two rows by an edit to `src/lib.rs`, the others
by an edit to `make-assets.py` and running it again.

| Change | What you see | What the checks report |
|---|---|---|
| `src/lib.rs`: `.load_radius(LOAD_RADIUS)` → `.load_radius(60.0)` | The beacon's files are asked for 60 m away, nearer than where the coarsest version is meant to be seen: that one never shows | 13 passed, 2 failed: "300 m away the beacon was loaded, its finest version not, and not spawned", "the beacon was drawn coarsest, finer, finest, then coarser and coarsest again" |
| `src/lib.rs`: `.prop_budget(6, 4, 64)` → `(1, 4, 64)` | One slot, one version: whichever came first, the middle one, is drawn at every distance | 12 passed, 3 failed: "300 m away the beacon was loaded, its finest version not, and not spawned", "the beacon was drawn coarsest, finer, finest, then coarser and coarsest again", "memory stayed in its budgets" |
| `make-assets.py`: `"PropLodDistances": "30,70"` → `"30"` | Two versions in use: the third is never drawn, whatever the distance | 14 passed, 1 failed: "the beacon was drawn coarsest, finer, finest, then coarser and coarsest again" |

### Common mistakes

- **Only the finest version is ever drawn**: no distances were given. Without
  `PropLodDistances`, `.prop_lods` or `.lod_distances` a prop has one version, and the
  `_LOD` files are never read.
- **A version never appears**: the file's name. `PROP_Beacon_LOD1`, with the number
  counting from 1 and no gap.
- **The version changes late**: by design, `hysteresis` metres past its distance. With
  30 m and a margin of 8 m the finest version comes at 22 m on the way in and goes at
  38 m on the way out.
- **All the versions are in memory**: they are objects inside one file. Only files of
  their own are loaded one by one.

### Used in

Every example in which `.prop_lods`, `.lod_distances`, `.lod_hide`, `.prop_shown` or
`file:assets/props/PROP_*_LOD1*` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | the file `examples/city/assets/props/PROP_Tower_LOD1.glb` | The tower in three files |
| [`fields`](examples.md#the-fields-example) | `.prop_shown` at `examples/fields/src/lib.rs` line 291; the file `examples/fields/assets/props/PROP_Beacon_LOD1.glb` | The beacon in three files |
| [`lod`](../lod/examples.md#the-lod-example) | `.prop_lods` at `examples/lod/src/lib.rs` line 93; `.prop_shown` at line 225; the file `examples/lod/assets/props/PROP_Tower_LOD1.glb` | The tower in four files |

### What it costs

Console status: **passed on a console**, in `fields` and `lod` (27 December 2026), with the
files coming through the network. A version in memory takes a prop slot with its own stretch
of video memory ([Memory: slots and budgets](../tiles.md#memory-slots-and-budgets)); around a
distance where versions change, two versions of one prop are in memory at once. Changing a
version despawns the old one's entities and spawns the new one's, and counts against
`spawns_per_frame`.

## Related chapters

- [Large worlds](../tiles.md): the tiles themselves, their memory, the Blender side.
- [The examples `fields` and `streaming`](examples.md).
- [The three distances](../distances.md): these two radii beside the draw distance.
- [Levels of detail](../lod.md): versions inside one file, and the `lod` example,
  which streams a tower in four files.
- [Spawn points, markers and templates](../levels/placing.md): `PropSpawn`.
