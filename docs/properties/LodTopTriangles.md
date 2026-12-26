# `LodTopTriangles`

Category: [Properties](README.md) › Levels of detail

## What it does

The triangle budget of the object itself, the version seen up close. A model over it
is simplified to it while the game is built; a model under it is left alone.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | A number. Above 1 it is a count of triangles; up to 1.0 it is a share of the source (`0.5`: half); 0 is no limit |
| Default | 2,000; 1,000 for a file in `characters/`; 4,000 for a file in `levels/` |

## What it becomes in the game

A simpler mesh for the object: fewer triangles, the same name, place and material.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
LodTopTriangles = 1500
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

No example shows this yet. [`auto-lod`](../examples/auto-lod.md) sets the same setting
for the whole game in its `assets/lod.toml` (`LodTopTriangles = 2000`), not as a
Blender property.

## Used in

Every example in which `"LodTopTriangles"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodTopTriangles"` at `examples/auto-lod/assets/lod.toml` line 7 |  |

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- An object with any version made by hand (`Rock_LOD1` beside `Rock`) is not cut down.
  The build says `warning: Column: 3,840 triangles, over the budget of 2,000; not
  simplified, as it has versions made by hand`
- `warning: Statue: 2,300 triangles, over its target of 2,000`: the simplifier stopped
  more than a tenth over, rather than tear a seam or an open edge.
- `note: object 'X': 'LodTopTriangles' must be a number, left out`: the value is text, or
  below 0.
- A version is never cut below 4 triangles.
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
