# Camera shake

Category: [Features](README.md) › Cameras

## What it is

A `CameraShake` shakes the picture when something hits. The game adds "trauma", which
fades by itself; the picture moves by the square of it, so a little is a tremble, a lot
is a jolt, and two hits close together are felt as more than one.

## Turn it on

Put a [`CameraShake`](../reference.md#camerashake) on a camera's entity and call `add`
when something hits. A game without a shake (or a camera blend) does not have its job:
it costs nothing unless used, and nothing while it is still.

## Smallest example

```rust
commands.spawn((Camera3d::default(), FollowCamera::new(player), CameraShake::default()));

fn crash(mut shakes: Query<&mut CameraShake>) {
    for mut shake in &mut shakes {
        shake.add(0.6); // 1.0 is the most there is
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `trauma` | 0 | How hard it shakes now, 0 to 1 |
| `decay` | 0.8 | Trauma lost each second |
| `offset` | 0.3 | Metres it moves sideways and up at full trauma |
| `turn` | 0.05 | Radians it turns at full trauma |
| `speed` | 15 | Wobbles a second |
| `add(amount)` | | Shakes harder |
| `shaking()`, `now()` | | Whether it shakes; the movement and turn at this moment |

## Blender properties

None: this is set in code.

## Example program

- [`cameras`](../examples/cameras.md): a shake among every kind of camera.
- [`gleamway`](../examples/gleamway.md): a shake in a whole game.

## Used in

Every example in which `CameraShake` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `CameraShake` at `examples/cameras/src/lib.rs` line 239 |  |
| [`gleamway`](../examples/gleamway.md) | `CameraShake` at `examples/gleamway/src/world.rs` line 359 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The shake is put on top of the picture, not into the camera: the camera's
  `Transform` does not change, so a follow camera goes on as if nothing had happened.
- The picture is shaken only while that camera is the one in use.
- The wobble is worked out from the time alone, with integer arithmetic: it is the
  same on every platform and in every run, and does not use the game's `Rng`.
- [`View`](../reference.md#view) includes the shake, so a marker placed with
  `world_to_screen` shakes with the world.

## Guide and reference

- Guide: [Cameras: 6. A shake](../camera.md#6-a-shake)
- Reference: [`CameraShake`](../reference.md#camerashake)
- Related features: [A camera that follows](follow-camera.md),
  [Several cameras and glides between them](camera-blends.md), [Rumble](rumble.md),
  [Random numbers that repeat](random-numbers.md)
