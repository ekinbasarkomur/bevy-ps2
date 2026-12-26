# Fog by distance

Category: [Features](README.md) › Lighting and effects

## What it is

The further a mesh is from the camera, the more of one colour it takes, until it is that
colour and nothing else. Fog hides the far end of a level and gives depth to a long view;
with the sky's horizon in the same colour, the ground melts into the sky.

## Turn it on

Insert the [`Fog`](../reference.md#fog) resource; remove it to switch fog off again. A
game without a `Fog` has none of this code: it costs nothing unless used.

## Smallest example

```rust
use bevy_ps2::{Color, Fog};

const MIST: Color = Color(168, 178, 190);

App::new()
    .add_plugins(Ps2Plugin)
    .insert_resource(Fog::new(MIST, 8.0, 30.0))   // colour, start and end in metres
```

## Settings and defaults

There are no defaults: `Fog::new` takes all three. Change the fields at any time.

| Setting | What it is |
|---|---|
| `color` | What things fade into. Use the [`Sky`](../reference.md#sky)'s horizon colour to join the sky |
| `start` | Metres from the camera where fog begins |
| `end` | Metres from the camera where nothing but the fog's colour is left |
| [`NoFog`](../reference.md#nofog) (component) | On a mesh: the fog leaves it alone |

## Blender properties

- [`NoFog`](../properties/NoFog.md): the object keeps its colour at any distance.

Fog itself is not set in Blender: the game inserts the resource.

## Example program

- [`fog`](../examples/fog.md): blocks out to 100 metres, the fog changed while it runs.
- [`mist`](../examples/mist.md): fog with a sky, a beacon with `NoFog`, and moving water.

## Used in

Every example in which `Fog` or `NoFog` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`fog`](../examples/fog.md) | `Fog` at `examples/fog/src/lib.rs` line 136 |  |
| [`mist`](../examples/mist.md) | `Fog` at `examples/mist/src/lib.rs` line 233; `NoFog` at line 166 |  |
| [`vu1test`](../examples/vu1test.md) | `Fog` at `examples/vu1test/src/lib.rs` line 252 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. There fogged meshes go
  to the vector unit through two programs of their own (1.8 KB, loaded on the first
  frame with fog); they were checked on a model of the vector unit, not on the chip.
- The fog is a straight line over distance between `start` and `end`, worked out at the
  corners of triangles: cut long floors and walls into pieces of a few metres.
- The `Sky`, the `ClearColor` and everything 2D are not fogged.

## Guide and reference

- Guide: [Effects: Fog](../effects.md#fog)
- Reference: [`Fog`](../reference.md#fog), [`NoFog`](../reference.md#nofog)
- Related features: [A sky](sky.md), [Textures that move](moving-textures.md)
