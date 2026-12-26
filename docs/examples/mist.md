# `mist`

Category: [Examples](README.md) › Effects and lighting

## What it shows

Fog by distance and a moving texture: posts receding into mist that joins the sky's
horizon, a beacon the fog leaves alone, and a pond whose texture slides.

## Picture

![The example mist on screen](../images/examples/mist.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc mist --run` |
| In a browser | `./x web mist --run` |
| On a console | `./x ps2 mist --release --run` |
| Its checks | `./x pc mist --test`, `./x web mist --test`, `./x ps2 mist --release --test` |

## Controls

None: it runs by itself.

## What it checks

17 checks (`./x pc mist --test`); the program prints each with `ok` or `FAIL`:

- without fog every post has the same colour, and it is not the mist's
- posts nearer than the fog's start look as they do without it
- each post further into the fog is nearer the fog's colour
- a post in the fog is its own colour and the fog's, mixed by its distance
- a post beyond the fog's end is the fog's colour and nothing else
- the ground beyond the fog's end is the fog's colour too
- and so is the sky at the horizon: the two join
- the ground at the camera's feet, cut on the CPU, is as it was
- a mesh with NoFog keeps its colour at any distance
- the sky is not fogged
- a shadow beyond the fog's end has gone with the ground it lay on
- a texture moved by its speed stays within one turn
- moved by its speed, the texture started over at least twice and kept moving
- a sixteenth of a turn across moves the picture one texel, past a whole turn too
- a quarter turn down moves it four rows, and a whole turn is no move at all
- an offset written as a quarter turn backwards is kept as three quarters
- the rest of the pond moved with it

## Uses

| Feature or property | Where in this example |
|---|---|
| [Baked light](../features/baked-light.md) | `.unlit` at `src/lib.rs` line 144 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 110 |
| [Blob shadows](../features/blob-shadows.md) | `BlobShadow` at `src/lib.rs` line 155 |
| [Coloured lights for what moves](../features/coloured-lights.md) | `Ambient` at `src/lib.rs` line 114 |
| [Fog by distance](../features/fog.md) | `Fog` at `src/lib.rs` line 233; `NoFog` at line 166 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 277 |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 497 |
| [Materials](../features/materials.md) | `.textured` at `src/lib.rs` line 193; `.unlit` at line 144 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 143; `Camera3d` at line 124 |
| [Textures that move](../features/moving-textures.md) | `UvScroll` at `src/lib.rs` line 200 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 281 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 85 |
| [A sky](../features/sky.md) | `Sky` at `src/lib.rs` line 112 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 206 |
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`BlobShadow`](../reference.md#blobshadow), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`Fog`](../reference.md#fog),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`NoFog`](../reference.md#nofog), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sky`](../reference.md#sky), [`Text`](../reference.md#text),
  [`UvScroll`](../reference.md#uvscroll). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/mist/src/lib.rs`.

## See also

- Guide: [Fog](../effects.md#fog)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
