# `LodLevels`

Category: [Properties](README.md) › Levels of detail

## What it does

How many coarser versions of the object the converter makes while the game is built.
Each is a simpler mesh, shown from further away. Nothing is modelled by hand.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A whole number: 0, 1, 2, 3 |
| Default | 0: no coarser versions (a model over its triangle budget is still cut down to it) |

## What it becomes in the game

Objects named `<name>_LOD1`, `<name>_LOD2`, ... in the scene file, beside the object and
with a `LodDistance` each: exactly what [versions made by hand](LOD-names.md) are.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodLevels = 3
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

- [`auto-lod`](../examples/auto-lod.md): `LodLevels` = 2 on the object `Column`, over the
  game's own 3 in `assets/lod.toml`. `Column_LOD1` is made by hand, so the converter
  makes only `Column_LOD2`.

## Used in

Every example in which `"LodLevels"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodLevels"` at `examples/auto-lod/make-assets.py` line 163 |  |

## Limits and messages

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
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
