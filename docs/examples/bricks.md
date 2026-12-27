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

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 157 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 190 |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 137; `Sound` at line 149; `SoundId` at line 119 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 128 |
| [Frame counters](../debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 235 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 236; `GamepadButton` at line 261 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 242 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 413 |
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
