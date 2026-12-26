# `LodTextures`

Category: [Properties](README.md) › Levels of detail

## What it does

How large the texture of each coarser version of the object is: one number per
version. A version far away is a few dozen pixels on screen and needs few texels.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: the longer side in pixels. 0: the top version's own texture |
| Default | Half the one before: 128, 64, 32 after a top texture of 256 |

## What it becomes in the game

Smaller textures, each with a copy of the object's material, written as
`<file>.<n>.qoi` beside the scene file.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodTextures = [128, 64]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

No example shows this yet. [`auto-lod`](../examples/auto-lod.md) sets the same setting
for the whole game in its `assets/lod.toml` (`LodTextures = [128, 64, 32]`), not as a
Blender property.

## Used in

Every example in which `"LodTextures"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodTextures"` at `examples/auto-lod/assets/lod.toml` line 14 |  |

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- **Only the mesh is swapped today.** The engine draws a coarser version with the top
  version's texture, so the smaller textures are written and loaded but not shown, and
  cost video memory. Until that changes, `LodTextures` = `[0]` shares the top version's
  texture and pays nothing.
- It does nothing without [`LodLevels`](LodLevels.md) above 0.
- A texture is never made smaller than 8 pixels a side.
- `note: object 'X': 'LodTextures' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
