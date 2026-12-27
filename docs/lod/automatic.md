# Automatic levels of detail

**Why:** modern models are made for machines with a thousand times the PS2's power: a
statue of 20,000 triangles with a 2048x2048 texture is ordinary. You do not need to
make the console's versions by hand. Give the converter (`tools/gltf2scene.py`, which
every build runs on every `.glb` file of the game) the high-detail model, and it makes
them while the game is built:

- **the top version**: the model cut down to its triangle budget (2,000 by default), its
  texture made no larger than 256x256, before anything is packed;
- **coarser versions**, as many as you ask for: each with its own share of triangles,
  texture size, number of colours, and distance from which it is shown.

Nothing about this is fixed in the engine: how many versions, how many triangles, how
large a texture and how far away are all settings, for the whole game, for one kind of
model or for one object. The result is exactly what you would have made by hand in
Blender (objects `Statue_LOD1`, `Statue_LOD2`, ... with a `LodDistance`), so the game
uses it as any other [level of detail](../lod.md#level-of-detail-by-distance).

![A striped statue and a fluted column on green ground; the line at the top names the statue's version, its triangles and its distance](../images/examples/auto-lod.png)
*`auto-lod`: a statue of 20,160 triangles in the file, drawn here with what the
converter made of it.*

## In three steps

1. Export the high-detail model from Blender as usual ([From Blender to the
   PS2](../BLENDER.md#setting-up-the-exporters-step-by-step)) into the game's assets, for
   example `assets/props/PROP_Statue.glb`. Nothing in Blender needs to change.
2. Say how many coarser versions you want: a file `assets/lod.toml` with

   ```toml
   [default]
   LodLevels = 3
   ```

   (Without it, a model over budget still gets its top version cut down; it gets no
   coarser versions.)
3. In the game, one line gives each object its versions:
   `.add_systems(Update, lods_from_names)`, as in
   [The smallest use](../lod.md#the-smallest-use-one-line).

Build (`./x pc <game> --run`, or any other build), and the build prints what it made
(here for the example's statue with only `LodLevels = 3`):

```text
gltf2scene:   level of detail 'Statue': source 20,160 triangles, 512x512
gltf2scene:     top      2,000 triangles (target 2,000)  texture 256x256       46,892 bytes  up close
gltf2scene:     _LOD1      500 triangles (target 500)  texture 128x128       13,892 bytes  from 15 m
gltf2scene:     _LOD2      125 triangles (target 125)  texture 64x64          4,794 bytes  from 30 m
gltf2scene:     _LOD3       31 triangles (target 31)  texture 32x32          1,222 bytes  from 60 m
```

## A real settings file

`auto-lod` sets every list, for every model of the game. This is its whole file,
`examples/auto-lod/assets/lod.toml`:

```toml
# Every model.
[default]
# The top version: at most 2,000 triangles an object, textures at most 256 a side.
LodTopTriangles = 2000
LodTopTexture = 256
# Three coarser versions after it.
LodLevels = 3
# A quarter, a twelfth and a fiftieth of the top version's triangles.
LodTriangles = [0.25, 0.08, 0.02]
# Their textures' longest sides, and how many colours each keeps.
LodTextures = [128, 64, 32]
LodColours = [255, 128, 32]
# From how far away (metres) each is shown.
LodDistances = [8, 16, 30]
```

and this is what the build prints for it:

```text
gltf2scene:   level of detail 'Statue': source 20,160 triangles, 512x512
gltf2scene:     top      2,000 triangles (target 2,000)  texture 256x256       46,892 bytes  up close
gltf2scene:     _LOD1      500 triangles (target 500)  texture 128x128       13,892 bytes  from 8 m
gltf2scene:     _LOD2      160 triangles (target 160)  texture 64x64          6,124 bytes  from 16 m
gltf2scene:     _LOD3       40 triangles (target 40)  texture 32x32          1,564 bytes  from 30 m
gltf2scene:   level of detail 'Column': source 3,840 triangles, no texture; made by hand: _LOD1
gltf2scene:     top      3,840 triangles (target 3,840)  texture -             71,268 bytes  up close
gltf2scene:     warning: Column: 3,840 triangles, over the budget of 2,000; not simplified, as it has versions made by hand
gltf2scene:     _LOD2       38 triangles (target 38)  texture -              1,200 bytes  from 20 m
```

Line by line: the statue's 20,160 triangles become 2,000; `_LOD1` is a quarter of
*that* (500), `_LOD2` 8% (160), `_LOD3` 2% (40). The column has settings of its own (see
[Versions made by hand](#versions-made-by-hand)).

## The settings

The table is [at the top of the chapter](../lod.md#the-settings-at-a-glance). What it does not
say:

- **A list may be shorter than `LodLevels`**: it goes on by the rule in the table (a
  quarter of the triangles, half the texture, twice the distance, the same colours). So
  `LodLevels = 5` with nothing else gives versions of 25%, 6%, 1.6%, 0.4% and 0.1% of
  the top version's triangles, textures of 128 down to 8, from 15, 30, 60, 120 and 240
  metres. A single number is a list of one.
- **Floors.** A version is never cut below 4 triangles. The halving rule for textures
  stops at 8 pixels a side; a side you give outright may go down to 4.
- **Shares and counts.** `LodTopTriangles` up to 1.0 is a share of the *source*;
  `LodTriangles` up to 1.0 is a share of the *top version*. Above 1, both are counts. A
  target is never more than what it is taken from: a model already under its budget is
  left alone (`target` in `tools/lod.py`).
- **Targets are met to within a triangle or so.** The urns of `lod-props` come out at
  599, 149 and 37 for targets of 600, 150 and 38. It may also stop above the target, and the
  build warns when that is more than a tenth ([What the build
  prints](#what-the-build-prints)).
- **Which kind a file is.** A file in `assets/characters/` starts from a budget of 1,000
  triangles, one in `assets/levels/` from 4,000, anything else from 2,000. A file from
  somewhere other than `levels/`, `props/` or `characters/` takes its kind from its
  name's prefix (`LVL_`, `PROP_`, `CH_`); a `COL_` collision file never gets any of
  this.
- **Objects that share one mesh share its versions.** In Blender, linked duplicates
  (Alt+D) are several objects with one mesh. The converter simplifies a mesh once, with
  the settings of the first object that uses it, and gives every such object the same
  versions (`automatic_lods` in `tools/gltf2scene.py`; read from the code, not run).
  That is why the four urns of `lod-props` are four meshes.

## Where settings go

Three places, each over the one before:

1. **The engine's defaults**: the table.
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

`lod-props` shows the third place over the second. Its `lod.toml` is two lines
(`LodTopTriangles = 600` and `LodLevels = 1` under `[default]`), and its script gives
three of four urns properties of their own, as Blender would export them:

From `examples/lod-props/make-assets.py`, lines 32-37:

```python
URNS = [
    ("UrnTop", -1.8, {"LodTopTriangles": 1500, "LodTopTexture": 64, "LodLevels": 0}),
    ("UrnLevels", -0.6, {"LodLevels": 2, "LodTextures": [64.0, 16.0], "LodColours": [32.0, 4.0]}),
    ("UrnPlain", 0.6, {}),
    ("UrnKept", 1.8, {"NoAutoLod": True}),
]
```

| Urn | From its properties | From `lod.toml` | From the defaults | Comes out as |
|---|---|---|---|---|
| `UrnTop` | budget 1,500; texture 64; no coarser version | | | 1,500 triangles, 64x64 |
| `UrnLevels` | two versions; their textures 64 and 16, colours 32 and 4 | budget 600 | a quarter each step; 15 and 30 m | 599 triangles at 256x256; 149 at 64x64; 37 at 16x16 |
| `UrnPlain` | | budget 600; one version | a quarter; half the texture; 15 m | 599 triangles at 256x256; 149 at 128x128 |
| `UrnKept` | `NoAutoLod` | (not looked at) | | 4,032 triangles, as in the file; texture 256x256 |

A wrong setting is handled differently in the two places (`clean` and `Settings.of` in
`tools/lod.py`):

- In `lod.toml`, a name the converter does not know is left out with a note in the
  build's output: `note: lod.toml [default]: 'X' is not a level-of-detail setting, left
  out`.
- On an object, a custom property the converter does not know is **not** a mistake: it
  is an ordinary property and goes into the game like any other. So a misspelt
  `LodLevel` on an object is silently no setting at all.
- In both, a value that is not a number (or is below 0) is left out with a note, and
  the setting keeps the value from the place before.

These settings are for the converter: they are not carried into the game's scene file
(`properties_of` in `tools/gltf2scene.py` drops them), so no entity has them in its
`Properties`.

## Choosing numbers for the PS2

What the numbers mean on the console ([Performance](../performance.md),
[Budgets](../BLENDER.md#budgets-what-a-ps2-can-take)):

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
  is enough for nearly anything. Two is enough for a small prop. More than three is of
  no use today ([Limits](#limits)).
- **Distances.** Start the first switch where the object covers about a fifth of the
  screen's height. With the default 60° camera, an object of height `h` metres covers a
  fifth of the screen at about `4.3 × h` metres: 8 m for a 2 m statue. Put the last
  switch where the fog starts, if there is [fog](../effects/fog.md#fog-by-distance), so it is
  hidden.
- **Textures.** 256x256 is the largest texture the converter makes by default. A
  coarser version far away is a few dozen pixels on screen, so 128, 64 and 32 lose
  nothing visible. Video memory (a texture of 256 colours is stored with one byte a
  pixel, plus 1 KB for its palette, its table of colours):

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

![The seven texture squares of lod-props: from the left, 64x64; 256x256; 64x64 in 32 colours; 16x16 in 4 colours, plainly blocky; 256x256; 128x128; 256x256](../images/lod/urns-middle.png)
*`lod-props` at 23 metres. Look at the squares: the fourth is `UrnLevels_LOD2`'s
texture, 16x16 in 4 colours. As a square it is plainly coarse; on an urn this small it
would do. (The urns themselves still wear their top texture: see [Limits](#limits).)*

## Versions made by hand

Made by hand always wins:

- An object with any version made by hand (`Rock_LOD1` beside `Rock`) is not cut down
  itself: you made it as you want it. The build warns if it is over its budget.
- Its versions made by hand are kept as they are, with their own `LodDistance`.
- Only the levels it lacks are made: `Rock` with `Rock_LOD1` by hand and
  `LodLevels = 3` gets `Rock_LOD2` and `Rock_LOD3` made from `Rock`, with the shares of
  `LodTriangles` counted from `Rock`'s triangles and the distances from the list's
  second and third entries.

`auto-lod` does this with its `Column` (the script lines are quoted under
[the `_LOD` names](../lod.md#example)): 3,840 triangles, a plain 128-triangle `Column_LOD1` by
hand, and the properties `LodLevels` = 2, `LodTriangles` = `[0.25, 0.01]`,
`LodDistances` = `[10.0, 20.0]`. The converter makes only `Column_LOD2`: 1% of 3,840 is
38 triangles, from 20 m (the second entries of the two lists). The first entries are
for a level that exists already, and are not used. The build report warns if a version
is not fewer triangles than the one before it, or is not shown from farther away.

## What the build prints

For every object it worked on, after the file's line: the source's triangles and
texture sizes, then each version's triangles and target, texture size, bytes in the
scene file, and distance. `./x <platform> <game> --report` lists every object with
versions (made by hand or not) under "levels of detail".

| Message | Meaning, and what to do |
|---|---|
| `warning: Statue_LOD3: 52 triangles, over its target of 40` | The simplifier stopped more than a tenth over the target: it would have had to tear a seam or an open edge, or turn a triangle over. Usually harmless; a lower target or fewer seams (texture islands, sharp edges) helps |
| `warning: Column: 3,840 triangles, over the budget of 2,000; not simplified, as it has versions made by hand` | Made by hand wins: cut it down in Blender, or delete its `_LOD` objects to let the converter do all of it |
| `note: object 'X': _LOD2 and after not made: it cannot go below N triangles ...` | A version would have been no smaller than the one before, so it and the ones after it are left out. Usually a flat-shaded model (every face's corners split from its neighbours') or one made of many small separate pieces: smooth its shading in Blender, or make its far versions by hand |
| `note: object 'X': the engine's Lod uses up to _LOD3 today; ...` | `LodLevels` over 3: see [Limits](#limits) |
| `note: lod.toml [default]: 'X' is not a level-of-detail setting, left out` | A misspelt setting in the file |
| `note: object 'X': 'LodLevels' must be a number, left out` | The value is text, or below 0. For the four lists: `must be a number or a list of numbers` |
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
while converting (`automatic_lods`, then `simplify_mesh` for each mesh), before it
writes the meshes.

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

## Try changing

Each row was made on a copy of the example and run. A change to `make-assets.py` needs
the script run again (`python3 examples/lod-props/make-assets.py`); a change to
`lod.toml` needs only a build. The numbers in "What you see" are the ones the build
prints and the example shows on screen.

| Change | What you see | What the checks report |
|---|---|---|
| `lod-props`, `assets/lod.toml`: `LodTopTriangles = 600` → `60` | `UrnLevels` and `UrnPlain` come out at 60 triangles (their coarser versions at 15 and 4): up close they are broken, angular shapes beside two round urns. `UrnTop` (its own 1,500) and `UrnKept` (`NoAutoLod`) do not change | "LodLevels: UrnLevels has two coarser versions ..." and "with no properties, UrnPlain is what lod.toml says ..." fail |
| `lod-props`, `make-assets.py`: `UrnKept`'s `{"NoAutoLod": True}` → `False` | `UrnKept` becomes its twin `UrnPlain`: 599 triangles, and a `UrnKept_LOD1` of 149 with a 128x128 texture from 15 m. An eighth column appears at the bottom; the triangles drawn up close fall from 6,747 to 3,314 | "the prop has seven objects ...", "NoAutoLod: UrnKept keeps all 4,032 triangles ..." and "UrnPlain changes to its one coarser version and back; UrnTop and UrnKept have no Lod" fail |
| `lod-props`, `assets/lod.toml`: add `NoAutoLod = true` under `[default]` | Nothing automatic for any urn: 4 objects of 4,032 triangles each, one 256x256 texture, no `level of detail` line in the build. The other urns' own settings (`UrnTop`'s 1,500) are not looked at either. 16,145 triangles are drawn at every distance | 11 of the 12 fail; only "none of the settings is among an object's properties in the game" passes |
| `lod-props`, `make-assets.py`: `UrnTop`'s `"LodTopTriangles": 1500` → `0`, and its `"LodLevels": 0` taken out | `UrnTop` keeps all 4,032 triangles (0 is no limit). With its own `LodLevels` gone it takes `lod.toml`'s 1: a `UrnTop_LOD1` of 1,007 triangles with a 32x32 texture (half of its 64) from 15 m, and an eighth column on screen | "the prop has seven objects ...", "LodTopTriangles: ..." and "UrnPlain changes ...; UrnTop and UrnKept have no Lod" fail |
| `lod-props`, `make-assets.py`: `UrnPlain` given `{"LodLevels": "two", "LodDistances": [-5.0], "LodTopTexture": 100, "LodSides": 3}` | Two notes in the build: `note: object 'UrnPlain': 'LodLevels' must be a number, left out` and `... 'LodDistances' must be a number or a list of numbers, left out`; each keeps the value of `lod.toml` or the default. `LodTopTexture` 100 gives a 128x128 texture (64x64 for the coarser version). `LodSides` gets no note: it is not a setting, so it is an ordinary property | "LodTopTexture: ..." and "with no properties, UrnPlain is what lod.toml says ..." fail (both because of the 128x128 texture) |
| `auto-lod`, `assets/lod.toml`: add a table `[props]` with `LodTopTriangles = 500` | The statue's top version is 500 triangles and its versions 125, 40 and 10 (shares of the top one). The column's warning now names a budget of 500 | all 8 checks still pass: they accept a version under its target |
| `auto-lod`, `assets/lod.toml`: `LodTextures = [128, 64, 32]` → `[0]` | Every version of the statue keeps the 256x256 texture: the file has 1 texture instead of 4, and 65 KB of video memory instead of 89 KB. On screen nothing changes | all 8 checks still pass |

![The four urns up close with lod.toml's budget at 60 triangles: the two in the middle are plainly angular](../images/lod/urns-fewer-triangles.png)
*`LodTopTriangles = 60` in `lod-props`' `lod.toml`: the two urns in the middle take the
file's budget and fall apart; the outer two carry a property that says otherwise.*

## Common mistakes

- **A setting on an object does nothing, and the build says nothing:** its name is
  misspelt (`LodLevel`, `LodDistance` for `LodDistances`). On an object an unknown name
  is an ordinary property. Check the build's `level of detail '<name>'` lines: they show
  what was really made.
- **The properties are not there at all:** the exporter's Include → Custom Properties
  is off.
- **`LodTriangles`, `LodTextures`, `LodColours` or `LodDistances` does nothing:**
  `LodLevels` is 0 (the default). The lists only say what the versions are like, not
  how many there are.
- **The object is not cut down though it is over budget:** it has a version made by
  hand (the build warns), or `NoAutoLod`.
- **A `LodDistances` list that falls** (`[30, 10]`): the converter writes it as given;
  the game then skips a version ([the feature's mistakes](../lod.md#common-mistakes)).
- **The smaller textures do not show on the model:** today only the mesh is swapped
  ([Limits](#limits)).

## Used in

Every example in which `"LodLevels"` or `file:assets/lod.toml` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodLevels"` at `examples/auto-lod/make-assets.py` line 163; the file `examples/auto-lod/assets/lod.toml` | The whole game's settings in `lod.toml` (every list given); one object, `Column`, with settings of its own and a version made by hand |
| [`city`](../city.md#the-city-example) | `"LodLevels"` in `examples/city/assets/props/PROP_Rotunda.glb` | The round hall: two versions made from one model |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | the file `examples/draw-distance/assets/lod.toml` | `lod.toml` is there for the pieces: the triangles are left as they are |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodLevels"` at `examples/lod-props/make-assets.py` line 33; the file `examples/lod-props/assets/lod.toml` | A two-line `lod.toml`, and four identical urns that differ only in their properties |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"LodLevels"` at `examples/workflow/src/lib.rs` line 707 | Its test looks for the name in the engine's list |

Try it in `lod-props`: open `examples/lod-props/assets/lod.toml`, change
`LodTopTriangles = 600` to `60`, run `./x pc lod-props --run`. You see the two urns in
the middle as broken, angular shapes of 60 triangles beside two round ones (the picture
above); the checks "LodLevels: ..." and "with no properties, UrnPlain is what lod.toml
says ..." fail. Put it back with `git checkout examples/lod-props`.

## What it costs

- **Memory for the meshes.** About 23 bytes a triangle in the scene file and in memory
  (the statue: 46,892 bytes for 2,000 triangles). With the default quarter steps, all
  the coarser versions together are a third of the top version's size again.
- **Video memory for the smaller textures.** The coarser versions' textures add about
  a third to the top one's (89 KB instead of 65 KB for the statue's four). Today they
  are loaded with the scene and not used on the model: the engine draws a coarser mesh
  with the top version's texture (see [Limits](#limits)). Until it swaps textures too,
  set `LodTextures = [0]` to share the top version's texture and pay nothing for them.
- **Build time.** Pure Python: a 20,000-triangle model takes about 1.5 seconds, a
  200,000-triangle one about 20 seconds (measured on a recent laptop). The result is
  remembered (`target/assets/.lod-cache/`, keyed by the mesh and its targets), so the
  next build takes a fraction of a second for it.
- **Nothing for a game that does not use it.** A model under its budget, with no
  `LodLevels`, comes out byte for byte as before.

## Limits

- **The engine's `Lod` takes up to four meshes today** (the top version and
  `_LOD1`..`_LOD3`). Versions after `_LOD3` are written and the build says so, but until
  the engine takes more they are drawn as objects of their own, on top of the others.
  Keep `LodLevels` at 3 or fewer for now.
- **Only the mesh is swapped.** The engine draws a coarser version with the top
  version's material and texture, so the smaller textures are written but not shown
  yet (and cost video memory: `LodTextures = [0]` avoids that). `lod-props` shows them
  as squares for that reason.
- **`NoAutoLod` and `LodTopTexture` do not lift the converter's own texture limit.**
  Every texture is first made no larger than 256 a side (`convert_texture` in
  `tools/gltf2scene.py`), whatever the object says: the kept urn of `lod-props` has a
  512x512 picture in its file and a 256x256 texture in the game.
- **One material per object**, for the engine's `Lod` from names: an object of several
  materials gets its versions written (each part simplified on its own), but
  `lods_from_names` leaves such an object as it is.
- **Boned meshes** get their top version cut down with their weights kept. Their
  coarser versions are written too, but the engine's `Lod` is not for boned meshes yet.
- **Not run on a console.** The converter runs on the development machine, so nothing
  about it needs a console; the examples' drawing has not been run on one.

## The converter's settings as Blender properties

The eight settings of [Automatic levels of detail](#automatic-levels-of-detail) can be
written on one object. The sections below are short on purpose: each says what is
particular to its setting and points up to where the thing is explained. What is the
same for all eight is said here, once.

**Where to put it in Blender.** On a **mesh object** of a level, prop or character
collection: Object Properties → Custom Properties → New. Blender offers Float, Int,
Boolean, Float Array and String; a list is a **Float Array**. The exporter's Include →
Custom Properties must be on. The same name can go in the game's `assets/lod.toml`, for
every model, one kind or one file; the object's property wins over the file
([Where settings go](#where-settings-go)).

**What it becomes in the game.** A different mesh, texture or object in the scene
file. The setting itself is not a component and is not in any entity's `Properties`.
`lod-props` checks that, with the list of all eight names:

From `examples/lod-props/src/lib.rs`, lines 189-190:

```rust
    for (name, _, properties) in scenes.objects(scene) {
        made.settings_in_game |= SETTINGS.iter().any(|setting| properties.has(setting));
```

**The same from code.** There is nothing to spawn: these are instructions for the
build, not for the running game. What a game *can* do in code is read what was made
(each version's mesh, texture size and `LodDistance`), as
[`lod-props` does](examples.md#a-tour-of-the-source-1), and build a `Lod` of its own from any
meshes ([A `Lod` in your own code](../lod.md#a-lod-in-your-own-code)).

**What the converter and the loader do.** The same path for all eight, all of it while
the game is built:

```text
Blender custom property
  → glTF "extras" of the object                      (the exporter)
  → Settings.of, clean          tools/lod.py         checked; laid over lod.toml and the defaults
  → expand                      tools/lod.py         one (triangles, texture, colours, distance) per version
  → automatic_lods, simplify_mesh  tools/gltf2scene.py  meshes simplified, textures made, _LOD objects added
  → properties_of               tools/gltf2scene.py  the setting itself is dropped
  → the scene file (.scn)                            only the results are in it
```

The loader (`parse` in `crates/bevy_ps2/src/scene.rs`) never sees a setting. It loads
the objects that came out, and `Scenes::apply_lods` makes the `Lod`s from their names
when the game runs.

**Console status** for all of them: the converter runs on the development machine; the
examples' drawing is built for the console, not run on one yet.

The object and file used in every "Example" below is one of the four urns of
`examples/lod-props/make-assets.py` (the `URNS` table quoted under
[Where settings go](#where-settings-go)) or the `Column` of
`examples/auto-lod/make-assets.py` (quoted under [the `_LOD` names](../lod.md#example)).

### The `LodLevels` property

#### What it does

How many coarser versions of the object the converter makes. Nothing is modelled by
hand ([In three steps](#in-three-steps)). A level the object already has by hand is not
made again. Keep it at 3 or fewer: the engine uses up to `_LOD3` today
([Limits](#limits)).

#### Value and default

| | |
|---|---|
| Value | A whole number: 0, 1, 2, 3 |
| Default | 0: no coarser versions (a model over its triangle budget is still cut down to it) |

#### Example

```text
UrnLevels    LodLevels = 2      two versions, though lod.toml says 1
UrnTop       LodLevels = 0      none, though lod.toml says 1
Column       LodLevels = 2      (auto-lod) Column_LOD1 is made by hand, so one is made
```

#### The same from code

Nothing to spawn ([see above](#the-converters-settings-as-blender-properties)). The
game sees the result as the number of meshes in the `Lod`; `lod-props` states what it
expects of `UrnLevels` and `UrnPlain` as (triangles, texture side, distance):

From `examples/lod-props/src/lib.rs`, lines 93-94:

```rust
const LEVELS: [(u32, u32, f32); 3] = [(600, 256, 0.0), (150, 64, 15.0), (38, 16, 30.0)];
const PLAIN: [(u32, u32, f32); 2] = [(600, 256, 0.0), (150, 128, 15.0)];
```

#### What the converter and the loader do

`expand` (`tools/lod.py`) makes the list of versions this long, filling the four lists
by their rules. `simplify_mesh` (`tools/gltf2scene.py`) leaves out the levels made by
hand, and stops early when a version would be no smaller than the one before.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnLevels`: 2 → 3 | A `UrnLevels_LOD3` appears: 9 triangles, 8x8, from 60 m (all by the rules: a quarter, half, twice). It is never shown: the urns go no further than 44 m | "the prop has seven objects ...", "LodLevels: ...", "LodTextures: ..." and "LodColours: ..." fail |
| `UrnTop`: the property taken out | It takes `lod.toml`'s 1: a `UrnTop_LOD1` appears, a quarter of the top version, with half its texture, from 15 m | "the prop has seven objects ...", "LodTopTriangles: ..." and "UrnPlain changes ...; UrnTop and UrnKept have no Lod" fail |
| `UrnPlain`: `"two"` (text) | The build prints `note: object 'UrnPlain': 'LodLevels' must be a number, left out`, and the urn keeps `lod.toml`'s 1 | alone it changes nothing the checks see (run with three other wrong values: [Try changing](#try-changing)) |
| `auto-lod`, `lod.toml`: 3 → 5 | The build makes `Statue_LOD4` (10 triangles, 16x16, from 60 m) and `Statue_LOD5` (4 triangles, 8x8, from 120 m) and prints `note: object 'Statue': the engine's Lod uses up to _LOD3 today; the versions after it are drawn as objects of their own`. In the game the two are drawn inside the statue all the time: 14 more triangles in every frame | "no _LOD object is drawn by itself" fails; 7 pass |

#### Used in

Every example in which `"LodLevels"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodLevels"` at `examples/auto-lod/make-assets.py` line 163 | 2 on `Column`, over the game's 3; one level is made by hand, so only `Column_LOD2` is made |
| [`city`](../city.md#the-city-example) | `"LodLevels"` in `examples/city/assets/props/PROP_Rotunda.glb` | Two versions of the round hall |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodLevels"` at `examples/lod-props/make-assets.py` line 33 | 0 on `UrnTop` and 2 on `UrnLevels`, both over the file's 1 |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"LodLevels"` at `examples/workflow/src/lib.rs` line 707 | Its test looks for the name in the engine's list |

### The `LodTopTriangles` property

#### What it does

The triangle budget of the object itself, the version seen up close. A model over it
is simplified to it; a model under it is left alone, and so is an object with any
version made by hand ([Versions made by hand](#versions-made-by-hand)).

#### Value and default

| | |
|---|---|
| Value | A number. Above 1 it is a count of triangles; up to 1.0 it is a share of the source (`0.5`: half); 0 is no limit |
| Default | 2,000; 1,000 for a file in `characters/`; 4,000 for a file in `levels/` |

#### Example

```text
UrnTop       LodTopTriangles = 1500      1,500 triangles, though lod.toml says 600
```

#### The same from code

Nothing to spawn. `lod-props` reads the result from the loaded mesh
(`Mesh::triangle_count`) and holds it to this:

From `examples/lod-props/src/lib.rs`, lines 92-92:

```rust
const TOP: [(u32, u32, f32); 1] = [(1500, 64, 0.0)];
```

#### What the converter and the loader do

`simplify_mesh` (`tools/gltf2scene.py`) asks `target` (`tools/lod.py`) for the count,
then `cached_simplify` cuts the mesh. An object of several materials has the budget
shared out among its parts by their size.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnTop`: 1500 → 0.5 (a share), with `LodTopTexture` 64 → 32 | 2,016 triangles (half of 4,032) and a 32x32 texture | "LodTopTriangles: ..." and "LodTopTexture: ..." fail |
| `UrnTop`: 1500 → 0 | All 4,032 triangles: 0 is no limit | "the prop has seven objects ...", "LodTopTriangles: ..." and "UrnPlain changes ...; UrnTop and UrnKept have no Lod" fail |
| `UrnPlain`: 9000, more than the urn has | All 4,032 triangles: a budget is never more than the object has (`target` in `tools/lod.py`) | one run with four values on `UrnPlain` (9000, 512, 2.0 and 0.0): "with no properties, UrnPlain ...", "NoAutoLod: ..." and "UrnPlain changes to its one coarser version and back ..." fail |
| `lod.toml`: 600 → 60 | `UrnLevels` and `UrnPlain` come out at 60 triangles (their coarser versions at 15 and 4): up close they are broken, angular shapes beside two round urns. `UrnTop` (its own 1,500) and `UrnKept` (`NoAutoLod`) do not change | "LodLevels: UrnLevels has two coarser versions ..." and "with no properties, UrnPlain is what lod.toml says ..." fail |

#### Used in

Every example in which `"LodTopTriangles"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodTopTriangles"` at `examples/auto-lod/assets/lod.toml` line 7 | In the file, for the whole game: 2,000, which cuts the statue from 20,160 |
| [`city`](../city.md#the-city-example) | `"LodTopTriangles"` in `examples/city/assets/props/PROP_Rotunda.glb` | The round hall keeps its triangles up close |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `"LodTopTriangles"` at `examples/draw-distance/assets/lod.toml` line 7 | 0: nothing is cut down |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodTopTriangles"` at `examples/lod-props/make-assets.py` line 33 | 1500 as a property of `UrnTop`, over the file's 600 |

### The `LodTopTexture` property

#### What it does

The largest size the object's texture may keep, for the version seen up close. A
larger texture is made smaller while the game is built.

#### Value and default

| | |
|---|---|
| Value | A whole number of pixels, a power of two (32, 64, 128, 256): the texture's longer side at most this; 0 for the converter's largest |
| Default | 0, which is 256 unless the converter was given `--max-size` |

#### Example

```text
UrnTop       LodTopTexture = 64      a 64x64 texture, 5 KB of video memory instead of 65 KB
```

#### The same from code

Nothing to spawn. The game can ask how large a loaded texture is; `lod-props` does, for
every version:

From `examples/lod-props/src/lib.rs`, lines 206-206:

```rust
            texture: part.texture.map_or((0, 0), |t| display.texture_size(t)),
```

#### What the converter and the loader do

`simplify_mesh` takes the value (or the converter's largest for 0) and asks `variant`
(both in `tools/gltf2scene.py`) for a copy of the material with a smaller texture;
`scaled_side` and `shrink_picture` (`tools/lod.py`) make the picture, from the full
source picture.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnTop`: 64 → 32 | A 32x32 texture (run together with `LodTopTriangles` 0.5) | "LodTopTexture: ..." fails |
| `UrnPlain`: 100, not a power of two | A 128x128 texture, larger than asked: a side goes down by a whole division from 256 (`scaled_side` in `tools/lod.py`). Use a power of two | "LodTopTexture: ..." and "with no properties, UrnPlain is what lod.toml says ..." fail (both because of the 128x128 texture) |
| `UrnPlain`: 512, the size of the picture in the file | Still 256x256: the picture is made 256 before this setting is looked at | one run with four values on `UrnPlain` (9000, 512, 2.0 and 0.0): "with no properties, UrnPlain ...", "NoAutoLod: ..." and "UrnPlain changes to its one coarser version and back ..." fail |
| Together with `LodLevels`: the coarser textures | They start from the top one: with 64 on top, the next would be 32, then 16 (`expand` halves from the top version's side) | seen in the run with `UrnTop`'s `LodLevels` taken out: `UrnTop_LOD1` is 32x32 |

#### Used in

Every example in which `"LodTopTexture"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodTopTexture"` at `examples/auto-lod/assets/lod.toml` line 8 | In the file, for the whole game: 256, which is also the default |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodTopTexture"` at `examples/lod-props/make-assets.py` line 33 | 64 as a property of `UrnTop`; the other urns keep 256 |

### The `LodTriangles` property

#### What it does

How many triangles each coarser version has: one number per version, as a share of the
top version or as a count. See [Choosing numbers](#choosing-numbers-for-the-ps2) for
why a quarter is the usual step.

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version. Up to 1.0 is a share of the top version; above 1 is a count |
| Default | `[0.25]`, and a list shorter than `LodLevels` goes on with a quarter of the entry before |

#### Example

```text
Column       LodLevels = 2
             LodTriangles = [0.25, 0.01]      (auto-lod) Column_LOD2 is 1% of 3,840: 38 triangles
```

No urn of `lod-props` sets it: they take the default quarter (599 → 149 → 37).

#### The same from code

Nothing to spawn. `auto-lod` states the column's expected versions as (triangles,
distance):

From `examples/auto-lod/src/lib.rs`, lines 60-62:

```rust
/// The column's top version and `_LOD1` are made by hand (3,840 and 128 triangles); its
/// `_LOD2` is a hundredth of the top version.
const COLUMN: [(u32, f32); 3] = [(3840, 0.0), (128, 10.0), (38, 20.0)];
```

#### What the converter and the loader do

`expand` fills the list; `simplify_mesh` turns each entry into a count with `target`,
counted from the top version, and one run of the simplifier makes all the versions of a
mesh.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnLevels`: add `"LodTriangles": [0.5, 100.0]` (a share, then a count) with `"LodDistances": [8.0, 20.0]` | `UrnLevels_LOD1` has 299 triangles (half of 599) and `UrnLevels_LOD2` 99 (the count) | "LodLevels: UrnLevels has two coarser versions ..." and "UrnLevels goes through its three versions ..." fail |
| `UrnPlain`: `2.0`, a count below the floor | `UrnPlain_LOD1` has 4 triangles, the floor | one run with four values on `UrnPlain` (9000, 512, 2.0 and 0.0): "with no properties, UrnPlain ...", "NoAutoLod: ..." and "UrnPlain changes to its one coarser version and back ..." fail |
| Without `LodLevels` (0) | Nothing: no version is made, so no entry is used (`expand` makes a list `LodLevels` long) | not run: read from the code |

#### Used in

Every example in which `"LodTriangles"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodTriangles"` at `examples/auto-lod/make-assets.py` line 163 | `[0.25, 0.01]` on `Column`; the file has `[0.25, 0.08, 0.02]` for the statue |
| [`city`](../city.md#the-city-example) | `"LodTriangles"` in `examples/city/assets/props/PROP_Rotunda.glb` | How many are left in each version of the hall |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodTriangles"` at `examples/lod-props/src/lib.rs` line 103 | Only as a name in the list of settings that must not reach the game; no urn sets it |

### The `LodTextures` property

#### What it does

How large the texture of each coarser version is: one number per version. A version
far away is a few dozen pixels on screen and needs few texels (pixels of a texture).

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: the longer side in pixels. 0: the top version's own texture |
| Default | Half the one before: 128, 64, 32 after a top texture of 256. This rule stops at 8 |

#### Example

```text
UrnLevels    LodLevels = 2
             LodTextures = [64, 16]      UrnLevels_LOD1 64x64, UrnLevels_LOD2 16x16
```

#### The same from code

Nothing to spawn. The engine's `Lod` does not swap textures, so a game that wants to
*show* a version's texture asks the scene for that object's mesh and takes its texture,
as `lod-props` does for its squares:

From `examples/lod-props/src/lib.rs`, lines 254-259:

```rust
            let object = if v.level == 0 {
                String::from(URNS[v.urn])
            } else {
                format!("{}_LOD{}", URNS[v.urn], v.level)
            };
            scenes.mesh_named(scene, &object).and_then(|m| m.texture)
```

#### What the converter and the loader do

`expand` fills the list. For each version `simplify_mesh` asks `variant` for a material
with a texture of that side and that many colours, or uses the top version's material
itself when the entry is 0. The new textures are written as `<file>.<n>.qoi` beside the
scene file and loaded with it.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnLevels`: `[64, 16]` → `[0]` | Both coarser versions keep the top 256x256 texture; the three squares look the same. `LodColours` is then ignored: 73 colours on screen in all three | "LodTextures: ..." and "LodColours: ..." fail |
| `UrnLevels`: `[64, 16]` → `[64, 2]` | `UrnLevels_LOD2`'s texture is 4x4: a value given outright may go down to 4 a side; only the halving rule stops at 8 | only "LodTextures: ..." fails (one run with `LodColours` `[32, 1]`) |
| The property taken out, `LodLevels` kept | Half each step: 128, then 64, as `UrnPlain_LOD1`'s 128x128 shows | not run as a change: it is `UrnPlain` |

#### Used in

Every example in which `"LodTextures"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodTextures"` at `examples/auto-lod/assets/lod.toml` line 14 | In the file: `[128, 64, 32]` for the statue's three versions |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodTextures"` at `examples/lod-props/make-assets.py` line 34 | `[64, 16]` as a property of `UrnLevels`; shown as squares and checked by size |

#### Limits and messages

- **Only the mesh is swapped today.** The smaller textures are written and loaded but
  not shown on the model, and cost video memory. Until that changes, `LodTextures` =
  `[0]` shares the top version's texture and pays nothing ([Limits](#limits)).
- It does nothing without [`LodLevels`](#the-lodlevels-property) above 0.

### The `LodColours` property

#### What it does

How many colours the texture of each coarser version keeps: one number per version.
Fewer colours make a far texture flatter on purpose, and its file smaller. It does not
save video memory yet, and today these textures are not shown on the model
([Choosing numbers](#choosing-numbers-for-the-ps2), [Limits](#limits)).

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: 2 to 255 colours. A number outside that is brought inside |
| Default | `[255]`, and a list shorter than `LodLevels` goes on with the same number |

#### Example

```text
UrnLevels    LodLevels = 2
             LodTextures = [64, 16]
             LodColours = [32, 4]      at most 32 colours, then at most 4
```

#### The same from code

Nothing to spawn, and nothing in the engine tells a game how many colours a texture
has. `lod-props` counts them on screen (`colours_in`, in
[its tour](examples.md#a-tour-of-the-source-1)) and holds them to this:

From `examples/lod-props/src/lib.rs`, lines 96-97:

```rust
/// `LodColours` of `UrnLevels`: the most colours its two coarser versions' textures keep.
const COLOURS: [usize; 2] = [32, 4];
```

#### What the converter and the loader do

`expand` brings each entry inside 2 to 255; `shrink_picture` (`tools/lod.py`) reduces
the already smaller picture to that many colours, without dithering.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnLevels`: `[32, 4]` → `[32, 16]` | The fourth square has more shades; the colours counted on screen go from 73, 32, 4 to 73, 32, 16 | only "LodColours: ..." fails |
| `UrnLevels`: `[32, 4]` → `[32, 1]` | The fourth square is two flat colours: 1 is brought up to 2. Counted on screen: 73, 32, 2 | only "LodTextures: ..." fails (one run with `LodColours` `[32, 1]`) |
| Together with `LodTextures` = `[0]` | No effect: a version that keeps the top texture keeps its colours too (73, 73, 73) | "LodTextures: ..." and "LodColours: ..." fail |

#### Used in

Every example in which `"LodColours"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodColours"` at `examples/auto-lod/assets/lod.toml` line 15 | In the file: `[255, 128, 32]` for the statue's three versions |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodColours"` at `examples/lod-props/make-assets.py` line 34 | `[32, 4]` as a property of `UrnLevels`; counted on screen by a check |

### The `LodDistances` property

#### What it does

From how far away each coarser version is shown: one distance per version, in metres
from the camera. The converter writes each as the
[`LodDistance`](../lod.md#the-loddistance-property) of the version it makes. A version made by
hand keeps its own. Give rising distances; a rule of thumb for the first is 4.3 times
the object's height ([Choosing numbers](#choosing-numbers-for-the-ps2)).

#### Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: metres |
| Default | `[15]`, and a list shorter than `LodLevels` goes on with twice the entry before: 30, 60 |

#### Example

```text
Column       LodLevels = 2
             LodDistances = [10.0, 20.0]      (auto-lod) the second entry is Column_LOD2's 20 m
```

No urn of `lod-props` sets it: their versions are shown from the default 15 and 30 m.

#### The same from code

The distances given to `.then`, one per version: see
[the `LodDistance` property](../lod.md#the-same-from-code-1), where the engine's line is quoted.

#### What the converter and the loader do

`expand` fills the list; `automatic_lods` writes entry `k` as the custom property
`LodDistance` of the new object `<name>_LOD<k>`. From there on it is an ordinary
property, read by `Scenes::apply_lods` when the game runs.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnLevels`: add `"LodDistances": [8.0, 20.0]` (with `LodTriangles`, as above) | The build prints `from 8 m` and `from 20 m` for the two versions, and the game switches there (a tenth past) | "LodLevels: UrnLevels has two coarser versions ..." and "UrnLevels goes through its three versions ..." fail |
| `UrnLevels`: add `"LodDistances": [30.0, 10.0]`, falling | The converter writes the distances as given, without a word. In the game `UrnLevels` never shows its first coarser version: it jumps from 599 triangles to 37 at 33 m and, coming back, keeps the 37 until 9 m (`level_at` in `crates/bevy_ps2/src/lod.rs`) | "LodLevels: UrnLevels has two coarser versions ..." and "UrnLevels goes through its three versions ..." fail |
| `UrnPlain`: `[-5.0]` | The build prints `note: object 'UrnPlain': 'LodDistances' must be a number or a list of numbers, left out`; the default 15 m stays | alone it changes nothing the checks see (the same run as the text for `LodLevels`) |
| `UrnPlain`: `0.0` (one number, not a list) | `UrnPlain_LOD1` is shown from 0 m: the urn is its coarser version from the first frame and never the top one. A single number is a list of one | one run with four values on `UrnPlain` (9000, 512, 2.0 and 0.0): "with no properties, UrnPlain ...", "NoAutoLod: ..." and "UrnPlain changes to its one coarser version and back ..." fail |

#### Used in

Every example in which `"LodDistances"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](examples.md#the-auto-lod-example) | `"LodDistances"` at `examples/auto-lod/make-assets.py` line 163 | `[10.0, 20.0]` on `Column`; the file has `[8, 16, 30]` for the statue |
| [`city`](../city.md#the-city-example) | `"LodDistances"` in `examples/city/assets/props/PROP_Rotunda.glb` | Where the hall's versions take over |
| [`lod-props`](examples.md#the-lod-props-example) | `"LodDistances"` at `examples/lod-props/src/lib.rs` line 106 | Only as a name in the list of settings that must not reach the game; no urn sets it |

### The `NoAutoLod` property

#### What it does

Switches the automatic levels of detail off for one object. The converter neither
cuts the object down to its triangle budget nor makes coarser versions of it.

#### Value and default

| | |
|---|---|
| Value | On or off (type **Boolean**). A number other than 0 is on; so is any text but `off`, `no`, `false`, `0` and none at all |
| Default | Off: the object follows the game's settings |

#### Example

```text
UrnKept      NoAutoLod = on      all 4,032 triangles, while its twin UrnPlain is cut to 599
```

#### The same from code

Nothing to spawn. `lod-props` holds the kept urn to its source:

From `examples/lod-props/src/lib.rs`, lines 87-95:

```rust
/// The triangles of the urn as the script makes it.
const SOURCE: u32 = 4032;
// ...
const KEPT: [(u32, u32, f32); 1] = [(SOURCE, 256, 0.0)];
```

#### What the converter and the loader do

`automatic_lods` (`tools/gltf2scene.py`) passes over the object before anything is
looked at: no simplifying, no `_LOD` objects, no line in the build's output.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `UrnKept`: `True` → `False` | It becomes `UrnPlain`'s twin again: 599 triangles and a `UrnKept_LOD1` of 149; an eighth column appears; triangles drawn up close fall from 6,747 to 3,314 | "the prop has seven objects ...", "NoAutoLod: ..." and "UrnPlain changes ...; UrnTop and UrnKept have no Lod" fail |
| `lod.toml`: `NoAutoLod = true` under `[default]` | Nothing automatic for any urn: 4 objects of 4,032 triangles each, one 256x256 texture, no `level of detail` line in the build. The other urns' own settings (`UrnTop`'s 1,500) are not looked at either. 16,145 triangles are drawn at every distance | 11 of the 12 fail; only "none of the settings is among an object's properties in the game" passes |
| On an object with versions made by hand | They are still used: they are ordinary objects, and `lods_from_names` does not know about the property | not run: read from the code |
| Together with `LodTopTexture` | The texture setting is not looked at; the texture is still made no larger than 256 (`convert_texture`) | the baseline: `UrnKept`'s texture is 256x256 from a 512x512 picture |

![The four urns up close with NoAutoLod off on the fourth: eight columns of numbers, and the fourth urn is one of 599 triangles](../images/lod/noautolod-off.png)
*`NoAutoLod` = off on `UrnKept`: it is cut to 599 triangles like its twin beside it,
and an eighth column, KEPT 1, appears. At this size the urn looks the same; the frame
draws 3,314 triangles instead of 6,747. In the example as it is (the picture under
"What it shows" of [`lod-props`](examples.md#the-lod-props-example)) it is on.*

#### Used in

Every example in which `"NoAutoLod"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`lod-props`](examples.md#the-lod-props-example) | `"NoAutoLod"` at `examples/lod-props/make-assets.py` line 36 | On for `UrnKept`, which keeps its 4,032 triangles beside a twin that is cut down |

#### Limits and messages

- The object's texture is still made no larger than the converter's limit, 256 a side.
- The build prints no `level of detail '<name>'` lines for the object, and nothing about
  the property.
- For a hero object that must keep every triangle, a higher
  [`LodTopTriangles`](#the-lodtoptriangles-property) with `LodLevels` kept is often the
  better choice: it still gets coarser versions for when it is far away.
