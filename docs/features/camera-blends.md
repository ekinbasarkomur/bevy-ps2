# Several cameras and glides between them

Category: [Features](README.md) › Cameras

## What it is

With more than one `Camera3d`, the picture is drawn from the one with the highest
`CameraPriority`: change a number to cut to the camera over the door and back. Give a
camera a `CameraBlend` and the view glides to it when it takes over, instead of
cutting: place, direction, field of view and the near and far distances all move over.

## Turn it on

Insert a [`CameraPriority`](../reference.md#camerapriority) on a camera to choose it,
and a [`CameraBlend`](../reference.md#camerablend) on the camera the view should glide
*to*. The blend's job is there only in a game with a `CameraBlend` or a `CameraShake`.

## Smallest example

```rust
commands.spawn((
    Camera3d { fov_degrees: 40.0, ..Camera3d::default() },
    FixedCamera::new(player),
    CameraBlend::new(1.5).ease(Ease::CubicInOut), // seconds; the curve is optional
    Transform::from_xyz(-8.0, 5.0, -8.0),
));

// Go to the camera over the door ...
commands.entity(door_camera).insert(CameraPriority(1));
// ... and back.
commands.entity(door_camera).insert(CameraPriority(0));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `CameraPriority(number)` | 0 without one | The camera with the highest number draws the picture; among equals, the one made first |
| `CameraBlend::new(seconds)` | | How long the glide to this camera takes |
| `ease` | `Ease::QuadraticInOut` | The curve of the glide; `.ease(ease)` sets another |

## Blender properties

None: this is set in code.

A level from Blender brings a camera of its own: remove its `Camera3d` or give your
camera a `CameraPriority` above 0.

## Example program

- [`cameras`](../examples/cameras.md): four cameras, a glide from one to another.
- [`gleamway`](../examples/gleamway.md): priorities and a blend in a whole game.

## Used in

Every example in which `CameraPriority`, `CameraBlend` or `Ease` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `CameraPriority` at `examples/cameras/src/lib.rs` line 333; `CameraBlend` at line 233 |  |
| [`debugs`](../examples/debugs.md) | `CameraPriority` at `examples/debugs/src/script.rs` line 248 |  |
| [`gleamway`](../examples/gleamway.md) | `CameraPriority` at `examples/gleamway/src/demo.rs` line 545; `CameraBlend` at `examples/gleamway/src/world.rs` line 361; `Ease` at line 425 |  |
| [`tweens`](../examples/tweens.md) | `Ease` at `examples/tweens/src/lib.rs` line 59 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- One look at each camera a frame, after transforms have been passed down.
- Cameras that are not in use still follow, watch and slide. Both cameras keep moving
  while a blend runs.
- A curve that overshoots (`Ease::BackOut`) makes the camera overshoot.
- One picture: split screen is not built.

## Guide and reference

- Guide: [Cameras: 7. Several cameras, and gliding between them](../camera.md#7-several-cameras-and-gliding-between-them)
- Reference: [`CameraPriority`](../reference.md#camerapriority),
  [`CameraBlend`](../reference.md#camerablend), [`Ease`](../reference.md#ease)
- Related features: [Fixed cameras and cameras on a rail](fixed-and-rail-cameras.md),
  [A camera that follows](follow-camera.md), [Camera shake](camera-shake.md),
  [Tweens](tweens.md)
