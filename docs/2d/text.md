# Text

A [`Text`](../reference.md#text) draws words. Every game needs a few: a score, a title, a
hint, a number that helps you find a bug. The engine has a font built in, so there is
nothing to load: capitals, digits and punctuation, every character in a square cell of 8
by 8 pixels.

## The smallest text

From the `sprites` example:

From `examples/sprites/src/lib.rs`, lines 134-142:

```rust
// Text at three sizes.
commands.spawn((
    Text::new("BEVY ON THE PS2", 3, Color(255, 255, 255)),
    Transform::from_xyz(0.0, -40.0, 3.0),
));
commands.spawn((
    Text::new("Textures, text & blending: 100%", 2, Color(255, 210, 80)),
    Transform::from_xyz(0.0, -90.0, 3.0),
));
```

`Text::new` takes all three of its fields:

- the words;
- the **scale**, a whole number: each character is `8 * scale` pixels wide and tall, so
  24 pixels at scale 3 and 16 at scale 2;
- the colour.

The `Transform` is where the **middle** of the text is, and its layer. A text needs no
width: it is as wide as its characters, `8 * scale` pixels each.

The built-in font has no small letters: `"Textures, text & blending: 100%"` is drawn in
capitals (see the picture of [the `sprites` example](pictures.md#the-sprites-example)). A character it does not have at all is
drawn as `?`. A `\n` in the words starts a new line.

## Changing the words

A text is a component like any other: a system changes its `text` field. `sprites` marks
one text with a component of its own, `Counter`, and rewrites it every frame:

From `examples/sprites/src/lib.rs`, lines 147-151:

```rust
commands.spawn((
    Counter,
    Text::new("FRAME 0000", 2, Color(120, 255, 160)),
    Transform::from_xyz(0.0, -190.0, 3.0),
));
```

From `examples/sprites/src/lib.rs`, lines 170-172:

```rust
if let Ok(mut text) = counter.single_mut() {
    text.text = format!("FRAME {:04}", stats.frame % 10_000);
}
```

That is fine for one short line. But `format!` allocates memory, and writing to a
component marks it as changed, so the better habit is to write **only when the words
change**. `tiles` remembers the last number it showed:

From `examples/tiles/src/lib.rs`:

```rust
/// Rewrites the distance when it has changed.
fn hud(chicks: Query<&Chick>, mut labels: Query<&mut Text, With<Walked>>, mut shown: Local<u32>) {
    let (Ok(chick), Ok(mut label)) = (chicks.single(), labels.single_mut()) else {
        return;
    };
    // To the nearest pixel: hundreds of steps of 3 pixels add up to 801 on one machine and
    // to 800.996 on a console, whose sums are cut off instead of rounded.
    let walked = (chick.walked + 0.5) as u32;
    if *shown != walked {
        *shown = walked;
        label.text = format!("Walked {:04}", walked % 10_000);
    }
}
```

`Local<u32>` is a value that belongs to this system and is kept from frame to frame.

## Layout with `TextStyle`

A `Text` alone is always centred on its entity. For anything else, put a
[`TextStyle`](../reference.md#textstyle) component beside it: set the fields you want and
leave the rest to `..Default::default()`. The HUD of `tiles` starts with one style that
its texts share, and a closure for "stays put on the screen, at this place":

From `examples/tiles/src/lib.rs`, lines 477-502:

```rust
// Everything from here on is the HUD: it stays put on the screen.
let hud = |x: f32, y: f32, z: f32| (Parallax::FIXED, Transform::from_xyz(x, top - y, z));
let words = TextStyle {
    font: Some(font),
    align: Align::Left,
    valign: VAlign::Top,
    ..Default::default()
};
commands.spawn((
    Text::new("Tile Trot", 2, INK),
    TextStyle {
        shadow: Some(SHADE),
        ..words
    },
    hud(-310.0, 10.0, 10.0),
));
commands.spawn((
    Walked,
    Text::new("Walked 0000", 2, INK),
    TextStyle {
        align: Align::Right,
        outline: Some(SHADE),
        ..words
    },
    hud(310.0, 10.0, 10.0),
));
```

- `align: Align::Left` and `valign: VAlign::Top`: the entity is the text's **top-left
  corner** instead of its middle. That is how to put a title 10 pixels from the screen's
  corner without knowing how long it is.
- `..words` copies the shared style; each text then changes one field.
- "Tile Trot" adds a `shadow`: a copy of the text in the colour `SHADE`, one font pixel
  right and down, drawn behind it. One font pixel is `scale` screen pixels: 2 here.
- "Walked 0000" is `Align::Right`: the entity is its top-**right** corner, so the number
  can grow to the left and never leaves the screen. It has an `outline`: four copies in
  `SHADE`, one font pixel up, down, left and right, behind the text.
- `font: Some(font)` is a [font from a picture](#fonts-from-a-picture); with `None` the
  same layout works in the built-in font.

## Wrapping, and a box that fits

`wrap` breaks long text into lines. To draw a panel behind it you need to know how tall
the wrapped text became: `display.measure_text` says so, for a text, a scale and a style.

From `examples/tiles/src/lib.rs`, lines 503-517:

```rust
// The words in a box: the box is made to fit what the words measure when wrapped.
let wrapped = TextStyle {
    wrap: HINT_WIDTH,
    ..words
};
let (_, height) = display.measure_text(HINT, 2, &wrapped);
let box_size = Vec2::new(HINT_WIDTH as f32 + 16.0, height as f32 + 16.0);
commands.spawn((
    Quad {
        size: box_size,
        color: PANEL,
    },
    hud(-312.0 + box_size.x / 2.0, 36.0 + box_size.y / 2.0, 9.0),
));
commands.spawn((Text::new(HINT, 2, INK), wrapped, hud(-304.0, 44.0, 10.0)));
```

- `wrap: HINT_WIDTH` (284): no line is wider than 284 pixels. Lines are broken between
  words; a single word longer than the box is cut.
- `measure_text(HINT, 2, &wrapped)` returns the width of the widest line and the height
  of all lines together, in pixels. The style matters, since wrapping and the font change
  the size.
- The `Quad` is made 16 pixels larger each way than the words, and placed by its middle
  (hence the `box_size.x / 2.0`), at z 9; the words go on top at z 10, 8 pixels in from
  the box's corner.

![The tiles example: a title with a shadow at the top left, a counter at the top right, a dark box of wrapped text, and a box with mirrored chicks and three labels](../images/2d/tiles-as-it-is.png)
*`tiles`: the title has a shadow, "Walked" an outline and its right end fixed, and the
hint is wrapped at 284 pixels in a box measured to fit it.*

## Lining up lines

The second box of `tiles` shows the three alignments on texts of two lines, in the
built-in font:

From `examples/tiles/src/lib.rs`, lines 542-566:

```rust
let plain = TextStyle {
    valign: VAlign::Top,
    ..Default::default()
};
commands.spawn((
    Text::new("LEFT\nALIGNED", 1, INK),
    TextStyle {
        align: Align::Left,
        ..plain
    },
    hud(64.0, 116.0, 10.0),
));
commands.spawn((
    Text::new("RIGHT\nALIGNED LINES", 1, INK),
    TextStyle {
        align: Align::Right,
        ..plain
    },
    hud(304.0, 116.0, 10.0),
));
commands.spawn((
    Text::new("CENTRED\nTOO", 1, INK),
    plain,
    hud(184.0, 136.0, 10.0),
));
```

With a style, **every line is lined up by itself**: the two lines of "RIGHT\nALIGNED
LINES" both end at x = 304. One difference to know: a `Text` of several lines *without*
a style keeps an older rule: the block as a whole is centred on the entity, and its lines
all start at the block's left edge.

## Settings and defaults

Everything in a `TextStyle` is off by default.

| Setting | Default | What it is |
|---|---|---|
| `Text::text` | | The words. `\n` starts a new line. Small letters are drawn as capitals in the built-in font, anything it does not have as `?` |
| `Text::scale` | | Each character is `8 * scale` pixels wide and tall (in a picture font: its cell times the scale) |
| `Text::color` | | A [`Color`](../reference.md#color) |
| `TextStyle::align` | `Centre` | `Left`: every line starts at the entity. `Centre`: every line is centred on it. `Right`: every line ends at it |
| `TextStyle::valign` | `Centre` | `Top`: the first line's top is at the entity. `Centre`: the lines together are centred on it. `Bottom`: the last line's bottom is at it |
| `TextStyle::wrap` | 0 | Lines longer than this many pixels are broken between words (a word longer than the box is cut). 0: only `\n` breaks a line |
| `TextStyle::shadow` | `None` | A copy in this colour one font pixel right and down, behind the text |
| `TextStyle::outline` | `None` | Copies in this colour one font pixel up, down, left and right, behind the text |
| `TextStyle::font` | `None` | A [font from a picture](#fonts-from-a-picture); `None` is the built-in one |
| `display.measure_text(text, scale, &style)` | | The width and height in pixels that a text takes with a style. For plain text pass `&TextStyle::default()` |

The styled drawing is a piece of the engine that is taken in when the first `TextStyle`
appears: a game without one has none of that code.

## Try changing

Every row was run: the first two in `sprites` (12 checks), the others in `tiles` (29).

| Change | What you see | What the checks report |
|---|---|---|
| In `sprites`, the headline's scale `3` → `4` | Characters of 32 pixels instead of 24; the line is longer and still centred | "text is drawn" fails (it looks for the first letter where a scale-3 line starts), and the picture check |
| In `sprites`, `"BEVY ON\nTHE PS2"` | Two lines, the block of them centred on the same point | "text is drawn" fails, and the picture check |
| In `tiles`, `HINT_WIDTH` `284` → `150` | The hint is wrapped into six short lines, and its box, which is measured, is narrower and taller (picture below) | "long text is wrapped into lines no wider than its box" still passes. "the clouds scroll at a quarter of the camera's speed" fails, because the taller box now covers the cloud that check reads; and the picture check |
| In `tiles`, "Walked" gets `align: Align::Left` instead of `Right` | The counter starts at x = 310, ten pixels from the right edge, and runs off the screen | "an outline is drawn around the letters" fails (it reads a pixel of that text), and the picture check |
| In `tiles`, `shadow: None` and `outline: None` | Thinner title and counter, harder to read over the sky | "a shadow is drawn one font pixel right and down" and "an outline is drawn around the letters" fail, and the picture check |
| In `tiles`, `font: None` in the shared style | The HUD in the built-in font: all capitals, every character 16 pixels wide, so the hint needs five lines and its box grows to fit (picture under [Fonts from a picture](#fonts-from-a-picture)) | "a shadow is drawn one font pixel right and down" fails, and the picture check |

![The tiles example with the hint wrapped into six short lines in a narrow, tall box](../images/2d/tiles-wrap-150.png)
*`tiles` with `HINT_WIDTH` at 150: the box follows the text, because it is made from
`measure_text`.*

## Common mistakes

- **Small letters come out as capitals:** the built-in font has capitals only. Use a
  [font from a picture](#fonts-from-a-picture) for small letters.
- **A `{`, `~` or an accented letter shows as `?`:** the built-in font has the characters
  from space to `_` only (`Font::cell` in `crates/ps2-gs/src/font.rs`).
- **The text is not where you put it:** a plain `Text` is placed by its middle, so a
  longer text grows both ways. For a text that starts at a fixed place, add a `TextStyle`
  with `align: Align::Left`.
- **A score jumps about as its digits change:** the same cause. Line it up left or
  right, or write a fixed number of digits (`{:04}`), as the examples do.
- **The frame rate drops with a lot of text:** every character is a sprite. A shadow
  doubles them and an outline makes it five times: keep those for short lines.
- **Memory is used every frame:** `format!` in a system that runs every frame. Write to
  `text.text` only when the value has changed.

## Used in

Every example in which `Text`, `TextStyle`, `Align` or `VAlign` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](../characters/intent.md#the-actors-example) | `Text` at `examples/actors/src/lib.rs` line 282 | The words on its screen |
| [`aim`](../aim/assist.md#the-aim-example) | `Text` at `examples/aim/src/lib.rs` line 264 | Lines of read-out at the top, filled in while it runs |
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | `Text` at `examples/aim-targets/src/lib.rs` line 213 | Lines of read-out at the top, filled in while it runs |
| [`assets`](../assets.md#the-assets-example) | `Text` at `examples/assets/src/lib.rs` line 90 | The names of the three files it loaded |
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | `Text` at `examples/auto-lod/src/lib.rs` line 136 | One read-out line at the top |
| [`beep`](../audio.md#the-beep-example) | `Text` at `examples/beep/src/lib.rs` line 54 | The title "SOUND TEST" at scale 4 |
| [`bigvram`](../measuring/time-and-memory.md#the-bigvram-example) | `Text` at `examples/bigvram/src/lib.rs` line 154 | How much video memory there is and how many textures fit |
| [`blast`](../blast/example.md#the-blast-example) | `Text` at `examples/blast/src/lib.rs` line 362 | The words on its screen |
| [`bot`](../ecs/the-bot.md#the-bot-example) | `Text` at `examples/bot/src/lib.rs` line 197 | The words on its screen |
| [`bricks`](../examples/bricks.md) | `Text` at `examples/bricks/src/lib.rs` line 240 | The score, the lives and a message in the middle |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `Text` at `examples/bumps/src/lib.rs` line 395 | One read-out line at the top |
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | `Text` at `examples/cameras/src/lib.rs` line 306 | The name tag "HERO" and a read-out line |
| [`city`](../city.md#the-city-example) | `Text` at `examples/city/src/lib.rs` line 240 | The words on its screen |
| [`climb`](../climbing/climb.md#the-climb-example) | `Text` at `examples/climb/src/lib.rs` line 255 | One read-out line at the top |
| [`cubes`](../models.md#the-cubes-example) | `Text` at `examples/cubes/src/lib.rs` line 85 | The title under the 3D scene |
| [`display`](../display.md#the-display-example) | `Text` at `examples/display/src/lib.rs` line 134 | A line that is filled in while it runs |
| [`doors`](../levels/flow.md#the-doors-example) | `Text` at `examples/doors/src/lib.rs` line 231 | The words on its screen |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Text` at `examples/draw-distance/src/lib.rs` line 315 | The words on its screen |
| [`dusk`](../lighting/examples.md#the-dusk-example) | `Text` at `examples/dusk/src/lib.rs` line 137 | The example's name in a corner |
| [`echoes`](../audio/volumes-and-places.md#the-echoes-example) | `Text` at `examples/echoes/src/lib.rs` line 129 | The title at scale 4, and small lines filled in while it runs |
| [`embers`](../particles/examples.md#the-embers-example) | `Text` at `examples/embers/src/lib.rs` line 242 | The example's name in a corner, over the particles (z 9) |
| [`feet`](../ik.md#the-feet-example) | `Text` at `examples/feet/src/lib.rs` line 235 | One small read-out line at the top |
| [`fields`](../tiles/examples.md#the-fields-example) | `Text` at `examples/fields/src/lib.rs` line 167 | The words on its screen |
| [`fog`](../effects/fog.md#the-fog-example) | `Text` at `examples/fog/src/lib.rs` line 131 | The example's name in a corner |
| [`forage`](../examples/forage.md) | `Text` at `examples/forage/src/lib.rs` line 278 | The dew counter, the clock and the end-of-round message |
| [`fullcolour`](pictures.md#the-fullcolour-example) | `Text` at `examples/fullcolour/src/lib.rs` line 163 | A title and, under each picture, its file name and its cost |
| [`gallery`](../examples/gallery.md) | `Text` at `examples/gallery/src/lib.rs` line 141 | The name of the prop on show, and a line of details |
| [`gleamway`](../examples/gleamway.md) | `Text` at `examples/gleamway/src/demo.rs` line 346; `TextStyle` at line 476; `Align` at `examples/gleamway/src/lib.rs` line 779; `VAlign` at line 780 | A wrapped, left-aligned text, and `measure_text` in its checks |
| [`grabs`](../climbing.md#the-grabs-example) | `Text` at `examples/grabs/src/lib.rs` line 228 | Lines of read-out at the top, filled in while it runs |
| [`guards`](../sight/guards.md#the-guards-example) | `Text` at `examples/guards/src/lib.rs` line 526 | The words on its screen |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `Text` at `examples/hitboxes/src/lib.rs` line 244 | The words on its screen |
| [`hopper`](../examples/hopper.md) | `Text` at `examples/hopper/src/lib.rs` line 250 | One read-out line at the top |
| [`jukebox`](../audio/music.md#the-jukebox-example) | `Text` at `examples/jukebox/src/lib.rs` line 142 | The title, a status line and small lines of help |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `Text` at `examples/lantern/src/lib.rs` line 318 | The example's name in a corner |
| [`launches`](../assets/files.md#the-launches-example) | `Text` at `examples/launches/src/lib.rs` line 138 | A list of lines spawned from one table, and a line of help |
| [`layers`](../animation/layers.md#the-layers-example) | `Text` at `examples/layers/src/lib.rs` line 162 | One read-out line at the top |
| [`ledges`](../climbing.md#the-ledges-example) | `Text` at `examples/ledges/src/lib.rs` line 265 | One read-out line at the top |
| [`levels`](../levels/example.md#the-levels-example) | `Text` at `examples/levels/src/lib.rs` line 263 | "LOADING" on the loading screen, removed when the state changes |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `Text` at `examples/lifecycle/src/lib.rs` line 498; `TextStyle` at line 499; `Align` at line 500; `VAlign` at line 501 | Titles in the middle of the screen, with a style and an alignment |
| [`lod`](../lod/examples.md#the-lod-example) | `Text` at `examples/lod/src/lib.rs` line 141 | The words on its screen |
| [`lod-props`](../lod/examples.md#the-lod-props-example) | `Text` at `examples/lod-props/src/lib.rs` line 294 | Small lines under the textures, and a read-out line |
| [`menu`](../ui.md#the-menu-example) | `Text` at `examples/menu/src/lib.rs` line 183 | The screens' headings and small lines of help |
| [`mist`](../effects/fog.md#the-mist-example) | `Text` at `examples/mist/src/lib.rs` line 206 | The example's name in a corner |
| [`mixes`](../effects/blend-modes.md#the-mixes-example) | `Text` at `examples/mixes/src/lib.rs` line 209 | The example's name in a corner |
| [`models`](../models/materials.md#the-models-example) | `Text` at `examples/models/src/lib.rs` line 112 | The labels FLAT, SMOOTH and TEXTURED over the three models |
| [`motor`](../characters/intent.md#the-motor-example) | `Text` at `examples/motor/src/lib.rs` line 386 | One read-out line at the top |
| [`moves`](../characters/moves.md#the-moves-example) | `Text` at `examples/moves/src/lib.rs` line 434 | The words on its screen |
| [`music`](../audio/music.md#the-music-example) | `Text` at `examples/music/src/lib.rs` line 51 | The title in the middle |
| [`occluders`](../occluders.md#the-occluders-example) | `Text` at `examples/occluders/src/lib.rs` line 427 | The words on its screen |
| [`pictures`](pictures.md#the-pictures-example) | `Text` at `examples/pictures/src/lib.rs` line 107 | A title and the names of the three files |
| [`platformer`](bodies.md#the-platformer-example) | `Text` at `examples/platformer/src/lib.rs` line 368 | The words on its screen |
| [`players`](../input/more.md#the-players-example) | `Text` at `examples/players/src/lib.rs` line 181 | A counter for each player, in the player's colour |
| [`playground`](../blender/playground.md#the-playground-example) | `Text` at `examples/playground/src/lib.rs` line 190 | The properties of the nearest object, and a line of help |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Text` at `examples/projectiles/src/lib.rs` line 261 | The words on its screen |
| [`puppet`](../animation/bones.md#the-puppet-example) | `Text` at `examples/puppet/src/lib.rs` line 120 | A name line and a line of details, filled in while it runs |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | `Text` at `examples/ragdoll/src/lib.rs` line 440 | The words on its screen |
| [`rally`](../examples/rally.md) | `Text` at `examples/rally/src/lib.rs` line 223 | Its HUD, through a closure that makes white texts |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `Text` at `examples/reactions/src/lib.rs` line 453 | The words on its screen |
| [`rope`](../rope.md#the-rope-example) | `Text` at `examples/rope/src/lib.rs` line 274 | The words on its screen |
| [`saves`](../saves.md#the-saves-example) | `Text` at `examples/saves/src/lib.rs` line 71 | The word SAVING in the middle of the screen |
| [`scene`](../examples/scene.md) | `Text` at `examples/scene/src/lib.rs` line 93 | A line of help under the scene |
| [`screens`](../ui/screens.md#the-screens-example) | `Text` at `examples/screens/src/lib.rs` line 372; `TextStyle` at line 501; `Align` at line 502; `VAlign` at line 503 | Screen headings, and a score lined up right with a shadow |
| [`slots`](../saves/slots-settings-autosave.md#the-slots-example) | `Text` at `examples/slots/src/lib.rs` line 211 | The title, one line for each save slot, and small notes |
| [`sparks`](../particles/examples.md#the-sparks-example) | `Text` at `examples/sparks/src/lib.rs` line 113 | A meter line at the top |
| [`sprites`](pictures.md#the-sprites-example) | `Text` at `examples/sprites/src/lib.rs` line 136 | Three lines at three scales and a frame counter rewritten each frame |
| [`states`](../animation/states.md#the-states-example) | `Text` at `examples/states/src/lib.rs` line 460 | The words on its screen |
| [`streaming`](../tiles/examples.md#the-streaming-example) | `Text` at `examples/streaming/src/lib.rs` line 134 | The words on its screen |
| [`stress`](../measuring/time-and-memory.md#the-stress-example) | `Text` at `examples/stress/src/lib.rs` line 119 | Small lines filled in while it runs |
| [`surfaces`](../effects.md#the-surfaces-example) | `Text` at `examples/surfaces/src/lib.rs` line 166 | The example's name in a corner |
| [`sweeps`](../collision/sweeps.md#the-sweeps-example) | `Text` at `examples/sweeps/src/lib.rs` line 240 | One read-out line at the top |
| [`targets`](../aim.md#the-targets-example) | `Text` at `examples/targets/src/lib.rs` line 320 | One read-out line at the top |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Text` at `examples/thicket/src/lib.rs` line 173 | The line under the bar: health 3 of 5 |
| [`tiles`](../examples/tiles.md) | `Text` at `examples/tiles/src/lib.rs` line 486; `TextStyle` at line 479; `Align` at line 481; `VAlign` at line 482 | The whole HUD: left, right and centred, wrapped, with shadow, outline and a picture font |
| [`tweens`](../time/tweens.md#the-tweens-example) | `Text` at `examples/tweens/src/lib.rs` line 181 | Labels placed by their left end, worked out from the length of the words |
| [`walker`](../characters.md#the-walker-example) | `Text` at `examples/walker/src/lib.rs` line 318 | One read-out line at the top |

## What it costs

- Console status: `Text` in the built-in font is **run on a real PlayStation 2**.
  `TextStyle` (alignment, wrapping, shadow, outline) has run there too, in
  [`tiles`](../examples/tiles.md#console-status).
- Text is one sprite per character, per copy drawn. A shadow doubles that and an outline
  makes it five times.
- Laying text out takes no memory while the game runs: lines are found again each time
  they are needed.
- No kerning (moving particular pairs of letters closer), and sizes are whole multiples
  only.

## Fonts from a picture

The built-in font has capitals only, and every character is 8 pixels wide, so an `I`
takes as much room as a `W`. A font made from a picture can have small letters, your own
drawing, and characters of their own widths. Any `Text` uses it through its `TextStyle`.

### Draw the picture

Draw the 95 characters from space to `~` (ASCII 32 to 126) into one picture: a grid of
cells, **sixteen to a row, six rows**, in ASCII order, each character at the **left** of
its cell, white on transparent. For cells of 8 by 10 texels that is a picture of 128 by
60.

```text
 16 cells to a row, each 8 texels wide and 10 high
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
|   | ! | " | # | $ | % | & | ' | ( | ) | * | + | , | - | . | / |   row 0: space to /
| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | : | ; | < | = | > | ? |   row 1
| @ | A | B | C | D | E | F | G | H | I | J | K | L | M | N | O |   row 2
| P | Q | R | S | T | U | V | W | X | Y | Z | [ | \ | ] | ^ | _ |   row 3
| ` | a | b | c | d | e | f | g | h | i | j | k | l | m | n | o |   row 4
| p | q | r | s | t | u | v | w | x | y | z | { | | | } | ~ |   |   row 5: 15 characters
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
```

The character sits at the left of its cell because the engine measures each one: a
character is as wide as its drawing, from the left of the cell to its last texel that is
not transparent, plus one texel of space. The space, which has no drawing, is half a cell
wide.

### Load it and use it

`tiles` makes its font's picture in code (a function `font_picture` that returns an
[`Image`](../reference.md#image)) and loads it with one call:

From `examples/tiles/src/lib.rs`, lines 305-306:

```rust
/// Width and height of one cell of the font's picture, in texels.
const FONT_CELL: (u32, u32) = (8, 10);
```

From `examples/tiles/src/lib.rs`, line 421:

```rust
let font = display.load_font_image(&font_picture(), FONT_CELL);
```

`load_font_image(&image, cell)` copies the picture into video memory as a texture,
measures the 95 widths and returns a [`FontId`](../reference.md#fontid). Put it into the
`font` field of a style, and every text with that style is set in it:

From `examples/tiles/src/lib.rs`, lines 479-484:

```rust
let words = TextStyle {
    font: Some(font),
    align: Align::Left,
    valign: VAlign::Top,
    ..Default::default()
};
```

A font drawn in a paint program would be a `.png` in `assets/`, loaded as an `Image`
first. No example does that yet; in outline, with the real calls
(`ps2_rt::fs::asset` reads an asset's bytes, `Image::from_qoi` decodes them, as
[the `pictures` example](pictures.md#the-pictures-example) does for its built-in lantern):

```text
bytes   = ps2_rt::fs::asset("font.qoi")
picture = Image::from_qoi(&bytes)
font    = display.load_font_image(&picture, (8, 10))
```

`Text::scale` works as before, in whole multiples: an 8 by 10 font has cells of 16 by 20
pixels at scale 2. White characters take the text's colour; a font drawn in colours shows
them when the text is white.

To give the widths yourself (a wider space, say), load the texture and call
`display.load_font(texture, (8, 10), &widths)` with 95 widths in texels.

![The tiles example with its HUD in the built-in font: capitals only, wide characters, a taller box](../images/2d/tiles-built-in-font.png)
*`tiles` with `font: None`: the same HUD in the built-in font. With its own font (the
picture under [Text](#wrapping-and-a-box-that-fits)) it has small letters, a narrow `i`
and `l`, and the hint fits in four lines.*

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `display.load_font_image(&image, cell)` | | A font from a decoded picture. Each character is as wide as its drawing plus one texel; the space is half a cell |
| `display.load_font(texture, cell, &widths)` | | The same from a texture, with the 95 widths given by you, in texels |
| `cell` | | Width and height of one cell, in texels |
| `TextStyle::font` | `None` | `None` is the built-in font |
| `Text::scale` | | Whole multiples: 16 by 20 pixel cells at 2 for an 8 by 10 font |

### Try changing

The first three rows were run on `tiles` (29 checks); the last two follow from the code
they name.

| Change | What you see | What the checks report |
|---|---|---|
| `font: None` in the shared style | The HUD in the built-in font: capitals only, every character equally wide, five lines of hint instead of four (picture above) | "a shadow is drawn one font pixel right and down" fails, and the picture check. "the picture font has small letters of their own widths" still passes: it measures with the font, whoever uses it |
| `FONT_CELL` `(8, 10)` → `(8, 9)` | The same letters with lines 18 pixels apart instead of 20 (the picture is drawn from the same constant, and its tallest letters need 9 rows) | "the picture font has small letters of their own widths" and "long text is wrapped into lines no wider than its box" fail, and the picture check |
| The title at scale `3`, and a `ü` in the hint (one run) | A larger title that reaches into the top of the hint's box; a `?` where the `ü` is, because the font has ASCII only | "a shadow is drawn one font pixel right and down" and "the HUD stays put: its boxes are where they were put" fail, and the picture check |
| `FONT_CELL` `(16, 10)` | The program stops as it starts: a 128 by 60 picture does not hold sixteen cells of 16 texels | From `Display::load_font` in `crates/bevy_ps2/src/render.rs`: it panics with "a font's picture holds 16 by 6 cells"; no check is printed |
| Draw a character in the middle of its cell instead of at the left | That character gets a gap before it and is cut or crowded after it: its width is counted from the cell's left edge to its last texel | From `measure_glyphs` in `crates/bevy_ps2/src/text.rs`. No example draws its font this way, so no check covers it |

### Common mistakes

- **The characters stand too far apart:** they are centred in their cells, or the
  background is not transparent. Push each to the left of its cell, on a
  transparent background: the width is measured from the picture's alpha.
- **Letters are the wrong ones:** the grid is not sixteen to a row, or does not start
  with the space. The first cell is the space (empty), the second `!`.
- **The text ignores the font:** a `Text` without a `TextStyle` is always in the
  built-in font. The font is a field of the style.
- **`load_font` panics with "a font's picture holds 16 by 6 cells":** the texture is
  smaller than 16 cells by 6 cells of the size you gave.
- **The text falls back to capitals after a level change:** the font's texture was
  unloaded with `Display::unload_since`. A text whose font is gone is drawn in the
  built-in one. Load fonts that last the whole game before taking the mark.

### Used in

Every example in which `FontId` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`tiles`](../examples/tiles.md) | `FontId` at `examples/tiles/src/lib.rs` line 386 | Keeps the id of its HUD font: small letters of their own widths, made from a picture drawn in code |

### What it costs

- Console status: **run on a real PlayStation 2** in
  [`tiles`](../examples/tiles.md#console-status).
- A font is one texture in video memory. It is unloaded with the textures loaded since a
  mark (`Display::unload_since`); a text whose font is gone is drawn in the built-in one.
- Text is still one sprite per character.
- 95 characters only: ASCII from space to `~`. A character the font does not have is
  drawn as its `?`.
- No kerning, and no sizes that are not whole multiples.
