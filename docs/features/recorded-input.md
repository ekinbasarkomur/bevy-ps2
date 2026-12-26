# Recorded input and games that play by themselves

Category: [Features](README.md) › Input

## What it is

A `Recording` is what a controller did, frame by frame. Played in place of the
controller in a port, it drives a game the same way on every run and on all three
platforms: the game cannot tell. One switch, `self_play()`, says whether the game may
start such a script, or whether a person is playing.

## Turn it on

Call `play` on the [`Controllers`](../reference.md#controllers) resource with a
[`Recording`](../reference.md#recording). It costs nothing until a game asks for it.

## Smallest example

```rust
use bevy_ps2::{Controllers, Port, Recording};

fn start_demo(mut controllers: ResMut<Controllers>) {
    let script = Recording::new()
        .wait(10)                              // nothing for 10 frames
        .stick(1.0, 0.0, 30)                   // left stick right for 30
        .hold(GamepadButton::South, 1);        // a tap on ✕
    controllers.play(Port::ONE, script);
}

app.add_systems(Startup, start_demo.run_if(bevy_ps2::self_play));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `wait`, `hold`, `hold_all`, `stick`, `state`, `unplugged` | | The steps of a script, each for a number of frames |
| `controllers.play(port, recording)` | | Plays it from the next frame until it ends; then the real controller is back |
| `playing(port)`, `stop_playing(port)` | | Whether it still runs; ends it early |
| `controllers.record(port, frames)` | | Starts recording a real controller, with room for `frames` frames |
| `stop_recording(port)` | `None` | Ends it and hands the `Recording` over |
| `save(path)`, `Recording::load(path)`, `to_bytes()`, `from_bytes(..)` | | For a file |
| `bevy_ps2::self_play()` | true on the console and in every test; false in the PC's window and on the web page | May the game play by itself? |
| `bevy_ps2::self_play_asked()` | `false` | True only after the player pressed F1 or **Play by itself** |

## Blender properties

None: this is set in code.

## Example program

- [`players`](../examples/players.md): a recording written in code plays in place of
  both controllers.
- [`screens`](../examples/screens.md): the menus worked by a recording.
- [`walker`](../examples/walker.md): a character and its camera played by a recording.
- [`gleamway`](../examples/gleamway.md): a whole game that plays itself, and asks
  `self_play_asked`.

## Used in

Every example in which `Recording` or `self_play` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Recording` at `examples/aim/src/lib.rs` line 302; `self_play` at line 281 |  |
| [`aim-targets`](../examples/aim-targets.md) | `self_play` at `examples/aim-targets/src/lib.rs` line 221 |  |
| [`auto-lod`](../examples/auto-lod.md) | `self_play` at `examples/auto-lod/src/lib.rs` line 189 |  |
| [`bricks`](../examples/bricks.md) | `self_play` at `examples/bricks/src/lib.rs` line 242 |  |
| [`bumps`](../examples/bumps.md) | `self_play` at `examples/bumps/src/lib.rs` line 376 |  |
| [`cameras`](../examples/cameras.md) | `Recording` at `examples/cameras/src/lib.rs` line 316; `self_play` at line 313 |  |
| [`climb`](../examples/climb.md) | `self_play` at `examples/climb/src/lib.rs` line 280 |  |
| [`debugs`](../examples/debugs.md) | `Recording` at `examples/debugs/src/script.rs` line 92; `self_play` at `examples/debugs/src/lib.rs` line 185 |  |
| [`echoes`](../examples/echoes.md) | `self_play` at `examples/echoes/src/lib.rs` line 181 |  |
| [`embers`](../examples/embers.md) | `self_play` at `examples/embers/src/lib.rs` line 476 |  |
| [`extras`](../examples/extras.md) | `self_play` at `examples/extras/src/lib.rs` line 357 |  |
| [`feet`](../examples/feet.md) | `self_play` at `examples/feet/src/lib.rs` line 258 |  |
| [`fog`](../examples/fog.md) | `self_play` at `examples/fog/src/lib.rs` line 260 |  |
| [`forage`](../examples/forage.md) | `self_play` at `examples/forage/src/lib.rs` line 309 |  |
| [`gallery`](../examples/gallery.md) | `self_play` at `examples/gallery/src/lib.rs` line 177 |  |
| [`gleamway`](../examples/gleamway.md) | `Recording` at `examples/gleamway/src/demo.rs` line 61; `self_play` at line 206 |  |
| [`hopper`](../examples/hopper.md) | `self_play` at `examples/hopper/src/lib.rs` line 222 |  |
| [`jukebox`](../examples/jukebox.md) | `self_play` at `examples/jukebox/src/lib.rs` line 183 |  |
| [`lantern`](../examples/lantern.md) | `self_play` at `examples/lantern/src/lib.rs` line 418 |  |
| [`layers`](../examples/layers.md) | `self_play` at `examples/layers/src/lib.rs` line 201 |  |
| [`ledges`](../examples/ledges.md) | `self_play` at `examples/ledges/src/lib.rs` line 288 |  |
| [`levels`](../examples/levels.md) | `self_play` at `examples/levels/src/lib.rs` line 450 |  |
| [`menu`](../examples/menu.md) | `Recording` at `examples/menu/src/lib.rs` line 163; `self_play` at line 143 |  |
| [`mist`](../examples/mist.md) | `self_play` at `examples/mist/src/lib.rs` line 281 |  |
| [`motor`](../examples/motor.md) | `Recording` at `examples/motor/src/lib.rs` line 119; `self_play` at line 389 |  |
| [`players`](../examples/players.md) | `Recording` at `examples/players/src/lib.rs` line 94; `self_play` at line 161 |  |
| [`puppet`](../examples/puppet.md) | `self_play` at `examples/puppet/src/lib.rs` line 144 |  |
| [`screens`](../examples/screens.md) | `Recording` at `examples/screens/src/lib.rs` line 310; `self_play` at line 279 |  |
| [`sparks`](../examples/sparks.md) | `self_play` at `examples/sparks/src/lib.rs` line 125 |  |
| [`stress`](../examples/stress.md) | `self_play` at `examples/stress/src/lib.rs` line 127 |  |
| [`sweeps`](../examples/sweeps.md) | `self_play` at `examples/sweeps/src/lib.rs` line 291 |  |
| [`targets`](../examples/targets.md) | `self_play` at `examples/targets/src/lib.rs` line 353 |  |
| [`tiles`](../examples/tiles.md) | `self_play` at `examples/tiles/src/lib.rs` line 405 |  |
| [`tweens`](../examples/tweens.md) | `self_play` at `examples/tweens/src/lib.rs` line 310 |  |
| [`walker`](../examples/walker.md) | `Recording` at `examples/walker/src/lib.rs` line 117; `self_play` at line 315 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A recording replays the controller, not the game: the game does the same only if
  everything else it depends on is the same.
- Button pressures are not recorded: a played-back button reads 1.
- Recording sets aside 10 bytes per frame of room when it starts.
- A web page cannot write files, so it cannot save a recording.
- `self_play` does not change while a game runs.

## Guide and reference

- Guide: [Input: Recorded input for tests](../input.md#recorded-input-for-tests),
  [Games that play by themselves](../input.md#games-that-play-by-themselves),
  [Testing a game: Scripted and recorded input](../testing.md#scripted-and-recorded-input)
- Reference: [`Recording`](../reference.md#recording),
  [`RecordingError`](../reference.md#recordingerror), [`Controllers`](../reference.md#controllers),
  [`self_play`](../reference.md#self_play), [`self_play_asked`](../reference.md#self_play_asked)
- Related features: [Checks that run the same everywhere](self-checks.md),
  [A clock that steps one TV frame](frame-clock.md), [The controller](gamepad.md)
