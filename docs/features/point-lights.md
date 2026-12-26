# Point lights

Category: [Features](README.md) › Lighting and effects

## What it is

A lantern, a torch, a fire: a light at a place that shines in all directions and fades
with distance. It lights the moving things near it. Each lit mesh takes **one** amount
of light from it, worked out at the mesh's middle, so it is right for crates, barrels
and characters and wrong for big meshes.

## Turn it on

Put a [`PointLight`](../reference.md#pointlight) on any entity (make it the child of
what carries it). It lights what suns light: meshes that are not unlit, and only once an
[`Ambient`](../reference.md#ambient) resource exists. Its work is a job enlisted when
the first `PointLight` appears: a game without one has no code for it.

## Smallest example

```rust
app.insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)));

commands.spawn((
    PointLight::new(Color(255, 170, 60), 5.0),   // warm, reaches 5 metres
    Transform::from_xyz(2.0, 1.0, 3.0),
));
```

## Settings and defaults

| Setting | Default (`PointLight::new(color, range)`) | What it is |
|---|---|---|
| `color` | | The light's colour |
| `brightness` | 1 | Its strength right at the light: 1 shows a surface that faces it in its full colour; may be more |
| `range` | | The distance in metres at which it has faded to nothing; at half of it a quarter is left |

The light a mesh takes is `color x brightness x (1 - distance / range)²`, arriving from
the light's side.

## Blender properties

None: this is set in code. Point lights placed in Blender are not exported yet: spawn
one at a [marker](../properties/marker-names.md)'s place.

## Example program

- [`lantern`](../examples/lantern.md): a small ball carries a `PointLight`; the crate
  near it is warm on the side that faces it, the crate out of range is left alone, and
  the baked level takes no light from it.

## Used in

Every example in which `PointLight` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`lantern`](../examples/lantern.md) | `PointLight` at `examples/lantern/src/lib.rs` line 305 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. It gives the vector
  unit the same inputs as suns do, but its cost per frame has not been measured.
- Cost: for every lit mesh in view, a distance for every point light and a few sums for
  each one in reach. A dozen lights and a few dozen lit meshes are what this is for.
- A big mesh brightens all over, with no pool of light on it. Keep lit meshes within
  about a third of the light's range across (under 1.7 m for a range of 5 m), and paint
  a lantern's pool of light into the [baked level](baked-light.md).
- All point lights near a mesh are folded into one light, which uses one of the three
  suns' places. With three suns there is none left, and point lights only add light
  from all around: use two suns at most.
- Lights on opposite sides, and a light inside the mesh itself, have no side: they are
  added to the light from all around at half strength.
- No spot lights, and no light worked out per corner.

## Guide and reference

- Guide: [Light, shadows and sky: Point lights for moving things](../lighting.md#point-lights-for-moving-things)
- Reference: [`PointLight`](../reference.md#pointlight),
  [`Ambient`](../reference.md#ambient), [`Sun`](../reference.md#sun)
- Related features: [Coloured lights for what moves](coloured-lights.md),
  [Baked light](baked-light.md), [Blend modes: glow and shade](blend-modes.md)
