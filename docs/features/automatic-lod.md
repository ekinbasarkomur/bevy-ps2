# Automatic levels of detail

Category: [Features](README.md) › Levels of detail

## What it is

Give the converter a high-detail model and it makes the console's versions while the
game is built: a top version cut down to a triangle budget, with its texture no larger
than 256x256, and as many coarser versions as you ask for. The result is what you
would have made by hand in Blender, so the game uses it as any other
[level of detail](lod.md).

## Turn it on

A model over its budget gets its top version cut down without any setting. For coarser
versions, say how many in the file `assets/lod.toml`, or as custom properties of one
object. In the game, add the system `lods_from_names`. A model under its budget, with
no `LodLevels`, comes out byte for byte as before.

## Smallest example

```toml
# assets/lod.toml
[default]
LodLevels = 3
```

```rust
// in the game
app.add_systems(Update, bevy_ps2::lods_from_names);
```

## Settings and defaults

Each setting has the same name in `assets/lod.toml` and as a custom property.

| Setting | Default | What it is |
|---|---|---|
| `LodTopTriangles` | 2,000; 1,000 for `characters/`; 4,000 for `levels/` | The top version's triangle budget, per object |
| `LodTopTexture` | 0 (the converter's largest, 256) | The top version's texture: its longer side at most this |
| `LodLevels` | 0 (none) | How many coarser versions after the top one |
| `LodTriangles` | a quarter of the one before | Each coarser version's triangles, a share or a count |
| `LodTextures` | half the one before | Each coarser version's texture side; 0 shares the top one's |
| `LodColours` | 255 | Each coarser version's texture colours |
| `LodDistances` | 15 m, then twice the one before | From how far each coarser version is shown |
| `NoAutoLod` | off | Nothing automatic for this object |

## Blender properties

- [`LodLevels`](../properties/LodLevels.md), [`LodTopTriangles`](../properties/LodTopTriangles.md),
  [`LodTopTexture`](../properties/LodTopTexture.md), [`LodTriangles`](../properties/LodTriangles.md),
  [`LodTextures`](../properties/LodTextures.md), [`LodColours`](../properties/LodColours.md),
  [`LodDistances`](../properties/LodDistances.md): the settings, for one object.
- [`NoAutoLod`](../properties/NoAutoLod.md): leave this object alone.
- [`LodDistance`](../properties/LodDistance.md): what the converter writes on each
  version it makes.

## Example program

- [`auto-lod`](../examples/auto-lod.md): a statue of 20,160 triangles cut to 2,000 and
  three coarser versions, and a column whose version made by hand is kept.

## Used in

Every example in which `"LodLevels"` or `file:assets/lod.toml` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `"LodLevels"` at `examples/auto-lod/make-assets.py` line 163; the file `examples/auto-lod/assets/lod.toml` |  |

## Cost and limits

- Console status: the converter runs on the development machine; the example's
  drawing is **built for the console, not run on one yet**.
- The engine's `Lod` takes four meshes: keep `LodLevels` at 3 or fewer for now.
- Only the mesh is swapped. The smaller textures are written but not shown yet, and
  cost video memory: `LodTextures = [0]` avoids that.
- About 23 bytes a triangle in the scene file and in memory. Versions made by hand win.
- Not for objects of several materials, nor boned meshes, beyond the top version.

## Guide and reference

- Guide: [Automatic levels of detail: In three steps](../lod.md#in-three-steps),
  [The settings](../lod.md#the-settings), [Limits](../lod.md#limits)
- Reference: [`Lod`](../reference.md#lod),
  [`lods_from_names`](../reference.md#lods_from_names)
- Related features: [Level of detail by distance](lod.md),
  [Scenes from Blender](scenes-from-blender.md)
