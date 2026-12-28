# Bilinear filtering: measured, not offered

`bilin` ran on a PAL console on 28 December 2026 (43 seconds, 3 of 3 checks): no pixel of its
51 probes differs from the candidate in the software model, and `tools/fit-bilinear.py` on the
console's files ends with `CONVERGED`, on exactly the candidate:

| Choice | Measured |
|---|---|
| Taken off a coordinate before the split | 8/16 of a texel |
| Bits of a weight | 4 |
| Order | across, then down |
| Rounding | each step cut |
| Which of TEX1's filters counts, without mipmaps | the one for enlarging |

How the program works and what its families of probes ask is in
[The `bilin` example](../docs/measuring/pictures.md#the-bilin-example). To run it again:

```sh
./x ps2 bilin --release --test     # 3 checks; writes bilin.txt and bilin_00..50.raw (26 MB)
mkdir -p ../bilin-console && mv target/ps2/release/bilin.txt target/ps2/release/bilin_*.raw ../bilin-console/
python3 tools/fit-bilinear.py ../bilin-console     # one to three minutes
```

For the model's own files (`./x pc` runs in a temporary folder and deletes it, so start the
program yourself):

```sh
./x pc bilin --release --test
mkdir -p ../bilin-model && (cd ../bilin-model && PS2_FAST=1 "$OLDPWD/target/release/bilin")
```

## Left: a triangle's coordinates at zero and below

42 of the 51 files are byte for byte the model's. The other nine (02, 03, 24 to 27, 44, 45,
46) are triangles, and in all nine the picture of the chip's own texture coordinates differs.
In six of them (03, 26, 27, 44, 45, 46) the smoothed picture differs too, and only at pixels
whose coordinate differs.

- It is always the same difference: the console's coordinate is 1/64 of a texel larger, across,
  down or both.
- It happens only where the coordinate is zero or below **and** its exact value is a whole
  number of 64ths. There the console shows the exact value and the model the step below it.
- These nine are the only triangles of the 22 with coordinates at or below zero over an area.
  The other 13 agree at every pixel.

So the place to look is how `Texturing` in `crates/ps2-softgs/src/lib.rs` cuts a coordinate
that is not positive. Correct when every `bilin_NN.raw` of a PC is the console's (`cmp`), and
the 32 pictures of `texels` still are. Whether it has to do with the last bit of a gradient
that is wrong in one triangle in twenty is not known: the 13 triangles that stay above zero
show no difference at all.

## Offering it to games: to be decided

None of this exists, on purpose.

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

## Not measured

- What a smoothed pixel costs.
- Region clamp and region repeat (CLAMP modes 2 and 3), mipmaps (MXL above 0, MMIN 2 to 5),
  textures in other formats than 32-bit and 8-bit palette, and LCM = 0 with corners at
  different distances together with different filters for enlarging and reducing.
- NTSC: the window ends at line 320, inside both picture sizes; only PAL was run.
