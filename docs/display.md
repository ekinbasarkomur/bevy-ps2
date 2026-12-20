# Display options: PAL or NTSC, the clock, wide screen

Three things a game can decide about the screen: which TV standard it puts out, what
its clock follows, and whether the picture is drawn for a 16:9 TV. `examples/display`
uses all three and checks them:

```sh
./x pc display --test     # or: ./x pc display --run, ./x web display --run
```

**Not run on a console yet.** Everything on this page passes its checks on a PC and on
the web (`examples/display`, 16 checks) and compiles for the console; nobody has
watched it on a TV. The checklist for that run is in `console-todo/display.md`.

A game that decides nothing keeps what it had: the console's own standard, a clock
that tells real time, a 4:3 picture. Nothing is added to its frame.

| Want | Set | Default |
|---|---|---|
| 50 Hz or 60 Hz whatever the console is | `region: Some(Region::Pal)` or `Some(Region::Ntsc)` | `None`: the console's own |
| The same run every time; one step per TV frame | `clock: Clock::Frame` | `Clock::Real` |
| A picture for a wide TV | `aspect: Aspect::Wide`, or `display.set_aspect(Aspect::Wide)` later | `Aspect::Standard` |

## 1. Say what you want before the screen opens

The plugin opens the screen, so the settings go in first:

```rust
use bevy_ps2::{Aspect, Clock, DisplaySettings, Ps2Plugin, Region};

fn main() {
    App::new()
        .insert_resource(DisplaySettings {
            region: None,              // or Some(Region::Ntsc), Some(Region::Pal)
            clock: Clock::Frame,
            aspect: Aspect::Standard,
        })
        .add_plugins(Ps2Plugin)
        .add_systems(Startup, setup)
        .run();
}
```

Inserted after the plugin, the settings do nothing, and the program says so when it
starts (`DisplaySettings was inserted after Ps2Plugin: too late ...`).

What the screen then is can be read from [`Display`](reference.md#display):
`display.screen.region`, `display.hz()` (50 or 60), `display.clock()`,
`display.aspect()`.

## 2. PAL or NTSC

| | Picture | Updates a second |
|---|---|---|
| `Region::Pal` | 640 x 512 | 50 |
| `Region::Ntsc` | 640 x 448 | 60 |

With `region: None` a European console puts out PAL and every other one NTSC, as
before. With `Some(...)` the game puts out that standard on any console: this is the
"60 Hz mode" many European games offered. The TV has to be able to show it. Most PAL
TVs show a 60 Hz picture (over RGB in colour; over composite some show it in black and
white); few NTSC TVs show 50 Hz. So leave it at `None` unless the player has chosen,
and a game that offers the choice should ask "can you read this?" and go back by
itself when nobody answers. The standard cannot change while the game runs: store the
player's choice (see [Saves](saves.md)) and use it at the next start.

What a game has to do about 50 and 60:

- **Speed:** multiply by `time.delta_secs()` ([Time](time.md)). A game that moves
  "2 pixels a frame" is a fifth faster at 60 Hz.
- **Height:** the picture is 512 or 448 lines. Lay 2D out from the centre or with
  [anchors](ui.md#3-corners-edges-and-the-safe-area), never from fixed rows near the
  bottom. The 3D picture has the same shape on both: only the number of lines differs.
- **Budget:** a frame is 20 ms at 50 Hz and 16.7 ms at 60 Hz. A game that only just
  holds 50 will miss frames at 60.

On a PC, `PS2_REGION=ntsc` chooses for a game that leaves the choice open; a game that
has set `region` gets what it set. On the web an open choice is PAL.

On the console the mode is set with the same kernel call as before (PS2SDK's
`SetGsCrt`, interlaced, mode 2 for NTSC or 3 for PAL); only who picks the number has
changed.

## 3. The clock

`Clock::Real` (the default) is real time: on a console the CPU's cycle counter, so a
frame that came late counts for as long as it took, and `delta_secs()` is a little
different every frame. On a PC and the web each update moves the clock one TV frame,
but *when* within the frame Bevy looks at it depends on the machine, so two runs of the
same game differ in the last digits: `examples/scene` printed a different checksum of
its picture on every run.

`Clock::Frame` makes time follow the TV: **every update moves `Time` by exactly one
frame**, 1/50 s on a PAL screen and 1/60 s on an NTSC one.

- A game written with `delta_secs()` runs at the same speed at 50 and at 60 Hz, as
  before: the step is longer when there are fewer of them. (`examples/display` moves a
  bar at 120 pixels a second and checks that it has gone 120 pixels after 50 PAL
  frames and after 60 NTSC ones.)
- The same run gives the same numbers every time, on every platform: positions can be
  checked exactly and a picture's checksum holds. With the frame clock `examples/scene`
  prints the same checksum on every run.
- `FixedUpdate` runs exactly once per update, because the plugin makes the fixed step
  as long as a frame. Set another step and it runs at that rate instead, still the
  same in every run: `app.insert_resource(Time::<Fixed>::from_hz(100.0))` after the
  plugin.
- **A frame that comes late slows the game down.** When an update takes longer than a
  TV frame on the console, the picture is shown one vertical blank later and the game's
  time still moves by one frame: for that moment the game runs at half speed instead
  of jumping. With `Clock::Real` the game jumps instead (a longer `delta_secs()`).
  Neither skips an update. Pick the frame clock when the same result matters more than
  keeping pace: for checks, replays, recorded input, and games that hold their frame
  rate anyway.
- In the first update `delta_secs()` is 0, as always.

This is Bevy's own switch, not another clock: the plugin inserts
`TimeUpdateStrategy::ManualDuration(one frame)`. `Time<Real>` therefore counts frames
too, `Time<Virtual>` follows it, and pausing and `set_relative_speed` work as ever. A
game can change the strategy itself later (`examples/tiles` runs its script on a manual
clock and then hands time back with `TimeUpdateStrategy::Automatic`).
[`FrameStats`](reference.md#framestats) is not affected: `work_micros` and
`period_micros` are always measured in real time.

On a PC, `PS2_CLOCK=frame` (or `real`) overrides the game's choice, to see whether a
game's run is the same every time without changing it:

```sh
PS2_CLOCK=frame ./x pc scene --release --test    # the same "framebuffer crc32" each run
```

## 4. A wide screen

A PS2 has no wide video mode. A wide-screen game draws into the same frame buffer and
the TV, set to 16:9 by its owner, stretches the picture sideways by a third. So that a
ball is still round then, the game draws it a quarter narrower.

```rust
// At the start: DisplaySettings { aspect: Aspect::Wide, .. }.
// Or from the options menu, any time:
fn wide_screen(mut display: ResMut<Display>) {
    display.set_aspect(Aspect::Wide);
}
```

- **3D follows by itself.** The camera's `fov_degrees` stays the angle from top to
  bottom; at `Aspect::Wide` the camera sees a third more to the left and right.
  [`View`](reference.md#view) knows: `world_to_screen` and `screen_to_ray` stay exact.
  The shape enters the 3D maths in one place (`View`), from `display.aspect()`.
- **2D does not change.** One unit is still one pixel of the frame buffer, and the
  screen is still 640 wide: [anchors](ui.md#3-corners-edges-and-the-safe-area) keep
  things in their corners and the safe area is the same. But the TV shows every pixel a
  third wider, so sprites and text look wider. That is how most wide-screen games of
  the time looked, and a HUD survives it. For what must keep its shape, multiply the
  width by `display.aspect().squeeze()` (0.75 on a wide screen, 1 otherwise):

  ```rust
  quad.size.x = 80.0 * display.aspect().squeeze();
  ```

  A sprite squeezed this way loses a quarter of its columns; art drawn for the wide
  picture looks better than art squeezed into it.
- **The PC's window and the web page** take the shape of the TV the game draws for:
  16:9 when the game asks for wide, and they change when `set_aspect` is called. The
  frame buffer, its checksum and `PS2_DUMP` pictures stay 640 pixels wide.
- On a PC, `PS2_ASPECT=wide` (or `standard`) overrides the game's starting choice.

The console cannot tell what the TV is set to: ask the player, and store the answer.

## What is not here

- **Progressive scan (480p)** and a **512-pixel-wide frame buffer** are not built:
  the [roadmap](ROADMAP.md) says what each takes.
- PAL at 60 Hz with PAL colour ("PAL60") is not a mode the kernel call offers; forcing
  `Region::Ntsc` on a PAL console is the 60 Hz mode games used.

The types are in the [reference](reference.md#displaysettings). Back to the
[index](README.md).
