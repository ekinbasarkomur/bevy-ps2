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
