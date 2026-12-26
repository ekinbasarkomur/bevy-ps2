# `<name>_LOD1`, `_LOD2`, `_LOD3` object names

Category: [Properties](README.md) › Naming conventions

## What it does

An object named after another one with `_LOD1`, `_LOD2` or `_LOD3` at the end is a
coarser version of it: the same thing with fewer triangles, shown instead from further
away. `Rock_LOD1` belongs to `Rock`.

## Where to put it in Blender

It is the name of a **mesh object**, in the same collection as the fine object, at the
same place and with the same parent. Use one material, the same one on all versions.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](../images/blender/collections.png)

## Value and default

| | |
|---|---|
| Value | The fine object's exact name, then `_LOD` and 1, 2 or 3 |
| Default | No such objects: the object is always drawn as it is. The distance of each version is its [`LodDistance`](LodDistance.md) property |

## What it becomes in the game

A level of the [`Lod`](../reference.md#lod) on the fine object's entity, once the game
runs the system [`lods_from_names`](../reference.md#lods_from_names). The `_LOD`
objects' entities stay but are no longer drawn. See
[Level of detail by distance](../features/lod.md); the converter can write these
objects for you ([Automatic levels of detail](../features/automatic-lod.md)).

## Example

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

## Shown by

- [`extras`](../examples/extras.md): `Rock`, `Rock_LOD1` and `Rock_LOD2` in `PROP_Rock`,
  made by hand in Blender; a rock slides away and its mesh switches.
- [`auto-lod`](../examples/auto-lod.md): `Column_LOD1` beside `Column` made by hand in its
  script; the converter adds `Column_LOD2` and all the versions of `Statue`.

## Used in

Every example in which `"_LOD` or `lods_from_names` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"_LOD` at `examples/auto-lod/src/lib.rs` line 282; `lods_from_names` at line 95 |  |
| [`extras`](../examples/extras.md) | `"_LOD` at `examples/extras/src/lib.rs` line 776; `lods_from_names` at line 191 |  |

## Limits and messages

- Without `lods_from_names` (or `Scenes::apply_lods`) every version is drawn, one on
  top of another.
- Only `_LOD1` to `_LOD3` are used. The converter says so when it makes more:
  `note: object 'X': the engine's Lod uses up to _LOD3 today; the versions after it are
  drawn as objects of their own`
- The levels must follow on: the engine stops at the first one that is missing, so a
  `Rock_LOD2` without a `Rock_LOD1` is not used.
- Only the mesh is swapped: colour, texture and material stay the fine object's. An
  object with several materials is left as it is. Not for boned meshes.
- The guides: [Level of detail](../BLENDER.md#level-of-detail) and
  [More for models](../models.md#2-level-of-detail).
