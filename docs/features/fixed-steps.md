# Fixed steps

Category: [Features](README.md) › Time and tweens

## What it is

Systems in Bevy's `FixedUpdate` schedule run at a rate of their own, not once a frame.
Bevy counts the time that has passed and runs the schedule as often as it takes to keep
up: not at all, once, or several times in a frame. Use it for rules that must come out the
same at 50 Hz and at 60 Hz: physics with a fixed step, a tick-based game.

## Turn it on

Add systems to `FixedUpdate`. The schedule and its clock come with `Ps2Plugin`; the game's
`Cargo.toml` needs `bevy_time` to name `Time` and `Fixed`. Set the length of a step by
inserting a `Time::<Fixed>`.

## Smallest example

```rust
use bevy_time::{Fixed, Time};
use core::time::Duration;

App::new()
    .add_plugins(Ps2Plugin)
    // 25 steps a second: one every 40 ms.
    .insert_resource(Time::<Fixed>::from_duration(Duration::from_millis(40)))
    .add_systems(FixedUpdate, simulate)
    .add_systems(Update, show)
    .run();

fn simulate(time: Res<Time>) {
    // In FixedUpdate, `Time` is the fixed clock: delta_secs() is always 0.04 here.
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Time::<Fixed>::from_duration(duration)` | Bevy's own: 64 steps a second | The length of one step |
| `Res<Time<Fixed>>::overstep_fraction()` | | How far the next step is, 0 to 1: for smoothing what is drawn between two steps |
| [`Clock::Frame`](../reference.md#clock) in `DisplaySettings` | `Clock::Real` | The plugin makes the step as long as a TV frame, so `FixedUpdate` runs exactly once per update |

## Blender properties

None: this is set in code.

## Example program

- [`tweens`](../examples/tweens.md): counts its steps and checks that there is one for
  every 40 ms of `Time`.
- [`display`](../examples/display.md): with the frame clock, one step per update.

## Used in

Every example in which `FixedUpdate` or `Fixed` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `Fixed` at `examples/cameras/src/lib.rs` line 225 |  |
| [`display`](../examples/display.md) | `FixedUpdate` at `examples/display/src/lib.rs` line 95; `Fixed` at line 245 |  |
| [`gleamway`](../examples/gleamway.md) | `Fixed` at `examples/gleamway/src/world.rs` line 347 |  |
| [`hopper`](../examples/hopper.md) | `Fixed` at `examples/hopper/src/lib.rs` line 179 |  |
| [`tweens`](../examples/tweens.md) | `FixedUpdate` at `examples/tweens/src/lib.rs` line 172; `Fixed` at line 167 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet** (the checks pass on a PC
  and on the web).
- Give the step as a `Duration`. `Time::<Fixed>::from_hz` and `from_seconds` take 64-bit
  floats, which the console has to work out in software.
- The steps do not line up with the frames: at 25 steps a second a 50 Hz game steps every
  second frame, a 60 Hz game in five frames out of twelve.
- A game that is too slow has to run more steps a frame to keep up. Keep a step's work
  well inside the frame.
- `just_pressed` is true for one frame, which may hold no step or two: read the buttons
  in `Update`, keep what was asked for in a resource, act on it in `FixedUpdate`.

## Guide and reference

- Guide: [Time: 3. Fixed steps](../time.md#3-fixed-steps)
- Reference: [`Clock`](../reference.md#clock), [`Ps2Plugin`](../reference.md#ps2plugin)
- Related features: [A clock that steps one TV frame](frame-clock.md),
  [Timers, delays and cooldowns](timers.md)
