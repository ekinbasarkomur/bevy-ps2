# `LodDistances`

Category: [Properties](README.md) › Levels of detail

## What it does

From how far away each coarser version of the object is shown: one distance per
version, in metres from the camera.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: metres |
| Default | `[15]`, and a list shorter than `LodLevels` goes on with twice the entry before: 30, 60 |

## What it becomes in the game

The [`LodDistance`](LodDistance.md) property the converter writes on each object
`<name>_LOD1`, `<name>_LOD2`, ..., which the game reads when it sets up the object's `Lod`.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodDistances = [10, 20]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

- [`auto-lod`](../examples/auto-lod.md): `LodDistances` = `[10.0, 20.0]` on the object
  `Column`. The second entry is the distance of `Column_LOD2`, which the converter makes.

## Used in

Every example in which `"LodDistances"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodDistances"` at `examples/auto-lod/make-assets.py` line 163 |  |

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- It does nothing without [`LodLevels`](LodLevels.md) above 0. A version made by hand
  keeps its own `LodDistance`.
- Give rising distances: the engine's `Lod` wants them in rising order.
- A switch happens 10% beyond the distance and the switch back 10% inside it, so
  nothing flickers at the edge.
- A rule of thumb: start the first switch at about 4.3 times the object's height.
- `note: object 'X': 'LodDistances' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
