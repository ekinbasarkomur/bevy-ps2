# `LodColours`

Category: [Properties](README.md) › Levels of detail

## What it does

How many colours the texture of each coarser version keeps: one number per version.
Fewer colours make a far texture flatter on purpose, and its file smaller.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A number, or a list (type **Float Array**), one entry per version: 2 to 255 colours |
| Default | `[255]`, and a list shorter than `LodLevels` goes on with the same number |

## What it becomes in the game

The palettes of the coarser versions' textures.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodLevels = 2
LodColours = [255, 64]
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

No example shows this yet. [`auto-lod`](../examples/auto-lod.md) sets the same setting
for the whole game in its `assets/lod.toml` (`LodColours = [255, 128, 32]`), not as a
Blender property.

## Used in

Every example in which `"LodColours"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodColours"` at `examples/auto-lod/assets/lod.toml` line 15 |  |

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- It does not save video memory yet: every palette texture is stored at 8 bits a pixel,
  whatever its colours.
- The engine draws a coarser version with the top version's texture today, so these
  textures are written but not shown ([`LodTextures`](LodTextures.md)).
- It does nothing without [`LodLevels`](LodLevels.md) above 0. A number outside 2 to
  255 is brought inside.
- `note: object 'X': 'LodColours' must be a number or a list of numbers, left out`:
  the value is text, or has a number below 0 in it.
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
