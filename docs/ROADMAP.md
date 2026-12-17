# Roadmap

The goal: write a game once in Rust with Bevy, debug it on a PC, ship it on a PS2.

Every milestone ends with a test that passes on a real console. A version is released when
its milestones are done.

## Done

| Version | Milestone | What it proved |
|---|---|---|
| 0.1.0 | **M0 Test loop** | A program can be built, run on the console and judged pass/fail automatically; the framebuffer can be read back and checksummed. |
| 0.1.0 | **M1 Rust on the console** | `no_std` Rust links against PS2SDK and runs. |
| 0.1.0 | **M2 Language basics** | 64/128-bit integers, hardware floats, heap, formatting and atomics are correct (25 checks). |
| 0.1.0 | **M3 2D drawing** | Rust drives the graphics chip directly; pixels match exactly. |
| 0.2.0 | **M4 Input and files** | Controllers and file access work; a program that draws every frame stays resettable. |
| 0.3.0 | **M5 Bevy core** | Bevy's `App` and ECS run on the console: 297 µs for an empty frame, 1.1 ms for 5000 entities. |
| 0.4.0 | **M6 Time and runner** | A Bevy app ticks once per vertical blank; `Time` agrees with the frame count. |
| 0.4.0 | **M7 Input plugin** | The controller is a Bevy `Gamepad`. |
| 0.5.0 | **M9 Software GS** | A software model of the graphics chip reproduces the console's `quads` checksum exactly. |
| 0.5.0 | **M10 PC and web** | The same game runs on PS2, PC and web, debug and release, under the same memory, stack and video-memory limits. |
| 0.9.0 | **M20 VU1 for every mesh** | Textured, lit and culled meshes on the vector unit, sent by reference: 900 triangles in 3.2 ms; output equals the reference bit for bit. |
| 0.9.0 | **M22 Music** | Music of any length plays from its file while the game runs (`examples/music`, 6 checks; the console's output was recorded). |
| 0.9.0 | **M21 Saves** | A game stores and loads saves in its own folder on the memory card (`examples/saves`, 7 checks on a console). |
| 0.9.0 | **M19 Blender scenes** | A scene exported as glTF arrives on the console with its objects, parents, materials, textures, camera, sun and animations (`examples/scene`, 14 checks). |
| 0.9.0 | **M18 Materials and palette textures** | Cut-out and see-through alpha, repeating textures, double-sided and unlit surfaces, vertex colours; pictures with up to 256 colours take a quarter of the video memory. |
| 0.8.0 | **A real game** | Pebble Rally: a 3D racing game built only with this project, at full frame rate on the console and playable on PC and web. |
| 0.8.0 | **M17 Assets** | Models (OBJ), pictures (QOI) and sounds (WAV) load by name from the network, a disc or USB; a bootable disc image is built with one command. |
| 0.8.0 | **M16 Audio** | An 8-voice mixer with generated and WAV sounds on all platforms; the console's test tone was recorded and measured. Music streamed from disc is not done. |
| 0.8.0 | **M15 Textured and smooth 3D** | Smooth shading and perspective-correct textures on meshes; console and software GS agree to within 2 per colour channel (not bit for bit). |
| 0.8.0 | **M14 VU1** | Vertex work on the vector unit: `cubes` draws the identical picture with 1.7 ms of work per frame instead of 2.9 ms. |
| 0.7.0 | **M13 3D on the CPU** | A camera, lit flat-shaded meshes, clipping and a depth buffer; the `cubes` picture is identical on console, PC and web. |
| 0.7.0 | **M12 Image files** | QOI images load from files and from the program itself; file-loaded art is identical on console, PC and web. |
| 0.6.0 | **M11 Textures and text** | Textured, tinted and half-transparent sprites and a built-in font; the picture is identical on console, PC and web. |
| 0.4.0 | **M8 2D render plugin** | 502 quads at full frame rate with double buffering; the picture matches a reference checksum. |

## Next

The list below comes from three audits made for 0.9.0: this engine against the
[Tyra](https://github.com/h4570/tyra) C++ engine feature by feature, its use of PS2SDK call
by call, and a line-by-line review of its own code. In order:

### 0.10.0 — Faster still
- **Double buffering on VU1**: unpack the next batch while the current one runs, and let
  the CPU carry on instead of waiting for the vector unit at the end of the frame.
- **Clipping on VU1** for meshes at the edge of the view, which still go through the CPU.
- **Packed output on the CPU path**: three times less data per clipped triangle.
- **Fast maths everywhere.** Bevy's vector library computes sines and square roots through
  a software double-precision library on the console; replace it with the FPU and the
  `f32` routines `ps2-rt` already has.

### 0.11.0 — A complete game
- **Saves, finished.** Storing and loading works on a console (0.9.0). Still to do: look at
  the save in the console's browser, try it on OPL's virtual card, keep saves on the web
  build, report free space, and write without stopping the game.
- **Music on its own thread.** Music plays from its file today (0.9.0), read a frame's
  worth per frame on the game's thread; a reader thread would keep a slow disc from
  costing frame time.
- **M23 Standing alone.** Started from a memory-card launcher or a burned disc rather than
  ps2link or OPL: reset the I/O processor, carry the drivers inside the program, leave
  cleanly. Verify the disc image on a console.
- **Faster bones.** Meshes with an armature work (after 0.9.0), bent on the main CPU per
  triangle corner; bending per vertex, or on the vector unit, would allow larger characters.
- `bevy_state` and `bevy_color` in `Ps2Plugin`'s companion list, with an example.

### 1.0.0 — Finish
- A window on the PC build; an NTSC run of every test; a ten-minute soak test.
- A screen for hardware faults: registers on the TV when a program reads a bad address,
  instead of a frozen picture. (A Rust panic already puts its message on the TV:
  `examples/oops`.)
- CI that builds every example on each push.

## Ongoing

- **Bit-exact shaded triangles.** Work out the console's colour interpolation from
  framebuffer dumps until `examples/triangle` has the same checksum off-console.
- **Smoother textures.** Bilinear filtering and mipmaps, modelled exactly off-console.
- **4-bit and 16-bit textures**, and a frame mode with half-height buffers, which would
  free 1.25 MB of video memory.
- **A 32-bit PC build**, so heap use on a PC matches the console byte for byte; today the
  limit counts requested bytes, and the console's allocator adds overhead on top.
- **Replace C with Rust.** Each PS2SDK piece still linked (see ARCHITECTURE.md, "What is
  still C") gets a Rust version when it can pass the same test.
- **More controllers**: rumble, pressure-sensitive buttons, a second pad, multitap.
- **Drop the fixup.** Remove `tools/r5900-fixup.py` once Rust ships an LLVM with the R5900
  float-compare fixes.

## Known limits and risks

- `bevy_input`'s gamepad support pulls in Bevy's reflection, which adds to program size.
- Two 640x512 32-bit framebuffers use 2.5 MB of the 4 MB of video memory. A depth buffer and
  textures will need a smaller or 16-bit layout.
- A long soak test (10 minutes of steady frame rate) has not been run yet.
- Bevy's full feature set will not fit: reflection, scenes, the stock renderer, UI and audio
  need `std` or far more memory. This project uses Bevy's core and supplies its own plugins.
- The 3D and VU1 milestones are the largest unknowns in effort.
- A program that hangs can now always be reset over the network, but a crash of the console's
  kernel itself still needs someone to press the button.
- Booting from a disc image has not been verified on a console yet: the image builder exists
  and its file layout is the standard one, but starting it needs a person at the console.
- A stack overflow on the console writes into the heap without warning; the PC build
  catches it, the web build is more lenient than the console.
- With a 16-bit depth buffer, distant surfaces close together can flicker; keep the
  camera's far distance within about 200 times its near distance.
