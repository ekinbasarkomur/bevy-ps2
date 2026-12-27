# Vector maths on VU0

The PS2 has a small helper beside its main processor that does maths on four numbers at
once: **vector unit 0**, or VU0. This page explains what it is, where this engine uses
it, why Bevy's `Vec3` and `Vec3A` matter for it, and how a game can use it for its own
maths. You need no knowledge of the PS2 or of assembly to read it.

**Status:** measured on a console. Every function gives exactly the FPU's result, VU0
does each 3 to 18 times faster, and a frame's work is 12.8 % less in `puppet` and 4.3 %
less in `rally`. The first run found skinning 16 units off; the cause and the fix are in
[Why the same sum can come out different](#why-the-same-sum-can-come-out-different).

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

Every function here does its multiplications and additions **in the same order as the
compiler's FPU code for glam's maths**, each one rounded before the next: `(a·x + b·y) +
c·z`, never `a·x + (b·y + c·z)`, and with the two sides of each multiplication the same
way round (the next section says why that matters on the PS2). VU0's multiply-add
instructions are not used.

`examples/selftest` compares every function with glam on the FPU over the same 64
made-up inputs and prints the largest difference in *units in the last place* (1 means
the two floats are neighbours); more than 4 fails. On PC and web both sides are glam, so
it prints 0. On a console, after the fix (selftest 28 of 28):

| Function | Largest difference | FPU cycles (64) | VU0 cycles (64) |
|---|---|---|---|
| mat4·mat4 | 0 | 83 889 | 4 727 |
| mat4·vec4, affine·affine, affine point, cross | 0 | | |
| parent·transform | 0 | 70 719 | 23 800 (19 217 of them the rotation matrix, on the FPU) |
| skin (two bones) | 0 | 65 175 | 13 278 |
| points into clip space | 0 | 21 743 | 4 093 |

A frame's work as the programs print it, three runs each:

| | Without VU0 | VU0 | |
|---|---|---|---|
| `puppet` | 3 970 / 3 969 / 3 977 µs | 3 475 / 3 357 / 3 471 µs | −12.8 % |
| `rally` | 7 173 / 7 174 / 7 173 µs | 6 865 / 6 859 / 6 862 µs | −4.3 % |

(`rally` was timed before the fix; the fix costs puppet 26 to 32 µs a frame.) The
checksums of quads, sprites, pictures, cubes, triangle, models and dusk did not change.

The first console run, before the fix, for comparison:

| Function | Largest difference | FPU cycles (64) | VU0 cycles (64) |
|---|---|---|---|
| mat4·mat4, mat4·vec4, affine·affine, affine point, cross | 0 | 8 169 (mat4·mat4) | 4 888 |
| parent·transform | 1 | not comparable (see below) | |
| skin (two bones) | **16: failed** | 24 622 | 12 904 |
| points into clip space | within 4 | 21 293 | 4 103 |

The parent·transform timing was not fair: the FPU side's result was never used, so the
compiler left most of its work out of the timed part (626 cycles for 64 is too little).
Each timing now passes every input and every whole result through `black_box`, the
same loop on both sides, and also prints how long the rotation matrix alone takes (made
on the FPU on both sides). Skinning's 16 units are explained in
[What the console found, and the fix](#what-the-console-found-and-the-fix); with fair
timings every function is faster on VU0, parent·transform included.

## Two comparisons that are easy to mix up

There are two different questions about floats in this engine. They have different
answers.

**1. Inside the console: the FPU against VU0.** Both are parts of the same PS2 chip and
both follow the PS2's float rules. The question is only whether moving a piece of maths
from the FPU to VU0 changes anything *on the console*. `examples/selftest` measures
exactly that, and this is where the 16 units of skinning showed up. PC and web are not
part of it: they have no VU0, and every `ps2_rt::vu0` function there is the plain glam
expression the engine used before (`cfg(not(target_arch = "mips64"))` in
`crates/ps2-rt/src/vu0.rs`), so nothing about PC or web changed with this work.

**2. Between platforms: PC and web against the PS2.** A PC rounds to the nearest float;
the PS2 cuts towards zero and has no denormals, infinity or NaN. So the same sum can
end in another last digit on the two machines, and nothing in this engine hides that:
**the PC does not imitate PS2 floats**. Its maths is ordinary IEEE `f32`, including the
PC's stand-in for the VU1 drawing programs (`crates/ps2-gs/src/vu1.rs`, `run`). Yet the
reference examples (`triangle`, `quads`, `sprites`, `pictures`, `cubes`) draw the very
same picture on all three, checksum for checksum. Why:

- **Floats stop before the picture.** What reaches the graphics chip (the GS) is
  integers: positions in sixteenths of a pixel ("12.4 fixed point",
  `crates/ps2-gs/src/display.rs`, `xyz`), colours as bytes. A last-digit difference
  survives only if the number sits right on a boundary. Example: a corner at x =
  `100.2000` pixels on the console and `100.1999` on a PC is 1603.2 and 1603.198
  sixteenths: `1603` on both. Only a value within a last digit of a sixteenth's edge
  can land on the other side.
- **The 3D programs round in the middle on purpose.** VU1's programs add 1/32 of a pixel
  before they cut to sixteenths (`CENTRE` in `crates/ps2-gs/src/vu1.rs`: "the extra 1/32
  rounds to the nearest 1/16 pixel"), so a position is never near the cut unless its
  float is almost exactly halfway.
- **The drawing itself is integers, measured on a console.** The software GS on PC and
  web (`crates/ps2-softgs/src/lib.rs`) fills pixels with the chip's own integer
  arithmetic, measured from pictures read back from a console: shading from 52 pictures,
  texels from the 32 of `examples/texels`, both bit for bit.
- **The same time and the same random numbers.** A test checks at a fixed frame with the
  clock moved by one TV frame (`Clock::Frame`); `bevy_ps2::Rng` makes its numbers with
  integers only (`crates/bevy_ps2/src/random.rs`). The `fix/determinism` work was about
  this clock, not about floats: `scene` printed a different checksum in each run because
  Bevy's `Time` read the machine's clock.

What is **not** promised: a 3D scene can still differ by a pixel along an edge between a
PC and a console when a corner's float lands on the boundary on one and not on the
other ([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).
`cubes` happens to be identical everywhere; `models` and `dusk` print a checksum that is
compared from one console run to the next, while their checks on PC and web look at
pixels with a tolerance. Game logic that compares floats for exact equality can also take
another branch on a PC.

## Why the same sum can come out different

This section is for anyone who has never had to think about how a computer stores a
number with a fractional part.

### A float has a fixed number of digits

An `f32` keeps 24 binary digits of a number and where the point goes. Think of it as a
calculator that shows four digits: it can show `1.234` or `1234` or `0.001234`, but
never `1.2345`. Whatever does not fit is cut off.

The step from one number to the next one the calculator can show is called *one unit in
the last place* (ulp). With four digits, next to `1.234` is `1.235`: one ulp is `0.001`.
Next to `1234` is `1235`: one ulp is `1`. For an `f32`, one ulp near 1.0 is 2⁻²³, about
`0.00000012`; near 1000 it is about `0.00006`. "16 ulp" means the two answers are 16
steps apart.

### Order matters

Each step is cut to four digits before the next one. So the same maths done in another
order can end in another last digit.

- `(a + b) + c` against `a + (b + c)`, with `a = 1000`, `b = 0.6`, `c = 0.6`:
  `1000 + 0.6 = 1000.6`, cut to `1000`; plus `0.6` is `1000` again. The other way:
  `0.6 + 0.6 = 1.2`, and `1000 + 1.2 = 1001.2`, cut to `1001`. One last digit apart.
- `(a × b) + c` against a *fused* multiply-add (one instruction that adds before it
  cuts), with `a = b = 1.234`, `c = −1.522`: `1.234 × 1.234 = 1.522756`, cut to `1.522`;
  plus `c` gives `0`. Fused: `1.522756 − 1.522 = 0.000756`. That is why this engine
  never uses VU0's multiply-add instructions where the FPU does a multiply and then an
  add.

### How the PS2 cuts

A PC rounds to the *nearest* number it can show; the PS2's FPU and VU0 *cut towards
zero*: `2 ÷ 3` with four digits is `0.6667` on a PC and `0.6666` on a PS2. The PS2 also
treats numbers too small to hold in full (denormals) as 0 and has no infinity and no
"not a number" (sources: ps2tek's EE floating-point page; PCSX2). So a PS2 and a PC
disagree in the last digit all the time, which is fine. What matters here is the FPU
against VU0 *on the same console*: both cut the same way, so the same operations in the
same order give the same bits. The console showed that: 0 for every matrix function.

### Which side of a multiplication is which

On a PC, `a × b` and `b × a` are always the same. On the PS2 they are not quite.
Its multiplier (both the FPU's and VU0's) does not form the whole product before it
cuts: it drops some low bits of the partial sums on the way, and which bits depends on
the second number (the `ft` operand of `mul.s` or `vmul`). Most of the time it does not
show; sometimes the result is one step lower. An example from PCSX2's model of the
multiplier (the research behind its "soft float" work, PCSX2 pull request 12001):

```
fs = 1.0, ft = 1.2049308   →   1.2049307   (one step low)
fs = 1.2049308, ft = 1.0   →   1.2049308
fs = 0.015625, ft = 5.123  →   0.08004687  (one step low)
fs = 5.123, ft = 0.015625  →   0.08004688
```

For two numbers with all their digits in use, the two orders differ about once in 1 300
products. When one of them is a short number such as `5/64` (few digits in use), much
more often: about once in three, in the model. (A real skinned mesh's shares are
`n/255`, which use all their digits: about once in 1 100.) The Rust compiler treats `a * b` and
`b * a` as the same thing and picks either order when it builds the FPU code, so the
only way to match the FPU is to read which way round the compiler put each product, and
do the same on VU0.

### A difference near zero looks large

Ulps are counted in the size of the *answer*. When two big numbers nearly cancel, the
answer is small and its steps are small: one step of the parts becomes many steps of
the answer. Skinning mixes two bones: `5.1 × 0.5 + (−4.9) × 0.5`. Each part is about
2.5, where one step is 2⁻²² (about `0.00000024`); the answer, `0.1`, has steps of
2⁻²⁷ (about `0.0000000075`). One step's difference in one part is 32 steps of the
answer. The picture does not change (it is a millionth of a pixel), but the count is
large.

### What the console found, and the fix

The selftest mixes two bones with shares of `i/64` (short numbers), which is where the
order of a product shows most. Reading the selftest's console build (`objdump` of
`selftest.elf`):

- the FPU code multiplies **share × position** (`mul.s $f0, $f12, $f13` with the share
  in `$f12`), VU0 did **position × share** (`vmulx $vf12, $vf12, $vf11x`);
- the FPU code multiplies **point × matrix** for positions; VU0 did matrix × point;
- for directions (normals) both did matrix × direction.

A model of both sequences on a PC with PCSX2's multiplier and adder
(`PS2Float.cpp` of pull request 12001) gives, for the selftest's inputs: skin 8 ulp
with the old order (16 on the console, whose inputs differ in their last digits),
0 with the share and point turned round. The other functions come out 0, as on the
console. If the multiplier worked the other way round (the first operand deciding), the
model gives 0 for the *old* skinning code, which the console contradicts.

The fix: VU0 now multiplies in the compiler's order. The shares are handed to VU0 in all
four lanes (`vmul` of a share vector by the position), and the point's x, y and z are
copied into all lanes first (`vaddx $vf25, $vf0, $vf9x`: adding 0 changes nothing).
`transform_compose` does the same for scale × rotation, which explains its 1 ulp. That
is 3 more VU0 instructions per vertex (about 3 cycles). On the console, after the fix:
skin 0 and parent·transform 0, selftest 28 of 28.

One thing stays true: "the same as the FPU" means the same as *this* build's FPU code.
Another compiler version may put a product the other way round; the selftest is what
catches that. The pictures do not depend on it.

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
| `vmul` | four lanes times four lanes | `vmul.xyz $vf12, $vf11, $vf12` | `0x4bcc5b2a` |
| `vadd` | four lanes plus four lanes | `vadd.xyzw $vf3, $vf1, $vf2` | `0x4be208e8` |
| `vaddx` (`y`, `z`, `w`) | four lanes plus one lane of another; with `$vf0` (0, 0, 0, 1), copies one lane into the others | `vaddx.xyz $vf25, $vf0, $vf9x` | `0x4bc90640` |
| `vopmula`, `vopmsub` | the two halves of a cross product | `vopmula.xyz $ACC, $vf1, $vf2` | `0x4bc20afe` |

Sources: the encodings of GNU binutils' R5900 assembler (`opcodes/mips-opc.c`, run as
`mips64r5900el-ps2-elf-as` from the ps2dev toolchain); what each instruction does to
which lane, PCSX2's VU interpreter (`pcsx2/VUops.cpp`); the use of these instructions
from ordinary programs without any set-up, PS2SDK's `ee/math3d`. No Sony documentation.

Each function is one block of instructions: it loads what it needs into VU0's registers,
computes, and stores the result, so the compiler never has to know VU0 exists. The
addresses go in fixed registers (`$4` to `$7`) because the instruction numbers name
them.

## The features of this chapter, one by one

### Vector maths on VU0

#### What it is

The PlayStation 2 has a small helper beside its main processor that does maths on four
numbers at once: vector unit 0, or VU0. The engine uses it for the heavy matrix work of
a frame, and a game can use the same functions for its own maths. On a PC and the web
the same functions do the ordinary maths, with the same result.

#### Turn it on

Nothing to do for the engine's own use: passing transforms down, skinned meshes and
meshes cut at the edge of the view go through VU0 on the console. For your own maths,
call the functions of `ps2_rt::vu0`; `ps2-rt` is already a dependency of a game made
with `./x new`.

#### Smallest example

```rust
use bevy_math::{Mat4, Vec4};
use ps2_rt::vu0;

fn lamp_position(pole: &Mat4, turn: &Mat4) -> Vec4 {
    let along = vu0::mat4_mul_mat4(pole, turn);   // pole * turn, on VU0
    vu0::mat4_mul_vec4(&along, Vec4::new(2.0, 0.0, 0.0, 1.0))
}
```

#### Settings and defaults

There is nothing to set. Each function stands for one expression:

| Function | The same as |
|---|---|
| `mat4_mul_mat4(&a, &b)` | `a * b` |
| `mat4_mul_vec4(&m, v)` | `m * v` |
| `mat4_mul_points(&m, &points, &mut out)` | Every point through the matrix |
| `affine_mul_affine(&a, &b)` | `a * b` |
| `affine_transform_point3a(&a, p)` | `a.transform_point3a(p)` |
| `transform_compose(&parent, &child)` | A parent's place times a child's `Transform` |
| `vec3a_cross(a, b)` | `a.cross(b)` |

#### Blender properties

None: this is set in code.

#### Example program

- [`selftest`](testing.md#the-selftest-example): compares every function with the ordinary maths
  over the same inputs, and times both on a console.
- [`puppet`](animation/bones.md#the-puppet-example), [`rally`](examples/rally.md): the two programs
  whose frames were timed with and without VU0.

#### Used in

Every example in which `vu0` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`selftest`](testing.md#the-selftest-example) | `vu0` at `examples/selftest/src/lib.rs` line 197 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2 and measured**. Every function gives
  exactly the FPU's result, each is 3 to 18 times faster, and a frame's work is 12.8 %
  less in `puppet` and 4.3 % less in `rally`.
- Prefer aligned types in data you go through every frame: `Vec3A`, `Vec4`, `Mat4`,
  `Affine3A`. A `Vec3` costs a copy before VU0 can use it.
- Keep VU0 maths on one thread, where a game's systems run.
- Small things stay on the FPU: adding two vectors, a single dot product, a length.
- Not on VU0: rotating a vector by a `Quat`, dot products, normalising, a quaternion
  into a rotation matrix.

#### Guide and reference

- Guide: [Vector maths on VU0](#using-it-in-your-own-game),
  [results on the console](#results-on-the-console),
  [the optimisation catalog](optimise/vu0.md)
- Reference: `ps2_rt::vu0` is part of `ps2-rt`, not of the plugin: see the
  [API documentation](getting-started.md#the-api-documentation)
- Related features: [Bones and skins](animation/bones.md#bones-and-skins), [Frame counters](debugging.md#frame-counters),
  [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console)
