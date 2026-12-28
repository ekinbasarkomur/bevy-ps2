# 4. One game, three platforms

Part of [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md). Previous chapter:
[Drawing without a graphics API](drawing.md). Next: [Program size](program-size.md).

**The problem.** Building for the console and starting the program on it takes a
minute or two, needs the console on the network, and tells you little when something
goes wrong. Most people who try the engine have no PS2 on their desk at all. And a
test that runs only on a console cannot run in CI.

**What was done** (0.5.0). The same game builds for three platforms, each in a debug
and a release version:

```sh
./x ps2 quads            ./x ps2 quads --release
./x pc  quads            ./x pc  quads --release
./x web quads            ./x web quads --release
```

The game's code is the same `no_std` library on all three, unchanged. What differs is
only the bottom of the stack ([Architecture](../ARCHITECTURE.md#layers)):

```text
ps2-gs → ps2-softgs  the same packets, run by a software model of the graphics chip
ps2-rt → std         the same heap and stack limits, enforced in software
ps2-pad → host       keyboard or gamepad through the same API
```

The rule that makes this useful is in [Three platforms](../PLATFORMS.md):

> **If it runs on the PC or the web, it runs on the PS2.**

That only holds if the PC and the web are never *more forgiving* than the console. The
rest of this chapter is how.

## 1. The same limits

| Limit | On the console | On a PC and the web |
|---|---|---|
| Heap | 26 MiB | The same number, checked by the same allocator, failing with the same message |
| Stack | 128 KiB | 128 KiB on the web; 256 KiB on a 64-bit PC, whose pointers are twice the size |
| Video memory | 4 MB in the GS | 4 MB in the software model, with the same placement of blocks, so two textures that would overlap on the console overlap on a PC too |
| Frame rate | 50 or 60 Hz | The same: one update per TV frame, the clock moved by one TV frame |

An example of a difference in the strict direction: a 64-bit PC stores a pointer in 8
bytes and the PS2 in 4, so the same data takes *more* heap on the PC. The PC fails
first, never the console. The web build has 4-byte pointers like the PS2 and is the
closer match.

## 2. A software GS

**The problem.** On a PC there is no GS to send packets to. Drawing them with the PC's
own graphics would give a picture that *looks* the same but is not the same pixels, and
a mistake in a packet (a wrong register, a missing end-of-packet mark) would go
unnoticed until a console.

**What was done.** [`ps2-softgs`](../../crates/ps2-softgs/src/lib.rs) is a model of the
GS in software: it takes the very packets `ps2-gs` builds and runs them into 4 MB of
memory, register by register. And it is strict: **anything it does not model panics**
instead of being ignored, and it refuses what the real chip would get wrong (a packet
without its end mark, a triangle more than 2047 pixels across).

**What was found.** A model written from documentation is not enough: the chip has
habits no document describes. Each was found by drawing on the console, reading the
picture back, and comparing:

- The bottom edge of a triangle is not drawn (0.5.0).
- An enlarged sprite steps through its texture with a truncated fixed-point increment:
  16 texels drawn over 96 pixels change at pixels 25, 49 and 73, not at 24, 48 and 72
  (0.6.0, **measured on a console**). The model does the same.
- The colours across a colour-shaded triangle were measured from 52 pictures read back
  from a console, and the model reproduces them byte for byte.
- Textured triangles pick their texels with the console's own arithmetic: the 32
  pictures of `examples/texels` come out identical.

**How it draws a triangle** (since 0.13). It used to ask of every pixel in the box round a triangle
whether it is inside. Now it works out for each row of pixels where the triangle begins and ends, and
goes along that stretch. The depth is moved on from pixel to pixel, and the colour is worked out only
for a pixel that is not hidden. A frame of an action game took a Mac 10.4 ms before and 5.6 after. The
video memory is the same to the last bit: a test draws two thousand primitives of every kind and
compares them with what the version before gave.

On the web the same model runs, compiled to WebAssembly; a page shows the picture and
calls the game once per TV frame (`ps2_frame`, [chapter 2](bevy-on-the-console.md#the-runner)).

## 3. The test protocol: `PS2TEST`

**The problem.** A test has to run the same way on a console, a PC and in a browser,
and give a pass or a fail that a script can read.

**What was done** (0.1.0). A test program prints one line when it is done:

```text
PS2TEST status=N
```

N is the number of failed checks; 0 is a pass. Three runners, `tools/ps2-test` (the
console, over the network), `tools/pc-test` and `tools/web-test.mjs` (Node), show the
program's output, stop at that line and exit with N. A panic is 101 on the console and
the web; on a PC the program aborts without the line, and the runner says 124, as for a
hang. A CPU fault on the console is 102 ([Testing a game](../testing.md#the-protocol)).

A check is one line of the game's own code ([Testing a game](../testing.md#checking-the-picture)):

```rust
let snap = Snapshot::take(&display.screen);
t.check("the sky is at the top", snap.pixel(6, 6) == SKY.pixel());
println!("framebuffer crc32 = {:#010x}", snap.crc32());
```

`Snapshot::take` reads the picture back from video memory: from the GS on a console,
from the model on a PC and the web.

## 4. Why a checksum is the same everywhere

A **checksum** (here a CRC-32) is one number worked out from every byte of the
picture: change one pixel and it changes. If the console's picture and the PC's have
the same checksum, they are the same picture, bit for bit.

These examples carry a checksum taken on a console, and pass only if they draw it, on
all three platforms:

| Example | What it draws | Checksum (PAL) |
|---|---|---|
| `triangle` | A colour-shaded triangle and a rectangle | `0x22115fbb` |
| `quads` | 500 bouncing rectangles, through Bevy | `0x3d83e41d` |
| `sprites` | Textured, tinted, half-transparent sprites and text | `0x8ed348e4` |
| `pictures` | Pictures loaded from files | `0xdd665415` |
| `cubes` | Flat-shaded 3D cubes with a depth buffer | `0x97fc3c44` |

Why this works, step by step:

1. **The same game code** runs on all three, from the same source.
2. **The same packets.** Everything a frame draws is turned into register writes by the
   same Rust code. Positions on screen are whole numbers (sixteenths of a pixel) by the
   time they are in a packet.
3. **The same drawing.** The model draws those packets with the console's own measured
   arithmetic, not with "something close".
4. **The same time.** A test checks at a fixed frame, and on a PC and the web the clock
   moves one TV frame per frame, however fast the machine is.

Where the floats before step 2 come out differently in the last bit
([chapter 1](rust-on-the-r5900.md#5-floats-an-fpu-that-is-not-quite-standard)), a corner
can land a sixteenth of a pixel away and an edge can differ by a pixel. `cubes` comes
out identical everywhere; another 3D scene might not, which is why examples with
textured meshes check a few pixels with a tolerance instead. This is a different
question from whether the console's two processors agree with each other:
[Two comparisons that are easy to mix up](../vu0.md#two-comparisons-that-are-easy-to-mix-up)
sets the two side by side.

**An example of step 4 going wrong**, measured on a PC: `examples/scene` printed three
different checksums in three runs (`0x099d2a46`, `0x14a38d53`, `0x080d1258`), because
Bevy's `Time` reads a clock inside the frame, and the moment it reads depends on the
machine. With `Clock::Frame`, which steps the clock by exactly one TV frame, it printed
`0xe44edf72` three times out of three ([Display options](../display.md)).

## 5. What is not exact yet

From [Three platforms](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised),
honestly:

- **Textured triangles**: the last bit of a texture gradient is wrong in about one
  triangle in twenty, and depth across a triangle has not been measured against a
  console. Examples with textured meshes have tolerant checks and no reference
  checksum.
- **Fog** is drawn by the model with arithmetic from the chip's public documentation, **not
  measured on a console yet**. The pictures with fog (`fog`, `mist`) did **not** come out the
  same there, by a few steps of colour. The measuring program for it is not written. (Additive
  and subtractive blending began the same way. `examples/blends` measured them on a console on
  28 December 2026, and the documentation was right for every value.)
- **Speed** is never the same. A PC is far faster; `FrameStats::work_micros` means
  something only on a console.

## 6. Who runs what

| Where | What runs | By whom |
|---|---|---|
| PC | Every example's checks, under the console's limits | CI, on every push to `develop` or `main` and every pull request into them |
| Web | The same checks in WebAssembly under Node | CI |
| PS2 build | Every example compiled and linked for the console, its instructions checked, its size checked. Nothing is run | CI |
| A real PS2 | Every example's checks, with the exact picture comparisons | By hand, before a release |

No emulator is part of this: the real console is the reference, and the software model
is measured against it, not against an emulator ([Testing](../testing.md#why-there-is-no-emulator-job)).
A version is released only after its console run.

The [last chapter](program-size.md) is about a limit only the console has: the size of
the program.
