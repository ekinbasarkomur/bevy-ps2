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
| next | **M16 Audio** | An 8-voice mixer with generated and WAV sounds on all platforms; the console's test tone was recorded and measured. Music streamed from disc is not done. |
| next | **M15 Textured and smooth 3D** | Smooth shading and perspective-correct textures on meshes; console and software GS agree to within 2 per colour channel (not bit for bit). |
| next | **M14 VU1** | Vertex work on the vector unit: `cubes` draws the identical picture with 1.7 ms of work per frame instead of 2.9 ms. |
| 0.7.0 | **M13 3D on the CPU** | A camera, lit flat-shaded meshes, clipping and a depth buffer; the `cubes` picture is identical on console, PC and web. |
| 0.7.0 | **M12 Image files** | QOI images load from files and from the program itself; file-loaded art is identical on console, PC and web. |
| 0.6.0 | **M11 Textures and text** | Textured, tinted and half-transparent sprites and a built-in font; the picture is identical on console, PC and web. |
| 0.4.0 | **M8 2D render plugin** | 502 quads at full frame rate with double buffering; the picture matches a reference checksum. |

## Next

### 0.8.0 — Faster and richer 3D
Every feature lands on all three platforms at once: console, software GS, tests.

| Milestone | Goal | Done when |
|---|---|---|

### 0.9.0 — Audio and assets
| Milestone | Goal | Done when |
|---|---|---|
| **M17 Assets** | Loading models and sounds from disc, USB or the network. | A scene loads from files on each device. |

### 1.0.0 — A real game
A small complete game built only with this project, running from a disc image at full frame
rate, with the same build playable on a PC.

## Ongoing

- **Leaner textures.** 16-bit and palette textures, to fit more art into the 1.5 MB of video
  memory left after the screen buffers.
- **Bit-exact shaded triangles.** Work out the console's colour interpolation from framebuffer
  dumps until `examples/triangle` has the same checksum off-console.
- **A window on the PC.** Today the PC build has no window (`PS2_DUMP` writes pictures); the web
  build is the way to watch and play.
- **A 32-bit PC build**, so heap use on a PC matches the console byte for byte.
- **Replace C with Rust.** Each PS2SDK piece still linked (see ARCHITECTURE.md, "What is still
  C") gets a Rust version when it can pass the same test: kernel calls, heap, file access,
  framebuffer readback, the pad client.
- **Differential tests.** Run the C PS2SDK samples and their Rust ports and compare checksums.
- **CI.** Build every example on each push.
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
- Unattended testing needs a way to power-cycle the console after a hard crash.
