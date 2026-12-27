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
| | 1. *Collision queries*: rays, ball and capsule sweeps, overlaps and the closest point against the level; a count of queries and their time in `FrameStats`. | 100 rays under 2 ms on a console (a target). |
| | 2. *Character and camera*: a capsule that slides along walls, climbs steps, keeps to slopes, sticks to the ground and stops at ledges; a third-person camera that keeps out of walls with a ball sweep. | A walk round a map of steps and slopes; controller and camera together under 0.5 ms (a target). |
| | 3. *Pose tools*: two-bone inverse kinematics (shoulder, elbow, hand; hip, knee, foot), written over the animation; feet placed on the ground by a ray each. | The character's feet stand on a slope; a hand reaches a given point. |
| | 4. *Grab points*: the converter finds edges of models marked `Climbable` and writes points along them; a game finds the points near it without allocating; vaulting. | The points show in the right places in the debug view; vaulting works. |
| | 5. *A body on a spring*: a critically damped spring and a pendulum; one dynamic capsule with gravity and level collision, held to a grab point. | Climbing hand over hand works and stays steady at 50 and 60 Hz. |
| | 6. *Hit queries*: a ray that also says which entity it hit; a capsule sweep for a blade between two frames. | A shot at the centre of the screen and a swing find their targets. |
| After 1 | **Only when a measurement calls for it**, each with its counter: double buffering in VU1 memory and the early kick (`vu1_wait_micros` over 1 ms); levels of detail and impostors for open maps (`triangles`, `vu1_wait_micros`); skinning on VU1 (bones over budget after VU0); more users of VU0. | Each one shows a gain on a console, before and after, or is taken out again. |
| 2 | **Physics bodies and ragdolls.** Rigid bodies with sleeping and a budget of awake bodies per level, joints, then ragdolls, rope and cloth made of points and sticks (ragdolls, ropes and chains are built, `Ragdoll`, not yet run on a console; cloth and rigid bodies are not). | The bodies a level allows stay inside their time on a console, and all are asleep soon after they come to rest. |
| 3 | **An open world.** The level cut into tiles, each with its mesh, collision, grab points and objects, streamed in by a reader thread as the player moves. | A world larger than memory is crossed on a console without a loading screen. |

## Next

The order below comes from a round of research with reviews (how shipped PS2 games got
their speed, asset pipelines, picture quality, the vector unit at instruction level,
Bevy's cost on this CPU), each report checked by a second reader against the code, the
toolchain and the emulators' sources. Numbers are measurements on a console unless marked
as estimates. Where a frame stands today (Pebble Rally, about 1,060 triangles in 105
meshes): 8.4 ms, of which 2.2 ms game systems, 1.8 ms for 20 meshes cut on the main CPU
(11 of them only because they reach the far plane), 1.4 ms waiting for the vector unit
and the graphics chip, 0.8 ms queueing. (That was before the new vector-unit program and
the cheaper transform pass of 0.10.0; with them the same
frame takes 6.4 ms. The breakdown has not been taken again.)

### 0.10.0 — The vector unit does it all
- **A program without waiting.** *Done (0.10.1):* the VU1 program now takes 70
  cycles a triangle instead of about 300, and its output matches the reference bit for
  bit on a console (`vu1test`).
- **No more cutting on the main CPU.** The new program tests every triangle against the
  view itself (the `clipw` instruction, with a matrix that makes its six bits mean near,
  far and the edges of what the graphics chip can draw) and skips the ones that cross.
  Every visible mesh goes to VU1; only the few crossing triangles are cut on the CPU, and
  the pieces go back through the same program. Depth is clamped at the far distance.
  *Largely done (0.10.1):* the program tests every triangle with `clipw`; a mesh that
  reaches the far distance stays on the vector unit; and a solid mesh that reaches the
  near distance or the sides is drawn there too, with the CPU cutting only the triangles
  that cross. The cut pieces do not go back through the vector unit yet, and see-through
  meshes at the edge are still the CPU's alone.
- **Bit-exact textured triangles off-console.** Shaded (Gouraud) triangles are done: the
  console's colour stepping was measured from 52 dumps and the software model reproduces
  them byte for byte. Texture coordinates are done but for the last bit of a gradient in
  about one triangle in twenty (0.10.1). Depth and fog across a triangle are next, by
  the same method. (Fog is drawn already, from documentation: see below.)
- **Cheaper game systems**: transform propagation that skips what did not move (done,
  0.10.0), a clock
  driven by the vertical blank (written as a choice, `Clock::Frame`: one fixed step per
  TV frame, the same game speed on PAL and NTSC, the same run every time; passes on a
  PC and the web, not run on a console yet; see [Display options](display.md)).
  ~~`bevy_input` without reflection (about 0.5 MB of program, estimated).~~ Done
  (0.11.0): reflection is off, about 430 KiB less in every console program, one of
  four parts of Bevy left out that made `rally` 2,823 → 2,111 KiB on a console; see
  [Program size](inside/program-size.md#41-reflection-off).
- Start drawing while the CPU is still busy; double buffering in VU1 memory when the
  vector unit becomes the limit.

### More for models (unreleased, not run on a console yet)
- Done on PC and web: `Billboard` (a picture that faces the camera, one sprite of the
  graphics chip each, depth-tested), `Lod` (coarser meshes by distance, from `_LOD1`
  names in Blender, with hysteresis), `AnimationBlend` (cross-fade and held blend of two
  animations), `AnimationEvents` (named moments from Blender custom properties or from
  code, sent as messages), `BoneAttachment`, `Instances` (many copies from one entity)
  and `Mesh::repeated` (many copies as one mesh). Guide: [More for models](models.md);
  example: `extras`.
- To do on a console: run `extras`; see that a billboard's depth agrees with the meshes
  around it (the sprite's one depth is worked out on the CPU, the meshes' on the vector
  unit); measure 500 copies as entities, as `Instances` and as one mesh.
- Known limits: `Instances` saves the entities but not the per-copy hand-off to the
  vector unit (that needs a vector-unit program that takes several matrices per batch);
  billboards are drawn after see-through meshes and stay upright when the camera rolls;
  two animations mixed, not more; two bones per corner (four need a new file version
  and a slower bending loop); level of detail by name only for objects with one
  material, and not for boned meshes.

### Levels and loading (unreleased, not run on a console yet)
- Done on PC and web: unloading everything loaded since a mark (scenes, meshes,
  textures, fonts, video memory), ids that go stale instead of dangling, `Levels` to
  switch with one call, `Loading` to bring a level in a part each frame behind a
  loading screen, entities found by their Blender names, named spawn points, markers
  and templates (`Scenes::spawn_prop`). Guide: [Levels and loading](levels.md);
  example: `levels`, which goes round two levels six times and finds memory (from the
  third round on, to the byte), video memory and entity counts the same each time.
- To do on a console: run `levels`; time a level's parts from a disc and over the
  development link; see that `rally` and `scene` cost what they did.
- Known limits: one read of 64 KB or one texture still stops the picture (a reader
  thread would cure it; see music below); unloading one thing from the middle is only
  for what streaming loaded; sounds are not unloaded; the same prop asked for by two
  levels is read again with each.

### Large worlds (unreleased, not run on a console yet)
- Done on PC and web: `Tiles`, a world of square tiles loaded and given back around
  the player a part each frame, in fixed slots (a stretch of video memory each), with
  collision and ledges across tiles as one level and the ledges along tile edges left
  out; objects spawned within a spawn radius and prop files loaded within a larger load
  radius, per object from Blender properties; props in any number of versions by
  distance, only the versions near their distance in memory; `Lod` with any number of
  meshes and a distance beyond which nothing is drawn. Guide: [Large worlds](tiles.md);
  examples `fields`, `streaming`, `lod`.
- To do on a console: build and run the three examples; time a tile's parts from a disc.
- Known limits: no reader thread yet (a part's read stops its frame); the converter
  does not cut a level into tiles; a tile that began loading finishes before it can
  leave.

### Collision and movement (unreleased, not run on a console yet)
- Done on PC and web: rays and segments against a level (`Collision::ray`,
  `Collision::segment`), collision from triangles in code, `Collider`s (ball, box) with
  layers, the `Overlaps` list and its start and end messages, trigger volumes from a
  `Trigger` property in Blender, and a `Character` controller that `hopper`, `scene`
  and the starter now use. Guide: [Collision and movement](collision.md); example:
  `bumps`.
- To do on a console: run `bumps`, `hopper` and `scene`, and measure what 200 colliders
  cost (expected 0.2 to 0.5 ms a frame).
- Known limits: a box collider does not turn with its entity; rays do not see
  colliders; the character feels walls with one ball (it walks under a low beam), and
  does not stand on colliders or moving platforms; no capsule shape; the trigger route
  was tested with a scene file written by hand as glTF, not with one exported from
  Blender.

### 0.10.x — A better picture for free
- ~~Baked lighting: vertex colours from Blender used as they are, three coloured
  directional lights with a sky and ground ambient for what moves.~~ Done (0.10.1):
  an Emission material in Blender is baked (`Mesh3d::unlit`); `Sun`, `Ambient`, and a
  second vector-unit program for them (`examples/dusk`, `vu1test`).
- ~~Blob shadows, a sky backdrop~~ Done (0.10.1): `BlobShadow`, on the floor
  `Collision::ground` finds; `Sky`, three colours that follow the horizon. Scrolling
  texture coordinates (water, lava) were still to do then and are written since: see
  point 4 below. (The vector
  unit reads a mesh's texture points from where they lie, so scrolling needed either an
  offset in its programs or a copy of the mesh's corners rewritten each frame; the
  offset was chosen.)
- **Put off to the next version**, in this order. Each needs its arithmetic measured on
  a console and built into the software model first, so that PC and console draw the
  same pixels:
  1. ~~Blend modes: additive (light, fire, glows), then subtractive, for rectangles,
     sprites and meshes.~~ Written (unreleased): the `Blend` component, from Blender
     by a custom property, `examples/mixes`, [Effects](effects.md). **Not run on a
     console, and the order above was not kept:** the software model's arithmetic for
     the two new modes is from the chip's documentation, not from a measurement. The
     measuring program is written (`examples/blends`); running it on a console and
     correcting the model where they differ is what is left. Also left: a way to
     carry the mode in a vector-unit batch, so that changing it between meshes does
     not wait for the vector unit. (An older, unverified attempt is on the local
     branch `wip/blend-modes` of the machine with the console, with two examples,
     `mixes` and `glow`; compare it with this one there before deleting it.)
  2. ~~Particles as an engine feature: an emitter of fixed size, no allocation per
     frame, drawn in one batch.~~ Written (unreleased): the `Emitter` component, in
     2D and 3D, `examples/embers`, [Effects](particles.md#emitters). **Not run on a
     console**: its times there are not known (the cost table has an empty column),
     and its particles are added to the picture with the arithmetic of point 1. Left
     for later: particles that turn, a picture that changes through a sheet's frames
     over a particle's life, new particles spread along the way of an emitter that
     moves fast, and a packet format with two register writes a particle instead of
     three (the chip's REGLIST form).
  3. Fog by distance. **Built, not run on a console** (unreleased): the `Fog`
     resource, `NoFog`, fog in the software model and on the CPU's triangles, and two
     more vector-unit programs (`mesh_fog.vsm`, `mesh_lit_fog.vsm`), assembled, checked
     on a model of the vector unit, and loaded by a console game the first frame it has
     fog (`examples/fog`). Still to do, all on a console (`console-todo/fog.md`): compare
     the two programs with their references in `vu1test`; measure how the chip steps
     fog across a triangle and how it rounds the mix, and correct the software model;
     measure the frame time with and without fog.
  4. Scrolling texture coordinates. **Written, not run on a console** (unreleased):
     `UvScroll`, an offset in the setup block of the same two new programs, added by
     instructions that used to add zero. The same console steps as for fog; on a
     console it goes to the vector unit only in a game that also has fog.
  5. Bilinear filtering for meshes, if its arithmetic can be measured. **Prepared,
     not measured, not offered:** the measuring program (`examples/bilin`, 51 probes),
     a fitting script (`tools/fit-bilinear.py`) and a candidate in the software model
     that no game can reach are written (unreleased). The session on a console decides:
     if the fit does not converge, the feature is left out.
  6. ~~A picture as the sky; point lights; a blob shadow that bends over an edge.~~
     Done on a PC and the web, **not run on a console yet** (`examples/lantern`):
     `SkyPicture`; `BlobShadow::fitted()`; `PointLight`, one amount of light per mesh
     through the lit program's existing inputs. Still to do: the console run and its
     timings (`console-todo/sky-shadows-lights.md`); point lights exported from
     Blender (glTF gives a point light no range: a rule is needed); a point light
     worked out per corner, which needs a third vector-unit program (the light's
     place and range as inputs, a distance and a division per corner) and so a
     console to assemble and measure it on; spot lights; several pictures side by
     side for a sky that does not repeat.
- Loose ends of what is done: Pebble Rally's frame got about 2.5 % longer with the
  coloured-light work (6.45 to 6.60 ms) and the cause is not known; `dusk` has
  different checksums on PC and console (baked colour over a texture differs by a
  step or two); the last bit of a texture gradient and depth across a triangle are
  unmeasured, and `models` on a PC still differs from the console.
- A 512-pixel-wide framebuffer option (1.5 MB for textures instead of 0.9, a fifth less
  to fill). Looked at with the display options and left out, because it is not a
  contained change. What it takes: `Screen::width` 512 with the display's magnification
  set to match (MAGH 4 instead of 3) and the buffer and depth-buffer places worked out
  from it; the software model showing a 512-wide buffer at a TV's shape (the window and
  the page already scale whatever width they get); every place that takes 640 for
  granted (the 3D guard band, the built-in font's sizes, the examples' checks and all
  five reference checksums, which would need a second set); and a rule for 2D, whose
  pixels become a quarter wider on the TV (the same idea as `Aspect::squeeze`). It needs
  a console to check the picture's place on the TV.
- Progressive scan (480p). Not built. What it takes: a third video mode beside PAL and
  NTSC (`SetGsCrt` non-interlaced, 640x480 at 60 Hz, with its own picture position and
  without the half-line offset between fields), which only component cables carry, so
  the game must ask the player and fall back; everything that reads "512 lines means
  50 Hz" moved to `Display::hz()` (the engine's own places still do); the software model
  told the height. Small in code, but it cannot be tried without a console, a component
  cable and a TV that takes 480p.
- 16-colour textures with a better palette maker.

### 0.10.x — Game basics
- **Display options.** Written, and passing on a PC and on the web (`examples/display`,
  16 checks; [the guide](display.md)); **not run on a console yet.** `DisplaySettings`,
  inserted before the plugin: PAL or NTSC chosen by the game instead of read from the
  console; `Clock::Frame`, a clock that steps one TV frame per update; `Aspect::Wide`, a
  picture for a TV set to 16:9, which can also be switched while the game runs. The
  defaults are what they were. Left to do: the run on a console (a PAL console put into
  60 Hz and back, a wide TV), 480p and the 512-wide frame buffer (below).
- **Time, tweens and random numbers.** Written, and passing on a PC and on the web
  (`examples/tweens`, 21 checks; [the guide](time.md)): `Delay` and `Cooldown`, timers
  that tick by themselves; `Tween`, which moves, turns, scales, colours and fades along
  Bevy's easing curves, in sequences of up to four steps, once, looped or there and
  back; `Rng`, a seeded xorshift32 that gives the same numbers on every platform; and
  Bevy's own `Timer`, `FixedUpdate` and delayed commands checked under this runner.
  **Not run on a console yet**: the example's checks, the look of the curves on a TV
  and what a frame of it costs are still to be taken there. Still to do after that:
  quads, sprites and text drawn turned (a tween of a rotation shows on meshes only).
- **Cameras.** Written, and passing on a PC and on the web (`examples/cameras`, 20
  checks; [the guide](camera.md)): a follow camera that eases, can be swung by the right
  stick and comes forward rather than look through a wall; a fixed camera that watches,
  a camera on a rail of up to eight points, first person; a shake that fades; several
  cameras with a priority, and a glide from one to another along an easing curve; and
  `View`, which turns a point of the world into a point of the screen (a name over a
  head) and a point of the screen into a ray (picking), from the renderer's own matrix.
  `examples/scene`, `examples/hopper` and the starter from `./x new` use the follow
  camera now. **Not run on a console yet**: the example's checks, how the shake and the
  glide look on a TV and what a frame costs are still to be taken there.
- **Split screen** is not built. Today a frame is one clear of the whole screen, one
  pass over the meshes from one camera and one pass over 2D, and the graphics chip's
  scissor and origin (`SCISSOR_1`, `XYOFFSET_1`) are set once, when the screen is
  opened. A second viewport needs: (1) a list of views, each a camera with a rectangle
  of the screen, in place of the one camera the renderer picks; (2) per view, the
  scissor set to the rectangle and the origin moved so that the chip's centre (2048)
  is the rectangle's centre, then the sky and the mesh pass, and both registers put
  back before 2D; (3) the projection's aspect and the vector unit's guard matrix taken
  from the rectangle instead of the screen (the vector-unit program itself need not
  change: it gets its scale per batch); (4) the depth buffer cleared once for all
  views, since they do not overlap; (5) `FrameStats` summed over the views. The mesh
  pass culls, queues and waits for the vector unit once per view, so two views cost
  about twice the 3D time of one: that has to be measured on a console before it is
  offered, which is why it waits. Single-view games must stay byte for byte as they are.

### 0.10.x — Tools that tell you things
- ~~**Debugging in the running game.**~~ Written (after 0.10.1), checked on PC and
  web: `DebugPlugin` behind the `debug` feature, with debug drawing (`DebugDraw`),
  a collider and level collision view, a frame time overlay (`DebugOverlay`), a fly
  camera and pause, single frames and slow motion; see [debugging.md](debugging.md)
  and `examples/debugs`. Still to do: run it on a console (what a screen of debug
  lines and the overlay cost there; whether thin-quad lines look right on a tube TV).
  Not done: time per system (Bevy's diagnostics are not in its `no_std` part, and it
  would mean wrapping every system), the graphics chip's own line primitive (to be
  measured on a console first), boxes turned with their entity.
- A build report: triangles, textures, video memory in real blocks, budget warnings;
  errors for misspelt custom properties and props that do not exist.
- Static level geometry merged into view-sized pieces by the converter, each with its own
  bounding ball. (~~Levels that can be unloaded~~: written, see
  [Levels and loading](#levels-and-loading-unreleased-not-run-on-a-console-yet).)
- Triangle strips, once art is smooth-shaded enough to gain from them (flat-shaded
  meshes gain 1.5x, smooth ones up to 2.9x).

### 0.11.0 — A complete game
- ~~**2D for whole games.**~~ Written (after 0.10.1), checked on PC and web: mirrored
  sprites, sprite sheets and animation, tile maps with collision, a 2D camera with
  parallax, laid-out text and fonts from a picture; see [2d.md](2d.md) and
  `examples/tiles`. Still to do: run it on a console (whether a mirrored sprite is the
  exact mirror there is the open question: the chip's rounding of texture coordinates
  that run backwards has not been measured), and measure a screen of tiles. Not done:
  rotated sprites, smooth scaling, animated tiles, Tiled's JSON.
- ~~**Menus and HUDs.**~~ Written (after 0.10.1), checked on PC and web: `UiPlugin`
  with d-pad menus (buttons, toggles, sliders, scrolling lists), nine-slice panels,
  bars, anchors inside the TV's safe area, a fade between screens and a text box that
  types; see [ui.md](ui.md) and `examples/screens`. Still to do: run it on a console
  (what a full-screen blended sprite costs there, whether the default safe area suits
  real tube TVs, and whether a stretched nine-slice edge shows a seam). Not done:
  vertical bars, a nine-slice filled part of the way, lists of things other than text,
  wipes and cross-fades.
- ~~A game in a repository of its own.~~ Done (after 0.10.1): `./x new <path>` and
  `./x <platform> <path>`; see [own-repository.md](own-repository.md). Still to do: run
  such a game's console build on a console.
- **Saves, finished.** Storing and loading works on a console (0.9.0). Written since
  and **not run on a console yet** (PC and web checks pass, `examples/slots`): saves
  with a version and a checksum, save slots with a summary, deleting and listing,
  settings in a save of their own, free space and the errors for no card, a full card
  and an unformatted one, an autosave with its notice; see [saves.md](saves.md). Still
  to do: run all of that on a console (the calls for the card's state, for reading a
  folder and for removing a file are written from PS2SDK's headers and untried), look
  at the save in the console's browser, try it on OPL's virtual card, a date on a
  save from the console's clock, an icon of the game's own, the card in slot 2, and
  writing without stopping the game.
- **More of sound** (after 0.10.1, **not run on a console yet**): volume controls for
  master, music, effects and voice; fades and music crossfades; sounds placed in the
  world, heard by distance and from their side (`examples/echoes`, 18 checks on PC and
  web). The mixer makes a second stream for frames with a panned sound and is unchanged
  for the others. To do on a console: run `echoes`, time a mono and a stereo frame and
  a crossfade (two files read per frame), and listen for the moment the driver goes
  from one channel to two.
- **Compressed sounds: to decide after that measurement.** Sounds in memory take
  48,000 bytes a second (16 bits at 24,000 samples a second); the examples keep between
  4 KB (`music`) and 260 KB (`jukebox`) of them. The sound chip's own format (ADPCM,
  4 bits a sample, about 3.5 to 1) would make that 260 KB into 74 KB, and a minute of
  speech 0.8 MB instead of 2.9 MB. It needs either the chip's own voices (no mixing on
  the CPU, but a second path beside the mixer, on the console only, without the
  mixer's fades, groups and level meter) or a decoder in the software mixer (the same
  everywhere, more work per sample). Not started; see
  [audio.md](audio.md#what-sounds-weigh-and-compressed-sounds).
- **Music on its own thread.** Music plays from its file today (0.9.0), read a frame's
  worth per frame on the game's thread; a reader thread would keep a slow disc from
  costing frame time.
- **M23 Standing alone.** Started from a memory-card launcher or a burned disc rather than
  ps2link or OPL: reset the I/O processor, carry the drivers inside the program, leave
  cleanly. Verify the disc image on a console.
- **Faster bones.** Meshes with an armature work (after 0.9.0), bent on the main CPU once
  per position; bending on the vector unit would allow larger characters.
- `bevy_state` and `bevy_color` in `Ps2Plugin`'s companion list. (`bevy_state` already
  builds and runs off-console in `examples/menu` and `examples/screens`; it has not been
  on a console. It stays a dependency of the games that want it: see the pause pattern
  in [ui.md](ui/screens.md#pause).)

### 1.0.0 — Finish
- ~~A window on the PC build.~~ Done (after 0.10.1): `./x pc <game> --run` shows the
  game in a window, with the keyboard as the controller and sound from the speakers.
  Left for later: a gamepad there, and a try on Windows.
- An NTSC run of every test; a ten-minute soak test.
- ~~A screen for hardware faults.~~ Done (0.10.1): a CPU fault is caught and reported
  on the TV like a panic, with the address and where in the program (`examples/oops`).
- CI that builds every example on each push. The workflows are in the repository
  (`.github/workflows/`): every example's checks on PC and web, and a build of every PS2
  program. Tests on a console stay a manual step before each release.

## Ongoing

- **Bit-exact textured triangles.** Colour-shaded triangles are exact off-console now
  (`examples/triangle` has the console's checksum everywhere); texture coordinates and
  depth across a triangle are next.
- **Smoother textures.** Bilinear filtering and mipmaps, modelled exactly off-console.
  Bilinear filtering is prepared for its measurement (see 0.10.x above); nothing of
  it can be used yet.
- **4-bit and 16-bit textures**, and a frame mode with half-height buffers, which would
  free 1.25 MB of video memory.
- **A 32-bit PC build**, so heap use on a PC matches the console byte for byte; today the
  limit counts requested bytes, and the console's allocator adds overhead on top.
- **Replace C with Rust.** Each PS2SDK piece still linked (see ARCHITECTURE.md, "What is
  still C") gets a Rust version when it can pass the same test.
- **More controllers**: a second pad, rumble, pressure-sensitive buttons, a dead zone,
  an action map and recorded input are written and pass on PC and web
  (`examples/players`); they have not been run on a console yet, and the order of
  requests to the pad driver for rumble and pressure is the part to try there. The
  multitap is not started.
- **Drop the fixup.** Remove `tools/r5900-fixup.py` once Rust ships an LLVM with the R5900
  float-compare fixes.

## Known limits and risks

- More video memory than 4 MB (`PS2_VRAM_MB`, `?vram=`, `vram_mb`) exists on a PC and the
  web only, as an experiment: a real chip's registers address 4 MB and no more, so
  nothing that needs it can run on a console. It has not been near one, and cannot be.
- `bevy_input` 0.20.1's gamepad support does not build without Bevy's reflection; a
  one-line local fix (`patches/bevy_input`) keeps reflection out until Bevy has it.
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
- A stack overflow on the console is noticed at the next frame and reported as a panic
  (a guard at the end of the stack), not at the moment it happens; the PC build catches
  it at once, the web build is more lenient than the console.
- With a 16-bit depth buffer, distant surfaces close together can flicker; keep the
  camera's far distance within about 200 times its near distance.
