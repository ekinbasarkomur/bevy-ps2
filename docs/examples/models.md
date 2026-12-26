# `models`

Category: [Examples](README.md) › 3D and models

## What it shows

Richer 3D: smooth shading, a texture wrapped around a ball, and a mesh built from
differently coloured parts. The texture is made in code.

## Picture

![The example models on screen](../images/examples/models.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc models --run` |
| In a browser | `./x web models --run` |
| On a console | `./x ps2 models --release --run` |
| Its checks | `./x pc models --test`, `./x web models --test`, `./x ps2 models --release --test` |

## Controls

None: it runs by itself.

## What it checks

7 checks (`./x pc models --test`); the program prints each with `ok` or `FAIL`:

- triangles are drawn
- flat ball is drawn in its colour
- smooth ball is drawn in its colour
- smooth shading blends between faces
- textured ball shows the picture's bands
- merged mesh keeps each part's colour
- background between the models

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 31 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 117 |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 191 |
| [Materials](../features/materials.md) | `.textured` at `src/lib.rs` line 103 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 91; `Camera3d` at line 86; `Light` at line 33 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 130 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 112 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Light`](../reference.md#light), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/models/src/lib.rs`.

## See also

- Guide: [Performance: 3D](../performance.md#3d)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
