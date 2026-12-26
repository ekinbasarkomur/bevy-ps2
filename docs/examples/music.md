# `music`

Category: [Examples](README.md) › Sound

## What it shows

Music played from a file as it goes: a short tune loops and a sound effect plays over it.
The file is never loaded whole.

## Picture

![The example music on screen](../images/examples/music.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc music --run` |
| In a browser | `./x web music --run` |
| On a console | `./x ps2 music --release --run` |
| Its checks | `./x pc music --test`, `./x web music --test`, `./x ps2 music --release --test` |

## Controls

Cross: the sound effect.

## What it checks

6 checks (`./x pc music --test`); the program prints each with `ok` or `FAIL`:

- the music starts
- a missing file is reported
- a file in another format is refused
- the mix is not silent
- the music moves on and repeats
- a frame with music fits the frame

The program ends when they are done.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/stereo.wav` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 29 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 69 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 60; `GamepadButton` at line 63 |
| [Music from a file](../features/music.md) | `.play_music` at `src/lib.rs` line 39; `MusicError` at line 21 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 75 |
| [Sound effects](../features/sound-effects.md) | `Audio` at `src/lib.rs` line 37; `Sound` at line 43; `SoundId` at line 20 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 51 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`MusicError`](../reference.md#musicerror),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/music/assets/`, made by `make-tune.py` (run it again to
  change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/music/src/lib.rs`; `assets/` holds `tune.wav`, made by `make-tune.py`, and
`stereo.wav`.

## See also

- Guide: [Music from a file](../audio.md#music-from-a-file)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
