# Console run: bilinear filtering (branch `feat/bilinear-probes`)

This branch does not add bilinear filtering. It adds what the measurement needs: a
measuring program (`examples/bilin`), a candidate in the software model that no game
can reach (`crates/ps2-softgs/src/bilinear.rs`), and a fitting script
(`tools/fit-bilinear.py`). Nothing here has run on a console. The session below is the
measurement; the feature may be offered to games only if it converges.
Delete this file once the run is done and the docs say what was seen.

## Run

```sh
./x ps2 bilin --release --test     # 3 checks; writes bilin.txt and bilin_00..50.raw (26 MB)
mkdir -p ../bilin-console && mv target/ps2/release/bilin.txt target/ps2/release/bilin_*.raw ../bilin-console/
python3 tools/fit-bilinear.py ../bilin-console     # about three minutes
```

The files land where `host:` points for a console run: beside the program, in
`target/ps2/release/` (`tools/ps2-test` starts `ps2client` there). Keep them with the
research notes.

For the model's own files, to compare by hand (`./x pc` runs in a temporary folder
and deletes it, so start the program yourself):

```sh
./x pc bilin --release --test      # 3 checks pass: the program and the model agree
mkdir -p ../bilin-model && (cd ../bilin-model && PS2_FAST=1 "$OLDPWD/target/release/bilin")
python3 tools/fit-bilinear.py ../bilin-model       # must end with CONVERGED: the model's candidate ...
```

On a console expect the third check, `every smoothed pixel is what the candidate
says`, to fail if the candidate is wrong anywhere: that is a result, not a broken
program. The second check, the controls, must pass.

## What the program draws

51 probes. Each is drawn twice at the same place, in a window of 256 by 256 pixels
at (64, 64): smoothed from a texture of 8 by 8 (one is 8 by 4), and unsmoothed from a
512 by 512 texture whose texels say where they are. The second picture is the chip's
own coordinate for every pixel with 6 fraction bits (7 down the 8 by 4 one), so the
fit does not depend on the model of how coordinates are stepped. `bilin_NN.raw` holds
both (smoothed first; 4 bytes a pixel: R, G, B, A), `bilin.txt` the textures' texels
and each probe's settings and corners.

| Family | Probes | The question |
|---|---|---|
| C | 00-03 | Controls, unsmoothed: does texel `coordinate >> 6` of the small texture appear where the address picture says? This checks the method |
| T | 04-12 | Which four texels, and where the sample point sits: one white texel among black, at 16 times (every sixteenth appears), moved by parts of a pixel and of a texel, on an 8 by 4 texture, and at one texel a pixel |
| W | 13-20 | Width of the weights (a rectangle at 64 times shows up to 6 bits), rounding, order of the sums: a noise texture, all four channels different; triangles of any shape and with corners at different distances |
| E | 21-27 | Past the edges, stopping and repeating (and one of each), with the second texel at both ends |
| P | 28-30 | A palette texture: are colours mixed, or palette numbers? |
| A | 31-35 | Alpha: written, tested (`TEST`, at 0x40, 0x80, 0x21), blended over the ground |
| M | 36-46 | Which of TEX1's two filters counts (MMAG, MMIN; K at 0, +1, -1; LCM 0 and 1), enlarged and reduced. No mipmaps |
| F | 47-50 | The corner colour: is the texel smoothed first and then multiplied? |

Not probed: region clamp and region repeat (CLAMP modes 2 and 3; the engine does not
use them and the model refuses them), mipmaps (MXL above 0, MMIN 2 to 5), textures in
other formats than 32-bit and 8-bit palette, and LCM = 0 with corners at different
distances together with different filters for enlarging and reducing.

## Reading the fit

The script tries every combination of the candidate's choices on each family:

| Choice | Values tried | The candidate |
|---|---|---|
| `offset`: taken off a coordinate before the split, in 1/16 texel | 0..15 | 8 (half a texel) |
| `weight_bits` | 2..6 | 4 |
| `mix` | across-down, down-across, taps | across-down (two steps, each cut) |
| `round` | cut, nearest | cut |
| `choice` (family M only) | mag, by-k | mag |

- **Family C differs**: the method fails on a console (the address picture is not the
  coordinate the small texture is read at). Stop and find out why before reading
  anything else; the other families mean nothing until C is clean.
- **Converged** means all of: C has no differing pixel; every family has
  combinations with zero differing pixels; the script names exactly one combination
  that is among them in every family (`CONVERGED`, exit status 0). Then port it:
  1. Set `CANDIDATE` in `crates/ps2-softgs/src/bilinear.rs` to the combination
     (`offset`, `weight_bits`, `mix`, `round`, `choice`), and correct the unit test
     `the_candidate_is_the_one_described` and the numbers of
     `candidate_smooth_sprite_…` and `candidate_smooth_triangle_…` in `lib.rs`.
  2. Correct `smoothed` in `examples/bilin/src/lib.rs` (its own copy of the formula)
     and `MODEL` at the top of `tools/fit-bilinear.py`.
  3. `./x pc bilin --release --test` passes, and every `bilin_NN.raw` of the PC is
     byte for byte the console's (`cmp`). Only this last comparison proves the model:
     it also covers how the model steps the coordinates, which the fit leaves out.
     If the files differ although the fit converged, the difference is in the
     address pictures (the second half of a file): the fraction bits of the model's
     coordinate (`Texturing::divide` with `fine`, or `fine` in `SoftGs::sprite`) are
     not the chip's.
  4. Replace "candidate, not measured on a console" with what was measured, in
     `bilinear.rs`, the head of `lib.rs`, the changelog and the roadmap.
- **Not converged** (`NOT CONVERGED`, exit status 1): the script prints, for each
  family that nothing reproduces, the closest combinations and the first pixels that
  differ: the coordinate, the four texels, the weights, the dump's value and the
  combination's. `--show 20` prints more, `--family W` one family. Typical readings:

| If | Then look at |
|---|---|
| T fits and W does not, by 1 at most in a channel | rounding or order of a kind not among the choices: work a few printed pixels by hand |
| T fits no offset | the split is not "coordinate minus a constant": print more pixels of probes T1, T8 and T9 |
| only E fails | how the second texel is brought back into the texture (`SoftGs::texel` is applied to each of the four on its own) |
| only P fails | palette numbers are mixed, not colours |
| only A or F fail | where the corner colour, the alpha test or the blend come in (`finished` in the script) |
| only the triangle probes fail | the weights do not come from the same coordinate the address picture shows: compare a triangle probe with the rectangle probe of the same texture |
| M alone fails | the choice of filter; the probes with LCM 0 (M6, M7, M10, M11) are the ones the candidate knows least about |

  If it cannot be made to converge in the session: write what was learnt (which
  families fit, what the differing pixels showed) in the research notes, say in
  `docs/ROADMAP.md` that it was measured and did not converge, and **leave the feature
  out**. The candidate stays unreachable for games as it is now.

## Only after convergence: offering it to games

None of this exists on this branch, on purpose.

- `ps2-gs`: a TEX1 value for "linear" (`regs`), `Screen::bind_texture` or a sibling
  that sets it, and the same in `vu1.rs` where a batch's settings are written
  (`TEX1_1` is written there only for an untextured batch today, as 0); back to 0 after.
- `bevy_ps2`: a switch per material or per `Mesh3d` (and for `Sprite` if the 2D
  results warrant it: `texture_span` in `crates/ps2-gs/src/texture.rs` nudges
  coordinates for unsmoothed sampling and must not for smoothed), documented in
  `docs/reference.md`.
- `tools/gltf2scene.py`: a Blender custom property (as `Blend` has), the scene file's
  field for it, `docs/BLENDER.md`.
- A guide section in `docs/lighting.md` or `docs/effects.md`: how to turn it on, what
  it costs on a console (measure the fill rate: a smoothed pixel reads four texels).
- An example with a console reference checksum, PC and web producing the same.
- README's feature table and its "Not there" line, `docs/troubleshooting.md` ("A
  texture looks blocky"), `docs/2d.md` and `docs/lighting.md` ("not there" lists),
  `docs/PLATFORMS.md`, the changelog.

## Measure

- `./x ps2 quads --release --test` (0x3d83e41d), `sprites` (0x8ed348e4), `cubes`
  (0x97fc3c44): unchanged, and `work ... us` as on `integration` (the model's change
  is not in a console build; the console build is only one example larger).

## Could not be checked here

- Everything about the chip. The candidate is from memory of open-source emulators
  (see the head of `bilinear.rs` for which part is from where and how sure).
- Whether the address picture gives the coordinate the filter uses on a console
  (family C checks it for unsmoothed sampling only), and whether a 512 by 512 texture
  and the two small ones fit beside the screen buffers there as they do in the model.
- How long 51 probes of two read-backs and half a megabyte each take over ps2link.
  The test's limit is 20 seconds without a line of output, and every probe prints
  one; if a probe takes longer, start it with `tools/ps2-test -t 120
  target/ps2/release/bilin.elf`.
- NTSC: the window ends at line 320, inside both picture sizes; only PAL was run.
