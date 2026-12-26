# `trial-bullet`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

The physics trial on `bullet-physics` 0.3.0, a Rust port of Bullet: the same yard of boxes
and balls as [`trial-own`](trial-own.md), with this engine behind it.

## Picture

![The example trial-bullet on screen](../images/examples/trial-bullet.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc trial-bullet --run` |
| In a browser | `./x web trial-bullet --run` |
| On a console | `./x ps2 trial-bullet --release --run` |
| Its checks | `./x pc trial-bullet --test`, `./x web trial-bullet --test`, `./x ps2 trial-bullet --release --test` |

## Controls

The same as [`trial-own`](trial-own.md).

## What it checks

12 checks (`./x pc trial-bullet --test`); the program prints each with `ok` or `FAIL`:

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

Four at each of 10, 25 and 50 bodies (`./x pc trial-bullet --test`).

## Uses

| Feature or property | Where in this example |
|---|---|
| [Colliders and layers](../features/colliders.md) | `Shape` at `src/lib.rs` line 50 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Light`](../reference.md#light), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `physics-trial`,
  `bullet-physics`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2 (see the guide).

## Files

`examples/trial-bullet/src/lib.rs` is the engine behind the game; the game is
`crates/physics-trial`.

## See also

- Guide: [The physics trial](../physics-trial.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
