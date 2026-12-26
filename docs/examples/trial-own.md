# `trial-own`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

The physics trial on the project's own prototype engine: a walled yard of boxes and balls,
a larger ball to roll through them, and what a physics step costs.

## Picture

![The example trial-own on screen](../images/examples/trial-own.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc trial-own --run` |
| In a browser | `./x web trial-own --run` |
| On a console | `./x ps2 trial-own --release --run` |
| Its checks | `./x pc trial-own --test`, `./x web trial-own --test`, `./x ps2 trial-own --release --test` |

## Controls

Left stick or d-pad: roll the ball. Cross: jump. L1 and R1: fewer or more bodies (10, 25,
50, 100). START: build the scene again. Left alone it tests itself, then plays by itself;
touching the controller takes over.

## What it checks

12 checks (`./x pc trial-own --test`); the program prints each with `ok` or `FAIL`:

- 10 bodies: no body below the ground
- 10 bodies: no body outside the walls
- 10 bodies: no body above where it started
- 10 bodies: no huge coordinate
- 25 bodies: no body below the ground
- 25 bodies: no body outside the walls
- 25 bodies: no body above where it started
- 25 bodies: no huge coordinate
- 50 bodies: no body below the ground
- 50 bodies: no body outside the walls
- 50 bodies: no body above where it started
- 50 bodies: no huge coordinate

Four at each of 10, 25 and 50 bodies (`./x pc trial-own --test`).

## Uses

- **Features:** none of the features' pages names this example.
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Light`](../reference.md#light), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `physics-trial`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2 (see the guide).

## Files

`examples/trial-own/src/lib.rs` only says which engine; the game is `crates/physics-trial`.

## See also

- Guide: [The physics trial](../physics-trial.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
