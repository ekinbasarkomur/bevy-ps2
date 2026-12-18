# One game, three platforms, six modes

A game written with bevy-ps2 builds for the **PS2**, a **PC** and the **web**, each in
**debug** and **release**:

```sh
./x ps2 quads            ./x ps2 quads --release
./x pc  quads            ./x pc  quads --release
./x web quads            ./x web quads --release
```

Add `--run` to start it or `--test` to run it as a test (same pass/fail protocol everywhere).
`--run` on a PC opens a window; `--test` never does.

The PC and web versions exist so you can develop without a console on your desk. That only
helps if they are no more forgiving than the console, so the rule is:

> **If it runs on the PC or the web, it runs on the PS2.**

## What is the same everywhere

| Rule | PS2 | PC and web |
|---|---|---|
| **Game code** | one `no_std` library, no platform-specific code | the same library, unchanged |
| **Heap** | 26 MiB (`ps2_rt::heap::LIMIT`), enforced by the allocator | the same number, the same allocator check, the same failure |
| **Stack** | 128 KiB (PS2SDK) | 128 KiB on the web; 256 KiB on a 64-bit PC, where pointers are twice the size |
| **Video memory** | 4 MB in the graphics chip; two screen buffers leave about 1.5 MB for textures (0.9 MB in a 3D game, whose depth buffer takes 640 KB) | 4 MB in the software model of the chip, separate from the heap; the same allocator, the same panic when it is full |
| **Drawing** | packets to the graphics chip | the same packets to the software model; anything the model does not implement panics instead of being ignored |
| **Frame rate** | 50 Hz (PAL) or 60 Hz (NTSC), one update per vertical blank | the same; PAL by default, `PS2_REGION=ntsc` on a PC |
| **Game clock** | CPU cycle counter | advances exactly one TV frame per frame, however fast the machine is |
| **Sound** | mixed in software, played by the sound chip | the same mixer and samples; played by the browser, or by the PC's sound device when the game runs in a window (and written to a WAV file if asked) |
| **Controller** | ports 1 and 2 | keyboard (web and the PC's window) or gamepad (web; a second gamepad is port 2), presented through the same API with the same button set |
| **Debug mode** | overflow checks, debug assertions, light optimisation | the same profile |
| **Tests** | `PS2TEST status=N` over ps2link | the same line on stdout / the browser console |

The memory budget of a PS2's 32 MiB:

```text
1 MiB kernel + up to 4 MiB program + 1 MiB stack and margin + 26 MiB heap
```

`./x ps2` fails the build if the program is over its 4 MiB; the allocator enforces the 26 MiB
on all platforms.

On a PC and on the web the limit can be raised on purpose, to try things a PS2 could not
hold: `PS2_RAM_MB=64 ./x pc game --run`, or `?ram=64` in the page's address. The number is
the pretended machine's whole RAM in megabytes; the heap gets all of it but the 6 MiB above.
The default is a PS2's 32, a run with anything else prints a line saying so, and what fits
then says nothing about the console. Video memory stays at 4 MB either way.

## What is not the same, and cannot be promised

- **Speed.** A PC is far faster than a 294 MHz PS2. A game can hold 50 Hz on a PC and miss it
  on the console. `FrameStats::work_micros` is only meaningful on the PS2; measure there.
- **Float results.** The PS2's FPU is not IEEE 754: results can differ in the last bit, and
  overflow or division by zero clamp instead of producing infinity or NaN. Game logic that
  depends on exact float equality across platforms can diverge. 3D positions go through
  float maths too: the `cubes` example comes out identical on all platforms, but another
  scene could differ by a pixel along an edge.
- **Pointer size on a PC.** A 64-bit PC stores pointers and `usize` in 8 bytes, the PS2 in 4.
  The same data therefore takes *more* heap on a PC, so the PC is stricter than the console,
  never more lenient. The web build has 4-byte pointers like the PS2 and is the closer match.
- **Textured triangles.** The software chip draws rectangles and sprites exactly as the console
  does, including textured, enlarged, tinted and half-transparent ones, and colour-shaded
  (Gouraud) triangles too: their checksums are identical. Textured triangles cover exactly
  the same pixels and pick their texels with the console's own arithmetic, measured on a
  console: the 32 pictures of `examples/texels` come out identical. Two things are left:
  the last bit of a texture gradient is wrong in about one triangle in twenty, and depth
  across a triangle has not been measured against a console yet. Examples with textured meshes
  therefore have tolerant checks and no reference checksum.
- **Files.** `host:` works everywhere for reading: over the network on a console, from the run
  folder on a PC, and on the web for the files in the example's `assets/` folder, which the
  page loads before the game starts. Writing works on the console and the PC only. Memory
  card, USB and disc paths exist on the console only and report an error elsewhere.
- **A PC's window.** The window is a TV and a controller, not a console. The game in it
  is the same one the tests run, frame for frame and pixel for pixel, but: it is as fast
  as the PC, not the console; the keyboard has no sticks, and a gamepad is not read
  there; there is no memory card, saves go to a folder; and a second or two of sound may
  stutter if the machine is busy, where a console would drop a frame instead. What the
  window and the sound device need of the PC's memory is not counted as the game's.
- **Programs with their own endless loop.** A web page cannot block, so on the web only games
  built on `Ps2Plugin` (or programs that run to completion) work. They all work on PC and PS2.

So the promise is about *correctness and limits*, not timing: a game that stays inside the
rules on the PC or web does not run out of memory, stack or video memory on the console and
draws the same rectangles. Whether it is fast enough is something only the console can say,
which is why every milestone is still tested there.

## Seeing the picture

- **Web:** `./x web quads --run`, then open `http://<machine>:8000/?game=quads`. Arrows or
  WASD are the d-pad, Z X C V are ✕ ○ □ △, Enter is START; a gamepad works too.
- **PC:** `./x pc quads --run` opens a window: the picture at a TV's 4:3 shape (resize it
  as you like; the picture keeps its shape between black bars), the same keys as the web
  page, sound from the speakers, Escape to quit. On macOS and Linux; on Linux it needs
  the system packages listed in [Getting started](getting-started.md#what-you-need).
  Without a display, `PS2_DUMP=frame.ppm` writes the current picture to a file every frame.
- **PS2:** the TV.

The keys and buttons in full are in [Input](input.md); how tests are run on each platform
is in [Testing a game](testing.md); the budgets in practice are in
[Performance](performance.md). Back to the [index](README.md).
