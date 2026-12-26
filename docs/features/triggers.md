# Trigger zones

Category: [Features](README.md) › Collision and movement

## What it is

A trigger is a place: walk in and something happens. In Blender it is an empty or a
mesh with a `Trigger` custom property; in the game it is a `Collider` whose `trigger`
is set, and the game hears about it through the overlap messages.

## Turn it on

Give an object of a level the custom property `Trigger`, or call `.as_trigger()` on a
[`Collider`](../reference.md#collider) in code. Then read
[`OverlapStarted`](../reference.md#overlapstarted) and
[`OverlapEnded`](../reference.md#overlapended). It is one more collider: the overlap
pass is enlisted when the first `Collider` appears.

## Smallest example

```rust
fn plates(
    mut started: MessageReader<OverlapStarted>,
    triggers: Query<&Properties>,
    players: Query<(), With<Player>>,
) {
    for &OverlapStarted { a: trigger, b: who } in started.read() {
        let Ok(properties) = triggers.get(trigger) else { continue };
        if players.contains(who) && properties.text("Opens") == Some("Door") {
            // open the door
        }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Trigger` (Blender) | a box | Any value makes a box as large as the object; the text `sphere` makes a ball |
| `Layers` (Blender) | 1 | What the trigger is |
| `Mask` (Blender) | 1 | What the trigger notices |
| `.as_trigger()` | | In code: makes any collider a trigger |
| Size of an empty | one metre each way | Before scaling; exactly what the cube-shaped empty shows |
| Size of a mesh object | the box around the mesh | The mesh is not drawn in the game |

## Blender properties

- [`Trigger`](../properties/Trigger.md): makes the object a trigger.
- [`Layers`](../properties/Layers.md) and [`Mask`](../properties/Mask.md): what it is
  and what it notices.
- [Your own properties](../properties/your-own.md): what it does, such as
  `Opens` = `Door`.

## Example program

- [`bumps`](../examples/bumps.md): a plate and a finish box with `Trigger` in the
  level's file; walking onto the plate opens a door, walking off shuts it.
- [`targets`](../examples/targets.md): a trigger made in code that shots pass through.
- [`debugs`](../examples/debugs.md): triggers drawn over the picture.

## Used in

Every example in which `"Trigger"`, `OverlapStarted` or `OverlapEnded` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `"Trigger"` in `examples/bumps/assets/levels/LVL_Bumps.gltf`; `OverlapStarted` at `examples/bumps/src/lib.rs` line 458; `OverlapEnded` at line 459 |  |
| [`gleamway`](../examples/gleamway.md) | `OverlapStarted` at `examples/gleamway/src/world.rs` line 761 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Two triggers never make a pair.
- In a message about a pair with one trigger, the trigger is always `a`.
- Messages are written at the end of a frame; a system in `Update` reads them the
  frame after.
- `OverlapEnded` also comes when one of the two is despawned, so an entity it names
  may be gone.
- A box trigger stays in line with the world's axes.

## Guide and reference

- Guide: [Collision: 4. Triggers from Blender](../collision.md#4-triggers-from-blender)
- Reference: [`Collider`](../reference.md#collider),
  [`OverlapStarted`](../reference.md#overlapstarted),
  [`OverlapEnded`](../reference.md#overlapended), [`Properties`](../reference.md#properties)
- Related features: [Colliders and layers](colliders.md),
  [Behaviour from custom properties](custom-properties.md)
