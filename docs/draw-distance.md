# Draw distance

A large world costs what is drawn of it. With a draw distance, only what is within a
set distance of the camera is drawn; everything farther away is skipped before any of
its corners are worked on. It is still there: its entity is spawned, it moves, animates,
collides and thinks as before. Only its drawing stops.

This is for speed and nothing else. Nothing is cut: a mesh is drawn whole or not at
all.

The example is [`examples/draw-distance`](../examples/draw-distance/src/lib.rs): a
camera flies across a ground of 512 m with a draw distance of 60 m.

Run on a console: it draws the same triangles there as on a PC, and the times on this
page are the console's ([What it costs](#what-it-costs)).

The draw distance is one of three distances that decide what a large world costs:
[The three distances](distances.md) shows it beside the load radius and the spawn
radius in one example, a small city.

## In this chapter

- [Draw distance: only what is near is drawn](#draw-distance-only-what-is-near-is-drawn)
  - [Switch it on](#switch-it-on)
  - [One thing nearer or farther](#one-thing-nearer-or-farther)
  - [Large meshes: cut them into pieces](#large-meshes-cut-them-into-pieces)
  - [Hide the edge with fog](#hide-the-edge-with-fog)
  - [What the game can read](#what-the-game-can-read)
  - [Figures with bones](#figures-with-bones)
  - [The rules](#the-rules)
  - [What it covers](#what-it-covers)
  - [Beside the other ways of not drawing](#beside-the-other-ways-of-not-drawing)
  - [Try changing](#try-changing), [Common mistakes](#common-mistakes),
    [What it costs](#what-it-costs)
- [The `DrawDistance`, `DrawRadius` and `DrawCell` properties](#the-drawdistance-drawradius-and-drawcell-properties)
- [The `draw-distance` example](#the-draw-distance-example)

## Draw distance: only what is near is drawn

### Switch it on

In outline (not from an example):

```rust
commands.insert_resource(DrawDistance::new(60.0));   // metres
```

From then on nothing 3D farther than 60 m from the camera is drawn. Change the
resource at any time (insert it again); remove it to switch the limit off.

| Setting | Default | |
|---|---|---|
| `distance` | | Metres |
| `hysteresis` | 0.1 | A thing is left out a little past the distance and drawn again a little inside it, by this share: with 60 m, out from 66 m and back from 54 m. A thing right at the distance does not flicker |
| `from` | `DrawFrom::Camera` | Where the distance is measured from: the camera, `DrawFrom::Entity(player)` or `DrawFrom::Point(..)` |
| `flat` | off | Ignore height: measure along the ground. For a camera high above the world |
| `every` | 1 | Look at each thing once in this many frames, a different share each frame. With 4, a quarter of the world a frame, and a thing leaves or returns up to 4 frames late. What was just spawned is always looked at in its first frame |

Each has a builder method: `DrawDistance::new(60.0).flat().every(4)`.

### One thing nearer or farther

`DrawWithin` on an entity is that entity's own distance, instead of the game's:

In outline (not from an example):

```rust
commands.spawn((tower, DrawWithin::new(400.0)));      // a landmark: seen from afar
commands.spawn((pebble, DrawWithin::new(15.0)));      // clutter: only up close
commands.entity(player).insert(DrawWithin::ALWAYS);   // never left out
```

It also holds for everything under the entity that has no `DrawWithin` of its own:
put it on the root of a prop or a spawned scene and it covers all of its meshes.

Without a `DrawDistance` resource, only what carries a `DrawWithin` (or is under
something that does) is limited. That is the way to limit a few things and leave the
rest alone.

### Large meshes: cut them into pieces

The distance is measured to the nearest point of a mesh's **ball** (the ball that
holds all of its corners), not to its origin. Standing on a ground of 512 m you are
inside its ball, at distance 0: it is drawn, all of it, however small the draw
distance. A mesh is one thing to the renderer; it cannot draw half of one.

So a large mesh must be made of pieces. The converter cuts it for you, over a grid:
the setting `DrawCell` is the size of a square of that grid in metres.

| Where | |
|---|---|
| A custom property `DrawCell` on the object in Blender | That object |
| `DrawCell = 32` in `assets/lod.toml`, in the table `[default]`, `[levels]` (a folder) or `["LVL_Yard"]` (a file) | Every mesh object there; a later table wins, and the object's own property wins over all |
| `--draw-cell=32` when running `tools/gltf2scene.py` by hand | That file |

0, the default, cuts nothing. The build prints what it made:

```text
gltf2scene:   pieces 'Ground32': 8,192 triangles in 256 pieces of 32 m (32 to 32 triangles a piece, 32 on average)
```

What the cutting does and does not do:

- Each triangle goes, whole, to the square its middle is in. No triangle is cut and
  none is added: the pieces together are exactly the mesh. A triangle larger than a
  square makes its piece reach into the next ones.
- The grid runs across the object's own x and z (its width and depth as modelled),
  from the object's origin.
- Colours, texture coordinates, normals and the material stay as they were.
- A mesh no wider and no deeper than one square stays whole, wherever it stands.
- Left whole, with a note in the build: a mesh bent by bones, an animated object, and
  an object with levels of detail.
- In the game the first piece is on the object's entity and the others are its
  children, each with its own `Mesh3d`: the draw distance and the edge of the view
  each drop them one by one. Hiding or moving the object still hides or moves them all.

**Choosing the size.** A piece that straddles the distance is drawn whole, so the edge
of what is drawn is as ragged as the pieces are large. About a half of the draw
distance up to the whole of it is a good size: 32 to 64 m for 60 m. Smaller pieces
leave more out but are more entities to look at each frame, and below 50 triangles or
so a piece costs more to look at than to draw: on a console 16 m is the slowest of the
three here ([What it costs](#what-it-costs)). Measured in the example, looking along
the ground from one end with a draw distance of 60 m (triangles handed to the graphics
hardware, the crates and the rest of the scene included):

| Ground | Pieces | Without a draw distance | With 60 m |
|---|---|---|---|
| Whole | 1 | 11,701 | 8,701 |
| 64 m | 64 | 9,831 | 1,416 |
| 32 m | 256 | 8,793 | 655 |
| 16 m | 1,024 | 8,354 | 510 |

The whole ground costs its 8,192 triangles either way. During the flight with 32 m
pieces, a frame has 407 to 679 triangles, the same from one end of the ground to the
other.

### Hide the edge with fog

Things appear and disappear at the distance, and a ground in pieces ends in a ragged
line. [Fog](effects/fog.md#fog-by-distance) that has closed a little before the draw distance hides
both: what leaves is already the colour of the fog.

In outline (not from an example):

```rust
commands.insert_resource(DrawDistance::new(60.0));
commands.insert_resource(Fog::new(SKY, 30.0, 52.0));   // closed before 54 m
```

Put the fog's end inside the distance at which things come back (the distance less
the hysteresis: 54 m here), and give the sky the fog's colour at the horizon
([Make the horizon join](effects/fog.md#make-the-horizon-join)). Fog is measured
straight ahead of the camera and the draw distance all round it, so leave a few metres
between the two.

### What the game can read

What is not drawn for being too far carries the marker `OutOfDrawRange`. The engine
puts it on and takes it off; the game reads it:

In outline (not from an example):

```rust
// Enemies nobody sees think less often.
fn think(enemies: Query<&mut Enemy, Without<OutOfDrawRange>>) { .. }
fn doze(enemies: Query<&mut Enemy, With<OutOfDrawRange>>) { .. }

// What has just left, and what has just come back.
fn left(gone: Query<Entity, Added<OutOfDrawRange>>) { .. }
fn back(mut returned: RemovedComponents<OutOfDrawRange>) { .. }
```

The marker is on the entity that was measured: every entity with a mesh or a
billboard, and every entity with a `DrawWithin`. A character spawned from a scene has
its mesh on a child; to read the marker on the character's own entity, give that
entity a `DrawWithin` (the root is then measured by its own place, less its `radius`).

`DrawDistanceStats` counts what was left out of the last frame: `entities`, `copies`,
`billboards`, `shadows`, `emitters`, and `undrawn()` lists the entities.

### Figures with bones

A skinned mesh out of range is not drawn, like any other. Its animation goes on: the
bones move, the `AnimationPlayer` keeps its time and sends its events, and what is
attached to a bone follows.

Bending the mesh to its bones is the costly part of a figure, and by default it still
happens. To skip it too:

In outline (not from an example):

```rust
commands.insert_resource(DrawDistance::new(60.0).resting_skins());
```

While a figure rests, its mesh entity has no `Skin` (the engine keeps it aside and
puts it back), so `Skin::bounds` cannot be asked. It is drawn again one frame after it
comes back into range, once it has been bent.

### The rules

- **Measured to the ball.** From where the distance is measured to the nearest point
  of the mesh's ball; 0 inside it. Each mesh by itself, so the meshes of one prop may
  leave one after the other. What has no mesh (a billboard, a root) is measured to its
  own place, less its `DrawWithin::radius`.
- **Which distance.** The entity's own `DrawWithin`, else the nearest one above it in
  the tree, else the game's `DrawDistance`, else none.
- **The game's `Hidden` is separate.** What is too far is marked `OutOfDrawRange`
  and nothing else. Coming back into range never shows what the game has hidden, and
  taking `Hidden` off never shows what is too far.
- **One camera draws a frame**, the one with the highest priority, and the distance is
  measured from it as a shake or blend has placed it this frame. Other cameras do not
  count. For a camera that swings far out around a player, measure from the player
  (`DrawFrom::Entity`).
- **Spawned out of range.** A thing is looked at in the frame it is spawned: one made
  far away is never drawn first.

### What it covers

| Thing | |
|---|---|
| `Mesh3d` (pieces of a level and skinned meshes included) | Each by its own ball, with hysteresis and the marker |
| `Billboard` | By its place, with hysteresis and the marker |
| `Instances` | Each copy by its own ball, with the distance that holds for the entity. Copies have no marker and no memory: one is left out past the outer edge (66 m) and comes back at the same place |
| `BlobShadow`, 3D `Emitter` | By their place against the game's `DrawDistance` only, at the outer edge. An emitter's particles are still stepped; they are not drawn. A `DrawWithin` does not reach these two |
| `PointLight`, `Sun` | Not covered: a light out of range goes on lighting what is in range |
| 2D things (`Sprite`, `Quad`, `Text`, tile maps) | Not covered: they are not in the world |

### Beside the other ways of not drawing

| | What it is for |
|---|---|
| [`Hidden`](reference.md#hidden) | The game decides: this entity and what is under it are not drawn |
| Draw distance | The engine decides by distance: it exists, and is not drawn |
| The camera's far distance (`Camera3d::far`) | The end of the view straight ahead. A mesh wholly beyond it is skipped by the renderer anyway; one that crosses it is drawn with its depth held there. It is a plane in front of the camera, not a distance all round, and it sets how fine depth is. Keep it beyond the draw distance |
| [Occluders](occluders.md) | The engine decides by what is in front: a thing wholly behind a large solid thing is not drawn, and the picture is the same. [The three side by side](occluders.md#three-ways-of-not-drawing-side-by-side) |
| [Level of detail](lod.md) | Fewer triangles from far away, still drawn. Use both: coarser versions up to the draw distance, nothing past it |
| A streamed level's spawn radius | Whether a thing exists at all. Draw distance is for what exists and need not be seen. The pieces here are inside a loaded level |

### Try changing

Edits of `examples/draw-distance/src/lib.rs`, each run with
`./x pc draw-distance --release --test`. Unchanged, all 23 checks pass and the flight
draws 407 to 679 triangles a frame.

| Change | What you see | What the checks report |
|---|---|---|
| `RADIUS` 60 → 100 | More ground: 407 to 1,399 triangles a frame, 112 to 143 meshes in range instead of 64 to 73 | 20 passed, 3 failed: "in flight, every mesh out of its range is marked and every ...", "triangles drawn stay about the same all the way across the ground", "and comes back where its rule puts it" |
| `FLIGHT_GROUND` 2 → 0, the ground in one piece | Nothing of the ground can be left out: 8,476 to 8,693 triangles a frame | 22 passed, 1 failed: "the piece of ground under the camera is always drawn" |
| `SLACK` 0.1 → 0.0 | No margin: a mesh at the edge comes and goes with every step to and fro | 21 passed, 2 failed: "in flight, every mesh out of its range is marked and every ...", "hovering at the edge changes nothing: out stays out, one step nearer ..." |
| `.resting_skins()` taken out | The picture and the counts are the same; the skin of the reed that is out of range is bent all the same | 22 passed, 1 failed: "its skin rested meanwhile, and is back now that it is in range" |

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| The ground is drawn whole, however small the distance | It is one mesh and you stand in its ball | [Cut it into pieces](#large-meshes-cut-them-into-pieces) |
| Things pop in and out at the edge | Nothing hides the distance | [Fog](#hide-the-edge-with-fog) that is closed a little before it |
| A landmark disappears like everything else | It has no distance of its own | `DrawWithin::new(400.0)` on it, or `DrawDistance` in Blender |
| `With<OutOfDrawRange>` never finds the character | The marker is on its mesh, a child | A `DrawWithin` on the character's own entity |
| Enemies out of range still cost time | Only drawing stops | Read the marker and let them think less |

### Used in

Every example in which `DrawDistance`, `DrawWithin` or `OutOfDrawRange` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `DrawDistance` at `examples/city/src/lib.rs` line 165; `DrawWithin` at line 165; `OutOfDrawRange` at line 387 | 80 m for the game, own distances for props, copies and the lamps' glow |
| [`draw-distance`](#the-draw-distance-example) | `DrawDistance` at `examples/draw-distance/src/lib.rs` line 211; `DrawWithin` at line 211; `OutOfDrawRange` at line 487 | Every way to set a distance, and what goes on beyond it |
| [`occluders`](occluders.md#the-occluders-example) | `DrawDistance` at `examples/occluders/src/lib.rs` line 95; `DrawWithin` at line 304; `OutOfDrawRange` at line 748 | A silo with a distance of its own, beside occlusion |

### What it costs

A game without a `DrawDistance` and without a `DrawWithin` has none of this code.

With one, each frame every mesh entity is passed over once (and, on its turn, measured:
one square root and a walk up to its parents), and the renderer looks each mesh up in
the list of what is left out. What it saves is everything after that for a mesh out of
range: the test against the view and all of its corners.

**Measured on a console** (PAL, 50 Hz, a release build, 28 December 2026; each number
is the mean of 50 frames). The camera stands at the start of the example's flight and
looks along the ground of 512 m; only the ground being measured is in the level, and
"off" is a game that has never had a `DrawDistance`. A frame at 50 Hz has 20,000
microseconds, at 60 Hz 16,700.

The whole frame's work, in microseconds:

| Ground | Meshes in the level | Off | 40 m | 60 m | 80 m | 120 m |
|---|---|---|---|---|---|---|
| Whole | 230 | 17,516 | 11,631 | 11,884 | 12,174 | 12,970 |
| 64 m | 293 | **16,614** | **6,201** | **6,399** | **7,746** | **8,772** |
| 32 m | 485 | 17,845 | 7,624 | 7,911 | 8,441 | 9,571 |
| 16 m | 1,253 | 28,080 | 13,053 | 13,405 | 13,821 | 15,203 |

- **It is worth having.** With pieces of 32 m, 60 m takes 7.9 ms where the whole view
  takes 17.8.
- **A ground left whole takes 4 to 5 ms more** than one in pieces of 64 m: its 8,192
  triangles always go to the vector unit, and looking through it for the ones to cut at
  the edge of the view takes the main CPU 3.3 ms, with a distance or without. (It took
  13.6 ms until the engine kept
  [boxes round groups of triangles](optimise/vu1.md#clipping-and-the-guard-band).)
- **Pieces of 16 m are the slowest**, by 5 to 7 ms, although they draw the fewest
  triangles: there are 1,253 meshes to look at. 64 m and 32 m are within 1.6 ms of each
  other. This ground is a bare one: a piece of 32 m has 32 triangles, one of 64 m 128.

**The job itself**, for pieces of 32 m at 60 m: the engine's work before drawing
(`FrameStats::profile.late_micros`) and the whole frame.

| | Before drawing | Whole frame |
|---|---|---|
| Off | 1,025 | 17,845 |
| `every` 1 (485 things measured a frame) | 3,433 | 7,911 |
| `every(4)` (121 a frame) | 2,366 | 6,975 |
| `every(8)` (61 a frame) | 2,152 | 6,774 |

So it costs about 5 microseconds for each mesh in the level: 2.4 ms with 485 meshes,
6.7 ms with 1,253 (4,455 and 3,831 before drawing with `every` 4 and 8, from 7,714).
`every(4)` takes off nearly half and lets a thing leave or come back up to four frames
late: use it when a level has a few hundred meshes or more. The renderer's look-up does not show: listing what
to draw takes less time with a distance than without (1,011 against 1,173).

**Fog** that ends at 90 % of the distance, over pieces of 32 m: 0.39 ms more at 60 m
(643 triangles), 0.63 ms at 120 m (1,439), and 3.9 ms with no draw distance (8,853).

To repeat it: `./x ps2 draw-distance --release --features=measure --test` prints the
whole table (`examples/draw-distance/src/measure.rs`). A normal build has none of that.

## The `DrawDistance`, `DrawRadius` and `DrawCell` properties

### What it does

`DrawDistance` is an object's own draw distance; `DrawRadius` its size, for an object
without a mesh. `DrawCell` cuts a large mesh into pieces while the game is built, so that
a distance can leave out part of it.

### Where to put it in Blender

On the object: Object Properties → Custom Properties → New, type Float. `DrawCell` may
also stand in `assets/lod.toml`, for a file or a folder at once
([cutting](#large-meshes-cut-them-into-pieces)).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `DrawDistance` | a number: metres | not there: the game's `DrawDistance` holds | The object, and all under it, is drawn within this many metres. 0 or less: always |
| `DrawRadius` | a number: metres | 0 | Taken off the distance of an object without a mesh. Read only beside `DrawDistance` |
| `DrawCell` | a number: metres | 0: not cut | The size of a square of the grid the mesh is cut over |

### What it becomes in the game

The first two become a [`DrawWithin`](reference.md#drawwithin) on the object's entity,
once the game has said so:

From `examples/draw-distance/src/lib.rs`:

```rust
    // The custom property `DrawDistance` of an object in Blender becomes its
    // `DrawWithin` (with `DrawRadius` beside it).
    app.property::<DrawWithin>("DrawDistance")
```

`DrawCell` never reaches the game: the pieces do.

### Example

The example's level has four copies of its ground, cut differently, a tower seen from
afar, four pebbles seen only up close and a beacon that is always drawn:

From `examples/draw-distance/make-assets.py`:

```python
    for name, cell in (("Ground0", 0), ("Ground64", 64), ("Ground32", None), ("Ground16", 16)):
        meshes.append(glb.mesh(name, field, 0))
        node = {"name": name, "mesh": len(meshes) - 1}
        if cell is not None:
            node["extras"] = {"DrawCell": cell}
        nodes.append(node)
```

| Object | Properties |
|---|---|
| `Tower` | `DrawDistance` = 400, `DrawRadius` = 20 |
| `Pebble1` to `Pebble4` | `DrawDistance` = 15 |
| `Beacon` | `DrawDistance` = 0 |

`Ground32` says nothing, and gets the 32 m its file has in `assets/lod.toml`:

From `examples/draw-distance/assets/lod.toml`:

```toml
["LVL_Plain"]
DrawCell = 32
```

### The same from code

From `examples/draw-distance/src/lib.rs`:

```rust
    commands.spawn((Part::Far, crate_at(8.0, 40.0, blue), DrawWithin::new(150.0)));
    commands.spawn((Part::Near, crate_at(8.0, -8.0, blue), DrawWithin::new(10.0)));
    commands.spawn((Part::Always, crate_at(250.0, 8.0, blue), DrawWithin::ALWAYS));
```

`.with_radius(20.0)` is `DrawRadius`. Cutting has no call: it is the converter's.

### What the converter and the loader do

`DrawCell` is read by `tools/gltf2scene.py`, which cuts the mesh and prints a line for
each it cut. The other two travel in the scene file with the object's other properties,
and `DrawWithin::from_property` in `crates/bevy_ps2/src/draw_distance.rs` reads them when
the object is spawned:

From `crates/bevy_ps2/src/draw_distance.rs`:

```rust
        let distance = value.number()?;
        let within = if distance > 0.0 {
            DrawWithin::new(distance)
        } else {
            DrawWithin::ALWAYS
        };
        Some(within.with_radius(all.number("DrawRadius").unwrap_or(0.0)))
```

### Try changing

Edits of `examples/draw-distance/make-assets.py` (run it again after each) and of
`assets/lod.toml`:

| Change | What you see | What the checks report |
|---|---|---|
| `make-assets.py`: the tower's `"DrawDistance": 400` → `50` | The tower goes with the ground round it; a frame has 12 triangles less | 21 passed, 2 failed: "the Blender property sets the distance: tower 400 m with its radius, ...", "a farther, a nearer and an unlimited distance of an entity's own all hold" |
| `make-assets.py`: `"DrawRadius": 20` taken off the tower | Its distance is measured without the 20 metres | 22 passed, 1 failed: "the Blender property sets the distance: tower 400 m with its radius, ..." |
| `assets/lod.toml`: `DrawCell = 32` → `128` | That ground comes in pieces of 128 m: 1,299 to 2,432 triangles a frame in place of 407 to 679 | 21 passed, 2 failed: "the converter cut the ground into 64, 256 and 1,024 pieces, and left one whole", "the smaller the pieces, the fewer triangles are drawn" |

### Common mistakes

- **Text instead of a number**: no component; the object follows the game's distance.
- **`DrawRadius` alone**: it is read only beside `DrawDistance`.
- **`DrawCell` on an animated object, one bent by bones or one with levels of detail**: it
  stays whole, and the build prints a note.
- **The property does nothing**: the game did not register `DrawWithin`.

### Used in

Every example in which `"DrawDistance"`, `"DrawRadius"` or `"DrawCell"` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `"DrawDistance"` in `examples/city/assets/levels/LVL_City_1x0.glb`; `"DrawCell"` in `examples/city/assets/levels/LVL_City_0x0.glb` | On the props, on some copies, and the ground's pieces |
| [`draw-distance`](#the-draw-distance-example) | `"DrawDistance"` at `examples/draw-distance/make-assets.py` line 142; `"DrawRadius"` at line 142; `"DrawCell"` at line 139 | A tower at 400 m, and the ground's pieces |
| [`occluders`](occluders.md#the-occluders-example) | `"DrawDistance"` at `examples/occluders/make-assets.py` line 213 | The silo: 60 m |

### Limits and messages

- The build prints one line for each mesh it cut
  ([above](#large-meshes-cut-them-into-pieces)).
- Console status: run on a real PlayStation 2 ([What it costs](#what-it-costs)).

## The `draw-distance` example

### What it shows

A camera flies 400 m across a ground of 512 m, and only what is within 60 m of it is
drawn. Around it stand 217 crates; others slide from side to side whether drawn or not, a
reed sways, and a few things have a distance of their own. The words on the screen count
the meshes and triangles drawn.

![The field with a distance of 60 m: 68 of 486 things are in range](images/examples/draw-distance.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc draw-distance --run` |
| In a browser | `./x web draw-distance --run` |
| On a console | `./x ps2 draw-distance --release --run` |
| Its checks | `./x pc draw-distance --test`, `./x web draw-distance --test`, `./x ps2 draw-distance --release --test` |

### Controls

None: the flight is a function of the frame. In the window and on the page it goes round
and round.

### Its assets

Two files written by `make-assets.py`: the level `LVL_Plain.glb` (four grounds in one
place, the tower, the pebbles and the beacon) and `CH_Reed.glb`, two boxes on two bones
with the animation "Sway". `assets/lod.toml` tells the converter to cut the level's
meshes into pieces of 32 m. The crates, posts, bushes and smoke are made in code.

### A tour of the source

**The program** registers `DrawWithin` and has a few small systems (`slide` and `sway` move a
crate row and the reed):

From `examples/draw-distance/src/lib.rs`:

```rust
            app.property::<DrawWithin>("DrawDistance")
        .add_systems(Update, (script, fly, hud))
        .add_systems(First, (note, checks).chain());
```

**`setup`** spawns the level and one of everything the draw distance knows: crates with a
[`Mesh3d`](reference.md#mesh3d), three with a shadow, three with a `DrawWithin`, two that
the game itself hides, a hundred posts from one `Instances`, a row of billboards and an
emitter. The reed is spawned under a root of the game's own, which carries the distance so
that the game can read the marker there:

From `examples/draw-distance/src/lib.rs`:

```rust
    let root = commands
        .spawn((
            Reed,
            Transform::from_xyz(170.0, 0.0, 6.0).with_scale(Vec3::splat(2.0)),
                    ))
        .id();
    // ...
    commands.entity(root).insert(DrawWithin::new(RADIUS));
    scenes.spawn_under(reed, root, &mut commands);
```

**`script`** decides which ground shows and what the distance is. Each frame it works out
the `DrawDistance` it wants, and touches the resource only when that differs:

From `examples/draw-distance/src/lib.rs`:

```rust
        DrawDistance::new(metres)
            .hysteresis(SLACK)
            .every(every)
            .resting_skins()
```

From `examples/draw-distance/src/lib.rs`:

```rust
        (Some(wanted), None) => commands.insert_resource(wanted),
        (None, Some(_)) => commands.remove_resource::<DrawDistance>(),
```

The run: eight measurements (each ground without and with the distance), the flight over
the ground in 32 m pieces, two hovers at the edge of one crate's range, then the distance
shrinks from 60 to 20 m.

**`slide`** moves three crates and **`sway`** starts the reed's animation. Neither asks
whether anything is drawn: that is the point.

From `examples/draw-distance/src/lib.rs`:

```rust
fn slide(stats: Res<FrameStats>, mut movers: Query<(&Mover, &mut Transform)>) {
    for (mover, mut place) in &mut movers {
        place.translation = Vec3::new(mover.0, 1.0, mover_z(stats.frame));
    }
}
```

**`note`** looks at every mesh of the frame before and compares the engine's markers with
the distance it works out itself. A game does not need it.

### What it checks

23 checks in its source (`./x pc draw-distance --test` runs them and prints each with `ok`
or `FAIL`):

- the converter cut the ground into 64, 256 and 1,024 pieces, and left one whole
- small objects of the level stayed whole
- the Blender property sets the distance: tower 400 m with its radius, pebbles 15 m,
  beacon always
- the whole ground is one piece: drawn whole with the distance on, the camera standing on it
- in pieces, the draw distance leaves most of the ground's triangles out
- the smaller the pieces, the fewer triangles are drawn
- without a draw distance the pieces cost no more triangles than the whole
- in flight, every mesh out of its range is marked and every mesh in range is not
- nothing out of range is drawn: the frame's triangles fit in what is in range
- the piece of ground under the camera is always drawn
- triangles drawn stay about the same all the way across the ground
- each post of the Instances is kept or left out by itself
- billboards out of range are marked and left out
- shadows and particles out of range are left out
- a mover goes on moving while it is not drawn
- and comes back where its rule puts it
- the reed's animation and bones go on while it is not drawn
- its skin rested meanwhile, and is back now that it is in range
- hovering at the edge changes nothing: out stays out, one step nearer comes in, in stays in
- a farther, a nearer and an unlimited distance of an entity's own all hold
- what the game hid stayed hidden when it came into range
- taking the game's Hidden off shows the crate in range, and not the one out of range
- triangles fall as the distance shrinks

In groups: the first three are the converter's cutting and the Blender properties; the next
four [the table of piece sizes](#large-meshes-cut-them-into-pieces); the four after them
the flight, in which every marker is right in every frame; then each other thing that is
left out (copies, billboards, shadows, smoke); then that a thing goes on living while it
is not drawn, that nothing flickers at the edge, and that the game's own `Hidden` stays
the game's.

### Ideas to change

The tables under [Try changing](#try-changing) and [the properties'](#try-changing-1) have
the rest.

| Change | What happens |
|---|---|
| The near crate: `DrawWithin::new(10.0)` → `60.0` | It shows from six times as far; no count in the flight changes. All checks pass |
| The far crate without its `DrawWithin::new(150.0)` | It follows the 60 m of everything else, and a frame has 12 triangles less. All checks pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 315 |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 397; `.animation` at line 400 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 400 |
| [Bones and skins](animation/bones.md#bones-and-skins) | `Skin` at `src/lib.rs` line 574 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/lod.toml` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 203 |
| [Your own properties](blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 211 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 222 |
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Plain.glb` |
| [`CH_<Name>` collections](blender/names.md#ch_name-collections) | the file `assets/characters/CH_Reed.glb` |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 377 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 199 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 200 |
| [Draw distance: only what is near is drawn](#draw-distance-only-what-is-near-is-drawn) | `DrawDistance` at `src/lib.rs` line 211; `DrawWithin` at line 211; `OutOfDrawRange` at line 487 |
| [The `DrawDistance`, `DrawRadius` and `DrawCell` properties](#the-drawdistance-drawradius-and-drawcell-properties) | `"DrawDistance"` at `make-assets.py` line 142; `"DrawRadius"` at line 142; `"DrawCell"` at line 139 |
| [Fog by distance](effects/fog.md) | `Fog` at `src/measure.rs` line 137 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 581 |
| [Blob shadows](lighting/shadows-and-sky.md#blob-shadows) | `BlobShadow` at `src/lib.rs` line 257 |
| [Automatic levels of detail](lod/automatic.md) | the file `assets/lod.toml` |
| [The `LodTopTriangles` property](lod/automatic.md#the-lodtoptriangles-property) | `"LodTopTriangles"` at `assets/lod.toml` line 7 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 245; `Camera3d` at line 229 |
| [Billboards](models/billboards-and-copies.md#billboards) | `Billboard` at `src/lib.rs` line 288 |
| [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh) | `Instances` at `src/lib.rs` line 278 |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` at `src/lib.rs` line 273 |
| [Emitters](particles.md#emitters) | `Emitter` at `src/lib.rs` line 294 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 780 |

- **Engine types:** [`AnimationPlayer`](reference.md#animationplayer),
  [`Billboard`](reference.md#billboard), [`BlobShadow`](reference.md#blobshadow),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Clock`](reference.md#clock), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`DisplaySettings`](reference.md#displaysettings),
  [`DrawDistance`](reference.md#drawdistance),
  [`DrawDistanceStats`](reference.md#drawdistancestats),
  [`DrawWithin`](reference.md#drawwithin), [`Emitter`](reference.md#emitter),
  [`FrameStats`](reference.md#framestats), [`Hidden`](reference.md#hidden),
  [`Instances`](reference.md#instances), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`OutOfDrawRange`](reference.md#outofdrawrange),
  [`PropertyApp`](reference.md#propertyapp), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Scenes`](reference.md#scenes), [`Skin`](reference.md#skin),
  [`Text`](reference.md#text). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Its 23 checks passed on a real PlayStation 2 on 27 December 2026 (2,299 KiB of RAM with
its level); the times by distance and piece size are under
[What it costs](#what-it-costs). What is still to be looked at there is in
[console-todo/draw-distance.md](../console-todo/draw-distance.md).

### Files

- `examples/draw-distance/src/lib.rs`: the program
- `examples/draw-distance/make-assets.py`: the script that makes its assets (run it again
  to change them)
- `examples/draw-distance/assets/`: what the game reads by name; `lod.toml`,
  `properties.json`; `characters/`: `CH_Reed.glb`; `levels/`: `LVL_Plain.glb`

### See also

- [`city`](city.md#the-city-example): a draw distance beside a load radius, a spawn
  radius, levels of detail and fog.
- [`occluders`](occluders.md#the-occluders-example): leaving out what is hidden.
- [`streaming`](tiles/examples.md#the-streaming-example): whether a thing exists at all.
- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [The three distances](distances.md): load, spawn and draw, with values to start from.
- [Levels of detail](lod.md) and [Occluders](occluders.md).
- [Fog](effects/fog.md#fog-by-distance).
- Reference: [`DrawDistance`](reference.md#drawdistance),
  [`DrawWithin`](reference.md#drawwithin), [`OutOfDrawRange`](reference.md#outofdrawrange),
  [`DrawDistanceStats`](reference.md#drawdistancestats).
