# A first-person camera

Category: [Features](README.md) › Cameras

## What it is

`FirstPerson` turns its entity to a yaw and a pitch, which a controller's right stick
changes: looking around through the character's eyes. Where the camera is stays the
game's; the simplest way is to make it a child of the player, at the height of the
eyes.

## Turn it on

Put a [`FirstPerson`](../reference.md#firstperson) on the camera's entity and name a
controller. A game without one has no code for it: it costs nothing unless used.

## Smallest example

```rust
commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 5.0))).with_child((
    Camera3d { near: 0.3, ..Camera3d::default() },
    FirstPerson::new(Port::ONE),
    Transform::from_xyz(0.0, 1.6, 0.0),
));

/// Walks the way the camera looks. (Do not turn the player itself: its child, the
/// camera, would turn twice.)
fn walk(looks: Query<&FirstPerson>, /* ... */) {
    let Ok(look) = looks.single() else { return };
    let velocity = (look.forward() * stick.y + look.right() * stick.x) * SPEED;
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `yaw` | 0 | Radians about the upright axis: 0 looks along −z, more turns left |
| `pitch` | 0 | Radians above the horizon |
| `stick` | the port given | The controller whose right stick looks around; `None`: the game sets `yaw` and `pitch` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `pitch_limit` | 1.4 | The furthest it looks up and down, radians (80°) |
| `invert` | `false` | Stick up looks down |
| `turn(stick, seconds)` | | Does what the stick would, for a game that drives it |
| `forward()`, `right()` | | The way it looks along the ground, length 1, for walking |

## Blender properties

None: this is set in code.

## Example program

- [`cameras`](../examples/cameras.md): a camera at the character's eyes, among the
  other kinds.

## Used in

Every example in which `FirstPerson` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `FirstPerson` at `examples/cameras/src/lib.rs` line 270 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Next to nothing a frame.
- It turns the camera only. Moving the player is the game's (or a
  [`MoveIntent`](move-intent.md) with `MoveRelativeTo(camera)`, which reads its `yaw`).
- Do not turn the player the camera is a child of: the camera would turn twice.
- `view.screen_to_ray(Vec2::ZERO)` is what the middle of the screen looks at: the line
  of a shot.

## Guide and reference

- Guide: [Cameras: 5. First person](../camera.md#5-first-person)
- Reference: [`FirstPerson`](../reference.md#firstperson),
  [`Camera3d`](../reference.md#camera3d)
- Related features: [A camera that follows](follow-camera.md),
  [World to screen and screen to world](screen-points.md), [Aim assist](aim-assist.md),
  [The controller](gamepad.md)
