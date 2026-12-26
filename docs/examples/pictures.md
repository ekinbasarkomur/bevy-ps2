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

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/hills.qoi` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 40 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 117 |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 169 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 121 |
| [Sprites](../features/sprites.md) | `Sprite` at `src/lib.rs` line 82 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 107 |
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
