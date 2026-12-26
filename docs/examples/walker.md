# `walker`

Category: [Examples](README.md) › Collision and movement

## What it shows

A character and its camera for a game on foot: a capsule that crouches under a beam,
climbs stairs and is held at a high ledge; a camera that tilts, aims over the shoulder,
keeps out of walls and hides the character when a wall brings it into its head.

## Picture

![The example walker on screen](../images/examples/walker.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc walker --run` |
| In a browser | `./x web walker --run` |
| On a console | `./x ps2 walker --release --run` |
| Its checks | `./x pc walker --test`, `./x web walker --test`, `./x ps2 walker --release --test` |

## Controls

Left stick or d-pad: walk. R1 held: run. Right stick: look round and up and down. Cross:
jump. Circle held: crouch. L2 held: aim. In a test and on a console a recording plays the
first seconds.

## What it checks

15 checks in a run on a PC (`./x pc walker --test`); the program prints each with `ok` or
`FAIL`:

- a hidden box and what is under it are not drawn; shown, they are
- standing, the capsule is stopped by the beam at head height
- crouched under the beam, it stays down when ○ is let go
- past the beam it stands up
- up the stairs and held at the platform's far edge by the ledge guard
- pushed along the edge, it slides along it and stays up
- the right stick up tilts the camera down
- and down tilts it back
- L2 held brings the camera close, over the shoulder
- a jump off the edge is not held back
- backed into a wall, the camera comes into the head and the character is hidden
- walking away, the camera eases back out and the character is shown
- every part was checked
- the camera's ball was never in a wall
- something was drawn

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/lib.rs` line 282 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 182 |
| [The character controller](../features/character-controller.md) | `Character` at `src/lib.rs` line 260; `CharacterShape` at line 261; `.walk` at line 350 |
| [Display options: PAL, NTSC and 16:9](../features/display-options.md) | `DisplaySettings` at `src/lib.rs` line 178 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/lib.rs` line 282 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 179 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 323 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 341; `GamepadButton` at line 351 |
| [Hiding an entity and all under it](../features/hidden.md) | `Hidden` at `src/lib.rs` line 307 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 254 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 250; `Camera3d` at line 293 |
| [Characters moved by intent](../features/move-intent.md) | `Character` at `src/lib.rs` line 260 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/lib.rs` line 117; `self_play` at line 315 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 237; `SceneId` at line 141 |
| [A second controller](../features/second-controller.md) | `Port` at `src/lib.rs` line 284 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 570 |
| [Sweeps: things that move](../features/sweeps.md) | `.overlap_ball` at `src/lib.rs` line 479 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 312 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character),
  [`CharacterShape`](../reference.md#charactershape),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Hidden`](../reference.md#hidden),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/walker/src/lib.rs`.

## See also

- Guide: [A capsule, crouching and a ledge
  guard](../collision.md#a-capsule-crouching-and-a-ledge-guard), [Keeping it out of
  walls](../camera.md#2-keeping-it-out-of-walls)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
