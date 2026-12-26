# Vector maths on VU0

Category: [Features](README.md) › Platform and tools

## What it is

The PlayStation 2 has a small helper beside its main processor that does maths on four
numbers at once: vector unit 0, or VU0. The engine uses it for the heavy matrix work of
a frame, and a game can use the same functions for its own maths. On a PC and the web
the same functions do the ordinary maths, with the same result.

## Turn it on

Nothing to do for the engine's own use: passing transforms down, skinned meshes and
meshes cut at the edge of the view go through VU0 on the console. For your own maths,
call the functions of `ps2_rt::vu0`; `ps2-rt` is already a dependency of a game made
with `./x new`.

## Smallest example

```rust
use bevy_math::{Mat4, Vec4};
use ps2_rt::vu0;

fn lamp_position(pole: &Mat4, turn: &Mat4) -> Vec4 {
    let along = vu0::mat4_mul_mat4(pole, turn);   // pole * turn, on VU0
    vu0::mat4_mul_vec4(&along, Vec4::new(2.0, 0.0, 0.0, 1.0))
}
```

## Settings and defaults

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

## Blender properties

None: this is set in code.

## Example program

- [`selftest`](../examples/selftest.md): compares every function with the ordinary maths
  over the same inputs, and times both on a console.
- [`puppet`](../examples/puppet.md), [`rally`](../examples/rally.md): the two programs
  whose frames were timed with and without VU0.

## Used in

Every example in which `vu0` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`selftest`](../examples/selftest.md) | `vu0` at `examples/selftest/src/lib.rs` line 197 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2 and measured**. Every function gives
  exactly the FPU's result, each is 3 to 18 times faster, and a frame's work is 12.8 %
  less in `puppet` and 4.3 % less in `rally`.
- Prefer aligned types in data you go through every frame: `Vec3A`, `Vec4`, `Mat4`,
  `Affine3A`. A `Vec3` costs a copy before VU0 can use it.
- Keep VU0 maths on one thread, where a game's systems run.
- Small things stay on the FPU: adding two vectors, a single dot product, a length.
- Not on VU0: rotating a vector by a `Quat`, dot products, normalising, a quaternion
  into a rotation matrix.

## Guide and reference

- Guide: [Vector maths on VU0](../vu0.md#using-it-in-your-own-game),
  [results on the console](../vu0.md#results-on-the-console),
  [the optimisation catalog](../optimise/vu0.md)
- Reference: `ps2_rt::vu0` is part of `ps2-rt`, not of the plugin: see the
  [API documentation](../getting-started.md#the-api-documentation)
- Related features: [Bones and skins](bones.md), [Frame counters](frame-counters.md),
  [Bevy's App and ECS on the console](bevy-app.md)
