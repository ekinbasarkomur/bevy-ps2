# `assets`

Category: [Examples](README.md) › Saving and files

## What it shows

A game's files: a model, a picture and a sound loaded by name while the program runs. The
same three calls work on every platform.

## Picture

![The example assets on screen](../images/examples/assets.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc assets --run` |
| In a browser | `./x web assets --run` |
| On a console | `./x ps2 assets --release --run` |
| Its checks | `./x pc assets --test`, `./x web assets --test`, `./x ps2 assets --release --test` |

## Controls

None: it runs by itself.

## What it checks

8 checks (`./x pc assets --test`); the program prints each with `ok` or `FAIL`:

- the model file loaded
- the picture file loaded
- the sound file loaded
- a missing file is an error
- the models are drawn
- leaves are textured green
- the trunk is textured brown
- sky around the trees

## Uses

- **Features:** [Assets by name](../features/assets.md), [3D meshes, a camera and a light](../features/meshes.md), [Sound effects](../features/sound-effects.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Audio`](../reference.md#audio),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/assets/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/assets/src/lib.rs`; `assets/` holds a tree as a model, its picture and a chime,
made by `make-assets.py`.

## See also

- Guide: [Assets and file names](../assets.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
