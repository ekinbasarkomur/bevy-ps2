# Vector unit 0: the CPU's helper

Part of [Optimising for the console](README.md). Vector unit 0 (VU0) is the smaller twin
of [VU1](vu1.md), tied to the main CPU instead of the graphics chip. How the engine uses
it, what it gains on a console and how to use it in a game is all in
[Vector maths on VU0](../vu0.md); this page only places its three techniques in the
catalog and says what is left.

**Status:** macro mode is in the engine and measured on a console; micro mode is not
built.

**Where the numbers come from.** Every time below is a console measurement from
[Vector maths on VU0](../vu0.md#results-on-the-console), unless it says otherwise.
"Used in" names only games and documents whose source was read (on 2026-12-19); see
[Sources](README.md#sources).

## VU0 and its two modes

VU0 can be driven in two ways: one instruction at a time from the CPU's own code
(*macro mode*), or as a separate small program that runs beside the CPU (*micro mode*).

- **Runs on:** VU0.
- **For:** maths on four floats at once, on the CPU's side of the console.
- **Our status:** **built, run on a console** (macro mode): "macro mode, and it is how
  this engine uses VU0" ([Vector maths on VU0](../vu0.md#what-vu0-is)).
- **Used in:** Sony's 2003 talk: "2% VU0 usage – Most games are still not using VU0 – Best performing games use up to 8% VU0" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slides 14, 32); the slides do not say whether macro mode was counted.

**How it works.** VU0 has 4 KB for a program (512 instructions) and 4 KB for data (256
quadwords).

| | Macro mode | Micro mode |
|---|---|---|
| What the CPU does | Puts single vector instructions in its own code: "multiply these four numbers by those four" | Copies a small program and its data into VU0, starts it, goes on with its own work, reads the result later |
| Memory limit | None: data stays in main memory and goes through registers | 512 instructions, 256 quadwords |
| Side by side with the CPU | No: the CPU waits for each instruction | Yes |

**How the repository differs.** The catalog says the engine does not use VU0 at all.
That was true when it was written; it uses macro mode now.

## Vector maths in macro mode

Matrix and vector maths through VU0's instructions, written as small Rust functions
around raw instruction words, on data laid out on 16-byte boundaries.

- **Runs on:** VU0 in macro mode, inside the CPU's code.
- **For:** matrix products, transforming points, mixing bones: maths done thousands of
  times a frame.
- **Our status:** **built, run on a console.** `crates/ps2-rt/src/vu0.rs`; used for
  passing transforms down, skinning and meshes cut at the edge of the view
  ([where](../vu0.md#where-the-engine-uses-vu0)). Each function 3 to 18 times faster than
  the FPU and bit for bit the same result; a frame's work 12.8 % less in `puppet` and
  4.3 % less in `rally` *(console)*. Bevy's `Transform` is laid out for it
  (`patches/bevy_transform`). Counters: `late_micros`, `work_micros`; the `selftest`
  example prints cycles.
- **Used in:** Jak and Daxter (its maths library, `engine/math/vector.gc` in the [OpenGOAL source](https://github.com/open-goal/jak-project), is written in macro-mode instructions); the [Tyra](https://github.com/h4570/tyra) homebrew engine ("Optimized math functions via VU0 coprocessor"). Bullet lays out its vector type on 16-byte boundaries for the same reason (`ATTRIBUTE_ALIGNED16` in `btVector3.h`).

**How it works.** On the FPU a matrix times a vector is 16 multiplications and 12
additions; in macro mode it is four or five instructions, each on four numbers. The Rust
compiler does not produce these instructions, so they are written as raw instruction
words in inline assembly and wrapped in small functions. Data must sit at an address
that is a multiple of 16, which is why `Vec3A`, `Vec4` and `Mat4` matter
([why](../vu0.md#why-vec3-and-vec3a-matter)).

**How the repository differs.** The catalog's main use for macro mode is the physics
solver's inner loop: four dot products per contact. The engine uses it for transforms,
skinning and clip-space transforms instead, and deliberately leaves dot products,
lengths, normalising and rotation by a quaternion on the FPU, because one result from
four lanes takes as many steps on VU0 as on the FPU
([What is not on VU0](../vu0.md#what-is-not-on-vu0)). It also keeps the FPU's order of
operations, with no fused multiply-add, so that results are bit for bit the same on
every platform. Whether the solver's dot products would gain on VU0 is a question for a
measurement once there is a solver. One data point from elsewhere: the homebrew engine
tyraX moved its solver's passes to VU0 and measured them slower on a console in both
modes, macro 3.44 → 4.17 ms and micro 3.40 → 3.91 ms (by its
[pull request 315](https://github.com/doctorspider42/tyraX/pull/315), read 2026-12-19;
not measured here).

## Small programs in micro mode

A small, regular job (an array in, an array out, few branches) runs as a VU0 program
while the CPU does something else.

- **Runs on:** VU0 in micro mode.
- **For:** the CPU busy while VU0 sits idle.
- **Our status:** **not built.** Searched `crates/ps2-rt/src/vu0.rs` and `docs/vu0.md`
  for "micro" and `VCALLMS`: none. "A whole loop on VU0" is listed as not done
  ([What is not on VU0](../vu0.md#what-is-not-on-vu0)). There is no counter of VU0's
  own time.
- **When to reach for it:** the CPU is the limit (`update_micros` or `late_micros` high)
  in a job that fits the shape below.
- **Used in:** Sony's 2003 talk lists "skinning, testing visibility, physics, particles" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 29); Ratchet & Clank splits its skinning "across a routine on the EE core and a VU0 microprogram" ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/moby_renderer.md)).

**How it works.**

1. Copy the input into VU0's 4 KB of data memory.
2. Start the program.
3. The CPU goes on with other work.
4. Read the result back.

**Good candidates:** skinning, visibility tests (many balls against the view), physics
on particles and sticks (a ragdoll or cloth of points and distance rules), particle
updates.

**Limits.** 256 quadwords: cloth of about 100 points fits, a level's collision does not
*(estimate)*. Whether macro and micro mode can be used at the same time is not verified.
A job does not gain just by moving: tyraX's solver got slower in micro mode too (see
[above](#vector-maths-in-macro-mode)).
