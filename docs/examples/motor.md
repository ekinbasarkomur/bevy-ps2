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

- **Features:** [A camera that follows](../features/follow-camera.md), [A clock that steps one TV frame](../features/frame-clock.md), [Characters moved by intent](../features/move-intent.md)
- **Properties:** none: it reads no custom property from Blender.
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
