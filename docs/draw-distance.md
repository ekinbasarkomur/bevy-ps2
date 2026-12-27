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

## Contents

1. [Switch it on](#1-switch-it-on)
2. [One thing nearer or farther](#2-one-thing-nearer-or-farther)
3. [From Blender](#3-from-blender)
4. [Large meshes: cut them into pieces](#4-large-meshes-cut-them-into-pieces)
5. [Hide the edge with fog](#5-hide-the-edge-with-fog)
6. [What the game can read](#6-what-the-game-can-read)
7. [Figures with bones](#7-figures-with-bones)
8. [The rules](#the-rules)
9. [What it covers](#what-it-covers)
10. [Beside the other ways of not drawing](#beside-the-other-ways-of-not-drawing)
11. [What it costs](#what-it-costs)

## 1. Switch it on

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

## 2. One thing nearer or farther

`DrawWithin` on an entity is that entity's own distance, instead of the game's:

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

## 3. From Blender

Give an object the custom property `DrawDistance`, a number of metres; 0 means always.
`DrawRadius` beside it is the object's size, for an object without a mesh. The game
says once that the property is this component:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .property::<DrawWithin>("DrawDistance")
```

([Your own properties as components](BLENDER.md#your-own-properties-as-components).)

## 4. Large meshes: cut them into pieces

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

## 5. Hide the edge with fog

Things appear and disappear at the distance, and a ground in pieces ends in a ragged
line. [Fog](effects.md#fog) that has closed a little before the draw distance hides
both: what leaves is already the colour of the fog.

```rust
commands.insert_resource(DrawDistance::new(60.0));
commands.insert_resource(Fog::new(SKY, 30.0, 52.0));   // closed before 54 m
```

Put the fog's end inside the distance at which things come back (the distance less
the hysteresis: 54 m here), and give the sky the fog's colour at the horizon
([Make the horizon join](effects.md#2-make-the-horizon-join)). Fog is measured
straight ahead of the camera and the draw distance all round it, so leave a few metres
between the two.

## 6. What the game can read

What is not drawn for being too far carries the marker `OutOfDrawRange`. The engine
puts it on and takes it off; the game reads it:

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

## 7. Figures with bones

A skinned mesh out of range is not drawn, like any other. Its animation goes on: the
bones move, the `AnimationPlayer` keeps its time and sends its events, and what is
attached to a bone follows.

Bending the mesh to its bones is the costly part of a figure, and by default it still
happens. To skip it too:

```rust
commands.insert_resource(DrawDistance::new(60.0).resting_skins());
```

While a figure rests, its mesh entity has no `Skin` (the engine keeps it aside and
puts it back), so `Skin::bounds` cannot be asked. It is drawn again one frame after it
comes back into range, once it has been bent.

## The rules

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

## What it covers

| Thing | |
|---|---|
| `Mesh3d` (pieces of a level and skinned meshes included) | Each by its own ball, with hysteresis and the marker |
| `Billboard` | By its place, with hysteresis and the marker |
| `Instances` | Each copy by its own ball, with the distance that holds for the entity. Copies have no marker and no memory: one is left out past the outer edge (66 m) and comes back at the same place |
| `BlobShadow`, 3D `Emitter` | By their place against the game's `DrawDistance` only, at the outer edge. An emitter's particles are still stepped; they are not drawn. A `DrawWithin` does not reach these two |
| `PointLight`, `Sun` | Not covered: a light out of range goes on lighting what is in range |
| 2D things (`Sprite`, `Quad`, `Text`, tile maps) | Not covered: they are not in the world |

## Beside the other ways of not drawing

| | What it is for |
|---|---|
| [`Hidden`](reference.md#hidden) | The game decides: this entity and what is under it are not drawn |
| Draw distance | The engine decides by distance: it exists, and is not drawn |
| The camera's far distance (`Camera3d::far`) | The end of the view straight ahead. A mesh wholly beyond it is skipped by the renderer anyway; one that crosses it is drawn with its depth held there. It is a plane in front of the camera, not a distance all round, and it sets how fine depth is. Keep it beyond the draw distance |
| [Occluders](occluders.md) | The engine decides by what is in front: a thing wholly behind a large solid thing is not drawn, and the picture is the same. [The three side by side](occluders.md#three-ways-of-not-drawing-side-by-side) |
| [Level of detail](models.md#2-level-of-detail) | Fewer triangles from far away, still drawn. Use both: coarser versions up to the draw distance, nothing past it |
| A streamed level's spawn radius | Whether a thing exists at all. Draw distance is for what exists and need not be seen. The pieces here are inside a loaded level |

## What it costs

A game without a `DrawDistance` and without a `DrawWithin` has none of this code.

With one, each frame every mesh entity is passed over once (and, on its turn, measured:
one square root and a walk up to its parents), and the renderer looks each mesh up in
the list of what is left out. What it saves is everything after that for a mesh out of
range: the test against the view and all of its corners.

**Measured on a console** (PAL, 50 Hz, a release build, 27 December 2026; each number
is the mean of 50 frames). The camera stands at the start of the example's flight and
looks along the ground of 512 m; only the ground being measured is in the level, and
"off" is a game that has never had a `DrawDistance`. A frame at 50 Hz has 20,000
microseconds, at 60 Hz 16,700.

The whole frame's work, in microseconds:

| Ground | Meshes in the level | Off | 40 m | 60 m | 80 m | 120 m |
|---|---|---|---|---|---|---|
| Whole | 230 | 27,660 | 22,237 | 22,339 | 22,684 | 23,356 |
| 64 m | 293 | 18,787 | **7,306** | **7,551** | 9,616 | 10,809 |
| 32 m | 485 | 18,332 | 8,340 | 8,615 | **9,183** | **10,349** |
| 16 m | 1,253 | 27,613 | 13,237 | 13,588 | 14,009 | 15,369 |

- **It is worth having.** With pieces of 32 m, 60 m takes 8.6 ms where the whole view
  takes 18.3.
- **A ground left whole gains little**: 13.6 ms of its frame is one mesh of 8,192
  triangles cut at the edge of the view on the main CPU, with a distance or without.
- **Pieces of 16 m are the slowest**, by 4 to 5 ms, although they draw the fewest
  triangles: there are 1,253 meshes to look at. 64 m and 32 m are within 1.1 ms of each
  other. This ground is a bare one: a piece of 32 m has 32 triangles, one of 64 m 128.

**The job itself**, for pieces of 32 m at 60 m: the engine's work before drawing
(`FrameStats::profile.late_micros`) and the whole frame.

| | Before drawing | Whole frame |
|---|---|---|
| Off | 1,006 | 18,332 |
| `every` 1 (485 things measured a frame) | 3,405 | 8,615 |
| `every(4)` (121 a frame) | 2,339 | 7,739 |
| `every(8)` (61 a frame) | 2,128 | 7,530 |

So it costs about 5 microseconds for each mesh in the level: 2.4 ms with 485 meshes,
6.6 ms with 1,253 (4,409 and 3,793 before drawing with `every` 4 and 8, from 7,637).
`every(4)` takes off nearly half and lets a thing leave or come back up to four frames
late: use it when a level has a few hundred meshes or more. The renderer's look-up does not show: listing what
to draw takes less time with a distance than without (999 against 1,155).

**Fog** that ends at 90 % of the distance, over pieces of 32 m: 0.48 ms more at 60 m
(643 triangles), 0.53 ms at 120 m (1,439), and 3.5 ms with no draw distance (8,853).

To repeat it: `./x ps2 draw-distance --release --features=measure --test` prints the
whole table (`examples/draw-distance/src/measure.rs`). A normal build has none of that.
