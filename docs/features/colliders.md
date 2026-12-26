# Colliders and layers

Category: [Features](README.md) › Collision and movement

## What it is

A `Collider` is a ball or a box on an entity. Once a frame the engine finds every pair
that overlaps: pick-ups, hits, "what is near me". Layers say what a collider is and a
mask what it notices, so that twenty coins do not all notice each other. Colliders stop
nothing: the game decides what a touch means.

## Turn it on

Put a [`Collider`](../reference.md#collider) on an entity with a `Transform`, and read
the [`Overlaps`](../reference.md#overlaps) resource or the messages `OverlapStarted`
and `OverlapEnded`. The overlap pass is a job enlisted when the first `Collider`
appears.

## Smallest example

```rust
const PLAYER: u16 = 1; // one bit per kind of thing: you decide which
const COIN: u16 = 2;

commands.spawn((
    Player,
    Collider::sphere(0.35).with_offset(Vec3::Y * 0.65).with_layers(PLAYER, COIN),
    Transform::from_xyz(0.0, 0.0, 6.0),
));

fn pick_up(mut commands: Commands, overlaps: Res<Overlaps>,
           players: Query<Entity, With<Player>>, coins: Query<(), With<Coin>>) {
    let Ok(player) = players.single() else { return };
    for other in overlaps.touching(player) {
        if coins.contains(other) {
            commands.entity(other).despawn();
        }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Collider::sphere(radius)`, `Collider::cuboid(half)` | | A ball; a box reaching `half` each way from its middle |
| `offset` | zero | The shape's middle, from the entity's own place |
| `layers` | 1 | What this is: one bit per kind of thing |
| `mask` | 1 | What this notices: two colliders pair when either one's mask has a bit of the other's layers |
| `trigger` | `false` | A volume to be in, not a thing; `.as_trigger()` sets it |
| `overlaps.set_capacity(pairs)` | 256 | How many pairs the list holds; set at startup |

## Blender properties

- [`Trigger`](../properties/Trigger.md): the object arrives with a trigger `Collider`.
- [`Layers`](../properties/Layers.md), [`Mask`](../properties/Mask.md): its layers and
  mask.

## Example program

- [`bumps`](../examples/bumps.md): three coins taken by overlap, with layers.
- [`debugs`](../examples/debugs.md): colliders and triggers drawn over the picture.

## Cost and limits

- Console status: **built for the console, not run on one yet**. Expected there, not
  measured: 200 colliders spread over a level cost 0.2 to 0.5 ms a frame.
- The list is made at the end of a frame: a system in `Update` sees last frame's.
- The list holds 256 pairs and never grows during play; the rest are left out for that
  frame and `overlaps.dropped()` says how many.
- A box stays in line with the world's axes, whatever way the entity is turned.

## Guide and reference

- Guide: [Collision: 3. Colliders and layers](../collision.md#3-colliders-and-layers)
- Reference: [`Collider`](../reference.md#collider), [`Shape`](../reference.md#shape),
  [`Overlaps`](../reference.md#overlaps), [`OverlapStarted`](../reference.md#overlapstarted),
  [`OverlapEnded`](../reference.md#overlapended)
- Related features: [Trigger zones](triggers.md),
  [Hit queries: shots and swings](hit-queries.md), [Debugging tools](debug-tools.md)
