# `hello`

Category: [Examples](README.md) › First programs

## What it shows

The smallest program: it prints one line and reports success.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc hello --run` |
| In a browser | `./x web hello --run` |
| On a console | `./x ps2 hello --release --run` |
| Its checks | `./x pc hello --test`, `./x web hello --test`, `./x ps2 hello --release --test` |

## Controls

None: it prints its lines and ends.

## What it checks

No named checks. It prints one line and reports success (`ps2_rt::test::finish(0)`):
`--test` passes when the program gets that far.

## Uses

- **Features:** none of the features' pages names this example.
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/hello/src/lib.rs`.

## See also

- Guide: [First run: a PC](../getting-started.md#first-run-a-pc)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
