# `threads`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A diagnostic: it lists the threads alive on the console and their priorities, which
decides the priority a program must run at.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc threads --run` |
| In a browser | `./x web threads --run` |
| On a console | `./x ps2 threads --release --run` |
| Its checks | `./x pc threads --test`, `./x web threads --test`, `./x ps2 threads --release --test` |

## Controls

None: it prints its lines and ends.

## What it checks

No named checks. None: it lists the threads and reports success

## Uses

- **Features:** none of the features' pages names this example.
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/threads/src/lib.rs`.

## See also

- Guide: [Running tests](../testing.md#running-tests)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
