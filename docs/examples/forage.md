# `forage`

Category: [Examples](README.md) › Small complete games

## What it shows

**Dew Run**: a beetle gathers dewdrops from a lawn before the morning is over. It shows
animated sprites from a sprite sheet drawn in code, a score and a clock.

## Picture

![The example forage on screen](../images/examples/forage.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc forage --run` |
| In a browser | `./x web forage --run` |
| On a console | `./x ps2 forage --release --run` |
| Its checks | `./x pc forage --test`, `./x web forage --test`, `./x ps2 forage --release --test` |

## Controls

Left stick or d-pad: walk. START: play again once the clock has run out. In a test and on
a console a script plays the first seconds.

## What it checks

10 checks (`./x pc forage --test`); the program prints each with `ok` or `FAIL`:

- the sprite sheets are in video memory at their sizes
- the script drinks drops
- a drunk drop comes back: there are always eight
- the beetle stays on the lawn
- walking moves the legs: both poses were shown
- the beetle turned to face more than one way
- the clock runs
- everything is drawn
- the beetle's shell is where the beetle is
- the lawn is behind everything

## Uses

- **Features:** [Sprite sheets and animation](../features/sprite-animation.md), [Sprites](../features/sprites.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Rng`](../reference.md#rng), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Sprite`](../reference.md#sprite),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteSheet`](../reference.md#spritesheet), [`Text`](../reference.md#text),
  [`TextureId`](../reference.md#textureid). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/forage/src/lib.rs`.

## See also

- Guide: [Play an animation](../2d.md#3-play-an-animation)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
