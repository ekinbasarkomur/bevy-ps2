# `targets`

Category: [Examples](README.md) › Hits and aiming

## What it shows

Hit queries: a crosshair that finds the first thing under it; shots that skip the shooter,
pass through a trigger and a friend and stop at a wall; a swing that hits the two crates
in front once each; aim assist.

## Picture

![The example targets on screen](../images/examples/targets.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc targets --run` |
| In a browser | `./x web targets --run` |
| On a console | `./x ps2 targets --release --run` |
| Its checks | `./x pc targets --test`, `./x web targets --test`, `./x ps2 targets --release --test` |

## Controls

Right stick: aim. L2 held: aim closer. R2 while aiming: fire. R2 otherwise: swing. In a
test and on a console a script plays the first seconds.

## What it checks

16 checks in a run on a PC (`./x pc targets --test`); the program prints each with `ok` or
`FAIL`:

- four shots were fired
- a shot at a target hits that target, at its near side
- a shot at a target hits that target, at its near side
- the targets shot were hit once each and turned red
- a shot at the target behind the wall passes the friend and the trigger and stops at the
  wall
- a shot into the sky meets nothing
- the shooter's own collider is met unless it is skipped
- the friend and the trigger were in the way of the shot at the wall
- colliders alone are found through the wall
- the swing hit the two crates in front, once each, and not the one behind
- the blade was in the crates on several frames
- the crosshair finds the floor when no target is under it
- hit queries were counted, and tested few colliders
- aim assist leaves a target outside its cone alone
- aim assist draws the aim onto a target inside its cone, without going past
- something was drawn

The source has 15 `.check(` calls: some run more than once, or only on some platforms.

## Uses

- **Features:** [Aim assist](../features/aim-assist.md), [Debugging tools](../features/debug-tools.md), [Hit queries: shots and swings](../features/hit-queries.md), [World to screen and screen to world](../features/screen-points.md), [Trigger zones](../features/triggers.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Assist`](../reference.md#assist),
  [`AssistHelp`](../reference.md#assisthelp), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collider`](../reference.md#collider),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`DebugDraw`](../reference.md#debugdraw), [`DebugPlugin`](../reference.md#debugplugin),
  [`Display`](../reference.md#display), [`FirstHit`](../reference.md#firsthit),
  [`FrameStats`](../reference.md#framestats), [`HitFilter`](../reference.md#hitfilter),
  [`HitOnce`](../reference.md#hitonce), [`HitStats`](../reference.md#hitstats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Overlaps`](../reference.md#overlaps),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Text`](../reference.md#text), [`View`](../reference.md#view). Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/targets/src/lib.rs`.

## See also

- Guide: [Hit queries: shots, aiming and
  swings](../collision.md#3b-hit-queries-shots-aiming-and-swings)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
