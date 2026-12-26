# Sprites

Category: [Features](README.md) › Drawing 2D

## What it is

A `Sprite` is a rectangle with a picture on it, mixed over what is behind it by the
picture's alpha. It can be tinted, faded, stretched, cut down to a part of its texture,
and mirrored with a `Flip`.

## Turn it on

Load a texture through the [`Display`](../reference.md#display) resource, then spawn a
[`Sprite`](../reference.md#sprite) with a `Transform`. Drawing sprites is part of every
game that adds `Ps2Plugin`. [`Flip`](../reference.md#flip) is a component beside the
sprite.

## Smallest example

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hero = display.load_image_asset("hero.qoi").expect("hero.qoi is missing");
    commands.spawn((
        Sprite::new(hero, Vec2::splat(48.0)),
        Flip::X,                               // mirrored left to right
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
}
```

## Settings and defaults

| Setting | Default (`Sprite::new(texture, size)`) | What it is |
|---|---|---|
| `texture` | | A [`TextureId`](../reference.md#textureid) from one of `Display`'s loaders |
| `size` | | Width and height on screen in pixels; the texture is stretched to fit, without smoothing |
| `region` | `None` | The part of the texture to show, as (left, top, right, bottom) in texels; `None` is all of it |
| `tint` | white | Multiplies the texture's colour |
| `opacity` | 255 | 255 is as opaque as the texture says, 0 invisible |
| `Flip { x, y }` (component) | not mirrored | `Flip::X` and `Flip::Y` are the two alone |
| `Display::load_image_asset(name)` | | A `.qoi` picture of the game's `assets/` (a `.png` there is converted by the build) |
| `Display::load_image(&image)`, `load_texture(width, height, &pixels)` | | A decoded [`Image`](../reference.md#image), or pixels made in code |

## Blender properties

None: this is set in code. One file name matters: a picture named
[`<picture>.full.png`](../properties/full-png.md) keeps all its colours instead of being
reduced to a palette.

## Example program

- [`sprites`](../examples/sprites.md): sprites at several sizes, tints and opacities.
- [`pictures`](../examples/pictures.md): pictures loaded from QOI files, and one built
  into the program.
- [`forage`](../examples/forage.md): a top-down game of sprites over quads and under text.
- [`tiles`](../examples/tiles.md): a sprite mirrored with `Flip` when it walks left.

## Used in

Every example in which `Sprite`, `Flip` or `TextureId` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bigvram`](../examples/bigvram.md) | `Sprite` at `examples/bigvram/src/lib.rs` line 136; `TextureId` at line 112 |  |
| [`bilin`](../examples/bilin.md) | `Sprite` at `examples/bilin/src/lib.rs` line 94 |  |
| [`extras`](../examples/extras.md) | `TextureId` at `examples/extras/src/lib.rs` line 197 |  |
| [`forage`](../examples/forage.md) | `Sprite` at `examples/forage/src/lib.rs` line 252; `TextureId` at line 296 |  |
| [`gleamway`](../examples/gleamway.md) | `TextureId` at `examples/gleamway/src/lib.rs` line 254 |  |
| [`levels`](../examples/levels.md) | `Sprite` at `examples/levels/src/lib.rs` line 234; `TextureId` at line 125 |  |
| [`mixes`](../examples/mixes.md) | `Sprite` at `examples/mixes/src/lib.rs` line 191 |  |
| [`pictures`](../examples/pictures.md) | `Sprite` at `examples/pictures/src/lib.rs` line 82 |  |
| [`sprites`](../examples/sprites.md) | `Sprite` at `examples/sprites/src/lib.rs` line 108 |  |
| [`tiles`](../examples/tiles.md) | `Flip` at `examples/tiles/src/lib.rs` line 466 |  |
| [`tweens`](../examples/tweens.md) | `Sprite` at `examples/tweens/src/lib.rs` line 273 |  |

## Cost and limits

- Console status: sprites with transparency, tint and regions are **run on a real
  PlayStation 2**, with pictures the same pixel for pixel on all three platforms.
  `Flip` is **built for the console, not run on one yet**.
- Sprites cost video memory more than time: about 1.5 MB is left for textures in a 2D
  game. A picture with at most 256 colours is stored as a palette texture, a quarter of
  the size. Textures cannot be freed one by one, only all those loaded since a mark.
- A large half-transparent sprite makes the graphics chip read and write every pixel
  again: a few are fine, layers of them are not.
- No rotation and no smooth scaling. A mirrored sprite is exact to the texel at 1 to 8
  times its size in whole multiples. Do not mirror with a negative `Transform::scale`.

## Guide and reference

- Guide: [2D games: 1. Mirror a sprite](../2d.md#1-mirror-a-sprite),
  [2D games: 2. Pictures from a sheet](../2d.md#2-pictures-from-a-sheet),
  [Assets](../assets.md#what-goes-in-what-comes-out)
- Reference: [`Sprite`](../reference.md#sprite), [`Flip`](../reference.md#flip),
  [`TextureId`](../reference.md#textureid), [`Image`](../reference.md#image),
  [`Display`](../reference.md#display)
- Related features: [Sprite sheets and animation](sprite-animation.md),
  [Rectangles](quads.md), [Blend modes: glow and shade](blend-modes.md)
