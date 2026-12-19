# Optimising for the console

This is a catalog of ways to make a game faster or smaller on a PlayStation 2. It is not
a to-do list. Open it when a game is over budget: find what you see in
[From symptom to technique](#from-symptom-to-technique), read the technique it points
to, try it, and keep it only if a measurement says it gained.

Each technique says what it is in one sentence, how it works step by step, which part of
the console runs it, what it gains and costs, which games of the time are known to have
used it, and **our status**: whether this engine has it, with the evidence. The one
[status table](status.md) lists every technique on one page.

**Status:** this catalog was written from a research catalog of about 140 techniques, and
each technique's status was checked against the code on 19 December 2026. Most of the
times in it are not yet measured on a console, and every number says how it was found.

## The pages

One page per place where the work runs:

| Page | What is in it |
|---|---|
| The main CPU and its memory (`cpu-and-memory.md`) | The caches, keeping hot code small and data in arrays, floats, the fixed step, spreading work over frames, Bevy's own cost |
| Collision and queries (`collision.md`) | The level's grid, rays and sweeps, the character controller, the camera, colliders and triggers |
| Physics (`physics.md`) | A solver of our own, sleeping, contacts, springs, ragdolls of points and sticks, a car on rays |
| Animation and characters (`animation.md`) | Skinning, characters of rigid parts, two-bone IK, blending, far characters updated less |
| [Vector unit 1: geometry](vu1.md) | Batches, culling, clipping, double buffering, strips, instancing, levels of detail, impostors, grass, particles |
| [Vector unit 0: the CPU's helper](vu0.md) | Macro mode (in the engine) and micro mode (not yet) |
| [The graphics chip](gs.md) | Video memory, palettes, filling, blend modes, fog, shadows, decals, baked light, sky, noise, bloom, water, 2D, split screen |
| [Memory and loading](memory-and-loading.md) | The budgets, marks, loading a part a frame, a reader thread, tiles, streaming, pools, the converter, sound |
| [Program size](program-size.md) | Making the program smaller, why unused code stays, chaining and overlays |
| [The status table](status.md) | Every technique, its status and the evidence, on one page |

<!-- optimise-1: link the first four rows when cpu-and-memory.md, collision.md, physics.md and animation.md are merged -->

New words are explained in the [glossary](../glossary.md).

## How to use it

Every technique here makes something faster *and* the engine more complicated. One
that does not gain is only complication. So the work is a loop:

1. **Write down the symptom and its number.** "On the island, a frame is 23 ms, 9 ms of
   it waiting for VU1."
2. **Run the same scene twice** with the same recorded input
   ([Input](../input.md)) and see how much the number moves between runs. A gain
   smaller than that is not a gain.
3. **Find the symptom** in the table below and read the technique it points to.
4. **Make one change.**
5. **Measure again**, the same way. Write the mean and the worst frame separately.
6. **Keep it only if it gained.** Otherwise undo it.
7. **Write it down.** In this project the [changelog](../../CHANGELOG.md) is the record:
   what was tried, before, after, kept or not.

Try the kinds of change in this order: first remove plain waste; then give the hardware
data in the form it likes (in arrays, predictable); then do not do the work at all
(do not draw what cannot be seen); last, cheat (draw the far away worse, hide it in
fog).

Only a console's times mean anything. A PC or a browser is a different, far faster
machine; they count the same things (triangles, meshes, which path a mesh took, memory),
which is half of what you need ([Performance](../performance.md)).

## The frame counters

The engine measures itself every frame. What exists today:

| Counter | What it tells | Where |
|---|---|---|
| `FrameStats::work_micros`, `period_micros` | The frame's work against the frame's time (20 ms PAL, 16.7 ms NTSC) | [Performance](../performance.md#measure-first) |
| `Profile`: `early_micros`, `update_micros`, `late_micros` | The clock and Bevy's bookkeeping; your systems; animation, bones and passing transforms down | same |
| `Profile`: `collect_micros`, `vu1_queue_micros`, `vu1_meshes` | The cost of many meshes | same |
| `Profile`: `cpu_micros`, `cpu_meshes`, `cpu_reasons` | Meshes cut on the main CPU at the edge of the view, and why | same |
| `Profile::vu1_wait_micros` | The CPU waiting for VU1 and the graphics chip | same |
| `Profile::culled_meshes` | Meshes skipped as out of view (a count) | same |
| `Profile`: `particle_step_micros`, `particle_draw_micros` | Particles | same |
| `FrameStats`: `triangles`, `quads`, `sprites`, `texts`, `tiles`, `particles`, `billboards`, `instances`, `lod_reduced`, `draw_3d_micros`, `draw_2d_micros` | What was drawn | [Reference](../reference.md#framestats) |
| The frame log (`frame-log` feature) | The mean and the largest of every counter over a fixed run of frames, printed as one block | [Measuring a whole run](../performance.md#measuring-a-whole-run) |
| `DebugOverlay` | The counters as bars on the TV (not run on a console yet) | [Debugging](../debugging.md#3-the-overlay) |
| `ps2_rt::heap::used()`, `peak()` | The heap in use, and the most ever in use | [Memory budgets](../performance.md#memory-budgets) |
| `Display::free_texture_kb()` | Video memory left for textures | same |
| `elf-size`, the size guard | The program's size at every build; CI fails if `hello`, `quads` or `rally` grow past their margin | [Program size](program-size.md) |
| The build report | Meshes, triangles, textures, video memory, warnings, after every build | [The build report](../performance.md#the-build-report) |
| `tools/size-by-crate.py` | The program by crate | [Program size](program-size.md) |
| `Overlaps::dropped()`, `DebugDraw::dropped()` | Pairs and lines over their fixed capacity | [Collision](../collision.md), [Debugging](../debugging.md) |
| `ps2_rt::time::measure` | Times any piece of code, by hand | — |

What does **not** exist yet: a count of collision queries and their time; awake bodies
and contacts (there is no physics in the engine; only the [physics trial](../physics-trial.md)
prints them); the time spent bending bones on its own (it is inside `late_micros`); the
heap by owner; the time of one read from a disc; the worst frame while the game runs
(only the frame log keeps the largest); fog and scrolled meshes as a reason of their own
(they share `cpu_reasons[1]` with mirrored meshes).

## From symptom to technique

Start here when something is wrong. "Counter" is what to look at first; "In the engine"
says whether that counter exists. Techniques on the pages not yet in this book are named
without a link.

| Symptom | Counter | In the engine | Read |
|---|---|---|---|
| The frame is over budget | `work_micros`, then `profile`: which part holds the time | yes | The row below that matches the part |
| The CPU waits long for VU1 | `vu1_wait_micros`; turn off see-through surfaces and particles and measure again: if it drops, the limit is filling; if not, triangles | yes | Filling: [fewer see-through surfaces](gs.md#fewer-see-through-surfaces-and-a-particle-budget), [a narrow frame buffer](gs.md#a-narrow-frame-buffer-half-height-buffers). Triangles: [levels of detail](vu1.md#levels-of-detail), [impostors](vu1.md#impostors-and-billboards), [double buffering](vu1.md#double-buffering-in-vu1-memory), [early kick](vu1.md#early-kick) |
| Many meshes | `vu1_queue_micros`, `collect_micros`, `vu1_meshes` | yes | [Merging static pieces](vu1.md#merging-static-pieces), [instancing](vu1.md#instancing) |
| Meshes are cut on the CPU | `cpu_micros`, `cpu_meshes`; `cpu_reasons`: near plane, mirrored, or the edge | yes; fog and scrolling share reason 1 with "mirrored" | [The ground in tiles](vu1.md#cutting-the-ground-into-tiles-and-applying-negative-scale), [clipping and the guard band](vu1.md#clipping-and-the-guard-band) |
| Animation and the hierarchy are dear | `late_micros`; remove the character and look at the difference | yes; bones not on their own | Skinning, characters of rigid parts (animation page); [VU0](vu0.md) |
| Game code is dear | `update_micros`; time your systems one by one with `ps2_rt::time::measure` | yes; no time per system | The main CPU page; collision page |
| Rays and collision are dear | The number of queries and one query's time | **no** | The level's grid, spreading work over frames (collision and CPU pages) |
| The physics step is dear | Awake bodies and contacts | **no** (no physics in the engine) | Sleeping, rolling friction, fewer contacts (physics page) |
| The character catches on triangle edges | Debug drawing of contact normals | `DebugDraw` yes; contacts are not exposed | Internal edges (collision page) |
| A fast body goes through a wall | The distance it moves in one step | **no** | Swept sphere guard, fixed step (physics and CPU pages) |
| The heap fills | Who holds the memory | totals only (`heap::used`, `peak`) | [Loading with marks](memory-and-loading.md#loading-and-unloading-levels-with-marks), [a level in tiles](memory-and-loading.md#a-level-in-tiles), [smaller vertex data](vu1.md#smaller-vertex-data) |
| Video memory fills | Textures' and buffers' share | `free_texture_kb()`, the build report | [Palette textures](gs.md#palette-textures-8-bit-and-4-bit), [a narrow frame buffer](gs.md#a-narrow-frame-buffer-half-height-buffers), [uploading textures within the frame](gs.md#uploading-textures-within-the-frame-sorting-by-texture) |
| The program does not fit in 4 MiB | A map of the program | `size-by-crate.py`, `elf-size`, the size guard | [Making the program smaller](program-size.md#making-the-program-smaller), [chaining and overlays](program-size.md#program-chaining-and-code-overlays) |
| The game stutters while loading | One read's time | **no** | [Streaming](memory-and-loading.md#streaming-the-world), [a reader thread](memory-and-loading.md#a-reader-thread) |
| The console gives a different result from the PC | — | — | Float differences and tests with a tolerance (CPU page); [why the same sum can come out different](../vu0.md#why-the-same-sum-can-come-out-different) |
| The mean is fine, but a frame is dropped now and then | The worst frame | only in the frame log | Watching the worst frame (below); no allocation in a step, spreading work over frames (CPU page) |

## Ways to measure

The catalog's chapter on measuring, with each tool's status (also in the
[status table](status.md)):

- **The frame counters** (`FrameStats`): **built, run on a console.** [Above](#the-frame-counters).
- **Bars on the TV, debug drawing, pausing the frame, a fly camera** (`DebugPlugin`):
  **built, not run on a console.** [Debugging a running game](../debugging.md).
- **Timing one function** (`ps2_rt::time::measure`): **built, run on a console** (it timed
  the [physics trial](../physics-trial.md)). Go from the top down: systems first, then the
  steps inside the dearest one.
- **Counting without a console** (an R5900 interpreter that counts instructions and cache
  misses): **not built** in this repository; it lives in the research. Its times are
  estimates and on a console turned out up to 2.3 times too low for a prototype; use it
  for "is this 10,000 instructions or 2,000" and "where do the misses come from", not for
  times.
- **A table of unit costs** (what each thing costs on a console, to plan a scene):
  **partly built**: [What things cost](../performance.md#what-things-cost). Missing: a
  ray, a sphere sweep, a bent corner, a particle, a full-screen see-through layer.
- **Watching the worst frame**: **partly built.** The frame log prints the largest of
  each counter over a run; nothing keeps the worst of the last few seconds while a game
  plays.
- **Replaying recorded input** (`Recording`, `Controllers::record`, `play`): **built,
  not run on a console.** [Input](../input.md).

## What does not carry over to this hardware

The rule: work per corner goes to VU1; work per pixel becomes either a texture made ahead
of time or one more drawing pass. If it becomes neither, it cannot be done on this
console. The seven below are the catalog's own verdict; the repository has no record
deciding them, so their status is **not built**.

| Technique | Why not | Instead |
|---|---|---|
| Volumetric clouds | Dozens of samples and an exponential per pixel | [A dome with scrolling cloud textures](gs.md#sky-and-clouds) made ahead of time |
| Ray marching, drawing with distance functions | One ray per pixel, stepped until it meets a surface | Nothing for drawing. The idea lives on in collision: "distance to a ball = distance to its centre − its radius" is a distance function, and a smooth minimum helps blend animations and cameras |
| Decals wrapped on curved surfaces at run time | Cutting triangles on the CPU for every decal | [A lined-up rectangle, or a baked decal](gs.md#decals) |
| Fluid simulation | Thousands of particles finding their neighbours every step | Water in layers ([multi-pass](gs.md#multi-pass-drawing-and-water)) |
| A physical ragdoll with limited joints | Its solver is dear and unsteady | A ragdoll of points and sticks (physics page) |
| Hundreds of awake rigid bodies | 50 bodies took 7.48 ms on average, 100 bodies 18.1 ms, with our own trial engine *(console)* ([The physics trial](../physics-trial.md)) | Sleeping, and a budget of about 16 awake bodies a level |
| Bloom by transform, motion blur, screen-space shadows | All need a program per pixel | [Bloom from a small buffer](gs.md#bloom) |

## The marks on numbers

Every number in this catalog says how it was found, and no mark is ever upgraded:

- *(console)*: measured on a real PlayStation 2 (an SCPH-70004, PAL), recorded in the
  [changelog](../../CHANGELOG.md) or a page of this book.
- *(PC)*: measured on a PC. Good for proportions and for memory (the PC keeps the
  console's budgets), never for time.
- *(interpreter)* or *(count)*: instructions and cache misses counted in the R5900
  interpreter. A time made from them is an *estimate*.
- *(estimate)*, *(calculation)*, *(hand count)*: worked out, not measured.
- *assessment*: how the catalog thinks a technique would be done on this console; not
  tried.

## Sources

"Used in" on each page names only games and documents whose source was read on
2026-12-19. Claims that could not be traced to a source were left out.

| Short name | What it is |
|---|---|
| Sony 2003 | Lionel Lemarié (SCEE), "Reaching for the Limits of PS2 Performance: How Far Have We Got?", 2003, [slides](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf) |
| OpenGOAL | The decompiled source of Jak and Daxter, [open-goal/jak-project](https://github.com/open-goal/jak-project), and its [notes on the level renderer](https://opengoal.dev/docs/porting-info/drawable_and_tfrag/porting_tfrag) |
| Jak postmortem | Stephen White, "Postmortem: Naughty Dog's Jak and Daxter", Game Developer, 2002, [article](https://www.gamedeveloper.com/design/postmortem-naughty-dog-s-i-jak-and-daxter-the-precursor-legacy-i-) |
| Wrench docs | Notes on Ratchet & Clank's formats and renderers, [chaoticgd/wrench](https://github.com/chaoticgd/wrench/tree/master/docs) |
| Shadow of the Colossus interview | "The Graphic Designers Tell It Straight", parts [2](https://glitterberri.com/extended-developer-interview/the-graphic-designers-tell-it-straight-2/) and [3](https://glitterberri.com/extended-developer-interview/the-graphic-designers-tell-it-straight-3/) |
| Grand Theft Auto III | Obbe Vermeij's [posts](https://gist.github.com/WillPresley/d57d48b3d5f7f7b4bde4a2a3547c7de6) and [80.lv's article](https://80.lv/articles/gta-3-developer-explained-why-he-had-to-slow-players-down/) |
| Primal | Andrew Ostler, "The Primal Seas: Water on PlayStation 2", SIGGRAPH 2003, [abstract](https://history.siggraph.org/learning/the-primal-seas-water-on-playstation2) |
| tyraX | [Pull request 315](https://github.com/doctorspider42/tyraX/pull/315): its physics solver on VU0 |

Two documents the research leaned on could not be read (George Bain, "PS2 Optimisations",
2002; Sony's "Special Effects" slides, 2000), so nothing here rests on them.
