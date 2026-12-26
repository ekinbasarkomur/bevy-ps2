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

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `Assist` at `src/lib.rs` line 103; `AssistPrefer` at line 108; `AssistHelp` at line 175 |
| [Aim assist by property](../features/aim-targets.md) | `Assist` at `src/lib.rs` line 103 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 187 |
| [Colliders and layers](../features/colliders.md) | `Collider` at `src/lib.rs` line 254; `Overlaps` at line 460 |
| [Debugging tools](../features/debug-tools.md) | `DebugPlugin` at `src/lib.rs` line 199; `DebugDraw` at line 593 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 347 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 348; `GamepadButton` at line 392 |
| [Hit queries: shots and swings](../features/hit-queries.md) | `HitFilter` at `src/lib.rs` line 467; `FirstHit` at line 159; `HitOnce` at line 168 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 207 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 242; `Camera3d` at line 300 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 311 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 353 |
| [World to screen and screen to world](../features/screen-points.md) | `.screen_to_ray` at `src/lib.rs` line 492; `View` at line 458 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 618 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 320 |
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
