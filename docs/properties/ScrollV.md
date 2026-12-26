# `ScrollV`

Category: [Properties](README.md) › Rendering and materials

## What it does

The object's texture slides **down** it, all the time: a waterfall, rain on glass, a belt.
The mesh stays as it is.

## Where to put it in Blender

On a **mesh object** whose material has a texture that tiles (Image Texture, extension
**Repeat**, which is Blender's default): Object tab → Custom Properties → New.

## Value and default

| | |
|---|---|
| Value | A number: heights of the texture a second. 0.1 slides the picture a tenth of its height a second; negative goes the other way |
| Default | 0: the texture does not move down |

## What it becomes in the game

The y of `speed` in a [`UvScroll`](../reference.md#uvscroll) on each drawn part of the
object. [`ScrollU`](ScrollU.md) on the same object is the x of the same component. See
[Textures that move](../features/moving-textures.md).

## Example

In Blender, on the object `Waterfall`:

```text
ScrollV = 0.1
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((waterfall, UvScroll::new(Vec2::new(0.0, 0.1)), Transform::default()));
```

## Shown by

No example shows this yet. [`mist`](../examples/mist.md) puts a `UvScroll` on its pond in
code and checks that the texture moves.

## Used in

Every example in which `"ScrollV"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

**None.** No example's code or assets have it.

## Limits and messages

- Console status: built for the console, not run on one yet. There a mesh with a moving
  texture is drawn by the main CPU in a game without fog.
- The value must be a number: text does nothing. With both `ScrollU` and `ScrollV` at
  0 the object gets no `UvScroll`.
- The texture's top edge must continue its bottom edge, or a seam slides down.
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels.
- The converter prints nothing for it: the property travels as a plain number.
- The guide:
  [Water and other moving textures](../effects.md#water-and-other-moving-textures).
