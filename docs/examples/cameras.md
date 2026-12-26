# `cameras`

Category: [Examples](README.md) › Cameras

## What it shows

Every kind of camera the engine has: one that follows a character and stays out of a wall,
one that watches from a corner, one on a rail, first person; a glide from one to another,
a shake, a marker over the character's head and a ray from the screen onto the ground.

## Picture

![The example cameras on screen](../images/examples/cameras.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc cameras --run` |
| In a browser | `./x web cameras --run` |
| On a console | `./x ps2 cameras --release --run` |
| Its checks | `./x pc cameras --test`, `./x web cameras --test`, `./x ps2 cameras --release --test` |

## Controls

Left stick or d-pad: walk. Right stick: look round. Triangle: the next camera. Cross:
shake. In a test and on a console a script plays the first seconds.

## What it checks

20 checks in a run on a PC (`./x pc cameras --test`); the program prints each with `ok` or
`FAIL`:

- the follow camera keeps its distance and height in the open
- without priorities the first camera is the one in use
- the character walked behind the wall
- the camera came forward to this side of the wall
- nothing was ever between the camera and the character
- the rail camera is at the place on its rail nearest the character
- a marker put on the hat is on the hat on screen
- the ray through the marker passes through the hat
- a pick ray finds a known spot of the ground
- the right stick swings the follow camera round the character
- and turns the first-person camera
- a blend starts from the camera the view is leaving
- on the way the view is between the two, field of view and all
- the blend ends on the fixed camera
- the fixed camera has turned to the character
- a shaken camera's picture moves at once
- the shake moves the picture, no further than it may, and not the camera
- the shake has faded and the view is the camera's again
- the camera in use is the one with the highest priority
- something was drawn

The source has 5 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/lib.rs` line 223 |
| [Baked light](../features/baked-light.md) | `.unlit` at `src/lib.rs` line 207 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 149 |
| [Several cameras and glides between them](../features/camera-blends.md) | `CameraPriority` at `src/lib.rs` line 333; `CameraBlend` at line 233 |
| [Camera shake](../features/camera-shake.md) | `CameraShake` at `src/lib.rs` line 239 |
| [The character controller](../features/character-controller.md) | `Character` at `src/lib.rs` line 211; `.walk` at line 393 |
| [A first-person camera](../features/first-person-camera.md) | `FirstPerson` at `src/lib.rs` line 270 |
| [Fixed cameras and cameras on a rail](../features/fixed-and-rail-cameras.md) | `FixedCamera` at `src/lib.rs` line 250; `RailCamera` at line 260 |
| [Fixed steps](../features/fixed-steps.md) | `Fixed` at `src/lib.rs` line 225 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/lib.rs` line 223; `Swing` at line 225 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 306 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 307; `GamepadButton` at line 324 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 200 |
| [Materials](../features/materials.md) | `.unlit` at `src/lib.rs` line 207 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 196; `Camera3d` at line 228 |
| [Characters moved by intent](../features/move-intent.md) | `Character` at `src/lib.rs` line 211 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 285 |
| [Rays](../features/rays.md) | `.ray` at `src/lib.rs` line 589 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/lib.rs` line 316; `self_play` at line 313 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 185; `SceneId` at line 97 |
| [World to screen and screen to world](../features/screen-points.md) | `.world_to_screen` at `src/lib.rs` line 418; `.screen_to_ray` at line 576; `View` at line 355 |
| [A second controller](../features/second-controller.md) | `Port` at `src/lib.rs` line 226 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 659 |
| [Sweeps: things that move](../features/sweeps.md) | `.nearest` at `src/lib.rs` line 530 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 293 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`CameraBlend`](../reference.md#camerablend),
  [`CameraPriority`](../reference.md#camerapriority),
  [`CameraShake`](../reference.md#camerashake), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`FirstPerson`](../reference.md#firstperson),
  [`FixedCamera`](../reference.md#fixedcamera),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`RailCamera`](../reference.md#railcamera),
  [`Recording`](../reference.md#recording), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Swing`](../reference.md#swing),
  [`Text`](../reference.md#text), [`View`](../reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/cameras/src/lib.rs`.

## See also

- Guide: [Cameras](../camera.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
