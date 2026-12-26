# `bricks`

Category: [Examples](README.md) › Small complete games

## What it shows

**Lantern Wall**: a bat-and-ball game. It is made of nothing but quads, text and sounds
made in code: no files and no textures. It shows the usual shape of a game on this engine.

## Picture

![The example bricks on screen](../images/examples/bricks.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bricks --run` |
| In a browser | `./x web bricks --run` |
| On a console | `./x ps2 bricks --release --run` |
| Its checks | `./x pc bricks --test`, `./x web bricks --test`, `./x ps2 bricks --release --test` |

## Controls

Left stick or d-pad: move the bat. Cross: serve the ball. START: play again. In a test and
on a console a script plays the first seconds.

## What it checks

7 checks in a run on a PC (`./x pc bricks --test`); the program prints each with `ok` or
`FAIL`:

- the script knocks lanterns down
- every lantern is either standing or counted
- ten points a lantern
- the script never lets the ball past
- the ball is inside the field and moving
- everything is drawn
- the frame around the field is on screen

The source has 8 `.check(` calls: some run more than once, or only on some platforms.

## Uses

- **Features:** [Rectangles](../features/quads.md), [Sound effects](../features/sound-effects.md), [Text](../features/text.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/bricks/src/lib.rs`.

## See also

- Guide: [Sounds made in code](../audio.md#sounds-made-in-code)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
