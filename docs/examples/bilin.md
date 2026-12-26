# `bilin`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

A measuring program for smoothed (bilinear) textures, which the engine does not offer yet:
it draws each probe smoothed and again with its texture coordinates, to be dumped from a
console and fitted with `tools/fit-bilinear.py`.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bilin --run` |
| In a browser | `./x web bilin --run` |
| On a console | `./x ps2 bilin --release --run` |
| Its checks | `./x pc bilin --test`, `./x web bilin --test`, `./x ps2 bilin --release --test` |

## Controls

None: it runs by itself.

## What it checks

3 checks (`./x pc bilin --test`); the program prints each with `ok` or `FAIL`:

- every picture and the list were written
- unsmoothed pictures agree with the places read back (the controls)
- every smoothed pixel is what the candidate says

## Uses

- **Features:** none of the features' pages names this example.
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/bilin/src/lib.rs`.

## See also

- Guide: [What is not the same](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
