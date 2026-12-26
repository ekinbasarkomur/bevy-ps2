# Bevy's App and ECS on the console

Category: [Features](README.md) › Platform and tools

## What it is

A game is an ordinary Bevy `App`: entities, components, systems, resources, messages,
`Time`, parents and `GlobalTransform`. [`Ps2Plugin`](../reference.md#ps2plugin) is what
makes that app run on a PlayStation 2, a PC and the web: it opens the screen, reads the
controllers, and runs one `App::update()` for every frame the TV shows.

## Turn it on

Add `Ps2Plugin` to the app and name the program's start with `ps2_rt::entry!`. The game
is a `no_std` library with no platform-specific code. Each Bevy crate is a dependency of
its own with `default-features = false`, as the examples' `Cargo.toml` files show.

## Smallest example

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ps2::Ps2Plugin;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Ps2Plugin` | | The runner, the clocks, the controllers, transforms, drawing and sound |
| [`bevy_ps2::small_app()`](../reference.md#small_app) | | `App::new()` without Bevy's list of reflected types: about 400 KB less of program when reflection is on |
| cargo feature `reflect` | off | Bevy's reflection; about 430 KiB of a console program |
| [`DisplaySettings`](../reference.md#displaysettings) | the console's own | Inserted before the plugin: the TV standard, the clock, the picture's shape |
| Your systems | | In `Startup` and `Update`; a system that looks at the finished previous frame goes in `First` |

## Blender properties

None: this is set in code.

## Example program

- [`quads`](../examples/quads.md): a Bevy game loop with 500 bouncing rectangles.
- [`ecs-bench`](../examples/ecs-bench.md): what the `App` and the ECS cost in time and
  memory.
- [`gleamway`](../examples/gleamway.md): a whole game, started with `small_app()`.

## Cost and limits

- Console status: **run on a real PlayStation 2**. Measured there: an empty
  `App::update()` takes 297 µs; 5000 entities with one movement system take 1137 µs a
  frame; an empty `App` uses 43 KB of heap and 5000 entities 693 KB.
- Only Bevy's core runs here: `bevy_ecs`, `bevy_app`, `bevy_time`, the gamepad part of
  `bevy_input`, `bevy_transform`, `bevy_math`. Bevy's own renderer, windows, sound,
  assets and UI do not; the engine has its own in their place.
- There is no `std`: use `core` and `alloc`.
- The work of an engine feature starts when the game first uses it. Until then it takes
  no time in a frame and its code is not in the program.
- On the web only games built on `Ps2Plugin`, or programs that run to completion, work.

## Guide and reference

- Guide: [Bevy in brief](../bevy-in-brief.md#where-ps2plugin-fits),
  [Bevy on the console](../inside/bevy-on-the-console.md#2-which-parts-of-bevy-can-run-there)
- Reference: [`Ps2Plugin`](../reference.md#ps2plugin), [`small_app`](../reference.md#small_app)
- Related features: [A clock that steps one TV frame](frame-clock.md),
  [Frame counters](frame-counters.md), [The controller](gamepad.md)
