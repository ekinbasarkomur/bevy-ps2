# Time and the fixed frame

How long is a frame, and how does a game keep the same speed on every console? The
frame here is **the TV's**: the game is updated once for every picture, 50 times a
second on a PAL console and 60 on an NTSC one, and the last system of the frame waits
for the TV. In Godot terms: `_process` and `_physics_process` are the same thing here,
unless you ask for a second rate with `FixedUpdate`.

Part of [How a game runs](README.md). Shown by [`examples/lifecycle`](example.md). The
tools themselves (timers, delays, cooldowns, tweens, a fixed step at a rate of your
own) have their own chapter, [Time, tweens and random numbers](../time.md), and the
frame clock its own, [Display options](../display.md#a-clock-that-steps-one-tv-frame).
This page is the part of both that is about *when*.

## The smallest one

From `examples/lifecycle/tests/pages.rs`, lines 233-238:

```rust
fn drift(time: Res<Time>, mut clouds: Query<&mut Transform, With<Cloud>>) {
    for mut cloud in &mut clouds {
        // 30 pixels a second, at 50 Hz and at 60 Hz alike.
        cloud.translation.x += 30.0 * time.delta_secs();
    }
}
```

`time.delta_secs()` is the length of this frame in seconds: 0.02 at 50 Hz, 0.0167 at
60 Hz. **Multiply every speed by it.** A game that moves "2 pixels a frame" is a fifth
faster on an NTSC console.

## Runs when

| What | When |
|---|---|
| `Update` | Once a frame: 50 or 60 times a second |
| `FixedUpdate` | Once for each step of the fixed clock that fits into the time that has passed: no time, once, or several times in a frame |
| `Time` moves | Once a frame, in `First`. Every system of the frame reads the same `delta` |
| A Bevy `Timer` moves | Only when a system calls `timer.tick(time.delta())` |
| A `Delay`, a `Cooldown`, a `Tween` (the engine's) move | By themselves, after `Update` |

## Three clocks

| Ask for | It is |
|---|---|
| `Res<Time>` | The game's time: what to use. Stops when the game's clock is paused |
| `Res<Time<Virtual>>` (`ResMut` to change) | The same clock with its controls: `pause()`, `unpause()`, `set_relative_speed(0.5)` |
| `Res<Time<Real>>` | Time that never stops: for what must move on the pause screen |
| `Res<Time<Fixed>>` | The fixed clock, for `FixedUpdate`. (Inside `FixedUpdate`, plain `Res<Time>` already is this one) |

And the game chooses what "a frame of time" means, before the plugin is added
([A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame)):

| | `Clock::Real` (the default) | `Clock::Frame` |
|---|---|---|
| `delta` on a console | The real time since the last update. A frame that came late counts double | Exactly one TV frame, always |
| When a frame is slow | The game **jumps**: one longer step. Bevy never reports more than 0.25 s | The game **slows down**: time moves one frame while the TV showed two |
| `FixedUpdate` | Bevy's own rate, 64 steps a second: one or two steps a frame | The step is the frame: exactly once a frame |
| Two runs of the same game | Differ in the last digits | The same to the bit |

`examples/lifecycle` uses `Clock::Frame`, so that its checks can name frames:

From `examples/lifecycle/src/lib.rs`, lines 322-326:

```rust
        // (A clock that steps one TV frame per update: every run is the same.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..DisplaySettings::default()
        })
```

## What the example measures

`always` writes down `Time::delta()` and `Time<Real>::delta()` in every frame, and the
checks compare:

| Frame | `Time` moved | `Time<Real>` moved | |
|---|---|---|---|
| 0 | 0 | 0 | **The first frame has no time.** Do not divide by `delta_secs()` |
| 1 to 29 | 20 ms | 20 ms | (16.666666 ms with `PS2_REGION=ntsc`) |
| 30 | 20 ms | 20 ms | The frame START paused the game: `Time` had already moved |
| 31 to 40 | 0 | 20 ms | Paused, and the frame of the resume |
| 41 on | 20 ms | 20 ms | |

`FixedUpdate` ran once in every frame in which `Time` moved, and in no other: not in
frame 0, not in frames 31 to 40. In the log it sits between the state changes and
`Update`:

```text
First
PreUpdate
FixedUpdate
Update: always
```

## A timer of the game's own

The example rings a bell for every half second of play:

From `examples/lifecycle/src/lib.rs`, lines 193-195:

```rust
/// Rings once for every half second of the game's time.
#[derive(Resource)]
struct HalfSecond(Timer);
```

From `examples/lifecycle/src/lib.rs`, lines 334-337:

```rust
        .insert_resource(HalfSecond(Timer::new(
            Duration::from_millis(500),
            TimerMode::Repeating,
        )))
```

From `examples/lifecycle/src/lib.rs`, lines 864-874:

```rust
/// A timer of the game's own: it moves only when a system ticks it.
fn half_seconds(
    time: Res<Time>,
    mut half: ResMut<HalfSecond>,
    log: Res<Log>,
    mut facts: ResMut<Facts>,
) {
    if half.0.tick(time.delta()).just_finished() && log.frame < CHECK_FRAME {
        facts.rang.push(log.frame);
    }
}
```

Line by line:

- The timer is a value in a resource. Nothing moves it but `tick`.
- `tick(time.delta())` adds this frame's time and gives the timer back;
  `just_finished()` is true in the frame it reached half a second.
- `half_seconds` is in the set `Order::Rules`, which does not run while paused, and
  `delta` is zero then anyway: the pause is not counted twice over.
- `start_round` calls `half.0.reset()`, so each round begins at zero.

Play begins in frame 11. The timer rang in **frame 46** at 50 Hz: 25 frames of 20 ms,
the ten paused frames not counted. At 60 Hz it rang in **frame 52**: 31 frames, because
30 frames of 16.666666 ms are a hair short of half a second. That is the general rule:
**a time is the same on PAL and NTSC, a frame number is not.** Never count frames for
something the player feels.

## When to use `FixedUpdate`

Rarely. The frame is already steady. Use it when a rule must give the same result at 50
and at 60 Hz step for step (physics with a fixed step, a tick-based simulation), and
set its rate yourself: [Time: fixed steps](../time.md#fixed-steps). Two things to
know:

- With `Clock::Real` and Bevy's own 64 steps a second, a 50 Hz frame holds one step or
  two: in a run of the example with `PS2_CLOCK=real`, `FixedUpdate` ran in frames
  1, 2, 3, 4, 4, 5, 6, 7, 7, 8 and so on (32 steps for every 25 frames).
- `just_pressed` is true for one *frame*, which may hold no step or two. Read buttons in
  `Update`, keep what was asked in a resource, act on it in `FixedUpdate`.

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Run with `PS2_REGION=ntsc` | All 35 checks pass. A frame of `Time` is 16.666666 ms; the half-second timer rings in frame 52 instead of 46 |
| Run with `PS2_CLOCK=real` | The game plays the same, but 7 or 8 of the checks that name frames fail (it differs from run to run): `FixedUpdate` now runs 64 times a second (twice in frames 4, 7, 11, 14 and so on), and the first step of `Time` was 22.15 ms and not 20 ms. This is why checks use the frame clock |
| `clock.set_relative_speed(0.5)` in `load` | `Time` moves 10 ms a frame while `Time<Real>` moves 20 ms; `FixedUpdate` runs every second frame (2, 4, 6 and so on); the square slides at half speed; the half-second timer does not ring before the checks at frame 80 |
| Take `clock.pause()` out of `pause_clock` | `Time` moves 20 ms in every frame of the pause, `FixedUpdate` runs in all 79 frames, the square slides on. The timer rings in frame 45: its system does not run while paused, but the frame of the resume now has time in it |
| Take the `tick` out of `half_seconds` | The timer never rings. A `Timer` is not moved by the engine; use a `Delay` component for one that is ([Time: delays](../time.md#delays)) |

## Common mistakes

- **Speeds without `delta_secs()`.**
- **Counting frames for time.** Thirty frames are 0.6 s on PAL and 0.5 s on NTSC.
- **Ticking a timer twice** (from two systems): it runs at double speed.
- **Expecting time in the first frame or in the frame of a resume.** `delta` is zero in
  both.
- **`Time::<Fixed>::from_hz` and `from_seconds`.** They take 64-bit floats; give the
  step as a `Duration`.

## Used in

Every example in which `FixedUpdate`, `Time::<Fixed>` or `Timer` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`display`](../display.md#the-display-example) | `FixedUpdate` at `examples/display/src/lib.rs` line 95 | Counts the fixed steps of a second |
| [`lifecycle`](example.md#the-lifecycle-example) | `FixedUpdate` at `examples/lifecycle/src/lib.rs` line 394; `Timer` at line 195 | A system at a pace of its own, and a timer |
| [`tweens`](../time/tweens.md#the-tweens-example) | `FixedUpdate` at `examples/tweens/src/lib.rs` line 172; `Time::<Fixed>` at line 167; `Timer` at line 145 | A step of its own length, and a timer |

In `examples/lifecycle` the checks to read are "Time has not moved in the first frame",
"paused: Time stands still", "the game's own timer rang" and "FixedUpdate ran once".

## What it costs

- Console status: **built for the console, not run on one yet**. `examples/lifecycle`
  passes its 35 checks on a PC and in a browser and links for the console (2304 KiB of
  the 4096 KiB a program may have).
- A system in `FixedUpdate` runs once for each step, so twice in a frame that holds
  two steps: keep what it does small.
- No measurement of any of this on a console is in the repository.

## Related

- [Time, tweens and random numbers](../time.md): timers, `Delay`, `Cooldown`, fixed
  steps at your own rate.
- [Display options](../display.md): PAL and NTSC, and the two clocks.
- [Sub-states and pausing](pause.md): what a paused clock stops.
