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

## Used in

Every example in which `Text`, `TextStyle`, `Align` or `VAlign` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Text` at `examples/aim/src/lib.rs` line 264 |  |
| [`aim-targets`](../examples/aim-targets.md) | `Text` at `examples/aim-targets/src/lib.rs` line 213 |  |
| [`assets`](../examples/assets.md) | `Text` at `examples/assets/src/lib.rs` line 90 |  |
| [`auto-lod`](../examples/auto-lod.md) | `Text` at `examples/auto-lod/src/lib.rs` line 134 |  |
| [`beep`](../examples/beep.md) | `Text` at `examples/beep/src/lib.rs` line 54 |  |
| [`bigvram`](../examples/bigvram.md) | `Text` at `examples/bigvram/src/lib.rs` line 154 |  |
| [`bricks`](../examples/bricks.md) | `Text` at `examples/bricks/src/lib.rs` line 190 |  |
| [`bumps`](../examples/bumps.md) | `Text` at `examples/bumps/src/lib.rs` line 361 |  |
| [`cameras`](../examples/cameras.md) | `Text` at `examples/cameras/src/lib.rs` line 293 |  |
| [`climb`](../examples/climb.md) | `Text` at `examples/climb/src/lib.rs` line 255 |  |
| [`cubes`](../examples/cubes.md) | `Text` at `examples/cubes/src/lib.rs` line 85 |  |
| [`display`](../examples/display.md) | `Text` at `examples/display/src/lib.rs` line 134 |  |
| [`dusk`](../examples/dusk.md) | `Text` at `examples/dusk/src/lib.rs` line 137 |  |
| [`echoes`](../examples/echoes.md) | `Text` at `examples/echoes/src/lib.rs` line 129 |  |
| [`embers`](../examples/embers.md) | `Text` at `examples/embers/src/lib.rs` line 242 |  |
| [`feet`](../examples/feet.md) | `Text` at `examples/feet/src/lib.rs` line 235 |  |
| [`fog`](../examples/fog.md) | `Text` at `examples/fog/src/lib.rs` line 131 |  |
| [`forage`](../examples/forage.md) | `Text` at `examples/forage/src/lib.rs` line 278 |  |
| [`gallery`](../examples/gallery.md) | `Text` at `examples/gallery/src/lib.rs` line 141 |  |
| [`gleamway`](../examples/gleamway.md) | `Text` at `examples/gleamway/src/demo.rs` line 346; `TextStyle` at line 476; `Align` at `examples/gleamway/src/lib.rs` line 777; `VAlign` at line 778 |  |
| [`hopper`](../examples/hopper.md) | `Text` at `examples/hopper/src/lib.rs` line 192 |  |
| [`jukebox`](../examples/jukebox.md) | `Text` at `examples/jukebox/src/lib.rs` line 142 |  |
| [`lantern`](../examples/lantern.md) | `Text` at `examples/lantern/src/lib.rs` line 318 |  |
| [`launches`](../examples/launches.md) | `Text` at `examples/launches/src/lib.rs` line 138 |  |
| [`layers`](../examples/layers.md) | `Text` at `examples/layers/src/lib.rs` line 146 |  |
| [`ledges`](../examples/ledges.md) | `Text` at `examples/ledges/src/lib.rs` line 265 |  |
| [`levels`](../examples/levels.md) | `Text` at `examples/levels/src/lib.rs` line 253 |  |
| [`menu`](../examples/menu.md) | `Text` at `examples/menu/src/lib.rs` line 183 |  |
| [`mist`](../examples/mist.md) | `Text` at `examples/mist/src/lib.rs` line 206 |  |
| [`mixes`](../examples/mixes.md) | `Text` at `examples/mixes/src/lib.rs` line 209 |  |
| [`models`](../examples/models.md) | `Text` at `examples/models/src/lib.rs` line 112 |  |
| [`motor`](../examples/motor.md) | `Text` at `examples/motor/src/lib.rs` line 386 |  |
| [`music`](../examples/music.md) | `Text` at `examples/music/src/lib.rs` line 51 |  |
| [`pictures`](../examples/pictures.md) | `Text` at `examples/pictures/src/lib.rs` line 107 |  |
| [`players`](../examples/players.md) | `Text` at `examples/players/src/lib.rs` line 181 |  |
| [`puppet`](../examples/puppet.md) | `Text` at `examples/puppet/src/lib.rs` line 120 |  |
| [`rally`](../examples/rally.md) | `Text` at `examples/rally/src/lib.rs` line 223 |  |
| [`saves`](../examples/saves.md) | `Text` at `examples/saves/src/lib.rs` line 32 |  |
| [`scene`](../examples/scene.md) | `Text` at `examples/scene/src/lib.rs` line 93 |  |
| [`screens`](../examples/screens.md) | `Text` at `examples/screens/src/lib.rs` line 372; `TextStyle` at line 501; `Align` at line 502; `VAlign` at line 503 |  |
| [`slots`](../examples/slots.md) | `Text` at `examples/slots/src/lib.rs` line 210 |  |
| [`sparks`](../examples/sparks.md) | `Text` at `examples/sparks/src/lib.rs` line 113 |  |
| [`sprites`](../examples/sprites.md) | `Text` at `examples/sprites/src/lib.rs` line 136 |  |
| [`stress`](../examples/stress.md) | `Text` at `examples/stress/src/lib.rs` line 119 |  |
| [`sweeps`](../examples/sweeps.md) | `Text` at `examples/sweeps/src/lib.rs` line 240 |  |
| [`targets`](../examples/targets.md) | `Text` at `examples/targets/src/lib.rs` line 320 |  |
| [`tiles`](../examples/tiles.md) | `Text` at `examples/tiles/src/lib.rs` line 486; `TextStyle` at line 479; `Align` at line 481; `VAlign` at line 482 |  |
| [`tweens`](../examples/tweens.md) | `Text` at `examples/tweens/src/lib.rs` line 181 |  |
| [`walker`](../examples/walker.md) | `Text` at `examples/walker/src/lib.rs` line 312 |  |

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
