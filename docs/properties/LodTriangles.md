# `LodTriangles`

Category: [Properties](README.md) › Levels of detail

## What it does

How many triangles each coarser version of the object has: one number per version, as
a share of the top version or as a count.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version. Up to 1.0 is a share of the top version; above 1 is a count |
| Default | `[0.25]`, and a list shorter than `LodLevels` goes on with a quarter of the entry before |

## What it becomes in the game

The meshes of the objects `<name>_LOD1`, `<name>_LOD2`, ...: simpler each time.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodTriangles = [0.25, 0.08]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

- [`auto-lod`](../examples/auto-lod.md): `LodTriangles` = `[0.25, 0.01]` on the object
  `Column` (3,840 triangles). Its second entry gives `Column_LOD2` its 38 triangles.

## Used in

Every example in which `"LodTriangles"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodTriangles"` at `examples/auto-lod/make-assets.py` line 163 |  |

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- It does nothing without [`LodLevels`](LodLevels.md) above 0.
- A version is never cut below 4 triangles.
- `warning: Statue_LOD3: 52 triangles, over its target of 40`: the simplifier stopped
  more than a tenth over the target. Usually harmless.
- `note: object 'X': 'LodTriangles' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- A quarter at twice the distance is a good step: an object twice as far covers a
  quarter of the pixels.
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
