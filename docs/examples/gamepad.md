# `gamepad`

Category: [Examples](README.md) › Input

## What it shows

The controller without Bevy: a square moved with the d-pad or the left stick. Its checks
work with or without a controller plugged in.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gamepad --run` |
| In a browser | `./x web gamepad --run` |
| On a console | `./x ps2 gamepad --release --run` |
| Its checks | `./x pc gamepad --test`, `./x web gamepad --test`, `./x ps2 gamepad --release --test` |

## Controls

D-pad or left stick: move the square. Cross, Circle, Triangle, Square: change its colour.

## What it checks

3 checks in a run on a PC (`./x pc gamepad --test`); the program prints each with `ok` or
`FAIL`:

- drivers load
- port 0 opens
- driver reports no fault

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

## Uses

- **Features:** [The controller](../features/gamepad.md), [A window on the PC build](../features/pc-window.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`, `ps2-pad`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/gamepad/src/lib.rs`.

## See also

- Guide: [Without Bevy](../input.md#without-bevy)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
