# `LodDistance`

Category: [Properties](README.md) › Levels of detail

## What it does

Says from how far away a coarser version of an object is shown. It goes on the coarser
version, the object named `<name>_LOD1`, `_LOD2` or `_LOD3`, not on the fine one.

## Where to put it in Blender

On a **mesh object named [`<name>_LOD1` to `_LOD3`](LOD-names.md)**: Object tab → Custom
Properties → New. The converter writes it by itself on the versions it makes
([`LodDistances`](LodDistances.md)).

![The Custom Properties panel of an object named Rock_LOD1, with LodDistance 12.000](../images/blender/properties-lod.png)

## Value and default

| | |
|---|---|
| Value | A number: metres from the camera to the object's origin |
| Default | 20 for `_LOD1`, 40 for `_LOD2`, 60 for `_LOD3` |

## What it becomes in the game

A distance of the [`Lod`](../reference.md#lod) on the fine object's entity, when the
game runs [`lods_from_names`](../reference.md#lods_from_names) (or calls
`Scenes::apply_lods`). Unlike the converter's `Lod...` settings it is read while the
game runs, and it is in the `_LOD` entity's `Properties`. See
[Level of detail by distance](../features/lod.md) and
[Automatic levels of detail](../features/automatic-lod.md).

## Example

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

## Shown by

- [`extras`](../examples/extras.md): `Rock_LOD1` (12.0) and `Rock_LOD2` (24.0) in
  `PROP_Rock`, set by hand in Blender.
- [`auto-lod`](../examples/auto-lod.md): `Column_LOD1` has 10.0 by hand; the converter
  writes the property on `Column_LOD2` and on the statue's three versions.

## Used in

Every example in which `"LodDistance"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodDistance"` at `examples/auto-lod/make-assets.py` line 165 |  |
| [`extras`](../examples/extras.md) | `"LodDistance"` in `examples/extras/assets/props/PROP_Rock.glb` |  |

## Limits and messages

- Console status: built for the console, not run on one yet.
- The value must be a number: text is passed over and the default is used.
- Nothing happens without `lods_from_names`: all versions are then drawn, one on top of
  another.
- A switch to a coarser mesh happens 10% beyond the distance and the switch back 10%
  inside it (`Lod::hysteresis`): with 20 m, coarser from 22 m, finer again inside 18 m.
- The distance is measured from the camera of the frame before.
- The converter prints each automatic version's distance at the end of its line:
  `_LOD1      500 triangles (target 500)  texture 128x128       13,892 bytes  from 15 m`
- The guides: [Level of detail](../BLENDER.md#level-of-detail) and
  [More for models](../models.md#2-level-of-detail).
