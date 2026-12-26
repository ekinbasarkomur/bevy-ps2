# `stress`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A 3D load test: a grid of turning cubes or balls, and where each frame's time went, on
screen and once a second on the output.

## Picture

![The example stress on screen](../images/examples/stress.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc stress --run` |
| In a browser | `./x web stress --run` |
| On a console | `./x ps2 stress --release --run` |
| Its checks | `./x pc stress --test`, `./x web stress --test`, `./x ps2 stress --release --test` |

## Controls

D-pad up and down: more or fewer meshes (16 to 256). Cross: cubes or balls. Triangle: move
the camera in, so that part of the grid leaves the view. In a test and on a console a
script plays the first seconds.

## What it checks

5 checks (`./x pc stress --test`); the program prints each with `ok` or `FAIL`:

- 16 cubes: every mesh and every triangle is counted
- 64 cubes likewise
- 36 balls likewise
- with all of the grid in view nothing is skipped or cut on the main CPU
- with the camera moved in, meshes outside the view are skipped

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 85 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 126 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 126; `GamepadButton` at line 159 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 202; `Camera3d` at line 108 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 127 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 324 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 119 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/stress/src/lib.rs`.

## See also

- Guide: [Measure first](../performance.md#measure-first)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
