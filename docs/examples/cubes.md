# `cubes`

Category: [Examples](README.md) › 3D and models

## What it shows

3D: lit cubes, a camera and a depth buffer, with text on top. A red cube stands in front
of a larger blue one that is drawn after it; the checks make sure the blue one does not
cover it.

## Picture

![The example cubes on screen](../images/examples/cubes.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc cubes --run` |
| In a browser | `./x web cubes --run` |
| On a console | `./x ps2 cubes --release --run` |
| Its checks | `./x pc cubes --test`, `./x web cubes --test`, `./x ps2 cubes --release --test` |

## Controls

None: it runs by itself.

## What it checks

10 checks (`./x pc cubes --test`); the program prints each with `ok` or `FAIL`:

- every box goes to the vector unit; the CPU adds only what crosses the edge
- a depth buffer was set up
- vertex work runs on the vector unit
- near cube: front face has its full colour
- near cube hides the cube drawn after it
- far cube shows beside the near one
- background beyond the cubes
- near cube has the expected size
- text is drawn over the 3D scene
- picture is identical to the reference

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 36 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 90 |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 159 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 60; `Camera3d` at line 55; `Light` at line 39 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 104 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 85 |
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

`examples/cubes/src/lib.rs`.

## See also

- Guide: [Performance: 3D](../performance.md#3d)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
