# Rays

Category: [Features](README.md) › Collision and movement

## What it is

A ray asks what a straight line hits first in a level: can the guard see the player,
where does a shot land, is a wall between the player and the camera. The answer is a
`Hit` with the distance, the point and the direction the surface faces, or `None`.

## Turn it on

Call `ray` or `segment` on a level's [`Collision`](../reference.md#collision). There is
nothing to add and no system: it costs nothing unless asked.

## Smallest example

```rust
// Can the guard see the player? Nothing in the way means yes.
let sees = collision.segment(guard_eye, player_head).is_none();

// Where does a shot land?
if let Some(hit) = collision.ray(muzzle, aim, 60.0) {
    spawn_spark(hit.point, hit.normal);
}
```

## Settings and defaults

There are no defaults: every call takes what it needs.

| Setting | Default | What it is |
|---|---|---|
| `segment(from, to)` | | The first surface the line between two points meets; `None` means they see each other |
| `ray(from, direction, reach)` | | The same from a point along a direction, no further than `reach` metres. The direction can have any length but zero |
| `hit.distance` | | Metres from the start of the line |
| `hit.point` | | Where it meets the surface |
| `hit.normal` | | The direction the surface faces there, length 1, on the side the line came from |

## Blender properties

None: this is set in code.

What the rays meet is the level's [`COL_<Name>` collection](../properties/COL.md).

## Example program

- [`bumps`](../examples/bumps.md): a watcher's line of sight, and a camera kept out of
  walls.
- [`cameras`](../examples/cameras.md): a ray from the screen onto the ground.

## Used in

Every example in which `.ray` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `.ray` at `examples/aim/src/lib.rs` line 528 |  |
| [`bumps`](../examples/bumps.md) | `.ray` at `examples/bumps/src/lib.rs` line 754 |  |
| [`cameras`](../examples/cameras.md) | `.ray` at `examples/cameras/src/lib.rs` line 589 |  |
| [`debugs`](../examples/debugs.md) | `.ray` at `examples/debugs/src/script.rs` line 163 |  |
| [`gleamway`](../examples/gleamway.md) | `.ray` at `examples/gleamway/src/demo.rs` line 436 |  |
| [`ledges`](../examples/ledges.md) | `.ray` at `examples/ledges/src/lib.rs` line 524 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A ray looks at the triangles in the lookup squares it crosses and stops at the first
  hit.
- Surfaces count from both sides.
- These rays see the level only. For "which enemy did the shot hit", ask a
  [hit query](hit-queries.md): the same ray against the level and the colliders.
- [`CollisionStats`](../reference.md#collisionstats) counts the questions, squares and
  triangles.

## Guide and reference

- Guide: [Collision: 2. Rays](../collision.md#2-rays)
- Reference: [`Hit`](../reference.md#hit), [`Collision`](../reference.md#collision)
- Related features: [Level collision from Blender](level-collision.md),
  [Sweeps: things that move](sweeps.md), [Hit queries: shots and swings](hit-queries.md),
  [World to screen and screen to world](screen-points.md),
  [A camera that follows](follow-camera.md)
