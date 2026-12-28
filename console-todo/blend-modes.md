# Blend modes: adding and taking away light

The arithmetic is measured. `blends` ran on a PAL console on 28 December 2026: 0 of 512 cells
differ from the formula in all 14 grids, and its 14 `.raw` files are a PC's byte for byte.
`mixes` passed 40 of 40 with the software model's picture (0xc2849311, 2.5 ms of work a
frame), and `embers` agrees too (0xe2eb94a1). What was measured is in
[Blend modes](../docs/effects/blend-modes.md#what-was-measured).

## By eye (`mixes`)

Two strips at the top (dark blue-grey, sand) with four squares and five banded sprites
each; the first two squares are brighter than the strip, the third darker, the fourth plain
yellow. Below, a brown wall with five panels (a blue glow, a fainter one, a darker patch, an
orange and white banded glow, pale glass), a green block on the first glow, a dark red
square crossed by a blue band on the right, and a green strip of floor running towards the
viewer. Nothing flickers, nothing is missing in one of two frames.

## Not checked

- The debug build: `./x ps2 mixes --test`.
- 60 Hz: only the PAL size was run. `mixes` places everything from the screen's height.
- The Blender rule (`Blend` = `add` on an object) with a file exported from Blender: a unit
  test of the scene reader and `surfaces`, whose level a script writes, cover it.
- The older branch `wip/blend-modes`, on the machine with the console: compare it with what
  is built before deleting it.
