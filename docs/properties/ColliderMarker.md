# `ColliderMarker`

Category: [Properties](README.md) › Collision and triggers

## What it does

Makes an object of a level part of the level's collision, and stops it being drawn.
For blocking something without a shape in the `COL_` collection: an unseen block that
keeps the player out of a pond.

## Where to put it in Blender

On a **mesh object** of a `LVL_` collection: Object tab → Custom Properties → New.

## Value and default

| | |
|---|---|
| Value | Anything: the engine only looks at whether the property is there (`ColliderMarker` = 0 is still on) |
| Default | Not there: the object is drawn, and not collided with |

## What it becomes in the game

Its triangles are added to the level's [`Collision`](../reference.md#collision) when
the level is loaded with `Scenes::load_level`, and its entity gets the component
[`ColliderMarker`](../reference.md#collidermarker) and no mesh to draw. See
[Level collision from Blender](../features/level-collision.md).

## Example

In Blender, on the object `PondEdge`:

```text
ColliderMarker = 1
```

In Rust, the check `examples/scene` makes: the blocker is there, and not drawn.

```rust
blockers: Query<Has<Mesh3d>, With<ColliderMarker>>,
```

## Shown by

- [`scene`](../examples/scene.md): the unseen block `PondEdge` keeps the walker out of
  the pond.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): the same
  `PondEdge` in their hamlet level.

## Used in

Every example in which `"ColliderMarker"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `"ColliderMarker"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`levels`](../examples/levels.md) | `"ColliderMarker"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`scene`](../examples/scene.md) | `"ColliderMarker"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

## Limits and messages

- Console status: `examples/scene` has passed its checks on a real PlayStation 2.
- It counts only in a level loaded by `load_level` (a `LVL_` file): a prop or a
  character has no collision of its own.
- Its edges are not grab points: the converter looks for those in the `COL_` file only.
- It is not the component [`Collider`](../reference.md#collider), which is a ball or a
  box that notices overlaps; for a place that reports who walks in, use
  [`Trigger`](Trigger.md).
- The converter prints nothing for it.
- The guide: [Behaviour: custom properties](../BLENDER.md#behaviour-custom-properties)
  and [Level collision from Blender](../collision.md#1-level-collision-from-blender).
