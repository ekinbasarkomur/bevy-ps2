# `sprites`

Category: [Examples](README.md) › 2D

## What it shows

Textures and text: sprites at several sizes, tints and opacities, and the built-in font.
The art is made in code, so the example needs no files.

## Picture

![The example sprites on screen](../images/examples/sprites.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sprites --run` |
| In a browser | `./x web sprites --run` |
| On a console | `./x ps2 sprites --release --run` |
| Its checks | `./x pc sprites --test`, `./x web sprites --test`, `./x ps2 sprites --release --test` |

## Controls

Left stick or d-pad: move the big gem, after the checks.

## What it checks

12 checks (`./x pc sprites --test`); the program prints each with `ok` or `FAIL`:

- everything is drawn
- background
- 1x gem: top-left face colour
- 1x gem: bottom-right face colour
- gem corners are transparent (panel shows through)
- 3x gem: scaled outline
- tint multiplies the texture colour
- checker: light then dark square
- region: a quarter of the checker, enlarged
- half-transparent sprite blends with what is behind it
- text is drawn
- picture is identical to the reference

## Uses

- **Features:** [Sprites](../features/sprites.md), [Text](../features/text.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Sprite`](../reference.md#sprite),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/sprites/src/lib.rs`.

## See also

- Guide: [The rules of 2D](../2d.md#the-rules-of-2d-in-one-place)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
