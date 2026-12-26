# `NoGrab`

Category: [Properties](README.md) › Collision and triggers

## What it does

None of the object's edges are grab points (ledges). For a roof's rim the player should
not reach, or a fence that is too thin to stand on. The object still collides, and it
still blocks the room above other ledges.

## Where to put it in Blender

On a **mesh object of a `COL_` collection**: Object tab → Custom Properties → New, type
Boolean. On an object of any other collection it does nothing.

![The Custom Properties panel of an object named Roof, with NoGrab ticked](../images/blender/properties-no-grab.png)

## Value and default

| | |
|---|---|
| Value | On: any value but 0, off or empty text |
| Default | Off: the converter finds the object's ledges by its usual rule. Unlike most properties, `NoGrab` = 0 counts as not there |

## What it becomes in the game

Nothing of its own: it is read by the converter, which leaves the object's edges out of
the grab points it writes at the end of the `COL_` file. The game gets fewer
[`Ledges`](../reference.md#ledges). See
[Grab points and vaulting](../features/grab-points.md) and
[Climbing](../features/climbing.md).

## Example

In Blender, on the object `Roof` of `COL_Yard`:

```text
NoGrab = on
```

In Rust, the grab points that are left:

```rust
commands.insert_resource(Grabs(Ledges::load("Yard")));
```

## Shown by

No example shows this yet. [`ledges`](../examples/ledges.md) and
[`climb`](../examples/climb.md) build their levels in code and find their grab points
with `Ledges::find`, where no object can carry a property.

## Used in

Every example in which `"NoGrab"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

**None.** No example's code or assets have it.

## Limits and messages

- Console status: grab points are built for the console, not run on one yet.
- The build prints the count of what is left, and nothing about the property itself:
  `gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)`
  (or `ledges: none`). `./x pc <game> --report` lists it for each `COL_` file.
- It is for a whole object. To keep only some of an object's edges, split the object.
- If an object has both `NoGrab` and [`Ledge`](Ledge.md), `NoGrab` wins.
- The guides: [Grab points](../BLENDER.md#grab-points) and
  [Grab points and vaulting](../collision.md#2d-grab-points-and-vaulting).
