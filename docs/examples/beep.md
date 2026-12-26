# `beep`

Category: [Examples](README.md) › Sound

## What it shows

Sound: three seconds of a 1000 Hz test tone, then notes and noises on the controller's
buttons.

## Picture

![The example beep on screen](../images/examples/beep.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc beep --run` |
| In a browser | `./x web beep --run` |
| On a console | `./x ps2 beep --release --run` |
| Its checks | `./x pc beep --test`, `./x web beep --test`, `./x ps2 beep --release --test` |

## Controls

Cross, Circle, Square, Triangle: four notes. D-pad: a thud. Left stick up and down: the
pitch of a quiet hum.

## What it checks

2 checks (`./x pc beep --test`); the program prints each with `ok` or `FAIL`:

- the sound output opened
- the test tone is playing

## Uses

- **Features:** [Sound effects](../features/sound-effects.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Text`](../reference.md#text), [`Voice`](../reference.md#voice). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/beep/src/lib.rs`.

## See also

- Guide: [Sounds made in code](../audio.md#sounds-made-in-code)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
