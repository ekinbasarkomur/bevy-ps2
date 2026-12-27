# The physics trial

One small game, built three times on three physics engines, so that all three can be
run on a real PlayStation 2 and their cost compared. It is an experiment, not a
feature: the engine has no physics yet, and this is how to find out which kind it can
afford.

**Measured on a console on 2026-12-19** (a PAL slim, SCPH-70004, over ps2link): the
prototype and `bullet-physics` run there and pass their self-test; Rapier links, but
its program is larger than the project's memory budget allows, so it was not run. The
figures are under [On the console](#on-the-console-measured). In short: the prototype
is the fastest of the two that ran, and both are slower than the report estimated;
neither fits 50 bodies of this scene into the 2 to 4 ms a game has for physics.

| Example | Engine | Branch |
|---|---|---|
| `trial-own` | The project's own prototype, 978 lines (`crates/physics-trial/src/own.rs`) | `feat/physics-trial-own`, and both branches below |
| `trial-bullet` | [`bullet-physics`](https://crates.io/crates/bullet-physics) 0.3.0, a Rust port of Bullet, as published | `feat/physics-trial-bullet`, and the branch below |
| `trial-rapier` | [Rapier](https://rapier.rs) 0.36.1 (`rapier3d`), patched to build for the console | `feat/physics-trial-rapier` only |

Rapier needs four patched crates and a compiler switch
(`third_party/physics-trial/README.md` on its branch), which is why it lives on a
branch of its own that is not meant to be merged.

## The game

A walled yard, 12 m square, on slightly uneven ground: a triangle mesh made in code,
288 triangles of ground with bumps of up to 0.3 m and 96 of wall. Boxes (0.5 m cubes)
and balls (0.25 m radius), half and half and 1 kg each, are dropped into it: half of
them as a stack in the middle that topples, the rest scattered. Every starting position
comes from integers, so every engine on every platform starts from the same numbers.
The player rolls one larger, heavier ball (0.35 m, 4 kg) through them.

| | Console | PC window and web |
|---|---|---|
| Roll the ball | Left stick or d-pad | W A S D or arrows |
| Jump | ✕ | Space |
| Fewer / more bodies (10, 25, 50, 100) | L1 / R1 | Q / E |
| Build the scene again | START | Enter |

The body count does not include the player's ball: "10 bodies" is 11 in the engine.

**One physics step is taken per TV frame**: 1/50 s on a PAL display, 1/60 s on an NTSC
one, chosen from the display and not from how long the frame took. If a step does not
fit in a frame, the game slows down. That is the result, not a failure.

The game is `crates/physics-trial`. It knows no engine: it talks to a small trait,
`Backend` (build a world from the ground mesh and a list of bodies, step it, read a
body's position and rotation, add to a body's velocity, count the bodies awake). Each
example is the game with one implementation of that trait and nothing else.

### What it shows

At the top of the screen, renewed twice a second, and on the log once a second:

```text
own: 25 bodies, 12 awake, step mean 44 us worst 100 us (last 50 frames), heap 947 KiB, last step +0 B
```

- **step**: microseconds of the physics step alone, measured with
  `ps2_rt::time::measure` around the engine's step call: mean and worst of the last 50
  frames. Drawing is not in it. The screen also shows `FRAME`, the whole frame's work
  (`FrameStats::work_micros`), which must stay under 20,000 (PAL) or 16,667 (NTSC).
- **awake**: bodies the engine is still simulating.
- **heap**: bytes in use by the whole program, and by how much that changed during the
  last step. The runtime's heap counts bytes, not calls, so *the number of allocations
  in a step is not available*; a step that allocates and frees the same amount shows
  as `+0`.

### The self-test, and the game playing itself

Left alone, the game first tests itself in the style of [Testing](testing.md): 300
frames at each of 10, 25 and 50 bodies. For each count it prints the step's mean and
worst over the 300 frames, the heap the engine's world took, the heap's peak, the
largest change of the heap in one step, and a checksum of all positions at frames 100
and 300. Then it checks, over all 300 frames:

- no body below the ground,
- no body outside the walls,
- no body above the height it was dropped from,
- no huge or non-finite coordinate,

and ends with `PS2TEST status=N`, N being the number of checks that failed. A slow step
fails nothing.

After that it plays by itself, a minute at each body count, steering the ball along a
fixed route through the stack and around the yard and jumping every third second, and
prints a summary each minute. Touching the controller at any time takes over: during
the self-test that abandons the test.

## The engines and their settings

Each engine runs at its own default solver settings. Gravity is 9.81 m/s² downwards,
friction 0.5 and restitution 0 on all three.

| | `trial-own` | `trial-bullet` | `trial-rapier` |
|---|---|---|---|
| Crate | none: a module of `physics-trial` | `bullet-physics` 0.3.0 | `rapier3d` 0.36.1, patched |
| Features | n/a | `default-features = false`, `f32`, `libm` | `default-features = false`, `dim3`, `f32`, `alloc` |
| Licence | MIT (this project) | Zlib | Apache-2.0 (and its patched dependencies: see the README beside them) |
| Solver | Sequential impulses, warm started | Bullet's sequential impulse solver (`SolverInfo::default()`) | Rapier's default (`IntegrationParameters::default()`) |
| Iterations | 8 | 10 | 4 solver iterations, each with 1 internal and 1 stabilisation pass |
| Penetration | pushed out at 0.2 of the depth a step beyond a 0.01 m slop | split impulse; error reduction 0.2; slop 0.005 m | soft contacts (30 Hz, damping ratio 10; 60 Hz against static shapes); allowed error 0.005 m |
| Warm starting | full | 0.85 | 1.0 |
| Sub-steps, CCD | none | none (`step_simulation(dt)`: one step of `dt`) | no sub-steps; CCD off for these bodies |
| Sleeping | an island still for 0.5 s (speed under 0.05) | Bullet's deactivation (thresholds 0.8 linear) | Rapier's default sleeping |
| Step length | the frame's | the frame's | the frame's (`integration_parameters.dt`) |
| Maths | `f32`: add, subtract, multiply, divide, square root | `f32` with some `f64` in the step; `libm` | `f32`; glam and nalgebra |

Known limits of the prototype, kept as they are for this trial: a box touches the mesh
with its eight corners only (right on ground and walls, wrong on a mesh's outward
edges); a ball keeps one contact with the mesh; no continuous collision; no joints.

`bullet-physics` is never asked to cast a ray against the level: the report found that
its ray walks every triangle.

## Figures

### On a PC and on the web: for scale only

Release builds on an Apple M4, PAL timing (50 steps a second), the self-test's 300
frames per count. **A PC says nothing about the console's speed**
([Performance](performance.md)): its caches hide what the console's do not, and the
report expects the three engines to be an order of magnitude apart on the console
while they are level here. The machine was also busy with other builds while these were
taken, so read them to one digit.

Step time, microseconds, mean (worst):

| Engine | Bodies | PC | Web (Node) |
|---|---|---|---|
| own | 10 | 19 (58) | 27 (979) |
| own | 25 | 44 (100) | 44 (112) |
| own | 50 | 106 (197) | 113 (205) |
| bullet | 10 | 47 (96) | 131 (7,467) |
| bullet | 25 | 92 (190) | 162 (4,681) |
| bullet | 50 | 200 (320) | 285 (1,540) |
| rapier | 10 | 70 (1,929) | 286 (27,268) |
| rapier | 25 | 84 (245) | 213 (1,168) |
| rapier | 50 | 194 (1,408) | 565 (3,550) |

PC: the middle one of three runs. Web: one run; its worst steps are the first ones,
while Node is still compiling the program.

Memory on the PC build, which runs under the console's heap limit:

| Engine | Bodies | Heap the world took | Largest heap change in one step | Whole program's heap peak |
|---|---|---|---|---|
| own | 10 / 25 / 50 | 23 / 26 / 31 KiB | 1.9 / 5.6 / 7.5 KiB | 1,034 / 1,142 / 1,321 KiB |
| bullet | 10 / 25 / 50 | 153 / 163 / 185 KiB | 10.8 / 21.0 / 44.0 KiB | 1,305 / 1,442 / 1,703 KiB |
| rapier | 10 / 25 / 50 | 73 / 86 / 111 KiB | 35.6 / 67.7 / 71.7 KiB | 1,646 / 1,968 / 2,454 KiB |

All three grow their heap inside a step at some point (lists that get longer when the
bodies first touch). In a minute of play at 100 bodies the prototype's steps mostly
left the heap as it was; `bullet-physics` and Rapier kept changing it by a few hundred
bytes a step.

### Checksums: is a run the same on PC and web?

| Engine | PC = web | Frame 100 and 300 at 50 bodies, PC | The same, web |
|---|---|---|---|
| own | **yes**, at 10, 25 and 50 bodies, debug and release | `777df319f212fde8`, `c11097cc4ab86f7e` | the same |
| bullet | **no** | `a47f98326233f7ac`, `64193377fcbef697` | `73b385ac56e07324`, `bd2e1cc1631d7324` |
| rapier | **no** | `0efcc36d18d8d18c`, `5bf39f67bcffa54b` | `a6f7b5d2b5400bb0`, `a878011ae20a840a` |

Each engine repeats its own checksums from run to run on one platform. The console is
expected to differ from both for every engine, the prototype included: its FPU rounds
differently, and a pile amplifies that. The checks are therefore about where bodies
may be, never about where exactly they are.

### On the console: measured

A PAL slim (SCPH-70004), programs started over ps2link, 2026-12-19, one run of each.
"Debug" is this project's debug profile, which is optimised too, which is why it is
hardly slower. The estimates are from the physics engine report (instruction and
cache-miss counts turned into time by a model fitted to `ecs-bench`), for *its* scene
and at 1/60 s, and were to be read as right within a factor of two.

The self-test, 300 frames per count at 50 steps a second. Milliseconds a step, mean
(worst):

| Engine | Bodies | Report's estimate, mean | Console, debug | Console, release |
|---|---|---|---|---|
| own | 10 | 0.9 | 1.27 (2.95) | 1.24 (2.92) |
| own | 25 | n/a | 3.56 (7.86) | 3.50 (7.75) |
| own | 50 | 4.2 | 9.92 (14.38) | 9.69 (14.16) |
| bullet | 10 | 3.9 | 3.44 (8.82) | 3.20 (8.62) |
| bullet | 25 | n/a | 8.79 (19.57) | 8.23 (16.97) |
| bullet | 50 | 17 | 22.26 (39.82) | 20.70 (35.38) |
| rapier | 10, 25, 50 | 9.6 / n/a / 34 | not run | not run: over the memory budget |

The game playing itself, release, a minute at each count (the bodies have settled for
part of it, so the means are lower than the self-test's, which is all toppling):

| Engine | Bodies | Step, mean (worst) ms | Awake, least seen | Bodies pushed more than 0.5 m |
|---|---|---|---|---|
| own | 10 | 0.87 (2.88) | | 7 |
| own | 25 | 3.25 (7.92) | | 15 |
| own | 50 | 7.48 (14.15) | | 33 |
| own | 100 | 18.1 (25.8) | 42 of 101, 72 at the end | (no summary: see below) |
| bullet | 10 | 1.65 (8.53) | | 8 |
| bullet | 25 | 4.81 (17.75) | | 21 |
| bullet | 50 | 11.79 (35.32) | | 43 |
| bullet | 100 | 31.3 (68.7) | 18 of 101 | (no summary: see below) |

The 100-body rows are the mean of the once-a-second lines (each a mean of 50 frames)
and the largest of their worsts, over the 56 seconds (own) and 41 seconds (bullet) that
were logged: the run was stopped after five minutes, before the minute's summary line.
At 100 bodies a step is longer than a frame, so the game runs slow and a "minute" of
play takes longer than a minute. In all of it no body went below the ground, outside
the walls or to a huge coordinate, on either engine.

| | Report's estimate | Console |
|---|---|---|
| Program size (`elf-size`), release: own / bullet / rapier | engine adds about 0.1 / 0.8 / 2.6 MiB | 2,484 / 3,144 / **4,973 KiB** of a 4,096 KiB budget |
| Program size, debug: own / bullet / rapier | | 3,203 / 3,990 KiB / not built |
| Size against the prototype's build: bullet / rapier | | +660 KiB / +2,489 KiB |
| Worst step at 50 bodies: own / bullet / rapier | 6.2 / 27 / 48 ms | 14.2 / 35.4 ms / not run |
| Heap the world took, 10 / 25 / 50 bodies | | own 23 / 26 / 31 KiB; bullet 127 / 137 / 156 KiB |
| Largest heap change in one step, 10 / 25 / 50 | | own 1.9 / 5.6 / 7.5 KiB; bullet 10.5 / 20.8 / 43.8 KiB |
| Whole program's heap peak, 10 / 25 / 50 | | own 735 / 767 / 821 KiB; bullet 927 / 994 / 1,121 KiB |
| Does the self-test pass? | | own: 12 of 12, debug and release. bullet: 12 of 12, debug and release. rapier: not run |

Checksums of all positions at frame 100 and 300, console:

| Engine | Bodies | Release | Debug |
|---|---|---|---|
| own | 10 | `a1d079d7340fab73`, `4889b598a21afa97` | `7343fe6fba00a0b8`, `8c48561906e3b1dd` |
| own | 25 | `f49a411b36ef67e3`, `ccc44e163dd7e883` | `557c9a6c445acd78`, `3663aa3baca5ace7` |
| own | 50 | `8aec329d99194d9c`, `764593f79bf5516f` | `4ad3e45414610713`, `a67badc1f23c18a9` |
| bullet | 10 | `39bcb63387c42de3`, `68e0f174e03ab344` | `0592ab1feee24b8f`, `df67446f528f69a3` |
| bullet | 25 | `bdf9b2fb42a77661`, `adbf531076c00e9b` | `64179150f28c8219`, `b99606e7f2db0b01` |
| bullet | 50 | `185b369699a15445`, `a04c917c7469ed11` | `8601f0f98b1c7aa5`, `46150b7a3a72f615` |

They differ from the PC's, as expected. They also differ between the debug and the
release build of the same engine on the same console, which the PC builds of the
prototype do not: on the console the two profiles do not compute the same floats. The
prototype's release checksums were the same in two runs (the self-test, and the
self-test at the start of the minute-long play).

What the console says:

- **Rapier does not fit.** `trial-rapier` links for the console, and its program takes
  4,973 KiB where the project allows 4,096 (`tools/elf-size.py`: 1 MiB kernel, up to
  4 MiB program, 26 MiB heap), so `./x` stops before running it. The engine and what it
  brings add about 2.5 MiB to this small game, close to the report's 2.6. It was not
  run with the check bypassed; its speed on a console is still unmeasured.
- **The prototype is 2 to 2.6 times faster than `bullet-physics`** in the self-test
  (1.2 against 3.2 ms at 10 bodies, 9.7 against 20.7 at 50), with a fifth of the
  world's memory and 660 KiB less program.
- **Both are slower than estimated at 50 bodies**: the prototype 9.7 ms where the
  report said 4.2 (2.3 times), bullet 20.7 where it said 17. At 10 bodies both are
  near their estimates. This yard is not the report's scene, so that is a comparison
  of scale only.
- **Against the room a game has** (2 to 4 ms of a 20 ms frame): the prototype fits 10
  bodies, is at the edge with 25 (3.5 ms mean, 7.8 worst), and does not fit 50.
  `bullet-physics` is at the edge with 10 (3.2 mean, 8.6 worst) and fills a whole
  frame by itself at 50.
- **Worst steps.** Bullet's worst step is 3 to 5 times its mean while bodies are
  falling into each other; the prototype's is about twice its mean.
- **Sleeping is the prototype's weak point here too.** At 100 bodies it started with
  all 101 awake, never had fewer than 42 and was back at 72 when the log ends, with a
  step near 20 ms throughout. Bullet went from 101 awake and 38 ms a step down to 18
  awake, and its last logged second was 10.6 ms a step with 35 awake: once the pile
  has settled, bullet at 100 bodies is cheaper than the prototype, although its mean
  over the logged time is 1.7 times the prototype's. Fixing the prototype's sleeping
  (below) is the first thing to do if it stays.

## Running it on the console

On the machine with Docker and the console on the network (the Raspberry Pi), with
ps2link on the console's screen and its address in `PS2HOSTNAME`:

```sh
git fetch origin

# The prototype and bullet-physics
git switch feat/physics-trial-bullet
./x ps2 trial-own    --release --test
./x ps2 trial-bullet --release --test

# Rapier: its own branch, which also has the other two. The first build here
# compiles nearly everything again (see below).
git switch feat/physics-trial-rapier
./x ps2 trial-rapier --release --test
```

Each `--test` run takes about twenty seconds on the console (900 frames), prints the
figures and ends at `PS2TEST status=0`. The log stays in
`target/ps2/release/<name>.elf.log`; the `elf-size` line of the build is the program
size. Debug builds (`./x ps2 trial-own --test`) are worth one run each as well.

To play, or to watch it play itself and read the figures at 100 bodies:

```sh
./x ps2 trial-own --release --run       # likewise trial-bullet, trial-rapier
```

The self-test runs first; touch the controller to skip it. L1 and R1 change the body
count, and the log prints a line a second.

On a PC: `./x pc trial-own --run` (a window; the keyboard and mouse are the controller),
`./x pc trial-own --test`, `./x web trial-own --test`.

### What the Rapier branch changes outside its own files

- `Cargo.toml` (root): a `[patch.crates-io]` section pointing at the four crates in
  `third_party/physics-trial/`. It replaces `downcast-rs` for Bevy as well.
- `.cargo/config.toml`: `profile-rustflags = true` under `[unstable]`, and
  `--cfg portable_atomic_unstable_coerce_unsized` as a profile flag for the package
  `portable-atomic-util` only, in the `dev` and `release` profiles. `./x` is not
  changed. Bevy depends on that package too, so on this branch nearly everything is
  compiled again, once per platform and profile.
- `Cargo.lock`.

The existing examples build and pass on that branch on a PC (`cubes` still gives its
reference checksum).

## What was checked, and what was not

| | own | bullet | rapier |
|---|---|---|---|
| PC self-test, debug and release | pass | pass | pass |
| Web self-test, debug and release | pass | pass | pass |
| Compiled for the console (`cargo rustc … --target ps2-ee.json`, debug and release) | yes | yes | yes |
| Linked for the console, size measured (release) | yes: 2,484 KiB | yes: 3,144 KiB | yes: 4,973 KiB, over the 4,096 KiB budget |
| Run on a console, self-test, debug and release | pass, 12 of 12 | pass, 12 of 12 | **no**: over the budget, not run |
| A minute of self-play at each of 10, 25, 50 bodies on a console | yes | yes | **no** |
| Played by a person | **no** | **no** | **no** |

The PC and web rows, and the table below, were written on a machine without Docker and
without a console; the console rows were added from a run on the real machine
(2026-12-19). "Played" here
means the game played itself, headless, for a minute at each of 10, 25, 50 and 100
bodies, and its log and a few saved pictures were read:

| Engine | Bodies | Ball rolled | Jumps (highest) | Bodies pushed more than 0.5 m | Step, mean (worst) µs | Awake, least seen |
|---|---|---|---|---|---|---|
| own | 10 | 274 m | 13 (1.5 m) | 8 | 20 (275) | |
| own | 25 | 257 m | 10 (1.4 m) | 20 | 48 (4,398) | |
| own | 50 | 230 m | 13 (1.4 m) | 33 | 83 (1,155) | |
| own | 100 | 215 m | 11 (1.3 m) | 50 | 315 (6,161) | 42 of 101 |
| bullet | 10 | 283 m | 11 (1.4 m) | 9 | 24 (651) | |
| bullet | 25 | 269 m | 11 (1.4 m) | 23 | 28 (159) | |
| bullet | 50 | 255 m | 10 (1.4 m) | 40 | 46 (254) | |
| bullet | 100 | 247 m | 15 (1.4 m) | 80 | 126 (478) | 6 of 101 |
| rapier | 10 | 294 m | 11 (1.7 m) | 8 | 18 (145) | |
| rapier | 25 | 283 m | 13 (1.6 m) | 24 | 35 (188) | |
| rapier | 50 | 260 m | 14 (1.7 m) | 42 | 55 (178) | |
| rapier | 100 | 214 m | 10 (1.7 m) | 70 | 93 (287) | 21 of 101 |

In all twelve minutes no body went below the ground, outside the walls or to a huge
coordinate. The ball went where it was steered, knocked the stack over, pushed boxes
and balls about and left the ground when it jumped, on every engine. In pictures saved
from an earlier build the yard, the bodies and the text looked as intended. Whether it
*feels* right in the hand, nobody has tried.

At 100 bodies the prototype was the slowest of the three on the PC: it kept at least
42 bodies awake where the others put most of the yard to sleep. Its rolling balls do
not come to rest on the bumps. On the console, where the report expects each awake
body to cost the others several times more, this may or may not carry over; it is one
of the things to look at there.

## The research's comparison: counted in the R5900 interpreter

**Counted in the R5900 interpreter, not measured on a console.** Before this trial, the
physics engine report behind it compared the candidates without a console: each was
built for the console and run on a Mac in an interpreter that counts instructions and
cache misses, and the counts were turned into time by a model fitted to three console
runs. Its own words: right within a factor of two. On the console (above) the
prototype came out 2.3 times slower than its estimate at 50 bodies, so read these as
"at least this much". Its scene was not this yard.

Estimated milliseconds a step, a falling pile, mean:

| Engine | 10 bodies | 50 bodies | Program it adds | One ray against the level |
|---|---|---|---|---|
| The prototype | 0.9 | 4.2 | 107 KiB | 36 µs |
| `bullet-physics` | 3.9 | 17 | 822 KiB | 6 ms |
| Rapier, patched | 9.6 | 34 | 2,656 KiB | 25 µs |

What else it found, besides the numbers:

- **Rapier pays for its size.** At 10 bodies it ran 4.5 times the prototype's
  instructions with 95 times its instruction-cache misses; about half to 60 % of its
  estimated time was waiting on misses. Its use of `f64` in a step was negligible.
- **Rapier and Parry do not build for the console as published**: they need
  `alloc::sync::Arc`, which a CPU without compare-and-swap does not have. 107 changed
  lines in 24 files of four crates made them build and run.
- **Avian and `bevy_rapier` cannot be used**: both need the whole `bevy` crate with the
  standard library.
- **No C or C++ engine passes the three-platform rule**: the web build has no C library,
  and Jolt has no MIPS support. Bullet and ODE could work on the console and a PC only.
- **`bullet-physics`'s ray is slow because of one fault of the port**: its tree opens
  every node until the first hit, missed or not (99.77 % of a ray's instructions were in
  that one function). Bullet's own tree skips a missed node. The one-line fix was not
  applied or measured, which is why this trial never asks it for a ray.
- **No floats give the same answer on the console and a PC.** Under a model of the
  console's FPU, the prototype's pile differed within 100 steps; tests compare PC with
  web exactly and the console with tolerances (as above).

Which structure to keep a level's triangles in (a grid or a tree) was counted the same
way: [Collision and movement](collision/costs.md#which-structure-for-level-collision-counted-in-the-r5900-interpreter).
How the techniques of a physics engine fit this console, one by one, is in the
[optimisation catalog](optimise/physics.md).

## What to change in the prototype, if it is the one that stays

Not done here: the engine is the one the report measured.

- **Box against mesh.** Corners against triangle planes is right on a floor and wrong
  on an outward edge or a ridge: a box can hang on a bump by a face with no corner
  under it. It needs edge and face contacts against triangles.
- **More than one contact for a ball on the mesh.** With only the deepest one, a ball
  in the corner between ground and wall is held by one surface per step.
- **No allocation in a step.** The contact lists grow when bodies first touch (up to
  7.5 KiB in one step here). Reserve them when the world is built.
- **A proper interface.** Velocity, waking and mass are fields the trial reaches into;
  `World::add` takes a density. Add `set_velocity`, `apply_impulse`, `wake`, per-body
  friction and restitution.
- **Damping that does not depend on the step.** Spin is multiplied by 0.995 a step,
  which is a different amount at 50 and at 60 steps a second.
- **Fast bodies.** Nothing stops a small fast body from passing a wall between two
  steps; speculative contacts would.
- **Sleeping.** Balls on bumpy ground keep rocking under the threshold for a long time
  and keep their island awake; the awake count falls slowly with many balls.
- **The level's tree** is built at start-up and its ray cast is slow (the report: 36 µs
  a ray, estimated). Build it in the asset converter and lay it out for the cache.
- **Broad phase** sweeps along x only: fine for a few dozen bodies in a yard, not for
  a long level.

## Licences

`bullet-physics` is under the Zlib licence; Rapier, Parry under Apache-2.0; rstar and
downcast-rs under MIT or Apache-2.0. If `trial-bullet` is ever merged into a release
branch, `THIRD_PARTY.md` needs a line for `bullet-physics` and its four crates; the
trial did not edit that file.

## The examples of this chapter

### The `trial-own` example

#### What it shows

The physics trial on the project's own prototype engine: a walled yard of boxes and balls,
a larger ball to roll through them, and what a physics step costs.

#### Picture

![The example trial-own on screen](images/examples/trial-own.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc trial-own --run` |
| In a browser | `./x web trial-own --run` |
| On a console | `./x ps2 trial-own --release --run` |
| Its checks | `./x pc trial-own --test`, `./x web trial-own --test`, `./x ps2 trial-own --release --test` |

#### Controls

Left stick or d-pad: roll the ball. Cross: jump. L1 and R1: fewer or more bodies (10, 25,
50, 100). START: build the scene again. Left alone it tests itself, then plays by itself;
touching the controller takes over.

#### What it checks

12 checks (`./x pc trial-own --test`); the program prints each with `ok` or `FAIL`:

- 10 bodies: no body below the ground
- 10 bodies: no body outside the walls
- 10 bodies: no body above where it started
- 10 bodies: no huge coordinate
- 25 bodies: no body below the ground
- 25 bodies: no body outside the walls
- 25 bodies: no body above where it started
- 25 bodies: no huge coordinate
- 50 bodies: no body below the ground
- 50 bodies: no body outside the walls
- 50 bodies: no body above where it started
- 50 bodies: no huge coordinate

Four at each of 10, 25 and 50 bodies (`./x pc trial-own --test`).

#### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Light`](reference.md#light), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`MeshId`](reference.md#meshid),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `physics-trial`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2 (see the guide).

#### Files

`examples/trial-own/src/lib.rs` only says which engine; the game is `crates/physics-trial`.

#### See also

- Guide: [The physics trial](physics-trial.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `trial-bullet` example

#### What it shows

The physics trial on `bullet-physics` 0.3.0, a Rust port of Bullet: the same yard of boxes
and balls as [`trial-own`](#the-trial-own-example), with this engine behind it.

#### Picture

![The example trial-bullet on screen](images/examples/trial-bullet.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc trial-bullet --run` |
| In a browser | `./x web trial-bullet --run` |
| On a console | `./x ps2 trial-bullet --release --run` |
| Its checks | `./x pc trial-bullet --test`, `./x web trial-bullet --test`, `./x ps2 trial-bullet --release --test` |

#### Controls

The same as [`trial-own`](#the-trial-own-example).

#### What it checks

12 checks (`./x pc trial-bullet --test`); the program prints each with `ok` or `FAIL`:

- 10 bodies: no body below the ground
- 10 bodies: no body outside the walls
- 10 bodies: no body above where it started
- 10 bodies: no huge coordinate
- 25 bodies: no body below the ground
- 25 bodies: no body outside the walls
- 25 bodies: no body above where it started
- 25 bodies: no huge coordinate
- 50 bodies: no body below the ground
- 50 bodies: no body outside the walls
- 50 bodies: no body above where it started
- 50 bodies: no huge coordinate

Four at each of 10, 25 and 50 bodies (`./x pc trial-bullet --test`).

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) | `Shape` at `src/lib.rs` line 50 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Light`](reference.md#light), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`MeshId`](reference.md#meshid),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `physics-trial`,
  `bullet-physics`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2 (see the guide).

#### Files

`examples/trial-bullet/src/lib.rs` is the engine behind the game; the game is
`crates/physics-trial`.

#### See also

- Guide: [The physics trial](physics-trial.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
