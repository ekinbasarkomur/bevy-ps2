# Notes from the console machine (Raspberry Pi), 2026-12-19

What the console run of `develop` (at `5cc454f`) has shown so far, and what is left.
The items marked **for the PC** are to be worked out on a PC first; the console machine
then runs what comes back. Raw logs are on the Pi only, under its scratch folder.

Toolchain: the Pi's existing image `ps2dev-local` (built from an older
`ps2dev/ps2dev:latest`, kept as `ps2dev-local:pre-digest`). The new digest in
`docker/Dockerfile` has NOT been pulled or built yet.

## Done on the console

### Section 0: every example built for the console

`tools/matrix ps2 --release`: 55 of 56 built, linked, passed `r5900-fixup` (no forbidden
instructions) and got a disc image. No link errors and no assembler errors: the two new
vector-unit programs (`mesh_fog.vsm`, `mesh_lit_fog.vsm`) assemble. Nothing had to be
fixed to link.

- **`gleamway` fails: its program is 4,314 KiB, over the 4,096 KiB budget**
  (`tools/elf-size.py`), so `./x` stops before running it. Being looked at by the owner.
- Largest of the rest (KiB): screens 3,755, trial-bullet 3,680, menu 3,553, levels
  3,252, extras 3,234, cameras 3,178, debugs 3,135, bumps 3,121, rally 3,089.

### Section 1: what must not have changed

All release builds, one run each, all `PS2TEST status=0`:

| Example | Checks | Console crc32 | Expected |
|---|---|---|---|
| quads | 8 | 0x3d83e41d | same |
| sprites | 12 | 0x8ed348e4 | same |
| pictures | 11 | 0xdd665415 | same |
| cubes | 10 | 0x97fc3c44 | same |
| triangle | 5 | 0x22115fbb | same |
| models | 7 | 0x5bdf3f20 | same |
| **dusk** | 23 | **0xf6960da7** | **0x2a5386ca in 0.10.1: changed, see below** |
| rally | 8 | (not printed) | |
| scene | 18 | 0x17202749 (differs run to run: the clock, known) | |
| vu1test | 22 | | the README's table says 18: that is the PC's count; a console runs 22 |
| menu | 6 | | |
| saves | 7 | | |
| gamepad | 4 | | |
| jukebox | 11 | | |
| hopper | 12 | | |

## For the PC

### 1. dusk changed on the console only

- Console: 0x2a5386ca in 0.10.1 (three runs over two days, always the same), now
  0xf6960da7. 23 checks pass in both.
- PC: `./x pc dusk --release --test` on `develop` gives **0x91c5e945, the same as
  0.10.1's PC value**. So the PC's picture did not change; only the console's did. The
  cause is in code that only the console runs: the vector-unit path (the programs
  `mesh.vsm` and `mesh_lit.vsm` are unchanged since 0.10.1, but how batches are set up
  and sent in `vu1.rs`/`render3d.rs` is not), the console's CPU clip path, or anything
  under `cfg(target_arch = "mips64")`.
- Bisect on the console over the first-parent merges of `develop`, stopped half way:
  - `6474c11` (Merge feat/ui) gives 0x2a5386ca: **good**.
  - `c778400` (Merge feat/showcase) gives 0xf6960da7: **bad**.
  - The change is one of these merges (oldest first): `ed804ae` feat/levels,
    `ba5fd16` feat/blend-modes, `457f0c3` feat/display, `a3efa78` fix/determinism,
    `d3d6e4b` fix/loose-ends, `b9548f3` feat/debug, `69a190b` feat/fog, `c778400`
    feat/showcase.
  - Suspects by what they touch: fix/determinism (the `#[inline(always)]` on
    `Polygon::cut` and `Screen::triangle_3d_shaded`, shadows through `cut_apart` and
    `shadow_triangle`: dusk has blob shadows), feat/blend-modes (blend register put back
    every frame; dusk's shadows are blended), feat/fog (vector-unit batch setup).
  - `console-todo/sky-shadows-lights.md` says dusk's plain shadows and coloured lights
    should be unchanged.
- To close it on the console needs at most three more builds of dusk (`./x ps2 dusk
  --release --test` at the merges the PC narrows it to). Whether the new picture is a
  fault or an accepted change is to be decided from the diff.

### 2. Pebble Rally's frame time

Not run yet beyond one release run in section 1 (8 checks; its frame-450 line was not
read). The session in `console-todo/determinism.md` asks for three runs before and three
after the inlining change.

### 3. Sizes against v0.10.1

Not measured yet. To compare: the `elf-size` line of quads, cubes and rally built from
`v0.10.1` and from `develop`.

### 4. Game outside the checkout; the toolchain image by digest

Not run yet.

### 5. Blend modes, fog and moving textures, bilinear: the chip's arithmetic

Not run yet. Each needs its probe program run on the console (`blends`, the fog
session, `bilin`) and the dumps brought back for the model fit.

### 6. The other feature files

Not run yet: particles, sky-shadows-lights, scene-extras, collision, camera, 2d, ui,
tween, levels, input2, audio2, saves2, debug, display, vram, showcase (gleamway).

### 7. Section 6 questions

Not looked at yet: why models and dusk differ between PC and console; the cost of the
draw-order partition with many solid and see-through meshes.

### 8. The old branch `wip/blend-modes`

Local to the Pi, not pushed. One commit on an older main: additive and subtractive
blending for rectangles, sprites and meshes, examples `mixes` and `glow`, never verified
on PC or console. Not compared with `develop` yet. It can be pushed for the PC to compare
if wanted.

## Things to know about this machine

- A local game `games/demo` (not in git) adds itself to `Cargo.lock` on every build,
  which then blocks `git switch` and `git bisect`. Run `git checkout -- Cargo.lock`
  before changing commits here.
- The console runs one program at a time; `tools/ps2-test` takes `/tmp/ps2-test.lock`.
