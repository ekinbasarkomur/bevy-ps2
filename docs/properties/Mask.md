# `Mask`

Category: [Properties](README.md) › Collision and triggers

## What it does

Says what a trigger **notices**: the kinds of thing, one bit each, that it makes pairs
with. It is the other half of [`Layers`](Layers.md), which says what the trigger is.

## Where to put it in Blender

On the **object that has a [`Trigger`](Trigger.md) property**, beside it: Object tab →
Custom Properties → New, type Integer. On an object without `Trigger` it does nothing.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](../images/blender/properties-trigger.png)

## Value and default

| | |
|---|---|
| Value | A whole number, 0 to 65535, read as sixteen bits. 0: the trigger notices nothing itself |
| Default | 1 |

## What it becomes in the game

The `mask` field of the trigger's [`Collider`](../reference.md#collider). Two
colliders make a pair when **either** one's `mask` has a bit of the other's `layers`,
so a trigger with `Mask` = 0 still reports a player whose own mask has the trigger's
layer. See [Colliders and layers](../features/colliders.md) and
[Trigger zones](../features/triggers.md).

## Example

In Blender, on the empty `Plate`:

```text
Trigger = 1
Layers = 4
Mask = 0
```

In Rust, the same collider made in code:

```rust
Collider::cuboid(Vec3::ONE).with_layers(4, 0).as_trigger()
```

## Shown by

- [`bumps`](../examples/bumps.md): `Plate` and `Finish` have `Mask` = 0. They notice
  nothing themselves; the player's collider, whose mask has their layer 4, makes the
  pair.

## Used in

Every example in which `"Mask"` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `"Mask"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |

## Limits and messages

- Console status: built for the console, not run on one yet.
- The number is cut to sixteen bits: nothing above 65535, nothing below 0.
- Two triggers never make a pair, whatever their masks.
- Fewer bits mean fewer pairs to look at each frame: a zone that only the player
  matters to should not notice coins.
- The converter prints nothing for it.
- The guide: [Colliders and layers](../collision.md#3-colliders-and-layers).
