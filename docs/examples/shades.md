# `shades`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A measuring program: it draws one shaded triangle after another and writes each picture to
the development machine, so that the way a real console steps colours across a triangle
could be built into the software model of the graphics chip.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc shades --run` |
| In a browser | `./x web shades --run` |
| On a console | `./x ps2 shades --release --run` |
| Its checks | `./x pc shades --test`, `./x web shades --test`, `./x ps2 shades --release --test` |

## Controls

None: it runs by itself.

## What it checks

1 checks in a run on a PC (`./x pc shades --test`); the program prints each with `ok` or
`FAIL`:

- every picture was written

That every picture was written. It is a measuring program, and the sweeps of every example
on a PC and on the web leave it out.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 265 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 280 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/shades/src/lib.rs`.

## See also

- Guide: [What is not the same](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
