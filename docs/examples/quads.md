# `quads`

Category: [Examples](README.md) › First programs

## What it shows

A Bevy game loop: 500 bouncing quads and a square that the player steers. After 150 frames
it checks timing, input and the picture, and keeps running.

## Picture

![The example quads on screen](../images/examples/quads.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc quads --run` |
| In a browser | `./x web quads --run` |
| On a console | `./x ps2 quads --release --run` |
| Its checks | `./x pc quads --test`, `./x web quads --test`, `./x ps2 quads --release --test` |

## Controls

Left stick or d-pad: move the square. Cross: make it flash.

## What it checks

7 checks in a run on a PC (`./x pc quads --test`); the program prints each with `ok` or
`FAIL`:

- all quads are drawn
- one frame per vertical blank
- Time matches the frame count
- Time delta is one frame
- marker is on top at the top-left corner
- player square is at the centre
- picture is identical to the reference

The source has 8 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 42 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 125 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 123; `GamepadButton` at line 141 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 79 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 168 |
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/quads/src/lib.rs`.

## See also

- Guide: [First run: a PC](../getting-started.md#first-run-a-pc)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
