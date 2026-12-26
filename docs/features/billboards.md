# Billboards

Category: [Features](README.md) › Drawing 3D and models

## What it is

A `Billboard` is a picture with a place in the 3D world that always faces the camera: a
far tree, a pickup, a puff of smoke. Its size is in metres, it shrinks with distance,
and what stands in front of it hides it.

## Turn it on

Spawn a [`Billboard`](../reference.md#billboard) with a `Transform`. Its work is a job
enlisted when the first `Billboard` appears: a game without one has no code for it.

## Smallest example

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let tree = display.load_image_asset("tree.qoi").unwrap();
    commands.spawn((
        // Two metres wide, three high, standing on its entity's place.
        Billboard::new(tree, Vec2::new(2.0, 3.0)).standing(),
        Transform::from_xyz(4.0, 0.0, -12.0),
    ));
}
```

## Settings and defaults

| Setting | Default (`Billboard::new(texture, size)`) | What it is |
|---|---|---|
| `texture`, `size` | | The picture, and its width and height in metres (times the entity's scale) |
| `region` (`.region((left, top, right, bottom))`) | `None` | Only this part of the texture, in texels |
| `tint`, `opacity` | white, 255 | Multiplies the texture's colour; how opaque it is |
| `offset` | (0, 0) | Where the picture is relative to the entity, in widths and heights: (0, 0.5) stands on it |
| `upright` | `false` | Turn only about the vertical axis, or face the camera fully |
| `cutout` | `Some(128)` | Pixels with alpha below this are left out. `None`: soft, mixed over what is behind |
| `.standing()` | | Sets `upright` and stands the picture on the entity's place: a tree |
| `.soft()` | | Sets `cutout` to `None`: smoke, a glow |

With a [`SpriteAnimation`](../reference.md#spriteanimation) on the same entity and no
`Sprite`, the billboard shows that animation's frames.

## Blender properties

None: this is set in code. To place billboards from a level, spawn them at
[markers](../properties/marker-names.md).

## Example program

- [`extras`](../examples/extras.md): three upright cards, one that faces the camera
  fully, one hidden inside a box, a soft see-through one, and one that shows a
  `SpriteAnimation`.

## Used in

Every example in which `Billboard` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `Billboard` at `examples/extras/src/lib.rs` line 241 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and in a browser.
- One sprite of the graphics chip each: five register writes and no vector-unit work
  (worked out, not measured). `FrameStats::billboards` counts the ones drawn.
- Billboards are drawn after all the meshes, see-through ones included: a billboard
  behind a window is drawn over the glass's tint.
- A billboard has one depth all over: sloping ground cuts a large one along a straight
  line. It stays upright on the screen when the camera rolls.
- No light falls on billboards: use `tint`.

## Guide and reference

- Guide: [More for models: 1. Billboards](../models.md#1-billboards)
- Reference: [`Billboard`](../reference.md#billboard),
  [`FrameStats`](../reference.md#framestats)
- Related features: [Sprite sheets and animation](sprite-animation.md),
  [Particles](particles.md), [Level of detail by distance](lod.md)
