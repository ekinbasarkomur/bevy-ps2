# Display options: PAL, NTSC and 16:9

Category: [Features](README.md) › Platform and tools

## What it is

Three things a game can decide about the screen: which TV standard it puts out (PAL at
50 Hz or NTSC at 60 Hz), what its clock follows, and whether the picture is drawn for a
TV set to 16:9. A game that decides nothing keeps the console's own standard, real time
and a 4:3 picture.

## Turn it on

Insert a [`DisplaySettings`](../reference.md#displaysettings) resource **before**
`Ps2Plugin`, which opens the screen with it. Inserted later it does nothing, and the
program says so. The picture's shape can also be changed while the game runs, with
`display.set_aspect(..)`. Nothing is added to the frame of a game that sets none of it.

## Smallest example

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

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `region` | `None`: the console's own | `Some(Region::Pal)`: 640x512 at 50 Hz. `Some(Region::Ntsc)`: 640x448 at 60 Hz |
| `clock` | `Clock::Real` | `Clock::Frame`: see [A clock that steps one TV frame](frame-clock.md) |
| `aspect` | `Aspect::Standard` | `Aspect::Wide`: the 3D camera sees a third more to the sides; 2D is unchanged |
| `display.set_aspect(Aspect)` | | The shape from the next frame on, for an options menu |
| `display.aspect().squeeze()` | | What to multiply a 2D width by to keep its shape: 0.75 on a wide screen |
| `PS2_REGION=ntsc` (PC) | PAL | Decides only when the game leaves the choice open |
| `PS2_ASPECT=wide` or `standard` (PC) | the game's | Overrides the game's starting choice |

## Blender properties

None: this is set in code.

## Example program

- [`display`](../examples/display.md): the frame clock, and a switch from 4:3 to 16:9
  with a cube that stays square and a disc that stays round.

## Used in

Every example in which `DisplaySettings`, `Region` or `Aspect` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `DisplaySettings` at `examples/auto-lod/src/lib.rs` line 86 |  |
| [`display`](../examples/display.md) | `DisplaySettings` at `examples/display/src/lib.rs` line 81; `Region` at line 193; `Aspect` at line 163 |  |
| [`extras`](../examples/extras.md) | `DisplaySettings` at `examples/extras/src/lib.rs` line 182 |  |
| [`motor`](../examples/motor.md) | `DisplaySettings` at `examples/motor/src/lib.rs` line 199 |  |
| [`walker`](../examples/walker.md) | `DisplaySettings` at `examples/walker/src/lib.rs` line 178 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. Nobody has watched it
  on a TV.
- The TV standard cannot change while the game runs: store the player's choice and use
  it at the next start. The TV has to be able to show the standard chosen.
- The console cannot tell what the TV is set to: ask the player.
- A PS2 has no wide video mode. The frame buffer stays 640 wide and the TV stretches it;
  sprites and text look a third wider unless the game squeezes them.
- No progressive scan (480p), no 512-pixel-wide frame buffer, no "PAL60".

## Guide and reference

- Guide: [Display options](../display.md#2-pal-or-ntsc),
  [a wide screen](../display.md#4-a-wide-screen)
- Reference: [`DisplaySettings`](../reference.md#displaysettings),
  [`Region`](../reference.md#region), [`Aspect`](../reference.md#aspect),
  [`Display`](../reference.md#display)
- Related features: [A clock that steps one TV frame](frame-clock.md),
  [Anchors and the TV's safe area](safe-area.md), [Settings that are kept](saved-settings.md)
