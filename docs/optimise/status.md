# The status table

Part of [Optimising for the console](README.md). Every technique of the catalog on one
page: where it runs, whether this engine has it, the evidence, and the counter that would
call for it.

**Status:** checked against the code on `develop` on 19 December 2026. Five words are
used, and only these:

| Word | Means |
|---|---|
| **built, run on a console** | In the code, and a console measurement or console test is recorded (changelog, a page of this book, `console-todo/`) |
| **built, not run on a console** | In the code; only PC, web or CI tests so far |
| **partly built** | Some of it is there; the row says what is missing |
| **not built** | Searched for, not found (the row's page says what was searched) |
| **decided against** | A decision not to do it is recorded; the row says where |

"Differs" marks a row where the repository does it another way than the catalog
describes; the technique's page says both ways. Which is better is for a measurement to
decide. "Runs on": EE is the main CPU; VU0 and VU1 the vector units; GS the graphics chip;
the data path is DMA and the VIF; the converter is the Blender and asset tools; the build
is the compiler and linker.

## Counts

Of the rows on this page so far (the four pages of the first half are still to come):

| Status | Rows |
|---|---|
| built, run on a console | 12 |
| built, not run on a console | 7 |
| partly built | 23 |
| not built | 25 |
| decided against | 0 (parts of rows are: dot products and particles on VU0) |
| **total** | **67** |

## Measuring, and what does not carry over

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| The way to try an optimisation | [How to use it](README.md#how-to-use-it) | — | partly built | [Performance](../performance.md#a-way-of-working): measure, change one thing, measure again, write it down. Missing: two runs to see the noise; mean and worst written apart | the record is the changelog | — |
| Frame counters | [The frame counters](README.md#the-frame-counters) | EE | built, run on a console | `FrameStats`, `Profile` (`crates/bevy_ps2/src/render.rs:440-516`); changelog 0.10.0 | the engine has more than the catalog lists; still no bone time of its own | `work_micros` |
| Bars on the TV, debug drawing, pause, fly camera | [Ways to measure](README.md#ways-to-measure) | EE, GS | built, not run on a console | `DebugPlugin` ([Debugging](../debugging.md)); changelog 0.11.0 | merged (the catalog says on a branch) | — |
| Timing one function | [Ways to measure](README.md#ways-to-measure) | EE | built, run on a console | `ps2_rt::time::measure`; [the physics trial](../physics-trial.md) | — | `update_micros` |
| Counting without a console (R5900 interpreter) | [Ways to measure](README.md#ways-to-measure) | tools | not built | in the research, not in this repository | — | — |
| A table of unit costs | [Ways to measure](README.md#ways-to-measure) | — | partly built | [What things cost](../performance.md#what-things-cost); no ray, sweep, bent corner, particle, full-screen layer | — | — |
| Watching the worst frame | [Ways to measure](README.md#ways-to-measure) | EE | partly built | the frame log's `max` ([Measuring a whole run](../performance.md#measuring-a-whole-run)) | over a fixed run, not a rolling window | frame log |
| Replaying recorded input | [Ways to measure](README.md#ways-to-measure) | EE | built, not run on a console | `Recording` (`crates/bevy_ps2/src/record.rs`); `examples/players` | — | — |
| Volumetric clouds | [Does not carry over](README.md#what-does-not-carry-over-to-this-hardware) | — | not built | none in the repository | — | — |
| Ray marching, distance-function drawing | same | — | not built | none | — | — |
| Decals wrapped at run time | same | — | not built | none | — | — |
| Fluid simulation | same | — | not built | none | — | — |
| Ragdoll with limited joints | same | — | not built | [The physics trial](../physics-trial.md): no joints | — | — |
| Hundreds of awake rigid bodies | same | — | not built | trial engine: 50 bodies 7.48 ms, 100 bodies 18.1 ms a step *(console)* | — | — |
| Bloom by transform, motion blur, screen-space shadows | same | — | not built | none | — | — |

## The main CPU, collision, physics, animation

<!-- rows from optimise-1 -->

## Vector unit 1

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| VU1 program and batches | [vu1](vu1.md#vu1-program-and-batches) | VU1, data path, EE | built, run on a console | `crates/ps2-gs/src/vu1.rs:28` (110 triangles); 70 / 82 cycles a triangle; 900 lit triangles 2.5 ms *(console)* | **differs**: one DMA chain a frame, one wait at the end | `vu1_wait_micros`, `vu1_queue_micros` |
| Sending data without copying | [vu1](vu1.md#sending-data-without-copying) | data path, EE | built, run on a console | `REF` tags, `crates/ps2-gs/src/vu1.rs:952` | — | `vu1_queue_micros` |
| Frustum culling | [vu1](vu1.md#frustum-culling) | EE | built, run on a console | `Profile::culled_meshes`; converter splitting a level: not built | — | `culled_meshes` |
| Clipping and the guard band | [vu1](vu1.md#clipping-and-the-guard-band) | VU1, EE | built, run on a console | [Architecture](../ARCHITECTURE.md#the-vector-unit-vu1); cut pieces stay on the CPU | — | `cpu_micros`, `cpu_meshes`, `cpu_reasons` |
| The ground in tiles, negative scale applied | [vu1](vu1.md#cutting-the-ground-into-tiles-and-applying-negative-scale) | art, EE | partly built | the rule and counters; 0.3 ms *(console)*; the converter does not tile | — | `cpu_micros`, `cpu_reasons` |
| Merging static pieces | [vu1](vu1.md#merging-static-pieces) | art, converter | partly built | by hand; `Mesh::repeated` (`render3d.rs:568`, *(PC)*); converter splitting: not built | **differs**: also in code | `collect_micros`, `vu1_meshes` |
| Double buffering in VU1 memory | [vu1](vu1.md#double-buffering-in-vu1-memory) | VU1, data path | not built | `crates/ps2-gs/src/vu1.rs:980-982` | — | `vu1_wait_micros` over 1 ms |
| Early kick | [vu1](vu1.md#early-kick) | EE, VU1, GS | not built | `crates/bevy_ps2/src/render3d.rs:1868` | — | `vu1_wait_micros`; no overlap counter |
| Triangle strips | [vu1](vu1.md#triangle-strips) | converter, VU1 | not built | searched "strip" | — | `vu1_wait_micros`, `triangles` |
| Program variants per material | [vu1](vu1.md#program-variants-per-material) | VU1 | partly built | `mesh`, `mesh_lit` on a console; two fog programs not assembled (`vu1.rs:923`) | — | none at run time |
| Instancing | [vu1](vu1.md#instancing) | EE, VU1 | partly built | level 1: `spawn_prop`, `Instances`, `Mesh::repeated`; level 2 not built | **differs**: `Instances` | `instances` |
| Smaller vertex data | [vu1](vu1.md#smaller-vertex-data) | converter, data path, VU1 | not built | only `UNPACK_V4_32` (`vu1.rs:986`) | — | heap totals, build report |
| Levels of detail | [vu1](vu1.md#levels-of-detail) | EE, art | built, not run on a console | `Lod` (`crates/bevy_ps2/src/lod.rs:40`) | **differs**: exists (the catalog says not) | `lod_reduced` |
| Impostors and billboards | [vu1](vu1.md#impostors-and-billboards) | GS, converter | partly built | `Billboard` (`billboard.rs:51`); pictures from angles: not built | **differs**: a GS sprite, not a VU1 quad | `billboards` |
| Grass | [vu1](vu1.md#grass) | VU1, converter | not built | searched "grass" | **differs**: the route here is copies of a mesh | — |
| Particles and camera-facing quads | [vu1](vu1.md#particles-and-camera-facing-quads) | EE, GS | built, not run on a console | `Emitter` (`particles.rs:100`); on VU0: decided against ([VU0](../vu0.md#where-the-engine-uses-vu0)) | **differs**: CPU and GS sprites, not a VU1 program | `particles`, `particle_step_micros`, `particle_draw_micros` |
| Scrolling texture coordinates | [vu1](vu1.md#scrolling-texture-coordinates) | EE today, VU1 planned | partly built | `UvScroll` (`render3d.rs:1087`); on a console drawn by the CPU | merged (the catalog says on a branch) | `cpu_reasons[1]`, shared |
| Splitting large triangles, avoiding tiny ones | [vu1](vu1.md#splitting-large-triangles-avoiding-tiny-ones) | art, converter | partly built | the written rule; no converter step | — | — |

## Vector unit 0

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| VU0 and its two modes | [vu0](vu0.md#vu0-and-its-two-modes) | VU0 | built, run on a console | macro mode ([Vector maths on VU0](../vu0.md#what-vu0-is)) | **differs**: used (the catalog says unused) | — |
| Vector maths in macro mode | [vu0](vu0.md#vector-maths-in-macro-mode) | VU0 macro | built, run on a console | `crates/ps2-rt/src/vu0.rs`; 3–18× a function, `puppet` −12.8 %, `rally` −4.3 % *(console)* | **differs**: transforms, skinning, clipping; dot products left on the FPU | `late_micros`, `work_micros` |
| Small programs in micro mode | [vu0](vu0.md#small-programs-in-micro-mode) | VU0 micro | not built | searched "micro", `VCALLMS` | — | no VU0 counter |

## The graphics chip

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| What the GS does and cannot (16-bit depth) | [gs](gs.md#what-the-gs-does-and-cannot-do) | GS | built, run on a console | [Performance](../performance.md#3d) | — | — |
| Palette textures, 8-bit and 4-bit | [gs](gs.md#palette-textures-8-bit-and-4-bit) | GS, converter | partly built | 8-bit on a console; 4-bit not built | — | `free_texture_kb`, build report |
| Narrow frame buffer, half height | [gs](gs.md#a-narrow-frame-buffer-half-height-buffers) | GS | not built | [Roadmap](../ROADMAP.md#010x--a-better-picture-for-free) | — | `free_texture_kb`, build report |
| Mipmaps and bilinear filtering | [gs](gs.md#mipmaps-and-bilinear-filtering) | GS | partly built | bilinear measuring program and candidate; mipmaps not built | — | — |
| Uploading textures in the frame, sorting by texture | [gs](gs.md#uploading-textures-within-the-frame-sorting-by-texture) | EE, GIF, GS | not built | textures stay from load to unload | **differs**: solids in arrival order on purpose | `free_texture_kb` |
| Fewer see-through surfaces, particle budget | [gs](gs.md#fewer-see-through-surfaces-and-a-particle-budget) | GS, EE | partly built | `Emitter::MOST` (`particles.rs:169`); no shared budget | **differs**: a hard cap, dropped silently | `particles`, `vu1_wait_micros` |
| Blend modes | [gs](gs.md#blend-modes) | GS | built, not run on a console | `Blend` (`render.rs:47`); `examples/blends` waits for a console | — | inside `vu1_wait_micros` |
| Fog | [gs](gs.md#fog) | VU1, GS | partly built | `Fog` (`render3d.rs:1044`); on a console drawn by the CPU | **differs**: merged; counted with mirrored meshes | `cpu_micros`, `cpu_meshes` |
| Blob shadow | [gs](gs.md#blob-shadow) | EE, GS | built, run on a console | `BlobShadow` (`render3d.rs:957`); `dusk` 4.5 ms *(console)*; `fitted()` not run on a console | **differs**: bends at an edge now | — |
| Decals | [gs](gs.md#decals) | EE, GS, converter | not built | searched "decal" | — | — |
| Baked lighting | [gs](gs.md#baked-lighting) | converter, VU1 | partly built | vertex colours, 70 / 82 cycles *(console)*; light maps not built | — | — |
| Sky and clouds | [gs](gs.md#sky-and-clouds) | GS, converter | partly built | `Sky` on a console; `SkyPicture` not; no dome | **differs**: a strip of sprites, not a dome | — |
| Noise | [gs](gs.md#noise) | EE, converter | partly built | `Rng` (`random.rs:25`); no noise function | — | — |
| Bloom | [gs](gs.md#bloom) | GS | not built | searched "bloom" | — | — |
| Light shafts | [gs](gs.md#light-shafts) | GS, EE | not built | searched "light shaft", "god ray" | — | — |
| Multi-pass drawing and water | [gs](gs.md#multi-pass-drawing-and-water) | VU1, GS | not built | only `UvScroll` | — | — |
| 2D: runs of sprites, and text | [gs](gs.md#2d-runs-of-sprites-and-text) | GS | partly built | tile maps and text in runs; each `Sprite` its own run (`render.rs:1080`); 502 quads 2.8 ms *(console)* | **differs**: plain sprites not joined | `draw_2d_micros`, `sprites`, `texts`, `tiles` |
| Split screen | [gs](gs.md#split-screen) | GS, EE | not built | recipe in the [Roadmap](../ROADMAP.md#010x--game-basics) | — | — |

## Memory and loading

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| The memory budgets, and who spends them | [memory](memory-and-loading.md#the-memory-budgets-and-who-spends-them) | EE, tools | partly built | budgets enforced everywhere; totals only; no heap by owner | **differs**: two tools, not one view | `heap::used`, `free_texture_kb`, `elf-size` |
| Loading and unloading with marks | [memory](memory-and-loading.md#loading-and-unloading-levels-with-marks) | EE | built, not run on a console | `Levels::switch_to` (`levels.rs:84`), `Scenes::unload_since` (`scene.rs:1626`); same to the byte *(PC)* | **differs**: marks on `Scenes`, `Display`, `Meshes` | `heap::used`, `free_texture_kb` |
| Loading a part each frame | [memory](memory-and-loading.md#loading-a-part-each-frame) | EE | built, not run on a console | `Loading` (`scene.rs:919-937`), 64 KB parts | — | none for a read's time |
| A reader thread | [memory](memory-and-loading.md#a-reader-thread) | EE, IOP | not built | searched `CreateThread` | — | none |
| A level in tiles | [memory](memory-and-loading.md#a-level-in-tiles) | converter, EE | not built | one grid per level (`scene.rs:1929`) | — | — |
| Streaming the world | [memory](memory-and-loading.md#streaming-the-world) | EE, IOP | not built | [Roadmap](../ROADMAP.md#levels-and-loading-unreleased-not-run-on-a-console-yet) | — | — |
| Fixed pools | [memory](memory-and-loading.md#fixed-pools) | EE | partly built | fixed capacities inside features; no general pool | — | `Overlaps::dropped()` |
| A budget per level, modules as features | [memory](memory-and-loading.md#a-budget-per-level-and-modules-as-features) | build, EE | partly built | cargo features and jobs; no per-level capacities | — | — |
| Heavy work in the converter | [memory](memory-and-loading.md#doing-the-heavy-work-in-the-converter) | converter | partly built | palettes, VU1 layout, LOD names, report; the collision grid is built on the console | — | build report |
| Sound memory and music (ADPCM) | [memory](memory-and-loading.md#sound-memory-and-music-adpcm) | SPU2, EE | not built | [Roadmap](../ROADMAP.md#0110--a-complete-game): "Not started" | — | none per sound |

## Program size

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| Making the program smaller | [size](program-size.md#making-the-program-smaller) | build | built, run on a console | `size-by-crate.py`; four parts of Bevy left out, `rally` 2,823 → 2,111 KiB *(console)*; [build settings](../build-settings.md) | **differs**: `opt-level = 2` stays the default; size is a choice | `elf-size`, size guard |
| Why an unused feature's code stays | [size](program-size.md#why-an-unused-features-code-stays) | build, EE | built, run on a console | jobs (`crates/bevy_ps2/src/jobs.rs`); [Program size, section 2](../inside/program-size.md#2-the-fix-features-become-jobs) | merged (the catalog says on a branch) | size guard |
| Program chaining and code overlays | [size](program-size.md#program-chaining-and-code-overlays) | EE | not built | searched `LoadExecPS2`, `ExecPS2` | — | `elf-size` |

## Phase 1 pieces

The [roadmap](../ROADMAP.md#phases)'s Phase 1, the parkour core of the first game, is six
pieces. Their state on `develop` as of 19 December 2026, before the work started on
branches that night:

| Piece | State | What there is | What is missing |
|---|---|---|---|
| 1. Collision queries | partly built | `Collision::ray`, `segment`, `ground`, `push_out`; colliders, layers and masks; triggers; tests of rays ([Collision](../collision.md)); none run on a console | ball and capsule sweeps; overlap of a shape at rest; the level's closest point; a grid per tile with its cell chosen by the converter; a count of queries in `FrameStats`; 100 rays under 2 ms on a console |
| 2. Character and camera | partly built | `Character` (a ball at the waist, steps, slopes, ground snapping), `FollowCamera` that keeps out of walls with a segment ([Cameras](../camera.md#2-keeping-it-out-of-walls)); the mouse as the right stick; none run on a console | a capsule; a ledge guard; crouching with a test overhead; moving platforms; the camera's ball sweep; counters |
| 3. Pose tools, two-bone IK | partly built | blending two animations (`AnimationBlend`); bones are entities | two-bone IK; a place to write bones after the animation; feet placed by rays |
| 4. Grab points | not built | — | the converter's scan of `Climbable` edges; a grid of points per tile; vaulting (game side) |
| 5. A body on a spring | not built | — | a critically damped spring and a pendulum; one dynamic capsule held to a grab point |
| 6. Hit queries | partly built | `View::screen_to_ray` (aiming at the screen's centre) | a ray that returns the entity hit; a capsule sweep for a blade |
