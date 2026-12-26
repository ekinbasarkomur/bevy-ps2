# Sweeps: things that move

Category: [Features](README.md) › Collision and movement

## What it is

A ray is a point moving along a line; a sweep is a shape moving along a line. It says
where a ball or an upright capsule, going from here to there, first touches the level.
Ask before you move and go no further than the answer: the shape cannot pass through a
wall, however thin the wall and however fast the shape.

## Turn it on

Call `sweep_ball` or `sweep_capsule` on a level's
[`Collision`](../reference.md#collision). There is nothing to add and no system: it
costs nothing unless asked.

## Smallest example

```rust
// A ball of 0.4 m, this frame's move.
let to = at + velocity * seconds;
match collision.sweep_ball(at, to, 0.4) {
    None => at = to, // nothing in the way
    Some(hit) => {
        // Up to the touch, less a hair, so the next sweep starts outside the wall.
        at += (to - at).normalize_or_zero() * (hit.distance - 0.002).max(0.0);
        // A bounce: turn the velocity about the surface's direction.
        velocity -= hit.normal * (2.0 * velocity.dot(hit.normal));
    }
}
```

## Settings and defaults

There are no defaults: every call takes what it needs.

| Setting | Default | What it is |
|---|---|---|
| `sweep_ball(from, to, radius)` | | Where a moving ball first touches; `None` if it gets there freely |
| `sweep_capsule(from, to, radius, half_height)` | | The same for an upright capsule; `from` and `to` are its middle |
| `hit.time`, `hit.distance` | | How far along the move: 0 to 1, and in metres |
| `hit.centre`, `hit.point` | | The shape's middle at the touch; the point touched |
| `hit.normal`, `hit.triangle` | | From the surface towards the shape; which triangle |
| `closest_point(point, max_distance)` | | The nearest surface, no further than that |
| `overlap_ball`, `overlap_capsule` | | Whether a shape overlaps any surface: "is there room to stand up?" |

## Blender properties

None: this is set in code.

## Example program

- [`sweeps`](../examples/sweeps.md): a ball bounced round a level and a capsule walked
  into a step and along a beam; neither ever ends a frame inside anything.
- [`walker`](../examples/walker.md): a capsule character moved by sweeps, and a camera
  kept out of walls by a swept ball.

## Used in

Every example in which `.sweep_ball`, `.sweep_capsule`, `.nearest`, `.overlap_ball` or
`SweepHit` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `.nearest` at `examples/cameras/src/lib.rs` line 530 |  |
| [`climb`](../examples/climb.md) | `.sweep_capsule` at `examples/climb/src/lib.rs` line 494; `.nearest` at line 460 |  |
| [`ledges`](../examples/ledges.md) | `.sweep_capsule` at `examples/ledges/src/lib.rs` line 442 |  |
| [`rally`](../examples/rally.md) | `.nearest` at `examples/rally/src/car.rs` line 131 |  |
| [`sweeps`](../examples/sweeps.md) | `.sweep_ball` at `examples/sweeps/src/lib.rs` line 259; `.sweep_capsule` at line 318; `.overlap_ball` at line 274; `SweepHit` at line 149 |  |
| [`walker`](../examples/walker.md) | `.overlap_ball` at `examples/walker/src/lib.rs` line 479 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A sweep looks at every lookup square under the box round the whole move: a step of a
  body costs little, a move across the whole level as much as the level.
- A capsule sweep costs about six ball sweeps.
- The capsule stands upright and stays so. A lying or turning capsule is not there.
- A shape that already overlaps a surface touches it at time 0 if it moves further in,
  and passes it by if it moves away or along it.
- Touching is not overlapping. Surfaces count from both sides.

## Guide and reference

- Guide: [Collision: 2b. Sweeps](../collision.md#2b-sweeps-things-that-move),
  [2c. The nearest surface, and overlaps](../collision.md#2c-the-nearest-surface-and-overlaps)
- Reference: [`SweepHit`](../reference.md#sweephit), [`Nearest`](../reference.md#nearest),
  [`Collision`](../reference.md#collision), [`CollisionStats`](../reference.md#collisionstats)
- Related features: [Rays](rays.md), [The character controller](character-controller.md),
  [Climbing](climbing.md), [A camera that follows](follow-camera.md)
