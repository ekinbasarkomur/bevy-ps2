# A camera that follows

Category: [Features](README.md) › Cameras

## What it is

A third-person camera: behind and above its target, looking at it, easing after it as
it moves. The right stick can swing and tilt it, it can aim over the shoulder, and
given the level it comes forward rather than look through a wall.

## Turn it on

Put a [`FollowCamera`](../reference.md#followcamera) on the camera's entity and tell it
whom to follow. There is no system to write. A game without one has no code for it: it
costs nothing unless used.

## Smallest example

```rust
use bevy_ps2::{Camera3d, FollowCamera};

let player = commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 0.0))).id();
commands.spawn((
    Camera3d::default(),
    FollowCamera::new(player),          // 7 m behind, 3.5 m above
    Transform::from_xyz(0.0, 3.5, 7.0), // where it starts
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `distance`, `height` | 7, 3.5 | Metres behind and above; `.at(distance, height)` |
| `look_height`, `look_ahead` | 1, 0 | The point it looks at: above the target's origin, and in front of it |
| `speed` | 5 | The share of the gap it closes each second; 0 is no easing |
| `swing` | `Swing::Free` | Which side it stands on: `Free`, `Behind` (cars), `Fixed` |
| `stick` | `None` | The controller whose right stick swings it; `.stick(Port::ONE)` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `tilt_speed` | 0 | `.tilt(speed)`: the stick tilts it too, within `pitch_limits` (−0.35 to 1.2) |
| `walls` | `None` | `.walls(level)`: the level whose collision it stays out of |
| `margin` | 0.3 | Metres it stops in front of a wall |
| `radius` | 0 | `.ball(radius)`: sweep a ball rather than a line against walls |
| `aim`, `aim_distance`, `shoulder` | 0, 2, 0.5 | Aiming over the shoulder: set `aim` to 1 while the button is held |
| `spring` | `false` | `.spring()`: ease with a critically damped spring |

## Blender properties

None: this is set in code.

## Example program

- [`cameras`](../examples/cameras.md): follows a character and comes forward rather
  than look through a wall.
- [`walker`](../examples/walker.md): tilts, aims over the shoulder, keeps a ball's
  width out of walls, eases with a spring.
- [`motor`](../examples/motor.md): the player's stick read relative to it.

## Used in

Every example in which `FollowCamera` or `Swing` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `FollowCamera` at `examples/bumps/src/lib.rs` line 116 |  |
| [`cameras`](../examples/cameras.md) | `FollowCamera` at `examples/cameras/src/lib.rs` line 223; `Swing` at line 225 |  |
| [`gleamway`](../examples/gleamway.md) | `FollowCamera` at `examples/gleamway/src/demo.rs` line 544; `Swing` at `examples/gleamway/src/world.rs` line 347 |  |
| [`hopper`](../examples/hopper.md) | `FollowCamera` at `examples/hopper/src/lib.rs` line 177; `Swing` at line 179 |  |
| [`motor`](../examples/motor.md) | `FollowCamera` at `examples/motor/src/lib.rs` line 334 |  |
| [`scene`](../examples/scene.md) | `FollowCamera` at `examples/scene/src/lib.rs` line 144 |  |
| [`walker`](../examples/walker.md) | `FollowCamera` at `examples/walker/src/lib.rs` line 282 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A few dozen multiplications a frame; with `walls`, one ray a frame, or a sweep with
  a `ball` (two while it aims).
- It minds the level only, not `Collider`s. Coming forward is a cut, not a glide.
- The camera moves after `Update`: a system in `Update` sees last frame's camera.
- A target that is a child of something else is followed where it was drawn last frame.
- With a spring, work out "forwards" for walking from its `yaw`, not its `Transform`
  (`MoveRelativeTo` does that).

## Guide and reference

- Guide: [Cameras: 1. A camera that follows](../camera.md#1-a-camera-that-follows),
  [2. Keeping it out of walls](../camera.md#2-keeping-it-out-of-walls)
- Reference: [`FollowCamera`](../reference.md#followcamera), [`Swing`](../reference.md#swing)
- Related features: [Fixed cameras and cameras on a rail](fixed-and-rail-cameras.md),
  [Camera shake](camera-shake.md), [Characters moved by intent](move-intent.md),
  [Hiding an entity and all under it](hidden.md), [Aim assist](aim-assist.md)
