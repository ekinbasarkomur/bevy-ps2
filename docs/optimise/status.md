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

| Status | Rows |
|---|---|
| built, run on a console | 20 |
| built, not run on a console | 16 |
| partly built | 30 |
| not built | 40 |
| decided against | 0 (parts of rows are: dot products and particles on VU0) |
| **total** | **106** |

By page:

| Page | Rows | Run on a console | Not run on a console | Partly | Not built |
|---|---|---|---|---|---|
| [The main CPU](cpu-and-memory.md) (measuring, code and data) | 19 | 5 | 4 | 7 | 3 |
| [Collision](collision.md) | 13 | 1 | 5 | 1 | 6 |
| [Physics](physics.md) | 10 | 0 | 3 | 0 | 7 |
| [Animation](animation.md) | 5 | 1 | 1 | 2 | 1 |
| [Vector unit 1](vu1.md) | 18 | 6 | 0 | 7 | 5 |
| [Vector unit 0](vu0.md) | 3 | 2 | 0 | 0 | 1 |
| [The graphics chip](gs.md) | 18 | 3 | 0 | 8 | 7 |
| [Memory and loading](memory-and-loading.md) | 10 | 0 | 4 | 4 | 2 |
| [Program size](program-size.md) | 3 | 2 | 0 | 0 | 1 |
| [What does not carry over](README.md#what-does-not-carry-over-to-this-hardware) | 7 | 0 | 0 | 0 | 7 |

## The main CPU: measuring

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| The way to try an optimisation | [cpu](cpu-and-memory.md#the-way-to-try-an-optimisation) | — | partly built | [Performance](../performance.md#a-way-of-working): measure, change one thing, measure again, write it down. Missing: two runs to see the noise; mean and worst written apart | the record is the changelog | — |
| Frame counters | [cpu](cpu-and-memory.md#frame-counters) | EE | built, run on a console | `FrameStats`, `Profile` (`crates/bevy_ps2/src/render.rs`); changelog 0.10.0; the list in [the frame counters](README.md#the-frame-counters) | the engine has more than the catalog lists; still no bone time of its own | `work_micros` |
| On-screen meters, debug drawing, pausing the frame, the fly camera | [cpu](cpu-and-memory.md#on-screen-meters-debug-drawing-pausing-the-frame) | EE, GS | built, not run on a console | `DebugPlugin` ([Debugging](../debugging.md)); changelog 0.11.0 | merged (the catalog says on a branch) | — |
| Timing one function | [cpu](cpu-and-memory.md#timing-one-function) | EE | built, run on a console | `ps2_rt::time::measure`; [the physics trial](../physics-trial.md) | — | `update_micros` |
| Counting without a console: the R5900 interpreter | [cpu](cpu-and-memory.md#counting-without-a-console-the-r5900-interpreter) | tools | not built | in the research, not in this repository | — | — |
| Unit cost table | [cpu](cpu-and-memory.md#unit-cost-table) | — | partly built | [What things cost](../performance.md#what-things-cost); no ray, sweep, bent corner, particle, full-screen layer | — | — |
| Watching the worst frame | [cpu](cpu-and-memory.md#watching-the-worst-frame) | EE | partly built | the frame log's `max` ([Measuring a whole run](../performance.md#measuring-a-whole-run)) | **differs**: over a fixed run, not a rolling window | frame log |
| Replaying recorded input | [cpu](cpu-and-memory.md#replaying-recorded-input) | EE | built, not run on a console | `Recording` (`crates/bevy_ps2/src/record.rs`); `examples/players` | — | — |

## The main CPU: code and data

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| What a cache miss is | [cpu](cpu-and-memory.md#what-a-cache-miss-is) | EE | partly built | explained in [Caches and the scratchpad](../ps2-explained.md#caches-and-the-scratchpad); nothing counts misses | — | none for misses |
| Keeping the hot path small | [cpu](cpu-and-memory.md#keeping-the-hot-path-small) | EE, build | partly built | 27 frame functions `#[optimize(speed)]` ([Build settings](../build-settings.md)); rare paths `#[inline(never)]`; jobs (`jobs.rs`); no check of a loop's size against 16 KB | — | none for instruction-cache misses |
| Keeping data in contiguous arrays | [cpu](cpu-and-memory.md#keeping-data-in-contiguous-arrays) | EE | partly built | `Overlaps` in one array (`collide.rs`); `Vec3A` in hot data | **differs**: the level's grid keeps a list per cell, not two flat arrays | none for data misses |
| The scratchpad | [cpu](cpu-and-memory.md#the-scratchpad) | EE | not built | searched `scratchpad`, `0x70000000` | — | none |
| No allocation during a step | [cpu](cpu-and-memory.md#no-allocation-during-a-step) | EE | built, not run on a console | the rule ([Performance](../performance.md#game-code)); fixed capacities in `Overlaps`, `DebugDraw`, emitters, the frame log | **differs**: the physics trial's contact lists grow in a step (up to 7.5 KiB *(console)*) | `heap::used`, `peak`; no count of allocations |
| Floats: f32 only, the hardware square root, fast trigonometry | [cpu](cpu-and-memory.md#floats-f32-only-the-hardware-square-root-fast-trigonometry) | EE | built, run on a console | `ps2_rt::float` (`float.rs`); changelog 0.8.0; `examples/selftest`; one push-out in `scene.rs` still takes Bevy's square root | — | — |
| Float differences and tolerant tests | [cpu](cpu-and-memory.md#float-differences-and-tolerant-tests) | EE | built, run on a console | [Testing](../testing.md#writing-checks); the physics trial's checksums *(console)* | — | — |
| Fixed timestep | [cpu](cpu-and-memory.md#fixed-timestep) | EE | built, not run on a console | `Clock::Frame` (`options.rs`), changelog 0.11.0; not the default | **differs**: real time is the default; `Character::walk` takes the seconds that passed | none for how far a body moves in a step |
| Spreading work over frames | [cpu](cpu-and-memory.md#spreading-work-over-frames) | EE | not built | searched `stagger`, `round robin`, `frame % `; a game can do it itself | — | none for queries |
| Refusing when over budget | [cpu](cpu-and-memory.md#refusing-when-over-budget) | EE | partly built | `Overlaps::dropped()`, `DebugDraw::dropped()`, emitters' capacity; no physics budget | — | `Overlaps::dropped()`, `DebugDraw::dropped()` |
| Bevy's own cost, and using it cheaply | [cpu](cpu-and-memory.md#bevys-own-cost-and-using-it-cheaply) | EE, build | built, run on a console | [What things cost](../performance.md#what-things-cost) (`ecs-bench`, empty frame 297 µs *(console)*); changelog 0.10.0 (transforms), 0.11.0 (reflection off, about 430 KiB of a console program, measured on a Mac) | the catalog's 0.5 MB for reflection is an old estimate | `early_micros`, `late_micros` |

## Collision and queries

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| Grid for level collision | [collision](collision.md#grid-for-level-collision) | EE | built, run on a console | `Collision` (`scene.rs`): 4 m cells; `ground`, `push_out` in `scene` *(console)*; rays and segments 0.11.0, not run on a console | **differs**: a list per cell, built on the console, cell 4 m unless the game takes the converter's (`Scenes::use_converter_cells`) | `CollisionStats` for queries; the build prints the triangles a cell |
| Quantised bounding-volume tree | [collision](collision.md#quantised-bounding-volume-tree) | EE, converter | partly built | only in the physics trial, float nodes of 32 bytes, built at start-up (`own.rs`) | **differs**: not quantised, not built in the converter | a converter report of triangles a cell (not built) |
| Height map | [collision](collision.md#height-map) | EE, converter | not built | searched `heightmap`, `heightfield` | — | `heap::used`, `peak` |
| Storing triangles small | [collision](collision.md#storing-triangles-small) | EE, converter | not built | `Vec<[Vec3; 3]>`, 36 bytes a triangle (`scene.rs`) | — | `heap::used`; none for collision's own memory |
| Internal edge fix | [collision](collision.md#internal-edge-fix) | converter, EE | not built | searched `internal edge`, `edge flag`, `seam` | — | `DebugDraw`; contacts not exposed |
| Sphere and capsule sweep | [collision](collision.md#sphere-and-capsule-sweep) | EE | built, not run on a console | `sweep.rs`; `examples/sweeps` (0.12.0 work) | — | — |
| Kinematic character controller | [collision](collision.md#kinematic-character-controller) | EE | built, not run on a console | `Character` (`collide.rs`), 0.11.0; `CharacterShape::Capsule` with the three sweeps, `max_drop`, crouching, `examples/walker` (0.12.0 work), not run on a console | **differs**: the ball is the default; four slide passes, not ten; the edge guard slides along x or z; real time | none (inside `update_micros`) |
| Camera collision | [collision](collision.md#camera-collision) | EE | built, not run on a console | `FollowCamera` with `walls` (`camera.rs`); `.ball(radius)` and `.spring()`, `examples/walker` (0.12.0 work); `console-todo/camera.md` | **differs**: by default a segment and an exponential blend; the ball and the spring are opt-in | — |
| Grid for moving objects | [collision](collision.md#grid-for-moving-objects) | EE, converter | not built | searched `spatial hash`, `SpatialGrid`, `uniform grid` | — | none |
| Finding collider pairs: sort and sweep on one axis | [collision](collision.md#finding-collider-pairs-sort-and-sweep-on-one-axis) | EE | built, not run on a console | `overlaps` (`collide.rs`), 256 pairs | **differs**: a full sort each frame on a fixed x axis | `Overlaps::dropped()`, `pairs().len()` |
| Layers, masks and trigger volumes | [collision](collision.md#layers-masks-and-trigger-volumes) | EE, Blender | built, not run on a console | `Collider.layers`, `mask`, `trigger` (`collide.rs`); [Collision](../collision/colliders-and-triggers.md#colliders-and-layers) | — | — |
| Rays that see colliders, and the surface type | [collision](collision.md#rays-that-see-colliders-and-the-surface-type) | EE, converter | partly built | rays, ball sweeps, balls and capsules against colliders with the entity hit, the level or a collider first, the crosshair (`hits.rs`, `examples/targets`, 0.12.0 work), not run on a console; **the surface type is not built** | `HitStats` (queries, shapes tested) | none |
| Levels with several floors | [collision](collision.md#levels-with-several-floors) | EE, converter | not built | cells hold every floor's triangles (`scene.rs`) | — | none per cell |

## Physics

The engine has no rigid bodies: of these rows only the spring, the ragdoll of points
and sticks and the rope are built in `bevy_ps2`. The [physics trial](../physics-trial.md)
(`crates/physics-trial`, run on a console, not offered to games) has three of the others
in its prototype; the evidence column says which.

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| Why our own physics engine | [physics](physics.md#why-our-own-physics-engine) | EE | not built | three engines measured in the trial *(console)*; no decision written down | — | the trial's step time; none in `FrameStats` |
| Sequential impulses | [physics](physics.md#sequential-impulses-how-the-solver-works) | EE | not built | the trial's prototype has it, run on a console (`own.rs`): 8 passes, warm started | — | awake bodies and contacts (trial only) |
| Sleeping | [physics](physics.md#sleeping) | EE | not built | the trial's prototype has it, with one combined threshold | **differs**: the combined threshold the catalog warns of | awake bodies (trial only) |
| Rolling friction | [physics](physics.md#rolling-friction) | EE | not built | the trial's prototype damps every body's spin by 0.995 a step | **differs**: every body, touching or not | awake bodies (trial only) |
| Limiting contacts and shrinking the solver's data | [physics](physics.md#limiting-contacts-and-shrinking-the-solvers-data) | EE | not built | the trial's contact record is 120 bytes, no cap | — | contacts (trial only) |
| Swept-sphere guard | [physics](physics.md#swept-sphere-guard) | EE | not built | no continuous collision in the trial | **differs**: `Character` cuts its move into pieces instead | none |
| Critically damped spring | [physics](physics.md#critically-damped-spring) | EE | built, not run on a console | `Spring` (`spring.rs`), used by `Climb` (`examples/climb`, 0.12.0 work); the camera's `.spring()` has its own copy | — | none |
| Ragdoll, rope and cloth from particles and sticks | [physics](physics.md#ragdoll-rope-and-cloth-from-particles-and-sticks) | EE, later VU0 | built, run on a console | `Ragdoll` (`ragdoll.rs`), `examples/ragdoll` (a person down steps, a chain), 0.13.0 work | **differs**: holds touching points outside their surfaces every round, and a grip; no cloth | `Ragdoll::speed()`, `stretch()` |
| A rope as one component (points and sticks in a line) | [physics](physics.md#ragdoll-rope-and-cloth-from-particles-and-sticks) | EE, later VU0 | built, run on a console | `Rope` (`rope.rs`), `examples/rope` (18 checks on all three platforms), 0.13.0 work | — | `RopePoints::resting()`, `touches()`, `stretch()` |
| Raycast vehicle | [physics](physics.md#raycast-vehicle) | EE | not built | searched `raycast vehicle`, `suspension`, `wheel`; `rally` has its own simple driving | — | none |

## Animation and characters

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| Skinning, and moving it off the CPU | [animation](animation.md#skinning-and-moving-it-off-the-cpu) | EE, VU0 macro; VU1 later | partly built | `skin.rs`: one bend a position, two bones a corner; sums on VU0, `puppet` 3,970 → 3,434 µs a frame *(console)*; nothing on VU1; bent whether seen or not | — | `late_micros`; none for skinning alone |
| Character made of rigid parts | [animation](animation.md#character-made-of-rigid-parts) | EE, VU1 | built, run on a console | object animation, `examples/scene` on a console (changelog 0.9.0); `BoneAttachment` not run on a console | — | `late_micros`, `vu1_meshes` |
| Two-bone inverse kinematics | [animation](animation.md#two-bone-inverse-kinematics) | EE | built, not run on a console | `ik.rs` (`two_bone_ik`, `FootIk`); `examples/feet` (0.12.0 work) | — | none |
| Animation blending | [animation](animation.md#animation-blending) | EE | partly built | `AnimationBlend` (`animation.rs`), 0.11.0; `AnimationLayers` with `BoneMask` (`layers.rs`, `examples/layers`, 0.13.0 work); `AnimateByState<S>` starts the fades from a game's state component (`anim_states.rs`, `examples/states`, 0.13.0 work); not run on a console; no pose written by code | — | inside `late_micros` |
| Updating far characters less often; fewer animation keys | [animation](animation.md#updating-far-characters-less-often-fewer-animation-keys) | EE, converter | partly built, not run on a console | out of the draw distance a skinned mesh is not bent (`DrawDistance::resting_skins`, [guide](../draw-distance.md#figures-with-bones)); no rate by distance inside it; `gltf2scene.py` reduces no keys | — | `late_micros`; none per character |

## Vector unit 1

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| VU1 program and batches | [vu1](vu1.md#vu1-program-and-batches) | VU1, data path, EE | built, run on a console | `crates/ps2-gs/src/vu1.rs:28` (110 triangles); 70 / 82 cycles a triangle; 900 lit triangles 2.5 ms *(console)* | **differs**: one DMA chain a frame, one wait at the end | `vu1_wait_micros`, `vu1_queue_micros` |
| Sending data without copying | [vu1](vu1.md#sending-data-without-copying) | data path, EE | built, run on a console | `REF` tags, `crates/ps2-gs/src/vu1.rs` | — | `vu1_queue_micros` |
| Frustum culling | [vu1](vu1.md#frustum-culling) | EE | built, run on a console | `Profile::culled_meshes`; the converter cuts a large mesh into pieces (`DrawCell`), and a draw distance leaves the far ones out before the view test (`DrawDistance`, [guide](../draw-distance.md)): 18.3 ms to 8.6 on a ground of 512 m *(console)* | — | `culled_meshes` |
| Occlusion by occluder boxes | [vu1](vu1.md#frustum-culling) | EE | built, run on a console | `Occluder`, `Occlusion` (`crates/bevy_ps2/src/occluders.rs`): what is wholly behind one of the few largest boxes is left out before the view test; `examples/occluders`: 82 % fewer triangles at street level, the picture the same to the pixel, 17.8 ms to 11.8 down the street and up to 2 ms slower where little is hidden *(console)*; [guide](../occluders.md) | — | `OcclusionStats` (`used`, `tested`, `hidden`, `copies`); `late_micros`, `culled_meshes` |
| Clipping and the guard band | [vu1](vu1.md#clipping-and-the-guard-band) | VU1, EE | built, run on a console | [Architecture](../ARCHITECTURE.md#the-vector-unit-vu1); cut pieces stay on the CPU | — | `cpu_micros`, `cpu_meshes`, `cpu_reasons` |
| The ground in tiles, negative scale applied | [vu1](vu1.md#cutting-the-ground-into-tiles-and-applying-negative-scale) | art, EE | partly built | the rule and counters; 0.3 ms *(console)*; the converter does not tile | — | `cpu_micros`, `cpu_reasons` |
| Merging static pieces | [vu1](vu1.md#merging-static-pieces) | art, converter | partly built | by hand; `Mesh::repeated` (`render3d.rs`, *(PC)*); converter splitting: not built | **differs**: also in code | `collect_micros`, `vu1_meshes` |
| Double buffering in VU1 memory | [vu1](vu1.md#double-buffering-in-vu1-memory) | VU1, data path | not built | `crates/ps2-gs/src/vu1.rs` | — | `vu1_wait_micros` over 1 ms |
| Early kick | [vu1](vu1.md#early-kick) | EE, VU1, GS | not built | `crates/bevy_ps2/src/render3d.rs` | — | `vu1_wait_micros`; no overlap counter |
| Triangle strips | [vu1](vu1.md#triangle-strips) | converter, VU1 | not built | searched "strip" | — | `vu1_wait_micros`, `triangles` |
| Program variants per material | [vu1](vu1.md#program-variants-per-material) | VU1 | partly built | `mesh`, `mesh_lit` on a console; `mesh_fog`, `mesh_lit_fog` assembled, checked on a model of VU1, loaded only by a game with fog (`vu1.rs`), not run on a console | — | none at run time |
| Instancing | [vu1](vu1.md#instancing) | EE, VU1 | partly built | level 1: `spawn_prop`, `Instances`, `Mesh::repeated`; level 2 not built | **differs**: `Instances` | `instances` |
| Smaller vertex data | [vu1](vu1.md#smaller-vertex-data) | converter, data path, VU1 | not built | only `UNPACK_V4_32` (`vu1.rs`) | — | heap totals, build report |
| Levels of detail | [vu1](vu1.md#levels-of-detail) | EE, art | built, run on a console (`examples/city`) | `Lod` (`crates/bevy_ps2/src/lod.rs:40`); versions made by the converter (`tools/lod.py`, [guide](../lod.md)) | **differs**: exists (the catalog says not) | `lod_reduced`, build report |
| Impostors and billboards | [vu1](vu1.md#impostors-and-billboards) | GS, converter | partly built | `Billboard` (`billboard.rs:51`); pictures from angles: not built | **differs**: a GS sprite, not a VU1 quad | `billboards` |
| Grass | [vu1](vu1.md#grass) | VU1, converter | not built | searched "grass" | **differs**: the route here is copies of a mesh | — |
| Particles and camera-facing quads | [vu1](vu1.md#particles-and-camera-facing-quads) | EE, GS | built, not run on a console | `Emitter` (`particles.rs:100`); on VU0: decided against ([VU0](../vu0.md#where-the-engine-uses-vu0)) | **differs**: CPU and GS sprites, not a VU1 program | `particles`, `particle_step_micros`, `particle_draw_micros` |
| Scrolling texture coordinates | [vu1](vu1.md#scrolling-texture-coordinates) | VU1 in a game with fog, EE in one without | partly built | `UvScroll` (`render3d.rs`); on a console on the vector unit through the fog programs in a game with fog, drawn by the CPU in one without; not run on a console | merged (the catalog says on a branch) | `cpu_reasons[1]`, shared |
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
| Fewer see-through surfaces, particle budget | [gs](gs.md#fewer-see-through-surfaces-and-a-particle-budget) | GS, EE | partly built | `Emitter::MOST` (`particles.rs`); no shared budget | **differs**: a hard cap, dropped silently | `particles`, `vu1_wait_micros` |
| Blend modes | [gs](gs.md#blend-modes) | GS | built, not run on a console | `Blend` (`render.rs`); `examples/blends` waits for a console | — | inside `vu1_wait_micros` |
| Fog | [gs](gs.md#fog) | VU1, GS | built, run on a console (`examples/city`; its picture not compared) | `Fog` (`render3d.rs`); on a console on the vector unit (`mesh_fog`, `mesh_lit_fog`), checked on a model of VU1; `examples/fog` | **differs**: merged; counted with mirrored meshes | `cpu_micros`, `cpu_meshes` |
| Blob shadow | [gs](gs.md#blob-shadow) | EE, GS | built, run on a console | `BlobShadow` (`render3d.rs`); `dusk` 4.5 ms *(console)*; `fitted()` not run on a console | **differs**: bends at an edge now | — |
| Decals | [gs](gs.md#decals) | EE, GS, converter | not built | searched "decal" | — | — |
| Baked lighting | [gs](gs.md#baked-lighting) | converter, VU1 | partly built | vertex colours, 70 / 82 cycles *(console)*; light maps not built | — | — |
| Sky and clouds | [gs](gs.md#sky-and-clouds) | GS, converter | partly built | `Sky` on a console; `SkyPicture` not; no dome | **differs**: a strip of sprites, not a dome | — |
| Noise | [gs](gs.md#noise) | EE, converter | partly built | `Rng` (`random.rs:25`); no noise function | — | — |
| Bloom | [gs](gs.md#bloom) | GS | not built | searched "bloom" | — | — |
| Light shafts | [gs](gs.md#light-shafts) | GS, EE | not built | searched "light shaft", "god ray" | — | — |
| Multi-pass drawing and water | [gs](gs.md#multi-pass-drawing-and-water) | VU1, GS | not built | only `UvScroll` | — | — |
| 2D: runs of sprites, and text | [gs](gs.md#2d-runs-of-sprites-and-text) | GS | partly built | tile maps and text in runs; each `Sprite` its own run (`render.rs`); 502 quads 2.8 ms *(console)* | **differs**: plain sprites not joined | `draw_2d_micros`, `sprites`, `texts`, `tiles` |
| Split screen | [gs](gs.md#split-screen) | GS, EE | not built | recipe in the [Roadmap](../ROADMAP.md#010x--game-basics) | — | — |

## Memory and loading

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| The memory budgets, and who spends them | [memory](memory-and-loading.md#the-memory-budgets-and-who-spends-them) | EE, tools | partly built | budgets enforced everywhere; totals only; no heap by owner | **differs**: two tools, not one view | `heap::used`, `free_texture_kb`, `elf-size` |
| Loading and unloading with marks | [memory](memory-and-loading.md#loading-and-unloading-levels-with-marks) | EE | built, not run on a console | `Levels::switch_to` (`levels.rs:84`), `Scenes::unload_since` (`scene.rs`); same to the byte *(PC)* | **differs**: marks on `Scenes`, `Display`, `Meshes` | `heap::used`, `free_texture_kb` |
| Loading a part each frame | [memory](memory-and-loading.md#loading-a-part-each-frame) | EE | built, not run on a console | `Loading` (`scene.rs`), 64 KB parts | — | none for a read's time |
| A reader thread | [memory](memory-and-loading.md#a-reader-thread) | EE, IOP | not built | searched `CreateThread` | — | none |
| A level in tiles | [memory](memory-and-loading.md#a-level-in-tiles) | converter, EE | built, not run on a console | `Tiles` (`tiles.rs`); tiles made in Blender, not cut by the converter | — | `TileStats` |
| Streaming the world | [memory](memory-and-loading.md#streaming-the-world) | EE, IOP | built; on a console only with files through the network | `Tiles`: load and spawn radii, fixed slots, versions by distance; 59 KB heap and 2 KB video a 128 m tile, at most 6 ms loading a frame; no reader thread | — | `TileStats` |
| Fixed pools | [memory](memory-and-loading.md#fixed-pools) | EE | partly built | fixed capacities inside features; no general pool | — | `Overlaps::dropped()` |
| A budget per level, modules as features | [memory](memory-and-loading.md#a-budget-per-level-and-modules-as-features) | build, EE | partly built | cargo features and jobs; no per-level capacities | — | — |
| Heavy work in the converter | [memory](memory-and-loading.md#doing-the-heavy-work-in-the-converter) | converter | partly built | palettes, VU1 layout, LOD names, automatic LOD versions, report; the collision grid is built on the console | — | build report |
| Sound memory and music (ADPCM) | [memory](memory-and-loading.md#sound-memory-and-music-adpcm) | SPU2, EE | not built | [Roadmap](../ROADMAP.md#0110--a-complete-game): "Not started" | — | none per sound |

## Program size

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| Making the program smaller | [size](program-size.md#making-the-program-smaller) | build | built, run on a console | `size-by-crate.py`; four parts of Bevy left out, `rally` 2,823 → 2,111 KiB *(console)*; [build settings](../build-settings.md) | **differs**: `opt-level = 2` stays the default; size is a choice | `elf-size`, size guard |
| Why an unused feature's code stays | [size](program-size.md#why-an-unused-features-code-stays) | build, EE | built, run on a console | jobs (`crates/bevy_ps2/src/jobs.rs`); [Program size, section 2](../inside/program-size.md#2-the-fix-features-become-jobs) | merged (the catalog says on a branch) | size guard |
| Program chaining and code overlays | [size](program-size.md#program-chaining-and-code-overlays) | EE | not built | searched `LoadExecPS2`, `ExecPS2` | — | `elf-size` |

## What does not carry over

The catalog's own verdict; the repository has no record deciding them.

| Technique | Page | Runs on | Status | Evidence | Differs | Counter |
|---|---|---|---|---|---|---|
| Volumetric clouds | [README](README.md#what-does-not-carry-over-to-this-hardware) | — | not built | none in the repository | — | — |
| Ray marching, distance-function drawing | same | — | not built | none | — | — |
| Decals wrapped at run time | same | — | not built | none | — | — |
| Fluid simulation | same | — | not built | none | — | — |
| Ragdoll with limited joints | same | — | not built | [The physics trial](../physics-trial.md): no joints | — | — |
| Hundreds of awake rigid bodies | same | — | not built | trial engine: 50 bodies 7.48 ms, 100 bodies 18.1 ms a step *(console)* | — | — |
| Bloom by transform, motion blur, screen-space shadows | same | — | not built | none | — | — |

## Phase 1 pieces

The [roadmap](../ROADMAP.md#phases)'s Phase 1, the parkour core of the first game, is six
pieces. Their state on `develop` as of 19 December 2026, before the work started on
branches that night:

| Piece | State | What there is | What is missing |
|---|---|---|---|
| 1. Collision queries | partly built | `Collision::ray`, `segment`, `ground`, `push_out`; colliders, layers and masks; triggers; tests of rays ([Collision](../collision.md)); `ground` and `push_out` ran on a console in `scene` ([the grid](collision.md#grid-for-level-collision)), the rest not | ball and capsule sweeps; overlap of a shape at rest; the level's closest point; a grid per tile with its cell chosen by the converter; a count of queries in `FrameStats`; 100 rays under 2 ms on a console |
| 2. Character and camera | partly built | `Character` (a ball at the waist, steps, slopes, ground snapping), `FollowCamera` that keeps out of walls with a segment ([Cameras](../camera.md#the-right-stick-and-keeping-out-of-walls)); the mouse as the right stick; none run on a console | a capsule; a ledge guard; crouching with a test overhead; moving platforms; the camera's ball sweep; counters |
| 3. Pose tools, two-bone IK | partly built | blending two animations (`AnimationBlend`); bones are entities | two-bone IK; a place to write bones after the animation; feet placed by rays |
| 4. Grab points | not built | — | the converter's scan of `Climbable` edges; a grid of points per tile; vaulting (game side) |
| 5. A body on a spring | not built | — | a critically damped spring and a pendulum; one dynamic capsule held to a grab point |
| 6. Hit queries | partly built | `View::screen_to_ray` (aiming at the screen's centre) | a ray that returns the entity hit; a capsule sweep for a blade |

After that night (20 December 2026), all six are on `develop`, built and checked on a PC
and the web, none run on a console:

| Piece | State | What was built | Still missing |
|---|---|---|---|
| 1. Collision queries | built, not run on a console | ball and capsule sweeps, closest point, overlaps, `CollisionStats`, a cell chosen by the converter (opt-in); `examples/sweeps` | a grid per tile; 100 rays timed on a console |
| 2. Character and camera | built, not run on a console | `CharacterShape::Capsule` in three stages, `max_drop`, crouching with `room_to_stand`; `FollowCamera` tilt, aim, ball sweep, spring; `Hidden`; `examples/walker`. Driven by components: `MoveIntent`, `CharacterState`, `FaceMovement`, `MoveRelativeTo`, `WalkOn`, messages `Jumped`/`Landed`/`HeldAtLedge` (`motor.rs`, job rank `MOVE`); `examples/motor`. Moves that are not a walk, beside the intent: `MoveOverride` (dash, slide, plunge, hold), `MovePush`, `Momentum`, `CharacterState::Driven` (the same job, swapped for a wider one by the first of them); `examples/moves`. From input as a component: `PlayerInput`, `ActionState`, `MoveFromAction` (`action_state.rs`); `examples/actors`. Sensors and following by component: `LineOfSight` with `Seen` and `SightChanged`, looks spread over frames by `every` (`sight.rs`), `GroundProbe`, `SpringFollow`, `Follow2d` (`follow.rs`); `examples/guards` | moving platforms; a ledge guard along diagonal edges |
| 3. Pose tools, two-bone IK | built, not run on a console | `two_bone_ik`, `FootIk` at the job rank `POSE`; `examples/feet` | IK on a console; a rate by distance |
| 4. Grab points | built, not run on a console | the converter writes ledges (`NoGrab`, `Ledge`); `Ledges::near`, `vault_check`; `examples/ledges` | ledges on moving objects |
| 5. A body on a spring | built, not run on a console | `Spring`, `Climb` (along, up, over the top, let go), `HandIk`; `examples/climb` | climbing down, round corners, across gaps; a swinging body |
| 6. Hit queries | partly built | rays, sweeps and areas against colliders, `HitFilter`, `HitOnce`, `View::aimed_at`, aim assist (`Assist`, `FollowCamera::assist`; by property with `AimTarget` and `AimAssist`; not run on a console); as components: `Hitbox`, `HitboxWindow`, `Projectile`, `Launch`, `Shoot`, `AimProbe`, and reactions to hits (`SoundOnHit`, `BurstOnHit`, `FlashOnHit`) ([Hits](../hits.md); not run on a console); damage over an area that falls off with distance (`Blast`, `BlastOnHit`) ([Blasts](../blast.md); `examples/blast`, 26 checks on a PC, the web and a console); what a hit means (health, teams, resistance, the push, what a death does) is outside the engine, in the library `crates/rules` ([Rules are yours](../rules.md); `examples/thicket`, 29 checks); `examples/targets`, `examples/aim`, `examples/aim-targets`, `examples/hitboxes`, `examples/projectiles`, `examples/reactions` | the surface type |
