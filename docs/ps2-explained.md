# The PlayStation 2, explained

This page is for someone who has never programmed a console. It walks through the
PlayStation 2 one part at a time: what each part does, how big and how fast it is, and
what that means for a game made with this engine.

**At the end of this page you will know** what the Emotion Engine, the two vector
units, DMA, the graphics chip and the I/O processor are; how a picture and a sound get
from your code to the TV; how much memory there is and where it goes; and why this
engine does some things the way it does (small programs, `f32` only, baked light,
textures with 256 colours). You do not need any of it to make your first game, but it
explains almost every rule in the other chapters. Words that come back all through the
book are also in the [Glossary](glossary.md), one line each.

On this page: [one frame, start to finish](#one-frame-start-to-finish) ·
[the whole machine](#the-whole-machine-in-one-picture) ·
[the Emotion Engine](#the-emotion-engine-the-main-processor) ·
[the vector units](#the-two-vector-units-vu0-and-vu1) ·
[DMA and the GIF](#dma-and-the-gif-moving-data-without-the-cpu) ·
[the graphics chip](#the-graphics-synthesizer-gs) ·
[the I/O processor and sound](#the-io-processor-iop-and-the-sound-chip) ·
[the limits that shape a game](#the-limits-that-shape-every-game) ·
[sources](#where-these-figures-come-from).

## A few words first

Some words come up on every line of this page:

| Word | Meaning | An example |
|---|---|---|
| **CPU** (processor) | The chip that runs a program, one instruction after another | `x = x + 1` is one instruction or a few |
| **Clock**, **MHz** | A processor does its work in steps called cycles. 1 MHz is a million cycles a second | At 294.912 MHz, one cycle takes about 3.4 billionths of a second |
| **RAM** (memory) | Where a running program keeps its code and its data. It is empty when the machine is switched on | 32 MB on a PS2; 16,000 MB is common on a PC today |
| **Byte, KB, MB** | A byte holds a number from 0 to 255. 1 KB is 1,024 bytes, 1 MB is 1,024 KB | One pixel in full colour is 4 bytes: red, green, blue and see-through-ness |
| **Float** | A number with a fractional part, such as `0.25` or `-3.5`. `f32` in Rust is a float of 4 bytes | A position in a 3D world is three floats: x, y, z |
| **Quadword** | 16 bytes, which is four `f32`s side by side. Most of the PS2 moves data in quadwords | A corner of a triangle (x, y, z, w) is exactly one quadword |
| **Frame** | One still picture. A TV shows 50 (PAL, Europe) or 60 (NTSC, America, Japan) a second | At 50 Hz a game has 20 ms to make each picture |

## One frame, start to finish

Before the parts, the whole. This is what happens in the 20 milliseconds (thousandths
of a second) of one frame of a PAL game made with this engine, such as `examples/rally`:

1. **The TV finishes showing the last picture** and starts again at its top. That
   moment is called the *vertical blank*. The engine waits for it, then starts the
   next frame.
2. **The controller is read.** A second, smaller processor (the I/O processor) talks
   to the controller all the time; the main processor asks it for the latest buttons
   and sticks.
3. **Your game's code runs** on the main processor (the Emotion Engine): cars move,
   collisions are checked, the score goes up. In this engine that is Bevy running your
   *systems* (see [Bevy in brief](bevy-in-brief.md)).
4. **The picture is described.** For every flat 2D thing the main processor writes a
   short list of commands for the graphics chip ("a rectangle here, this colour"). For
   every 3D model it writes a few settings and points at the model's triangles.
5. **The data is sent** by DMA, a helper that copies memory without the processor.
   2D commands go straight to the graphics chip. 3D triangles go to a vector unit
   first, a small maths processor that moves each corner into place on the screen and
   lights it, and sends the result on to the graphics chip.
6. **The graphics chip draws** the triangles and rectangles, pixel by pixel, into a
   picture in its own memory that nobody can see yet.
7. **Sound**: the main processor mixes 20 ms of sound and hands it to the I/O
   processor, which hands it to the sound chip.
8. **At the next vertical blank** the finished picture is shown and the one shown so far
   becomes the next one to draw into. Then it all starts again.

![A frame on the console: game systems, the bevy_ps2 renderer, packets in main memory, DMA, VU1 for 3D, the GS, the TV](images/frame-flow.svg)
*Steps 3 to 6 as a path: from the game's systems to the TV.*

In `rally`, steps 2 to 7 take **6.6 ms of the 20** (measured on a console; see
[Performance](performance.md#what-things-cost)). If they took more than 20, nothing
would break: the picture would be shown one vertical blank later, and the game would run
at 25 frames a second instead of 50.

## The whole machine in one picture

![The parts of the PlayStation 2 and the paths between them](images/ps2-parts.svg)

The big box on the left is one chip, the **Emotion Engine** (EE). Everything inside
it can reach main memory. The **Graphics Synthesizer** (GS) is a second chip with its
own memory; the TV is plugged into it. The **I/O processor** (IOP) is a third, with its
own memory and the sound chip next to it; everything you plug in (controllers, memory
cards, the disc, USB, the network) is connected to it.

| Part | What it is | Its memory | Its speed |
|---|---|---|---|
| EE core (R5900) | The main processor: runs your game | 32 MB main RAM, shared by everything in the EE | 294.912 MHz |
| VU0 | Vector unit 0: four-float maths, as a part of the core | 4 KB for its program, 4 KB for data | as the core |
| VU1 | Vector unit 1: four-float maths, feeds the graphics chip | 16 KB for its program, 16 KB for data | as the core |
| DMAC | DMA controller: copies data between memory and the units | none | half the core's clock (the bus) |
| GS | Graphics Synthesizer: draws pixels | 4 MB video memory | 147.456 MHz |
| IOP | I/O processor: controllers, memory card, disc, USB, network | 2 MB | 36.864 MHz |
| SPU2 | Sound processor | 2 MB sound memory | |

## The Emotion Engine: the main processor

The Emotion Engine is the chip at the heart of the PS2. Its main part, the *core*, is
the processor that runs your game.

### The core: a MIPS processor at 294.912 MHz

The core is called the **R5900**. It is a **MIPS** processor: MIPS is a family of
processors (like ARM or x86 are), with simple instructions of 4 bytes each. Rust's
compiler can write MIPS instructions, which is why Rust runs on a PS2 at all.

It runs at **294,912,000 cycles a second** (`ps2_rt::time::CYCLES_PER_SECOND`; the
engine's clock counts these cycles). It can start two simple instructions per cycle.
For a sense of scale: in one PAL frame of 20 ms the core has about **5.9 million
cycles**. A PC from today does more than that in a single millisecond, on each of its
many cores, which is why [speed can only be measured on a console](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised).

What it means for a game: spend the cycles on what the player sees. Moving 1,000
entities with one Bevy system costs 504 µs a frame (measured on a console), 2.5% of a
PAL frame; an empty Bevy frame costs 297 µs.

### Main memory: 32 MB for everything

The core has **32 MB** of main RAM. Everything lives there: your program's code, the
engine, Bevy, every entity, every mesh waiting to be drawn, the sound being mixed, and
the operating system's own small kernel. There is no disk to swap to and nothing else
to borrow from. How the engine divides it is in
[the limits that shape every game](#the-limits-that-shape-every-game).

### Caches and the scratchpad

Main memory is slow compared with the core: reading from it takes about 40 cycles. So
the core keeps copies of what it used lately in small, fast memories called
**caches**:

- a **16 KB instruction cache**, for the code it is running;
- an **8 KB data cache**, for the data it is reading and writing.

A loop that works on a small array stays inside the caches and runs fast; a loop that
jumps around 10 MB of data waits for memory at nearly every step. This is why the
engine keeps hot data in plain arrays read from start to end.

The caches have a catch that the engine has to handle: the DMA helper (below) reads
main memory directly, not the cache. A packet of drawing commands that the core has
just written may still sit in the data cache, not yet in memory. So before every
transfer the engine asks the kernel to write the cache back (`SyncDCache`, in
`crates/ps2-gs/src/packet.rs`). Forget that, and the graphics chip draws whatever was
in memory before: old garbage.

There is also a **16 KB scratchpad**: fast memory that is not a cache, but a small
work area the program manages itself. The engine does not use it yet.

### The FPU: floats, but not quite like a PC's

The core does float maths in its **FPU** (floating-point unit). It is fast but has
three oddities, and each of them shows in this engine:

1. **Single precision only.** The FPU does `f32` (4-byte floats). `f64` (8 bytes) has
   to be done in software, many instructions for each `+` or `*`. Rule: use `f32` in a
   game ([Performance](performance.md#game-code)).
2. **Not IEEE 754.** IEEE 754 is the standard every PC follows for floats. On a PC,
   `1.0 / 0.0` is *infinity* and `0.0 / 0.0` is *NaN* ("not a number"). The PS2 has
   neither: a result too large is clamped to the largest float there is, and the last
   bit of a result can differ from a PC's. A game that compares floats for exact
   equality between platforms can therefore see different answers
   ([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).
3. **Only four ways to compare.** The FPU can test "less than", "less or equal",
   "equal" and "false". The compiler, written for processors that have NaN, sometimes
   writes a compare that means "less than, *or* one of them is NaN". The R5900 does not
   have that instruction, and a program that reaches it crashes.

The fix is a small tool, `tools/r5900-fixup.py`, run on every console program after
it is linked. Since the PS2 has no NaN, "less than or NaN" means the same as "less
than", so the tool rewrites each such instruction into its plain twin. It also checks
that no other instruction the R5900 lacks is left (`f64` maths in the FPU, 64-bit
multiply and divide, and the atomic `ll`/`sc` pair), and fails the build if one is.
And it makes float maths faster: the compiler does not trust this FPU, so it turns
every `a * b` into a call to a small routine; the tool puts the one multiply
instruction back in place of the call. Without the tool, an ordinary float comparison
somewhere in Bevy or in your game could stop the console, and you would have no way to
tell which. [Rust on the R5900](inside/rust-on-the-r5900.md#5-floats-an-fpu-that-is-not-quite-standard)
tells that story in full.

### 128-bit instructions

The R5900's registers (the core's own tiny set of variables) are 128 bits wide, and it
has *multimedia instructions* that work on all 128 bits at once: four 32-bit numbers
added to four others in one instruction, for example. Rust's compiler does not write
these by itself, and the engine does not use them by hand; they are mentioned so that
the word "128-bit" in the console's descriptions makes sense. (The engine's four-float
maths goes to VU0 instead, see below.)

## The two vector units: VU0 and VU1

A **vector unit** (VU) is a small processor built for one job: maths on four floats at
once. A position in 3D is `(x, y, z, w)`: four floats. To move a triangle's corner
into place on the screen, it is multiplied by a 4×4 matrix: sixteen multiplies and
twelve adds. The core does them one at a time; a vector unit does four of them in one
instruction, and can finish one such instruction every cycle.

An everyday picture: the core is a cook who does everything, one thing at a time. A
vector unit is a machine that slices four carrots in one push, but only slices carrots.

Each vector unit has:

- 32 registers of 128 bits, each holding four floats (named x, y, z, w);
- its own **micro memory**, which holds its program, and **data memory**, which holds
  what it works on;
- two instructions per cycle: one four-float maths instruction and one other (a load,
  a store, a loop) side by side.

|   | VU0 | VU1 |
|---|---|---|
| Micro memory (program) | 4 KB | 16 KB |
| Data memory | 4 KB | 16 KB |
| Can be used as part of the core | yes (*macro mode*) | no |
| Sends its results straight to the graphics chip | no | yes (PATH1, below) |
| In this engine | does the matrix maths of transforms, bones and cut meshes, in macro mode | transforms and lights every 3D mesh |

### VU1: what this engine does with it today

VU1 sits next to the graphics chip's door. This engine gives it every 3D mesh that is
in view. Its program, `crates/ps2-gs/vu/mesh.vsm` (written in the VU's own assembly
language), does for every triangle:

1. multiply each corner by the camera's matrix, and divide by w so that far things are
   smaller (*perspective*);
2. drop the triangle if it faces away from the camera;
3. light each corner: how squarely it faces the light;
4. convert everything into the graphics chip's formats and send the finished triangle
   to the chip itself.

The loop takes **70 cycles a triangle**, or 82 with coloured lights
(`vu/mesh_lit.vsm`). A batch is at most **110 triangles**, because a batch must fit in
VU1's 16 KB of data memory, nine quadwords for each triangle. The core does not touch
the triangles at all: a mesh is laid out for VU1 once when it is loaded (144 bytes a
triangle), and each frame the core only writes 16 quadwords of settings per batch and
points the DMA helper at the triangles. That is why `examples/models` draws 900 lit
triangles in 2.5 ms (measured on a console).

On a PC and in a browser there is no VU1, so the same steps are done by a Rust function
written to match the program step by step (`ps2_gs::vu1::reference`), and
[`vu1test`](measuring/pictures.md#the-vu1test-example) checks on a console that the two agree
bit for bit. More in [Architecture](ARCHITECTURE.md#the-vector-unit-vu1).

### VU0: what it can do, and what this engine does with it

VU0 can work in two ways:

- **Macro mode**: VU0 acts as part of the core (its *coprocessor 2*). The core's own
  program contains VU0 instructions, and they run as if they were the core's. Good for
  short pieces of maths in the middle of ordinary code: multiplying a matrix by a
  matrix or by a vector.
- **Micro mode**: VU0 runs a small program of its own from its 4 KB of micro memory,
  while the core does something else.

This engine uses VU0 in **macro mode**, in three places, on the console only: where a
child's place in the world is worked out from its parent's (every entity under another
that moved), for the bones of skinned meshes, and for meshes the core must cut at the
edge of the view. A game can call the same functions (`ps2_rt::vu0`) for its own maths;
on a PC and the web they do the ordinary maths with the same result. It was measured on
a console: each function runs 3 to 18 times faster than on the FPU, and a frame's work
is 12.8 % less in `puppet` and 4.3 % less in `rally`. Micro mode is not built.
[Vector maths on VU0](vu0.md) is the chapter.

VU0 wants its data in whole quadwords that start at a multiple of 16 bytes. A `Vec3`
(three floats, 12 bytes) does not fit that; a `Vec3A` or a `Vec4` (16 bytes) does. That
is why the engine changes the memory layout of Bevy's `Transform` (where its position,
rotation and scale lie), and why code that does a lot of maths, such as collision and
particles, is written with 16-byte types.

## DMA and the GIF: moving data without the CPU

**DMA** (direct memory access) is a helper that copies memory from one place to
another while the processor gets on with something else. The PS2's **DMA controller**
(DMAC) has ten *channels*, each wired to one destination: one to VU1, one to the
graphics chip, some to the I/O processor, and so on.

The core prepares data in main memory, tells a channel "send this many quadwords from
here", and goes back to work. A send can also be a **chain**: a list of tags, each
saying "send this block, then go to the next tag". That is how a frame's 3D batches go
out: one chain names each mesh's triangles where they already lie in memory, so they
are never copied by the core.

What is sent to the graphics chip is a **packet**: a *GIF tag* (one quadword that says
"what follows is so many register writes", or "so many bytes of picture") and then the
data. In this engine `ps2_gs::Packet` builds them. A rectangle on screen is a packet of
a few quadwords: "draw a sprite", "this colour", "this corner", "that corner".

The **GIF** (graphics interface) is the graphics chip's door on the Emotion Engine's
side. Three paths lead to it:

| Path | From | What travels on it | In this engine |
|---|---|---|---|
| **PATH1** | VU1, with its `XGKICK` instruction | Triangles a VU1 program has just finished | Every 3D mesh drawn by VU1 |
| **PATH2** | VIF1, the door in front of VU1, passing data straight through | Settings mixed into VU1's own stream | Not used |
| **PATH3** | DMA channel 2, from main memory | Packets the core wrote, and texture pictures | 2D (quads, sprites, text), texture uploads, triangles cut at the screen's edge |

The GIF takes turns between the three, so VU1 drawing a level and the core's packets
for the HUD do not trample on each other.

## The Graphics Synthesizer (GS)

The **GS** is the graphics chip. It is very good at one thing: filling pixels. It has
**4 MB of its own memory** (video memory), and the TV shows a picture that lies in it.

### What fits in 4 MB, worked out in bytes

A PAL picture in this engine is **640 × 512 pixels**, 4 bytes each (red, green, blue
and alpha):

```text
one picture         640 × 512 × 4 bytes = 1,310,720 bytes = 1,280 KB
two pictures        2 × 1,280 KB         = 2,560 KB
```

Why two? One is on the TV while the other is being drawn: the player never sees a
half-drawn picture. At the vertical blank the two swap roles (*double buffering*).

A 3D game also needs a **depth buffer**: for every pixel, how far away the thing drawn
there is, so that a wall in front hides a car behind it, whatever order they were drawn
in. This engine stores depth in 2 bytes (16 bits) a pixel:

```text
depth buffer        640 × 512 × 2 bytes = 655,360 bytes = 640 KB
```

So, of the 4,096 KB:

| | 2D game | 3D game |
|---|---|---|
| Two pictures | 2,560 KB | 2,560 KB |
| Depth buffer | none | 640 KB |
| The engine's built-in font | 16 KB | 16 KB |
| **Left for your textures** | **1,520 KB** | **880 KB** |

In NTSC (640 × 448) the pictures are smaller: 1,840 KB and 1,280 KB are left. Every
build prints these figures for your game ([the build report](performance.md#the-build-report)).

And a texture (a picture wrapped onto a model or drawn as a sprite):

```text
256 × 256 in full colour, 4 bytes a pixel           = 256 KB
256 × 256 with a palette of 256 colours, 1 byte a pixel = 64 KB (+ 1 KB for the palette)
```

A *palette* is a list of 256 colours; each pixel stores only which of them it is. That
is why the build reduces pictures to 256 colours unless told otherwise: in a 3D game's
880 KB you fit three full-colour 256 × 256 textures, or thirteen with palettes. The GS
also has 16-colour palettes (half a byte a pixel); the engine uses full colour and 256
colours.

### What the GS can do

- Draw **points, lines, triangles** (alone, in strips and in fans) and **sprites**
  (rectangles that stand straight on the screen, which is all 2D needs).
- **Shade** a triangle with one colour, or blend smoothly between its corners' colours
  (*Gouraud shading*).
- **Texture** it, with perspective correction, the texture repeated or stretched;
  smoothed (bilinear) or blocky (nearest pixel). The engine uses nearest pixel only
  ([why](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).
- **Blend** a pixel with what is already there, by one fixed formula
  `((A − B) × C >> 7) + D`, which gives transparency, adding (glows) and subtracting
  (shade) ([Blend modes](effects/blend-modes.md)).
- **Fog**: mix each pixel with one fog colour by an amount given per corner
  ([Fog by distance](effects/fog.md)).
- **Test** each pixel's depth and its alpha, and skip it (cut-outs such as leaves).

It does all that very fast: Sony's own figure is about 2.4 billion pixels a second
without a texture, and 1.2 billion with one. A full PAL screen is 327,680 pixels.

### What the GS cannot do

- **No shaders.** On a PC a graphics card runs a small program for every corner and
  every pixel. The GS runs no programs: it has the fixed list above and nothing else.
  Moving corners into place is VU1's job; anything per pixel must be one of the fixed
  features.
- **No lighting per pixel.** Light is worked out per corner (on VU1), and the GS blends
  it across the triangle. That is why levels here have their light *baked* in Blender
  (painted into the corners' colours) and only moving things are lit while the game
  runs ([Light, shadows and sky](lighting.md)).
- **No large textures.** The chip's registers allow up to 1024 × 1024; this engine
  takes up to 512 × 512, and sides must be powers of two (32, 64, 128, ...). A picture
  of another size is padded to the next power of two ([Pictures](2d/pictures.md)).
- **Little memory.** 4 MB holds the pictures and only some hundreds of KB of
  textures at a time; there is no "the rest stays in RAM and is fetched when needed".
  Textures are loaded per level and freed together
  ([Architecture](ARCHITECTURE.md#video-memory)).

## The I/O processor (IOP) and the sound chip

The **IOP** is a second, smaller processor: a MIPS **R3000A** at 36.864 MHz with **2 MB**
of its own memory. It is in essence the processor of the first PlayStation, which is
how a PS2 plays PS1 discs (in PS1 mode it slows to that console's 33.8688 MHz). In PS2 games it runs the *drivers*: small programs (`.irx`
files) that talk to:

- the **controllers** and **memory cards**;
- the **DVD drive**;
- **USB** (a USB stick, for example);
- the **network adapter** (the engine's development link, ps2link, uses it);
- the **sound chip**.

The Emotion Engine and the IOP talk through **SIF**, a link made of DMA channels in
both directions. When your game reads a button, it reads what the controller driver on
the IOP last sent over. You never program the IOP in this engine: it runs PS2SDK's
ready-made drivers, loaded when the game starts (for sound, `audsrv.irx`, which the
build puts next to your program).

The **SPU2** is the sound chip: 48 voices and **2 MB** of sound memory. This engine uses
it simply: the Emotion Engine mixes all of a frame's sounds in software into one
stream (`ps2-audio`, the same mixer as on PC and web), and the SPU2 plays that stream
([Sound and music](audio.md)).

## The limits that shape every game

### 32 MB: code, data, everything

The engine divides the 32 MB like this
([Three platforms](PLATFORMS.md#what-is-the-same-everywhere)):

```text
1 MiB kernel + up to 4 MiB program + 1 MiB stack and margin + 26 MiB heap
```

- **The program** is the game's code and fixed data: your code, the engine, Bevy, the
  standard library, all compiled into one file. Its budget is **4,096 KiB**:
  `tools/elf-size.py` checks every console build and fails it if the program is
  larger.
- **The stack** (128 KiB) is where each function keeps its local variables while it
  runs. A function that calls itself too deeply runs out: the engine stops with "stack
  overflow" instead of corrupting memory.
- **The heap** (26 MiB) is everything made while the game runs: entities and
  components, meshes, scenes, sounds, `Vec`s and `String`s. The allocator refuses to go
  past 26 MiB, and the game stops with `OUT OF MEMORY: …`.

The PC and web builds have the same heap and stack limits, enforced in software, so you
find out about memory without a console ([Three platforms](PLATFORMS.md)).

### Why the size of the program matters here

On a PC nobody counts the size of a program. Here every byte of code is a byte less for
the game's data, and the 4 MiB limit is real. This engine's console programs are 1.6 to
3.4 MB:

| Program | RAM it takes on the console |
|---|---|
| `quads`, the smallest game with the plugin | 1,633 KiB |
| `rally`, a 3D racing game with a level from Blender | 2,111 KiB |
| `gleamway`, a whole small game | 3,400 KiB |

(The figures are the [changelog](../CHANGELOG.md)'s for version 0.11.0, the last time
the three were recorded together; a game grows a little with every feature it uses.)
More than half of `quads` is Bevy and what it is built on: about 917 KiB of it, by the
count in [Program size](inside/program-size.md). That is why the engine goes to some
trouble to keep what a game does not use out of its program
([what a game pays for what it does not use](performance.md#what-a-game-pays-for-what-it-does-not-use)):
four parts of Bevy that a console game never calls are left out, which made these
programs a quarter smaller than they were.

### A frame is 20 or 16.7 milliseconds

| TV standard | Pictures a second | Time for one frame | Core cycles in it |
|---|---|---|---|
| PAL (Europe) | 50 | 20 ms | about 5.9 million |
| NTSC (America, Japan) | 60 | 16.7 ms | about 4.9 million |

Everything in [One frame, start to finish](#one-frame-start-to-finish) has to fit in
that. What fits, measured on a console (SCPH-70004, PAL;
[Performance](performance.md#what-things-cost) has the full table):

| What | Time a frame | Share of 20 ms |
|---|---|---|
| An empty Bevy frame | 0.3 ms | 1.5% |
| 5,000 entities moved by one system | 1.1 ms | 6% |
| 502 coloured rectangles, three systems, drawing | 2.8 ms | 14% |
| 900 lit triangles on VU1 | 2.5 ms | 13% |
| `rally`: about 1,060 triangles in 105 meshes, four cars, sound | 6.6 ms | 33% |

And one figure worked out, not measured: VU1's 70 cycles a triangle allow at most
about 84,000 triangles in 20 ms. A real game draws far fewer, because the core, the
DMA and the graphics chip all have their own work, and filling large triangles takes
the GS time too.

### Summary: what all this means for your game

| The machine has | So in this engine |
|---|---|
| A 295 MHz core | Keep per-entity work small; measure on a console with `FrameStats` |
| An FPU without `f64` or NaN | Use `f32`; do not rely on exact float equality between platforms |
| VU1 for vertices | Join small static meshes into larger ones; fewer meshes, not only fewer triangles |
| VU0 for four floats at once | Nothing to do: the engine's matrix maths uses it already. Use 16-byte types (`Vec3A`) for heavy maths of your own |
| No shaders, no light per pixel | Bake the level's light in Blender; light only what moves |
| 4 MB of video memory | Textures with 256 colours, at most 512 × 512, loaded per level |
| 32 MB of RAM, 4 MiB for code | Watch the build's size line; leave out what you do not use |
| 50 or 60 frames a second | Move by `time.delta_secs()`, so the game runs at the same speed on both |

## Where these figures come from

Everything here is from open sources, never from Sony's development kit:

- **The repository itself**: the clock (`ps2_rt::time::CYCLES_PER_SECOND`), the memory
  budgets (`crates/ps2-rt/src/heap.rs`, `tools/elf-size.py`), VU1's memory and batch
  size (`crates/ps2-gs/src/vu1.rs`), what VU0 does (`crates/ps2-rt/src/vu0.rs`,
  [Vector maths on VU0](vu0.md)), the video memory layout
  (`crates/ps2-gs/src/display.rs`), the FPU's compares (`tools/r5900-fixup.py`), and
  every time marked as measured ([changelog](../CHANGELOG.md),
  [performance](performance.md)).
- **[ps2tek](https://psi-rockin.github.io/ps2tek/)**, the open technical reference of
  the PS2's hardware: the clocks of the core, the bus and the IOP, the sizes of main
  memory, the caches, the scratchpad and the vector units' memories, main memory's delay
  (about 40 cycles), the DMA channels, the three GIF paths, the GS's video memory,
  formats, features and largest texture (1024 × 1024), the FPU's compares and missing
  NaN, and the textured fill rate (1.2 billion pixels a second).
- **[PS2SDK](https://github.com/ps2dev/ps2sdk)**, the open development kit the engine
  links with: the IOP's drivers and the kernel calls.
- **[PCSX2](https://github.com/PCSX2/pcsx2)**, the open-source PS2 emulator, whose
  source shows how the FPU clamps instead of producing infinity and NaN, and names the
  core's and the IOP's clocks (294.912 and 36.864 MHz, in `pcsx2/Common.h`).
- **[Wikipedia's PS2 technical specifications](https://en.wikipedia.org/wiki/PlayStation_2_technical_specifications)**,
  used only where the open references above say nothing: the GS's clock (147.456 MHz),
  the untextured fill rate (2.4 billion pixels a second), the IOP's model (R3000A) and
  the SPU2's 48 voices (ps2tek shows the two halves of 24). The fill rates are Sony's
  own claims, not something measured or read from hardware documentation.

## Where to go next

- [Rust in brief](rust-in-brief.md): the language the games are written in, only as much
  as you need.
- [Bevy in brief](bevy-in-brief.md): entities, components and systems, with one tiny game.
- [Getting started](getting-started.md): install the tools and run a game.
- [Bevy on the PS2](bevy-on-ps2.md): what it took to make Bevy run on this machine.
- [Three platforms](PLATFORMS.md): how a PC and a browser keep this machine's limits.
- [Performance](performance.md): the frame budget in practice, and
  [Optimising for the console](optimise/README.md): what to do when a frame is too long.
