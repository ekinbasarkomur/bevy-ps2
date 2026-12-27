# The main CPU and its memory

Part of [the optimisation catalog](README.md). This page is about the work of the PS2's
main processor, the **Emotion Engine** core (EE): how to find out where a frame's time
goes, and how to make the CPU's own code and data cheaper. Collision, physics and
animation also run on this CPU; they have pages of their own:
[collision](collision.md), [physics](physics.md), [animation](animation.md).

**Status:** of the 19 techniques here, 5 are built and run on a console, 4 are built
but not run on a console yet, 7 are partly built and 3 are not built. The tools to
measure are there (frame counters, timing one function, the frame log); what is
missing most is a counter for the worst frame while a game plays, and the scratchpad.

**Where the numbers come from.** Each number on this page says what it is:

- *measured on a console*: printed by a program on a real PS2 (an SCPH-70004), quoted
  from the [changelog](../../CHANGELOG.md) or a page of this book;
- *measured on a PC*: true for that PC only; it says nothing about the console's speed;
- *counted in the R5900 interpreter*: the research behind this catalog ran code built
  for the console on a Mac, in an interpreter that counts instructions and cache misses
  (see [Counting without a console](#counting-without-a-console-the-r5900-interpreter)).
  A count turned into time is an *estimate*, and on a console it has come out up to
  2.3 times too low;
- *estimate*: worked out, not run.

"Used in" names only games and libraries for which a source was read; the sources are
listed [at the end of the page](#sources).

## The CPU in one picture

What makes this processor different from a PC's is how little it keeps close by:

```
   Emotion Engine core, 294.912 MHz
  ┌───────────────────────────────────────────────┐
  │  registers                                    │
  │     │                                         │
  │  16 KB instruction cache   8 KB data cache    │   one level, nothing behind it
  │     │                          │              │
  │  16 KB scratchpad (not a cache: yours to fill)│
  └─────┼──────────────────────────┼──────────────┘
        └────────── 32 MB main memory ────────────     tens of cycles away
```

A PC has three levels of cache and the last is megabytes. Here there is one level: 16 KB
for code and 8 KB for data ([The PlayStation 2, explained](../ps2-explained.md#caches-and-the-scratchpad)).
Anything not in it comes from main memory, and the CPU waits. So on this console, how
*scattered* code and data are decides as much as how much work there is. Most of the
techniques on this page are ways of keeping the hot part small and in one place.

---

## Measuring

Every technique in this catalog starts here: find the number first, change one thing,
measure again.

### The way to try an optimisation

A fixed routine for trying any change, so that a gain is real and not noise.

| | |
|---|---|
| Runs on | tools and habit, outside the program |
| Our status | **partly built** |
| Evidence | [Performance: a way of working](../performance.md#a-way-of-working) (measure, change one thing, measure again, write the number down); the [changelog](../../CHANGELOG.md) is where the numbers are written |
| Reach for it | for every symptom in this catalog |

How it goes:

1. Write down the symptom and its number: "the island scene takes 23 ms a frame, 9 ms of
   it waiting for the vector unit".
2. Run the same scene twice, with [recorded input](#replaying-recorded-input), and see
   how much the number moves between two runs. A gain smaller than that is not a gain.
3. Make **one** change.
4. Measure again with the same recording. Write the mean and the worst frame
   separately.
5. If it did not gain, take it out. An optimisation that gains nothing is only
   complication.
6. Write it down: the symptom, what was tried, before and after, kept or not.

Try the cheap kinds first: remove plain waste; then put the data in the shape the
hardware likes (in a row, predictable); then do not do the work at all (do not draw what
is not seen); last of all, cheat (draw far things worse, hide them in fog).

**What the repository does differently.** The book's routine has steps 1, 3, 4 and 6;
running twice to see the noise, and writing mean and worst separately, are not written
into it, and the repository's journal is the [changelog](../../CHANGELOG.md) rather than
a separate one. The [frame log](../performance.md#measuring-a-whole-run) prints mean and
worst for every counter, which covers step 4 when it is used.

### Frame counters

The engine times every part of every frame and puts the numbers in a resource,
[`FrameStats`](../reference.md#framestats).

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, run on a console** |
| Evidence | [`render.rs`](../../crates/bevy_ps2/src/render.rs) (`FrameStats`, `Profile`); [Performance: measure first](../performance.md#measure-first); changelog 0.10.0 ("`FrameStats::profile` says where a frame's time went") |
| Reach for it | "the frame is over budget": `work_micros` must stay under 20,000 µs (PAL) or 16,667 µs (NTSC) |

**How it works.** At the start and end of each stage of the frame, the engine reads the
console's clock and writes the differences. `work_micros` is the whole frame's work;
`profile` splits it:

```text
start ─ early ─ update ─ late ─ collect ─ cpu ─ vu1 queue ─ vu1 wait ─ 2D
        clock,  your     anim-  meshes    meshes   packets    waiting for
        pad     systems  ation, to draw   cut on   for VU1    VU1 and the
                         bones            the CPU             graphics chip
```

Print the fields once a second, find the largest, and go to the line of the
[symptom table](README.md) that matches it. The full list of fields and what each one
points at is in [Performance](../performance.md#measure-first).

**Pros:** nearly free; always on. **Cons:** it shows only what has a counter. Bending
bones (skinning) has none of its own: it is inside `late_micros`. Rays, collision and
the physics trial's step have none either.

**Used in:** Sony gave PS2 developers a hardware analyser, the Performance Analyser
(DTL-T15000), which "captures several frames of data" with "over 100 signals"; Sony's
2003 talk is built on scans of games made with it ([Sony 2003](#sources)).

### On-screen meters, debug drawing, pausing the frame

Numbers in a log cannot be read while playing, and rays, grab points or a controller's
ball cannot be tuned without seeing them. Four tools draw them on the TV.

| | |
|---|---|
| Runs on | main CPU, and the graphics chip to draw |
| Our status | **built, not run on a console** |
| Evidence | [Debugging a running game](../debugging.md); `DebugOverlay`, `DebugDraw`, `DebugTime`, `FlyCamera` in [`crates/bevy_ps2/src/debug/`](../../crates/bevy_ps2/src/debug/); changelog 0.11.0 ("Not run on a console yet") |
| Reach for it | tuning anything spatial; catching a bug that lasts one frame |

- **The overlay** draws the frame counters as bars, with a line for the frame's budget
  (SELECT + L1 + R1). It draws about 30 rectangles and 250 characters itself, so it
  changes a little what it measures. See [the overlay](../debugging.md#3-the-overlay).
- **Debug drawing** puts lines, rays, boxes, balls, grids and labels into the world, and
  can show colliders and the level's collision triangles.
- **Pausing** stops the game's clock, steps one frame at a time, or slows it down
  ([Pause, single frames, slow motion](../debugging.md#5-pause-single-frames-slow-motion)).
- **The fly camera** flies freely through the level
  ([The fly camera](../debugging.md#4-the-fly-camera)).

All of it is left out of a release build by a cargo feature
([Keep it out of a release](../debugging.md#6-keep-it-out-of-a-release)).

What is missing: contact normals cannot be drawn, because the engine does not expose
contacts (see [the internal edge fix](collision.md#internal-edge-fix)).

**Used in:** Jak and Daxter draws profile bars in its debug build (";; draw the profile
bars", in its decompiled `main.gc`, [OpenGOAL](#sources)).

### Timing one function

Wrap a suspect piece of code in a clock reading and print how long it took.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, run on a console** |
| Evidence | `ps2_rt::time::measure` in [`time.rs`](../../crates/ps2-rt/src/time.rs); used for the physics trial's console run ([The physics trial](../physics-trial.md#what-it-shows)) |
| Reach for it | `update_micros` is high, but which system? |

```rust
let micros = ps2_rt::time::measure(|| my_expensive_system_body());
```

Go from the top down: first the systems, then the steps inside the most expensive one.
The other direction, bottom up, is to make one small function that is called
everywhere (a matrix product) faster, and so make everything faster at once.

**Cons:** added and removed by hand.

### Counting without a console: the R5900 interpreter

Run code built for the console on a Mac, in an interpreter that counts every
instruction and every cache miss, to compare two solutions before going to the console.

| | |
|---|---|
| Runs on | tools, outside the program (a Mac) |
| Our status | **not built** in this repository; it exists in the research behind this catalog |
| Evidence | searched `crates/`, `examples/`, `tools/` for the interpreter: only comments naming PCSX2's VU interpreter |
| Reach for it | "which of two ways is faster on the console?", before a console is free |

**How it works.** The program is built for the console and run in the interpreter. It
counts each instruction, imitates the 16 KB and 8 KB caches and counts their misses,
and prints the counts per function. To turn counts into time the research used a model
fitted to three console runs:

```text
cycles = 0.85 × instructions + 47 × cache misses
```

So one miss costs as much as about 55 instructions.

**Its limit, found on a console.** The model held for one physics engine and was up to
2.3 times too optimistic for the project's own prototype
([The physics trial](../physics-trial.md#on-the-console-measured): 9.7 ms on the console
where the estimate said 4.2). So a time from the interpreter reads as "at least this
much", and the ratio between two solutions is not certain either. Where it is good:
"is this query 10,000 instructions or 2,000?", and "where do the misses come from?".

### Unit cost table

A table of what things cost on the console, so that a scene can be priced before it is
built.

| | |
|---|---|
| Runs on | a page of the book |
| Our status | **partly built** |
| Evidence | [Performance: what things cost](../performance.md#what-things-cost) (measured on a console); `examples/stress` (changelog 0.10.0) |
| Reach for it | designing a scene: multiply its parts by their prices |

The idea is to know the "speed of light": how fast something could go if everything
were perfect. Knowing that, you do not expect more of it and can share the frame out in
advance. The prices the book has, measured on a console: an empty Bevy frame 297 µs;
about 170 ns an entity in a simple system; 4 µs to spawn an entity; 900 lit triangles
2.5 ms; a walk-around scene with an animated character 3.3 ms; the racing game 6.6 ms.
The physics trial's step times are measured on a console too, in
[its own page](../physics-trial.md#on-the-console-measured).

**Missing prices:** one ray, one ball sweep, one skinned vertex, one particle, one
see-through layer that covers the screen. Each is measured the first time it is needed
and added to the table. `examples/stress` shows the counters for grids of 16 to 256
meshes, a ready tool to price your own scene (it has not been run on a console yet).

**Where the idea comes from:** SimonDev's optimisation video speaks of the "speed of
light" ("if everything was perfect, how fast could this really go?") and of knowing
"roughly how fast you can draw particles"; a known best rate per thing, not a table as
such ([SimonDev, optimisation](#sources)).

### Watching the worst frame

Keep the largest value of each counter next to its mean, because a dropped frame is
one long frame, not a high average.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **partly built** |
| Evidence | the frame log prints mean and **max** of every counter over a run ([`frame_log.rs`](../../crates/bevy_ps2/src/frame_log.rs), [Measuring a whole run](../performance.md#measuring-a-whole-run)), used on a console (changelog 0.11.0, build settings); the physics trial keeps the worst step of the last 50 frames ([The physics trial](../physics-trial.md#what-it-shows)) |
| Reach for it | "the average is fine but now and then a frame is dropped" |

**How it works.** For each counter, keep the largest value of the last few seconds
beside the mean, and print both. Design so that the worst case is not far from the
average case.

**An example, measured on a console** ([The physics trial](../physics-trial.md#on-the-console-measured)):
the project's prototype with 10 bodies, a step of 0.87 ms on average and 2.88 ms at
worst; `bullet-physics` with 25 bodies, 4.81 ms on average and 17.75 ms at worst, which
is nearly a whole frame by itself. The research names allocating during the step as one
reason for the difference (see [no allocation during a step](#no-allocation-during-a-step)).

**What the repository does differently.** The frame log keeps the maximum over a range
of frames chosen when the game is built (`PS2_FRAME_LOG=FROM..TO`), not a running
window while the game plays; `FrameStats` holds the last frame only. Which one a game
needs depends on whether it is compared in a fixed run or watched while played.

### Replaying recorded input

Record the controller frame by frame, then play the same recording back, so that a
"before" and an "after" see the same game.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | [`record.rs`](../../crates/bevy_ps2/src/record.rs) (`Recording`, `Controllers::record`, `Controllers::play`); `examples/players`; [Testing: scripted and recorded input](../testing.md#scripted-and-recorded-input); changelog 0.11.0 |
| Reach for it | a before-and-after that is not fair because the player played differently |

**Its limit.** The console's floats round differently from a PC's
([below](#float-differences-and-tolerant-tests)). In a long recording, physics can drift
and the two runs go different ways. Keep recordings short, and record and replay on the
same platform.

---

## Code and data on the main CPU

### What a cache miss is

The reason two pieces of code that do the same work can differ many times in speed.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **partly built**: explained in the book; nothing counts misses in the engine |
| Evidence | [Caches and the scratchpad](../ps2-explained.md#caches-and-the-scratchpad) |
| Reach for it | code that is slower than its instruction count says |

**How it works.** The CPU does not go to memory directly. It looks first in its cache,
a small fast copy. If what it wants is there, it has it in a few cycles. If not, it goes
to main memory and waits: that is a **miss**. Memory comes into the cache in lines of
64 bytes.

If the code run every frame is larger than 16 KB, it pushes itself out of the
instruction cache and is loaded again every frame. The same happens to data at 8 KB.

**Counted in the R5900 interpreter (an estimate):** in the Rapier physics engine's step,
built for the console, about 60 % of the estimated time was waiting for misses, not
work. So on this console fast code is, before being short, *small and tidy*. The next
three techniques are three sides of that.

### Keeping the hot path small

Keep the code a loop runs every frame within the 16 KB instruction cache.

| | |
|---|---|
| Runs on | main CPU; decided at build time |
| Our status | **partly built** |
| Evidence | 27 frame functions marked `#[optimize(speed)]` ([Build settings](../build-settings.md)); hot loops kept inline on purpose and rare paths `#[inline(never)]` (for example in [`render3d.rs`](../../crates/bevy_ps2/src/render3d.rs)); a game has code only for the features it uses ([`jobs.rs`](../../crates/bevy_ps2/src/jobs.rs)) |
| Reach for it | a solver, collision test or skinning loop that is slow for its size; there is no counter for instruction-cache misses in the engine |

The *hot path* is the loop that runs many times every frame: the physics solver, the
collision test, skinning. Everything it calls together should stay under 16 KB, about
4,000 instructions.

- Few, short functions inside the loop. Write a narrow function for the one case needed
  now rather than a general one that handles every case.
- Group work by kind: all ball-against-ball tests, then all ball-against-box tests. Then
  one function at a time sits in the cache. Mixed in any order, the functions push each
  other out.
- Move rare cases (errors, edge cases) into functions of their own, and keep them from
  being inlined, so they take no room in the hot loop.
- Watch generic code: one function used with five types is compiled five times
  ([Program size](../inside/program-size.md#a-few-words-first)).

**Pros:** the largest single effect on this console, by the research's reckoning.
**Cons:** layered, general-purpose code becomes harder to write, which is why most
ready-made libraries are slow here.

What is missing: no check of a hot loop's code size against 16 KB. The research's main
reason for this technique, a physics engine of the project's own, is not in the engine
yet ([physics](physics.md)).

**Used in:** Sony's 2003 talk, from its scans of games: "Cache misses are the biggest
issue – 16KB for instructions, 8KB for data", and "Use 'small code' and save up to 10%
in a mouse click" ([Sony 2003](#sources)).

### Keeping data in contiguous arrays

Lay out the data a loop reads in one array, read from start to end, rather than spread
over memory.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **partly built** |
| Evidence | `Overlaps` keeps every collider in one array reused each frame ([`collide.rs`](../../crates/bevy_ps2/src/collide.rs)); `Vec3A` in hot data ([Vector maths on VU0](../vu0.md#why-vec3-and-vec3a-matter)) |
| Reach for it | data-cache misses (no counter in the engine) |

**How it works.** Memory comes into the cache 64 bytes at a time. Walk an array in
order and one line brings several elements; the next is usually there already. Jump
from pointer to pointer (a linked list, a tree, objects allocated one by one) and every
step is a new miss. Bevy already keeps components of one kind in arrays; that is why
iterating them is cheap.

- Split the fields a hot loop reads from those it does not. If the solver reads only
  velocity, inverse mass and contact point, keep those in a small array; leave the name
  and the rare fields elsewhere.
- Make a record smaller. A contact record of 120 bytes fits 68 times in the 8 KB data
  cache; at 32 bytes, 256 times.
- Take branches out of the data: keep the active ones in a list of their own, rather
  than asking "is it active?" of every element.

**Counted in the R5900 interpreter (an estimate):** for a box query on level collision,
a tree with 16-byte nodes instead of 32-byte ones had 14 data misses instead of 19, and
6.4 µs instead of 9.7 µs ([collision](collision.md#quantised-bounding-volume-tree)).

**Cons:** the data is sometimes kept in two places that must agree.

**What the repository does differently.** The level's collision grid keeps one list per
cell (`Vec<Vec<u16>>`, [`scene.rs`](../../crates/bevy_ps2/src/scene.rs)), where the
research keeps two flat arrays (see [the grid](collision.md#grid-for-level-collision));
and the physics trial's contact record is 120 bytes in one array. Whether the flat form
is faster for the repository's levels is for a measurement to say.

**Used in:** Jak and Daxter's collision cache is a set of fixed arrays laid out inline,
100 shapes and 461 triangles, filled through the scratchpad (`collide-cache-h.gc`,
[OpenGOAL](#sources)). That is one structure of the game, not a rule shown for all of
it.

### The scratchpad

A 16 KB memory inside the CPU, separate from the caches, that the program fills itself.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built** |
| Evidence | searched the code for `scratchpad` and its address `0x70000000`: nothing; [Caches and the scratchpad](../ps2-explained.md#caches-and-the-scratchpad): "The engine does not use it yet" |
| Reach for it | a solver whose working data overflows the data cache (no counter in the engine) |

**How it works.** Data written there never misses and never pushes anything else out of
the cache. A loop's temporary arrays (the solver's rows, this frame's contact list) can
be placed there.

**Cons:** 16 KB only, managed by hand; two systems cannot use it at the same time.

**Used in:** Jak and Daxter puts visibility data, terrain and collision work and bone
work there ("Upload visibility data to the scratchpad", "Initialize the scratchpad and
VU0 for bone work", [OpenGOAL](#sources)). Sony's 2003 talk recommends it: "SPR helps
too", and "Double-buffered SPR gives good results", with DMA filling it with new data
([Sony 2003](#sources)).

### No allocation during a step

Reserve all the room a system needs when the level loads, and only change counters
while the game plays.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** (the rule, and the engine's fixed-size parts) |
| Evidence | the rule: [Performance: game code](../performance.md#game-code); fixed capacity: `Overlaps` ([Collision: costs and limits](../collision/costs.md#what-collision-costs-and-its-limits)), `DebugDraw`, particle emitters ([Particles](../particles.md#what-particles-cost)), the frame log; `examples/sparks` keeps a pool by hand |
| Reach for it | "now and then a long frame" (the worst frame); a heap that fills over a long session: `ps2_rt::heap::used()` and `peak()` ([`heap.rs`](../../crates/ps2-rt/src/heap.rs)), shown by the overlay |

**How it works.** Allocating (`Vec::new`, `format!`, `Box::new`) walks the allocator's
free list: its time cannot be foreseen, and the memory it hands back is often not in
the cache. Instead, every capacity is set once at load: 16 bodies, 64 contacts, 256
particles. In play, only counts change.

- In a system, keep a `Local<Vec<_>>` and `clear()` it: the capacity stays.
- Make text only when it changes.
- Keep a pool for bullets, particles and enemies: "deactivate" instead of despawn,
  "take an inactive one" instead of spawn.

**An example.** `bullet-physics` allocates 44 to 730 times a step (counted by the
research, not on a console), and its worst step on a console is 3 to 5 times its mean
([The physics trial](../physics-trial.md#on-the-console-measured)).

**What the repository does differently.** The research says the project's physics
prototype never allocates in a step. The repository's trial measured that its contact
lists do grow inside a step when bodies first touch, by up to 7.5 KiB, and lists "reserve
them when the world is built" as a change to make
([The physics trial](../physics-trial.md#what-to-change-in-the-prototype-if-it-is-the-one-that-stays)).
There is also no counter of allocations: the heap counts bytes, not calls.

**Used in:** Jak and Daxter takes its processes from pools made in advance
("dead-pool"), and its collision cache has a fixed capacity of 460 triangles
(`gkernel.gc`, `collide-cache-h.gc`, [OpenGOAL](#sources)).

### Floats: f32 only, the hardware square root, fast trigonometry

Use only single-precision floats on the console, and the runtime's square root and
trigonometry instead of the usual maths library's.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, run on a console** |
| Evidence | `ps2_rt::float::{sqrt, sin, cos, atan2}` ([`float.rs`](../../crates/ps2-rt/src/float.rs)); changelog 0.8.0 (released after its console run); the self-test's "f32 sqrt" (`examples/selftest`); [Performance: game code](../performance.md#game-code) |
| Reach for it | innocent-looking maths that costs hundreds of instructions |

**How it works.** The console's FPU knows only `f32`
([The FPU](../ps2-explained.md#the-fpu-floats-but-not-quite-like-a-pcs)). Every `f64`
operation is done in software with integer instructions. Counted in the R5900
interpreter: an `f64` add is 96 instructions, a multiply 195, a divide 294; in `f32`
each is a few. Sony's 2003 talk says the same: "Doubles are calculated in software"
([Sony 2003](#sources)).

The FPU has a square root instruction, but Rust's `libm` does not use it; it works the
root out in software. `ps2_rt::float::sqrt` uses the instruction. Counted in the
interpreter: in one collision query of the Parry library, 35 % of the instructions were
the software square root. Sine, cosine and arctangent are not in hardware at all;
`libm` works them out in double precision. `ps2_rt::float` has fast single-precision
ones.

- Do not write `f64` in hot code (a constant may need `1.0f32`).
- Use `ps2_rt::float` for roots and trigonometry.
- Prefer a formula that needs no angle: use a dot product directly rather than working
  out the angle between two vectors and taking its cosine.

What is missing: no `acos` or `asin`. Inverse kinematics has a formula that needs
neither ([animation](animation.md#two-bone-inverse-kinematics)). One hot path of the
engine still takes Bevy's square root instead of the runtime's: the push out of walls in
[`scene.rs`](../../crates/bevy_ps2/src/scene.rs) (`bevy_math::ops::sqrt`).

**Used in:** a sine from a table is another way. Super Mario 64 (on the Nintendo 64)
reads its sine from a table: `#define sins(x) gSineTable[(u16) (x) >> 4]`
([Super Mario 64 decompilation](#sources)).

### Float differences and tolerant tests

The same game gives slightly different numbers on a console and on a PC; tests check
outcomes, not exact bits.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, run on a console** |
| Evidence | [Testing](../testing.md#writing-checks) (checks tolerant, not exact); [Rust on the R5900](../inside/rust-on-the-r5900.md); console: [the physics trial's checksums](../physics-trial.md#on-the-console-measured) |
| Reach for it | "the console's result differs from the PC's" |

**How it works.** The console's FPU does not follow the IEEE 754 standard: it rounds
differently and has no infinities or not-a-number values. In one operation the
difference is in the last bit. In a calculation where each step feeds the next, such as
physics, it grows. In the R5900 interpreter, with the two rounding modes compared, a pile
of bodies came apart within 100 steps, while a character sliding on the ground stayed
the same to micrometres (interpreter, not a console run).

So a test does not expect bit-for-bit equality on the console. It checks outcomes: "the
crate stopped inside the yard", "the character is on the platform". Recordings are made
and replayed on the same platform.

**An open question, measured on a console:** the physics trial's debug and release
builds give different checksums on the same console, which the PC builds do not. The
cause has not been found.

### Fixed timestep

Advance physics and the character by one step of the same length every TV frame, not by
the time that passed.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** (as a choice; it is not the default) |
| Evidence | `Clock::Frame` in [`options.rs`](../../crates/bevy_ps2/src/options.rs) (one TV frame per update); changelog 0.11.0; [Time: fixed steps](../time.md#fixed-steps) for Bevy's own `FixedUpdate` |
| Reach for it | "a fast body passes through a wall" (how far it moves in one step; no counter); physics that behaves differently at another frame rate |

**How it works.** There are two ways to advance game time. One multiplies by the time
that passed (`speed × delta`): a long frame makes a long step, and in a long step a fast
body can go from one side of a thin wall to the other without ever touching it; springs
and contacts become unstable. The other is a **fixed step**: physics takes exactly one
step per TV frame, always the same length (1/50 s on PAL, 1/60 s on NTSC). If a frame is
missed the game slows down for a moment, but nothing blows up.

**Pros:** stable and repeatable; some values (the exponential in a spring) are worked
out once and kept. **Cons:** a missed frame is slow motion; PAL and NTSC need their
constants set apart, or scaled by the step.

**What the repository does differently.** It has both ways, and the default is real
time: [Performance](../performance.md#game-code) says "move by time"
(`delta_secs`, clamped to 0.05 s), and `Character::walk` takes the seconds that passed,
clamped to a twentieth ([Collision](../characters.md#the-character-controller)). The
research's plan says physics and the character take a fixed step and visual things keep
real time. The two are written down side by side; which a game should use is the
user's choice, and a measurement of a fast body against a wall can show the difference.

**Used in:** Hitman: Codename 47's physics keeps its time step fixed ("Keeping the time
step fixed, the update rule … is then", [Jakobsen](#sources)). Super Mario 64 moves
Mario in four quarter-steps every frame (`for (i = 0; i < 4; i++)` with
`m->vel[0] / 4.0f`, in `mario_step.c`, [Super Mario 64 decompilation](#sources)).

### Spreading work over frames

Do work that need not be fresh every frame in turns, a share of it each frame.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built** (a game can do it itself) |
| Evidence | searched for `stagger`, `round robin`, `frame % `: only sprite-sheet frames, the audio mixer and the physics trial's logging |
| Reach for it | "rays and collision are expensive" (number of queries, time of one: no counter in the engine); "now and then a dropped frame" |

**How it works.** Eight enemies each cast a line-of-sight ray: cast two a frame, and each
enemy looks every fourth frame; nobody notices. Foot-placement rays can be cast every
other frame and smoothed between. A far character's animation can update every third
frame.

```rust
// Give each job a number; job n runs on the frames where frame % 4 == n % 4.
for (n, enemy) in enemies.iter_mut().enumerate() {
    if stats.frame % 4 == n as u32 % 4 {
        enemy.sees_player = collision.segment(enemy.eye, player_head).is_none();
    }
}
```

**Pros:** the worst frame drops; the total work falls to one N-th. **Cons:** answers are
a frame or a few late; the code that uses them must not mind.

**A related idea:** Vercidium's light beams read each beam's opacity every frame and
average it "over a second" ([Vercidium](#sources)). That smooths over time; it does not
do less work a frame.

### Refusing when over budget

A system with a fixed capacity refuses the next one when it is full, and counts or says
so.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **partly built** |
| Evidence | `Overlaps::dropped()` (256 pairs, [Collision: costs and limits](../collision/costs.md#what-collision-costs-and-its-limits)), `DebugDraw::dropped()`, particle emitters' capacity ([Particles](../particles.md#what-particles-cost)); not run on a console. A physics budget does not exist (there is no engine physics) |
| Reach for it | a scene that grows slower without anyone noticing why |

**How it works.** When full, the system does not take the new one, and adds one to a
counter or prints "body 17 refused: capacity 16". The problem shows at once and by name,
not as a slowdown.

### Bevy's own cost, and using it cheaply

What Bevy itself costs on this CPU, and the rules that follow.

| | |
|---|---|
| Runs on | main CPU; some at build time |
| Our status | **built, run on a console** |
| Evidence | [Performance: what things cost](../performance.md#what-things-cost) (`ecs-bench`, measured on a console); changelog 0.10.0 (transforms passed down only where something moved: the racing game 0.4 ms less a frame); changelog 0.11.0 (Bevy's reflection off, about 430 KiB of a console program, its size measured on a Mac) |
| Reach for it | `early_micros` high; `late_micros` high with moving deep trees |

Measured on a console: an empty frame 297 µs; 5,000 entities through one system
1,137 µs, about 170 ns each; spawning an entity 4 µs; an empty `App` 43 KB of heap,
5,000 entities 693 KB. The rules:

- Iterating components is cheap; what costs is the work per entity. Let the ECS loop.
- Do not spawn and despawn every frame (4 µs times the count); keep a pool.
- Writing to a component marks it changed and sets off work that depends on it. Write
  only when the value changes; do not set a `Transform` to the value it has.
- What does not move is free: transforms are passed down only through trees in which
  something changed. Deep parent-child trees that move are dear (`late_micros`).

**The research is out of date here.** It quotes the roadmap's estimate of about 0.5 MB
for `bevy_input`'s gamepad support pulling in reflection; the repository has since
turned reflection off and saved about 430 KiB of a console program (measured on a Mac)
([Program size](../inside/program-size.md)).

---

## Sources

All read on 2026-12-19.

- **Sony 2003**: SCEE Technology Group (Lionel Lemarié), "Reaching for the Limits of PS2
  Performance – How Far Have We Got?", slides, 2003.
  <https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf>
- **OpenGOAL**: the Jak and Daxter decompilation, `open-goal/jak-project`: files
  `goal_src/jak1/engine/game/main.gc`, `engine/collide/collide-cache-h.gc`,
  `engine/collide/collide-cache.gc`, `engine/gfx/background/background.gc`,
  `kernel/gkernel.gc`; and its source documents.
  <https://github.com/open-goal/jak-project>,
  <https://opengoal.dev/docs/source-docs/jak1/packages/engine/gfx/foreground/>
- **Super Mario 64 decompilation**: `n64decomp/sm64`, files `src/engine/math_util.h`,
  `include/trig_tables.inc.c`, `src/game/mario_step.c`. <https://github.com/n64decomp/sm64>
- **Jakobsen**: Thomas Jakobsen (IO Interactive), "Advanced Character Physics".
  <https://edelkas.github.io/n/files/bib/jakobsen.pdf>; reprinted by Game Developer,
  <https://gamedeveloper.com/programming/advanced-character-physics>
- **SimonDev, optimisation**: "Most Optimization Advice Misses the REAL Problem"
  (video; quotes from its automatic captions). <https://www.youtube.com/watch?v=phbaxNPJxss>
- **Vercidium**: "A Game Engine Built For Optimisation" (video about light beams; quotes
  from its automatic captions). <https://www.youtube.com/watch?v=i6VVegoRuy0>
