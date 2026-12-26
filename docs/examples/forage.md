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

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 241 |
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 252; `TextureId` at line 296 |
| [Text](../2d.md#text) | `Text` at `src/lib.rs` line 278 |
| [Sprite sheets and animation](../2d.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 264; `SpriteAnimation` at line 264 |
| [Tile maps](../2d.md#tile-maps) | `SpriteSheet` at `src/lib.rs` line 264 |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 227; `Sound` at line 271; `SoundId` at line 207 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 214 |
| [The character controller](../characters.md#the-character-controller-1) | `.walk` at `src/lib.rs` line 317 |
| [Frame counters](../debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 302 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 177 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 303; `GamepadButton` at line 328 |
| [Recorded input and games that play by themselves](../input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 309 |
| [Particles](../particles.md#particles-2) | `Rng` at `src/lib.rs` line 193 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 459 |
| [Random numbers that repeat](../time.md#random-numbers-that-repeat) | `Rng` at `src/lib.rs` line 193 |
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
