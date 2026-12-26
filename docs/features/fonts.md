# Fonts from a picture

Category: [Features](README.md) › Drawing 2D

## What it is

The built-in font has capitals only and every character is 8 pixels wide. A font made
from a picture can have small letters, your own drawing, and characters of their own
widths. Any `Text` uses it through its `TextStyle`.

## Turn it on

Draw the font, load it with `Display::load_font_image` (or `load_font`), and put the
[`FontId`](../reference.md#fontid) you get into `TextStyle::font`. A game that loads no
font draws exactly what it drew before.

## Smallest example

```rust
let picture = Image::from_qoi(&ps2_rt::fs::asset("font.qoi")?)?;
// 8x10 texel cells; each character's width is measured from the picture.
let font = display.load_font_image(&picture, (8, 10));

commands.spawn((
    Text::new("Hello, world", 2, WHITE),
    TextStyle { font: Some(font), ..Default::default() },
    Transform::default(),
));
```

The picture holds the 95 characters from space to `~` (ASCII 32 to 126) in a grid of
cells, **sixteen to a row, six rows**, in ASCII order, each character at the **left** of
its cell, white on transparent. For 8x10 cells that is a picture of 128x60.

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `display.load_font_image(&image, cell)` | | A font from a decoded picture. Each character is as wide as its drawing plus one texel; the space is half a cell |
| `display.load_font(texture, cell, &widths)` | | The same from a texture, with the 95 widths given by you, in texels |
| `cell` | | Width and height of one cell, in texels |
| `TextStyle::font` | `None` | `None` is the built-in font |
| `Text::scale` | | Whole multiples, as before: 16x20 pixel cells at 2 for an 8x10 font |

White characters take the text's colour; a font drawn in colours shows them when the
text is white.

## Blender properties

None: this is set in code.

## Example program

- [`tiles`](../examples/tiles.md): a HUD in a font made from a picture, with lower-case
  letters of their own widths.

## Used in

Every example in which `FontId` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`tiles`](../examples/tiles.md) | `FontId` at `examples/tiles/src/lib.rs` line 386 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. Checked on PC and web.
- A font is one texture in video memory. It is unloaded with the textures loaded since a
  mark (`Display::unload_since`); a text whose font is gone is drawn in the built-in one.
- Text is still one sprite per character.
- 95 characters only: ASCII from space to `~`. A character the font does not have is
  drawn as its `?`.
- No kerning, and no sizes that are not whole multiples.

## Guide and reference

- Guide: [2D games: 7. A font of your own](../2d.md#7-a-font-of-your-own)
- Reference: [`FontId`](../reference.md#fontid),
  [`TextStyle`](../reference.md#textstyle), [`Display`](../reference.md#display),
  [`Image`](../reference.md#image)
- Related features: [Text](text.md), [Sprites](sprites.md),
  [Assets by name](assets.md)
