# `debugs`

Category: [Examples](README.md) › Time, display and debugging

## What it shows

The debugging tools: lines, boxes, balls, a grid and labels drawn over a level, colliders
and triggers shown, the frame time overlay, a camera to fly round with, pause, single
frames and slow motion.

## Picture

![The example debugs on screen](../images/examples/debugs.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc debugs --run` |
| In a browser | `./x web debugs --run` |
| On a console | `./x ps2 debugs --release --run` |
| Its checks | `./x pc debugs --test`, `./x web debugs --test`, `./x ps2 debugs --release --test` |

## Controls

SELECT + L1 + R1: the overlay. SELECT + L1 + Square: colliders. SELECT + L2 + R2: the fly
camera (left stick moves, right stick looks, L1 and R1 down and up, R2 faster). SELECT +
START: pause. SELECT + d-pad right: one frame. SELECT + d-pad down: slow motion. In a test
and on a console a recording plays the first seconds.

## What it checks

41 checks in a run on a PC (`./x pc debugs --test`); the program prints each with `ok` or
`FAIL`:

- an idle debugger draws nothing
- a line is on the pixels between its ends
- a box has its edges
- a ball is three circles
- a cross and a dot are where they were put
- a grid has a line every step, and a ray ends in a dot
- a label is written over its point
- 2D lines are on the pixels they name
- by default a line shows through what is in front of it
- everything asked for was drawn, and nothing left out
- what was drawn is gone the frame after
- with the depth test a line behind a wall is hidden
- and lines in the open and on the ground still show
- more lines than there is room for: the rest is left out and counted
- colliders are shown: a box and a ball
- a trigger is shown in another colour
- the level's collision is shown: the wall's triangles
- with nothing asked for the picture is the level's own
- two buttons of the three do not open the overlay
- SELECT + L1 + R1 opens the overlay, inside the safe area
- it has a bar for each part of the frame, and the budget line
- the bars stand for the times in FrameStats
- its counts are the engine's: triangles, meshes, memory, entities
- and they are written out
- the same buttons close it, and the picture is the level's own again
- SELECT + L2 + R2: the fly camera takes over from where the picture was
- while it flies the game's clock is stopped
- the left stick flies it the way it looks
- the right stick turns it
- R1 lifts it, and R2 makes it faster
- the game underneath did not move, and its camera was left alone
- the same buttons hand back: the fly camera is gone and the game goes on
- SELECT + START stops the game's clock, and the real one goes on
- three presses of SELECT + right are exactly three frames
- a step of five frames from code is exactly five
- SELECT + START lets the clock run again
- in slow motion the game's clock runs at a quarter of the real one
- and at its own speed again afterwards
- SELECT + down is slow motion too
- and SELECT + down again ends it
- after all that the picture is the level's own

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 94 |
| [Several cameras and glides between them](../features/camera-blends.md) | `CameraPriority` at `src/script.rs` line 248 |
| [Colliders and layers](../features/colliders.md) | `Collider` at `src/lib.rs` line 148 |
| [Debugging tools](../features/debug-tools.md) | `DebugPlugin` at `src/script.rs` line 143; `DebugDraw` at line 156; `DebugOverlay` at line 243; `FlyCamera` at line 139; `DebugTime` at line 175 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 86 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 184 |
| [The controller](../features/gamepad.md) | `GamepadButton` at `src/script.rs` line 88 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 142 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 138; `Camera3d` at line 163 |
| [Rays](../features/rays.md) | `.ray` at `src/script.rs` line 163 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/script.rs` line 92; `self_play` at `src/lib.rs` line 185 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 131 |
| [World to screen and screen to world](../features/screen-points.md) | `.world_to_screen` at `src/script.rs` line 268; `View` at line 241 |
| [A second controller](../features/second-controller.md) | `Port` at `src/script.rs` line 214 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 190 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`CameraPriority`](../reference.md#camerapriority),
  [`ClearColor`](../reference.md#clearcolor), [`Collider`](../reference.md#collider),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`DebugDraw`](../reference.md#debugdraw),
  [`DebugOverlay`](../reference.md#debugoverlay),
  [`DebugPlugin`](../reference.md#debugplugin), [`DebugTime`](../reference.md#debugtime),
  [`Display`](../reference.md#display), [`FlyCamera`](../reference.md#flycamera),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Recording`](../reference.md#recording), [`Scenes`](../reference.md#scenes),
  [`View`](../reference.md#view). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/debugs/src/lib.rs`, and `script.rs` beside it: the recording and the checks.

## See also

- Guide: [Debugging a running game](../debugging.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
