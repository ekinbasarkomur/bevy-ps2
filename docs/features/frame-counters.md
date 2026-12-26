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
