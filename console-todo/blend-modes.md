# Console run: blend modes (branch `feat/blend-modes`)

Nothing of this branch has run on a console. Two things are open: whether it works
there at all, and whether the software model's blend arithmetic is the console's. The
second is the house rule this branch could not keep: the arithmetic of `Blend::Add` and
`Blend::Subtract` in `crates/ps2-softgs` is **from documentation, not measured**.
Delete this file once the run is done and the docs say what was seen.

## Run, in this order

```sh
./x ps2 blends --release --test     # the measurement: 3 checks, writes blends.txt and blend_00..13.raw
./x pc  blends --release --test     # the same from the model, in the folder it is run from
./x ps2 mixes --release --test      # 40 checks on a console (the model's checksum is not checked there)
./x ps2 mixes --test                # the debug build too
./x ps2 quads --release --test      # 7 checks, framebuffer crc32 = 0x3d83e41d
./x ps2 sprites --release --test    # 12 checks, 0x8ed348e4
./x ps2 cubes --release --test      # 10 checks, 0x97fc3c44
./x ps2 rally --release --test      # 7 checks
./x ps2 scene --release --test      # 18 checks (its pond is ordinary see-through)
./x ps2 dusk --release --test       # 23 checks (blob shadows are blended)
```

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
  `docs/PLATFORMS.md`, the README row and the changelog, and give `mixes` a console
  checksum.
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

## 2. Does it work: `mixes`

- On a console every check but "the picture is the software model's reference" runs.
  The pixel checks compare with the documented formula exactly; if `blends` showed a
  difference, expect the same cells to fail here.
- `the strip of floor was cut on the CPU, the rest went to the vector unit`: the count
  of meshes on each path with a real vector unit.
- `the next frames are the same picture`: the blend register is put back every frame.
- Note the line `framebuffer crc32 = …`. The model's is `0xc2849311`.

On the TV: two strips at the top (dark blue-grey, sand) with four squares and five
banded sprites each; the first two squares are brighter than the strip, the third
darker, the fourth plain yellow. Below, a brown wall with five panels (a blue glow, a
fainter one, a darker patch, an orange and white banded glow, pale glass), a green
block on the first glow, a dark red square crossed by a blue band on the right, and a
green strip of floor running towards the viewer. Nothing flickers, nothing is missing
in one of two frames.

## Measure

- `frame 10: ... work N us (3D N us)` from `mixes`: nine see-through meshes with
  several changes of mode, each of which waits for the vector unit. This is the cost
  to know.
- `quads`, `sprites`, `rally`: `work ... us` against `integration`. Expected: no
  change (two more optional components in the 2D queries, one in the 3D query).
- Program size: `ls -l target/ps2/release/quads.elf` here and on `integration`.

## Could not be checked here

- Whether a register written by a packet between two vector-unit flushes lands between
  their triangles on a console as it does in the model. The same order is already
  relied on by see-through meshes at the edge of the view and by blob shadows.
- NTSC: only the PAL size was run. `mixes` places everything from the screen's height.
- The Blender rule (`Blend` = `add` on an object) with a file exported from Blender:
  it is covered by a unit test of the scene reader only.
