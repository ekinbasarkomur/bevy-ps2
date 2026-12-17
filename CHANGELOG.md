# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
uses [Semantic Versioning](https://semver.org/). Before 1.0, minor versions may break APIs.

## [Unreleased]

### Added
- **Blender scenes.** Export a scene as `.glb` into a game's `assets/` and it is on the
  console at the next build: `tools/gltf2scene.py` converts it to a compact `.scn` file plus
  palette textures, and `Scenes::load` / `Scenes::spawn` turn it into entities with names,
  parents, meshes, materials, the scene's camera and sun. Object animations play through
  `AnimationPlayer`. See [docs/BLENDER.md](docs/BLENDER.md) and `examples/scene`
  (14 checks, verified on a console).
- **VU1 for every kind of mesh.** A new vector-unit program (`vu/mesh.vsm`) transforms,
  lights and culls textured, smooth-shaded and vertex-coloured meshes, and each batch
  carries its own texture and test settings. Meshes are laid out for it once and sent by
  reference, so the CPU writes 16 quadwords per batch instead of copying triangles. On the
  console its output matches the Rust reference bit for bit. `models`: 900 triangles in
  3.2 ms of work (was 368 in 7.6 ms). Pebble Rally: 11.3 ms a frame (was 15.8 ms).
- **Materials** on `Mesh3d`: `AlphaMode::Cutout` (alpha test) and `AlphaMode::Blend`
  (see-through, drawn last from far to near), `repeat`, `double_sided`, `unlit`, `opacity`.
  Meshes can carry exported normals (`Mesh::with_normals`) and vertex colours
  (`Mesh::with_corner_colors`).
- **8-bit palette textures.** A picture with at most 256 colours is stored with one byte a
  pixel and a 1 KB palette: a quarter of the video memory. Loading picks the format by
  itself. Textures may be up to 512x512, and `Screen::free_textures` gives the memory back.
- **Parents.** `TransformPlugin` is part of `Ps2Plugin` and the 3D renderer draws from
  `GlobalTransform`, so child entities follow their parents as in any Bevy app.
- `tools/assets.py`: runs before every build and prepares `assets/` (scenes, pictures) into
  `target/assets/<game>/`; `.png` and `.jpg` files can now be dropped in directly.
- The software GS places texture blocks in video memory exactly as the console does, and
  models repeat wrapping, the alpha test and blended triangles.

### Changed
- `FrameStats::triangles` counts triangles handed to the graphics hardware: for meshes on
  the vector unit that is all of them, since back faces are dropped there.
- Meshes at the edge of the view: each triangle is first sorted into "all in", "all out"
  or "crosses an edge", and only the last kind is cut.
- A game's files are read only from where the game was started (`host:`, the disc or USB)
  instead of trying each device in turn, which could stall a console.
- Files are read in one piece at their exact size, not in 4 KB steps into a growing buffer.
- Sound is handed to the driver according to how much it still holds, so a slow frame or
  the small difference between TV and sound clocks no longer produces clicks.
- The Wavefront OBJ loader takes negative indices and loads large models in linear time.

### Fixed
- The left and right sticks did nothing on a console until the player pressed ANALOG: the
  controller is now switched to analog mode, and locked there, when it is plugged in.
- A graphics transfer of more than 65,535 quadwords (a 512x512 32-bit texture, or a very
  large VU1 queue) was cut short on the console only.
- `Screen::free_textures` no longer gives away the built-in font's memory.
- A WAV file with an absurd chunk length could loop or panic on 32-bit platforms.
- Pebble Rally's on-screen text was off-screen on NTSC consoles.

## [0.8.0] - 2026-12-18

### Added
- **Pebble Rally** (`examples/rally`): a small 3D racing game built only with this project.
  Three laps of a circuit against three computer drivers, with arcade car physics (engine,
  brakes, tyre grip and sliding, grass, bumping), a chase camera, an on-screen display and
  sound. Runs at full frame rate on the console (about 14 ms of work per 20 ms frame) and
  on PC and web from the same code.
- `ps2_rt::float::{sin, cos, atan2}`: fast `f32` trigonometry (the usual maths library
  computes these in double precision, which the PS2 has no hardware for).
- `FrameStats::draw_3d_micros` and `draw_2d_micros`.
- **VU1.** 3D meshes that are completely in view are transformed and projected by the PS2's
  second vector unit and sent from there straight to the graphics chip
  (`ps2_gs::vu1`, program in `crates/ps2-gs/vu/transform.vsm`, built by `tools/build-vu.sh`).
  On the console the `cubes` frame went from 2.9 ms to 1.7 ms of work with the identical
  picture. On PC and web a Rust reference of the same steps runs; on the console the
  program's output was compared with that reference bit for bit (`examples/vu1test`).
- **Assets and disc images.** `ps2_rt::fs::asset(name)` finds a game's file wherever the
  game runs (`host:`, the disc, USB). `Meshes::load_obj` / `Mesh::from_obj` read Wavefront
  OBJ models; `Display::load_image_asset` and `Audio::load_wav` load pictures and sounds by
  name. `./x ps2 <example> --release --iso` (`tools/make-iso.sh`) builds a bootable disc
  image with the program, the sound driver and the asset files. Example `assets` (8 checks).
- **Sound.** New crate `ps2-audio`: `Sound` (tones and noise made in code, or 8/16-bit WAV
  files of any rate), a `Mixer` with 8 voices, volume, pitch and looping, and an `Output` for
  each platform: the console's sound chip through PS2SDK's `audsrv` driver, Web Audio in the
  browser, a WAV file on a PC (`PS2_AUDIO_DUMP`). In Bevy: the `Audio` resource. Example
  `beep`; on the console its 1000 Hz test tone was recorded from the audio output and
  measured at 999 Hz. `./x` puts `audsrv.irx` next to PS2 programs.
- **Smooth and textured 3D.** `Mesh3d::new(mesh, color).smooth().textured(texture)`:
  per-corner lighting blended across faces, and textures wrapped over meshes with
  perspective correction. `Mesh::sphere`, `Mesh::with_uvs`, `Mesh::with_face_colors`,
  `Mesh::merged` (several coloured parts as one mesh). `Screen::triangle_3d_shaded` and
  `Corner` in `ps2-gs`; ST/Q texture coordinates and textured Gouraud triangles in
  `ps2-softgs`. Example `models` (7 checks). On the console 368 such triangles take 7.6 ms.
  The console's picture differs from the software GS's in 2% of pixels, all but 8 of them by
  at most 2 per colour channel.
- `ps2-softgs`: packed GIF tags with several registers per loop, and PRIM set by the tag.
- `Mesh::new` (meshes keep face directions and a bounding radius), `Display::uses_vu1`.
- Examples `threads` (lists the console's threads and priorities) and `spin` (hangs on purpose).

### Changed
- A frame's VU1 batches travel in one transfer (`Vu1::draw` queues, `Vu1::flush` sends),
  instead of one transfer and one wait per mesh.
- 3D meshes are tested against the view before any per-mesh maths, the eye and light are
  brought into mesh space without a matrix inverse, and triangles are only cut against the
  planes their mesh can reach.
- The guard band is 3 screen half-sizes instead of 5 (see Fixed).
- `Mesh3d` gained `texture` and `smooth`; build it with `Mesh3d::new(mesh, color)`.
- 3D lighting and back-face removal are worked out in the mesh's own space (no per-corner
  world transform), which also speeds up the CPU path.
- Waits for the graphics hardware are bounded: if the chip stops accepting data the program
  panics with a message instead of hanging.

### Fixed
- A triangle spanning more than 2047 pixels is not drawn by the real GS (a ground tile under
  the camera left a hole). Triangles are now cut to a smaller guard band, and `ps2-softgs`
  refuses oversized triangles so the problem shows up off-console.
- VU1 batches run back to back overwrote output the GS was still reading; each batch now
  waits for the GS to finish reading the previous one.
- Resetting VU1 through the kernel switched the vertical-blank interrupt off, after which
  waiting for the next frame never returned; interrupt sources are restored after the reset.
- Programs now run at thread priority 64 instead of 1. ps2link's own thread has priority 20,
  so a program that looped without sleeping starved it and the console could only be reset
  by hand. A stuck program can now always be reset over the network (`examples/spin` proves it).

## [0.7.0] - 2026-12-17

### Added
- **3D.** `bevy_ps2`: `Camera3d`, `Mesh3d`, `Mesh` (`cube`, `cuboid`), `Meshes`, `Light`;
  flat shading, back-face removal, clipping against the near and far planes and a guard
  band, perspective projection for a 4:3 picture, 3D triangle count in `FrameStats`.
- **Depth buffer.** `ps2-gs`: `Screen::enable_depth` (16-bit, at the top of video memory),
  `begin_3d` / `begin_2d`, `triangle_3d` with sub-pixel positions; `clear` resets depth.
- `ps2-softgs`: 16-bit depth buffer with depth test and depth writes, flat triangles.
- Example `cubes` (9 checks; picture identical on PS2, PC and web, crc32 0x97fc3c44).
- `ps2-image`: `Image` and a QOI decoder/encoder written from the public specification;
  pads images to power-of-two textures.
- `bevy_ps2`: `Display::load_image`, `Display::load_image_file`, `Display::texture_size`,
  `ImageError`; sprites show the picture itself when the texture is larger.
- Asset files: `examples/<name>/assets/` is delivered by `./x` on every platform. On the web
  the page preloads them (outside the game's heap) and `fs::read("host:...")` returns them.
- `tools/img2qoi.py` and `tools/qoi.py` for converting and writing QOI images.
- Example `pictures` (11 checks, identical checksum on PS2, PC and web), with original art
  drawn by `make-assets.py`.

### Changed
- Sprites sample the texture at each pixel's centre. Before, a sprite whose size was not a
  power of two came out shifted by one texel on the console (and now, identically, in the
  software GS). Reference checksum of `sprites` changed accordingly.
- `ps2-softgs` computes sprite texture coordinates with a rounded-down reciprocal of the
  sprite size, which matches console dumps for power-of-two and other sizes alike.

## [0.6.0] - 2026-12-17

### Added
- **Textures.** `Screen::upload` copies a 32-bit image into video memory; `Screen::sprite`
  draws all or part of it at any size, tinted, blended by its alpha. A simple allocator
  places textures after the screen buffers and panics when the 4 MB are used up.
- **Text.** `ps2_gs::Font`: a built-in 5x7 font (space to underscore; this project's own design).
- `bevy_ps2`: `Sprite` and `Text` components, `Display::load_texture`,
  `Display::free_texture_kb`, sprite and text counts in `FrameStats`.
- `ps2-softgs`: image uploads, textured sprites, source-over alpha blending. Verified pixel
  for pixel against a console framebuffer dump, including the console's truncated
  texture-coordinate stepping on enlarged sprites.
- Example `sprites` (12 checks, reference checksum identical on PS2, PC and web).

### Changed
- `Packet` can hold several blocks (register writes and image data) and has no size limit
  per packet; `Packet::quadwords` now returns the size.

### Fixed
- Packets are marked end-of-packet. Without the mark the console drew correctly but the
  next framebuffer readback hung. `ps2-softgs` now refuses unmarked packets, so the mistake
  is caught off-console.

## [0.5.0] - 2026-12-17

### Added
- **Three platforms, six modes.** `./x <ps2|pc|web> <example> [--release] [--test|--run]`
  builds, runs and tests the same game for the console, a PC and the browser, in debug and
  release. See `docs/PLATFORMS.md`.
- `ps2-softgs`: a software model of the graphics chip with 4 MB of video memory. Sprites are
  exact against console framebuffer dumps; triangle coverage is exact, Gouraud colours within
  1 per channel. Unmodelled features panic.
- The same limits on every platform: heap capped at 26 MiB (`ps2_rt::heap::LIMIT`) by the
  allocator, a console-sized stack, and a build-time check that a PS2 program fits its
  4 MiB (`tools/elf-size.py`).
- `ps2_rt::heap::peak`, `ps2_rt::platform`, a frame-based game clock on PC and web.
- Web build: `web/index.html` and `web/ps2.js` (canvas, keyboard and gamepad input, 50/60 Hz
  pacing), and `tools/web-test.mjs` to run web builds as tests under Node.
- PC build: `tools/pc-test`; `PS2_FAST`, `PS2_DUMP`, `PS2_REGION` environment switches.
- Every example has a PC entry point (`src/main.rs`); the game itself stays in `src/lib.rs`.
- Debug profile shared by all platforms (checks on, light optimisation).

### Changed
- `./build` is replaced by `./x`. PS2 programs are now in `target/ps2/<debug|release>/`.
- Plain `cargo build`/`cargo test` target the host; PS2 flags moved from `.cargo/config.toml` into `./x`.
- `ps2_rt::heap::used` counts Rust allocations (it used to report the C heap's total).
- `examples/triangle` writes its raw picture to `host:triangle.raw` for cross-platform comparison.

### Fixed
- `ps2-softgs` was written against console measurements: the bottom edge of a triangle is not drawn.

## [0.4.0] - 2026-12-17

### Added
- `bevy_ps2` crate with `Ps2Plugin`:
  - a runner that updates the app once per vertical blank;
  - a time source for `bevy_time`, from the CPU cycle counter;
  - the controller in port 1 as a Bevy `Gamepad` (buttons and both sticks);
  - 2D rendering of `Quad` + `Transform` entities, sorted by `z`, with `ClearColor`;
  - `FrameStats`: work time, frame period and quad count of the last frame.
- `ps2-gs`: double buffering (`Screen::flip`); readback reads the buffer on screen.
- Example `quads`: a Bevy game loop with 500 bouncing quads and a controller-steered square
  (8 checks, including a reference checksum).
- Screenshots in `docs/images`.

## [0.3.0] - 2026-12-17

### Added
- Bevy's `App` and ECS (`bevy_app`, `bevy_ecs` 0.20) build for and run on the console.
- Example `ecs-bench`: measures Bevy's frame time and memory with 0, 1000 and 5000 entities.
- `ps2_rt::time`: CPU cycle counter, `measure`, `micros`.
- `ps2_rt::heap::used`: bytes currently allocated.
- `ps2-rt`: `__atomic_load_N` / `__atomic_store_N` routines for 8, 16 and 32 bits.

### Changed
- Target: `core::sync::atomic` now offers load/store atomics up to 32 bits (`max-atomic-width: 32`,
  `atomic-cas: false`). Some Bevy dependencies need those types to exist. Compare-and-swap
  still comes from `portable-atomic`.
- Builds pass `--cfg crossbeam_no_atomic`, which crossbeam needs on targets without native atomics.
- README rewritten: status, measurements, how it works. Roadmap restructured by version.

### Fixed
- `./build` failed to link examples with a hyphen in their name.

## [0.2.0] - 2026-12-17

### Added
- `ps2-pad`: controller support (buttons, analog sticks) through the console's pad drivers.
- `ps2_rt::fs`: read and write whole files on `host:`, `mc0:`, `mass:`, `rom0:` and other devices.
- `ps2_rt::test::Checks::report`: report a test result and keep the program running.
- `ps2-sys`: declarations for file access, IOP module loading and libpad.
- Examples: `files` (6 checks) and `gamepad` (4 checks, then an interactive demo).

### Changed
- `Screen::wait_vsync` sleeps on a semaphore signalled by the vertical-blank interrupt instead of
  polling a register.
- Licence is now MIT only (was MIT OR Apache-2.0).

### Fixed
- A program that drew every frame without sleeping starved ps2link, so the console could no
  longer be reset over the network.

## [0.1.0] - 2026-12-17

First version. Everything below was verified on a real PS2 (SCPH-70004, PAL).

### Added
- Rust target description for the PS2's CPU (`ps2-ee.json`) and a pinned nightly toolchain.
- `./build`: compile with cargo, link with the PS2 GCC against PS2SDK, fix up and check instructions.
- `tools/r5900-fixup.py`: rewrites unsupported float compares; rejects instructions the CPU lacks.
- `tools/ps2-test`: runs a program on the console and returns its pass/fail status.
- `ps2-sys`: declarations of the PS2SDK C functions in use.
- `ps2-rt`: `entry!`, `print!`/`println!`, global allocator, panic handler, hardware `f32`
  arithmetic, critical section for `portable-atomic`, test protocol.
- `ps2-gs`: video mode setup (PAL/NTSC), GIF packets over DMA, rectangles, shaded triangles,
  vertical sync wait, framebuffer readback with CRC-32.
- Examples: `hello`, `selftest` (25 checks), `triangle` (5 pixel checks).

[Unreleased]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ekinbasarkomur/bevy-ps2/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ekinbasarkomur/bevy-ps2/releases/tag/v0.1.0
