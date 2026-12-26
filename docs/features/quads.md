# Rectangles

Category: [Features](README.md) › Drawing 2D

## What it is

A `Quad` is a filled rectangle in one colour, centred on its entity. It is the simplest
thing the engine draws: bats, balls, bars, panels and backgrounds are quads, and a whole
game can be made of them.

## Turn it on

Spawn an entity with a [`Quad`](../reference.md#quad) and a `Transform`. Drawing
rectangles is part of every game that adds `Ps2Plugin`; there is nothing to switch on.

## Smallest example

```rust
use bevy_ps2::{Color, Quad};

commands.spawn((
    Quad { size: Vec2::new(84.0, 12.0), color: Color(240, 236, 220) },
    Transform::from_xyz(0.0, -220.0, 1.0),
));
```

## Settings and defaults

There are no defaults: a `Quad` is written out with both fields.

| Setting | What it is |
|---|---|
| `size` | Width and height in pixels |
| `color` | A [`Color`](../reference.md#color): red, green and blue, 0 to 255 |
| `Transform::translation` | Where its centre is: (0, 0) is the middle of the screen, +x right, +y up. A higher `z` is drawn on top |
| `Transform::scale` | Scales the rectangle |
| [`Blend`](../reference.md#blend) (component) | Beside the quad: its colour is added to, or taken away from, what is behind it |
| [`Parallax`](../reference.md#parallax) (component) | How much of the 2D camera's movement it follows |

## Blender properties

None: this is set in code.

## Example program

- [`quads`](../examples/quads.md): 500 bouncing quads and a player square on the
  controller.
- [`bricks`](../examples/bricks.md): a whole bat-and-ball game made of quads and text.
- [`sparks`](../examples/sparks.md): a fountain of a few hundred small quads, reused
  instead of spawned and despawned.

## Cost and limits

- Console status: **run on a real PlayStation 2**. `quads` (502 quads, three systems,
  input and drawing) takes 2.8 ms a frame there, and the picture is the same pixel for
  pixel on the console, a PC and the web.
- A quad is one component read on the CPU and one rectangle for the graphics chip:
  hundreds are fine.
- A quad is solid: it has no alpha of its own. For a see-through picture use a
  [sprite](sprites.md).
- A quad is always an upright rectangle: it is not rotated.
- Things with the same `z` are drawn in no promised order: give each layer its own `z`.

## Guide and reference

- Guide: [2D games: The rules of 2D, in one place](../2d.md#the-rules-of-2d-in-one-place),
  [Performance: 2D](../performance.md#2d)
- Reference: [`Quad`](../reference.md#quad), [`Color`](../reference.md#color),
  [`ClearColor`](../reference.md#clearcolor)
- Related features: [Sprites](sprites.md), [Text](text.md),
  [Blend modes: glow and shade](blend-modes.md)
