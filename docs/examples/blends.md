# `blends`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A measuring program for blending: it draws grids of blended pixels, reads them back and
compares every one with the blend formula of the software model. Run on a console, it is
the measurement that formula still needs.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc blends --run` |
| In a browser | `./x web blends --run` |
| On a console | `./x ps2 blends --release --run` |
| Its checks | `./x pc blends --test`, `./x web blends --test`, `./x ps2 blends --release --test` |

## Controls

None: it runs by itself.

## What it checks

3 checks (`./x pc blends --test`); the program prints each with `ok` or `FAIL`:

- every picture and the list were written
- ordinary transparency is as it was measured (the control)
- every blended pixel is what the documented formula says

## Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 287 |
| [Level collision from Blender](../features/level-collision.md) | `.ground` at `src/lib.rs` line 240 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 328 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/blends/src/lib.rs`.

## See also

- Guide: [What is not confirmed](../effects.md#what-is-not-confirmed)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
