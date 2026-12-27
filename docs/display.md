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

## The features of this chapter, one by one

### Display options: PAL, NTSC and 16:9

#### What it is

Three things a game can decide about the screen: which TV standard it puts out (PAL at
50 Hz or NTSC at 60 Hz), what its clock follows, and whether the picture is drawn for a
TV set to 16:9. A game that decides nothing keeps the console's own standard, real time
and a 4:3 picture.

#### Turn it on

Insert a [`DisplaySettings`](reference.md#displaysettings) resource **before**
`Ps2Plugin`, which opens the screen with it. Inserted later it does nothing, and the
program says so. The picture's shape can also be changed while the game runs, with
`display.set_aspect(..)`. Nothing is added to the frame of a game that sets none of it.

#### Smallest example

```rust
use bevy_ps2::{Aspect, Clock, DisplaySettings, Ps2Plugin, Region};

App::new()
    .insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),    // 640x448 at 60 Hz on any console
        clock: Clock::Real,
        aspect: Aspect::Wide,          // drawn for a TV set to 16:9
    })
    .add_plugins(Ps2Plugin)
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `region` | `None`: the console's own | `Some(Region::Pal)`: 640x512 at 50 Hz. `Some(Region::Ntsc)`: 640x448 at 60 Hz |
| `clock` | `Clock::Real` | `Clock::Frame`: see [A clock that steps one TV frame](#a-clock-that-steps-one-tv-frame) |
| `aspect` | `Aspect::Standard` | `Aspect::Wide`: the 3D camera sees a third more to the sides; 2D is unchanged |
| `display.set_aspect(Aspect)` | | The shape from the next frame on, for an options menu |
| `display.aspect().squeeze()` | | What to multiply a 2D width by to keep its shape: 0.75 on a wide screen |
| `PS2_REGION=ntsc` (PC) | PAL | Decides only when the game leaves the choice open |
| `PS2_ASPECT=wide` or `standard` (PC) | the game's | Overrides the game's starting choice |

#### Blender properties

None: this is set in code.

#### Example program

- [`display`](#the-display-example): the frame clock, and a switch from 4:3 to 16:9
  with a cube that stays square and a disc that stays round.

#### Used in

Every example in which `DisplaySettings`, `Region` or `Aspect` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `DisplaySettings` at `examples/auto-lod/src/lib.rs` line 86 |  |
| [`display`](#the-display-example) | `DisplaySettings` at `examples/display/src/lib.rs` line 81; `Region` at line 193; `Aspect` at line 163 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `DisplaySettings` at `examples/extras/src/lib.rs` line 182 |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `DisplaySettings` at `examples/lod-props/src/lib.rs` line 167 |  |
| [`motor`](characters/intent.md#the-motor-example) | `DisplaySettings` at `examples/motor/src/lib.rs` line 199 |  |
| [`walker`](characters.md#the-walker-example) | `DisplaySettings` at `examples/walker/src/lib.rs` line 178 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. Nobody has watched it
  on a TV.
- The TV standard cannot change while the game runs: store the player's choice and use
  it at the next start. The TV has to be able to show the standard chosen.
- The console cannot tell what the TV is set to: ask the player.
- A PS2 has no wide video mode. The frame buffer stays 640 wide and the TV stretches it;
  sprites and text look a third wider unless the game squeezes them.
- No progressive scan (480p), no 512-pixel-wide frame buffer, no "PAL60".

#### Guide and reference

- Guide: [Display options](#2-pal-or-ntsc),
  [a wide screen](#4-a-wide-screen)
- Reference: [`DisplaySettings`](reference.md#displaysettings),
  [`Region`](reference.md#region), [`Aspect`](reference.md#aspect),
  [`Display`](reference.md#display)
- Related features: [A clock that steps one TV frame](#a-clock-that-steps-one-tv-frame),
  [Anchors and the TV's safe area](ui.md#anchors-and-the-tvs-safe-area), [Settings that are kept](saves.md#settings-that-are-kept)

### A clock that steps one TV frame

#### What it is

With [`Clock::Frame`](reference.md#clock) every update moves Bevy's `Time` by exactly
one TV frame: 1/50 s on a PAL screen, 1/60 s on an NTSC one. The same run then gives the
same numbers every time, on every platform, so positions can be checked exactly and a
picture's checksum holds. A frame that comes late slows the game down instead of making
it jump.

#### Turn it on

Set `clock: Clock::Frame` in a [`DisplaySettings`](reference.md#displaysettings)
inserted before `Ps2Plugin`. On a PC, `PS2_CLOCK=frame` tries it on a game without
changing the game.

#### Smallest example

```rust
App::new()
    .insert_resource(DisplaySettings { clock: Clock::Frame, ..Default::default() })
    .add_plugins(Ps2Plugin)
```

```sh
PS2_CLOCK=frame ./x pc scene --release --test    # the same "framebuffer crc32" each run
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `clock` in `DisplaySettings` | `Clock::Real` | `Real`: a late frame counts for as long as it took. `Frame`: one TV frame per update |
| `PS2_CLOCK` (PC) | what the game asked for | `frame` or `real`; wins over the game's choice |
| `display.clock()` | | What `Time` follows in this run |
| `Time::<Fixed>` inserted after the plugin | one TV frame | Another fixed step; still the same in every run |

#### Blender properties

None: this is set in code.

#### Example program

- [`display`](#the-display-example): a bar that is at the same place, to the bit, in
  every run, and as fast at 50 Hz as at 60.
- [`motor`](characters/intent.md#the-motor-example), [`walker`](characters.md#the-walker-example),
  [`extras`](models/billboards-and-copies.md#the-extras-example), [`auto-lod`](lod/examples.md#the-auto-lod-example): ask for the
  frame clock so that their checks see the same run every time.

#### Used in

Every example in which `Clock` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Clock` at `examples/auto-lod/src/lib.rs` line 87 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Clock` at `examples/debugs/src/lib.rs` line 86 |  |
| [`display`](#the-display-example) | `Clock` at `examples/display/src/lib.rs` line 82 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Clock` at `examples/extras/src/lib.rs` line 183 |  |
| [`forage`](examples/forage.md) | `Clock` at `examples/forage/src/lib.rs` line 177 |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Clock` at `examples/lod-props/src/lib.rs` line 168 |  |
| [`menu`](ui.md#the-menu-example) | `Clock` at `examples/menu/src/lib.rs` line 103 |  |
| [`motor`](characters/intent.md#the-motor-example) | `Clock` at `examples/motor/src/lib.rs` line 200 |  |
| [`rally`](examples/rally.md) | `Clock` at `examples/rally/src/lib.rs` line 92 |  |
| [`walker`](characters.md#the-walker-example) | `Clock` at `examples/walker/src/lib.rs` line 179 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- It is Bevy's own switch, `TimeUpdateStrategy::ManualDuration`, with a fixed step of the
  same length: `FixedUpdate` runs exactly once per update. `Time<Real>` counts frames
  too; pausing and `set_relative_speed` work as ever.
- When an update takes longer than a TV frame on the console, the game runs at half
  speed for that moment. Pick the frame clock when the same result matters more than
  keeping pace: checks, replays, recorded input.
- Between 50 and 60 Hz the numbers differ, as the step does: keep a checksum per region.
- [`FrameStats`](reference.md#framestats) is not affected: its times are always real.

#### Guide and reference

- Guide: [Display options: 3. The clock](#3-the-clock),
  [Testing: a clock that is the same in every run](testing.md#a-clock-that-is-the-same-in-every-run)
- Reference: [`Clock`](reference.md#clock),
  [`DisplaySettings`](reference.md#displaysettings)
- Related features: [Display options: PAL, NTSC and 16:9](#display-options-pal-ntsc-and-169),
  [Fixed steps](time.md#fixed-steps), [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere),
  [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves)

## The examples of this chapter

### The `display` example

#### What it shows

Display options: a clock that steps one TV frame per update, so a bar is at the same place
in every run, and a switch from 4:3 to 16:9 with a cube that stays square and a disc that
stays round on the TV.

#### Picture

![The example display on screen](images/examples/display.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc display --run` |
| In a browser | `./x web display --run` |
| On a console | `./x ps2 display --release --run` |
| Its checks | `./x pc display --test`, `./x web display --test`, `./x ps2 display --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

16 checks in a run on a PC (`./x pc display --test`); the program prints each with `ok` or
`FAIL`:

- the cube's face is where the view says it is at 4:3
- the cube's face is square on the TV at 4:3
- the disc is as wide as its squeeze says, and as high as ever at 4:3
- the game starts at 4:3
- the game got the clock it asked for
- picture is identical to the reference at 4:3
- the cube's face is where the view says it is at 16:9
- the cube's face is square on the TV at 16:9
- the disc is as wide as its squeeze says, and as high as ever at 16:9
- at 16:9 the face is three quarters as wide in the frame buffer, and as high
- picture is identical to the reference at 16:9
- one update for every frame shown
- time has moved one TV frame per update, exactly
- FixedUpdate ran once per update after the first
- after a second of frames the bar is exactly where the sum puts it
- a second moves the bar by its speed, at 50 Hz and at 60 Hz

The source has 12 `.check(` calls: some run more than once, or only on some platforms.

`PS2_REGION=ntsc ./x pc display --test` runs the same checks at 60 Hz.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 115 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 134 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 85 |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 267; `View` at line 243 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 241 |
| [Display options: PAL, NTSC and 16:9](#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 81; `Region` at line 193; `Aspect` at line 163 |
| [A clock that steps one TV frame](#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 82 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 107; `Camera3d` at line 103; `Light` at line 88 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 74 |
| [Fixed steps](time.md#fixed-steps) | `FixedUpdate` at `src/lib.rs` line 95; `Fixed` at line 245 |
| [Panels, bars and icons](ui.md#panels-bars-and-icons) | `Bar` at `src/lib.rs` line 55 |
- **Engine types:** [`Aspect`](reference.md#aspect),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Clock`](reference.md#clock), [`Color`](reference.md#color),
  [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FrameStats`](reference.md#framestats), [`Light`](reference.md#light),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad), [`Region`](reference.md#region),
  [`Text`](reference.md#text), [`View`](reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/display/src/lib.rs`.

#### See also

- Guide: [Display options](display.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
