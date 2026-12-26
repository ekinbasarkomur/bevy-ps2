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

4 checks (`./x pc debugs --test`); the program prints each with `ok` or `FAIL`:

- the level was drawn
- `name` (a name worked out as it runs)
- and SELECT + down again ends it
- after all that the picture is the level's own

## Uses

- **Features:** [Colliders and layers](../features/colliders.md), [Debugging tools](../features/debug-tools.md), [Frame counters](../features/frame-counters.md), [Trigger zones](../features/triggers.md)
- **Properties:** none: it reads no custom property from Blender.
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
