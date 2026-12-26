# `fog`

Category: [Examples](README.md) › Effects and lighting

## What it shows

Fog by distance over a world-sized view: nine blocks out to 100 metres in a fog from 45 to
95 metres, then a thick one from 10 to 40 in another colour, then none, then under
coloured lights. Each block's colour is checked against the graphics chip's mix.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc fog --run` |
| In a browser | `./x web fog --run` |
| On a console | `./x ps2 fog --release --run` |
| Its checks | `./x pc fog --test`, `./x web fog --test`, `./x ps2 fog --release --test` |

## Controls

Nothing to steer: the show plays by itself.

## What it checks

7 checks (`./x pc fog --test`); the program prints each with `ok` or `FAIL`:

- `&alloc::format!("{name}: blocks nearer than its start look as without it")` (a name
  worked out as it runs)
- `&alloc::format!("{name}: each block further into it is nearer its colour")` (a name
  worked out as it runs)
- `&alloc::format!(
            "{name}: a block in it is its own colour and the fo` (a name worked out as it
runs)
- `&alloc::format!("{name}: a block beyond its end is its colour and nothing else")` (a
  name worked out as it runs)
- without fog every block's front has the same colour, near or far
- with the fog taken out, every block is as it was before
- under coloured lights: a block before the fog is not its colour, one in it is mixed, one
  beyond is its colour

## Uses

- **Features:** [Coloured lights for what moves](../features/coloured-lights.md), [Fog by distance](../features/fog.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`Fog`](../reference.md#fog), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet; the checksum it prints is the software model's.

## Files

`examples/fog/src/lib.rs`.

## See also

- Guide: [Fog](../effects.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
