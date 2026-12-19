# Vector maths on VU0

The PS2 has a small helper beside its main processor that does maths on four numbers at
once: **vector unit 0**, or VU0. This page explains what it is, where this engine uses
it, why Bevy's `Vec3` and `Vec3A` matter for it, and how a game can use it for its own
maths. You need no knowledge of the PS2 or of assembly to read it.

**Status:** not run on a console yet. Everything here passes on a PC and on the web,
builds for the console and passes the console build's instruction check; whether VU0
gives exactly the FPU's results, and how much time it saves, is measured by the console
run listed in `console-todo/vu0.md`.

## What VU0 is

The PS2's main chip, the *Emotion Engine*, has several parts. The ones that do
arithmetic:

```
 Emotion Engine
 ┌──────────────────────────────────────────────────────────────┐
 │  CPU core (runs your Rust code)                              │
 │    ├── FPU: one f32 at a time        a * b                   │
 │    └── VU0: four f32 at a time       (a, b, c, d) * (e, f, g, h)
 │                                                              │
 │  VU1: four f32 at a time, runs its own program: the engine   │
 │       uses it to transform and light every triangle drawn    │
 └──────────────────────────────────────────────────────────────┘
```

- The **FPU** works on one `f32`. Every `a * b` or `a + b` in Rust on the console is one
  FPU instruction.
- **VU0** has 32 registers of 16 bytes each. Every register holds four `f32`, called
  x, y, z and w. One VU0 instruction works on all four at once.
- **VU1** is VU0's bigger twin. It runs a program of its own; the engine already uses it
  to draw 3D meshes ([Architecture](ARCHITECTURE.md#the-vector-unit-vu1)).

The CPU can hand VU0 instructions one at a time, in the middle of ordinary code. This is
called *macro mode*, and it is how this engine uses VU0.

### One example: four multiplications

Multiplying a `Vec4` by a number on the FPU takes four instructions:

```
FPU:   x' = x * s      y' = y * s      z' = z * s      w' = w * s      (4 instructions)
VU0:   (x', y', z', w') = (x, y, z, w) * s                              (1 instruction)
```

A 4×4 matrix times a 4×4 matrix is 64 multiplications and 48 additions: 112 FPU
instructions. On VU0 it is 16 multiplications and 12 additions of four lanes each, plus
8 loads and 4 stores: 40 instructions.

## Why `Vec3` and `Vec3A` matter

VU0 loads a register from memory with one instruction (`lqc2`, "load quadword"): 16 bytes,
from an address that is a multiple of 16. Anything else has to be copied into such a
block first.

glam (the maths library under Bevy) has two kinds of three-number vector:

```
Vec3   12 bytes, any address that is a multiple of 4

        byte  0        4        8        12
              ├────────┼────────┼────────┤
              │   x    │   y    │   z    │          next thing starts here
              └────────┴────────┴────────┘

       A list of Vec3: every second one starts in the middle of a 16-byte block.

        0        4        8        12       16       20       24       28       32
        ├────────┼────────┼────────┼────────┼────────┼────────┼────────┼────────┤
        │  x0    │  y0    │  z0    │  x1    │  y1    │  z1    │  x2    │  y2    │ ...
        └────────┴────────┴────────┴────────┴────────┴────────┴────────┴────────┘
                                   ▲ Vec3 number 1 starts at 12: VU0 cannot load it

Vec3A  16 bytes, always at a multiple of 16 (the A is for "aligned")

        0        4        8        12       16
        ├────────┼────────┼────────┼────────┤
        │   x    │   y    │   z    │ unused │          one VU0 load
        └────────┴────────┴────────┴────────┘
```

`Vec4`, `Quat`, `Mat4` (four `Vec4`), `Mat3A` (three `Vec3A`) and `Affine3A` (a `Mat3A`
and a `Vec3A`; Bevy's `GlobalTransform` is one) are all laid out like `Vec3A`: VU0 loads
them straight from where they are.

So there are two cases, and the engine says for each use which one it is:

- **Already aligned**: the data is one of the aligned types. VU0 loads it directly.
- **Copied**: the data is `Vec3`. Each one is first copied into an aligned block (a few
  instructions), then loaded. This pays when the maths done on it is much more than the
  copy, as when a point is multiplied by a whole matrix.

### Bevy's `Transform`

`Transform` is `translation: Vec3, rotation: Quat, scale: Vec3`. Rust is free to order a
struct's fields as it likes. It put `rotation` first (it must start at a multiple of 16),
`translation` after it and `scale` right after that, at byte 28: not loadable. The engine
patches Bevy's `bevy_transform` with one line, `#[repr(C)]`, which keeps the fields in
the order they are written. `Quat` must still start at a multiple of 16, so the padding
falls where it helps:

```
Transform as Rust laid it out:
 0                16            28            40      48
 ├────────────────┼─────────────┼─────────────┼───────┤
 │    rotation    │ translation │    scale    │  pad  │
 └────────────────┴─────────────┴─────────────┴───────┘
                                ▲ scale at 28: VU0 cannot load it

Transform with #[repr(C)]:
 0            12  16                32            44  48
 ├────────────┼───┼─────────────────┼─────────────┼───┤
 │translation │pad│    rotation     │    scale    │pad│
 └────────────┴───┴─────────────────┴─────────────┴───┘
   translation at 0, rotation at 16, scale at 32: each one VU0 load
```

The size stays 48 bytes. `crates/bevy_ps2/src/transform.rs` checks the layout when the
game is built, and `examples/selftest` prints it on every platform. The patch is in
`patches/bevy_transform/` (see its `PATCH.md`).

## Where the engine uses VU0

All three run only on the console. On PC and web the same functions do the glam maths
the engine did before, so pictures and checksums there do not change.

| Where | What | Data |
|---|---|---|
| Passing transforms down (`transform.rs`) | A child's place in the world: its parent's `GlobalTransform` times its own `Transform`, for every child in a tree that moved | Already aligned: the parent's `GlobalTransform` and the child's `Transform` are loaded from the components. The rotation matrix is made from the quaternion on the FPU first (its terms do not line up in lanes); scaling it and multiplying by the parent is done on VU0. |
| Skinned meshes (`skin.rs`) | Each bone's matrix for the frame (two 4×4 products per bone); then each position and its direction carried by one or two bones and mixed | Matrices: already aligned. Positions and directions: copied (they are `Vec3` in the mesh), two copies against about 35 FPU operations per bone. |
| Meshes cut at the edge of the view (`render3d.rs`) | Every position of a mesh that the CPU must cut, into clip space: a 4×4 matrix times `(x, y, z, 1)` | Copied: the mesh's positions are `Vec3`. One copy against 16 multiplications and 12 additions. |

Particles and collision were left as they are: particles move by a few additions each,
which VU0 would not shorten, and collision's tests are mostly comparisons and single
dot products (see [What is not on VU0](#what-is-not-on-vu0)).

## Using it in your own game

The functions are in `ps2_rt::vu0`. Each one stands for one glam expression, gives the
same result as that expression on PC and web, and uses VU0 on the console:

| Function | The same as |
|---|---|
| `mat4_mul_mat4(&a, &b)` | `a * b` |
| `mat4_mul_vec4(&m, v)` | `m * v` |
| `mat4_mul_points(&m, &points, &mut out)` | `out.extend(points.iter().map(\|p\| m * p.extend(1.0)))` |
| `affine_mul_affine(&a, &b)` | `a * b` |
| `affine_transform_point3a(&a, p)` | `a.transform_point3a(p)` |
| `transform_compose(&parent, &child)` | `parent * Affine3A::from_scale_rotation_translation(child.scale, child.rotation, child.translation)` |
| `vec3a_cross(a, b)` | `a.cross(b)` |
| `skin_point_normal(&first, second, position, normal)` | one position and direction carried by one bone, or mixed from two (see the function's documentation) |

An example: a game that places a hundred lamps around a pole, each turned a little
further, and wants their positions in the world:

```rust
use bevy_math::{Mat4, Vec4};
use ps2_rt::vu0;

fn lamp_positions(pole: &Mat4, out: &mut Vec<Vec4>) {
    out.clear();
    for i in 0..100 {
        let turn = Mat4::from_rotation_y(i as f32 * 0.1);
        let along = vu0::mat4_mul_mat4(pole, &turn);   // pole * turn, on VU0
        out.push(vu0::mat4_mul_vec4(&along, Vec4::new(2.0, 0.0, 0.0, 1.0)));
    }
}
```

(In a game made with `./x new`, `ps2-rt` is already a dependency; Bevy's maths types are
glam's, so `bevy_math::Mat4` and `glam::Mat4` are the same type.)

Three things to know:

1. **Prefer aligned types in data you go through every frame**: `Vec3A`, `Vec4`, `Mat4`,
   `Affine3A`. A `Vec3` costs a copy before VU0 can use it; that copy is worth it for a
   matrix product, not for one addition.
2. **One thread.** VU0's registers are not saved when the console switches between
   threads (no open source shows that they are). Each function loads, computes and
   stores in one go, so it is safe unless two threads use VU0 and one interrupts the
   other. A game's systems run on one thread; keep VU0 maths there.
3. **Small things stay on the FPU.** Adding two vectors, a single dot product, a
   length: the work of getting the numbers into VU0 and back is as much as the maths.

## Results on the console

The FPU and VU0 both bend the IEEE 754 rules the same way: they round towards zero,
treat very small numbers (denormals) as zero, and have no infinity or NaN (sources:
ps2tek's "IEEE 754 differences"; PCSX2 sets both to round towards zero,
`pcsx2/Pcsx2Config.cpp`).

Every function here does its multiplications and additions **in the same order as glam
does on the FPU**, each one rounded before the next: `(a·x + b·y) + c·z`, never `a·x +
(b·y + c·z)`. VU0's multiply-add instructions are avoided where a separate multiply and
add would round the same way, so nothing depends on how VU0 rounds inside one
instruction. If VU0's adder and multiplier round exactly as the FPU's do, the results
are the same bit for bit. PCSX2 models them that way, but no open source says what the
hardware does in every case.

`examples/selftest` compares every function with glam on the FPU over the same 64
made-up inputs and prints the largest difference in *units in the last place* (1 means
the two floats are neighbours). On PC and web both sides are glam, so it prints 0; the
console run will say. If it is not 0, pictures still look the same (the difference is a
millionth of a pixel), but the console's own checksums of a frame (where a test has one)
can change.

## What is not on VU0

| Not done | Why |
|---|---|
| Rotating a vector by a `Quat` (`q * v`) | glam's formula needs two dot products, and a dot product on VU0 is a multiply and then adding lanes one by one: as many steps as on the FPU. |
| Dot products, lengths, normalising | The same: one result from four lanes. The FPU's square root is one instruction already (`ps2_rt::float::sqrt`). |
| A quaternion into a rotation matrix | Its nine terms do not line up in lanes; done on the FPU, then handed to VU0. |
| A whole loop on VU0 | Each call reloads its matrix (four loads, about four cycles). Keeping a matrix in VU0's registers across calls would save that, but anything run in between could change them. |

## How it is written

For the curious. The Rust compiler's assembler does not know VU0's instructions, so each
one is written as a number, the instruction's 32 bits, with `.word` (the same way
`ps2_rt::float::sqrt` writes the FPU's square root). The numbers are made by small
functions in `crates/ps2-rt/src/vu0.rs` when the game is compiled, and a test holds them
to the numbers the PS2 toolchain's GNU assembler gives for the same instructions:

| Instruction | What it does | Example | Word |
|---|---|---|---|
| `lqc2` | load 16 bytes into a VU0 register | `lqc2 $vf1, 0($a0)` | `0xd8810000` |
| `sqc2` | store a VU0 register | `sqc2 $vf1, 0($a2)` | `0xf8c10000` |
| `vmulx` (`y`, `z`, `w`) | four lanes times one lane of another register | `vmulx.xyzw $vf3, $vf1, $vf2x` | `0x4be208d8` |
| `vadd` | four lanes plus four lanes | `vadd.xyzw $vf3, $vf1, $vf2` | `0x4be208e8` |
| `vopmula`, `vopmsub` | the two halves of a cross product | `vopmula.xyz $ACC, $vf1, $vf2` | `0x4bc20afe` |

Sources: the encodings of GNU binutils' R5900 assembler (`opcodes/mips-opc.c`, run as
`mips64r5900el-ps2-elf-as` from the ps2dev toolchain); what each instruction does to
which lane, PCSX2's VU interpreter (`pcsx2/VUops.cpp`); the use of these instructions
from ordinary programs without any set-up, PS2SDK's `ee/math3d`. No Sony documentation.

Each function is one block of instructions: it loads what it needs into VU0's registers,
computes, and stores the result, so the compiler never has to know VU0 exists. The
addresses go in fixed registers (`$4` to `$7`) because the instruction numbers name
them.
