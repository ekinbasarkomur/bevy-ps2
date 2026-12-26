# `sweeps`

Category: [Examples](README.md) › Collision and movement

## What it shows

Collision for things that move: a ball bounced round a small level and a capsule that
walks into a step and slides along a beam, each swept so that it never passes through. The
work the questions were is on screen.

## Picture

![The example sweeps on screen](../images/examples/sweeps.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sweeps --run` |
| In a browser | `./x web sweeps --run` |
| On a console | `./x ps2 sweeps --release --run` |
| Its checks | `./x pc sweeps --test`, `./x web sweeps --test`, `./x ps2 sweeps --release --test` |

## Controls

Left stick or d-pad: walk the capsule. In a test and on a console a script plays the first
seconds.

## What it checks

12 checks (`./x pc sweeps --test`); the program prints each with `ok` or `FAIL`:

- the ball bounced round the level and never went into it
- the walker was held by the step and by the beam, and never went into anything
- the walker slid along the beam and ended against it, its feet where they were
- the questions were counted
- a ball sent at the wall stops a radius short of it, facing back
- a ball 100 m in one move does not pass through the walls
- a capsule meets the step with its bottom; a ball at its middle passes over
- a crouched capsule standing up under the beam meets its underside
- under the beam there is room to crouch but not to stand
- the nearest surface to a point beside the pillar is the pillar's face
- with another cell size the answers are the same
- something was drawn

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 156 |
| [Debugging tools](../features/debug-tools.md) | `DebugPlugin` at `src/lib.rs` line 164; `DebugDraw` at line 370 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 281 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 283 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 121 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 206; `Camera3d` at line 231 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 291 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 407 |
| [Sweeps: things that move](../features/sweeps.md) | `.sweep_ball` at `src/lib.rs` line 259; `.sweep_capsule` at line 318; `.overlap_ball` at line 274; `SweepHit` at line 149 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 240 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`CollisionStats`](../reference.md#collisionstats), [`Color`](../reference.md#color),
  [`DebugDraw`](../reference.md#debugdraw), [`DebugPlugin`](../reference.md#debugplugin),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SweepHit`](../reference.md#sweephit), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/sweeps/src/lib.rs`.

## See also

- Guide: [Sweeps: things that move](../collision.md#2b-sweeps-things-that-move)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
