# `Ledge`

Category: [Properties](README.md) › Collision and triggers

## What it does

The open edges of the object's floors are grab points (ledges) too. An open edge is one
with no other face on it: the rim of a plank or a beam modelled as a single face, which
has no wall below it for the usual rule to find.

## Where to put it in Blender

On a **mesh object of a `COL_` collection**: Object tab → Custom Properties → New, type
Boolean. On an object of any other collection it does nothing.

![The Custom Properties panel of an object named Plank, with Ledge ticked](../images/blender/properties-ledge.png)

## Value and default

| | |
|---|---|
| Value | On: any value but 0, off or empty text |
| Default | Off: only edges where a floor meets a wall below it are ledges. Unlike most properties, `Ledge` = 0 counts as not there |

## What it becomes in the game

Nothing of its own: it is read by the converter, which adds the object's open edges to
the grab points it writes at the end of the `COL_` file. The game gets more
[`Ledges`](../reference.md#ledges). See
[Grab points and vaulting](../features/grab-points.md) and
[Climbing](../features/climbing.md).

## Example

In Blender, on the object `Plank` of `COL_Yard`:

```text
Ledge = on
```

In Rust, asking about them as the character moves:

```rust
for near in grabs.0.near(hands, 0.6) { /* near.point, near.normal, near.along */ }
```

## Shown by

No example shows this yet. [`ledges`](../examples/ledges.md) and
[`climb`](../examples/climb.md) build their levels in code and find their grab points
with `Ledges::find`, where no object can carry a property.

## Used in

Every example in which `"Ledge"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

**None.** No example's code or assets have it.

## Limits and messages

- Console status: grab points are built for the console, not run on one yet.
- The rest of the rule still holds for these edges: the floor faces up, the ground is
  at least 0.5 m below, there is 1.8 m of room above, and the piece is at least 0.3 m
  long.
- The build prints the count, and nothing about the property itself:
  `gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)`
- If an object has both [`NoGrab`](NoGrab.md) and `Ledge`, `NoGrab` wins.
- The guides: [Grab points](../BLENDER.md#grab-points) and
  [Grab points and vaulting](../collision.md#2d-grab-points-and-vaulting).
