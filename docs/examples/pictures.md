# `pictures`

Category: [Examples](README.md) › 2D

## What it shows

Pictures loaded from QOI files while the program runs, and one picture built into the
program, which needs no file access at all.

## Picture

![The example pictures on screen](../images/examples/pictures.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc pictures --run` |
| In a browser | `./x web pictures --run` |
| On a console | `./x ps2 pictures --release --run` |
| Its checks | `./x pc pictures --test`, `./x web pictures --test`, `./x ps2 pictures --release --test` |

## Controls

None: it runs by itself.

## What it checks

11 checks (`./x pc pictures --test`); the program prints each with `ok` or `FAIL`:

- three picture files loaded
- pictures keep their own sizes
- a missing file is an error
- a file that is not a picture is an error
- everything is drawn
- hills: top-left sky colour
- hills: bottom-right hill colour
- hills: no padding shows outside the picture
- built-in lantern: cord colour
- built-in lantern: transparent corner
- picture is identical to the reference

## Uses

- **Features:** [Sprites](../features/sprites.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Image`](../reference.md#image),
  [`ImageError`](../reference.md#imageerror), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/pictures/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/pictures/src/lib.rs`; `assets/` holds three pictures, drawn by `make-assets.py`.

## See also

- Guide: [How a game finds its files](../assets.md#how-a-game-finds-its-files)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
