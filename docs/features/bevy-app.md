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

## Used in

Every example in which `Ps2Plugin` or `small_app` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Ps2Plugin` at `examples/aim/src/lib.rs` line 171 |  |
| [`aim-targets`](../examples/aim-targets.md) | `Ps2Plugin` at `examples/aim-targets/src/lib.rs` line 151 |  |
| [`assets`](../examples/assets.md) | `Ps2Plugin` at `examples/assets/src/lib.rs` line 37 |  |
| [`auto-lod`](../examples/auto-lod.md) | `Ps2Plugin` at `examples/auto-lod/src/lib.rs` line 90 |  |
| [`beep`](../examples/beep.md) | `Ps2Plugin` at `examples/beep/src/lib.rs` line 32 |  |
| [`bigvram`](../examples/bigvram.md) | `Ps2Plugin` at `examples/bigvram/src/lib.rs` line 58 |  |
| [`bricks`](../examples/bricks.md) | `Ps2Plugin` at `examples/bricks/src/lib.rs` line 128 |  |
| [`bumps`](../examples/bumps.md) | `Ps2Plugin` at `examples/bumps/src/lib.rs` line 167 |  |
| [`cameras`](../examples/cameras.md) | `Ps2Plugin` at `examples/cameras/src/lib.rs` line 149 |  |
| [`climb`](../examples/climb.md) | `Ps2Plugin` at `examples/climb/src/lib.rs` line 159 |  |
| [`cubes`](../examples/cubes.md) | `Ps2Plugin` at `examples/cubes/src/lib.rs` line 36 |  |
| [`debugs`](../examples/debugs.md) | `Ps2Plugin` at `examples/debugs/src/lib.rs` line 94 |  |
| [`display`](../examples/display.md) | `Ps2Plugin` at `examples/display/src/lib.rs` line 85 |  |
| [`dusk`](../examples/dusk.md) | `Ps2Plugin` at `examples/dusk/src/lib.rs` line 96 |  |
| [`echoes`](../examples/echoes.md) | `Ps2Plugin` at `examples/echoes/src/lib.rs` line 112 |  |
| [`embers`](../examples/embers.md) | `Ps2Plugin` at `examples/embers/src/lib.rs` line 156 |  |
| [`extras`](../examples/extras.md) | `Ps2Plugin` at `examples/extras/src/lib.rs` line 186 |  |
| [`feet`](../examples/feet.md) | `Ps2Plugin` at `examples/feet/src/lib.rs` line 102 |  |
| [`fog`](../examples/fog.md) | `Ps2Plugin` at `examples/fog/src/lib.rs` line 78 |  |
| [`forage`](../examples/forage.md) | `Ps2Plugin` at `examples/forage/src/lib.rs` line 214 |  |
| [`gallery`](../examples/gallery.md) | `Ps2Plugin` at `examples/gallery/src/lib.rs` line 93 |  |
| [`gleamway`](../examples/gleamway.md) | `Ps2Plugin` at `examples/gleamway/src/lib.rs` line 312; `small_app` at line 310 |  |
| [`hopper`](../examples/hopper.md) | `Ps2Plugin` at `examples/hopper/src/lib.rs` line 128 |  |
| [`jukebox`](../examples/jukebox.md) | `Ps2Plugin` at `examples/jukebox/src/lib.rs` line 115 |  |
| [`lantern`](../examples/lantern.md) | `Ps2Plugin` at `examples/lantern/src/lib.rs` line 127 |  |
| [`launches`](../examples/launches.md) | `Ps2Plugin` at `examples/launches/src/lib.rs` line 112 |  |
| [`layers`](../examples/layers.md) | `Ps2Plugin` at `examples/layers/src/lib.rs` line 100 |  |
| [`ledges`](../examples/ledges.md) | `Ps2Plugin` at `examples/ledges/src/lib.rs` line 168 |  |
| [`levels`](../examples/levels.md) | `Ps2Plugin` at `examples/levels/src/lib.rs` line 167 |  |
| [`menu`](../examples/menu.md) | `Ps2Plugin` at `examples/menu/src/lib.rs` line 112 |  |
| [`mist`](../examples/mist.md) | `Ps2Plugin` at `examples/mist/src/lib.rs` line 110 |  |
| [`mixes`](../examples/mixes.md) | `Ps2Plugin` at `examples/mixes/src/lib.rs` line 81 |  |
| [`models`](../examples/models.md) | `Ps2Plugin` at `examples/models/src/lib.rs` line 31 |  |
| [`motor`](../examples/motor.md) | `Ps2Plugin` at `examples/motor/src/lib.rs` line 203 |  |
| [`music`](../examples/music.md) | `Ps2Plugin` at `examples/music/src/lib.rs` line 29 |  |
| [`pictures`](../examples/pictures.md) | `Ps2Plugin` at `examples/pictures/src/lib.rs` line 40 |  |
| [`players`](../examples/players.md) | `Ps2Plugin` at `examples/players/src/lib.rs` line 99 |  |
| [`puppet`](../examples/puppet.md) | `Ps2Plugin` at `examples/puppet/src/lib.rs` line 88 |  |
| [`quads`](../examples/quads.md) | `Ps2Plugin` at `examples/quads/src/lib.rs` line 42 |  |
| [`rally`](../examples/rally.md) | `Ps2Plugin` at `examples/rally/src/lib.rs` line 99 |  |
| [`saves`](../examples/saves.md) | `Ps2Plugin` at `examples/saves/src/lib.rs` line 22 |  |
| [`scene`](../examples/scene.md) | `Ps2Plugin` at `examples/scene/src/lib.rs` line 68 |  |
| [`screens`](../examples/screens.md) | `Ps2Plugin` at `examples/screens/src/lib.rs` line 267 |  |
| [`slots`](../examples/slots.md) | `Ps2Plugin` at `examples/slots/src/lib.rs` line 182 |  |
| [`sparks`](../examples/sparks.md) | `Ps2Plugin` at `examples/sparks/src/lib.rs` line 95 |  |
| [`sprites`](../examples/sprites.md) | `Ps2Plugin` at `examples/sprites/src/lib.rs` line 35 |  |
| [`stress`](../examples/stress.md) | `Ps2Plugin` at `examples/stress/src/lib.rs` line 85 |  |
| [`sweeps`](../examples/sweeps.md) | `Ps2Plugin` at `examples/sweeps/src/lib.rs` line 156 |  |
| [`targets`](../examples/targets.md) | `Ps2Plugin` at `examples/targets/src/lib.rs` line 187 |  |
| [`tiles`](../examples/tiles.md) | `Ps2Plugin` at `examples/tiles/src/lib.rs` line 400 |  |
| [`tweens`](../examples/tweens.md) | `Ps2Plugin` at `examples/tweens/src/lib.rs` line 164 |  |
| [`walker`](../examples/walker.md) | `Ps2Plugin` at `examples/walker/src/lib.rs` line 182 |  |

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
