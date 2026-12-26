# Automatic levels of detail

Modern models are made for machines with a thousand times the PS2's power: a statue of
20,000 triangles with a 2048x2048 texture is ordinary. The PS2 draws a whole scene in
about the triangles of that one statue, and it has under 1 MB of video memory for all
its textures in 3D. You do not need to make the console's versions by hand. Give the
converter the high-detail model, and it makes them while the game is built:

- **the top version**: the model cut down to its triangle budget (2,000 by default), its
  texture made no larger than 256x256, before anything is packed;
- **coarser versions**, as many as you ask for: each with its own share of triangles,
  texture size, number of colours, and distance from which it is shown.

Nothing about this is fixed in the engine: how many versions, how many triangles, how
large a texture and how far away are all settings, for the whole game, for one kind of
model or for one object. The result is exactly what you would have made by hand in
Blender (objects `Statue_LOD1`, `Statue_LOD2`, ... with a `LodDistance`), so the game
uses it as any other [level of detail](#level-of-detail-by-distance).

The example is [`examples/auto-lod`](../examples/auto-lod/src/lib.rs): a statue of
20,160 triangles made by a script, turned into a top version of 2,000 and three more
of 500, 160 and 40, drawn switching as it slides away.

## Contents

1. [In three steps](#in-three-steps)
2. [The settings](#the-settings)
3. [Where settings go](#where-settings-go)
4. [Choosing numbers for the PS2](#choosing-numbers-for-the-ps2)
5. [What it costs](#what-it-costs)
6. [Versions made by hand](#versions-made-by-hand)
7. [What the build prints](#what-the-build-prints)
8. [What the converter writes](#what-the-converter-writes)
9. [How it works](#how-it-works)
10. [Limits](#limits)

## In three steps

1. Export the high-detail model from Blender as usual ([From Blender to the
   PS2](BLENDER.md#setting-up-the-exporters-step-by-step)) into the game's assets, for
   example `assets/props/PROP_Statue.glb`. Nothing in Blender needs to change.
2. Say how many coarser versions you want: a file `assets/lod.toml` with

   ```toml
   [default]
   LodLevels = 3
   ```

   (Without it, a model over budget still gets its top version cut down; it gets no
   coarser versions.)
3. In the game, one line gives each object its versions:

   ```rust
   app.add_systems(Update, bevy_ps2::lods_from_names);
   ```

Build (`./x pc <game> --run`, or any other build), and the build prints what it made
(here for the example's statue with only `LodLevels = 3`):

```text
gltf2scene:   level of detail 'Statue': source 20,160 triangles, 512x512
gltf2scene:     top      2,000 triangles (target 2,000)  texture 256x256       46,892 bytes  up close
gltf2scene:     _LOD1      500 triangles (target 500)  texture 128x128       13,892 bytes  from 15 m
gltf2scene:     _LOD2      125 triangles (target 125)  texture 64x64          4,794 bytes  from 30 m
gltf2scene:     _LOD3       31 triangles (target 31)  texture 32x32          1,222 bytes  from 60 m
```

## The settings

Each setting has the same name wherever it is written: in `assets/lod.toml` and as a
custom property of an object in Blender.

| Setting | What it is | Default |
|---|---|---|
| `LodTopTriangles` | The top version's triangle budget, per object. A number above 1 is a count; up to 1.0 it is a share of the source (`0.5`: half). `0`: no limit | 2,000; 1,000 for `characters/`; 4,000 for `levels/` |
| `LodTopTexture` | The top version's texture: its longer side at most this (a power of two). `0`: the converter's largest (256) | 0 |
| `LodLevels` | How many coarser versions after the top one: 0, 1, 3, 5, ... | 0 (none) |
| `LodTriangles` | Each coarser version's triangles: a share of the top version (up to 1.0) or a count | `[0.25]`, then a quarter of the one before |
| `LodTextures` | Each coarser version's texture side. `0`: the top version's texture itself | half the one before: 128, 64, 32, ... |
| `LodColours` | Each coarser version's texture colours, at most 255 | `[255]`, then the same |
| `LodDistances` | From how far away, in metres, each coarser version is shown | `[15]`, then twice the one before: 30, 60, ... |
| `NoAutoLod` | On: nothing automatic for this object, neither the top version nor the others | off |

A list may be shorter than `LodLevels`: it goes on by the rule in the table (a quarter
of the triangles, half the texture, twice the distance, the same colours). So
`LodLevels = 5` with nothing else gives versions of 25%, 6%, 1.6%, 0.4% and 0.1% of the
top version's triangles, textures of 128 down to 8, from 15, 30, 60, 120 and 240 metres.
A version is never cut below 4 triangles nor a texture below 8 pixels a side. A file
from somewhere other than `levels/`, `props/` or `characters/` takes its kind from its
name's prefix (`LVL_`, `PROP_`, `CH_`); a `COL_` collision file never gets any of this.

## Where settings go

Three places, each over the one before:

1. **The engine's defaults**: the table above.
2. **The game's file**, `assets/lod.toml`, read by the converter and not copied into
   the game. Tables in it, each over the one before:

   ```toml
   # Every model of the game.
   [default]
   LodLevels = 3
   LodTriangles = [0.25, 0.08, 0.02]
   LodTextures = [128, 64, 32]
   LodColours = [255, 128, 32]
   LodDistances = [8, 16, 30]

   # Every file in assets/characters/ (also [props], [levels], or any folder's name).
   [characters]
   LodTopTriangles = 800
   LodLevels = 1

   # One file, by its name without .glb.
   ["PROP_Tree"]
   LodDistances = [25]
   ```

3. **The object's custom properties** in Blender (Object Properties → Custom
   Properties; the exporter's Include → Custom Properties must be on, as for every
   property). A list is a property of type **Float Array**: `LodDistances` =
   `[10.0, 20.0]`. A number is a Float or an Int; `NoAutoLod` is a Boolean.

A setting with a name the converter does not know, or a value that is not a number,
is left out with a note in the build's output. These properties are for the
converter: they are not carried into the game's scene file.

## Choosing numbers for the PS2

What the numbers mean on the console ([Performance](performance.md),
[Budgets](BLENDER.md#budgets-what-a-ps2-can-take)):

- **Triangles cost time, not pixels.** The vector unit spends 70 cycles on a triangle
  whether it covers a thousand pixels or one. A whole racing game of 1,060 triangles
  takes 6.4 ms of a 20 ms frame. So a top version of 2,000 triangles is a hero object;
  most props want 300 to 1,000; a boned character a few hundred (it is bent on the main
  CPU every frame, which is why `characters/` start at 1,000 and you may want 500).
- **A quarter at twice the distance.** An object twice as far covers a quarter of the
  pixels, so a quarter of the triangles look the same. Hence the defaults: `0.25` a
  step, the distance doubled.
- **How many versions.** Each version is memory (see below) and one more switch to see.
  Three coarser versions take a 2,000-triangle object down to about 30 triangles, which
  is enough for nearly anything; a large level object seen from far across a map may
  want five. Two is enough for a small prop.
- **Distances.** Start the first switch where the object covers about a fifth of the
  screen's height. With the default 60° camera, an object of height `h` metres covers a
  fifth of the screen at about `4.3 × h` metres: 8 m for a 2 m statue. Put the last
  switch where the fog starts, if there is fog, so it is hidden.
- **Textures.** 256x256 is the largest texture the converter makes by default. A
  coarser version far away is a few dozen pixels on screen, so 128, 64 and 32 lose
  nothing visible. Video memory (a texture of 256 colours is stored with one byte a
  pixel, plus 1 KB for its palette):

  | Side | Video memory |
  |---|---|
  | 256x256 | 65 KB |
  | 128x128 | 17 KB |
  | 64x64 | 5 KB |
  | 32x32 | 2 KB |

  All textures together get about 880 KB in a 3D game on a PAL console.
- **Colours.** `LodColours` makes a far texture flatter on purpose (fewer, plainer
  colours) and its file smaller. It does not save video memory yet: every palette
  texture is stored at 8 bits a pixel, whatever its colours (a 16-colour, 4-bit format
  is not built).

## What it costs

- **Memory for the meshes.** About 23 bytes a triangle in the scene file and in memory
  (the statue: 46,892 bytes for 2,000 triangles). With the default quarter steps, all
  the coarser versions together are a third of the top version's size again.
- **Video memory for the smaller textures.** The coarser versions' textures add about
  a third to the top one's (89 KB instead of 65 KB for the statue's four). Today they
  are loaded with the scene and not used: the engine draws a coarser mesh with the top
  version's texture (see [Limits](#limits)). Until it swaps textures too, set
  `LodTextures = [0]` to share the top version's texture and pay nothing for them.
- **Build time.** Pure Python: a 20,000-triangle model takes about 1.5 seconds, a
  200,000-triangle one about 20 seconds (measured on a recent laptop). The result is
  remembered (`target/assets/.lod-cache/`, keyed by the mesh and its targets), so the
  next build takes a fraction of a second for it.
- **Nothing for a game that does not use it.** A model under its budget, with no
  `LodLevels`, comes out byte for byte as before.

## Versions made by hand

Made by hand always wins:

- An object with any version made by hand (`Rock_LOD1` beside `Rock`) is not cut down
  itself: you made it as you want it. The build warns if it is over its budget.
- Its versions made by hand are kept as they are, with their own `LodDistance`.
- Only the levels it lacks are made: `Rock` with `Rock_LOD1` by hand and
  `LodLevels = 3` gets `Rock_LOD2` and `Rock_LOD3` made from `Rock`, with the shares of
  `LodTriangles` counted from `Rock`'s triangles and the distances from the list's
  second and third entries.

`examples/auto-lod` does this with its `Column`: 3,840 triangles, a plain 128-triangle
`Column_LOD1` by hand, and `Column_LOD2` (38 triangles) made by the converter from the
column's own properties. The build report warns if a version is not fewer triangles
than the one before it, or is not shown from farther away.

## What the build prints

For every object it worked on, after the file's line (see above): the source's
triangles and texture sizes, then each version's triangles and target, texture size,
bytes in the scene file, and distance. `./x <platform> <game> --report` lists every
object with versions (made by hand or not) under "levels of detail".

| Message | Meaning, and what to do |
|---|---|
| `warning: Statue_LOD3: 52 triangles, over its target of 40` | The simplifier stopped more than a tenth over the target: it would have had to tear a seam or an open edge, or turn a triangle over. Usually harmless; a lower target or fewer seams (texture islands, sharp edges) helps |
| `warning: Column: 3,840 triangles, over the budget of 2,000; not simplified, as it has versions made by hand` | Made by hand wins: cut it down in Blender, or delete its `_LOD` objects to let the converter do all of it |
| `note: object 'X': _LOD2 and after not made: it cannot go below N triangles ...` | A version would have been no smaller than the one before, so it and the ones after it are left out. Usually a flat-shaded model (every face's corners split from its neighbours') or one made of many small separate pieces: smooth its shading in Blender, or make its far versions by hand |
| `note: object 'X': the engine's Lod uses up to _LOD3 today; ...` | `LodLevels` over 3: see [Limits](#limits) |
| `note: lod.toml [default]: 'X' is not a level-of-detail setting, left out` | A misspelt setting |
| `warning: ... Rock_LOD2 has 80 triangles, no fewer than Rock_LOD1 ...` (report) | A version that saves nothing over the one before |

## What the converter writes

Exactly what versions made by hand produce; the scene file format is unchanged
(`crates/bevy_ps2/src/scene.rs`, version 3). For an object `Statue` and `LodLevels = 3`:

- The object `Statue` keeps its name, place and everything else; its mesh is the top
  version.
- Each coarser version `k` (1, 2, 3, ...) is one more object, named `Statue_LOD<k>`,
  written right after `Statue` among the children of the same parent (or among the
  top-level objects), with the same position, rotation and scale (and armature, if
  `Statue` is bent by one), its own mesh, and one custom property: `LodDistance` (a
  number, metres). No other properties, no children, no animation.
- Its mesh has one part per part (material) of `Statue`'s: the corners kept are
  corners of the top version (positions, normals, texture coordinates, colours and
  bone weights unchanged), renumbered in their original order.
- A part whose version has a smaller texture uses a new material: a copy of the top
  version's material (colour, flags, cut-out) with a new texture, written after the
  file's own materials and textures as `<file>.<n>.qoi`. A version that keeps the top
  version's texture (`LodTextures` 0, or a texture already as small) uses the top
  version's material itself.
- The object `Statue_LOD<k>` exists whether or not the game asks for levels of detail;
  without `lods_from_names` (or `Scenes::apply_lods`) every version is drawn, one on top
  of another, as with versions made by hand.

## How it works

`tools/lod.py` holds the simplifier and the settings; `tools/gltf2scene.py` calls it
while converting, before it writes the meshes.

The simplifier is the quadric error metric of Garland and Heckbert ("Surface
simplification using quadric error metrics", 1997). Every point of the surface keeps a
sum of the planes of the triangles around it; the cost of moving a point to a neighbour
is how far that is from those planes. The cheapest move is made, again and again, until
the target is reached. A point is only ever moved onto one of its neighbours (a
"half-edge collapse", as the meshoptimizer library does) rather than to a new place in
between, so nothing new is invented: every corner kept has the texture coordinates,
colours and bone weights it had, and no corner ever needs more bones than the skin
format's two. Bone weights are not blended: a move between points pulled by different
bones costs more, so arms do not melt into bodies.

What is kept in place:

- **Seams.** Where texture coordinates or normals are split (a texture's island edge, a
  sharp edge), a point moves only along the seam, and only if every one of its corners
  finds the matching corner at the other end; otherwise the texture would smear.
- **Open edges and material borders.** A point on an open edge (a sheet's rim, the edge
  where one material meets another, which is an open edge of each part) moves only
  along that edge, and the edge's line counts in the cost, so outlines keep their shape.
- **Silhouettes and folds.** A move that would turn a triangle over, or tilt it by more
  than about 75°, is refused.

When a target cannot be reached under these rules (a coarse mesh of long slivers that
cannot go further), they are relaxed in two steps: first triangles may tilt further
(but never turn over), then open edges and seams may move off their line, still never
losing a corner's texture coordinates. So a far version reaches its small target even
from an awkward mesh.

Textures are made smaller with Lanczos filtering, each from the full source picture
(never from an already smaller one), then reduced to their colours. The output is
deterministic: the same model and settings give the same bytes on every machine, and
the build's self-test checks it (`python3 tools/lod.py --self-test`).

## Limits

- **The engine's `Lod` takes up to four meshes today** (the top version and
  `_LOD1`..`_LOD3`). Versions after `_LOD3` are written and the build says so, but until
  the engine takes more they are drawn as objects of their own, on top of the others.
  Keep `LodLevels` at 3 or fewer for now.
- **Only the mesh is swapped.** The engine draws a coarser version with the top
  version's material and texture, so the smaller textures are written but not shown
  yet (and cost video memory: `LodTextures = [0]` avoids that).
- **One material per object**, for the engine's `Lod` from names: an object of several
  materials gets its versions written (each part simplified on its own), but
  `lods_from_names` leaves such an object as it is.
- **Boned meshes** get their top version cut down with their weights kept. Their
  coarser versions are written too, but the engine's `Lod` is not for boned meshes yet.
- **Not run on a console.** The converter runs on the development machine, so nothing
  about it needs a console; the example's drawing has not been run on one.

## Levels of detail made by hand: the Blender side

A coarser version of an object is another object in the same collection with the same
name and `_LOD1`, `_LOD2` or `_LOD3` after it:

| Object | Custom property | Shown |
|---|---|---|
| `Rock` | | up close |
| `Rock_LOD1` | `LodDistance` = 12.0 | from 12 m |
| `Rock_LOD2` | `LodDistance` = 24.0 | from 24 m |

![The Custom Properties panel of an object named Rock_LOD1, with LodDistance 12.000](images/blender/properties-lod.png)

*The first coarser version of `Rock`, with the distance it is shown from.*

Without a `LodDistance` the distances are 20, 40 and 60 metres. The file format is
unchanged: the `_LOD` objects are ordinary objects, and a game that does not ask for
this draws all of them. A game asks with one line,
`app.add_systems(Update, bevy_ps2::lods_from_names)`; see
[More for models](#level-of-detail-by-distance).

- Put the coarser objects at the same place as the fine one, with the same parent.
- One material per object, and the same one on all of them: the coarser meshes are
  drawn with the fine object's material and texture.
- A Decimate modifier on a copy is a quick way to make one (the exporter applies
  modifiers). Halving the triangles each step is too little to matter: a quarter is a
  good step.
- Not for boned meshes.

You need not make them at all: the converter makes them from a high-detail model, and
cuts that model down to the console's budget first, by settings you choose for the
game, a kind of model or one object (custom properties `LodLevels`, `LodTriangles`,
`LodTextures`, `LodDistances`, `NoAutoLod` and others). Versions made by hand always
win over automatic ones. See [Automatic levels of detail](lod.md).

## Level of detail by distance

A thing far away covers few pixels. A `Lod` beside a `Mesh3d` names up to three coarser
meshes and the distance from which each is shown:

```rust
commands.spawn((
    Mesh3d::new(tree, Color(255, 255, 255)),
    // From 15 m on the 60-triangle tree, from 40 m on the 12-triangle one.
    Lod::new(tree).then(tree_coarse, 15.0).then(tree_coarsest, 40.0),
    Transform::from_xyz(4.0, 0.0, -30.0),
));
```

From Blender it needs no code beyond one line. Name the coarser objects after the fine
one, in the same collection:

| Object | Is |
|---|---|
| `Rock` | the mesh seen up close |
| `Rock_LOD1` | shown from its custom property `LodDistance` on (metres); without one, from 20 m |
| `Rock_LOD2`, `Rock_LOD3` | the same, defaults 40 m and 60 m |

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // Every scene that is spawned gets its Lods from its objects' names.
    .add_systems(Update, bevy_ps2::lods_from_names)
```

`Rock`'s entity gets the `Lod`; the `_LOD` objects' entities stay (they have a name and
a `Transform`) but are no longer drawn. Without the system the three objects are simply
three meshes drawn on top of each other, so add it, or call `Scenes::apply_lods`
yourself after spawning.

Good to know:

- **No flicker at the edge.** A switch to a coarser mesh happens 10% beyond the
  distance and the switch back 10% inside it (`Lod::hysteresis`): with 20 m, coarser
  from 22 m on, finer again inside 18 m.
- Only the mesh is swapped. Colour, texture and material stay the fine object's, so
  unwrap the coarser meshes onto the same texture. By name it works for objects with
  one material each; others are left as they are (three meshes, all drawn).
- The distance is from the camera of the frame before to the entity's origin.
- `FrameStats::lod_reduced` counts the entities showing a coarser mesh.
- It does not combine with `Instances`.
- The coarsest step can be a `Billboard` instead of a mesh, but that swap is yours to
  write: there is no automatic one.
- The coarser objects can be made for you: give the converter the high-detail model
  and it writes `Rock_LOD1`, `Rock_LOD2`, ... itself, by settings
  ([Automatic levels of detail](lod.md), `examples/auto-lod`).

## The features of this chapter, one by one

### Level of detail by distance

#### What it is

A thing far away covers few pixels, so it can be drawn with fewer triangles. A `Lod`
beside a `Mesh3d` names up to three coarser meshes and the distance from which each is
shown, and the engine swaps the mesh as the camera moves.

#### Turn it on

Add the [`Lod`](reference.md#lod) component in code, or let the system
[`lods_from_names`](reference.md#lods_from_names) make it from the names of a
Blender scene's objects. The plugin does not add that system: a game adds it. The
choosing is a job enlisted when the first `Lod` appears: it costs nothing unless used.

#### Smallest example

```rust
commands.spawn((
    Mesh3d::new(tree, Color(255, 255, 255)),
    // From 15 m on the 60-triangle tree, from 40 m on the 12-triangle one.
    Lod::new(tree).then(tree_coarse, 15.0).then(tree_coarsest, 40.0),
    Transform::from_xyz(4.0, 0.0, -30.0),
));

// Or, for scenes from Blender, one line:
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Lod::new(finest)` | | Starts with the mesh shown up close |
| `.then(mesh, distance)` | none | A coarser mesh, shown from `distance` metres on; up to three, in rising order |
| `hysteresis` | 0.1 | How far past a distance the switch happens, as a share of it: with 20 m, coarser from 22 m, finer again inside 18 m |
| `level()` | 0 | The mesh showing now; 0 is the finest |
| `LodDistance` on `_LOD1`, `_LOD2`, `_LOD3` | 20, 40, 60 m | The distance of a version named in Blender |

#### Blender properties

- [Level of detail names](#name_lod1-_lod2-_lod3-object-names): `Rock_LOD1` beside `Rock`.
- [`LodDistance`](#the-loddistance-property): from how far a version is shown.

#### Example program

- [`extras`](models.md#the-extras-example): a rock that changes to coarser meshes at 12 and
  24 metres, from its objects' names.
- [`auto-lod`](#the-auto-lod-example): versions made by the converter, switched the
  same way.

#### Used in

Every example in which `Lod` or `lods_from_names` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `Lod` at `examples/auto-lod/src/lib.rs` line 154; `lods_from_names` at line 95 |  |
| [`extras`](models.md#the-extras-example) | `Lod` at `examples/extras/src/lib.rs` line 422; `lods_from_names` at line 191 |  |
| `lod-props` | `Lod` at `examples/lod-props/src/lib.rs` line 319; `lods_from_names` at line 177 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Four meshes at most (`Lod::LEVELS`), the finest included.
- Only the mesh is swapped: colour, texture and material stay the fine object's.
- By name it works for objects with one material each; others are left as they are,
  all versions drawn. Not for boned meshes.
- The distance is from the camera of the frame before to the entity's origin.
- It does not combine with `Instances`. A `Billboard` as the last step is the game's
  to write.
- `FrameStats::lod_reduced` counts the entities showing a coarser mesh.

#### Guide and reference

- Guide: [More for models: 2. Level of detail](#level-of-detail-by-distance),
  [From Blender to the PS2: Level of detail](#levels-of-detail-made-by-hand-the-blender-side)
- Reference: [`Lod`](reference.md#lod),
  [`lods_from_names`](reference.md#lods_from_names), [`Scenes`](reference.md#scenes)
- Related features: [Automatic levels of detail](#automatic-levels-of-detail-1),
  [Billboards](models.md#billboards), [Many copies of one mesh](models.md#many-copies-of-one-mesh)

### Automatic levels of detail

#### What it is

Give the converter a high-detail model and it makes the console's versions while the
game is built: a top version cut down to a triangle budget, with its texture no larger
than 256x256, and as many coarser versions as you ask for. The result is what you
would have made by hand in Blender, so the game uses it as any other
[level of detail](#level-of-detail-by-distance-1).

#### Turn it on

A model over its budget gets its top version cut down without any setting. For coarser
versions, say how many in the file `assets/lod.toml`, or as custom properties of one
object. In the game, add the system `lods_from_names`. A model under its budget, with
no `LodLevels`, comes out byte for byte as before.

#### Smallest example

```toml
# assets/lod.toml
[default]
LodLevels = 3
```

```rust
// in the game
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Settings and defaults

Each setting has the same name in `assets/lod.toml` and as a custom property.

| Setting | Default | What it is |
|---|---|---|
| `LodTopTriangles` | 2,000; 1,000 for `characters/`; 4,000 for `levels/` | The top version's triangle budget, per object |
| `LodTopTexture` | 0 (the converter's largest, 256) | The top version's texture: its longer side at most this |
| `LodLevels` | 0 (none) | How many coarser versions after the top one |
| `LodTriangles` | a quarter of the one before | Each coarser version's triangles, a share or a count |
| `LodTextures` | half the one before | Each coarser version's texture side; 0 shares the top one's |
| `LodColours` | 255 | Each coarser version's texture colours |
| `LodDistances` | 15 m, then twice the one before | From how far each coarser version is shown |
| `NoAutoLod` | off | Nothing automatic for this object |

#### Blender properties

- [`LodLevels`](#the-lodlevels-property), [`LodTopTriangles`](#the-lodtoptriangles-property),
  [`LodTopTexture`](#the-lodtoptexture-property), [`LodTriangles`](#the-lodtriangles-property),
  [`LodTextures`](#the-lodtextures-property), [`LodColours`](#the-lodcolours-property),
  [`LodDistances`](#the-loddistances-property): the settings, for one object.
- [`NoAutoLod`](#the-noautolod-property): leave this object alone.
- [`LodDistance`](#the-loddistance-property): what the converter writes on each
  version it makes.

#### Example program

- [`auto-lod`](#the-auto-lod-example): a statue of 20,160 triangles cut to 2,000 and
  three coarser versions, and a column whose version made by hand is kept.

#### Used in

Every example in which `"LodLevels"` or `file:assets/lod.toml` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodLevels"` at `examples/auto-lod/make-assets.py` line 163; the file `examples/auto-lod/assets/lod.toml` |  |
| `lod-props` | `"LodLevels"` at `examples/lod-props/make-assets.py` line 33; the file `examples/lod-props/assets/lod.toml` |  |

#### Cost and limits

- Console status: the converter runs on the development machine; the example's
  drawing is **built for the console, not run on one yet**.
- The engine's `Lod` takes four meshes: keep `LodLevels` at 3 or fewer for now.
- Only the mesh is swapped. The smaller textures are written but not shown yet, and
  cost video memory: `LodTextures = [0]` avoids that.
- About 23 bytes a triangle in the scene file and in memory. Versions made by hand win.
- Not for objects of several materials, nor boned meshes, beyond the top version.

#### Guide and reference

- Guide: [Automatic levels of detail: In three steps](#in-three-steps),
  [The settings](#the-settings), [Limits](#limits)
- Reference: [`Lod`](reference.md#lod),
  [`lods_from_names`](reference.md#lods_from_names)
- Related features: [Level of detail by distance](#level-of-detail-by-distance-1),
  [Scenes from Blender](BLENDER.md#scenes-from-blender)

## The Blender properties and names of this chapter

### `<name>_LOD1`, `_LOD2`, `_LOD3` object names

#### What it does

An object named after another one with `_LOD1`, `_LOD2` or `_LOD3` at the end is a
coarser version of it: the same thing with fewer triangles, shown instead from further
away. `Rock_LOD1` belongs to `Rock`.

#### Where to put it in Blender

It is the name of a **mesh object**, in the same collection as the fine object, at the
same place and with the same parent. Use one material, the same one on all versions.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

#### Value and default

| | |
|---|---|
| Value | The fine object's exact name, then `_LOD` and 1, 2 or 3 |
| Default | No such objects: the object is always drawn as it is. The distance of each version is its [`LodDistance`](#the-loddistance-property) property |

#### What it becomes in the game

A level of the [`Lod`](reference.md#lod) on the fine object's entity, once the game
runs the system [`lods_from_names`](reference.md#lods_from_names). The `_LOD`
objects' entities stay but are no longer drawn. See
[Level of detail by distance](#level-of-detail-by-distance-1); the converter can write these
objects for you ([Automatic levels of detail](#automatic-levels-of-detail-1)).

#### Example

In Blender, three objects of one collection:

```text
Rock
Rock_LOD1         LodDistance = 12.0
Rock_LOD2         LodDistance = 24.0
```

In Rust, one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

- [`extras`](models.md#the-extras-example): `Rock`, `Rock_LOD1` and `Rock_LOD2` in `PROP_Rock`,
  made by hand in Blender; a rock slides away and its mesh switches.
- [`auto-lod`](#the-auto-lod-example): `Column_LOD1` beside `Column` made by hand in its
  script; the converter adds `Column_LOD2` and all the versions of `Statue`.

#### Used in

Every example in which `"_LOD` or `lods_from_names` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"_LOD` at `examples/auto-lod/src/lib.rs` line 282; `lods_from_names` at line 95 |  |
| [`extras`](models.md#the-extras-example) | `"_LOD` at `examples/extras/src/lib.rs` line 776; `lods_from_names` at line 191 |  |
| `lod-props` | `"_LOD` at `examples/lod-props/src/lib.rs` line 192; `lods_from_names` at line 177 |  |

#### Limits and messages

- Without `lods_from_names` (or `Scenes::apply_lods`) every version is drawn, one on
  top of another.
- Only `_LOD1` to `_LOD3` are used. The converter says so when it makes more:
  `note: object 'X': the engine's Lod uses up to _LOD3 today; the versions after it are
  drawn as objects of their own`
- The levels must follow on: the engine stops at the first one that is missing, so a
  `Rock_LOD2` without a `Rock_LOD1` is not used.
- Only the mesh is swapped: colour, texture and material stay the fine object's. An
  object with several materials is left as it is. Not for boned meshes.
- The guides: [Level of detail](#levels-of-detail-made-by-hand-the-blender-side) and
  [More for models](#level-of-detail-by-distance).

### The `LodLevels` property

#### What it does

How many coarser versions of the object the converter makes while the game is built.
Each is a simpler mesh, shown from further away. Nothing is modelled by hand.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A whole number: 0, 1, 2, 3 |
| Default | 0: no coarser versions (a model over its triangle budget is still cut down to it) |

#### What it becomes in the game

Objects named `<name>_LOD1`, `<name>_LOD2`, ... in the scene file, beside the object and
with a `LodDistance` each: exactly what [versions made by hand](#name_lod1-_lod2-_lod3-object-names) are.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodLevels = 3
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

- [`auto-lod`](#the-auto-lod-example): `LodLevels` = 2 on the object `Column`, over the
  game's own 3 in `assets/lod.toml`. `Column_LOD1` is made by hand, so the converter
  makes only `Column_LOD2`.

#### Used in

Every example in which `"LodLevels"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodLevels"` at `examples/auto-lod/make-assets.py` line 163 |  |
| `lod-props` | `"LodLevels"` at `examples/lod-props/make-assets.py` line 33 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- Keep it at 3 or fewer: the engine's `Lod` uses up to `_LOD3` today. More are written,
  with `note: object 'X': the engine's Lod uses up to _LOD3 today; the versions after it
  are drawn as objects of their own`
- `note: object 'X': _LOD2 and after not made: it cannot go below N triangles without
  tearing a seam or an edge (a flat-shaded model's every sharp edge is a seam)`: a
  version would have been no smaller than the one before.
- `note: object 'X': 'LodLevels' must be a number, left out`: the value is text, or
  below 0.
- A level the object already has by hand is not made again.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodTopTriangles` property

#### What it does

The triangle budget of the object itself, the version seen up close. A model over it
is simplified to it while the game is built; a model under it is left alone.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A number. Above 1 it is a count of triangles; up to 1.0 it is a share of the source (`0.5`: half); 0 is no limit |
| Default | 2,000; 1,000 for a file in `characters/`; 4,000 for a file in `levels/` |

#### What it becomes in the game

A simpler mesh for the object: fewer triangles, the same name, place and material.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodTopTriangles = 1500
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

No example shows this yet. [`auto-lod`](#the-auto-lod-example) sets the same setting
for the whole game in its `assets/lod.toml` (`LodTopTriangles = 2000`), not as a
Blender property.

#### Used in

Every example in which `"LodTopTriangles"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodTopTriangles"` at `examples/auto-lod/assets/lod.toml` line 7 |  |
| `lod-props` | `"LodTopTriangles"` at `examples/lod-props/make-assets.py` line 33 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- An object with any version made by hand (`Rock_LOD1` beside `Rock`) is not cut down.
  The build says `warning: Column: 3,840 triangles, over the budget of 2,000; not
  simplified, as it has versions made by hand`
- `warning: Statue: 2,300 triangles, over its target of 2,000`: the simplifier stopped
  more than a tenth over, rather than tear a seam or an open edge.
- `note: object 'X': 'LodTopTriangles' must be a number, left out`: the value is text, or
  below 0.
- A version is never cut below 4 triangles.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodTopTexture` property

#### What it does

The largest size the object's texture may keep, for the version seen up close. A
larger texture is made smaller while the game is built.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A whole number of pixels, a power of two (32, 64, 128, 256): the texture's longer side at most this; 0 for the converter's largest |
| Default | 0, which is 256 unless the converter was given `--max-size` |

#### What it becomes in the game

A smaller texture for the object's material, written beside the scene file.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodTopTexture = 128
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

No example shows this yet. [`auto-lod`](#the-auto-lod-example) sets the same setting
for the whole game in its `assets/lod.toml` (`LodTopTexture = 256`), not as a
Blender property.

#### Used in

Every example in which `"LodTopTexture"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodTopTexture"` at `examples/auto-lod/assets/lod.toml` line 8 |  |
| `lod-props` | `"LodTopTexture"` at `examples/lod-props/make-assets.py` line 33 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- A 256x256 texture takes 65 KB of video memory, a 128x128 one 17 KB, a 64x64 one 5 KB.
- It cannot make a texture larger than the converter's own limit, nor than the picture
  is.
- `note: object 'X': 'LodTopTexture' must be a number, left out`: the value is text, or
  below 0.
- The report line shows what came out: `top      2,000 triangles (target 2,000)  texture
  256x256 ...`
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodTriangles` property

#### What it does

How many triangles each coarser version of the object has: one number per version, as
a share of the top version or as a count.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version. Up to 1.0 is a share of the top version; above 1 is a count |
| Default | `[0.25]`, and a list shorter than `LodLevels` goes on with a quarter of the entry before |

#### What it becomes in the game

The meshes of the objects `<name>_LOD1`, `<name>_LOD2`, ...: simpler each time.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodTriangles = [0.25, 0.08]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

- [`auto-lod`](#the-auto-lod-example): `LodTriangles` = `[0.25, 0.01]` on the object
  `Column` (3,840 triangles). Its second entry gives `Column_LOD2` its 38 triangles.

#### Used in

Every example in which `"LodTriangles"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodTriangles"` at `examples/auto-lod/make-assets.py` line 163 |  |
| `lod-props` | `"LodTriangles"` at `examples/lod-props/src/lib.rs` line 103 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- It does nothing without [`LodLevels`](#the-lodlevels-property) above 0.
- A version is never cut below 4 triangles.
- `warning: Statue_LOD3: 52 triangles, over its target of 40`: the simplifier stopped
  more than a tenth over the target. Usually harmless.
- `note: object 'X': 'LodTriangles' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- A quarter at twice the distance is a good step: an object twice as far covers a
  quarter of the pixels.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodTextures` property

#### What it does

How large the texture of each coarser version of the object is: one number per
version. A version far away is a few dozen pixels on screen and needs few texels.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: the longer side in pixels. 0: the top version's own texture |
| Default | Half the one before: 128, 64, 32 after a top texture of 256 |

#### What it becomes in the game

Smaller textures, each with a copy of the object's material, written as
`<file>.<n>.qoi` beside the scene file.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodTextures = [128, 64]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

No example shows this yet. [`auto-lod`](#the-auto-lod-example) sets the same setting
for the whole game in its `assets/lod.toml` (`LodTextures = [128, 64, 32]`), not as a
Blender property.

#### Used in

Every example in which `"LodTextures"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodTextures"` at `examples/auto-lod/assets/lod.toml` line 14 |  |
| `lod-props` | `"LodTextures"` at `examples/lod-props/make-assets.py` line 34 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- **Only the mesh is swapped today.** The engine draws a coarser version with the top
  version's texture, so the smaller textures are written and loaded but not shown, and
  cost video memory. Until that changes, `LodTextures` = `[0]` shares the top version's
  texture and pays nothing.
- It does nothing without [`LodLevels`](#the-lodlevels-property) above 0.
- A texture is never made smaller than 8 pixels a side.
- `note: object 'X': 'LodTextures' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodColours` property

#### What it does

How many colours the texture of each coarser version keeps: one number per version.
Fewer colours make a far texture flatter on purpose, and its file smaller.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: 2 to 255 colours |
| Default | `[255]`, and a list shorter than `LodLevels` goes on with the same number |

#### What it becomes in the game

The palettes of the coarser versions' textures.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodColours = [255, 64]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

No example shows this yet. [`auto-lod`](#the-auto-lod-example) sets the same setting
for the whole game in its `assets/lod.toml` (`LodColours = [255, 128, 32]`), not as a
Blender property.

#### Used in

Every example in which `"LodColours"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodColours"` at `examples/auto-lod/assets/lod.toml` line 15 |  |
| `lod-props` | `"LodColours"` at `examples/lod-props/make-assets.py` line 34 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- It does not save video memory yet: every palette texture is stored at 8 bits a pixel,
  whatever its colours.
- The engine draws a coarser version with the top version's texture today, so these
  textures are written but not shown ([`LodTextures`](#the-lodtextures-property)).
- It does nothing without [`LodLevels`](#the-lodlevels-property) above 0. A number outside 2 to
  255 is brought inside.
- `note: object 'X': 'LodColours' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodDistances` property

#### What it does

From how far away each coarser version of the object is shown: one distance per
version, in metres from the camera.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: metres |
| Default | `[15]`, and a list shorter than `LodLevels` goes on with twice the entry before: 30, 60 |

#### What it becomes in the game

The [`LodDistance`](#the-loddistance-property) property the converter writes on each object
`<name>_LOD1`, `<name>_LOD2`, ..., which the game reads when it sets up the object's `Lod`.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodDistances = [10, 20]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

- [`auto-lod`](#the-auto-lod-example): `LodDistances` = `[10.0, 20.0]` on the object
  `Column`. The second entry is the distance of `Column_LOD2`, which the converter makes.

#### Used in

Every example in which `"LodDistances"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodDistances"` at `examples/auto-lod/make-assets.py` line 163 |  |
| `lod-props` | `"LodDistances"` at `examples/lod-props/src/lib.rs` line 106 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- It does nothing without [`LodLevels`](#the-lodlevels-property) above 0. A version made by hand
  keeps its own `LodDistance`.
- Give rising distances: the engine's `Lod` wants them in rising order.
- A switch happens 10% beyond the distance and the switch back 10% inside it, so
  nothing flickers at the edge.
- A rule of thumb: start the first switch at about 4.3 times the object's height.
- `note: object 'X': 'LodDistances' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `NoAutoLod` property

#### What it does

Switches the automatic levels of detail off for one object. The converter neither
cuts the object down to its triangle budget nor makes coarser versions of it.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

#### Value and default

| | |
|---|---|
| Value | On or off (type **Boolean**). Any value but 0, off or empty text counts as on |
| Default | Off: the object follows the game's settings |

#### What it becomes in the game

The object exactly as it was exported.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](#automatic-levels-of-detail-1) and
[Level of detail by distance](#level-of-detail-by-distance-1).

#### Example

In Blender, on the object `Statue`:

```text
NoAutoLod = on
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

#### Shown by

No example shows this yet.

#### Used in

Every example in which `"NoAutoLod"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `lod-props` | `"NoAutoLod"` at `examples/lod-props/make-assets.py` line 36 |  |

#### Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- Versions made by hand (`<name>_LOD1` beside it) are still used: they are ordinary
  objects.
- The object's texture is still made no larger than the converter's limit, 256 a side.
- The build prints no `level of detail '<name>'` lines for the object, and nothing about
  the property.
- For a hero object that must keep every triangle, a higher
  [`LodTopTriangles`](#the-lodtoptriangles-property) with `LodLevels` kept is often the better choice.
- The guide: [Automatic levels of detail: the settings](#the-settings) and
  [what the build prints](#what-the-build-prints).

### The `LodDistance` property

#### What it does

Says from how far away a coarser version of an object is shown. It goes on the coarser
version, the object named `<name>_LOD1`, `_LOD2` or `_LOD3`, not on the fine one.

#### Where to put it in Blender

On a **mesh object named [`<name>_LOD1` to `_LOD3`](#name_lod1-_lod2-_lod3-object-names)**: Object tab → Custom
Properties → New. The converter writes it by itself on the versions it makes
([`LodDistances`](#the-loddistances-property)).

![The Custom Properties panel of an object named Rock_LOD1, with LodDistance 12.000](images/blender/properties-lod.png)

#### Value and default

| | |
|---|---|
| Value | A number: metres from the camera to the object's origin |
| Default | 20 for `_LOD1`, 40 for `_LOD2`, 60 for `_LOD3` |

#### What it becomes in the game

A distance of the [`Lod`](reference.md#lod) on the fine object's entity, when the
game runs [`lods_from_names`](reference.md#lods_from_names) (or calls
`Scenes::apply_lods`). Unlike the converter's `Lod...` settings it is read while the
game runs, and it is in the `_LOD` entity's `Properties`. See
[Level of detail by distance](#level-of-detail-by-distance-1) and
[Automatic levels of detail](#automatic-levels-of-detail-1).

#### Example

In Blender:

```text
Rock
Rock_LOD1         LodDistance = 12.0
Rock_LOD2         LodDistance = 24.0
```

In Rust, the same thing made in code:

```rust
Lod::new(tree).then(tree_coarse, 15.0).then(tree_coarsest, 40.0),
```

#### Shown by

- [`extras`](models.md#the-extras-example): `Rock_LOD1` (12.0) and `Rock_LOD2` (24.0) in
  `PROP_Rock`, set by hand in Blender.
- [`auto-lod`](#the-auto-lod-example): `Column_LOD1` has 10.0 by hand; the converter
  writes the property on `Column_LOD2` and on the statue's three versions.

#### Used in

Every example in which `"LodDistance"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](#the-auto-lod-example) | `"LodDistance"` at `examples/auto-lod/make-assets.py` line 165 |  |
| [`extras`](models.md#the-extras-example) | `"LodDistance"` in `examples/extras/assets/props/PROP_Rock.glb` |  |
| `lod-props` | `"LodDistance"` at `examples/lod-props/src/lib.rs` line 207 |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- The value must be a number: text is passed over and the default is used.
- Nothing happens without `lods_from_names`: all versions are then drawn, one on top of
  another.
- A switch to a coarser mesh happens 10% beyond the distance and the switch back 10%
  inside it (`Lod::hysteresis`): with 20 m, coarser from 22 m, finer again inside 18 m.
- The distance is measured from the camera of the frame before.
- The converter prints each automatic version's distance at the end of its line:
  `_LOD1      500 triangles (target 500)  texture 128x128       13,892 bytes  from 15 m`
- The guides: [Level of detail](#levels-of-detail-made-by-hand-the-blender-side) and
  [More for models](#level-of-detail-by-distance).

## The examples of this chapter

### The `auto-lod` example

#### What it shows

Automatic levels of detail: a statue of 20,160 triangles, cut by the converter to 2,000
triangles and three coarser versions with smaller textures, and a column whose version
made by hand is kept. Both slide away from the camera and back, switching at their
distances.

#### Picture

![The example auto-lod on screen](images/examples/auto-lod.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc auto-lod --run` |
| In a browser | `./x web auto-lod --run` |
| On a console | `./x ps2 auto-lod --release --run` |
| Its checks | `./x pc auto-lod --test`, `./x web auto-lod --test`, `./x ps2 auto-lod --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

8 checks (`./x pc auto-lod --test`); the program prints each with `ok` or `FAIL`:

- the statue has a top version and three automatic ones, at their targets and distances
- the column keeps its versions made by hand and gets one automatic version
- no _LOD object is drawn by itself
- the statue's version follows its distance
- the statue went through every version, each way once
- the column's version follows its distance, each way once
- fewer triangles are drawn the farther it is
- it is back up close at the end

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 134 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 102 |
| [`PROP_<Name>` collections](BLENDER.md#prop_name-collections) | the file `assets/props/PROP_Statue.glb` |
| [Assets by name](assets.md#assets-by-name) | the file `assets/lod.toml` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 90 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 146 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 86 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 87 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 189 |
| [Markers and templates](levels.md#markers-and-templates) | `.spawn_prop` at `src/lib.rs` line 123 |
| [Level of detail by distance](#level-of-detail-by-distance-1) | `Lod` at `src/lib.rs` line 154; `lods_from_names` at line 95 |
| [Automatic levels of detail](#automatic-levels-of-detail-1) | `"LodLevels"` at `make-assets.py` line 163; the file `assets/lod.toml` |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `src/lib.rs` line 282; `lods_from_names` at line 95 |
| [The `LodLevels` property](#the-lodlevels-property) | `"LodLevels"` at `make-assets.py` line 163 |
| [The `LodTopTriangles` property](#the-lodtoptriangles-property) | `"LodTopTriangles"` at `assets/lod.toml` line 7 |
| [The `LodTopTexture` property](#the-lodtoptexture-property) | `"LodTopTexture"` at `assets/lod.toml` line 8 |
| [The `LodTriangles` property](#the-lodtriangles-property) | `"LodTriangles"` at `make-assets.py` line 163 |
| [The `LodTextures` property](#the-lodtextures-property) | `"LodTextures"` at `assets/lod.toml` line 14 |
| [The `LodColours` property](#the-lodcolours-property) | `"LodColours"` at `assets/lod.toml` line 15 |
| [The `LodDistances` property](#the-loddistances-property) | `"LodDistances"` at `make-assets.py` line 163 |
| [The `LodDistance` property](#the-loddistance-property) | `"LodDistance"` at `make-assets.py` line 165 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 116; `Camera3d` at line 107 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 241 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Clock`](reference.md#clock),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FrameStats`](reference.md#framestats), [`Lod`](reference.md#lod),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Scenes`](reference.md#scenes), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 2 files in `examples/auto-lod/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/auto-lod/src/lib.rs`; `assets/` holds `lod.toml` (the converter's settings) and
the statue and column, made by `make-assets.py`.

#### See also

- Guide: [Automatic levels of detail](lod.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
