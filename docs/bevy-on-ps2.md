# How Bevy runs on a PlayStation 2

[Bevy](https://bevyengine.org/) is a game engine written in Rust for today's computers:
several processor cores, gigabytes of memory, a graphics card driven through Vulkan,
Metal or DirectX. The PlayStation 2 came out in 2000. It has one 294 MHz processor,
32 MB of memory, 4 MB of video memory and no graphics API at all. This page, and the
five chapters it leads to, tell what this repository had to do to make the one run on
the other.

It is written for someone who knows none of the three: not the PS2, not Rust, not
Bevy. If you want the basics first, three short pages come before this one:
[the PlayStation 2, explained](ps2-explained.md), [Rust in brief](rust-in-brief.md) and
[Bevy in brief](bevy-in-brief.md). Every chapter goes step by step, and every step is
told the same way:

| Part | What it says |
|---|---|
| **The problem** | What stood in the way, with an example of what went wrong or would have |
| **What was tried** | The ideas, including the ones that did not work |
| **What was found** | Numbers, and where they come from (see below) |
| **What was done** | Our own code, a setting, or a change to Bevy, with a few lines of it |

## Where the numbers come from

A number on these pages is always one of these, and says which:

| Marked | Means |
|---|---|
| **measured on a console** | Run on a real PlayStation 2 (an SCPH-70004, a PAL slim model), quoted from the [changelog](../CHANGELOG.md) or the [roadmap](ROADMAP.md) |
| **measured on a PC** or **on a Mac** | Run or built on a computer. Good for sizes and for checking a picture; says nothing about speed on a console |
| **estimated** | Worked out, not run |

A PC is far faster than a PS2, so a time measured on a PC is never quoted as a
console's. Program sizes are different: the console's program is built and linked on a
computer with the console's own toolchain, so its size is known without a console.

## The machine in one page

Before anything else, what there is to work with. The parts named here come back in
every chapter.

| Part | What it is | What it means for a game |
|---|---|---|
| **EE**, the Emotion Engine | The main processor: a MIPS CPU called the **R5900**, at 294,912,000 cycles a second, one core | Runs the game's code, Bevy, and everything else the engine does on the CPU |
| **FPU** | The EE's unit for numbers with a fraction (`f32`). Single precision only, and not quite IEEE 754: no "not a number", no infinity | Every `f32` sum must be made to use it ([chapter 1](inside/rust-on-the-r5900.md#5-floats-an-fpu-that-is-not-quite-standard)); `f64` has no hardware at all |
| **VU0** | A small vector unit beside the EE: it works on four `f32`s at once, and the EE can use it as part of its own instructions | Does the engine's matrix work in three places: transforms passed down to children, skinned meshes, and meshes cut at the edge of the view ([Vector maths on VU0](vu0.md#where-the-engine-uses-vu0)); a [patch](inside/program-size.md#6-transform-laid-out-for-vu0) lays Bevy's `Transform` out for it |
| **VU1** | A second, larger vector unit with its own program and 16 KB of data memory | Turns 3D triangles into screen triangles: 70 cycles a triangle ([chapter 3](inside/drawing.md#3-vu1-the-vector-unit-does-the-3d-maths)) |
| **GS**, the Graphics Synthesizer | The graphics chip. It draws rectangles, sprites and triangles into its own 4 MB of video memory. It has no shaders and no API: it is programmed by writing its registers | The engine's renderer writes those registers ([chapter 3](inside/drawing.md)) |
| **DMA** | Direct memory access: hardware that copies blocks of memory to the VU1 and the GS while the EE does something else | How every frame's drawing travels |
| **IOP** | The I/O processor, a separate CPU that runs the controller, sound, memory card and disc drivers | Its drivers are PS2SDK's, loaded at run time; the game talks to them |
| **RAM** | 32 MiB in all, shared by the kernel, the program, the stack and the heap | See the budget below |

The budget of the 32 MiB, as this repository divides it
([`crates/ps2-rt/src/heap.rs`](../crates/ps2-rt/src/heap.rs)):

```text
1 MiB kernel + up to 4 MiB program + 1 MiB stack and margin + 26 MiB heap
```

- **The program** (all of its code and fixed data) may take at most **4 MiB**. `./x ps2`
  fails the build if it is larger. A program without Bevy (`examples/hello`) is about
  0.2 MiB; the smallest game with Bevy and the engine's plugin (`examples/quads`) about
  1.6 MiB (both as CI's builds record them in `tools/size-guard.txt`; it was 2.3 MiB
  before the work of chapter 5). That limit is what
  [chapter 5](inside/program-size.md) is about.
- **The heap** (everything a game allocates while it runs: entities, meshes, sounds) has
  **26 MiB**, on the console and on the PC and web builds alike.
- **The stack** has 128 KiB.
- **Video memory** is a separate 4 MB inside the GS. Two screen buffers of 640x512 take
  2.5 MB of it; a 3D game's depth buffer 640 KB more.

And the time budget: a TV shows 50 pictures a second in Europe (PAL) and 60 in America
and Japan (NTSC). A game that wants to move smoothly has **20 ms** (PAL) or **16.7 ms**
(NTSC) for everything in a frame. Bevy's own work for an empty frame takes 297 µs of
that, measured on a console.

## The chapters

1. **[Rust on the R5900](inside/rust-on-the-r5900.md).** There is no Rust for the PS2.
   A target description of our own, a nightly compiler that builds Rust's core library
   from source, `no_std`, a heap of our own, linking with the open-source PS2SDK in
   Docker, an FPU that is not standard, a CPU without atomic instructions, and a script
   that rewrites the few instructions the CPU would crash on.
2. **[Bevy on the console](inside/bevy-on-the-console.md).** Which of Bevy's crates run
   there (the ECS, the app, time, input, transforms, maths) and which cannot (rendering,
   windows, sound, assets), and what replaces them. How `Ps2Plugin` plugs into a Bevy
   `App`; the loop that runs one update per TV frame; a clock from the CPU's cycle
   counter.
3. **[Drawing without a graphics API](inside/drawing.md).** The GS, packets of register
   writes, DMA, the program on VU1, and what the engine's renderer does every frame.
4. **[One game, three platforms](inside/three-platforms.md).** The same code on a PC and
   in a browser, through a software model of the GS; the test protocol; why a picture's
   checksum is the same on all three.
5. **[Program size](inside/program-size.md).** The newest chapter. Every feature added to
   the engine made every game larger, until the largest example no longer fitted in its
   4 MiB. How that was found, how it was fixed, and the experiments since: Bevy's
   reflection turned off, parts of Bevy's plugins done by the engine, and the compiler
   told to optimise for size.

Two pictures sum up chapters 1 and 3. How a console build is made:

![From Rust source to a program for the console: cargo builds a static library, the PS2 toolchain in Docker links it with PS2SDK, a fix-up script rewrites instructions, a size check, then the ELF or a disc image](images/console-build.svg)

And where a frame goes once the game's systems have run:

![A frame on the console: game systems, the bevy_ps2 renderer, packets in main memory, DMA, VU1 for 3D, the GS, the TV](images/frame-flow.svg)

## What is patched in Bevy, and the rule

Bevy itself is used as it is published on crates.io, but for three patches (below), two of
them of one line. Everything else the console needs is done from outside, through Bevy's own
ways in: plugins, cargo features, a function Bevy calls for the time
(`Instant::set_elapsed`), a runner (`App::set_runner`), and systems of our own in
place of some of Bevy's.

Three crates are patched, each a copy of the published crate with the change, used through `[patch.crates-io]` in
the top `Cargo.toml` and explained in its own `patches/<crate>/PATCH.md`:

| Crate | The change | Why | State |
|---|---|---|---|
| `bevy_input` 0.20.1 | One `use` line moved behind the `#[cfg(feature = "bevy_reflect")]` that guards the rest of the file | Without it the gamepad module does not build unless reflection is on, and reflection costs about 427 KiB of every console program (measured on a Mac) | merged (0.11.0) |
| `bevy_transform` 0.20.1 | `#[repr(C)]` on `Transform` | Each of its three fields then starts on a 16-byte boundary, so VU0 can load each with one instruction | merged (0.11.0) |
| `bevy_ecs` 0.20.1 | What does not depend on a type is compiled once, and not once for each bundle, query and system | A game of many components was 1,110 KiB larger without it ([Program size](inside/program-size.md#8-bevys-generic-code-compiled-once)) | since 0.13 |

The rule for any patch: **small, explained, and of a kind that could go to Bevy
upstream.** A patch that only this project could want is a sign the work belongs in the
engine's own code instead. When a Bevy release has the fix, the patch folder and its
`[patch.crates-io]` line go.

## What is still hard, or not done

Honestly, from the [roadmap](ROADMAP.md):

- **Only a console can say how fast something is.** PC and web check correctness and limits,
  never speed. Every example that reports checks has passed them on a console, the last on 28
  December 2026, but only some have been timed there, nobody has watched or played most of
  them on a TV, and none has been started from a disc or a USB stick. `console-todo/` lists
  what is still to be tried.
- **Pictures are not exact everywhere.** Rectangles, sprites and colour-shaded triangles come
  out the same on PC, web and console, bit for bit. Textured triangles differ in the last bit
  of a gradient in about one triangle in twenty; fog is drawn by the software model from the
  chip's documentation and is not measured yet, and a picture with fog is known to differ a
  little ([chapter 4](inside/three-platforms.md#5-what-is-not-exact-yet)).
- **Floats are not the same number everywhere.** The console's FPU is not IEEE 754, so
  game logic that compares floats exactly can come out differently on a PC.
- **Bevy's full feature set does not fit.** Reflection, scenes, the stock renderer, UI
  and audio need `std` or far more memory. The engine uses Bevy's core and supplies
  its own plugins.
- **The program budget is tight.** The smallest game with Bevy takes about two fifths
  of its 4 MiB today (it was more than half); [chapter 5](inside/program-size.md) is
  the work on that.
- **Some C remains.** Start-up code, `printf` and file access, the controller library,
  the heap underneath Rust's allocator and some kernel calls are still PS2SDK's C
  ([Architecture](ARCHITECTURE.md#what-is-still-c)). Each is to be replaced by Rust
  when a Rust version passes the same test.
- **A fix-up script is still needed** after linking, until Rust ships an LLVM with the
  R5900's float-compare fixes.
- **Standing alone.** Games are started over the network (ps2link) or from a loader
  (OPL). Booting from a burned disc or a memory-card launcher has not been verified.
- **A long soak test** (ten minutes at a steady frame rate) has not been run.

For how the pieces fit together today, see [Architecture](ARCHITECTURE.md); for the
platform rules, [Three platforms](PLATFORMS.md); for frame budgets in practice,
[Performance](performance.md). Back to the [index](README.md).
