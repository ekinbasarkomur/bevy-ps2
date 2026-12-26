# `Trigger`

Category: [Properties](README.md) › Collision and triggers

## What it does

Makes the object a place that tells the game when something enters or leaves it: a
pressure plate, a door zone, a finish line. The object's size is the trigger's size,
and the object is not drawn.

## Where to put it in Blender

On an **empty** (Add → Empty → Cube, scaled to size) or a **mesh object** of a level:
Object tab → Custom Properties → New. One object per trigger.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](../images/blender/properties-trigger.png)

## Value and default

| | |
|---|---|
| Value | Anything for a box; the text `sphere` for a ball, whose radius is the largest of the box's three half sizes |
| Default | Not there: no trigger. Any value switches it on, 0 too |

## What it becomes in the game

A [`Collider`](../reference.md#collider) with `trigger: true` on the object's entity.
An empty is a box reaching one metre each way from its middle; a mesh object is the box
around its mesh; the object's scale stretches either. The game hears of it through the
messages [`OverlapStarted`](../reference.md#overlapstarted) and
[`OverlapEnded`](../reference.md#overlapended). See
[Trigger zones](../features/triggers.md) and
[Colliders and layers](../features/colliders.md).

## Example

In Blender, on the empty `DoorZone`:

```text
Trigger = box
Opens = Door
```

In Rust:

```rust
for &OverlapStarted { a: trigger, b: who } in started.read() {
    let Ok(properties) = triggers.get(trigger) else { continue };
    if players.contains(who) && properties.text("Opens") == Some("Door") {
        // open the door
    }
}
```

## Shown by

- [`bumps`](../examples/bumps.md): the empty `Plate` (`Trigger` on, the game's own
  `Opens` = `Door`) opens a door while the player stands on it, and the box `Finish`
  (`Trigger` = `sphere`) ends the walk. Its level file was written by hand as Blender
  would export it.

## Used in

Every example in which `"Trigger"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `"Trigger"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |

## Limits and messages

- Console status: built for the console, not run on one yet.
- The box does not turn: a rotated object gives the upright box around the turned one.
  Keep triggers square to the world.
- Two triggers never make a pair, and in a message about a trigger the trigger is
  always `a`.
- What it is and what it notices are set with [`Layers`](Layers.md) and
  [`Mask`](Mask.md), both 1 if left out.
- What the trigger does is the game's: give it properties of your own
  ([your own properties](your-own.md)).
- The converter prints nothing for it.
- The guide: [Triggers from Blender](../collision.md#4-triggers-from-blender).
