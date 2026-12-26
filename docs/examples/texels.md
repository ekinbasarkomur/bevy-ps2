# `texels`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A measuring program: it draws textured triangles over a texture whose every point says
where it is, and writes each picture to the development machine, to work out which point
of a texture each pixel takes.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc texels --run` |
| In a browser | `./x web texels --run` |
| On a console | `./x ps2 texels --release --run` |
| Its checks | `./x pc texels --test`, `./x web texels --test`, `./x ps2 texels --release --test` |

## Controls

None: it runs by itself.

## What it checks

2 checks in a run on a PC (`./x pc texels --test`); the program prints each with `ok` or
`FAIL`:

- every picture was written
- every probe picture was written

That every picture was written. It is a measuring program, and the sweeps of every example
on a PC and on the web leave it out.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 258 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 293 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/texels/src/lib.rs`.

## See also

- Guide: [What is not the same](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
