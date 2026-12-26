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

11 checks in a run on a PC (`./x pc fog --test`); the program prints each with `ok` or
`FAIL`:

- without fog every block's front has the same colour, near or far
- the fog from 45 to 95 metres: blocks nearer than its start look as without it
- the fog from 45 to 95 metres: each block further into it is nearer its colour
- the fog from 45 to 95 metres: a block in it is its own colour and the fog's, mixed by
  its distance
- the fog from 45 to 95 metres: a block beyond its end is its colour and nothing else
- the fog from 10 to 40 metres: blocks nearer than its start look as without it
- the fog from 10 to 40 metres: each block further into it is nearer its colour
- the fog from 10 to 40 metres: a block in it is its own colour and the fog's, mixed by
  its distance
- the fog from 10 to 40 metres: a block beyond its end is its colour and nothing else
- with the fog taken out, every block is as it was before
- under coloured lights: a block before the fog is not its colour, one in it is mixed, one
  beyond is its colour

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Baked light](../features/baked-light.md) | `.unlit` at `src/lib.rs` line 116 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 78 |
| [Coloured lights for what moves](../features/coloured-lights.md) | `Ambient` at `src/lib.rs` line 148 |
| [Fog by distance](../features/fog.md) | `Fog` at `src/lib.rs` line 136 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 259 |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 329 |
| [Materials](../features/materials.md) | `.unlit` at `src/lib.rs` line 116 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 115; `Camera3d` at line 95 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 260 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 70 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 131 |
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
