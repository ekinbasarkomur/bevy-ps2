# `NoAutoLod`

Category: [Properties](README.md) › Levels of detail

## What it does

Switches the automatic levels of detail off for one object. The converter neither
cuts the object down to its triangle budget nor makes coarser versions of it.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. The same name can go in the game's `assets/lod.toml`, for every model
or for one kind; the object's property wins over the file.

## Value and default

| | |
|---|---|
| Value | On or off (type **Boolean**). Any value but 0, off or empty text counts as on |
| Default | Off: the object follows the game's settings |

## What it becomes in the game

The object exactly as it was exported.
It is a setting for the converter, not a component: it is not in the entity's
`Properties`. See [Automatic levels of detail](../features/automatic-lod.md) and
[Level of detail by distance](../features/lod.md).

## Example

In Blender, on the object `Statue`:

```text
NoAutoLod = on
```

In Rust nothing changes; the game asks for levels of detail with one line:

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Shown by

No example shows this yet.

## Used in

Every example in which `"NoAutoLod"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

**None.** No example's code or assets have it.

## Limits and messages

- Console status: the converter runs on the development machine; the drawing of
  `examples/auto-lod` has not been run on a console yet.
- Versions made by hand (`<name>_LOD1` beside it) are still used: they are ordinary
  objects.
- The object's texture is still made no larger than the converter's limit, 256 a side.
- The build prints no `level of detail '<name>'` lines for the object, and nothing about
  the property.
- For a hero object that must keep every triangle, a higher
  [`LodTopTriangles`](LodTopTriangles.md) with `LodLevels` kept is often the better choice.
- The guide: [Automatic levels of detail: the settings](../lod.md#the-settings) and
  [what the build prints](../lod.md#what-the-build-prints).
