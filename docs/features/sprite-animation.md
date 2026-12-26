# Sprite sheets and animation

Category: [Features](README.md) › Drawing 2D

## What it is

A sprite sheet is one texture with many pictures of the same size in a grid. A
`SpriteSheet` describes the grid once, so a picture is picked by its number, and a
`SpriteAnimation` shows a run of those pictures one after another.

## Turn it on

Make a [`SpriteSheet`](../reference.md#spritesheet) (a plain value, not a component) and
put a [`SpriteAnimation`](../reference.md#spriteanimation) beside a `Sprite`. The
animation's work is a job enlisted when the first `SpriteAnimation` appears: it costs
nothing unless used.

## Smallest example

```rust
use bevy_ps2::{SpriteAnimation, SpriteSheet};

// 16x16 texel frames, 4 columns by 2 rows. Frame 0 is the top-left one.
let hero = SpriteSheet::grid(texture, 16, 16, 4, 2);
commands.spawn((
    hero.sprite(0, Vec2::splat(48.0)),
    SpriteAnimation::new(hero, 1, 4, 0.1),   // frames 1 to 4, 0.1 s each, over and over
    Transform::default(),
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SpriteSheet::grid(texture, width, height, columns, rows)` | | Frames that touch, from the top-left corner, counted row by row |
| `.with_margin(margin, spacing)` | 0, 0 | Texels around the grid, and between frames |
| `sheet.sprite(frame, size)`, `sheet.region(frame)` | | A `Sprite` showing one frame, or that frame's part of the texture |
| `SpriteAnimation::new(sheet, first, last, frame_seconds)` | | A loop over a run of frames |
| `SpriteAnimation::from_list(sheet, &[..], frame_seconds)` | | Frames in any order |
| `repeat` (`.with_repeat(..)`) | `Repeat::Loop` | `Once` stops on the last frame and sends [`SpriteAnimationFinished`](../reference.md#spriteanimationfinished); `PingPong` goes there and back |
| `speed` | 1 | 2 is twice as fast, 0 stands still |
| `paused` | `false` | Holds the picture |
| `.play(first, last)` | | Switches frames; does nothing if they are already playing, so it can be called every frame |
| `.restart()` | | Back to the first frame |

## Blender properties

None: this is set in code.

## Example program

- [`forage`](../examples/forage.md): a beetle whose legs are moved by a
  `SpriteAnimation`, and drops whose frame is picked by hand with `Sprite::region`.
- [`tiles`](../examples/tiles.md): a walk cycle, and a look-about played once that turns
  the character round when its message arrives.
- [`extras`](../examples/extras.md): a billboard that shows an animation's frames.

## Used in

Every example in which `SpriteSheet`, `SpriteAnimation`, `Frames`, `Repeat` or
`SpriteAnimationFinished` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](../examples/embers.md) | `SpriteSheet` at `examples/embers/src/lib.rs` line 137 |  |
| [`extras`](../examples/extras.md) | `SpriteSheet` at `examples/extras/src/lib.rs` line 272; `SpriteAnimation` at line 275 |  |
| [`forage`](../examples/forage.md) | `SpriteSheet` at `examples/forage/src/lib.rs` line 264; `SpriteAnimation` at line 264 |  |
| [`gleamway`](../examples/gleamway.md) | `Repeat` at `examples/gleamway/src/world.rs` line 445 |  |
| [`screens`](../examples/screens.md) | `SpriteSheet` at `examples/screens/src/lib.rs` line 178 |  |
| [`tiles`](../examples/tiles.md) | `SpriteSheet` at `examples/tiles/src/lib.rs` line 385; `SpriteAnimation` at line 465; `Repeat` at line 656; `SpriteAnimationFinished` at line 621 |  |
| [`tweens`](../examples/tweens.md) | `Repeat` at `examples/tweens/src/lib.rs` line 218 |  |

## Cost and limits

- Console status: `SpriteSheet` and `SpriteAnimation` are **built for the console, not
  run on one yet**. (Picking frames by hand with `Sprite::region` has run on a real
  PlayStation 2.)
- A sheet costs nothing; an animation is a few instructions per animated sprite per
  frame (an estimate, not measured). Nothing is allocated while it plays.
- A frame list (`Frames::List`) is part of the program: `&'static [u32]`.
- Leave a gap of transparent texels between frames if a sheet is drawn at sizes that are
  not whole multiples of its own.

## Guide and reference

- Guide: [2D games: 2. Pictures from a sheet](../2d.md#2-pictures-from-a-sheet),
  [2D games: 3. Play an animation](../2d.md#3-play-an-animation)
- Reference: [`SpriteSheet`](../reference.md#spritesheet),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`Frames`](../reference.md#frames), [`Repeat`](../reference.md#repeat),
  [`SpriteAnimationFinished`](../reference.md#spriteanimationfinished)
- Related features: [Sprites](sprites.md), [Tile maps](tile-maps.md),
  [Billboards](billboards.md)
