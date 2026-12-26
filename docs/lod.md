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
uses it as any other [level of detail](models.md#2-level-of-detail).

The example is [`examples/auto-lod`](../examples/auto-lod/src/lib.rs): a statue of
20,160 triangles made by a script, turned into a top version of 2,000 and three more
of 500, 160 and 40, drawn switching as it slides away.

> **In Blender, with the add-on:** the settings on this page are rows in one panel,
> which shows the value that applies to an object and where it comes from, and
> previews the versions: [Levels of detail from the panel](workflow/addon-lod.md).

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
