# `motor`

Category: [Examples](README.md) › Collision and movement

## What it shows

Movement by components: a player and a scripted walker are both moved only by
`MoveIntent`. They walk, run, jump and land (with messages counted), crouch under a beam,
turn to face the way they go, and the stick is read relative to the camera.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc motor --run` |
| In a browser | `./x web motor --run` |
| On a console | `./x ps2 motor --release --run` |
| Its checks | `./x pc motor --test`, `./x web motor --test`, `./x ps2 motor --release --test` |

## Controls

Left stick or d-pad: walk. R1 held: run. Right stick: swing the camera. Cross: jump.
Circle held: crouch. In a test and on a console a recording plays the first seconds.

## What it checks

16 checks in a run on a PC (`./x pc motor --test`); the program prints each with `ok` or
`FAIL`:

- moved by its MoveIntent alone, the player walks into the beam and is stopped
- crouched under the beam, it stays down when the intent no longer asks
- with run on it is Running, at its run speed
- up the stairs and held at the platform's far edge, which a message told once
- a jump asked for in one frame is made, taken from the intent and told
- it lands below the platform, and the landing says how hard
- with the camera swung round, up on the stick is away from the camera
- and it has turned to face the way it goes
- every part was checked
- Changed<CharacterState> showed the player's states once each, in order
- the patrol, by the same component, climbed its ramp, fell off the end and ran back
- it hopped once a lap and landed from each hop and each drop
- the hopper, asking every frame, jumps each time it lands and stays in its place
- a state changes when something begins, not every frame
- a Character without a MoveIntent is not moved and gets no state
- something was drawn

The source has 9 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/lib.rs` line 334 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 203 |
| [The character controller](../features/character-controller.md) | `Character` at `src/lib.rs` line 323; `CharacterShape` at line 324 |
| [Display options: PAL, NTSC and 16:9](../features/display-options.md) | `DisplaySettings` at `src/lib.rs` line 199 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/lib.rs` line 334 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 200 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 398 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 436; `GamepadButton` at line 449 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 314 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 276; `Camera3d` at line 341 |
| [Characters moved by intent](../features/move-intent.md) | `MoveIntent` at `src/lib.rs` line 321; `CharacterState` at line 182; `Character` at line 323 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/lib.rs` line 119; `self_play` at line 389 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 292 |
| [A second controller](../features/second-controller.md) | `Port` at `src/lib.rs` line 336 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 658 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 386 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character),
  [`CharacterShape`](../reference.md#charactershape),
  [`CharacterState`](../reference.md#characterstate),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FaceMovement`](../reference.md#facemovement),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats),
  [`HeldAtLedge`](../reference.md#heldatledge), [`Jumped`](../reference.md#jumped),
  [`Landed`](../reference.md#landed), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`MoveIntent`](../reference.md#moveintent),
  [`MoveRelativeTo`](../reference.md#moverelativeto), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/motor/src/lib.rs`.

## See also

- Guide: [Moving by intent](../collision.md#moving-by-intent-components)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
