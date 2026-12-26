# Aim assist

Category: [Features](README.md) › Hits and aiming

## What it is

`Assist` helps a pad aim: a target near the middle of the screen draws the aim onto
itself, a share of the angle each frame, and the stick turns more slowly over it. It is
not a lock: the target is chosen anew each frame, and turned further away than its
cone, the aim is let go.

## Turn it on

Call [`Assist::help`](../reference.md#assist) once a frame with the eye, the yaw and
pitch the camera is told to have, and the points to aim at. It is a plain function that
keeps nothing and allocates nothing; a game that never calls it has none of its code.

## Smallest example

```rust
const ASSIST: Assist = Assist { cone: 0.12, pull: 6.0, slow: 0.6, reach: 40.0,
                                prefer: AssistPrefer::Centre };

fn aim(time: Res<Time>, level: Res<Level>, mut look: ResMut<Look>,
       enemies: Query<&GlobalTransform, With<Enemy>>) {
    let points = enemies.iter().map(|enemy| enemy.translation() + Vec3::Y * 1.2); // the chest
    let help = ASSIST.help(look.eye, look.yaw, look.pitch, points, Some(&level.0), time.delta_secs());
    look.yaw += help.turn.x;
    look.pitch += help.turn.y;
    look.stick_speed = TURN_SPEED * help.slow;
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `cone` | 0.12 | How far from the middle a target pulls: radians between the view and the line to it |
| `pull` | 6.0 | How quickly: this many times the frame's length of the angle left, each frame. Never past the target |
| `slow` | 0.6 | The stick's speed over a target, as a share of its usual speed |
| `reach` | 50.0 | The furthest a target pulls, metres |
| `prefer` | `AssistPrefer::Centre` | With several in the cone: the one nearest the middle, or `Nearest` in metres |
| `help.turn`, `help.slow`, `help.target` | | The answer: add to yaw and pitch, multiply the stick, which target |
| `FollowCamera::assist(..)` | | The same sum for a follow camera, in its own terms |

## Blender properties

None: this is set in code.

To mark targets in Blender instead of listing them, see
[Aim assist by property](aim-targets.md).

## Example program

- [`aim`](../examples/aim.md): the assist alone, five targets near and far, one behind
  a wall; switched on and off and between `Centre` and `Nearest`.
- [`targets`](../examples/targets.md): the assist while aiming and shooting.

## Used in

Every example in which `Assist`, `AssistPrefer`, `AssistHelp` or `FollowCamera` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Assist` at `examples/aim/src/lib.rs` line 76; `AssistPrefer` at line 81; `AssistHelp` at line 160 |  |
| [`aim-targets`](../examples/aim-targets.md) | `Assist` at `examples/aim-targets/src/lib.rs` line 55; `AssistPrefer` at line 60 |  |
| [`bumps`](../examples/bumps.md) | `FollowCamera` at `examples/bumps/src/lib.rs` line 116 |  |
| [`cameras`](../examples/cameras.md) | `FollowCamera` at `examples/cameras/src/lib.rs` line 223 |  |
| [`gleamway`](../examples/gleamway.md) | `FollowCamera` at `examples/gleamway/src/demo.rs` line 544 |  |
| [`hopper`](../examples/hopper.md) | `FollowCamera` at `examples/hopper/src/lib.rs` line 177 |  |
| [`motor`](../examples/motor.md) | `FollowCamera` at `examples/motor/src/lib.rs` line 334 |  |
| [`scene`](../examples/scene.md) | `FollowCamera` at `examples/scene/src/lib.rs` line 144 |  |
| [`targets`](../examples/targets.md) | `Assist` at `examples/targets/src/lib.rs` line 103; `AssistPrefer` at line 108; `AssistHelp` at line 175 |  |
| [`walker`](../examples/walker.md) | `FollowCamera` at `examples/walker/src/lib.rs` line 282 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Give it the angles the camera is told to have, not the way an eased view looks, or
  the pull goes past the target and swings back.
- Yaw is radians about the upright axis, 0 looking along −z, more turning left; pitch
  is radians above level.
- With a level, a target behind a wall does not pull: one ray to the best candidate,
  not one to every target.
- A `Swing::Free` follow camera gets no help before it aims.

## Guide and reference

- Guide: [Collision: Aim assist](../collision.md#aim-assist)
- Reference: [`Assist`](../reference.md#assist),
  [`AssistPrefer`](../reference.md#assistprefer), [`AssistHelp`](../reference.md#assisthelp),
  [`FollowCamera`](../reference.md#followcamera)
- Related features: [Aim assist by property](aim-targets.md),
  [Hit queries: shots and swings](hit-queries.md), [A camera that follows](follow-camera.md),
  [A first-person camera](first-person-camera.md)
