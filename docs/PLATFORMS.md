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
| **Video memory** | 4 MB in the graphics chip; two screen buffers leave about 1.5 MB for textures (0.9 MB in a 3D game, whose depth buffer takes 640 KB) | 4 MB in the software model of the chip, separate from the heap; the same allocator, the same panic when it is full (more only when asked for: see below) |
| **Drawing** | packets to the graphics chip | the same packets to the software model; anything the model does not implement panics instead of being ignored |
| **Frame rate** | 50 Hz (PAL) or 60 Hz (NTSC), one update per vertical blank; the console's own standard unless the game chooses ([Display options](display.md)) | the same; PAL by default, `PS2_REGION=ntsc` on a PC; a game's own choice wins |
| **Game clock** | CPU cycle counter; with `Clock::Frame`, one TV frame per update | advances exactly one TV frame per frame, however fast the machine is; with `Clock::Frame` to the nanosecond, so a run repeats exactly |
| **Picture shape** | 4:3, or drawn for a TV set to 16:9 (`Aspect::Wide`): the same frame buffer | the same frame buffer; the window and the page show it at the shape the game draws for |
| **Sound** | mixed in software, played by the sound chip | the same mixer and samples; played by the browser, or by the PC's sound device when the game runs in a window (and written to a WAV file if asked) |
| **Controller** | ports 1 and 2 | keyboard and mouse imitating the controller (web and the PC's window) or gamepad (web; a second gamepad is port 2), presented through the same API with the same buttons and sticks |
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
then says nothing about the console. Video memory is set on its own (next section).

### More video memory than a PS2 has, for experiments

The same can be done with video memory: `PS2_VRAM_MB=8 ./x pc game --run`, or `?vram=8` in
the page's address. The number is all of video memory in whole megabytes, from 4 (a PS2's,
the default) to 64. The program prints

```text
Video memory set to 8 MB (a PS2 has 4): what fits now may not fit on the console
```

when it starts, `Display::free_texture_kb()` reports the larger space and
`Display::video_memory_kb()` the size in force. Anything outside 4 to 64, or not a number,
is refused with a line that says so, and the program runs with 4 MB. The extra memory is
not taken from the game's heap.

This is for trying things out while you develop: a level before its textures have been cut
down, say. **It is not a console, and not one that could exist.** The graphics chip's
registers name a texture's place in 14 bits of 256-byte blocks, and a screen or depth
buffer's in 9 bits of 8 KB pages: 4 MB exactly, both, with no bit to spare. 4 MB is
therefore the most a real chip's registers can address. Past that, the software model
reads the rest of a texture's address from bits that a console ignores (the unused top of
a register write in a packet). So:

- with 4 MB, the default, nothing differs from before: the same packets, the same picture;
- the screen buffers and the depth buffer stay inside the first 4 MB, where they are on a
  console, and textures fill the rest of it first; only a texture that no longer fits
  there goes past 4 MB. With more than 4 MB the depth buffer's 640 KB are kept free from
  the start, also in a 2D game;
- a texture lies wholly in the first 4 MB or wholly past them, so the last free piece
  of the first 4 MB can stay unused while a large texture goes past it;
- the console build ignores all of this: it has the chip's 4 MB.

The 64 MB are no hardware number either: room enough for experiments, and small enough
for a browser.

### A game's own sizes

So that you need not type them each time, a game can name both sizes in its `Cargo.toml`:

```toml
[package.metadata.ps2]
ram_mb = 64     # a PS2 has 32
vram_mb = 8     # a PS2 has 4
```

`./x pc game --run` and `--test` then start it with those (as `PS2_RAM_MB` and
`PS2_VRAM_MB`; a variable already set in the environment wins, so `PS2_VRAM_MB=4 ./x pc
game --test` is a PS2's again). `./x web` writes them to `<game>.memory.json` beside the
program: the page starts the game with them unless its address says `?ram=` or `?vram=`,
and `./x web game --test` uses them too, unless the environment names others. `./x ps2`
ignores them and says so in one line: the console has 32 MB and 4 MB. `examples/bigvram`
is set up this way and checks itself with 8 MB and with 4.

None of this has been near a console, by its nature; what was checked on PC and web is that
a build with nothing set is unchanged.

### Regions, the clock and wide screen

A game can choose its TV standard, its clock and the shape of its picture with
[`DisplaySettings`](reference.md#displaysettings); [Display options](display.md) is the
guide. None of it has been run on a console yet. In short:

- **Regions.** PAL is 640x512 at 50 Hz, NTSC 640x448 at 60 Hz. Left open, the console's
  own (PC and web: PAL; `PS2_REGION=ntsc` on a PC). Chosen by the game, the same on
  every platform.
- **The clock.** `Clock::Real`, the default: real time on the console; on a PC and the
  web one TV frame per update, read at a moment that depends on the machine, so the
  last digits of `delta_secs()` differ from run to run. `Clock::Frame`: exactly one TV
  frame per update on all three, the same numbers in every run; a late frame on the
  console slows the game instead of making it jump. `PS2_CLOCK=frame` tries it on a PC
  without changing the game.
- **Wide screen.** `Aspect::Wide` draws for a TV set to 16:9: the same 640-wide frame
  buffer, a 3D camera that sees a third more to the sides, 2D unchanged (and so shown a
  third wider). The PC's window opens at 16:9 and the web page's canvas takes that
  shape; a page from before this (no `ps2_frame_wide` export read) shows the same
  picture at 4:3. `PS2_ASPECT=wide` tries it on a PC.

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
- **Blend modes.** Ordinary transparency is drawn by the software chip exactly as the
  console draws it (measured). The other two modes, `Blend::Add` and `Blend::Subtract`,
  are drawn with arithmetic taken **from the chip's public documentation, not measured
  on a console**: the formula `((A - B) * C >> 7) + D`, the rounding of its product,
  and where a result above 255 or below 0 stops. A glow can therefore differ by a
  step between a PC and a console until `examples/blends` has been run on a console
  ([what is not confirmed](effects/blend-modes.md#what-is-not-confirmed)). A game that uses
  neither mode is not affected.
- **Smooth (bilinear) textures are not offered**, on any platform. The software chip
  holds a candidate for them that was **not measured on a console** and that nothing
  in the engine turns on; `examples/bilin` is the measurement it waits for.
- **Files.** `host:` works everywhere for reading: over the network on a console, from the run
  folder on a PC, and on the web for the files in the example's `assets/` folder, which the
  page loads before the game starts. Writing works on the console and the PC only. Memory
  card, USB and disc paths exist on the console only and report an error elsewhere.
- **A PC's window.** The window is a TV and a controller, not a console. The game in it
  is the same one the tests run, frame for frame and pixel for pixel, but: it is as fast
  as the PC, not the console; the keyboard and mouse stand in for the controller (the
  mouse stops turning the right stick at the screen's edge), and a gamepad is not read
  there; a game that plays by itself in its test waits for the player (F1 lets it play); there is no memory card, saves go to a folder; and a second or two of sound may
  stutter if the machine is busy, where a console would drop a frame instead. What the
  window and the sound device need of the PC's memory is not counted as the game's.
- **Programs with their own endless loop.** A web page cannot block, so on the web only games
  built on `Ps2Plugin` (or programs that run to completion) work. They all work on PC and PS2.

So the promise is about *correctness and limits*, not timing: a game that stays inside the
rules on the PC or web does not run out of memory, stack or video memory on the console and
draws the same rectangles. Whether it is fast enough is something only the console can say,
which is why every milestone is still tested there.

## Seeing the picture

- **Web:** `./x web quads --run`, then open `http://<machine>:8000/?game=quads`. W A S D
  are the left stick, the mouse the right stick, the arrows the d-pad, Space is ✕,
  Enter is START ([all of them](input.md#keyboard-and-mouse)); a gamepad works too.
- **PC:** `./x pc quads --run` opens a window: the picture at a TV's 4:3 shape, or 16:9 for a game that draws for a
  wide TV (resize it
  as you like; the picture keeps its shape between black bars), the same keys and mouse as the
  web page, sound from the speakers, Escape to give the mouse back and again to quit. On macOS and Linux; on Linux it needs
  the system packages listed in [Getting started](getting-started.md#what-you-need).
  Without a display, `PS2_DUMP=frame.ppm` writes the current picture to a file every frame.
- **PS2:** the TV.

The keys and buttons in full are in [Input](input.md); how tests are run on each platform
is in [Testing a game](testing.md); the budgets in practice are in
[Performance](performance.md). Back to the [index](README.md).

## The features of this chapter, one by one

### A window on the PC build

#### What it is

`./x pc <game> --run` opens a window that stands in for the TV and the controller: the
picture at a TV's shape, the game's sound from the speakers, and the keyboard and mouse
as the controller in port 1. The game in it is the same one the tests run, frame for
frame and pixel for pixel.

#### Turn it on

Run with `--run`: it builds the game with the `window` cargo feature of `bevy_ps2`, which
`--test` and a plain build leave out. Only games built on `Ps2Plugin` get a window by
themselves; a program without the plugin calls `bevy_ps2::desktop::install()` from its PC
`main`.

#### Smallest example

```sh
./x pc rally --run
PS2_DUMP=frame.ppm ./x pc quads --run      # without a display: the picture to a file
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| W A S D, the mouse | | The left stick, the right stick (click in the window first) |
| Arrow keys, Space, Enter | | The d-pad, ✕, START; the full table is printed when the window opens |
| Escape | | Gives the mouse back; again, closes the window |
| F1 | | The game starts again playing by itself, as its test does |
| `PS2_WINDOW_FRAMES` | not set | Closes the window after that many frames |
| `PS2_DUMP`, `PS2_DUMP_FRAME` | not set | Writes each frame's picture, or one frame's, to a `.ppm` file |
| `PS2_AUDIO_DUMP` | not set | Writes the game's sound to a `.wav` file |
| `PS2_ASPECT=wide` | the game's | A 16:9 window |

#### Blender properties

None: this is set in code.

#### Example program

- [`rally`](examples/rally.md): the game the guide opens in a window first.
- [`gamepad`](input.md#the-gamepad-example): a program without the plugin that calls
  `bevy_ps2::desktop::install()` itself.

Every example built on the plugin opens in a window with `--run`.

#### Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

#### Cost and limits

- Console status: not for the console. The `window` feature's code is for PC builds
  only; it costs nothing on a console or the web.
- On macOS and Linux; on Linux it needs a few system packages. Tests run without it.
- It is as fast as the PC, not the console: it says nothing about speed.
- A gamepad is not read in the window yet. The window cannot hold the pointer, so the
  mouse stops turning the stick at the screen's edge.
- There is no memory card: saves go to a folder.
- Without a display the game runs on, with one line saying that there is no window.

#### Guide and reference

- Guide: [Getting started: First run: a PC](getting-started.md#first-run-a-pc),
  [Three platforms: Seeing the picture](#seeing-the-picture),
  [Input: Keyboard and mouse](input.md#keyboard-and-mouse)
- Reference: [`Ps2Plugin`](reference.md#ps2plugin),
  [Settings: environment variables](settings.md#3-environment-variables)
- Related features: [Keyboard and mouse as the controller](input.md#keyboard-and-mouse-as-the-controller),
  [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves),
  [More memory than a PS2 has](#more-memory-than-a-ps2-has)

### More memory than a PS2 has

#### What it is

A PC or web build keeps a PlayStation 2's limits: 32 MB of memory and 4 MB of video
memory. For experiments while developing (a level before its textures have been cut
down, say) both can be raised on purpose. It is not a console, and what fits then says
nothing about one.

#### Turn it on

Set an environment variable on a PC, an option in the page's address on the web, or a key
in the game's `Cargo.toml`. It is off by default, and the console build ignores all of it.

#### Smallest example

```sh
PS2_RAM_MB=64 PS2_VRAM_MB=8 ./x pc game --run     # or ?ram=64&vram=8 in the page's address
```

```toml
[package.metadata.ps2]
ram_mb = 64     # a PS2 has 32
vram_mb = 8     # a PS2 has 4
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `PS2_RAM_MB` (PC), `?ram=` (web) | 32, or the game's `ram_mb` | The pretended machine's whole memory in megabytes, 32 to 1024 |
| `PS2_VRAM_MB` (PC), `?vram=` (web) | 4, or the game's `vram_mb` | All of video memory in whole megabytes, 4 to 64 |
| `ram_mb`, `vram_mb` in `Cargo.toml` | 32, 4 | The game's own sizes; a variable or an address option wins |
| `Display::video_memory_kb()` | 4096 | The size in force |
| `Display::free_texture_kb()` | | Reports the larger space |

A run with anything but a PS2's sizes prints a line saying so, for example
`Video memory set to 8 MB (a PS2 has 4): what fits now may not fit on the console`.

#### Blender properties

None: this is set in code.

#### Example program

- [`bigvram`](measuring.md#the-bigvram-example): seventeen textures, over 4 MB of them, with 8 MB;
  three with a PS2's 4 MB. It runs both ways and says which.

#### Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

#### Cost and limits

- Console status: not for the console, by its nature: there it is always 32 MB and
  4 MB, and `./x ps2` says so in one line. What was checked on a PC and the web is that
  a build with nothing set is unchanged.
- A game that sets `ram_mb` or `vram_mb` no longer proves that it fits a console.
- 4 MB is the most a real graphics chip's registers can address; past that the software
  model reads the rest of a texture's address from bits a console ignores.
- A value outside the range, or not a number, is refused with a line that says so.
- The extra video memory is not taken from the game's heap.

#### Guide and reference

- Guide: [Three platforms: More video memory than a PS2 has](#more-video-memory-than-a-ps2-has-for-experiments),
  [a game's own sizes](#a-games-own-sizes)
- Reference: [`Display`](reference.md#display),
  [Settings: keys in a game's `Cargo.toml`](settings.md#2-keys-in-a-games-cargotoml),
  [environment variables](settings.md#3-environment-variables)
- Related features: [A window on the PC build](#a-window-on-the-pc-build),
  [Crash screens](troubleshooting.md#crash-screens)
