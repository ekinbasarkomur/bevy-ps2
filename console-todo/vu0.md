# Console run: Bevy's vector maths on VU0 (branch `feat/vu0`)

Nothing of this branch has run on a console. It was built and checked on a Mac: on a
PC and in WebAssembly (same checksums as before), and linked for the console with the
toolchain image, where the instruction check passed. Delete this file once the runs are
done and [docs/vu0.md](../docs/vu0.md) says what was seen.

What changed: `ps2_rt::vu0`, functions that do glam's maths on the console's vector unit
VU0 (glam itself on PC and web), used in three places of the engine: passing transforms
down to children (`transform.rs`), skinned meshes (`skin.rs`), and meshes cut at the
edge of the view (`render3d.rs`). The first commit of the branch is the `#[repr(C)]`
patch on Bevy's `Transform` (`patches/bevy_transform/PATCH.md`).

## 1. VU0 against the FPU: selftest

```sh
git checkout feat/vu0
./x ps2 selftest --test
```

It must pass. Copy these lines into the table below:

- `VU0 vs FPU (VU0 on the console), largest difference in units in the last place: ...`
  — one number per function. 0 everywhere means VU0 and the FPU round the same way and
  the console's results are exactly what they were. Anything from 1 to 4 passes the
  check but means the console's pictures can differ in the last bit from before (see
  section 3). More than 4 fails the check: then one instruction word or one operand
  order is wrong; say which function.
- `64 mat4*mat4: FPU N cycles, VU0 N cycles`, and the same for `parent*transform`,
  `two-bone skin vertices` and `points into clip space`.
- `Transform: size 48 align 16, translation at 0, rotation at 16, scale at 32`.

If the program stops with a fault screen instead (an address error or "coprocessor
unusable" at an `lqc2`), copy the screen: it would mean the BIOS does not let ordinary
programs use VU0, or that an address was not a multiple of 16. Open sources say neither
should happen (PS2SDK's `math3d` uses these instructions with no set-up).

| Function | Largest difference (units in the last place) | FPU cycles | VU0 cycles |
|---|---|---|---|
| mat4*mat4 | | | — |
| mat4*vec4 | | — | — |
| affine*affine | | — | — |
| affine point | | — | — |
| parent*transform | | | |
| cross | | — | — |
| skin (two bones) | | | |
| points into clip space | | | |

## 2. Frame times: puppet and rally

The frame log (`--features=bevy_ps2/frame-log`, `PS2_FRAME_LOG`) is on branch
`exp/size-base`, not on `develop`, so this uses the frame time the examples already
print at their check frame. Run each on `develop` and on `feat/vu0`, three times each:

```sh
for branch in develop feat/vu0; do
  git checkout $branch
  for i in 1 2 3; do
    ./x ps2 puppet --release --test 2>&1 | grep -E "^frame|PS2TEST"
    ./x ps2 rally --release --test 2>&1 | grep -E "^frame|PS2TEST"
  done
done
```

- `puppet`: the line `frame N: ... work N us` (the skinned fish: the bone matrices and
  every bent position go through VU0).
- `rally`: `work N us (3D N us, 2D N us; slowest N us)` (transforms of the moving
  cars' children, and the meshes cut at the edge of the view).

| Example | `develop` work (us) | `feat/vu0` work (us) | Notes |
|---|---|---|---|
| puppet | | | |
| rally | | | |
| rally, slowest | | | |

Also worth one run each, if time allows: `./x ps2 gleamway --release --test` and
`./x ps2 scene --release --test`: they must pass as they do on `develop`.

## 3. Checksums on the console

PC and web checksums do not change (checked on the Mac: quads `0x3d83e41d`, cubes
`0x97fc3c44`, and every example's checks). On the console:

- If section 1 printed 0 for every function: nothing changes, every console checksum
  stays what it was.
- If not: a checksum of a frame that contains a skinned mesh, a child entity whose
  parent moves, or a mesh cut at the edge of the view can change in the console run only,
  because a position differs in its last bit. Examples whose console frame checksum may
  move then: `puppet` (skinning) and any 3D example with child entities or meshes at
  the edge of the view (`rally`, `scene`, perhaps `cubes`). `sprites`, `pictures` and
  `triangle` are 2D and must not change.
  Write down which ones changed; the fix would be to keep that one function on the FPU.

## 4. Sizes (from the Mac)

`./x ps2 <example> --release`, `text` of `mips64r5900el-ps2-elf-size`, bytes:

| Example | Before (`#[repr(C)]` patch only) | After | Change |
|---|---|---|---|
| quads | 2 327 008 | 2 326 296 | −712 |
| rally | 2 814 480 | 2 814 208 | −272 |
| puppet | 2 662 032 | 2 658 768 | −3 264 |

Check that the console's machine gets the same within a few hundred bytes.

## Afterwards

Write the numbers into [docs/vu0.md](../docs/vu0.md) (its "Status" line and the
section on results) and the changelog, and delete this file.
