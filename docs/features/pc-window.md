# A window on the PC build

Category: [Features](README.md) › Platform and tools

## What it is

`./x pc <game> --run` opens a window that stands in for the TV and the controller: the
picture at a TV's shape, the game's sound from the speakers, and the keyboard and mouse
as the controller in port 1. The game in it is the same one the tests run, frame for
frame and pixel for pixel.

## Turn it on

Run with `--run`: it builds the game with the `window` cargo feature of `bevy_ps2`, which
`--test` and a plain build leave out. Only games built on `Ps2Plugin` get a window by
themselves; a program without the plugin calls `bevy_ps2::desktop::install()` from its PC
`main`.

## Smallest example

```sh
./x pc rally --run
PS2_DUMP=frame.ppm ./x pc quads --run      # without a display: the picture to a file
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| W A S D, the mouse | | The left stick, the right stick (click in the window first) |
| Arrow keys, Space, Enter | | The d-pad, ✕, START; the full table is printed when the window opens |
| Escape | | Gives the mouse back; again, closes the window |
| F1 | | The game starts again playing by itself, as its test does |
| `PS2_WINDOW_FRAMES` | not set | Closes the window after that many frames |
| `PS2_DUMP`, `PS2_DUMP_FRAME` | not set | Writes each frame's picture, or one frame's, to a `.ppm` file |
| `PS2_AUDIO_DUMP` | not set | Writes the game's sound to a `.wav` file |
| `PS2_ASPECT=wide` | the game's | A 16:9 window |

## Blender properties

None: this is set in code.

## Example program

- [`rally`](../examples/rally.md): the game the guide opens in a window first.
- [`gamepad`](../examples/gamepad.md): a program without the plugin that calls
  `bevy_ps2::desktop::install()` itself.

Every example built on the plugin opens in a window with `--run`.

## Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

## Cost and limits

- Console status: not for the console. The `window` feature's code is for PC builds
  only; it costs nothing on a console or the web.
- On macOS and Linux; on Linux it needs a few system packages. Tests run without it.
- It is as fast as the PC, not the console: it says nothing about speed.
- A gamepad is not read in the window yet. The window cannot hold the pointer, so the
  mouse stops turning the stick at the screen's edge.
- There is no memory card: saves go to a folder.
- Without a display the game runs on, with one line saying that there is no window.

## Guide and reference

- Guide: [Getting started: First run: a PC](../getting-started.md#first-run-a-pc),
  [Three platforms: Seeing the picture](../PLATFORMS.md#seeing-the-picture),
  [Input: Keyboard and mouse](../input.md#keyboard-and-mouse)
- Reference: [`Ps2Plugin`](../reference.md#ps2plugin),
  [Settings: environment variables](../settings.md#3-environment-variables)
- Related features: [Keyboard and mouse as the controller](keyboard-and-mouse.md),
  [Recorded input and games that play by themselves](recorded-input.md),
  [More memory than a PS2 has](extra-memory.md)
