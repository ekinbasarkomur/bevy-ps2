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
| mat4*mat4 | | | |
| mat4*vec4, affine*affine, affine point, cross | | — | — |
| parent*transform | | | |
| parent*transform: rotation matrix alone | — | | |
| skin (two bones) | | | |
| points into clip space | | | |

## 2. puppet, three times

```sh
for i in 1 2 3; do ./x ps2 puppet --release --test 2>&1 | grep -E "^frame|PS2TEST"; done
```

The line `frame N: ... work N us`, each run (before: 3 443 / 3 329 / 3 445 µs on the
first `feat/vu0` run; each vertex now has 3 more VU0 instructions, a few cycles). puppet
prints no checksum; it must pass its checks.

| Run | puppet work (us) |
|---|---|
| 1 | |
| 2 | |
| 3 | |

## Afterwards

Write the numbers into [docs/vu0.md](../docs/vu0.md) (the "Status" line and "Results on
the console") and the changelog, and delete this file.
