# Blend modes: adding and taking away light

`mixes` ran on a PAL console on 27 December 2026: 40 of 40 checks, and its picture is the
software model's to the pixel (0xc2849311): rectangles, sprites and meshes, 2.5 ms of work
a frame. `embers` agrees too (0xe2eb94a1). So the arithmetic is right for the colours and
alphas in those two pictures. **The measurement over the whole range, `blends`, has never
run**, and only it can say that the arithmetic of `Blend::Add` and `Blend::Subtract` in
`crates/ps2-softgs`, taken from documentation, is the chip's everywhere.

## Run

```sh
./x ps2 blends --release --test     # the measurement: 3 checks, writes blends.txt and blend_00..13.raw
./x pc  blends --release --test     # the same from the model
./x ps2 mixes --test                # the debug build: not run yet
```

`./x pc` runs in a temporary folder and deletes it: to keep the model's files, start
`target/release/blends` yourself in a folder of its own (with `PS2_FAST=1`).

## 1. The measurement: `blends`

`examples/blends` draws 14 grids, one per setting of the chip, reads each back and
compares every cell with the formula `((A - B) * C >> 7) + D`. What is under the cells
is read back first, so "expected" is worked out from what was really there.

A grid starts at pixel (64, 64). Cells are 8x8 pixels. Row `d` (0..8) is a destination
value, column `a * 8 + s` a source value `s` at an alpha `a`:

```text
source       00 01 03 7F 80 81 C8 FF
destination  00 01 10 7F 80 81 C8 FF      (alpha 80)
alpha        00 01 40 7F 80 81 C0 FF
```

Grey source on grey destination, so one cell is one (source, alpha, destination)
triple: 512 per grid, with sums above 255 (C8 + C8, FF + FF x 2) and differences below
0 (00 - FF) among them.

| Grid | ALPHA | COLCLAMP | Source |
|---|---|---|---|
| 00 | 0x44 over | 1 | rectangle, corner colour and alpha. **The control: already measured** |
| 01 | 0x48 add | 1 | rectangle |
| 02 | 0x42 subtract | 1 | rectangle |
| 03 | 0x48 add | 0 (wrap) | rectangle |
| 04 | 0x42 subtract | 0 (wrap) | rectangle |
| 05 | 0x44 over | 1 | texture: texel colour and texel alpha, corner 80 80 80 80. Control |
| 06 | 0x48 add | 1 | texture colour and texture alpha |
| 07 | 0x42 subtract | 1 | texture colour and texture alpha |
| 08 | 0x48 add | 1 | texture colour (texel alpha 80), corner alpha |
| 09 | 0x42 subtract | 1 | texture colour, corner alpha |
| 10 | A=Cs B=0 C=FIX D=Cd, FIX 0x60 | 1 | rectangle (its own alpha must not matter) |
| 11 | A=Cs B=0 C=Ad D=Cd | 1 | rectangle over a destination whose alpha is the column's |
| 12 | 0x48 add | 1 | rectangle, red, green and blue different |
| 13 | 0x42 subtract | 1 | rectangle, red, green and blue different |

What comes back:

- The output: one line per grid, `NN name: K of 512 cells differ from the formula`.
- `blends.txt` (on the development machine): for every cell that differs,
  `source AABBGGRR on AABBGGRR: console AABBGGRR, formula AABBGGRR`.
- `blend_NN.raw`: the whole screen after grid NN, 640 pixels a row, 4 bytes a pixel
  (R, G, B, A). Keep them: `cmp` each with the PC's file of the same name.

Read the result like this:

- **Grids 00 or 05 differ**: the probe itself is wrong on a console (these were measured
  exact before). Fix the probe before believing any other grid.
- **All 14 agree**: the arithmetic is confirmed. Say so in `crates/ps2-softgs/src/lib.rs`
  (the head of the file, `SoftGs::blend` and the four constants), `docs/effects.md`,
  `docs/PLATFORMS.md`, the README row and the changelog.
- **Some differ**: change the model, in `crates/ps2-softgs/src/lib.rs`, until the PC's
  `blends.txt` is empty against the console's `.raw` files:

| If the console shows | Change |
|---|---|
| subtract one step brighter where the product is not a multiple of 128 (alpha 01, 40, 7F, 81) | the shift in `SoftGs::blend` rounds a negative product towards zero, not down (`BLEND_SHIFT` stays 7) |
| add or subtract differing only at alpha above 80 (81, C0, FF) | the product has fewer bits than assumed, or alpha stops at 80: clamp `factor` in `SoftGs::blend` |
| grids 01, 02 right and 03, 04 wrong | `BLEND_WRAP`, or wrapping happens before `D` is added |
| sums above 255 or below 0 wrong in 01, 02 | `BLEND_LEAST`, `BLEND_MOST`, or the clamp is applied before `D` is added |
| 06/07 wrong and 08/09 right (or the other way) | where texture alpha and corner alpha are multiplied (`sprite` and `triangle`: `(texel * corner) >> 7`, stopped at 255), not the blend itself |
| 10 or 11 wrong alone | the `factor` choice for C = 2 (FIX, bits 32-39 of ALPHA) or C = 1 (destination alpha) |
| the alpha byte of the result | `source & 0xFF00_0000` at the end of `SoftGs::blend` |

  The unit tests named `additive_…`, `subtractive_…`, `a_negative_product_…` and
  `the_alpha_register_…` in the same file hold the present assumptions as numbers:
  correct them with the model. `examples/mixes` works its expected pixels out with its
  own copy of the formula (`mixed`): correct that too, then replace `MODEL_CRC32`.

Not covered by the probe: blended triangles as opposed to sprites (the model blends a
pixel the same way for both; `mixes` is the only check), and a 3D glow's colours after
the vector unit's lighting.

## 2. By eye (`mixes`)

Two strips at the top (dark blue-grey, sand) with four squares and five banded sprites
each; the first two squares are brighter than the strip, the third darker, the fourth plain
yellow. Below, a brown wall with five panels (a blue glow, a fainter one, a darker patch, an
orange and white banded glow, pale glass), a green block on the first glow, a dark red
square crossed by a blue band on the right, and a green strip of floor running towards the
viewer. Nothing flickers, nothing is missing in one of two frames.

## Not checked

- The older branch `wip/blend-modes`, on the machine with the console: compare it with what
  is built before deleting it.
- 60 Hz: only the PAL size was run. `mixes` places everything from the screen's height.
- The Blender rule (`Blend` = `add` on an object) with a file exported from Blender: a unit
  test of the scene reader covers it.
