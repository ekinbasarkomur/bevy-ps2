# Frame counters and the `debugs` example

Numbers tell what a picture cannot: how long a frame took, how many triangles were
drawn, how much memory is left. This page covers the frame counters every game has, and
the `debugs` example that shows the counters and all the debugging tools at work.

## Frame counters

**Why:** "is it fast enough?" and "how much is on screen?" need numbers, and the same
numbers on every machine. [`FrameStats`](../reference.md#framestats) is a resource the
engine fills in every frame with counts and timings of the frame before: how long the
work took, how many triangles, sprites and particles were drawn, and, in its
[`Profile`](../reference.md#profile), where the time went. It is what the
[overlay](../debugging.md#3-the-overlay) shows, what on-screen meters read, and what nearly every
example's checks begin with. There is nothing to switch on: `Ps2Plugin` inserts it, and
it needs no `debug` feature.

### The smallest working code

Ask for it with `Res<FrameStats>`. `examples/quads` prints a line of it once, in the
frame its checks run:

From `examples/quads/src/lib.rs`, lines 165-180:

```rust
if stats.frame != CHECK_FRAME {
    return;
}
let mut t = Checks::new();
let hz = if display.screen.height == 512 { 50 } else { 60 };
let period = 1_000_000 / hz;
println!(
    "frame {}: {} quads, work {} us, period {} us ({} Hz), Time {:.3} s, gamepads {}",
    stats.frame,
    stats.quads,
    stats.work_micros,
    stats.period_micros,
    hz,
    time.elapsed_secs(),
    gamepads.iter().count()
);
```

- `stats.frame` counts the frames shown so far. Comparing it with a fixed number is how
  a system does something in one known frame: here, and in the checks of almost every
  example ([Testing a game](../testing.md#writing-checks)).
- `stats.quads` is a count: how many `Quad`s the last frame drew. Counts are the same
  on every platform, so a check can compare them exactly.
- `stats.work_micros` is the time the last frame's work took, in microseconds, not
  counting the wait for the TV. It must stay under the frame's period: 20,000 on a PAL
  console, 16,667 on an NTSC one. If it does not, the game does not crash; it runs at
  half the frame rate.
- `stats.period_micros` is the time between the last two frames as the TV showed them.

The line it prints in a test on a PC (the work time is this PC's, and differs from run
to run: the next run said 1115):

```text
frame 150: 502 quads, work 1395 us, period 20000 us (50 Hz), Time 3.003 s, gamepads 0
```

### Times mean something only on a console

A PC is far faster than a PlayStation 2, so its `work_micros` says nothing about the
console. A check of a time is therefore the one place where code for one platform is
normal in a game:

From `examples/quads/src/lib.rs`, lines 185-191:

```rust
// Real time only means something on the console: a PC or a browser is a different machine.
if cfg!(target_arch = "mips64") {
    t.check(
        "frame work fits the frame period",
        stats.work_micros < period,
    );
}
```

`mips64` is the console's processor. `examples/rally` goes one step further: it keeps
the slowest frame of its whole run and checks that, and only in a release build,
because a debug build is for finding mistakes and not for speed:

From `examples/rally/src/lib.rs`, lines 538-540:

```rust
if stats.frame > 60 && stats.frame < CHECK_FRAME {
    *slowest = (*slowest).max(stats.work_micros);
}
```

From `examples/rally/src/lib.rs`, lines 603-608:

```rust
if cfg!(target_arch = "mips64") && !cfg!(debug_assertions) {
    t.check(
        "every frame fits its time budget",
        *slowest < 1_000_000 / hz,
    );
}
```

### Where the time went

`stats.profile` splits the frame's work into its phases. It can be printed whole, as
`examples/hopper` does beside its checks:

From `examples/hopper/src/lib.rs`, lines 475-475:

```rust
println!("  {:?}", stats.profile);
```

```text
start of frame ─ early ─ PreUpdate ─ update ─ PostUpdate ─ late ─ drawing: collect, cpu, vu1 queue, vu1 wait ─ 2D
                 └────────────── systems_micros ───────────────┘  └──────── draw_3d_micros ────────────┘
```

What each phase is, when it is high and what to do about it is the table of
[Performance: Measure first](../performance.md#measure-first). `examples/stress` prints
the profile for grids of 16 to 256 turning meshes and puts it on screen, so that you
can find out on your own console what a scene of a given size costs.

### Measuring a whole run

One frame's numbers jump about. To compare two builds of the same game, the `frame-log`
cargo feature of `bevy_ps2` sums every counter over a range of frames and prints one
block; the range is read when the game is built:

```sh
PS2_FRAME_LOG=100..700 ./x ps2 rally --release --features=bevy_ps2/frame-log
```

The block is one first line, one line a counter and a last line. This is its beginning
for `examples/quads` with the range `10..100`, on a PC (so the times only show that the
log works):

```text
frame-log begin from=10 to=100 frames=90
frame-log work_micros frames=90 mean=1819.4 max=6161
frame-log period_micros frames=90 mean=19999.6 max=20000
frame-log draw_3d_micros frames=90 mean=0.0 max=0
frame-log draw_2d_micros frames=90 mean=1740.3 max=6092
```

Twenty-two counters in all: the times of `FrameStats` and its `Profile`, the counts of
triangles, meshes and particles, and three counts of what the frame's collision
questions looked at.

[Performance: Measuring a whole run](../performance.md#measuring-a-whole-run) has the
rest: what the block is for, and how to fit it in before a game's own checks.

### Settings and defaults

There is nothing to set. What can be read, all of it about the frame before:

| Field | What it is |
|---|---|
| `frame` | Frames presented so far |
| `work_micros` | Microseconds of work in the last frame. Must stay under 20,000 (PAL) or 16,667 (NTSC) |
| `period_micros` | Microseconds between the last two frames |
| `quads`, `sprites`, `texts`, `tiles`, `billboards`, `particles` | How many of each were drawn |
| `triangles` | 3D triangles handed to the graphics hardware: every triangle of each mesh in view |
| `instances` | Copies of [`Instances`](../models/billboards-and-copies.md) handed to the renderer, in view or not |
| `lod_reduced` | Entities with a [`Lod`](../lod.md) that showed a coarser mesh than their finest |
| `draw_3d_micros`, `draw_2d_micros` | The part of the work spent drawing |
| `profile.systems_micros` | Everything before drawing; it is `early_micros` + `update_micros` + `late_micros` |
| `profile.collect_micros`, `cpu_micros`, `vu1_queue_micros`, `vu1_wait_micros` | The parts of drawing 3D |
| `profile.vu1_meshes`, `cpu_meshes`, `culled_meshes`, `cpu_reasons` | Meshes drawn by the vector unit, cut on the CPU (and why), and skipped as out of view |
| `profile.particle_step_micros`, `particle_draw_micros` | Moving the particles on, and sending them to the graphics chip |

| Setting | Default | What it is |
|---|---|---|
| cargo feature `frame-log` of `bevy_ps2` | off | Sums every counter over a range of frames and prints one block |
| `PS2_FRAME_LOG=FROM..TO` | `100..700` | The range, read when the game is built: from FROM up to, not including, TO |

### Try changing

These are in `examples/quads/src/lib.rs`; run `./x pc quads --test` (7 checks on a PC)
and put it back with `git checkout examples/quads`.

| Change | What you see | What the checks report |
|---|---|---|
| `if cfg!(target_arch = "mips64") {` to `if true {` | One more line in the output: `ok    frame work fits the frame period` | 8 checks pass instead of 7. On a PC that proves nothing: the frame's work was about 1 ms of a 20 ms period |
| `const BOUNCERS: u32 = 500;` to `250` | Half as many squares, and the printed line says `252 quads`: the bouncers and two more | "all quads are drawn" still passes, because it compares `stats.quads` with `BOUNCERS + 2`; "picture is identical to the reference" fails, and the other 5 pass |
| `const CHECK_FRAME: u32 = 150;` to `151` | The printed line begins `frame 151:` and its `Time` is 0.02 s later | "picture is identical to the reference" fails (a frame later the squares have moved); the other 6 pass |
| In `Cargo.toml`, `bevy_ps2.workspace = true` to `bevy_ps2 = { workspace = true, features = ["frame-log"] }`, and build with `PS2_FRAME_LOG=10..100` in the environment | The block quoted under [Measuring a whole run](#measuring-a-whole-run) is printed from frame 100 on, one line a frame, before the checks at frame 150 | all 7 checks still pass |
| The same with `PS2_FRAME_LOG=700..100` | Nothing: the build stops with `PS2_FRAME_LOG must be FROM..TO with FROM below TO, e.g. 100..700` (`parse` in `crates/bevy_ps2/src/frame_log.rs`) | nothing runs |

### Common mistakes

- **A time is checked on a PC and always passes**: it proves nothing there. Guard it
  with `cfg!(target_arch = "mips64")`.
- **A count is one frame late**: every number is of the frame before. A system that
  spawns something in frame 10 sees it counted in frame 11.
- **`work_micros` is small but the game stutters**: look at `period_micros`. A period
  of two frames means some frame took too long; keep the slowest frame, as `rally`
  does, instead of looking at one.
- **The frame log prints nothing**: the game did not reach frame TO, or a test runner
  stopped it at its `PS2TEST` line first. Choose a range that ends before the checks.
- **A system's own time is wanted**: there is no time per system. Wrap its body in
  `ps2_rt::time::measure`.

### Used in

Every example in which `FrameStats` or `Profile` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](../characters/intent.md#the-actors-example) | `FrameStats` at `examples/actors/src/lib.rs` line 297 | The frame number its script and its checks go by |
| [`aim`](../aim/assist.md#the-aim-example) | `FrameStats` at `examples/aim/src/lib.rs` line 294 | Reads `frame` (to act and check in fixed frames) and `triangles` |
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | `FrameStats` at `examples/aim-targets/src/lib.rs` line 258 | Reads `frame` (to act and check in fixed frames) and `triangles` |
| [`assets`](../assets.md#the-assets-example) | `FrameStats` at `examples/assets/src/lib.rs` line 95 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | `FrameStats` at `examples/auto-lod/src/lib.rs` line 148 | Reads `frame` (to act and check in fixed frames) and `triangles` |
| [`beep`](../audio.md#the-beep-example) | `FrameStats` at `examples/beep/src/lib.rs` line 72 | Reads `frame` (to act and check in fixed frames) |
| [`bigvram`](../measuring/time-and-memory.md#the-bigvram-example) | `FrameStats` at `examples/bigvram/src/lib.rs` line 168 | Reads `frame` (to act and check in fixed frames), `sprites` and `triangles` |
| [`blast`](../blast/example.md#the-blast-example) | `FrameStats` at `examples/blast/src/lib.rs` line 390 | The frame number its script and its checks go by |
| [`bot`](../ecs/the-bot.md#the-bot-example) | `FrameStats` at `examples/bot/src/lib.rs` line 459 | The frame number its script and its checks go by |
| [`bricks`](../examples/bricks.md) | `FrameStats` at `examples/bricks/src/lib.rs` line 285 | Reads `frame` (to act and check in fixed frames), `work_micros`, `quads` and `texts` |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `FrameStats` at `examples/bumps/src/lib.rs` line 402 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles` and the `profile` |
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | `FrameStats` at `examples/cameras/src/lib.rs` line 319 | Reads `frame` (to act and check in fixed frames) and `triangles` |
| [`city`](../city.md#the-city-example) | `FrameStats` at `examples/city/src/lib.rs` line 379 | The triangles on its screen |
| [`climb`](../climbing/climb.md#the-climb-example) | `FrameStats` at `examples/climb/src/lib.rs` line 341 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`cubes`](../models.md#the-cubes-example) | `FrameStats` at `examples/cubes/src/lib.rs` line 90 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`debugs`](#the-debugs-example) | `FrameStats` at `examples/debugs/src/lib.rs` line 184 | Checks that the overlay's bars and counts are these numbers; the build without the tools reads `frame` and `triangles` alone |
| [`display`](../display.md#the-display-example) | `FrameStats` at `examples/display/src/lib.rs` line 241 | Reads `frame` |
| [`doors`](../levels/flow.md#the-doors-example) | `FrameStats` at `examples/doors/src/lib.rs` line 317 | The frame number its script and its checks go by |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `FrameStats` at `examples/draw-distance/src/lib.rs` line 377 | The triangles on its screen and in its checks |
| [`dusk`](../lighting/examples.md#the-dusk-example) | `FrameStats` at `examples/dusk/src/lib.rs` line 184 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles`, `draw_3d_micros` and the `profile` |
| [`echoes`](../audio/volumes-and-places.md#the-echoes-example) | `FrameStats` at `examples/echoes/src/lib.rs` line 178 | Reads `frame` (to act and check in fixed frames) and `work_micros` |
| [`embers`](../particles/examples.md#the-embers-example) | `FrameStats` at `examples/embers/src/lib.rs` line 374 | Reads `frame` (to act and check in fixed frames), `work_micros`, `particles` and the `profile` |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `FrameStats` at `examples/extras/src/lib.rs` line 409 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles`, `billboards`, `instances`, `lod_reduced` and the `profile` |
| [`feet`](../ik.md#the-feet-example) | `FrameStats` at `examples/feet/src/lib.rs` line 244 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles` and the `profile` |
| [`fields`](../tiles/examples.md#the-fields-example) | `FrameStats` at `examples/fields/src/lib.rs` line 176 | The frame number its script and its checks go by |
| [`fog`](../effects/fog.md#the-fog-example) | `FrameStats` at `examples/fog/src/lib.rs` line 259 | Reads `frame`, `work_micros`, `triangles` and `draw_3d_micros` |
| [`forage`](../examples/forage.md) | `FrameStats` at `examples/forage/src/lib.rs` line 302 | Reads `frame` (to act and check in fixed frames), `work_micros`, `quads`, `sprites` and `texts` |
| [`fullcolour`](../2d/pictures.md#the-fullcolour-example) | `FrameStats` at `examples/fullcolour/src/lib.rs` line 170 | Reads `frame` (to act and check in fixed frames), `sprites` and `texts` |
| [`gallery`](../examples/gallery.md) | `FrameStats` at `examples/gallery/src/lib.rs` line 166 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles` and the `profile` |
| [`gleamway`](../examples/gleamway.md) | `FrameStats` at `examples/gleamway/src/demo.rs` line 533 | Sums `work_micros` for each kind of screen and keeps the worst frame; prints both, and on a console checks the worst frame of play against a PAL frame |
| [`grabs`](../climbing.md#the-grabs-example) | `FrameStats` at `examples/grabs/src/lib.rs` line 278 | Reads `frame` (to act and check in fixed frames) and `triangles` |
| [`guards`](../sight/guards.md#the-guards-example) | `FrameStats` at `examples/guards/src/lib.rs` line 740 | The frame number its script and its checks go by |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `FrameStats` at `examples/hitboxes/src/lib.rs` line 277 | The frame number its script and its checks go by |
| [`hopper`](../examples/hopper.md) | `FrameStats` at `examples/hopper/src/lib.rs` line 339 | Prints the `profile` beside its checks; `frame` decides when its script stops and its checks run |
| [`jukebox`](../audio/music.md#the-jukebox-example) | `FrameStats` at `examples/jukebox/src/lib.rs` line 181 | Reads `frame` (to act and check in fixed frames) and `work_micros` |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `FrameStats` at `examples/lantern/src/lib.rs` line 412 | Reads `frame`, `work_micros`, `triangles`, `draw_3d_micros` and the `profile` |
| [`launches`](../assets/files.md#the-launches-example) | `FrameStats` at `examples/launches/src/lib.rs` line 150 | Reads `frame` (to act and check in fixed frames) |
| [`layers`](../animation/layers.md#the-layers-example) | `FrameStats` at `examples/layers/src/lib.rs` line 216 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`ledges`](../climbing.md#the-ledges-example) | `FrameStats` at `examples/ledges/src/lib.rs` line 314 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`levels`](../levels/example.md#the-levels-example) | `FrameStats` at `examples/levels/src/lib.rs` line 473 | Reads `frame` and `work_micros` |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `FrameStats` at `examples/lifecycle/src/lib.rs` line 644 | The frame number its script and its checks go by |
| [`lod`](../lod/examples.md#the-lod-example) | `FrameStats` at `examples/lod/src/lib.rs` line 155 | The frame number its script and its checks go by |
| [`lod-props`](../lod/examples.md#the-lod-props-example) | `FrameStats` at `examples/lod-props/src/lib.rs` line 312 | Reads `frame` (to act and check in fixed frames) and `triangles` |
| [`menu`](../ui.md#the-menu-example) | `FrameStats` at `examples/menu/src/lib.rs` line 381 | Reads `frame` (to act and check in fixed frames), `quads` and `texts` |
| [`mist`](../effects/fog.md#the-mist-example) | `FrameStats` at `examples/mist/src/lib.rs` line 277 | Reads `frame`, `work_micros`, `triangles` and `draw_3d_micros` |
| [`mixes`](../effects/blend-modes.md#the-mixes-example) | `FrameStats` at `examples/mixes/src/lib.rs` line 319 | Reads `frame` (to act and check in fixed frames), `work_micros`, `quads`, `sprites`, `triangles`, `draw_3d_micros` and the `profile` |
| [`models`](../models/materials.md#the-models-example) | `FrameStats` at `examples/models/src/lib.rs` line 117 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`motor`](../characters/intent.md#the-motor-example) | `FrameStats` at `examples/motor/src/lib.rs` line 398 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`moves`](../characters/moves.md#the-moves-example) | `FrameStats` at `examples/moves/src/lib.rs` line 464 | The frame number its script and its checks go by |
| [`music`](../audio/music.md#the-music-example) | `FrameStats` at `examples/music/src/lib.rs` line 69 | Reads `frame` (to act and check in fixed frames) and `work_micros` |
| [`occluders`](../occluders.md#the-occluders-example) | `FrameStats` at `examples/occluders/src/lib.rs` line 488 | The triangles on its screen and in its checks |
| [`pictures`](../2d/pictures.md#the-pictures-example) | `FrameStats` at `examples/pictures/src/lib.rs` line 117 | Reads `frame` (to act and check in fixed frames), `work_micros`, `sprites` and `texts` |
| [`platformer`](../2d/bodies.md#the-platformer-example) | `FrameStats` at `examples/platformer/src/lib.rs` line 454 | The frame number its script and its checks go by |
| [`playground`](../blender/playground.md#the-playground-example) | `FrameStats` at `examples/playground/src/lib.rs` line 257 | The frame's number, for the ram's beat and the checks |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `FrameStats` at `examples/projectiles/src/lib.rs` line 287 | The frame number its script and its checks go by |
| [`puppet`](../animation/bones.md#the-puppet-example) | `FrameStats` at `examples/puppet/src/lib.rs` line 132 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles` and the `profile` |
| [`quads`](../first-programs.md#the-quads-example) | `FrameStats` at `examples/quads/src/lib.rs` line 125 | Prints the frame's work and period with its checks, and checks `work_micros` against the period on a console only |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | `FrameStats` at `examples/ragdoll/src/lib.rs` line 500 | The frame number its script and its checks go by |
| [`rally`](../examples/rally.md) | `FrameStats` at `examples/rally/src/lib.rs` line 531 | Keeps the slowest `work_micros` of its run and checks it against the frame's budget, on a console in a release build |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `FrameStats` at `examples/reactions/src/lib.rs` line 508 | The frame number its script and its checks go by |
| [`rope`](../rope.md#the-rope-example) | `FrameStats` at `examples/rope/src/lib.rs` line 410 | The frame number its script and its checks go by |
| [`saves`](../saves.md#the-saves-example) | `FrameStats` at `examples/saves/src/lib.rs` line 85 | Reads `frame` (to act and check in fixed frames) |
| [`scene`](../examples/scene.md) | `FrameStats` at `examples/scene/src/lib.rs` line 246 | Reads `frame` (to act and check in fixed frames), `work_micros`, `triangles`, `draw_3d_micros` and the `profile` |
| [`screens`](../ui/screens.md#the-screens-example) | `FrameStats` at `examples/screens/src/lib.rs` line 816 | Reads `frame` (to act and check in fixed frames), `quads`, `sprites` and `texts` |
| [`sparks`](../particles/examples.md#the-sparks-example) | `FrameStats` at `examples/sparks/src/lib.rs` line 120 | Reads `frame` (to act and check in fixed frames), `work_micros`, `quads`, `texts` and `draw_2d_micros` |
| [`sprites`](../2d/pictures.md#the-sprites-example) | `FrameStats` at `examples/sprites/src/lib.rs` line 162 | Writes `frame` on screen as a counter, and prints the counts of quads, sprites and texts with its checks |
| [`states`](../animation/states.md#the-states-example) | `FrameStats` at `examples/states/src/lib.rs` line 475 | The frame number its script and its checks go by |
| [`streaming`](../tiles/examples.md#the-streaming-example) | `FrameStats` at `examples/streaming/src/lib.rs` line 143 | The frame number its script and its checks go by |
| [`stress`](../measuring/time-and-memory.md#the-stress-example) | `FrameStats` at `examples/stress/src/lib.rs` line 126 | Prints the whole profile for each grid of meshes and writes the times on screen: the example to measure a console with |
| [`surfaces`](../effects.md#the-surfaces-example) | `FrameStats` at `examples/surfaces/src/lib.rs` line 351 | Reads `frame`, `work_micros`, `triangles` and `draw_3d_micros` |
| [`sweeps`](../collision/sweeps.md#the-sweeps-example) | `FrameStats` at `examples/sweeps/src/lib.rs` line 281 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`targets`](../aim.md#the-targets-example) | `FrameStats` at `examples/targets/src/lib.rs` line 347 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `FrameStats` at `examples/thicket/src/lib.rs` line 308 | The frame's number, for the script and for the notes of what happened when |
| [`tiles`](../examples/tiles.md) | `FrameStats` at `examples/tiles/src/lib.rs` line 580 | Reads `frame` (to act and check in fixed frames), `work_micros`, `quads`, `sprites`, `texts` and `tiles` |
| [`tweens`](../time/tweens.md#the-tweens-example) | `FrameStats` at `examples/tweens/src/lib.rs` line 309 | Reads `frame` (to act and check in fixed frames), `work_micros`, `quads`, `sprites` and `texts` |
| [`walker`](../characters.md#the-walker-example) | `FrameStats` at `examples/walker/src/lib.rs` line 329 | Reads `frame` (to act and check in fixed frames), `work_micros` and `triangles` |
| [`workflow`](../workflow/example.md#the-workflow-example) | `FrameStats` at `examples/workflow/src/lib.rs` line 278 | The frame number its script and its checks go by |

### What it costs

- Console status: **run on a real PlayStation 2**; the measurements in the README and
  the changelog were read from these counters.
- The times are **only meaningful on the PS2**. A PC is far faster, and its times say
  nothing about a console. The counts are the same on every platform.
- The numbers are of the previous frame.
- There is no time per system: wrap a system's body in `ps2_rt::time::measure` for that.
- Without the `frame-log` feature none of the log is in the program.

## The `debugs` example

### What it shows

Every debugging tool on a small level made in code: a green floor, a brown wall, a
crate, and three colliders (the crate's box, a ball nobody sees and a trigger). A
script draws one of every shape, shows the colliders, and a recording then holds the
button combinations: the overlay opens and closes, the fly camera takes off, flies and
hands back, the clock stops, steps and runs slow. 41 checks look at the picture and the
clocks on the way. After the script, or from the start where a person plays, a yellow
cross crosses the level by the game's clock with that clock's seconds over it:
something to pause, step and slow yourself.

![The example debugs on screen](../images/examples/debugs.png)
*`debugs` in frame 150 of its script: the clock is stopped and nothing is drawn over
the level, so the picture is the level's own.*

![The level with a small yellow cross above the ground at the front and a number of seconds over it](../images/debugging/after-the-script.png)
*After the script: the cross moves two metres a second by the game's clock, and the
label is that clock.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc debugs --run` |
| In a browser | `./x web debugs --run` |
| On a console | `./x ps2 debugs --release --run` |
| Its checks | `./x pc debugs --test`, `./x web debugs --test`, `./x ps2 debugs --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| SELECT + L1 + R1 | Tab + Q + E | The overlay |
| SELECT + L1 + □ | Tab + Q + C | Colliders and the level's collision |
| SELECT + L2 + R2 | Tab + both mouse buttons | The fly camera, and back |
| Left stick, right stick | W A S D, the mouse | While flying: move, and look |
| L1, R1, R2 | Q, E, left mouse button | While flying: down, up, faster |
| SELECT + START | Tab + Enter | Pause, and on |
| SELECT + d-pad right | Tab + → | One frame, with the clock stopped |
| SELECT + d-pad down | Tab + ↓ | Slow motion, and back |

Click the window or the page once first, so that it has the keyboard and the mouse. In
a test and on a console the script and the recording play the first 210 frames, and the
tools are yours after that. In the PC's window and on the web page they are yours from
the start; F1 (or **Play by itself** on the page) starts the example again with the
script ([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

### Its assets

None. There is no `assets/` folder: the level, its collision and the colliders are made
in code.

### A tour of the source

Two files: `src/lib.rs` is the level and the game's own small part, `src/script.rs` is
everything that uses the tools, and is compiled only with the `debug` feature.

**The `App`.** `main` registers the game's part, then one of two things:

From `examples/debugs/src/lib.rs`, lines 93-103:

```rust
let mut app = App::new();
app.add_plugins(Ps2Plugin)
    .insert_resource(ClearColor(SKY))
    .init_resource::<Clock>()
    .add_systems(Startup, setup)
    .add_systems(Update, tick);
#[cfg(feature = "debug")]
script::add(&mut app);
#[cfg(not(feature = "debug"))]
app.add_systems(First, bare);
app.run();
```

With the feature, `script::add` adds the plugin and three systems. Without it, one
system (`bare`) prints the checksum of the level's picture, which is how the example
proves that the tools change nothing when idle.

From `examples/debugs/src/script.rs`, lines 142-147:

```rust
pub fn add(app: &mut App) {
    app.add_plugins(DebugPlugin)
        .init_resource::<Story>()
        .add_systems(Update, (direct, watch))
        .add_systems(First, checks);
}
```

`direct` is the script, `watch` notes the two clocks for the checks, and `checks` runs
in `First`, where the picture of the frame before is complete and on screen.

**Setup.** `setup` makes each box of the level twice: as a mesh to see, and as twelve
triangles of [level collision](../collision.md) to show with the `level` flag. Then the
three colliders that the `colliders` flag shows:

From `examples/debugs/src/lib.rs`, lines 144-158:

```rust
// Three colliders: a crate (a box), a ball nobody sees, and a trigger.
let crate_mesh = meshes.add(Mesh::cuboid(CRATE_HALF * 2.0));
commands.spawn((
    Mesh3d::new(crate_mesh, Color(200, 160, 80)),
    Collider::cuboid(CRATE_HALF),
    Transform::from_translation(CRATE),
));
commands.spawn((
    Collider::sphere(BALL_RADIUS),
    Transform::from_translation(BALL),
));
commands.spawn((
    Collider::cuboid(DOOR_HALF).as_trigger(),
    Transform::from_translation(DOOR),
));
```

The ball and the trigger have no mesh. Without the collider view nobody would know they
are there, which is the point.

**The game's own part.** One system, and it reads only `Time`:

From `examples/debugs/src/lib.rs`, lines 173-180:

```rust
fn tick(time: Res<Time>, mut clock: ResMut<Clock>, mut movers: Query<&mut Transform, With<Mover>>) {
    if time.delta_secs() > 0.0 {
        clock.frames += 1;
    }
    for mut mover in &mut movers {
        mover.translation.x += MOVER_SPEED * time.delta_secs();
    }
}
```

It counts the frames in which the game's clock moved, and moves an unseen `Mover` by
that clock. This is what [pause, steps and slow motion](../debugging.md#5-pause-single-frames-slow-motion)
are checked against: while the clock is stopped the system still runs, `delta_secs()`
is zero, and neither the count nor the mover changes.

**The script.** `direct` looks at the frame number and does one thing in each of a
handful of frames: the shapes at frame 8, the shapes again with the depth test at 12,
3000 lines at 16, the collider view at 20 (the lines of it are quoted in
[step 2](../debugging.md#2-draw-things)), and at frame 26 it starts the recording:

From `examples/debugs/src/script.rs`, lines 212-215:

```rust
if frame == PLAY {
    // Nobody holds a controller in a test: a recording does.
    controllers.play(Port::ONE, recording());
}
```

**The part that plays by itself.** The recording is the controller's half of the
script: which buttons are held for how many frames. Its beginning opens and closes the
overlay and takes the fly camera:

From `examples/debugs/src/script.rs`, lines 94-102:

```rust
let recording = Recording::new()
    .hold_all(&[Select, LeftTrigger], 3)
    .hold_all(&OVERLAY, 3)
    .wait(5)
    .hold_all(&OVERLAY, 2)
    .wait(3)
    .hold_all(&FLY, 2)
    .wait(2)
    .stick(0.0, 1.0, AHEAD)
```

The first line holds only two of the overlay's three buttons, for the check "two
buttons of the three do not open the overlay". The debug tools read the recording
exactly as they would read a person's controller, so the checks cover the code that
reads the buttons too ([Recorded input](../input/more.md#recorded-input-for-tests)).
Both halves stop where a person plays: `direct` and `checks` begin with

From `examples/debugs/src/script.rs`, lines 181-181:

```rust
if frame > END || !bevy_ps2::self_play() {
```

and in that case `direct` only draws the yellow cross and the clock's seconds.

**The checks.** Most checks are about one frame of the script, so `checks` makes each
at the start of the frame after, when that picture is on screen, and notes the result
in a list (the `note!` macro). At frame 210 it hands the whole list to
[`Checks`](../testing.md#checks-that-run-the-same-everywhere):

From `examples/debugs/src/script.rs`, lines 738-750:

```rust
let mut t = Checks::new();
for (name, ok) in story.results.iter() {
    t.check(name, *ok);
}
t.check(
    "and SELECT + down again ends it",
    debug_clock.speed() == 1.0 && virtual_time.relative_speed() == 1.0,
);
t.check(
    "after all that the picture is the level's own",
    Snapshot::take(&display.screen).crc32() == story.bare,
);
t.report(); // the test runner stops here; the tools are yours from now on
```

To find a shape in the picture the checks ask the camera where a point of the world is
on screen (`view.world_to_screen`) and read that pixel back
([Checking the picture](../testing.md#checking-the-picture)).

### What it checks

41 checks in a run on a PC (`./x pc debugs --test`); the program prints each with `ok` or
`FAIL`:

- an idle debugger draws nothing
- a line is on the pixels between its ends
- a box has its edges
- a ball is three circles
- a cross and a dot are where they were put
- a grid has a line every step, and a ray ends in a dot
- a label is written over its point
- 2D lines are on the pixels they name
- by default a line shows through what is in front of it
- everything asked for was drawn, and nothing left out
- what was drawn is gone the frame after
- with the depth test a line behind a wall is hidden
- and lines in the open and on the ground still show
- more lines than there is room for: the rest is left out and counted
- colliders are shown: a box and a ball
- a trigger is shown in another colour
- the level's collision is shown: the wall's triangles
- with nothing asked for the picture is the level's own
- two buttons of the three do not open the overlay
- SELECT + L1 + R1 opens the overlay, inside the safe area
- it has a bar for each part of the frame, and the budget line
- the bars stand for the times in FrameStats
- its counts are the engine's: triangles, meshes, memory, entities
- and they are written out
- the same buttons close it, and the picture is the level's own again
- SELECT + L2 + R2: the fly camera takes over from where the picture was
- while it flies the game's clock is stopped
- the left stick flies it the way it looks
- the right stick turns it
- R1 lifts it, and R2 makes it faster
- the game underneath did not move, and its camera was left alone
- the same buttons hand back: the fly camera is gone and the game goes on
- SELECT + START stops the game's clock, and the real one goes on
- three presses of SELECT + right are exactly three frames
- a step of five frames from code is exactly five
- SELECT + START lets the clock run again
- in slow motion the game's clock runs at a quarter of the real one
- and at its own speed again afterwards
- SELECT + down is slow motion too
- and SELECT + down again ends it
- after all that the picture is the level's own

The source has 4 `.check(` calls: some run more than once, or only on some platforms.
Here that is because the checks made on the way are kept in a list and all go through
one `.check(` call at the end.

What the groups prove:

- **The first eighteen** are about drawing: every shape is on the pixels where the
  camera puts its points, the depth test hides what is behind and nothing else, what
  does not fit is counted, and the collider view shows the three colliders and the
  wall. Two of them compare the whole picture's checksum with the level's own, to
  prove that what was drawn for one frame is gone in the next.
- **The seven about the overlay** prove that a combination needs all its buttons, that
  the panel is inside the safe area, that each bar is as long as its time in
  `FrameStats` says, and that closing it leaves no pixel behind.
- **The seven about the fly camera** prove that it starts from the game's view, moves
  as `FlyCamera::fly` works out for what the recording held, stops the game's clock
  meanwhile, and leaves the game's camera and the unseen mover exactly where they were.
- **The last nine**, about the clock, prove that a pause stops `Time` and not `Time<Real>`,
  that a step is exactly one frame of the game, and that slow motion is a quarter of
  the speed. The very last compares the picture's checksum once more: after all the
  tools have been used and put away, not one pixel is different.

### Ideas to change

More to try is under [Try changing](../debugging.md#try-changing).

| Change | What happens |
|---|---|
| In `src/lib.rs`, `const MOVER_SPEED: f32 = 2.0;` to `4.0` | After the script the yellow cross crosses the level twice as fast. All 41 checks still pass: the ones about steps work out their distances from `MOVER_SPEED` |
| `const SLOW_SPEED: f32 = 0.25;` to `0.5` | The slow motion that the script asks for from code is half speed. All 41 checks still pass: they compare with `SLOW_SPEED`, and SELECT + d-pad down is still a quarter (that is `DebugKeys::slow_speed`) |
| `clock.step(5);` to `clock.step(2);` | The clock runs for two frames and stops again. "a step of five frames from code is exactly five" and "SELECT + START lets the clock run again" fail, because both count frames from the pause; the other 39 pass |
| Add `debug.enabled = false;` above `if frame == SHAPES {` in `direct` | No shape, label or collider is ever drawn; the overlay, the fly camera and the clock work as before. The 14 checks that look for a line, a label or a collider in the picture fail; the other 27 pass |
| Add `if frame == 1 { debug.set_capacity(4096, 64); }` in the same place | All 3000 lines of the flood fit: the program prints `flood: drawn (3000, 0), left out 0`. "more lines than there is room for: the rest is left out and counted" fails, because nothing was left out; the other 40 pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 94 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 131 |
| [Several cameras and glides between them](../camera/more-cameras.md#several-cameras-and-glides-between-them) | `CameraPriority` at `src/script.rs` line 248 |
| [World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/script.rs` line 268; `View` at line 241 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 142 |
| [Rays](../collision.md#rays) | `.ray` at `src/script.rs` line 163 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 148 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `.as_trigger` at `src/lib.rs` line 156 |
| [Debugging tools](../debugging.md#debugging-tools) | `DebugPlugin` at `src/script.rs` line 143; `DebugDraw` at line 156; `DebugOverlay` at line 243; `FlyCamera` at line 139; `DebugTime` at line 175 |
| [Frame counters](#frame-counters) | `FrameStats` at `src/lib.rs` line 184 |
| [The controller](../input.md#the-controller) | `GamepadButton` at `src/script.rs` line 88 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/script.rs` line 214 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/script.rs` line 92; `self_play` at `src/lib.rs` line 185 |
| [Sub-states and pausing](../lifecycle/pause.md) | `Virtual` at `src/script.rs` line 245 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 138; `Camera3d` at line 163 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 190 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`CameraPriority`](../reference.md#camerapriority),
  [`ClearColor`](../reference.md#clearcolor), [`Collider`](../reference.md#collider),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`DebugDraw`](../reference.md#debugdraw),
  [`DebugOverlay`](../reference.md#debugoverlay),
  [`DebugPlugin`](../reference.md#debugplugin), [`DebugTime`](../reference.md#debugtime),
  [`Display`](../reference.md#display), [`FlyCamera`](../reference.md#flycamera),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Recording`](../reference.md#recording), [`Scenes`](../reference.md#scenes),
  [`View`](../reference.md#view). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Its 41 checks passed on a real PlayStation 2 on 27 December 2026. The overlay cost 0.64 ms
of a frame there, and a frame with it took 2.8 ms in all. Its files are `examples/debugs/src/lib.rs`, and `script.rs`
beside it: the recording and the checks. [The examples' gallery](../gallery.md) runs it in
a web page, with its code beside it.
