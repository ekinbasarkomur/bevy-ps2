# Blob shadows

Category: [Features](README.md) › Lighting and effects

## What it is

A soft, round, dark patch on the ground under an entity: the cheapest shadow there is,
and enough to make a moving thing sit in the world. It lies on the floor straight below,
tilts with a slope and fades as the thing rises. A *fitted* shadow also follows stairs
and is cut off at a ledge.

## Turn it on

Add a [`BlobShadow`](../reference.md#blobshadow) to the entity. Its work is a job
enlisted when the first one appears: a game without one has no code for it. The floor is
found in the collision of the levels loaded with `Scenes::load_level`, or give its
height yourself.

## Smallest example

```rust
commands.spawn((
    Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
    BlobShadow::new(0.6),                 // the patch's radius in metres
    Transform::from_xyz(0.0, 2.0, 0.0),
));

// In a game without a level: a flat floor at height 0.
BlobShadow { ground: Some(0.0), ..BlobShadow::new(0.6) }
```

## Settings and defaults

| Setting | Default (`BlobShadow::new(radius)`) | What it is |
|---|---|---|
| `radius` | | The patch's radius in metres |
| `darkness` | 150 | How dark its middle is: 0 nothing, 255 black. It fades to nothing at the rim |
| `reach` | 4 | The height above the ground, in metres, at which the shadow has faded away |
| `ground` | `None` | `None`: the floor is found in the level's collision. `Some(height)`: a flat floor at that height |
| `fitted` (`.fitted()`) | `false` | Lay the patch over the ground point by point: stairs, ledges, a change of slope. Does nothing with a `ground` given |

## Blender properties

None: this is set in code. The floor it lies on is the level's
[`COL_<Name>`](../properties/COL.md) collection.

## Example program

- [`dusk`](../examples/dusk.md): a ball and a crate with shadows on the floor, a
  platform and the ramp up to it, fainter the higher they are.
- [`lantern`](../examples/lantern.md): a fitted shadow that is cut off at a platform's
  edge and lies on two treads of a stair in two pieces.

## Used in

Every example in which `BlobShadow` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](../examples/dusk.md) | `BlobShadow` at `examples/dusk/src/lib.rs` line 125 |  |
| [`gleamway`](../examples/gleamway.md) | `BlobShadow` at `examples/gleamway/src/world.rs` line 324 |  |
| [`lantern`](../examples/lantern.md) | `BlobShadow` at `examples/lantern/src/lib.rs` line 285 |  |
| [`mist`](../examples/mist.md) | `BlobShadow` at `examples/mist/src/lib.rs` line 155 |  |

## Cost and limits

- Console status: the plain shadow is **run on a real PlayStation 2** (`dusk`). The
  fitted shadow is **built for the console, not run on one yet**.
- A plain shadow is one floor look-up and twelve see-through triangles on the main CPU;
  the first one in a frame makes the vector unit finish its queue early. A dozen are
  cheap, hundreds are not what this is for.
- A fitted shadow is 9 floor look-ups on open ground and up to 25 at an edge. Give it to
  the player and a few things near the camera.
- A plain patch is flat: at the rim of a platform part of it hangs in the air, and on
  stairs it cuts through the steps. Over a hole there is no shadow.
- A fitted shadow misses what is narrower than a quarter of its radius, and stops up to
  that far short of an edge.
- It is always round and always straight below: it does not follow the suns.

## Guide and reference

- Guide: [Light, shadows and sky: 3. A shadow under moving things](../lighting.md#3-a-shadow-under-moving-things)
- Reference: [`BlobShadow`](../reference.md#blobshadow),
  [`Collision`](../reference.md#collision), [`Scenes`](../reference.md#scenes)
- Related features: [Coloured lights for what moves](coloured-lights.md),
  [Level collision from Blender](level-collision.md), [Fog by distance](fog.md)
