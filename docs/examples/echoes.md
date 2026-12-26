# `echoes`

Category: [Examples](README.md) › Sound

## What it shows

Sound with controls: volume groups set from a menu, a sound and music that fade, a
crossfade between two tunes, and a sound that circles the listener.

## Picture

![The example echoes on screen](../images/examples/echoes.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc echoes --run` |
| In a browser | `./x web echoes --run` |
| On a console | `./x ps2 echoes --release --run` |
| Its checks | `./x pc echoes --test`, `./x web echoes --test`, `./x ps2 echoes --release --test` |

## Controls

D-pad up and down: pick a volume control. D-pad left and right: change it. Cross: the
other tune. Square: the hum on and off. In a test and on a console a script plays the
first seconds.

## What it checks

18 checks (`./x pc echoes --test`); the program prints each with `ok` or `FAIL`:

- the sound output opened
- both tunes start
- music fades in
- the music control at half halves the music
- a crossfade plays both tunes and is never silent
- after the crossfade only the new tune plays
- music fades out to silence and is gone
- a sound fades in
- the effects control at zero silences it while it plays on
- the controls are back at full
- a looped sound fades out and frees its voice
- a sound to the right is in the right speaker only
- a sound to the left is in the left speaker only
- a sound straight ahead is in both alike
- in between, the far speaker is quieter
- out of range a looped emitter gives its voice back, and takes one again
- despawning the entity stops its sound
- an emitter that is not looped plays once

## Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/day.wav` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 178 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 178; `GamepadButton` at line 220 |
| [Music from a file](../features/music.md) | `.crossfade_music` at `src/lib.rs` line 253; `MusicError` at line 75 |
| [Sounds placed in the world](../features/positional-sound.md) | `SoundEmitter` at `src/lib.rs` line 282; `SoundListener` at line 142 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 143 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 181 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 483 |
| [Sound effects](../features/sound-effects.md) | `Audio` at `src/lib.rs` line 122; `Sound` at line 124; `SoundId` at line 58; `Voice` at line 70 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 129 |
| [Volume groups, fades and crossfades](../features/volume-groups.md) | `Volumes` at `src/lib.rs` line 377; `Group` at line 303; `Playback` at line 268 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`Group`](../reference.md#group),
  [`MusicError`](../reference.md#musicerror), [`Playback`](../reference.md#playback),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sound`](../reference.md#sound), [`SoundEmitter`](../reference.md#soundemitter),
  [`SoundId`](../reference.md#soundid), [`SoundListener`](../reference.md#soundlistener),
  [`Text`](../reference.md#text), [`Voice`](../reference.md#voice),
  [`Volumes`](../reference.md#volumes). Crates under them: `ps2-rt`.
- **Assets:** 2 files in `examples/echoes/assets/`, made by `make-tunes.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/echoes/src/lib.rs`; `assets/` holds two tunes, made by `make-tunes.py`.

## See also

- Guide: [Volume controls](../audio.md#volume-controls-master-music-effects-voice)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
