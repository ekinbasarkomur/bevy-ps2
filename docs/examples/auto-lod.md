# `auto-lod`

Category: [Examples](README.md) › 3D and models

## What it shows

Automatic levels of detail: a statue of 20,160 triangles, cut by the converter to 2,000
triangles and three coarser versions with smaller textures, and a column whose version
made by hand is kept. Both slide away from the camera and back, switching at their
distances.

## Picture

![The example auto-lod on screen](../images/examples/auto-lod.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc auto-lod --run` |
| In a browser | `./x web auto-lod --run` |
| On a console | `./x ps2 auto-lod --release --run` |
| Its checks | `./x pc auto-lod --test`, `./x web auto-lod --test`, `./x ps2 auto-lod --release --test` |

## Controls

None: it runs by itself.

## What it checks

8 checks (`./x pc auto-lod --test`); the program prints each with `ok` or `FAIL`:

- the statue has a top version and three automatic ones, at their targets and distances
- the column keeps its versions made by hand and gets one automatic version
- no _LOD object is drawn by itself
- the statue's version follows its distance
- the statue went through every version, each way once
- the column's version follows its distance, each way once
- fewer triangles are drawn the farther it is
- it is back up close at the end

## Uses

- **Features:** [Automatic levels of detail](../features/automatic-lod.md), [A clock that steps one TV frame](../features/frame-clock.md), [Level of detail by distance](../features/lod.md)
- **Properties:** [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../properties/LOD-names.md), [`LodDistance`](../properties/LodDistance.md), [`LodDistances`](../properties/LodDistances.md), [`LodLevels`](../properties/LodLevels.md), [`LodTriangles`](../properties/LodTriangles.md), [`PROP_<Name>` collections](../properties/PROP.md)
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Lod`](../reference.md#lod),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 2 files in `examples/auto-lod/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/auto-lod/src/lib.rs`; `assets/` holds `lod.toml` (the converter's settings) and
the statue and column, made by `make-assets.py`.

## See also

- Guide: [Automatic levels of detail](../lod.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
