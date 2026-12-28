# Performance

A PlayStation 2 has a 294 MHz CPU. A game holds full frame rate if all of a frame's
work fits in one TV frame: **20 ms** on a PAL console (50 Hz), **16.7 ms** on an NTSC
one (60 Hz). This page is about staying inside that.

Every time on this page was measured on a real console (an SCPH-70004) and is quoted
from the [changelog](../CHANGELOG.md) or the [roadmap](ROADMAP.md). A PC or a browser
cannot tell you anything about speed: they are a different machine, far faster. They
do count the same things (triangles, meshes, which path a mesh took), which is half of
what you need.

## Measure first

[`FrameStats`](reference.md#framestats) is a resource the engine fills in every frame:

```rust
fn meter(stats: Res<FrameStats>) {
    if stats.frame % 50 == 0 {
        println!("work {} us of {} us; {:?}", stats.work_micros, stats.period_micros, stats.profile);
    }
}
```

`work_micros` is the number that must stay under the frame period. If it does not, the
game does not crash: it runs at half the frame rate (and anything that moves by a fixed
amount per frame, rather than by `time.delta_secs()`, slows down).

[`profile`](reference.md#profile) says where the time went:

```text
start of frame ─ early ─ PreUpdate ─ update ─ PostUpdate ─ late ─ drawing: collect, cpu, vu1 queue, vu1 wait ─ 2D
                 └────────────── systems_micros ───────────────┘  └──────── draw_3d_micros ────────────┘
```

| Field | It is high when | What to do |
|---|---|---|
| `early_micros` | Rarely: the clock, the controller, Bevy's bookkeeping | Nothing; an empty Bevy frame is 297 µs in all |
| `update_micros` | Your own systems are expensive | See [Game code](#game-code) |
| `late_micros` | Many animated objects, deep parent-child trees that move, large boned meshes | Fewer keys and objects; smaller skinned meshes |
| `collect_micros` | Very many `Mesh3d` entities | Merge static pieces into fewer meshes |
| `cpu_micros`, `cpu_meshes`, `cpu_reasons` | Meshes at the edge of the view are also being worked on by the main CPU, which cuts the triangles that cross it. The reasons count: reached the near plane / mirrored (negative scale) / reached the sides of what the graphics chip can draw | See [3D](#3d) |
| `vu1_queue_micros`, `vu1_meshes` | Many meshes: each costs a fixed hand-off | Fewer, larger meshes |
| `vu1_wait_micros` | Many triangles, or many large ones: the vector unit and the graphics chip are the limit | Fewer triangles; less overdraw |
| `culled_meshes` | (A count, not a cost: meshes out of view, skipped for almost nothing) | Splitting a level into pieces lets more of it be skipped |
| `culled_2d`, `culled_billboards` | (Counts too: quads and 2D sprites wholly off the screen, and billboards out of view. Nothing is sent to the graphics chip for them) | A scrolling 2D game may leave its whole level spawned: what is off the screen costs its place being worked out and no more |

For each of these, [From symptom to technique](optimise/README.md#from-symptom-to-technique)
in the optimisation catalog lists what to try.

To see these as bars on the TV while the game runs, add `DebugPlugin` and press SELECT + L1 +
R1: [Debugging a running game](debugging.md#3-the-overlay) (it passed on a console; the
overlay itself costs 0.6 ms a frame). `examples/stress` puts these on screen for grids of 16
to 256 meshes, so you can find out on your own console what a scene of a given size costs.

### Measuring a whole run

One frame's numbers jump about. To compare two builds of the same game (a change to the
engine, another [build setting](build-settings.md)), the `frame-log` feature of bevy_ps2 sums every
counter above over a fixed run of frames and prints one block, one line a frame (a
console prints slowly, and a whole block in one frame broke `rally`'s time budget); the
game then goes on:

```sh
PS2_FRAME_LOG=100..700 ./x ps2 rally --release --features=bevy_ps2/frame-log
```

```text
frame-log begin from=100 to=700 frames=600
frame-log work_micros frames=600 mean=4149.5 max=7025
frame-log draw_3d_micros frames=600 mean=4065.3 max=6805
…
frame-log end
```

`PS2_FRAME_LOG=FROM..TO` is read when the game is built (default `100..700`): the frames
from FROM up to, not including, TO. Every timing field of `FrameStats` and `Profile`
gets a line, and so do the counts `triangles`, `cpu_meshes`, `vu1_meshes`,
`culled_meshes` and `particles`, so a run that drew something else shows. Counting
allocates nothing and changes nothing on screen; without the feature none of it is in
the program. The game must keep going by itself to frame TO with nobody at the
controller (`rally`'s computer drivers do). Its own `PS2TEST` line ends a `--test` run,
so end the log before that frame (`rally` checks at frame 450: `100..400`) and the run
gives both the block and the game's verdict. Run without `--test`, the game keeps going
after the block until you stop it. Only a console's numbers
mean anything; on a PC and the web the block only shows that the log works. The size
experiments of [Build settings](build-settings.md#what-each-costs-measured-on-a-console)
were timed with it on a console.

## What things cost

Measured on a console:

| What | Cost | Source |
|---|---|---|
| An empty Bevy `App::update()` | 264 µs | `ecs-bench` |
| 1000 entities, one movement system | 467 µs a frame | `ecs-bench` |
| 5000 entities, one movement system | 1,128 µs a frame: about 170 ns an entity | `ecs-bench` |
| Spawning an entity with two components | 4 µs | `ecs-bench` |
| 502 quads with three systems, input and drawing | 2.8 ms a frame | `quads` |
| 900 lit triangles on the vector unit (smooth, textured, flat) | 2.5 ms a frame | `models` |
| Music from a file, mixed with sound effects | 3.9 ms a frame for the whole example | `music` |
| A walk-around scene from Blender with an animated character and a boned flag | 3.0 ms a frame | `scene` |
| A 3D racing game: about 1,060 triangles in 105 meshes, four cars, sound | 6.92 ms a frame | `rally` |
| A baked level of 900 triangles, three things under coloured lights, two blob shadows, a sky | 4.4 ms a frame |
| 200 more colliders | 1.28 ms a frame | `bumps` |
| 500 particles in 2D, in 3D | 1.7 and 2.7 ms a frame | `embers` |
| 500 crates in view: as entities, as one `Instances`, as one repeated mesh | 21.8, 21.8 and 18.8 ms a frame | `extras` | `dusk` |

The vector-unit program takes 70 cycles a triangle. Other examples took 2.1 to 5 ms of work a
frame there on 27 December 2026; the page of each says its own where it is known. Distances,
occluders and blasts have tables of their own ([The three
distances](distances.md#starting-values), [Occluders](occluders.md),
[Blasts](blast.md#what-it-costs)).

### A frame of an action game

Measured on a console on 28 December 2026 with a third-person action game made with this
engine: a level of 250 objects, a knight of 17 rigid meshes on 16 bones that walks, climbs,
swings and shoots, a camera that follows, a list of controls. Means over 2,893 frames of a
recorded run, before and after the work of that night; both runs drew the same triangles in
every frame, and both had timers in them, which cost a little themselves:

| Part of the frame | Before | After |
|---|---|---|
| The game's own systems (`update_micros`) | 1.04 ms | 1.05 ms |
| Everything after them (`late_micros`) | 3.32 | 2.44 |
| of that, passing transforms down | 0.67 | 0.40 |
| of that, `FootIk` | 0.57 | 0.31 |
| of that, walking (`MoveIntent`) | 0.42 | 0.20 |
| of that, `Ragdoll` (one, mostly asleep) | 0.34 | 0.27 |
| Listing the meshes, and skipping those out of view | 2.0 | 1.5 |
| Cutting the meshes at the edge of the view on the main CPU (`cpu_micros`, 7 meshes) | 10.33 | 10.38 |
| Handing 84 meshes to the vector unit (`vu1_queue_micros`) | 0.98 | 1.06 |
| Waiting for the vector unit (`vu1_wait_micros`) | 0.11 | 0.11 |
| 2D | 0.31 | 0.32 |
| **Work** | **19.42** | **17.95** |
| Frames over 20 ms, each shown for 40 | 991 | 251 |

Half of that frame is the cutting: a ground of large pieces close to the camera. Without it,
no frame of the run is over 13 ms. The vector unit is hardly waited for: this game's limit
is the main CPU. Fewer triangles would gain nothing outside the meshes being cut; fewer
things would.

**What one more of a thing adds to a frame**, standing still in the open in the same game
(means of 40 frames; the cutting's own time taken out):

| One more | In view | Out of view |
|---|---|---|
| Enemy as in `guards`: model, animations by state, walking, sight, a blade, a hit area | 0.9 to 1.1 ms | 0.7 ms |
| The same with everything the player's knight has: feet and hands placed, layers, a gun | 1.4 | 1.1 |
| Figure of 17 meshes that only stands there | 0.45 | |
| Ragdoll, awake | 1.2 to 1.4 | |

| Effect | Adds |
|---|---|
| 100 particles; 300; 500 | 0.6 ms; 1.6; 2.7 |
| The same 300 or 500, large and over much of the screen | 0.3 to 0.4 more |
| Fire: 38 see-through squares, about ten deep, over a quarter of the screen | 1.5 |
| `Fog` | 0.7 |
| `Blast` that reaches six enemies | too little to see, beside its sparks |
| Pictures of 128 x 128 in 256 colours on the ground and the knight | 0.3 |
| A neighbouring tile while it loads (5 to 6 s through the network) | 4.8: what `Tiles::budget_micros` allows, 4,000 unless set |

An enemy out of view still thinks, walks and is animated, for three quarters of its price.
What is far away is better not there at all: that is the
[spawn radius](distances.md#the-three-distances-in-code).

**A budget from this.** In the open, that game without its cutting is at 7.3 ms (7.6 on
average over the run, 11.0 in its worst hundredth, 12.4 at the worst). So of the 20 ms:

| | In the open | At the worst moment |
|---|---|---|
| The game as it is, without cutting | 7.3 ms | 12.4 ms |
| Kept free | 1 | 1 |
| Left for cutting and for all that is new | 11.7 | 6.6 |

With 10.5 ms of cutting there is 1 ms left in the open, one enemy, and nothing at the worst
moment. Every millisecond taken off the cutting (cut the ground into smaller pieces, or see
[3D](#3d)) is an enemy, or 180 particles. The costs add up well as long as
`vu1_wait_micros` stays low; past that the graphics chip is a second limit.

**Later the same day**, on the same recorded run, the cutting took half as long (`cpu_micros`
5.0 ms) and the vector unit began to draw while the main CPU was still working
([Early kick](optimise/vu1.md#early-kick)). The game had been given textures, a sky, haze,
grass, blob shadows and particles for its attacks in the meantime, 9,000 triangles a frame
instead of 5,200:

| Every tenth frame of the run | Work, mean | Worst | Over 20 ms |
|---|---|---|---|
| The plain game, with the faster cutting | 13.6 ms | 16.5 ms | 0 of 290 |
| The textured one with particles | 21.7 | 26.2 | 198 |
| The same, with the early start of the vector unit | 17.0 | 21.6 | 7 |

Memory, for scale: an empty `App` uses 43 KB of heap and 5000 entities 693 KB, out of
26 MiB.

## 2D

- **Quads are cheap.** A quad is one component read on the CPU and one rectangle for the
  graphics chip. Hundreds are fine (see the table).
- **Sprites cost video memory, not much time.** What limits them is the 4 MB of video
  memory: 1.5 MB for textures in a 2D game. A picture with at most 256 colours is stored
  as a palette texture, a quarter of the size; the build reduces `.png` files to that
  unless you name them `.full.png`.
- **Large blended areas cost fill rate.** A half-transparent sprite the size of the
  screen makes the graphics chip read and write every pixel again. A few are fine;
  layers of them are not.
- **Text is sprites**, one per character. Change `text.text` only when the words change:
  `format!` allocates, and writing to a component marks it as changed.
- **Do not spawn and despawn every frame.** Keep a pool and reuse it, as
  `examples/sparks` does with its particles.
- **Particles: use an `Emitter`**, which has no entity per particle and sends 3 register
  writes for each (5 with a picture). On a console 500 of them in 3D take 2.7 ms: see
  [Particles](particles.md#what-particles-cost).

## 3D

- **The fast path is the vector unit (VU1).** Every solid mesh in view is transformed,
  lit and culled there, from data laid out once; the CPU writes 16 quadwords per batch
  of up to 110 triangles. Reaching the far distance costs nothing extra.
- **The edge of the view costs CPU time.** A mesh that reaches the near distance, or
  the sides of what the graphics chip can address (1023 pixels around the screen's
  centre), is also looked through on the main CPU, which cuts and draws the triangles
  that cross the edge; the vector unit draws the rest. A see-through mesh at the edge,
  and a mirrored one (a negative scale), are drawn by the CPU entirely.
  `profile.cpu_meshes` and `cpu_reasons` tell you how many and why. The usual case is
  the ground under the camera.
- **Looking through costs little; cutting costs per triangle.** The engine keeps a box
  round every eight triangles of such a mesh and leaves out the boxes that cannot matter.
  A ground of 823 triangles with some 35 to cut takes about 0.8 ms, a bridge of 720 with
  none to cut 0.02 ms *(console)*. So a large ground need not be in tiles for this;
  what counts is how many triangles lie right under the camera or reach far to the
  side of it. Still apply a negative scale in Blender instead of leaving it on the
  object. A see-through mesh at the edge also makes the CPU wait until everything
  before it is drawn, unless nothing of it is in view.
- **Bake the level's light; light only what moves.** A baked mesh (an Emission material in
  Blender, `Mesh3d::unlit`) and a mesh under the one white `Light` take 70 cycles a triangle
  on the vector unit. Coloured lights (`Sun`s with an `Ambient`) take 82, and only for the
  meshes they light. A `BlobShadow` is one floor look-up and twelve triangles on the main CPU;
  the first one in a frame also makes the vector unit finish what it has queued before the
  shadows are drawn (`examples/dusk`: 1108 triangles, two shadows, 4.5 ms a frame). A fitted
  shadow (`BlobShadow::fitted()`) is 9 to 25 floor look-ups, and a `PointLight` is a distance
  per lit mesh in view: neither has been timed by itself on a console yet, so give fitted
  shadows to the few things that need them.
- **Fog and moving textures have vector-unit programs of their own.** A mesh under a `Fog`, or
  with a `UvScroll` that has moved, needs one of two more programs (`mesh_fog.vsm`,
  `mesh_lit_fog.vsm`). They take 73 cycles a triangle instead of 70, and 85 instead of 82 with
  coloured lights (on a model of the vector unit). On a console 187 triangles took 1.29 ms
  with fog and 1.18 without. The first `Fog` of a game loads them, and from then on fogged
  meshes and moving textures go to the vector unit. In a game without fog the programs are
  never loaded, and a console draws a mesh with a moving texture on the main CPU: fine for a
  pond, dear for a whole level. See [Fog by distance](effects/fog.md#what-fog-costs) and
  [Textures that move](effects/moving-textures.md).
- **Each mesh has a fixed cost**, so 100 small meshes cost more than one mesh with the
  same triangles. Join static scenery that is seen together; keep apart what can be
  culled separately.
- **Out of view is nearly free**: a mesh whose bounding ball is outside the view is
  skipped before any per-triangle work.
- **See-through meshes** (`AlphaMode::Blend`) are sorted and drawn last; keep them few
  and small on screen. Cut-outs (`AlphaMode::Cutout`) cost almost nothing extra.
- **Bones are bent on the main CPU**, once per position of the mesh per frame. A few
  hundred triangles per boned mesh is the guide; a character made of rigid parts
  animated as objects costs no bending.
- **Depth has 16 bits.** Keep the camera's far distance within about 200 times its near
  distance, or distant surfaces flicker through each other.

## Game code

- **`f32`, never `f64`.** The console's FPU is single precision; `f64` runs in slow
  software.
- **Use `ps2_rt::float::{sin, cos, atan2}`** in hot code. The usual maths library works
  these out in double precision.
- **Let the ECS do the looping.** Iterating thousands of components is cheap (170 ns
  each); what costs is what you do per entity.
- **Avoid allocating every frame**: no `format!`, `Vec::new()` or `String` building in
  a system that runs each frame unless something changed. `Local<Vec<_>>` keeps a
  buffer between frames.
- **Matrix maths can run on VU0.** `ps2_rt::vu0` multiplies matrices, transforms
  points and mixes bones on the console's vector unit 0, with glam's results on PC and
  web; keep data you go through every frame in `Vec3A`, `Vec4` or `Mat4` rather than
  `Vec3`, which must be copied first. See [Vector maths on VU0](vu0.md).
- **Things that never move cost nothing to keep still**: transforms are passed down
  only through trees in which something changed.
- **Move by time, not by frame**: `speed * time.delta_secs()`, so the game runs at the
  same speed at 50 and 60 Hz, and keeps its speed (if not its smoothness) when a frame
  is missed. Clamp the step (`.min(0.05)`) where a long frame could throw something
  through a wall; a memory card write is such a frame.

## Memory budgets

| | Budget | What happens over it |
|---|---|---|
| Heap | 26 MiB, on every platform | `OUT OF MEMORY: …` and a panic |
| Program (code and data) | 4 MiB | `./x ps2` fails the build (`elf-size`) |
| Stack | 128 KiB | A panic that says "stack overflow" (checked once a frame on the console) |
| Video memory | 4 MB in all; about 1.5 MB for textures in 2D, 0.9 MB in 3D | `out of video memory: …` and a panic |

### What a game pays for what it does not use

Nothing, is the rule: a game that never spawns a `TileMap` has no tile map code in its
program and spends no time on tile maps. It holds because of how the plugin is built,
and it is easy to break, so this is how it works.

The linker keeps a function only if something it keeps names it. `Ps2Plugin::build`
and the drawing system are in every game, so whatever they name is in every game too:
and a Bevy system, with its queries, is 5 to 30 KB of program wherever it is named.
So the plugin registers only what every game needs (controller reading, drawing,
sound, rumble). Everything else is a *job*
([`jobs.rs`](../crates/bevy_ps2/src/jobs.rs)): a function the plugin runs each frame
from a list, put on the list the first time the game uses the feature. The component
itself does that when it is first added to an entity (`#[component(on_add = ...)]`),
or the method does (`Levels::switch_to`, `Actions::bind`, `Scenes::unload_since`). A
game that never names the type never names the job. The renderer does not query the
optional components either: the jobs hand it plain lists (styled texts, tile maps,
shadows, lamps, bent skins) and the functions that draw them.

Program sizes when that was done, in bytes of code (`.text`) of a release build for
the console (as linked programs: `quads` took 2349 KiB of RAM where it had taken 2922,
`rally` 2825 where it had taken 3099; both are smaller again today, see
[Bevy's own share](#what-a-game-pays-for-what-it-does-not-use) below):

| Example | v0.10.1 | With every new feature registered up front | With jobs |
|---|---|---|---|
| `quads` (the smallest game with the plugin) | 2,063,628 | 2,660,020 | 2,080,788 |
| `cubes` | 2,061,708 | 2,651,828 | 2,075,948 |
| `rally` (a 3D game, a level from Blender) | 2,395,612 | 2,837,876 | 2,560,532 |

The middle column is what twenty features cost every game when each one added its
systems to the plugin: 600 KB. What `quads` still carries over v0.10.1, about 17 KB,
is what cannot be told from the types a game uses: four kinds of message and eleven
resources a game's own systems may ask for at any time (a system that asks for one
that is not there stops the game), a second controller, sound groups, and the list of
jobs itself. `rally`'s growth is its own: its level is read by the scene loader, which
now also builds colliders, props, moving textures and levels of detail from what the
file says, and what a file says is not known when the program is linked.

What it costs in time: three tests a frame of "is anything on this list" and three of "has a
method asked for its job", one test for each `Text` when no `TextStyle` exists, and a call
through a pointer where a feature draws (once per tile map, per sky, per fitted shadow, per
mesh under point lights). Not timed by itself: see
[console-todo/program-size.md](../console-todo/program-size.md).

When adding a feature: no `add_systems` in `Ps2Plugin::build` for it, no query for its
component in `render::draw`; a job, enlisted by the component. `tools/size-guard.py`
fails in CI when `quads` grows ([Testing](testing.md#what-ci-runs)).

**Bevy's own share.** About 2 MB of every game was Bevy and what it is built on. 400 KB
of that was one thing: `App::new()` made Bevy's list of reflected types and entered the
number types and `String` in it, with the code that reads, writes and compares each.
Nothing in a `no_std` game calls it. Reflection is now off unless a game turns on
`bevy_ps2`'s `reflect` feature (bevy_input needed a one-line fix for that, in
`patches/bevy_input`): without it, `App::new()` makes no list, and `rally` went from
2,824 KiB to 2,397 KiB, `quads` from 2,348 KiB to 1,919 KiB. What follows describes a
build with the feature on. [`bevy_ps2::small_app()`](reference.md#small_app)
is the same `App` with the list empty: `quads` built with it has 1,675,132 bytes of
code instead of 2,088,748. `gleamway`, the largest example, uses it (4,324 KiB before,
over the budget; 3,709 KiB with both changes). `App::new()` stays the default in
the other examples and the template: what the tutorial says is what Bevy's own
documentation says.

Three more parts of Bevy are left out the same way. The plugin sets up what Bevy's
`TimePlugin` would (the clocks, fixed steps, delayed commands) itself, without the
system that silences delayed commands at exit: 75 KiB. It fills in each controller's
`Gamepad` itself instead of adding Bevy's `InputPlugin` and its nine gamepad messages
(the two a game uses are kept):
132 KiB, and Bevy's `GamepadSettings` no longer changes anything (the plugin's
[dead zone](input.md#a-dead-zone-for-the-sticks) does that job). And it leaves out Bevy's check that a child's
parent has a `GlobalTransform`, an observer on every insert that could only warn through
a logger no build has: 96 KiB. With reflection off too, `rally` takes 2111 KiB on a
console where it took 2823, `quads` 1633 where it took 2350, and a frame of `rally` is
slightly faster (6.96 ms of work where it was 7.15).

To see what a program is made of, ask the linker for a map and sum it by crate or by
symbol:

```sh
RUSTFLAGS="-C link-arg=-Map=quads.map" cargo rustc -p quads --release --lib \
    --crate-type cdylib --target wasm32-unknown-unknown
```

`ps2_rt::heap::used()` and `peak()` report the heap; `Display::free_texture_kb()` the
video memory left; `./x ps2` prints the program's size at every build, and every build
prints [what the assets take](#the-build-report). The same limits
are enforced on the PC and the web, so memory is the one budget you can check without
a console ([Three platforms](PLATFORMS.md)).

What the program is made of: `python3 tools/size-by-crate.py target/ps2/release/<game>.elf`
lists its size by crate (code, read-only data, data, zeroed data); given two programs it
lists the difference by crate and the 30 symbols that changed most. It reads the ELF
file itself and needs nothing but Python. Read-only data is mostly in constants without
a symbol, so most of it is listed as "(between symbols)". What every example's program
takes, and took in earlier versions: [How large the programs are](program-sizes.md).

A console program can also be made smaller by the compiler: `./x ps2 <game> --release
--opt=size-one-unit` optimises it for size and compiles each crate as one piece: about
40 % smaller for a frame about 9 % slower in `rally`. [Build settings for the
console](build-settings.md) has every setting, what each costs measured on a console,
and how to build a game in all of them at once.

## The build report

Every `./x <platform> <game>` build ends with one line about the game's assets, read
from the files as they were prepared for the console (`target/assets/<game>/`):

```text
report for gallery: 11 meshes, 930 triangles; 2 textures, 4 KB of video memory (880 KB free for textures in 3D); assets 44 KB in 8 files  (--report lists them)
```

A game without asset files gets no line. With `--report` the lists are printed: the ten
largest meshes and the twelve largest textures, the rest summed up.

```text
$ ./x pc gallery --report
report for gallery:
  meshes                                 triangles
    props/PROP_Toadstool.scn  Toadstool        188
    levels/LVL_Gallery.scn  Plinth             156
    …
    total, 11 meshes                           930
  textures                    size   format   video memory
    props/PROP_Crate.0.qoi    32x32  palette       2 KB
    props/PROP_Fern.0.qoi     32x32  palette       2 KB
    total, 2 textures                              4 KB
  video memory: 4,096 KB; on a PAL console 1,520 KB are free for textures in 2D and 880 KB in 3D (NTSC: 1,840 KB and 1,280 KB)
  assets: 44 KB in 8 files (a PS2 has 32.0 MB, 26.0 MB of it for the game's heap)
```

How to read it:

- **Meshes** are those of scene files (`.scn`, named after the object that shows them;
  `Buoy #2` is the second material of `Buoy`) and `.obj` files. The triangles are what
  the files hold, not what a frame draws: an object placed ten times counts once here
  and ten times in `FrameStats::triangles`.
- **Textures**: a picture with at most 256 colours is stored with a palette, one byte a
  pixel; any other takes four. The video memory is counted as the graphics chip hands it
  out, in blocks of 256 bytes, so the numbers are those `Display::free_texture_kb()`
  goes down by. `100x60 (in 128x64)` is a picture padded to the powers of two a texture
  must have.
- **Video memory** is 4 MB. The two screen buffers take 2,560 KB of it on a PAL console,
  a 3D game's depth buffer 640 KB, the built-in font 16 KB. A game with meshes is
  measured against the 3D figure, one without against the 2D one.
- **Program**: on a `ps2` build, the RAM the program takes against its 4 MiB (the same
  number `elf-size` prints, and fails the build over); on a `web` build, the size of the
  `.wasm` file. A PC build has no size worth comparing.

Warnings follow, on every build, with or without `--report`:

| Warning | Meaning |
|---|---|
| `… is 600x300 (in 1024x512): larger than 512x512, the most a texture can be` | Loading that picture panics. Make it smaller |
| `the textures take … of video memory and a console has … free` | They cannot all be loaded at once. Fewer colours (a palette takes a quarter), smaller pictures, or textures freed between levels (`Screen::free_textures` in `ps2-gs`) |
| `the textures take …, close to the … free` | Over four fifths of the budget |
| `the assets are …: more than the 26.0 MB heap` (or `close to`) | They cannot all be in memory at once. Music is played from its file and does not count against the heap, so this one may be a false alarm for a game with long music |
| `the program takes … KiB, close to its budget` | Over nine tenths of the 4 MiB |

The warnings assume that everything is loaded at the same time, and they never fail a
build: a game with several levels may be fine with more than fits at once. The report
works the same for a game [outside the repository](own-repository.md). It has not been
compared with a console build's numbers yet; on the PC, `Display::free_texture_kb()`
agrees with it.

## A way of working

1. Build the scene; run it on the PC or the web for correctness and memory.
2. Run it on the console early, with `FrameStats` printed or on screen (the
   [debug overlay](debugging.md#3-the-overlay) shows it as bars).
3. If `work_micros` is over budget, read `profile`, change the one thing it points at,
   and measure again.
4. Write the number down. The changelog of this project is, in large part, a list of
   such numbers.

When the counters point somewhere and you need a way to make it cheaper,
[Optimising for the console](optimise/README.md) is a catalog of techniques, from the
symptom to the technique, each with whether the engine has it.
