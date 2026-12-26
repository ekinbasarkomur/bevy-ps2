# `Layers`

Category: [Properties](README.md) › Collision and triggers

## What it does

Says what a trigger **is**, one bit per kind of thing. Other colliders notice the
trigger only if their mask has one of these bits. The game decides what each bit means.

## Where to put it in Blender

On the **object that has a [`Trigger`](Trigger.md) property**, beside it: Object tab →
Custom Properties → New, type Integer. On an object without `Trigger` it does nothing.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](../images/blender/properties-trigger.png)

## Value and default

| | |
|---|---|
| Value | A whole number, 0 to 65535, read as sixteen bits: 1, 2, 4, 8, ... are single kinds; 6 is kinds 2 and 4 together |
| Default | 1 |

## What it becomes in the game

The `layers` field of the trigger's [`Collider`](../reference.md#collider). Two
colliders make a pair when either one's `mask` has a bit of the other's `layers`. See
[Colliders and layers](../features/colliders.md) and
[Trigger zones](../features/triggers.md).

## Example

In Blender, on the empty `Plate`:

```text
Trigger = 1
Layers = 4
Mask = 0
```

In Rust, a player that notices that kind (the constants are `examples/bumps`'s):

```rust
const PLAYER: u16 = 1;
const COIN: u16 = 2;
/// The two triggers in the scene file say `Layers` = 4 themselves.
const ZONE: u16 = 4;

Collider::sphere(0.35).with_layers(PLAYER, COIN | ZONE)
```

## Shown by

- [`bumps`](../examples/bumps.md): both triggers of its level, `Plate` and `Finish`, have
  `Layers` = 4, a kind of their own that only the player's collider notices.

## Used in

Every example in which `"Layers"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `"Layers"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |

## Limits and messages

- Console status: built for the console, not run on one yet.
- The number is cut to sixteen bits: nothing above 65535, nothing below 0.
- It is a number, not text: `Layers` = `4`, not `"zone"`.
- Left alone, everything is 1 and everything notices everything. That is fine for a
  handful; give things layers as soon as there are many.
- The converter prints nothing for it.
- The guide: [Colliders and layers](../collision.md#3-colliders-and-layers).
