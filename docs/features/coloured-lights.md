# Coloured lights for what moves

Category: [Features](README.md) › Lighting and effects

## What it is

The player, a ball or a door cannot be baked: they are lit while the game runs. Instead
of the one white light, they can be lit by up to three coloured suns plus light from all
around in two colours, one from the sky above and one thrown back by the ground.

## Turn it on

Insert the [`Ambient`](../reference.md#ambient) resource. That switches every mesh that
is not unlit from the white [`Light`](../reference.md#light) to coloured lights. Then
add [`Sun`](../reference.md#sun)s: Sun lights placed in the Blender level arrive as
`Sun` entities, or spawn them in code. Without an `Ambient` nothing changes and the
second vector-unit program is never used.

## Smallest example

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // Bluish from the sky above, brownish back from the ground.
    .insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)))

// A warm, low evening sun; it shines along its entity's −z axis.
commands.spawn((
    Sun::new(Color(255, 137, 63)),
    Transform::default().looking_to(Vec3::new(0.8, -0.45, -0.4), Vec3::Y),
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Ambient::new(sky, ground)` | | Light from above and from below; a wall gets halfway between |
| `Ambient::flat(color)` | | The same colour from every side |
| `Sun::color` | | The light's colour: white lights a surface in its own colour |
| `Sun::brightness` | 1 (`Sun::new(color)`) | 1 shows a surface that faces the sun in its full colour; more is brighter, up to full white |
| The sun's `Transform` | | Its direction: turn it and the light turns, on the next frame |
| A Sun light in Blender | strength 1.0 is full | Arrives as a `Sun` with Blender's colour and strength |

## Blender properties

None: Sun lights are ordinary Blender lights in the level's
[`LVL_<Name>`](../properties/LVL.md) collection, exported with **Punctual Lights** on.
The `Ambient` is set in code.

## Example program

- [`dusk`](../examples/dusk.md): two suns from Blender (a low orange one, a weaker blue
  one) and a sky-and-ground ambient on a ball and a crate in a baked yard.
- [`lantern`](../examples/lantern.md): a sun spawned in code, with a point light.
- [`fog`](../examples/fog.md): fogged blocks under coloured lights.

## Used in

Every example in which `Ambient` or `Sun` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](../examples/dusk.md) | `Ambient` at `examples/dusk/src/lib.rs` line 100; `Sun` at line 189 |  |
| [`fog`](../examples/fog.md) | `Ambient` at `examples/fog/src/lib.rs` line 148 |  |
| [`lantern`](../examples/lantern.md) | `Ambient` at `examples/lantern/src/lib.rs` line 131; `Sun` at line 274 |  |
| [`mist`](../examples/mist.md) | `Ambient` at `examples/mist/src/lib.rs` line 114 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2**. Untextured surfaces are the same
  pixels on the console and a PC.
- Coloured lighting runs a second program on the vector unit: 82 cycles a triangle
  instead of 70, and only for the meshes it lights.
- Up to three suns shine at once; with more, the three brightest are used.
- Unlit (baked) meshes are not touched. Lit meshes should be smooth to show it well.
- Light is worked out at the corners of triangles; nothing casts a shadow (see
  [Blob shadows](blob-shadows.md)). No spot lights.
- Keep a lit mesh's scale the same along all three axes.

## Guide and reference

- Guide: [Light, shadows and sky: 2. Coloured lights for what moves](../lighting.md#2-coloured-lights-for-what-moves),
  [From Blender to the PS2: Coloured lights](../BLENDER.md#coloured-lights)
- Reference: [`Ambient`](../reference.md#ambient), [`Sun`](../reference.md#sun),
  [`Light`](../reference.md#light), [`Mesh3d`](../reference.md#mesh3d)
- Related features: [Baked light](baked-light.md), [Point lights](point-lights.md),
  [Blob shadows](blob-shadows.md), [A sky](sky.md)
