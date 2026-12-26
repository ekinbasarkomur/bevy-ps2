# Textures that move

Category: [Features](README.md) › Lighting and effects

## What it is

A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a
waterfall. The mesh stays as it is; a number is added to its texture coordinates when it
is drawn. The game can also place the texture itself, for a dial or a display that
scrolls in steps.

## Turn it on

Put a [`UvScroll`](../reference.md#uvscroll) beside a textured
[`Mesh3d`](../reference.md#mesh3d) whose texture repeats (which is what `Mesh3d` does
unless `repeat` is set to false). From Blender, the object properties `ScrollU` and
`ScrollV` do the same. A game without a `UvScroll` pays nothing: the one system that
moves the offsets finds none and returns.

## Smallest example

```rust
use bevy_ps2::UvScroll;

let water = display.load_image_asset("water.qoi").expect("water.qoi");
let mut pond = Mesh3d::new(pond_mesh, Color(255, 255, 255)).textured(water);
pond.unlit = true;
// A quarter of the texture's width a second across, a tenth of its height down.
commands.spawn((pond, UvScroll::new(Vec2::new(0.25, 0.1)), Transform::default()));
```

## Settings and defaults

| Setting | Default (`UvScroll::new(speed)`) | What it is |
|---|---|---|
| `speed` | | Turns of the texture a second, across and down: 1.0 slides the whole picture past once a second. The picture moves towards smaller texture coordinates; a negative speed moves it the other way |
| `offset` | (0, 0) | What is added to the texture coordinates right now. Moved along by `speed`; with `speed` at zero, written by the game. The engine keeps it within 0..1 (−0.25 becomes 0.75) |

Change `speed` at any time: a belt that stops, a river that rises.

## Blender properties

- [`ScrollU`](../properties/ScrollU.md): widths of the texture a second, across.
- [`ScrollV`](../properties/ScrollV.md): heights of the texture a second, down.

## Example program

- [`mist`](../examples/mist.md): a pond whose texture slides; the checks move it by
  hand, a sixteenth of a turn at a time, and read the texel under one pixel.

## Used in

Every example in which `UvScroll` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`mist`](../examples/mist.md) | `UvScroll` at `examples/mist/src/lib.rs` line 200 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and on the web.
- On a console, in a game with [fog](fog.md), such a mesh goes to the vector unit with
  the program fog uses: 73 cycles a triangle instead of 70 (85 instead of 82 with
  coloured lights), counted on a model of the vector unit. In a game **without** fog
  the main CPU draws the mesh instead: fine for a pond, dear for a whole level.
- A `UvScroll` whose offset is zero (at rest) is drawn by the ordinary program.
- The texture should tile: its left edge must continue its right edge (and top continue
  bottom, if it moves that way).
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels. A 64-texel texture can repeat 30 times across one mesh;
  a 256-texel one, 7 times.

## Guide and reference

- Guide: [Effects: Water and other moving textures](../effects.md#water-and-other-moving-textures),
  [what a moving texture costs](../effects.md#what-a-moving-texture-costs)
- Reference: [`UvScroll`](../reference.md#uvscroll), [`Mesh3d`](../reference.md#mesh3d)
- Related features: [Fog by distance](fog.md), [Materials](materials.md),
  [Blend modes: glow and shade](blend-modes.md)
