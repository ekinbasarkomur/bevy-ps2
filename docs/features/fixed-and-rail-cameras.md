# Fixed cameras and cameras on a rail

Category: [Features](README.md) › Cameras

## What it is

A `FixedCamera` stays where its `Transform` puts it and turns to look at its target: a
camera in a corner that watches. A `RailCamera` moves along a line through a few
points, to the place on the line nearest its target, and looks at it: a corridor, a
street seen from the side, a boss room.

## Turn it on

Put a [`FixedCamera`](../reference.md#fixedcamera) or a
[`RailCamera`](../reference.md#railcamera) on the camera's entity. A game without them
has no code for them: each costs nothing unless used.

## Smallest example

```rust
// In a corner, watching the player:
commands.spawn((
    Camera3d { fov_degrees: 40.0, ..Camera3d::default() },
    FixedCamera::new(player),
    Transform::from_xyz(-8.0, 5.0, -8.0),
));

// On a rail through three points:
let rail = [
    Vec3::new(-10.0, 5.0, -9.0),
    Vec3::new(0.0, 6.0, -11.0),
    Vec3::new(10.0, 5.0, -9.0),
];
commands.spawn((
    Camera3d::default(),
    RailCamera::new(player, &rail),
    Transform::from_translation(rail[0]),
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `FixedCamera::new(target)` | | Whom it watches |
| `look_height` (both) | 1 | It looks at a point this far above the target's origin |
| `RailCamera::new(target, &points)` | | A rail through these points in order |
| `speed` (rail) | 5 | How quickly it goes to its place on the rail, as the follow camera's; 0 is no easing |
| `RailCamera::POINTS` | 8 | The most points a rail holds; more are left out |
| `points()`, `nearest(point)` | | The rail; the place on it nearest to a point |

## Blender properties

None: this is set in code.

## Example program

- [`cameras`](../examples/cameras.md): a camera that watches from a corner and one that
  slides along three points.
- [`gleamway`](../examples/gleamway.md): a fixed camera in a whole game.

## Used in

Every example in which `FixedCamera` or `RailCamera` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `FixedCamera` at `examples/cameras/src/lib.rs` line 250; `RailCamera` at line 260 |  |
| [`gleamway`](../examples/gleamway.md) | `FixedCamera` at `examples/gleamway/src/world.rs` line 424 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Next to nothing a frame; nothing is allocated.
- A rail holds eight points at most.
- A camera that neither moves nor turns needs neither: a `Camera3d` with a
  `Transform::from_xyz(..).looking_at(..)` is one.
- Cameras that are not in use still watch and slide, so they are in place when their
  turn comes.

## Guide and reference

- Guide: [Cameras: 3. A fixed camera](../camera.md#3-a-fixed-camera),
  [4. A camera on a rail](../camera.md#4-a-camera-on-a-rail)
- Reference: [`FixedCamera`](../reference.md#fixedcamera),
  [`RailCamera`](../reference.md#railcamera), [`Camera3d`](../reference.md#camera3d)
- Related features: [A camera that follows](follow-camera.md),
  [Several cameras and glides between them](camera-blends.md),
  [3D meshes, a camera and a light](meshes.md)
