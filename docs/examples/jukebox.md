# `jukebox`

Category: [Examples](README.md) › Sound

## What it shows

A sound playground: single sounds, a looped voice with its pitch bent, a tune sequenced in
code and music from a file, with a level meter.

## Picture

![The example jukebox on screen](../images/examples/jukebox.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc jukebox --run` |
| In a browser | `./x web jukebox --run` |
| On a console | `./x ps2 jukebox --release --run` |
| Its checks | `./x pc jukebox --test`, `./x web jukebox --test`, `./x ps2 jukebox --release --test` |

## Controls

Cross: the sequenced tune on and off. Triangle: the music file on and off. Circle: a thud.
Square: a chirp. R1 held: the siren, its pitch on the left stick. D-pad up and down: the
music's volume. In a test and on a console a script plays the first seconds.

## What it checks

11 checks (`./x pc jukebox --test`); the program prints each with `ok` or `FAIL`:

- the sound output opened
- the sequencer steps eight times a second
- the tune in code is heard
- the single sounds are heard
- a looped voice plays until it is stopped
- with everything stopped the mix is silent
- the music file starts
- the music is heard
- the music moves on
- the meter shows the level
- a missing music file is reported

## Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/drift.wav` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 115 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 181 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 181; `GamepadButton` at line 201 |
| [Music from a file](../features/music.md) | `.play_music` at `src/lib.rs` line 262; `.stop_music` at line 266; `MusicError` at line 90 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 152 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 183 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 376 |
| [Sound effects](../features/sound-effects.md) | `Audio` at `src/lib.rs` line 129; `Sound` at line 132; `SoundId` at line 62; `Voice` at line 86 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 142 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`MusicError`](../reference.md#musicerror),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Text`](../reference.md#text), [`Voice`](../reference.md#voice). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/jukebox/assets/`, made by `make-music.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/jukebox/src/lib.rs`; `assets/` holds one tune, made by `make-music.py`.

## See also

- Guide: [Sound and music](../audio.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
