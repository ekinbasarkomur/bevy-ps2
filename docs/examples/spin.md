# `spin`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A program that hangs on purpose: after reporting, it loops for ever. It proves that a
stuck program cannot lock up the console: any other console test run after it must still
work.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc spin --run` |
| In a browser | `./x web spin --run` |
| On a console | `./x ps2 spin --release --run` |
| Its checks | `./x pc spin --test`, `./x web spin --test`, `./x ps2 spin --release --test` |

## Controls

None.

## What it checks

No named checks. None: it reports success, then hangs

## Uses

- **Features:** [Crash screens](../features/crash-screens.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/spin/src/lib.rs`.

## See also

- Guide: [The protocol](../testing.md#the-protocol)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
