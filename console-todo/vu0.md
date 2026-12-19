# Console rerun: Bevy's vector maths on VU0 (branch `feat/vu0`)

The first console run is written up in [docs/vu0.md](../docs/vu0.md#results-on-the-console):
every function matched the FPU within 1 unit in the last place except skinning (16
units, selftest failed 27 of 28), puppet's frame work went 3 970 → 3 443 µs and rally's
7 173 → 6 862 µs, and the checksums did not change.

Since then (see [Why the same sum can come out different](../docs/vu0.md#why-the-same-sum-can-come-out-different)):
on the PS2, `a × b` and `b × a` can differ in the last bit, and VU0 did some products the
other way round from the compiler's FPU code (share × position, point × matrix, scale ×
rotation). VU0 now does them in the FPU's order. The selftest's timings now measure both
sides fairly (the old parent·transform FPU number was not real). Delete this file once
the runs below are done and docs/vu0.md says what was seen.

## 1. selftest

```sh
git checkout feat/vu0
./x ps2 selftest --test
```

It must pass (28 of 28). Copy these lines:

- `VU0 vs FPU (VU0 on the console), largest difference in units in the last place: ...`
  — expected: `skin 0` and `parent*transform 0` (they were 16 and 1), everything else 0
  as before. If skin is still above 4, say the number: the model behind the fix would
  then be wrong about which operand of the multiplier decides.
- `64 mat4*mat4: ...`, `64 parent*transform: FPU N cycles, VU0 N cycles (of which the
  rotation matrix on the FPU N)`, `64 two-bone skin vertices: ...`, `64 points into clip
  space: ...`. If parent·transform is slower on VU0 than on the FPU, say so: it would then
  go back to the FPU.

| Function | Largest difference (ulp) | FPU cycles | VU0 cycles |
|---|---|---|---|
| mat4*mat4 | 0 | 83 889 | 4 727 |
| mat4*vec4, affine*affine, affine point, cross | 0 | — | — |
| parent*transform | 0 | 70 719 | 23 800 |
| parent*transform: rotation matrix alone | — | — | 19 217 of the 23 800, done on the FPU |
| skin (two bones) | 0 | 65 175 | 13 278 |
| points into clip space | 0 (its own check passes) | 21 743 | 4 093 |

## 2. puppet, three times

```sh
for i in 1 2 3; do ./x ps2 puppet --release --test 2>&1 | grep -E "^frame|PS2TEST"; done
```

The line `frame N: ... work N us`, each run (before: 3 443 / 3 329 / 3 445 µs on the
first `feat/vu0` run; each vertex now has 3 more VU0 instructions, a few cycles). puppet
prints no checksum; it must pass its checks.

| Run | puppet work (us) |
|---|---|
| 1 | 3 475 |
| 2 | 3 357 |
| 3 | 3 471 |

## What the console showed (2026-12-19)

PAL slim (SCPH-70004), ps2link, the Pi's toolchain image `ps2dev-local` (built from an
older `ps2dev/ps2dev:latest`). Branch `feat/vu0` at `ebe1907`.

- `./x ps2 selftest --test` (debug): **28 passed, 0 failed**, no fault. The lines as
  printed:

  ```text
  Transform: size 48 align 16, translation at 0, rotation at 16, scale at 32
  VU0 vs FPU (VU0 on the console), largest difference in units in the last place: mat4*mat4 0, mat4*vec4 0, affine*affine 0, affine point 0, parent*transform 0, cross 0, skin 0
    ok    VU0 agrees with the FPU
    ok    VU0 points into clip space
  64 mat4*mat4: FPU 83889 cycles, VU0 4727 cycles
  64 parent*transform: FPU 70719 cycles, VU0 23800 cycles (of which the rotation matrix on the FPU 19217)
  64 two-bone skin vertices: FPU 65175 cycles, VU0 13278 cycles
  64 points into clip space: FPU 21743 cycles, VU0 4093 cycles
  ```

- Every function now gives the FPU's result to the bit: skin 16 → 0, parent·transform
  1 → 0. The model behind the fix (the operand order of each product) holds.
- **VU0 is faster than the FPU in every timed function**, parent·transform included
  (23 800 against 70 719 cycles, 3.0 times). Of VU0's 23 800 cycles, 19 217 are the
  rotation matrix, which is still made on the FPU: the VU0 part itself is about 4 600.
  These are debug-build cycles, as the page asks for (`./x ps2 selftest --test`).
- puppet: 10 of 10 checks, three runs 3 475 / 3 357 / 3 471 µs of work (first
  `feat/vu0` run: 3 443 / 3 329 / 3 445; `develop`: 3 970 / 3 969 / 3 977). The 3 more
  instructions a vertex cost 26 to 32 µs, and puppet stays 12.8 % under `develop`.

The first `feat/vu0` run (`cc83c61`), for the record (also in docs/vu0.md):
skin 16 and parent·transform 1 unit, selftest 27 of 28; rally 6 865 / 6 859 / 6 862 µs
against `develop`'s 7 173 / 7 174 / 7 173 (8 of 8 checks); console checksums equal to
`develop`'s for quads, sprites, pictures, cubes, triangle, models (0x5bdf3f20) and dusk
(0xf6960da7); `text` sizes quads 2 325 656, rally 2 810 448, puppet 2 660 208 bytes
(`develop`: 2 327 464, 2 811 928, 2 662 576). `gleamway` could not be run: a controller
is plugged into port 1 of this console, so the game waited for a player instead of
playing itself, and `tools/ps2-test`'s 20 s idle timeout never fired (why was not looked
into); the run was stopped by hand after an hour.

## Afterwards

Write the numbers into [docs/vu0.md](../docs/vu0.md) (the "Status" line and "Results on
the console") and the changelog, and delete this file.

## On `develop` at `16f2803` (VU0 merged), 2026-12-19

- `./x ps2 selftest --test`: **28 passed, 0 failed.**

  ```text
  Transform: size 48 align 16, translation at 0, rotation at 16, scale at 32
  VU0 vs FPU (VU0 on the console), largest difference in units in the last place: mat4*mat4 0, mat4*vec4 0, affine*affine 0, affine point 0, parent*transform 0, cross 0, skin 0
  64 mat4*mat4: FPU 83931 cycles, VU0 4733 cycles
  64 parent*transform: FPU 70713 cycles, VU0 23866 cycles (of which the rotation matrix on the FPU 19235)
  64 two-bone skin vertices: FPU 65167 cycles, VU0 13316 cycles
  64 points into clip space: FPU 21731 cycles, VU0 4071 cycles
  ```

- `./x ps2 puppet --release --test`, once: 10 of 10, `work 3391 us` at frame 170.
- `./x ps2 gleamway --release --test`: **not run to the end.** The game still found a
  controller ("a controller is plugged in: the game is yours") and waited for a player;
  the run was stopped. Note: `demo.rs` says to take the controller out of port 1, but
  `attract` gives the game to the player when any `Gamepad` exists, so a controller in
  port 2 stops the self-play too. gleamway's program: 3,411 KiB.
