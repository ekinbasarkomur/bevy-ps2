# A clock that steps one TV frame

Category: [Features](README.md) › Platform and tools

## What it is

With [`Clock::Frame`](../reference.md#clock) every update moves Bevy's `Time` by exactly
one TV frame: 1/50 s on a PAL screen, 1/60 s on an NTSC one. The same run then gives the
same numbers every time, on every platform, so positions can be checked exactly and a
picture's checksum holds. A frame that comes late slows the game down instead of making
it jump.

## Turn it on

Set `clock: Clock::Frame` in a [`DisplaySettings`](../reference.md#displaysettings)
inserted before `Ps2Plugin`. On a PC, `PS2_CLOCK=frame` tries it on a game without
changing the game.

## Smallest example

```rust
App::new()
    .insert_resource(DisplaySettings { clock: Clock::Frame, ..Default::default() })
    .add_plugins(Ps2Plugin)
```

```sh
PS2_CLOCK=frame ./x pc scene --release --test    # the same "framebuffer crc32" each run
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `clock` in `DisplaySettings` | `Clock::Real` | `Real`: a late frame counts for as long as it took. `Frame`: one TV frame per update |
| `PS2_CLOCK` (PC) | what the game asked for | `frame` or `real`; wins over the game's choice |
| `display.clock()` | | What `Time` follows in this run |
| `Time::<Fixed>` inserted after the plugin | one TV frame | Another fixed step; still the same in every run |

## Blender properties

None: this is set in code.

## Example program

- [`display`](../examples/display.md): a bar that is at the same place, to the bit, in
  every run, and as fast at 50 Hz as at 60.
- [`motor`](../examples/motor.md), [`walker`](../examples/walker.md),
  [`extras`](../examples/extras.md), [`auto-lod`](../examples/auto-lod.md): ask for the
  frame clock so that their checks see the same run every time.

## Used in

Every example in which `Clock` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `Clock` at `examples/auto-lod/src/lib.rs` line 87 |  |
| [`debugs`](../examples/debugs.md) | `Clock` at `examples/debugs/src/lib.rs` line 86 |  |
| [`display`](../examples/display.md) | `Clock` at `examples/display/src/lib.rs` line 82 |  |
| [`extras`](../examples/extras.md) | `Clock` at `examples/extras/src/lib.rs` line 183 |  |
| [`forage`](../examples/forage.md) | `Clock` at `examples/forage/src/lib.rs` line 177 |  |
| [`menu`](../examples/menu.md) | `Clock` at `examples/menu/src/lib.rs` line 103 |  |
| [`motor`](../examples/motor.md) | `Clock` at `examples/motor/src/lib.rs` line 200 |  |
| [`rally`](../examples/rally.md) | `Clock` at `examples/rally/src/lib.rs` line 92 |  |
| [`walker`](../examples/walker.md) | `Clock` at `examples/walker/src/lib.rs` line 179 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- It is Bevy's own switch, `TimeUpdateStrategy::ManualDuration`, with a fixed step of the
  same length: `FixedUpdate` runs exactly once per update. `Time<Real>` counts frames
  too; pausing and `set_relative_speed` work as ever.
- When an update takes longer than a TV frame on the console, the game runs at half
  speed for that moment. Pick the frame clock when the same result matters more than
  keeping pace: checks, replays, recorded input.
- Between 50 and 60 Hz the numbers differ, as the step does: keep a checksum per region.
- [`FrameStats`](../reference.md#framestats) is not affected: its times are always real.

## Guide and reference

- Guide: [Display options: 3. The clock](../display.md#3-the-clock),
  [Testing: a clock that is the same in every run](../testing.md#a-clock-that-is-the-same-in-every-run)
- Reference: [`Clock`](../reference.md#clock),
  [`DisplaySettings`](../reference.md#displaysettings)
- Related features: [Display options: PAL, NTSC and 16:9](display-options.md),
  [Fixed steps](fixed-steps.md), [Checks that run the same everywhere](self-checks.md),
  [Recorded input and games that play by themselves](recorded-input.md)
