# `selftest`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

Checks that the basics behave on the real console: 64-bit and 128-bit integers, hardware
floats, the heap, formatting and atomics.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc selftest --run` |
| In a browser | `./x web selftest --run` |
| On a console | `./x ps2 selftest --release --run` |
| Its checks | `./x pc selftest --test`, `./x web selftest --test`, `./x ps2 selftest --release --test` |

## Controls

None: it prints its lines and ends.

## What it checks

28 checks in a run on a PC (`./x pc selftest --test`); the program prints each with `ok`
or `FAIL`:

- u64 add (fib 50)
- u64 mul
- u64 div/rem
- i64 negative div
- u128 mul
- u32 div by variable
- f32 add
- f32 sub
- f32 mul
- f32 div
- f32 sqrt
- f32 compare
- f32 -> i32
- i32 -> f32
- f32 min/max
- f32 loop sum
- f64 (software) mul
- Box
- Vec 1000 sum
- String
- format! int/float
- 64-byte aligned alloc
- AtomicU32
- AtomicU64
- compare_exchange
- Transform layout
- VU0 agrees with the FPU
- VU0 points into clip space

## Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 28 |
| [Vector maths on VU0](../features/vu0-maths.md) | `vu0` at `src/lib.rs` line 197 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `portable-atomic`, `glam`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/selftest/src/lib.rs`.

## See also

- Guide: [Writing checks](../testing.md#writing-checks)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
