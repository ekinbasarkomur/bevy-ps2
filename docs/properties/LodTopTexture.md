# `LodTopTexture`

Category: [Properties](README.md) › Levels of detail

## What it does

The largest size the object's texture may keep, for the version seen up close. A
larger texture is made smaller while the game is built.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A whole number of pixels, a power of two (32, 64, 128, 256): the texture's longer side at most this; 0 for the converter's largest |
| Default | 0, which is 256 unless the converter was given `--max-size` |

## What it becomes in the game

A smaller texture for the object's material, written beside the scene file.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodTopTexture = 128
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

No example shows this yet. [`auto-lod`](../examples/auto-lod.md) sets the same setting
for the whole game in its `assets/lod.toml` (`LodTopTexture = 256`), not as a
Blender property.

## Used in

Every example in which `"LodTopTexture"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodTopTexture"` at `examples/auto-lod/assets/lod.toml` line 8 |  |

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- A 256x256 texture takes 65 KB of video memory, a 128x128 one 17 KB, a 64x64 one 5 KB.
- It cannot make a texture larger than the converter's own limit, nor than the picture
  is.
- `note: object 'X': 'LodTopTexture' must be a number, left out`: the value is text, or
  below 0.
- The report line shows what came out: `top      2,000 triangles (target 2,000)  texture
  256x256 ...`
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
