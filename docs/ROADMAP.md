# Roadmap

The goal: write a game once in Rust with Bevy, debug it on a PC, ship it on a PS2.

Every milestone ends with a test that passes on a real console. A version is released when
its milestones are done.

## Done

| Version | Milestone | What it proved |
|---|---|---|
| 0.13 (not released) | **Behaviour from components and from Blender** | Characters, moves, hits, projectiles, blasts, sensors, ropes, ragdolls, doors and animations are set up with components or with properties in Blender; kinds, spawners and a Blender add-on. Every example that reports checks has passed on a console (27 and 28 December 2026). |
| 0.13 (not released) | **Large worlds** | Tiles that come and go around the player, levels of detail made by the converter, a draw distance and occluders (`examples/city`, 25 checks on a console, files through the network). |
| 0.12.0 | **The parkour core** | Shape sweeps, a capsule character, grab points, climbing, feet and hands on points, hit queries (`walker`, `ledges`, `climb`, `feet`, `targets`). |
| 0.11.0 | **What a whole game needs** | 2D with tile maps, menus, cameras, levels that load in parts, save slots, volume groups, tweens, blend modes, particles, fog; a console program about 430 KiB smaller. |
| 0.10.0, 0.10.1 | **The vector unit does it all** | 70 cycles a triangle instead of about 300, checked bit for bit; baked light, coloured suns, blob shadows and a sky (`dusk`). |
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

## Phases

The versions below say what each release holds. The phases say what the engine is being
built *for*: the first game, FFNano, a third-person game of running, jumping and
climbing on an island. Each phase ends with a measurement on a console. Times given here
are targets, not measurements. Where each technique stands today is in the
[status table](optimise/status.md); why each one helps is in
[Optimising for the console](optimise/README.md).

| Phase | Milestone | Ends when |
|---|---|---|
| 0 | **The first game on the console, measured.** FFNano builds against `develop` and runs on the PC, the web and the console, and prints its frame counters. | FFNano runs on a console, and its frame time and program size are written down as the baseline for everything after. |
| 1 | **The parkour core.** Six pieces, in this order, each on its own branch and used in FFNano at once (state today: [Phase 1 pieces](optimise/status.md#phase-1-pieces)): | The island can be played from end to end on a console: running, jumping, vaulting, holding on and climbing; collision, the character, IK and the body together under 2 ms a frame (a target). |
| | 1. *Collision queries* (built): rays, ball and capsule sweeps, overlaps and the closest point against the level; a count of queries and their time in `FrameStats`. | 100 rays under 2 ms on a console (a target). |
| | 2. *Character and camera* (built): a capsule that slides along walls, climbs steps, keeps to slopes, sticks to the ground and stops at ledges; a third-person camera that keeps out of walls with a ball sweep. | A walk round a map of steps and slopes; controller and camera together under 0.5 ms (a target). |
| | 3. *Pose tools* (built): two-bone inverse kinematics (shoulder, elbow, hand; hip, knee, foot), written over the animation; feet placed on the ground by a ray each. | The character's feet stand on a slope; a hand reaches a given point. |
| | 4. *Grab points* (built): the converter finds edges of models marked `Climbable` and writes points along them; a game finds the points near it without allocating; vaulting. | The points show in the right places in the debug view; vaulting works. |
| | 5. *A body on a spring* (built): a critically damped spring and a pendulum; one dynamic capsule with gravity and level collision, held to a grab point. | Climbing hand over hand works and stays steady at 50 and 60 Hz. |
| | 6. *Hit queries* (built): a ray that also says which entity it hit; a capsule sweep for a blade between two frames. | A shot at the centre of the screen and a swing find their targets. |
| After 1 | **Only when a measurement calls for it**, each with its counter: double buffering in VU1 memory and the early kick (`vu1_wait_micros` over 1 ms); levels of detail and impostors for open maps (`triangles`, `vu1_wait_micros`); skinning on VU1 (bones over budget after VU0); more users of VU0. | Each one shows a gain on a console, before and after, or is taken out again. |
| 2 | **Physics bodies and ragdolls.** Rigid bodies with sleeping and a budget of awake bodies per level, joints, then ragdolls, rope and cloth made of points and sticks (ragdolls, ropes and chains are built, `Ragdoll`, and run on a console; cloth and rigid bodies are not). | The bodies a level allows stay inside their time on a console, and all are asleep soon after they come to rest. |
| 3 | **An open world.** The level cut into tiles, each with its mesh, collision, grab points and objects, streamed in by a reader thread as the player moves (built, `Tiles`, but for the reader thread). | A world larger than memory is crossed on a console without a loading screen. |

## Next

In this order. Each point ends with a result written down.

1. **A person at the television**, with ears and a controller: the checks cannot hear a
   crackle or see a picture shake. The list is in
   [`console-todo/`](../console-todo/README.md), part 2.
2. **Starting without a network** ("Standing alone"): a disc image, a USB stick, a launcher
   on a memory card. Reset the I/O processor, carry the drivers inside the program, leave
   cleanly. Then time loading from a disc: `fields` and `streaming` show the figures on
   the screen.
3. **Two things that cost more than expected**, both measured: 200 colliders (1.28 ms a frame,
   0.2 to 0.5 expected) and 500 copies of a thing (18.8 to 21.8 ms). Find out why; for
   the copies, a vector-unit program that takes several matrices per batch.
4. **The graphics chip's arithmetic.** Blending and smoothed textures are measured. Left are
   fog, which has no measuring program yet, and a triangle's texture coordinates at zero and
   below, which the software model has 1/64 of a texel too low (`examples/bilin`). Then decide
   about [smoothed textures](#the-picture).
5. **The first game, FFNano, on the console**, moved to components, states and properties:
   phase 0 above, and the end of phase 1.
6. **A reader thread**, for music first and then for levels, so that a slow disc does not
   stop a frame.

## Later

Wanted, not started, in no order. What each would take is kept here so that nobody has to
work it out again.

### The vector unit

- Going on to the next frame while the vector unit still draws this one, and double buffering
  in VU1 memory, when the vector unit becomes the limit. (Within a frame it draws while the
  CPU is still busy.)
- The pieces of a mesh cut at the edge of the view go back through the vector unit; today
  the CPU draws them, and see-through meshes at the edge are the CPU's alone.
- The blend mode carried in a batch, so that changing it between meshes does not wait.
- Static level geometry merged into view-sized pieces by the converter. (Cutting large
  meshes into pieces is built: [Draw distance](draw-distance.md).)
- Triangle strips, once art is smooth-shaded enough to gain from them (flat-shaded meshes
  gain 1.5x, smooth ones up to 2.9x).
- Meshes with bones bent on the vector unit, for larger characters.

### The picture

- **Bilinear filtering for meshes.** Measured, not offered: `examples/bilin` ran on a console
  on 28 December 2026, and the software model has the chip's formula, which no game can reach.
  To decide: whether to offer it. It wants a switch for a mesh and a property for Blender, and
  the fill rate measured first, as a smoothed pixel reads four texels ([what it
  takes](../console-todo/bilinear.md)). Mipmaps after that.
- **Bit-exact textured triangles** on a PC: the last bit of a texture gradient and the depth
  across a triangle are unmeasured, and `models` and `dusk` have other checksums there than
  on a console.
- **A 512-pixel-wide frame buffer** (1.5 MB for textures instead of 0.9, a fifth less to
  fill). It is not a contained change. What it takes: `Screen::width` 512 with the display's
  magnification set to match (MAGH 4 instead of 3) and the places of the frame and depth
  buffers worked out from it; the software model showing it at a TV's shape; every place
  that takes 640 for granted (the 3D guard band, the built-in font's sizes, the examples'
  checks and the reference checksums, which would need a second set); and a rule for 2D,
  whose pixels become a quarter wider on the TV (the same idea as `Aspect::squeeze`).
- **Frame buffers of half the height**, which would free 1.25 MB of video memory.
- **Progressive scan (480p).** A third video mode beside PAL and NTSC (`SetGsCrt`
  non-interlaced, 640x480 at 60 Hz, with its own picture position and without the half-line
  offset between fields), which only component cables carry, so the game must ask the player
  and fall back; everything that reads "512 lines means 50 Hz" moved to `Display::hz()`.
  Small in code, but it needs a component cable and a TV that takes 480p.
- 16-colour textures with a better palette maker, and 16-bit textures.
- Light: point lights exported from Blender (glTF gives a point light no range: a rule is
  needed); a point light worked out per corner, which needs a third vector-unit program; spot
  lights; several pictures side by side for a sky that does not repeat.
- Particles that turn, that play through a sheet, and that spread along the way of an
  emitter that moves fast; two register writes a particle instead of three (the chip's
  REGLIST form).

### Split screen

Not built. Today a frame is one clear of the whole screen, one pass over the meshes from one
camera and one pass over 2D, and the graphics chip's scissor and origin (`SCISSOR_1`,
`XYOFFSET_1`) are set once, when the screen is opened. A second viewport needs:

1. a list of views, each a camera with a rectangle of the screen, in place of the one camera
   the renderer picks;
2. per view, the scissor set to the rectangle and the origin moved so that the chip's centre
   (2048) is the rectangle's centre, then the sky and the mesh pass, and both registers put
   back before 2D;
3. the projection's aspect and the vector unit's guard matrix taken from the rectangle (the
   vector-unit program itself need not change: it gets its scale per batch);
4. the depth buffer cleared once for all views, since they do not overlap;
5. `FrameStats` summed over the views.

The mesh pass culls, queues and waits for the vector unit once per view, so two views cost
about twice the 3D time of one: that has to be measured before it is offered. Games with one
view must stay byte for byte as they are.

### 2D, models and movement

- Sprites, rectangles and text drawn turned; smooth scaling; animated tiles; Tiled's JSON.
- Menus: vertical bars, a nine-slice filled part of the way, lists of things other than
  text, wipes and cross-fades.
- Four bones per corner (a new file version and a slower bending loop); fewer animation
  updates for characters far away; levels of detail for meshes with bones.
- Box colliders that turn with their entity; characters that stand on moving platforms; the
  kind of surface a ray hit; climbing down, round corners and across gaps.
- The converter cutting a level into tiles by itself.

### Sound, saves and controllers

- **Compressed sounds.** Sounds in memory take 48,000 bytes a second (16 bits at 24,000
  samples a second); the examples keep between 4 KB (`music`) and 260 KB (`jukebox`) of them.
  The sound chip's own format (ADPCM, 4 bits a sample, about 3.5 to 1) would make that 260 KB
  into 74 KB, and a minute of speech 0.8 MB instead of 2.9 MB. It needs either the chip's own
  voices (no mixing on the CPU, but a second path beside the mixer, on the console only,
  without the mixer's fades, groups and level meter) or a decoder in the software mixer (the
  same everywhere, more work per sample). To decide after the mixer has been timed on a
  console: see [Sound and music](audio.md#what-sounds-weigh-and-compressed-sounds).
- Saves: a date from the console's clock, an icon of the game's own, the card in slot 2.
- The multitap, for more than two controllers; a gamepad in the PC build's window.

### Tools and finish

- Time per system in the debug overlay (it would mean wrapping every system).
- A 32-bit PC build, so that heap use on a PC matches the console byte for byte; today the
  limit counts requested bytes, and the console's allocator adds overhead on top.
- A Rust version of each PS2SDK piece still linked ([what is still
  C](ARCHITECTURE.md)), when it can pass the same test.
- Dropping `tools/r5900-fixup.py`, once Rust ships an LLVM with the R5900's float-compare
  fixes.
- **For 1.0.0:** a run of every test on an NTSC console, a ten-minute soak test, and a try
  of the PC window on Windows.

## Known limits and risks

- More video memory than 4 MB (`PS2_VRAM_MB`, `?vram=`, `vram_mb`) exists on a PC and the
  web only, as an experiment: a real chip's registers address 4 MB and no more, so
  nothing that needs it can run on a console. It has not been near one, and cannot be.
- `bevy_input` 0.20.1's gamepad support does not build without Bevy's reflection; a
  one-line local fix (`patches/bevy_input`) keeps reflection out until Bevy has it.
- Two 640x512 32-bit frame buffers use 2.5 MB of the 4 MB of video memory; with the 16-bit
  depth buffer about 0.9 MB is left for textures in a 3D game.
- A long soak test (10 minutes of steady frame rate) has not been run yet.
- Bevy's full feature set will not fit: reflection, scenes, the stock renderer, UI and audio
  need `std` or far more memory. This project uses Bevy's core and supplies its own plugins.

- A program that hangs can now always be reset over the network, but a crash of the console's
  kernel itself still needs someone to press the button.
- No disc image has been started on a console since 0.8.0 (Pebble Rally, from OPL), and
  nothing has been loaded from a USB stick.
- A stack overflow on the console is noticed at the next frame and reported as a panic
  (a guard at the end of the stack), not at the moment it happens; the PC build catches
  it at once, the web build is more lenient than the console.
- Loading from a disc has never been timed. One read of 64 KB or one large texture still
  stops the picture for as long as it takes.
- With a 16-bit depth buffer, distant surfaces close together can flicker; keep the
  camera's far distance within about 200 times its near distance.
