# Blend modes: glow and shade

Category: [Features](README.md) › Lighting and effects

## What it is

Something see-through is normally mixed *over* what is behind it. That is wrong for
light: a flame does not cover the wall behind it, it adds its light to it. A `Blend`
says how a rectangle, a sprite or a mesh is mixed with what is already drawn: over it,
added to it (glows, fire, beams) or taken away from it (dark smoke, shade).

## Turn it on

Put a [`Blend`](../reference.md#blend) component beside a `Quad`, a `Sprite` or a
`Mesh3d`. From Blender, the object property `Blend` does it. An entity without the
component is drawn as always, and a game that uses neither `Add` nor `Subtract` sends
the graphics chip exactly what it sent before.

## Smallest example

```rust
use bevy_ps2::{Blend, Color, Quad};

// A beam of light: its colour is added to whatever it crosses.
commands.spawn((
    Quad { size: Vec2::new(300.0, 6.0), color: Color(90, 60, 20) },
    Blend::Add,
    Transform::from_xyz(0.0, 40.0, 5.0),
));

// The light around a lamp, in 3D.
let mut halo = Mesh3d::new(ball, Color(120, 90, 30));
halo.unlit = true;
commands.spawn((halo, Blend::Add, Transform::from_xyz(2.0, 1.5, -3.0)));
```

## Settings and defaults

| Setting | What the screen gets | For |
|---|---|---|
| `Blend::Over` (the default) | the thing over the background, by its alpha | glass, water, every ordinary sprite |
| `Blend::Add` | background + thing × alpha, stopping at white | glows, fire, sparks, beams, lamps |
| `Blend::Subtract` | background − thing × alpha, stopping at black | dark smoke, shade, ink |

The alpha is 1 for a `Quad` (make its colour darker for less), and the texture's alpha
times `opacity` for a `Sprite` or a `Mesh3d`. With `Add`, black adds nothing, so a
picture on a black background needs no alpha at all.

## Blender properties

- [`Blend`](../properties/Blend.md): the text `add` or `subtract` on a mesh object gives
  its meshes this component. Give the material an Emission shader too, so it is unlit.

## Example program

- [`mixes`](../examples/mixes.md): all three modes on rectangles, sprites and meshes,
  each pixel checked against the graphics chip's blend formula.
- [`blends`](../examples/blends.md): grids of blended pixels to read back on a console:
  the measurement the formula still needs.
- [`embers`](../examples/embers.md): particles, which are added to the picture.

## Used in

Every example in which `Blend` or `AlphaMode` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](../examples/embers.md) | `Blend` at `examples/embers/src/lib.rs` line 238; `AlphaMode` at line 238 |  |
| [`gallery`](../examples/gallery.md) | `Blend` at `examples/gallery/src/lib.rs` line 262; `AlphaMode` at line 262 |  |
| [`mixes`](../examples/mixes.md) | `Blend` at `examples/mixes/src/lib.rs` line 166; `AlphaMode` at line 246 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. The arithmetic of
  `Add` and `Subtract` in the software model is from the chip's public documentation,
  not measured on a console: a glow can come out a step brighter or darker there.
- The mode is one register of the graphics chip, written only where the mode changes
  from one thing drawn to the next. For meshes the engine first waits for the vector
  unit to finish what is queued. None of this has been timed on a console.
- A mesh with `Add` or `Subtract` is see-through whatever its `alpha_mode`: drawn after
  the solid meshes, farthest first, hidden by solid things in front, hiding nothing.

## Guide and reference

- Guide: [Effects: Glow: additive and subtractive blending](../effects.md#glow-additive-and-subtractive-blending),
  [what is not confirmed](../effects.md#what-is-not-confirmed),
  [From Blender to the PS2: Glows](../BLENDER.md#glows)
- Reference: [`Blend`](../reference.md#blend), [`AlphaMode`](../reference.md#alphamode)
- Related features: [Particles](particles.md), [Materials](materials.md),
  [Point lights](point-lights.md)
