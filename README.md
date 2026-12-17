# bevy-ps2

**Rust and [Bevy](https://bevyengine.org) on a real PlayStation 2.**

Write a game once in `no_std` Rust with Bevy and run it on the console, on a PC and in a
browser, in debug or release. The PC and web builds enforce the PS2's limits (same heap,
stack, video memory and frame rate), so what runs there runs on the console. Scenes built
in Blender load with two calls: see [From Blender to the PS2](docs/BLENDER.md).

![Pebble Rally, a 3D racing game, running on a PS2](docs/images/rally.jpg)

*Pebble Rally (`examples/rally`), captured from a PS2's video output: a small racing game
written with this project. The same code runs on a PC and in a browser.*

> **This project is vibe coded.** It is written by an AI coding agent (Claude) working with a
> human who sets the direction, reviews the results and owns the console. Nothing is taken on
> trust: every feature has a test that runs on a real PS2, and rendering is checked pixel for
> pixel. Read the code with that in mind, and expect rough edges.

## Status

Version 0.9.0. Everything in the left column is verified on an SCPH-70004 (PAL slim).

| Works on the console | Not yet |
|---|---|
| Bevy app with `Ps2Plugin`: runner, `Time`, `Gamepad`, quads, sprites, text | A window on the PC build |
| **Blender scenes** (glTF): objects, parents, materials, textures, camera, sun, animations, bones | A screen for hardware faults (panics have one) |
| 3D: camera, lit meshes (flat, smooth, textured), depth buffer, clipping; vertex work on VU1 | See-through meshes on VU1 |
| Materials: cut-out and see-through alpha, repeating textures, double-sided, unlit, vertex colours | Starting without a loader (ps2link or OPL) |
| Sound: mixer with 8 voices, generated tones and WAV files; music played from a file | Saves on the web build |
| Saves on the memory card, in the game's own folder with an icon | |
| The same game on PS2, PC and web, debug and release, under the same limits | Bit-exact shaded triangles off-console |
| Bevy `App` + ECS: 5000 entities updated in 1.1 ms; parents and `GlobalTransform` | |
| Textures with transparency, 32-bit or 8-bit palette (picked automatically), a built-in font | |
| Images loaded from QOI files (`host:`, USB, disc, or built in) | |
| `no_std` Rust with `alloc`, linked against PS2SDK | |
| Models (OBJ), pictures (QOI) and sounds (WAV) loaded by name; bootable disc images | |
| `println!`, panics, heap, hardware `f32`, atomics | |
| 2D drawing with double buffering | |
| Controllers: buttons and analog sticks | |
| Files: `host:`, memory card, USB, ROM | |
| Automated console tests with exact pixel checks | |

### Bevy on the PS2, measured

`examples/ecs-bench` on the console (294 MHz CPU, 32 MB RAM):

| Measurement | Result |
|---|---|
| Empty `App::update()` | 297 µs per frame |
| 1000 entities, one movement system | 504 µs per frame |
| 5000 entities, one movement system | 1137 µs per frame (about 170 ns per entity) |
| Spawning an entity with two components | 4 µs |
| Heap: empty `App` / 5000 entities | 43 KB / 693 KB |
| Program size (code + data) | about 1 MB |

A frame is 16 667 µs at 60 Hz and 20 000 µs at 50 Hz, so the ECS itself leaves most of the
frame for game logic and drawing. The full `quads` demo (502 entities, three game systems,
input, drawing) uses 2.8 ms per frame.

## Pebble Rally

A complete small game made with bevy-ps2: three laps around a circuit against three computer
drivers.

```sh
./x web rally --release --run          # play in a browser: http://localhost:8000/?game=rally
./x ps2 rally --release --run          # start it on the console over ps2link
./x ps2 rally --release --iso          # or build a disc image for a loader such as OPL
```

| | Console | Browser |
|---|---|---|
| Accelerate | ✕ | Z |
| Brake, reverse | □ or ○ | C or X |
| Steer | left stick or d-pad | arrow keys |
| Race again | START | Enter |

It is about 600 lines in three files: `track.rs` (the circuit), `car.rs` (driving physics,
bumping, the computer drivers) and `lib.rs` (the scene, race rules, camera, display, sound).

## A Bevy app on the PS2

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_ps2::{Color, Ps2Plugin, Quad};
use bevy_transform::components::Transform;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}

fn setup(mut commands: Commands) {
    // (0, 0) is the centre of the screen, +y is up, one unit is one pixel.
    commands.spawn((
        Quad { size: Vec2::splat(64.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
```

`Ps2Plugin` runs the app once per TV frame, drives Bevy's `Time`, presents the controller in
port 1 as a Bevy `Gamepad`, and draws every entity that has a `Transform` and a `Quad`,
`Sprite` or `Text`.

![Sprites, transparency and text on a PS2](docs/images/sprites.jpg)

*`examples/sprites` on the console. Textures are loaded with `display.load_texture(width,
height, &pixels)` and drawn with `Sprite::new(texture, size)`; `Text::new("SCORE 100", 2,
color)` uses a built-in font. The PC and web builds produce the identical picture.*

### 3D

![Lit cubes with a depth buffer on a PS2](docs/images/cubes.jpg)

```rust
fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = meshes.add(Mesh::cube(2.0));
    commands.spawn((Camera3d::default(), Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y)));
    commands.spawn((Mesh3d::new(cube, Color(220, 60, 60)), Transform::default()));
}
```

A `Camera3d` turns 3D on: `Mesh3d` entities are lit by the `Light` resource, clipped, and
hidden behind nearer ones by a 16-bit depth buffer; quads, sprites and text are drawn on
top. A mesh can be flat-shaded, smooth (`.smooth()`), textured (`.textured(texture)`), or
built from differently coloured parts (`Mesh::merged`). Meshes completely in view are
transformed, lit and culled by the PS2's vector unit (VU1) from data laid out once; those at
the edge of the view are cut on the main CPU.

![Flat, smooth and textured balls and a signpost on a PS2](docs/images/models.jpg)

### Scenes from Blender

![A scene exported from a 3D program, on a PS2](docs/images/scene-ps2.jpg)

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let level = scenes.load("level.scn", &mut display, &mut meshes).unwrap();
    scenes.spawn(level, &mut commands);
}
```

Export from Blender as glTF (`.glb`) into the game's `assets/` folder; the build converts
it to a compact scene file and palette textures. Spawning gives one entity per object, with
Blender's names, parents and transforms, a `Mesh3d` per material, the scene's camera and
sun, and an `AnimationPlayer` for its animations. Materials carry over as cut-out or
see-through alpha, repeating textures, double-sided faces, unlit surfaces and vertex
colours. The full guide, with budgets and tips, is [docs/BLENDER.md](docs/BLENDER.md).

The `cubes` picture is identical, pixel for pixel, on the console, the PC and the web.

### Sound

```rust
fn setup(mut audio: ResMut<Audio>) {
    let ping = audio.add(Sound::tone(880, 120, 200));      // made in code
    let hit = audio.add(Sound::from_wav(include_bytes!("../assets/hit.wav")).unwrap());
    audio.play(ping, 255);
    let engine = audio.play_looped(hit, 120);               // returns a handle
    audio.set_pitch(engine.unwrap(), 1500);                 // 1.5x speed and pitch
}
```

Up to 8 sounds play at once. On the console the sound goes through PS2SDK's `audsrv`
driver, in a browser through Web Audio (after the first key press), and on a PC into a WAV
file if `PS2_AUDIO_DUMP=file.wav` is set.

### A game's files, and a disc image

```rust
let tree = meshes.load_obj("tree.obj")?;          // a model exported from any 3D program
let bark = display.load_image_asset("tree.qoi")?;  // a picture
let chime = audio.load_wav("chime.wav");           // a sound
```

Files in `examples/<name>/assets/` are found by name wherever the game runs: over the
network during development, on the disc, or on a USB stick. To build a disc image that
loaders such as OPL start like any game:

```sh
./x ps2 assets --release --iso      # → target/ps2/release/assets.iso
```

Files may sit in folders and have long names; on a disc each is stored under a short name
worked out from its path, which the game works out the same way.

### Images from files

```rust
let hero = display.load_image_file("host:hero.qoi")?;      // a file, read at run time
let logo = display.load_image(&Image::from_qoi(include_bytes!("../assets/logo.qoi"))?);
```

Images are [QOI](https://qoiformat.org) files: lossless, small, and quick to decode on the
console. Put a game's files in its `assets/` folder: `.png` and `.jpg` pictures are converted
to QOI by the build (reduced to 256 colours, which makes them palette textures a quarter of
the size; name a file `x.full.png` to keep every colour), and `./x` delivers everything on
every platform (over the network to the console, into the run folder on a PC, preloaded by
the page on the web). Images can be any size up to 512x512.

## Start your own game

```sh
./x new mygame                     # creates games/mygame/ from a starter
./x web mygame --run               # play it in a browser
./x ps2 mygame --release --run     # play it on the console
```

![The starter game on a PS2](docs/images/starter-ps2.jpg)

The starter is a small place to walk around in, laid out the way a Blender game is:
`art/` for the Blender files, `assets/` for what they export (`levels/`, `collision/`,
`props/`, `characters/`, by the prefix of each collection's name), `src/` for the code.
Replace the exports with your own and change `src/lib.rs` into your game; see
[docs/BLENDER.md](docs/BLENDER.md).

## Quick start

Requirements:

- [rustup](https://rustup.rs). The pinned nightly and the web target install themselves from
  `rust-toolchain.toml`.
- For the PS2: Docker, with the toolchain image built once: `docker build -t ps2dev-local docker/`.
  To run on a console: a PS2 running [ps2link](https://github.com/ps2dev/ps2link) on your
  network, and [ps2client](https://github.com/ps2dev/ps2client) on your PATH.
- For web tests: Node.js.

```sh
./x web quads --run                  # play it in a browser: http://localhost:8000/?game=quads
./x pc  quads --test                 # run its checks on this machine
export PS2HOSTNAME=<console IP>
./x ps2 quads --release --test       # build for the console, run it there, PASS/FAIL
```

`./x <ps2|pc|web> <example> [--release] [--test|--run]` covers all six modes. What is
guaranteed to be the same across them, and what is not: [docs/PLATFORMS.md](docs/PLATFORMS.md).

The PS2 `.elf` (in `target/ps2/<debug|release>/`) also runs from a USB stick with any
launcher (wLaunchELF, OPL's app list).

## Examples

| Example | What it shows | Checks |
|---|---|---|
| `hello` | The smallest program | 1 |
| `selftest` | 64/128-bit integers, hardware floats, heap, formatting, atomics | 25 |
| `triangle` | A shaded triangle and a rectangle; reads the framebuffer back | 5 |
| `files` | Writes a file to the development machine and reads it back | 6 |
| `gamepad` | Move a square with the d-pad or left stick | 4 |
| `ecs-bench` | Bevy `App` and ECS cost in time and memory | 3 |
| `quads` | A Bevy game loop: 500 bouncing quads, a player square on the controller | 8 |
| `sprites` | Textures, tints, transparency and text; art generated in code | 12 |
| `pictures` | Images loaded from QOI files at run time, and one built into the program | 11 |
| `cubes` | 3D: lit cubes, a camera, a depth buffer, text on top | 10 |
| `vu1test` | The vector unit step by step, its output compared with the reference | 8 |
| `models` | Smooth shading, a textured ball, a mesh of coloured parts | 7 |
| `beep` | Sound: a test tone, then notes and noises on the controller | 2 |
| `assets` | A model, a picture and a sound loaded from files by name | 8 |
| `scene` | A whole scene in Blender's export format: parents, materials, animations | 14 |
| `saves` | A saved game written to the memory card and read back | 7 |
| `music` | Music played from a file as it goes, with a sound effect over it | 6 |
| `rally` | **Pebble Rally**: a 3D racing game against three computer drivers | 8 |
| `threads`, `spin`, `oops` | Diagnostics: the console's threads; a program that hangs on purpose; one that panics on purpose, to show the message on the TV | |

## How it works

**Compiling.** There is no official Rust target for the PS2, so `ps2-ee.json` describes its
CPU (the R5900) to the compiler: 64-bit registers with 32-bit pointers, a single-precision
FPU, and no atomic instructions. Recent LLVM knows this CPU, including its missing 64-bit
multiply/divide and a hardware bug in short loops. cargo builds your crate plus Rust's
`core` and `alloc` for it.

**Linking.** The result is a static library. The PS2 GCC (in Docker) links it with PS2SDK's
startup code and C libraries, so Rust and C call each other freely. That gives a working
console program from day one; C pieces are replaced by Rust one at a time.

**Fixing up.** `tools/r5900-fixup.py` patches float compares the PS2's FPU lacks and fails
the build if any instruction the console cannot run is left.

**Running on a CPU with quirks.** The runtime (`ps2-rt`) fills the gaps:

| Gap | What `ps2-rt` does |
|---|---|
| The compiler calls slow software routines for `f32` maths | Replaces them with single FPU instructions |
| No atomic instructions | Plain loads/stores, plus a critical section (interrupts off) for the rest, used through `portable-atomic` |
| No operating system | Entry point, heap, `println!` over the network link, panic screen |

**Drawing.** The CPU never draws pixels. `ps2-gs` builds packets of "write this value to that
graphics-chip register" and hands them to the chip by DMA; the chip rasterises. This crate is
written from public hardware documentation and writes the hardware registers directly.

**PC and web.** The same crates build for a PC and for WebAssembly. There the "graphics chip"
is `ps2-softgs`, a software model that runs the same packets into 4 MB of emulated video
memory, and the runtime keeps the PS2's heap and stack limits. Checksums of the `quads` and
`sprites` demos are identical on the console, the PC and the web.

**Testing.** A test program prints `PS2TEST status=N` when done. `./x ps2 <example> --test` resets the
console over the network, runs the program, and returns N; `./x pc` and `./x web` do the same locally. For rendering, the program reads
its own framebuffer back from video memory and checks pixels and a CRC-32, so a picture is
verified exactly, on the real machine.

More detail: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Layout

```
crates/ps2-sys     declarations of the PS2SDK C functions still in use
crates/ps2-rt      runtime: entry!, println!, heap, panic, f32, atomics, files, timing, tests
crates/ps2-gs      graphics chip: video mode, drawing packets, 2D primitives, readback
crates/ps2-softgs  software model of the graphics chip, for PC and web
crates/ps2-pad     controllers
crates/ps2-image   images: QOI decoder producing the graphics chip's pixel format
crates/ps2-audio   sound: mixer, generated and WAV sounds, output per platform
crates/bevy_ps2    Bevy plugin: runner, time, gamepad input, 2D rendering
examples/          one folder per example program
x                  ./x <ps2|pc|web> <example> [--release] [--test|--run]
tools/             link step, instruction fixer, size check, test runners, disc-image builder, converters
web/               the page and JavaScript glue for the web build
docker/            the PS2 toolchain image
ps2-ee.json        description of the PS2's CPU for the Rust compiler
docs/              architecture, platforms and their guarantees, roadmap
```

## Writing a program

Copy `examples/hello`, rename the package in its `Cargo.toml` (and the crate name in
`src/main.rs`, the PC entry point), then write the game in `src/lib.rs`:

```rust
#![no_std]
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("hi");
    ps2_rt::test::finish(0);   // tells the test runner we passed; omit in a game
}
```

`extern crate alloc;` gives you `Box`, `Vec` and `String`. There is no `std`.

### PS2 rules to remember

- **Floats:** use `f32`. It runs on the hardware FPU, which is not IEEE 754 (no NaN or
  infinity). `f64` works, but in slow software.
- **Atomics:** `core::sync::atomic` only has `load` and `store`, up to 32 bits. For anything
  else use `portable-atomic` with the `critical-section` and `fallback` features.
- **Main loop:** wait for the next frame with `Screen::wait_vsync()`, which sleeps. A loop
  that never sleeps starves the network link and the console can no longer be reset remotely.
- **Bevy:** depend on the individual `bevy_*` crates with `default-features = false`; `bevy_ps2`
  turns on the features they need. See `examples/quads`.
- **Memory:** 26 MiB of heap and 128 KiB of stack, on every platform. Check `ps2_rt::heap::peak()`.
- **Panics** print to stdout (and the TV on a PS2) and make the test fail with status 101.

## Roadmap

Next: polish towards 1.0 (a window for the PC build, leaner textures, music from disc).
Full plan: [docs/ROADMAP.md](docs/ROADMAP.md). History: [CHANGELOG.md](CHANGELOG.md).

## Acknowledgements

- [ps2-rust](https://github.com/danielnuld/ps2-rust) by Daniel Noé (MIT) showed that current
  nightly Rust can target the PS2 and link against PS2SDK. The target description, the
  hardware-float routines and the float-compare fixup here follow its approach. If you want
  a Rust PS2 SDK without Bevy, look there first.
- [PS2SDK](https://github.com/ps2dev/ps2sdk) and the ps2dev toolchain, which every program
  here links against.
- [ps2tek](https://psi-rockin.github.io/ps2tek/), the public hardware documentation the
  graphics code is written from.
- [Bevy](https://bevyengine.org), whose `no_std` support makes this possible.

## Contributing and licence

- [CONTRIBUTING.md](CONTRIBUTING.md): commit style, testing rules, versioning.
- Licensed under the [MIT licence](LICENSE). Third-party credits: [NOTICE.md](NOTICE.md).

This project is not affiliated with Sony or the Bevy Foundation. It uses only open-source
tools and public hardware documentation.
