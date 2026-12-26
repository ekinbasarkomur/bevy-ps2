# Level of detail by distance

Category: [Features](README.md) › Levels of detail

## What it is

A thing far away covers few pixels, so it can be drawn with fewer triangles. A `Lod`
beside a `Mesh3d` names up to three coarser meshes and the distance from which each is
shown, and the engine swaps the mesh as the camera moves.

## Turn it on

Add the [`Lod`](../reference.md#lod) component in code, or let the system
[`lods_from_names`](../reference.md#lods_from_names) make it from the names of a
Blender scene's objects. The plugin does not add that system: a game adds it. The
choosing is a job enlisted when the first `Lod` appears: it costs nothing unless used.

## Smallest example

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

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Lod::new(finest)` | | Starts with the mesh shown up close |
| `.then(mesh, distance)` | none | A coarser mesh, shown from `distance` metres on; up to three, in rising order |
| `hysteresis` | 0.1 | How far past a distance the switch happens, as a share of it: with 20 m, coarser from 22 m, finer again inside 18 m |
| `level()` | 0 | The mesh showing now; 0 is the finest |
| `LodDistance` on `_LOD1`, `_LOD2`, `_LOD3` | 20, 40, 60 m | The distance of a version named in Blender |

## Blender properties

- [Level of detail names](../properties/LOD-names.md): `Rock_LOD1` beside `Rock`.
- [`LodDistance`](../properties/LodDistance.md): from how far a version is shown.

## Example program

- [`extras`](../examples/extras.md): a rock that changes to coarser meshes at 12 and
  24 metres, from its objects' names.
- [`auto-lod`](../examples/auto-lod.md): versions made by the converter, switched the
  same way.

## Used in

Every example in which `Lod` or `lods_from_names` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `Lod` at `examples/auto-lod/src/lib.rs` line 154; `lods_from_names` at line 95 |  |
| [`extras`](../examples/extras.md) | `Lod` at `examples/extras/src/lib.rs` line 422; `lods_from_names` at line 191 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Four meshes at most (`Lod::LEVELS`), the finest included.
- Only the mesh is swapped: colour, texture and material stay the fine object's.
- By name it works for objects with one material each; others are left as they are,
  all versions drawn. Not for boned meshes.
- The distance is from the camera of the frame before to the entity's origin.
- It does not combine with `Instances`. A `Billboard` as the last step is the game's
  to write.
- `FrameStats::lod_reduced` counts the entities showing a coarser mesh.

## Guide and reference

- Guide: [More for models: 2. Level of detail](../models.md#2-level-of-detail),
  [From Blender to the PS2: Level of detail](../BLENDER.md#level-of-detail)
- Reference: [`Lod`](../reference.md#lod),
  [`lods_from_names`](../reference.md#lods_from_names), [`Scenes`](../reference.md#scenes)
- Related features: [Automatic levels of detail](automatic-lod.md),
  [Billboards](billboards.md), [Many copies of one mesh](instances.md)
