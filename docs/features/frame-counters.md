# Frame counters

Category: [Features](README.md) › Platform and tools

## What it is

[`FrameStats`](../reference.md#framestats) is a resource the engine fills in every frame
with counts and timings of the frame before: how long the work took, how many triangles,
sprites and particles were drawn, and, in its [`Profile`](../reference.md#profile), where
the time went. It is what on-screen meters and checks read.

## Turn it on

Nothing to do: the plugin inserts `FrameStats`. Ask for it with `Res<FrameStats>`. To sum
the counters over a whole run, build with the `frame-log` cargo feature.

## Smallest example

```rust
fn meter(stats: Res<FrameStats>) {
    if stats.frame % 50 == 0 {
        println!("work {} us of {} us; {:?}", stats.work_micros, stats.period_micros, stats.profile);
    }
}
```

```sh
PS2_FRAME_LOG=100..700 ./x ps2 rally --release --features=bevy_ps2/frame-log
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `frame` | | Frames presented so far |
| `work_micros` | | Microseconds of work in the last frame. Must stay under 20,000 (PAL) or 16,667 (NTSC) |
| `period_micros` | | Microseconds between the last two frames |
| `quads`, `sprites`, `texts`, `tiles`, `billboards`, `particles`, `triangles` | | How many of each were drawn |
| `draw_3d_micros`, `draw_2d_micros` | | The part of the work spent drawing |
| `profile` | | The phases of the frame: early, update, late, collecting, the vector unit |
| cargo feature `frame-log` | off | Sums every counter over a range of frames and prints one block |
| `PS2_FRAME_LOG=FROM..TO` | `100..700` | The range, read when the game is built |

## Blender properties

None: this is set in code.

## Example program

- [`stress`](../examples/stress.md): grids of 16 to 256 turning meshes with the profile
  on screen and on the output.
- [`quads`](../examples/quads.md): prints a frame's work and period with its checks.
- [`debugs`](../examples/debugs.md): the same numbers as bars, in the debug overlay.

## Used in

Every example in which `FrameStats` or `Profile` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `FrameStats` at `examples/aim/src/lib.rs` line 294 |  |
| [`aim-targets`](../examples/aim-targets.md) | `FrameStats` at `examples/aim-targets/src/lib.rs` line 258 |  |
| [`assets`](../examples/assets.md) | `FrameStats` at `examples/assets/src/lib.rs` line 95 |  |
| [`auto-lod`](../examples/auto-lod.md) | `FrameStats` at `examples/auto-lod/src/lib.rs` line 146 |  |
| [`beep`](../examples/beep.md) | `FrameStats` at `examples/beep/src/lib.rs` line 72 |  |
| [`bigvram`](../examples/bigvram.md) | `FrameStats` at `examples/bigvram/src/lib.rs` line 168 |  |
| [`bricks`](../examples/bricks.md) | `FrameStats` at `examples/bricks/src/lib.rs` line 235 |  |
| [`bumps`](../examples/bumps.md) | `FrameStats` at `examples/bumps/src/lib.rs` line 368 |  |
| [`cameras`](../examples/cameras.md) | `FrameStats` at `examples/cameras/src/lib.rs` line 306 |  |
| [`climb`](../examples/climb.md) | `FrameStats` at `examples/climb/src/lib.rs` line 341 |  |
| [`cubes`](../examples/cubes.md) | `FrameStats` at `examples/cubes/src/lib.rs` line 90 |  |
| [`debugs`](../examples/debugs.md) | `FrameStats` at `examples/debugs/src/lib.rs` line 184 |  |
| [`display`](../examples/display.md) | `FrameStats` at `examples/display/src/lib.rs` line 241 |  |
| [`dusk`](../examples/dusk.md) | `FrameStats` at `examples/dusk/src/lib.rs` line 184 |  |
| [`echoes`](../examples/echoes.md) | `FrameStats` at `examples/echoes/src/lib.rs` line 178 |  |
| [`embers`](../examples/embers.md) | `FrameStats` at `examples/embers/src/lib.rs` line 374 |  |
| [`extras`](../examples/extras.md) | `FrameStats` at `examples/extras/src/lib.rs` line 409 |  |
| [`feet`](../examples/feet.md) | `FrameStats` at `examples/feet/src/lib.rs` line 244 |  |
| [`fog`](../examples/fog.md) | `FrameStats` at `examples/fog/src/lib.rs` line 259 |  |
| [`forage`](../examples/forage.md) | `FrameStats` at `examples/forage/src/lib.rs` line 302 |  |
| [`gallery`](../examples/gallery.md) | `FrameStats` at `examples/gallery/src/lib.rs` line 166 |  |
| [`gleamway`](../examples/gleamway.md) | `FrameStats` at `examples/gleamway/src/demo.rs` line 533 |  |
| [`hopper`](../examples/hopper.md) | `FrameStats` at `examples/hopper/src/lib.rs` line 206 |  |
| [`jukebox`](../examples/jukebox.md) | `FrameStats` at `examples/jukebox/src/lib.rs` line 181 |  |
| [`lantern`](../examples/lantern.md) | `FrameStats` at `examples/lantern/src/lib.rs` line 412 |  |
| [`launches`](../examples/launches.md) | `FrameStats` at `examples/launches/src/lib.rs` line 150 |  |
| [`layers`](../examples/layers.md) | `FrameStats` at `examples/layers/src/lib.rs` line 197 |  |
| [`ledges`](../examples/ledges.md) | `FrameStats` at `examples/ledges/src/lib.rs` line 314 |  |
| [`levels`](../examples/levels.md) | `FrameStats` at `examples/levels/src/lib.rs` line 464 |  |
| [`menu`](../examples/menu.md) | `FrameStats` at `examples/menu/src/lib.rs` line 381 |  |
| [`mist`](../examples/mist.md) | `FrameStats` at `examples/mist/src/lib.rs` line 277 |  |
| [`mixes`](../examples/mixes.md) | `FrameStats` at `examples/mixes/src/lib.rs` line 319 |  |
| [`models`](../examples/models.md) | `FrameStats` at `examples/models/src/lib.rs` line 117 |  |
| [`motor`](../examples/motor.md) | `FrameStats` at `examples/motor/src/lib.rs` line 398 |  |
| [`music`](../examples/music.md) | `FrameStats` at `examples/music/src/lib.rs` line 69 |  |
| [`pictures`](../examples/pictures.md) | `FrameStats` at `examples/pictures/src/lib.rs` line 117 |  |
| [`puppet`](../examples/puppet.md) | `FrameStats` at `examples/puppet/src/lib.rs` line 132 |  |
| [`quads`](../examples/quads.md) | `FrameStats` at `examples/quads/src/lib.rs` line 125 |  |
| [`rally`](../examples/rally.md) | `FrameStats` at `examples/rally/src/lib.rs` line 531 |  |
| [`saves`](../examples/saves.md) | `FrameStats` at `examples/saves/src/lib.rs` line 37 |  |
| [`scene`](../examples/scene.md) | `FrameStats` at `examples/scene/src/lib.rs` line 246 |  |
| [`screens`](../examples/screens.md) | `FrameStats` at `examples/screens/src/lib.rs` line 816 |  |
| [`sparks`](../examples/sparks.md) | `FrameStats` at `examples/sparks/src/lib.rs` line 120 |  |
| [`sprites`](../examples/sprites.md) | `FrameStats` at `examples/sprites/src/lib.rs` line 162 |  |
| [`stress`](../examples/stress.md) | `FrameStats` at `examples/stress/src/lib.rs` line 126 |  |
| [`sweeps`](../examples/sweeps.md) | `FrameStats` at `examples/sweeps/src/lib.rs` line 281 |  |
| [`targets`](../examples/targets.md) | `FrameStats` at `examples/targets/src/lib.rs` line 347 |  |
| [`tiles`](../examples/tiles.md) | `FrameStats` at `examples/tiles/src/lib.rs` line 580 |  |
| [`tweens`](../examples/tweens.md) | `FrameStats` at `examples/tweens/src/lib.rs` line 309 |  |
| [`walker`](../examples/walker.md) | `FrameStats` at `examples/walker/src/lib.rs` line 323 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2**; the measurements in the README and
  the changelog were read from these counters.
- The times are **only meaningful on the PS2**. A PC is far faster, and its times say
  nothing about a console. The counts are the same on every platform.
- The numbers are of the previous frame.
- There is no time per system: wrap a system's body in `ps2_rt::time::measure` for that.
- Without the `frame-log` feature none of the log is in the program.

## Guide and reference

- Guide: [Performance: Measure first](../performance.md#measure-first),
  [measuring a whole run](../performance.md#measuring-a-whole-run)
- Reference: [`FrameStats`](../reference.md#framestats), [`Profile`](../reference.md#profile)
- Related features: [Debugging tools](debug-tools.md),
  [Checks that run the same everywhere](self-checks.md)
