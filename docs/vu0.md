# Vector maths on VU0

The PlayStation 2 has a small helper beside its main processor that does maths on four
numbers at once: **vector unit 0**, or VU0. The engine hands it the heavy matrix work
of a frame, and a game can call the same functions for its own maths. On a PC and on
the web the same functions do the ordinary maths, with the same result. You need no
knowledge of the PlayStation 2 or of assembly to read this chapter.

**Status:** built, and measured on a console. Every function gives exactly the result
the console's ordinary float processor gives, VU0 does each 3 to 18 times faster, and a
frame's work is 12.8 % less in `puppet` and 4.3 % less in `rally`. The first console run
found skinning 16 units off; the cause and the fix are in
[Why the same sum can come out different](#why-the-same-sum-can-come-out-different).
None of this can be seen in a picture: the pictures are the same with and without VU0,
which is the point.

## In this chapter

- [What VU0 is](#what-vu0-is): the three parts of the console that do arithmetic.
- [Why `Vec3` and `Vec3A` matter](#why-vec3-and-vec3a-matter): what VU0 can load in one
  go, and why the engine changes the layout of Bevy's `Transform`.
- [Where the engine uses VU0](#where-the-engine-uses-vu0): three places, with their
  code, and which functions nothing in the engine calls yet.
- [The functions of `ps2_rt::vu0`](#the-functions-of-ps2_rtvu0): the eight functions,
  using them in a game, what to try, what goes wrong.
- [Results on the console](#results-on-the-console): the measured figures.
- [Two comparisons that are easy to mix up](#two-comparisons-that-are-easy-to-mix-up):
  the float processor against VU0, and a PC against the console.
- [Why the same sum can come out different](#why-the-same-sum-can-come-out-different):
  floats from zero, and what the console found.
- [What is not on VU0](#what-is-not-on-vu0) and [How it is written](#how-it-is-written).

## What VU0 is

The PlayStation 2's main chip, the *Emotion Engine*, has several parts. The ones that do
arithmetic:

```text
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

- The **FPU** (floating-point unit) works on one `f32`, Rust's 32-bit number with a
  fractional part. Every `a * b` or `a + b` in Rust on the console is one FPU
  instruction.
- **VU0** has 32 registers of 16 bytes each. Every register holds four `f32`, called
  x, y, z and w: its four *lanes*. One VU0 instruction works on all four at once.
- **VU1** is VU0's bigger twin. It runs a program of its own; the engine uses it to
  draw 3D meshes ([Architecture](ARCHITECTURE.md#the-vector-unit-vu1)). This chapter is
  not about VU1.

The CPU can hand VU0 instructions one at a time, in the middle of ordinary code. This is
called *macro mode*, and it is the only way this engine uses VU0. The other way, a small
program that runs on VU0 beside the CPU (*micro mode*), is not built
([the optimisation catalog](optimise/vu0.md#small-programs-in-micro-mode)).

### One example: four multiplications

Multiplying a `Vec4` (four numbers) by one number takes four instructions on the FPU:

```text
FPU:   x' = x * s      y' = y * s      z' = z * s      w' = w * s      (4 instructions)
VU0:   (x', y', z', w') = (x, y, z, w) * s                              (1 instruction)
```

A 4×4 matrix times a 4×4 matrix is 64 multiplications and 48 additions: 112 FPU
instructions. On VU0 it is 16 multiplications and 12 additions of four lanes each, plus
8 loads and 4 stores: 40 instructions. That count can be read off the code
(`mat4_mul_mat4` in `crates/ps2-rt/src/vu0.rs`).

## Why `Vec3` and `Vec3A` matter

VU0 loads a register from memory with one instruction (`lqc2`, "load quadword"; a
quadword is 16 bytes), and only from an address that is a multiple of 16. Anything else
has to be copied into such a block first. So how a game's data is laid out decides
whether VU0 is worth using on it.

glam (the maths library under Bevy) has two kinds of three-number vector:

```text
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

```text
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

The size stays 48 bytes. The patch is in `patches/bevy_transform/` (its `PATCH.md` has
the one-line difference). The layout is held in three places, so that a new version of
Bevy or of glam cannot move a field without the build or a test saying so:

From `crates/bevy_ps2/src/transform.rs`, lines 61-71:

```rust
#[cfg(target_arch = "mips64")]
const _: () = {
    use bevy_math::Affine3A;
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<Transform>() == 48 && align_of::<Transform>() == 16);
    assert!(offset_of!(Transform, translation) == 0);
    assert!(offset_of!(Transform, rotation) == 16);
    assert!(offset_of!(Transform, scale) == 32);
    assert!(size_of::<GlobalTransform>() == 64 && align_of::<GlobalTransform>() == 16);
    assert!(offset_of!(Affine3A, matrix3) == 0 && offset_of!(Affine3A, translation) == 48);
};
```

`const _: () = { ... }` is a block the compiler works out while it builds: if an
`assert!` in it is false, the game does not compile. `target_arch = "mips64"` is how
this code base says "on the console". A second block in the same file, for every
platform, holds `Transform` to `ps2_rt::vu0::TransformLayout`, the type the VU0 function
takes. And `examples/selftest` prints the numbers when it runs and checks them
("Transform layout"), on the console, a PC and the web.

## Where the engine uses VU0

Three places, all on the console only. On a PC and the web the same functions do the
glam maths the engine did before, so pictures and checksums there did not change when
VU0 came in.

| Where | What | Data |
|---|---|---|
| Passing transforms down (`transform.rs`) | A child's place in the world: its parent's `GlobalTransform` times its own `Transform`, for every child in a tree that moved | Already aligned: both are loaded from the components. The rotation matrix is made from the quaternion on the FPU first (its terms do not line up in lanes); scaling it and multiplying by the parent is done on VU0. |
| Skinned meshes (`skin.rs`) | Each bone's matrix for the frame (two 4×4 products per bone); then each position and its direction carried by one or two bones and mixed | Matrices: already aligned. Positions and directions: copied (they are `Vec3` in the mesh), two copies against about 35 FPU operations per bone. |
| Meshes cut at the edge of the view (`render3d/cutting.rs`) | The positions of a mesh's triangles that may need cutting, into clip space (the space in which "inside the view" is a simple test): a 4×4 matrix times `(x, y, z, 1)` | Copied: the mesh's positions are `Vec3`. One copy against 16 multiplications and 12 additions. |

**Transforms.** The engine has its own system for passing transforms down
([Bevy on the console](inside/bevy-on-the-console.md)). The one product in it goes
through this function:

From `crates/bevy_ps2/src/transform.rs`, lines 89-101:

```rust
/// `parent * child`, Bevy's `GlobalTransform * Transform`: on VU0 on the console, loading
/// both straight from the components; on PC and web glam's maths, as Bevy does it.
#[inline]
fn compose(parent: &GlobalTransform, child: &Transform) -> GlobalTransform {
    // SAFETY: the layouts are the same (checked above at compile time).
    unsafe {
        let parent = &*core::ptr::from_ref(parent).cast::<Affine3A>();
        let child = &*core::ptr::from_ref(child).cast::<ps2_rt::vu0::TransformLayout>();
        core::mem::transmute::<Affine3A, GlobalTransform>(ps2_rt::vu0::transform_compose(
            parent, child,
        ))
    }
}
```

Nothing is copied: the two `cast` lines only tell the compiler to read the components
as the types the VU0 function takes, which is allowed because the layouts are the same.
This is why the `#[repr(C)]` patch exists.

**Skinning.** A skinned mesh is one that bones bend
([Bones and skins](animation/bones.md#bones-and-skins)). Once a frame, each bone gets a
matrix, and every position of the mesh is carried by its one or two bones:

From `crates/bevy_ps2/src/skin.rs`, lines 166-188:

```rust
    for (bone, from_rest) in skin.bones.iter().zip(&skin.from_rest) {
        let now = places
            .get(*bone)
            .map_or(Mat4::IDENTITY, |place| place.to_matrix());
        // On VU0 on the console (both matrices are 16-byte aligned already).
        let into_mesh_now = ps2_rt::vu0::mat4_mul_mat4(&into_mesh, &now);
        skin.matrices
            .push(ps2_rt::vu0::mat4_mul_mat4(&into_mesh_now, from_rest));
    }
    let matrices = &skin.matrices;
    // Every position once (on VU0 on the console: the bone matrices are loaded from where
    // they are, each position and direction is copied into an aligned block first)...
    skin.bent.clear();
    skin.bent.extend(
        skin.rest
            .iter()
            .map(|&(position, normal, [first, second, share])| {
                // Most positions hang on one bone only; the others are mixed from two.
                let second =
                    (share < 255).then(|| (&matrices[second as usize], share as f32 / 255.0));
                ps2_rt::vu0::skin_point_normal(&matrices[first as usize], second, position, normal)
            }),
    );
```

The first loop is the "already aligned" case, the second the "copied" one: `position`
and `normal` are `Vec3`, and `skin_point_normal` copies them into a 16-byte block on its
way in.

**Meshes at the edge of the view** take one line:

From `crates/bevy_ps2/src/render3d/cutting.rs`, lines 149-149:

```rust
        *clip = ps2_rt::vu0::mat4_mul_vec4(&self.to_clip, at.extend(1.0));
```

It runs once for each corner that may matter, so the position is made into a `Vec4` right
there. What stays ordinary FPU maths is the matrix itself (`guard_view_projection *
model`, a plain glam product, once per mesh), the boxes that spare most corners this step
([Clipping](optimise/vu1.md#clipping-and-the-guard-band)) and the tests after it.

**What the engine does not use.** A search of `crates/` finds `ps2_rt::vu0` in these
three files and nowhere else. Of the eight functions, the engine calls four:
`transform_compose`, `mat4_mul_mat4`, `skin_point_normal` and `mat4_mul_vec4`.
`mat4_mul_points`, `affine_mul_affine`, `affine_transform_point3a` and `vec3a_cross` are
called only by `examples/selftest`, which compares them with the
FPU; they are there for games. Particles and collision were left as they are: particles
move by a few additions each, which VU0 would not shorten, and collision's tests are
mostly comparisons and single dot products (see
[What is not on VU0](#what-is-not-on-vu0)).

## The functions of `ps2_rt::vu0`

A game can use VU0 for its own maths without writing a line of assembly: the functions
are in `ps2_rt::vu0` (`ps2-rt` is already a dependency of a game made with `./x new`).
Each one stands for one glam expression, gives the same result as that expression on a
PC and the web, and runs on VU0 on the console:

| Function | The same as | Data |
|---|---|---|
| `mat4_mul_mat4(&a, &b)` | `a * b` | aligned |
| `mat4_mul_vec4(&m, v)` | `m * v` | aligned |
| `mat4_mul_points(&m, &points, &mut out)` | `out.extend(points.iter().map(\|p\| m * p.extend(1.0)))` | copied: the points are `Vec3` |
| `affine_mul_affine(&a, &b)` | `a * b` | aligned |
| `affine_transform_point3a(&a, p)` | `a.transform_point3a(p)` | aligned |
| `transform_compose(&parent, &child)` | `parent * Affine3A::from_scale_rotation_translation(child.scale, child.rotation, child.translation)`; `child` is a `TransformLayout` | aligned |
| `vec3a_cross(a, b)` | `a.cross(b)` | aligned |
| `skin_point_normal(&first, second, position, normal)` | one position and direction carried by one bone, or mixed from two by the first one's share | copied: position and normal are `Vec3` |

There is nothing to switch on and nothing to set. The constant `ps2_rt::vu0::ON_VU0`
says whether the functions run on VU0 here (the console) or on glam (a PC, the web).

The smallest use is the example in the module's own documentation, which `cargo test`
compiles and runs (the `//!` in front of each line marks it as documentation):

From `crates/ps2-rt/src/vu0.rs`, lines 14-20:

```rust
//! use glam::{Mat4, Vec3, Vec4};
//! let turn = Mat4::from_rotation_y(0.5);
//! let moved = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
//! // The same as `moved * turn`, worked out on VU0 on the console.
//! let both = ps2_rt::vu0::mat4_mul_mat4(&moved, &turn);
//! assert_eq!(both, moved * turn);
//! assert_eq!(ps2_rt::vu0::mat4_mul_vec4(&both, Vec4::W), Vec4::new(1.0, 2.0, 3.0, 1.0));
```

Line by line: two matrices are made the usual way, one that turns and one that moves.
`mat4_mul_mat4` takes both **by reference** (`&`), so that VU0 can load them from where
they lie. The two `assert_eq!` lines say what the chapter promises: the result equals
glam's `moved * turn`, exactly. In a game, Bevy's maths types are glam's, so
`bevy_math::Mat4` and `glam::Mat4` are the same type. The bigger real use is the
skinning loop quoted [above](#where-the-engine-uses-vu0).

How one function is two functions, one per kind of machine:

From `crates/ps2-rt/src/vu0.rs`, lines 72-79:

```rust
/// `a * b`.
#[inline]
pub fn mat4_mul_mat4(a: &Mat4, b: &Mat4) -> Mat4 {
    #[cfg(target_arch = "mips64")]
    return hardware::mat4_mul_mat4(a, b);
    #[cfg(not(target_arch = "mips64"))]
    return *a * *b;
}
```

`#[cfg(...)]` keeps a line only on the machines it names. On the console the line that
stays calls the VU0 code ([How it is written](#how-it-is-written)); everywhere else the
line that stays is the plain product. A PC build therefore holds no VU0 code at all,
and a unit test (`the_stand_ins_are_glams_own_maths`) holds every stand-in to glam.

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

### Try changing

VU0 itself cannot be tried without a console, but the program that guards it can:
`examples/selftest` compares every function with glam over 64 made-up inputs and prints
the largest difference in *units in the last place* (explained
[below](#a-float-has-a-fixed-number-of-digits); 1 means the two floats are neighbours).
On a PC both sides are glam, so every number is 0, and the changes below show what the
line and its check do when the two sides stop agreeing. Each row is a change to
`examples/selftest/src/lib.rs`; run `./x pc selftest --test`, and put it back with
`git checkout examples/selftest`.

| Change | What you see | What the checks report |
|---|---|---|
| Hand the two matrices over the other way round: `&vu0::mat4_mul_mat4(b, a).to_cols_array(),` | The line reads `mat4*mat4 2209269776`, the other six stay 0 | "VU0 agrees with the FPU" fails; 27 of 28 pass. `a × b` and `b × a` are different matrices, and a count that large means different numbers altogether, not a rounding |
| Make the comparison's side one part in a million larger: `&(*a * *b * 1.000001).to_cols_array(),` | `mat4*mat4 16` | The same check fails: its limit is 4. A millionth is already 16 units in the last place, which shows how fine the unit is |
| Write the mix of two bones another way on the comparison's side: `let fp = b.transform_point3(points[i]) + (a.transform_point3(points[i]) - b.transform_point3(points[i])) * mix;` | `skin 32` | The same check fails. On paper the two formulas are equal; in floats the order of the steps decides the last digits ([why](#a-difference-near-zero-looks-large)) |
| Tighten the limit: `worst.iter().all(\|w\| *w == 0)` | Nothing changes on a PC: every number is 0 there, because both sides are glam (by reading `mat4_mul_mat4` and its neighbours in `crates/ps2-rt/src/vu0.rs`: off the console each returns glam's own result) | All pass on a PC. What a console says cannot be tried here; the run recorded [below](#results-on-the-console) had 0 everywhere |
| Call `vu0::mat4_mul_points(&matrices[0], &points, &mut out);` twice in a row | By reading `mat4_mul_points` in `crates/ps2-rt/src/vu0.rs`: it appends, so `out` holds 128 points, the second 64 a copy of the first | "VU0 points into clip space" still passes: it walks `out` beside the 64 inputs and stops with them. Clear the list yourself between frames |

### Common mistakes

- **"VU0 agrees with the FPU" fails on a console after a compiler update, and only
  there**: the new compiler put a product the other way round in its FPU code, and on
  this console `a × b` and `b × a` can differ in the last digit
  ([why](#which-side-of-a-multiplication-is-which)). The pictures do not depend on it;
  the cure is to read the new FPU code and turn the product round in
  `crates/ps2-rt/src/vu0.rs`.
- **A game is no faster with its vectors on VU0**: the data was `Vec3` and the maths
  small (an addition, one dot product). The copy in and out costs as much as was saved.
  Keep such maths on the FPU, or keep the data in `Vec3A`.
- **The build stops at an `assert!` in `transform.rs`**: `Transform`'s layout moved,
  most likely because glam's `scalar-math` feature was switched on (then `Quat` is no
  longer aligned to 16 bytes) or the patched `bevy_transform` is not the one in use.
- **A pointer is passed where a value is meant**: `mat4_mul_vec4` takes the matrix by
  reference and the vector by value; the others take what the table shows. The compiler
  says so; nothing goes wrong at run time.
- **Different results on a PC and a console**: that is not VU0. See
  [Two comparisons that are easy to mix up](#two-comparisons-that-are-easy-to-mix-up).

### Used in

Every example in which `vu0` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`selftest`](testing.md#the-selftest-example) | `vu0` at `examples/selftest/src/lib.rs` line 197 | Compares every function with glam on the same inputs, and on a console times both |

No example calls these functions for a game's own maths yet. The examples in which the
engine's use shows are the ones with bones or deep trees of objects:
[`puppet`](animation/bones.md#the-puppet-example) and [`rally`](examples/rally.md) are
the two whose frames were timed with and without VU0.

### What it costs

- Console status: **run on a real PlayStation 2 and measured**; the figures are in the
  next part.
- Size: when the engine's three uses came in, console programs got a little smaller:
  `puppet` by 3,264 bytes, `quads` by 712, `rally` by 272 (changelog).
- Each call loads what it needs again: a matrix is four loads, about four cycles. A
  loop over many points with one matrix reloads the matrix for every point
  (`mat4_mul_points` is such a loop).
- On a PC and the web the cost is that of glam's own maths: the functions are marked
  `#[inline]` and are one expression each.

## Results on the console

These are measurements from a real console, taken when the work was done; they are kept
here as they were written down then. Nothing in this part was measured on a PC.

The FPU and VU0 both bend the IEEE 754 rules (the standard for float arithmetic that a
PC follows) the same way: they round towards zero, treat very small numbers (denormals)
as zero, and have no infinity or NaN (sources: ps2tek's "IEEE 754 differences"; PCSX2
sets both to round towards zero, `pcsx2/Pcsx2Config.cpp`).

Every function here does its multiplications and additions **in the same order as the
compiler's FPU code for glam's maths**, each one rounded before the next: `(a·x + b·y) +
c·z`, never `a·x + (b·y + c·z)`, and with the two sides of each multiplication the same
way round (a later part says why that matters on this console). VU0's multiply-add
instructions are not used.

`examples/selftest` compares every function with glam on the FPU over the same 64
made-up inputs and prints the largest difference in units in the last place; more than
4 fails. On a PC and the web both sides are glam, so it prints 0. On a console, after
the fix (`selftest` passed 28 of 28):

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

The first run's timings were not fair: the FPU side's result was never used, so the
compiler left most of its work out of the timed part (626 cycles for 64
parent·transform products is too little). Each timing now passes every input and every
whole result through `black_box`, a function the compiler must treat as unknown, with
the same loop on both sides:

From `examples/selftest/src/lib.rs`, lines 291-297:

```rust
        let fpu = time(&mut |i| {
            bb(*bb(&matrices[i]) * *bb(&matrices[63 - i]));
        });
        let vu = time(&mut |i| {
            bb(vu0::mat4_mul_mat4(bb(&matrices[i]), bb(&matrices[63 - i])));
        });
        println!("64 mat4*mat4: FPU {fpu} cycles, VU0 {vu} cycles");
```

(`bb` is `black_box`.) The program also prints how long the rotation matrix alone takes,
which is made on the FPU on both sides. This timing part runs only where `ON_VU0` is
true, so a PC run prints no cycles. Skinning's 16 units are explained in
[What the console found, and the fix](#what-the-console-found-and-the-fix); with fair
timings every function is faster on VU0, parent·transform included.

## Two comparisons that are easy to mix up

There are two different questions about floats in this engine. They have different
answers.

**1. Inside the console: the FPU against VU0.** Both are parts of the same chip and
both follow the console's float rules. The question is only whether moving a piece of
maths from the FPU to VU0 changes anything *on the console*. `examples/selftest` measures
exactly that, and this is where the 16 units of skinning showed up. A PC and the web are
not part of it: they have no VU0, and every `ps2_rt::vu0` function there is the plain
glam expression the engine used before, so nothing about a PC or the web changed with
this work.

**2. Between platforms: a PC and the web against the console.** A PC rounds to the
nearest float; the console cuts towards zero and has no denormals, infinity or NaN. So
the same sum can end in another last digit on the two machines, and nothing in this
engine hides that: **the PC does not imitate the console's floats**. Its maths is
ordinary IEEE `f32`, including the PC's stand-in for the VU1 drawing programs
(`crates/ps2-gs/src/vu1.rs`, `run`). Yet the reference examples (`triangle`, `quads`,
`sprites`, `pictures`, `cubes`) draw the very same picture on all three, checksum for
checksum. Why:

- **Floats stop before the picture.** What reaches the graphics chip is integers:
  positions in sixteenths of a pixel ("12.4 fixed point",
  `crates/ps2-gs/src/display.rs`, `xyz`), colours as bytes. A last-digit difference
  survives only if the number sits right on a boundary. Example: a corner at x =
  `100.2000` pixels on the console and `100.1999` on a PC is 1603.2 and 1603.198
  sixteenths: `1603` on both. Only a value within a last digit of a sixteenth's edge
  can land on the other side.
- **The 3D programs round in the middle on purpose.** VU1's programs add 1/32 of a pixel
  before they cut to sixteenths (`CENTRE` in `crates/ps2-gs/src/vu1.rs`), so a position
  is never near the cut unless its float is almost exactly halfway.
- **The drawing itself is integers, measured on a console.** The software model of the
  graphics chip on a PC and the web (`crates/ps2-softgs/src/lib.rs`) fills pixels with
  the chip's own integer arithmetic, measured from pictures read back from a console:
  shading from the 52 pictures of `examples/shades`, texels from the 32 of
  `examples/texels`, both bit for bit ([The measuring examples](measuring.md)).
- **The same time and the same random numbers.** A test checks at a fixed frame with the
  clock moved by one TV frame (`Clock::Frame`); `bevy_ps2::Rng` makes its numbers with
  integers only (`crates/bevy_ps2/src/random.rs`). The `fix/determinism` work was about
  this clock, not about floats: `scene` printed a different checksum in each run because
  Bevy's `Time` read the machine's clock.

What is **not** promised: a 3D scene can still differ by a pixel along an edge between a
PC and a console when a corner's float lands on the boundary on one and not on the
other ([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).
`cubes` happens to be identical everywhere; `models` and `dusk` print a checksum that is
compared from one console run to the next, while their checks on a PC and the web look
at pixels with a tolerance. Game logic that compares floats for exact equality can also
take another branch on a PC.

## Why the same sum can come out different

This part is for anyone who has never had to think about how a computer stores a
number with a fractional part. It ends with what the console found in this engine.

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

A PC rounds to the *nearest* number it can show; the console's FPU and VU0 *cut towards
zero*: `2 ÷ 3` with four digits is `0.6667` on a PC and `0.6666` on the console. The
console also treats numbers too small to hold in full (denormals) as 0 and has no
infinity and no "not a number" (sources: ps2tek's EE floating-point page; PCSX2). So a
console and a PC disagree in the last digit all the time, which is fine. What matters
here is the FPU against VU0 *on the same console*: both cut the same way, so the same
operations in the same order give the same bits. The console showed that: 0 for every
matrix function.

### Which side of a multiplication is which

On a PC, `a × b` and `b × a` are always the same. On the console they are not quite.
Its multiplier (both the FPU's and VU0's) does not form the whole product before it
cuts: it drops some low bits of the partial sums on the way, and which bits depends on
the second number (the `ft` operand of `mul.s` or `vmul`). Most of the time it does not
show; sometimes the result is one step lower. An example from PCSX2's model of the
multiplier (the research behind its "soft float" work, PCSX2 pull request 12001):

```text
fs = 1.0, ft = 1.2049308   →   1.2049307   (one step low)
fs = 1.2049308, ft = 1.0   →   1.2049308
fs = 0.015625, ft = 5.123  →   0.08004687  (one step low)
fs = 5.123, ft = 0.015625  →   0.08004688
```

For two numbers with all their digits in use, the two orders differ about once in 1 300
products. When one of them is a short number such as `5/64` (few digits in use), much
more often: about once in three, in the model. (A real skinned mesh's shares are
`n/255`, which use all their digits: about once in 1 100.) The Rust compiler treats
`a * b` and `b * a` as the same thing and picks either order when it builds the FPU
code, so the only way to match the FPU is to read which way round the compiler put each
product, and do the same on VU0.

### A difference near zero looks large

Ulps are counted in the size of the *answer*. When two big numbers nearly cancel, the
answer is small and its steps are small: one step of the parts becomes many steps of
the answer. Skinning mixes two bones: `5.1 × 0.5 + (−4.9) × 0.5`. Each part is about
2.5, where one step is 2⁻²² (about `0.00000024`); the answer, `0.1`, has steps of
2⁻²⁷ (about `0.0000000075`). One step's difference in one part is 32 steps of the
answer. The picture does not change (it is a millionth of a pixel), but the count is
large.

It can be seen on a PC without any console. The selftest's comparison side mixes two
bones as `a × mix + b × (1 − mix)`. Written as `b + (a − b) × mix`, which is the same on
paper, the line reads `skin 32` where it read `skin 0`, and the check fails (the third
row under [Try changing](#try-changing)). Nothing in that run is VU0: two orderings of
one sum, on one PC.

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
skin 0 and parent·transform 0, selftest 28 of 28. The code says the same today:

From `crates/ps2-rt/src/vu0.rs`, lines 434-438:

```rust
        // Which side of each product is which matters on the PS2: its multiplier's last
        // bit depends on which operand is the second (`ft`, the one it recodes), for the
        // FPU's `mul.s` and VU0's `vmul` alike. The order here is the one the compiler
        // gives glam's maths on the FPU: point times matrix, matrix times direction, share
        // times position (see docs/vu0.md, "Why the same sum can come out different").
```

One thing stays true: "the same as the FPU" means the same as *this* build's FPU code.
Another compiler version may put a product the other way round; the selftest is what
catches that. The pictures do not depend on it.

## What is not on VU0

Four things were left on the FPU on purpose, and one way of using VU0 is not built.

| Not done | Why |
|---|---|
| Rotating a vector by a `Quat` (`q * v`) | glam's formula needs two dot products, and a dot product on VU0 is a multiply and then adding lanes one by one: as many steps as on the FPU. |
| Dot products, lengths, normalising | The same: one result from four lanes. The FPU's square root is one instruction already (`ps2_rt::float::sqrt`). |
| A quaternion into a rotation matrix | Its nine terms do not line up in lanes; done on the FPU, then handed to VU0. On the console this is most of what is left of a parent·transform product: 19 217 of its 23 800 cycles in the table above. |
| A whole loop on VU0 | Each call reloads its matrix (four loads, about four cycles). Keeping a matrix in VU0's registers across calls would save that, but anything run in between could change them. |
| Micro mode: a program of VU0's own, beside the CPU | Not built; nothing in `crates/` starts a VU0 program. The [optimisation catalog](optimise/vu0.md#small-programs-in-micro-mode) says when it would be worth it. |

The road map lists "more users of VU0" among the things to do only when a measurement
calls for them ([Roadmap](ROADMAP.md)).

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

The test is `encodings_match_the_gnu_assembler`; `cargo test -p ps2-rt` runs it on a
PC, so a wrong word is caught without a console. This is the smallest of the VU0
functions whole, the cross product:

From `crates/ps2-rt/src/vu0.rs`, lines 403-414:

```rust
    pub fn vec3a_cross(a: &Vec3A, b: &Vec3A) -> Vec3A {
        let mut out = MaybeUninit::<Vec3A>::uninit();
        // ACC = (a.y·b.z, a.z·b.x, a.x·b.y); then minus (b.y·a.z, b.z·a.x, b.x·a.y).
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(a), in("$5") core::ptr::from_ref(b), in("$6") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 0, B),
                vopmula(1, 2), vopmsub(3, 2, 1),
                sqc2(3, 0, C),
            );
            out.assume_init()
        }
    }
```

Two loads, two instructions of maths, one store. `vu0!` is a small macro that turns each
name into its `.word`. The addresses of `a`, `b` and the result go in fixed registers
(`$4` to `$6`) because the instruction words name them by number. Each function is one
such block: it loads what it needs, computes, and stores the result, so the compiler
never has to know VU0 exists.

Sources: the encodings of GNU binutils' R5900 assembler (`opcodes/mips-opc.c`, run as
`mips64r5900el-ps2-elf-as` from the ps2dev toolchain); what each instruction does to
which lane, PCSX2's VU interpreter (`pcsx2/VUops.cpp`); the use of these instructions
from ordinary programs without any set-up, PS2SDK's `ee/math3d`. No Sony documentation.

## Related chapters

- [The optimisation catalog: vector unit 0](optimise/vu0.md): macro and micro mode, and
  what other games did with them.
- [Testing](testing.md): `selftest`, the program that compares VU0 with the FPU.
- [Bones and skins](animation/bones.md#bones-and-skins): the biggest user of VU0.
- [Frame counters](debugging/counters-and-example.md#frame-counters): `late_micros` and `work_micros`, where
  a gain from VU0 shows.
- [Three platforms](PLATFORMS.md): what is and is not the same between a PC, the web
  and the console.
- [The measuring examples](measuring.md): the programs that measured the graphics
  chip's arithmetic.
