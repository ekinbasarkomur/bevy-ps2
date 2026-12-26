# Text

Category: [Features](README.md) › Drawing 2D

## What it is

A `Text` draws words in the engine's built-in font: capitals, digits and punctuation,
every character the same width. A `TextStyle` beside it lines the text up left or right,
wraps it at a width, and gives it a shadow, an outline or a font of your own.

## Turn it on

Spawn a [`Text`](../reference.md#text) with a `Transform`; that is part of every game
with `Ps2Plugin`. Add a [`TextStyle`](../reference.md#textstyle) for layout. The styled
drawing is a job enlisted when the first `TextStyle` appears: a game without one has
none of that code.

## Smallest example

```rust
use bevy_ps2::{Align, Color, Text, TextStyle, VAlign};

commands.spawn((
    Text::new("Lives 3", 2, Color(255, 255, 255)),      // words, scale, colour
    TextStyle { align: Align::Left, valign: VAlign::Top,
                shadow: Some(Color(0, 0, 0)), ..Default::default() },
    Transform::from_xyz(-300.0, 240.0, 10.0),
));
```

## Settings and defaults

`Text::new` takes all three of its fields. Everything in a `TextStyle` is off by default.

| Setting | Default | What it is |
|---|---|---|
| `Text::text` | | The words. `\n` starts a new line. Small letters are drawn as capitals in the built-in font, anything it does not have as `?` |
| `Text::scale` | | Each character is `8 * scale` pixels wide and tall |
| `Text::color` | | A [`Color`](../reference.md#color) |
| `TextStyle::align` | `Centre` | `Left`: every line starts at the entity; `Right`: every line ends at it |
| `TextStyle::valign` | `Centre` | `Top` or `Bottom`: where the lines together are relative to the entity |
| `TextStyle::wrap` | 0 | Lines longer than this many pixels are broken between words; 0 is never |
| `TextStyle::shadow` | `None` | A copy in this colour one font pixel right and down, behind the text |
| `TextStyle::outline` | `None` | Copies one font pixel up, down, left and right, behind the text |
| `TextStyle::font` | `None` | A [font from a picture](fonts.md); `None` is the built-in one |

`display.measure_text(text, scale, &style)` gives the width and height in pixels that a
text takes with a style, for fitting a box to it.

## Blender properties

None: this is set in code.

## Example program

- [`sprites`](../examples/sprites.md): the built-in font beside sprites, with a counter.
- [`bricks`](../examples/bricks.md): a score and messages in a game of quads.
- [`tiles`](../examples/tiles.md): a HUD lined up left and right, wrapped in a box, with
  a shadow and an outline.

## Cost and limits

- Console status: `Text` in the built-in font is **run on a real PlayStation 2**.
  `TextStyle` (alignment, wrapping, shadow, outline) is **built for the console, not run
  on one yet**.
- Text is one sprite per character. A shadow doubles that and an outline makes it five
  times: keep them for short lines.
- Write to `text.text` only when the words change: `format!` allocates, and writing
  marks the component as changed.
- A `Text` of several lines without a style is centred as a block; with a style every
  line is lined up by itself.
- No kerning, and sizes are whole multiples only.

## Guide and reference

- Guide: [2D games: 6. Text: measure, line up, wrap, shadow](../2d.md#6-text-measure-line-up-wrap-shadow)
- Reference: [`Text`](../reference.md#text), [`TextStyle`](../reference.md#textstyle),
  [`Align`](../reference.md#align), [`VAlign`](../reference.md#valign)
- Related features: [Fonts from a picture](fonts.md),
  [A text box that types](text-box.md), [Menus](menus.md)
