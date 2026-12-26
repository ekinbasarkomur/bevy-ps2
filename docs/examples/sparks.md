# `sparks`

Category: [Examples](README.md) › Effects and lighting

## What it shows

A fountain of sparks made of small quads, one entity for each spark, with the frame's work
time on screen. The engine's own particle system is in [`embers`](embers.md).

## Picture

![The example sparks on screen](../images/examples/sparks.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sparks --run` |
| In a browser | `./x web sparks --run` |
| On a console | `./x ps2 sparks --release --run` |
| Its checks | `./x pc sparks --test`, `./x web sparks --test`, `./x ps2 sparks --release --test` |

## Controls

Left stick or d-pad left and right: move the nozzle. Cross: a burst. D-pad up and down:
more or fewer sparks (40 to 400). In a test and on a console a script plays the first
seconds.

## What it checks

6 checks in a run on a PC (`./x pc sparks --test`); the program prints each with `ok` or
`FAIL`:

- there are as many sparks as asked for, all drawn
- no spark outlives its time
- sparks stay near the fountain
- most sparks are in the air
- sparks of every heat are on screen
- a spark shrinks as it cools

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

## Uses

- **Features:** [Particles](../features/particles.md), [Rectangles](../features/quads.md), [Random numbers that repeat](../features/random-numbers.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Rng`](../reference.md#rng),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/sparks/src/lib.rs`.

## See also

- Guide: [Particles](../effects.md#particles)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
