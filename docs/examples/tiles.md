# `tiles`

Category: [Examples](README.md) › Small complete games

## What it shows

**Tile Trot**: a chick walks along a meadow that is wider than the screen. It shows a tile
map with collision, an animated and mirrored sprite, parallax, and a HUD with wrapped,
aligned and shadowed text in a font from a picture.

## Picture

![The example tiles on screen](../images/examples/tiles.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc tiles --run` |
| In a browser | `./x web tiles --run` |
| On a console | `./x ps2 tiles --release --run` |
| Its checks | `./x pc tiles --test`, `./x web tiles --test`, `./x ps2 tiles --release --test` |

## Controls

Left stick or d-pad: walk. Cross: jump. In a test and on a console a script plays the
first seconds.

## What it checks

29 checks (`./x pc tiles --test`); the program prints each with `ok` or `FAIL`:

- the meadow is read from text: 60 by 16 tiles
- a point of the world finds its tile: grass under the start, a flower beside it
- grass, earth and stone are solid; flowers and signposts are not
- only the tiles on screen are sent
- everything is drawn
- the script walked the chick to the wall and it turned back
- the chick stands on the grass
- the animation showed standing, both steps and the hop
- the camera followed the chick, on whole pixels
- the chick is in the middle of the screen
- a child sprite follows its parent
- the meadow scrolls with the camera, texel for texel
- the hills scroll at half the camera's speed
- the clouds scroll at a quarter of the camera's speed
- the HUD stays put: its boxes are where they were put
- the chick's picture is not its own mirror
- flip x is the exact mirror, left to right
- flip y is the exact mirror, top to bottom
- flip x and y is the picture turned right round
- a frame from the middle of a sheet mirrors exactly too
- the built-in font measures 8 pixels a character
- the picture font has small letters of their own widths
- long text is wrapped into lines no wider than its box
- a shadow is drawn one font pixel right and down
- an outline is drawn around the letters
- left-aligned lines start at the entity
- right-aligned lines end at the entity
- centred lines are centred one by one
- picture is identical to the reference

## Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 511 |
| [Sprites](../2d.md#sprites) | `Flip` at `src/lib.rs` line 466 |
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 385; `SpriteAnimation` at line 465; `SpriteAnimationFinished` at line 621 |
| [Tile maps](../2d/sheets-and-tiles.md#tile-maps) | `TileMap` at `src/lib.rs` line 425 |
| [A scrolling 2D camera and parallax](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) | `Camera2d` at `src/lib.rs` line 700; `Parallax` at line 446 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 486; `TextStyle` at line 479; `Align` at line 481; `VAlign` at line 482 |
| [Fonts from a picture](../2d/text.md#fonts-from-a-picture) | `FontId` at `src/lib.rs` line 386 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 400 |
| [The character controller](../characters.md#the-character-controller-1) | `.walk` at `src/lib.rs` line 589 |
| [Frame counters](../debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 580 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 582; `GamepadButton` at line 603 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 405 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 747 |
| [Tweens](../time.md#tweens) | `Repeat` at `src/lib.rs` line 656 |
- **Engine types:** [`Align`](../reference.md#align),
  [`Camera2d`](../reference.md#camera2d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`Flip`](../reference.md#flip), [`FontId`](../reference.md#fontid),
  [`FrameStats`](../reference.md#framestats), [`Image`](../reference.md#image),
  [`Parallax`](../reference.md#parallax), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Repeat`](../reference.md#repeat),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteAnimationFinished`](../reference.md#spriteanimationfinished),
  [`SpriteSheet`](../reference.md#spritesheet), [`Text`](../reference.md#text),
  [`TextStyle`](../reference.md#textstyle), [`TileMap`](../reference.md#tilemap),
  [`VAlign`](../reference.md#valign). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/tiles/src/lib.rs`, and `level.csv` beside it: the tile map.

## See also

- Guide: [2D games](../2d.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
