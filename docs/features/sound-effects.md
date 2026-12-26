# Sound effects

Category: [Features](README.md) › Sound

## What it is

Short sounds played through a software mixer with 8 voices. A sound is a recording in
memory, made in code as a tone or a burst of noise, or loaded from a WAV file. The
mixer and the samples are the same on the console, the PC and the web.

## Turn it on

Use the [`Audio`](../reference.md#audio) resource, which every game has: sound is part
of what the plugin always does. On a console the driver `audsrv.irx` must be next to
the program; `./x` puts it there.

## Smallest example

```rust
fn setup(mut commands: Commands, mut audio: ResMut<Audio>) {
    let ping = audio.add(Sound::tone(880, 120, 200));   // 880 Hz, 120 ms, volume 200 of 255
    let thud = audio.add(Sound::noise(180, 220));       // 180 ms of noise that dies away
    commands.insert_resource(Effects { ping, thud });
}

fn on_hit(mut audio: ResMut<Audio>, effects: Res<Effects>) {
    audio.play(effects.ping, 255);                       // once, at full volume
}
```

## Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `add(Sound)`, `load_wav(name)` | | Stores a sound made in code, or one of the game's `.wav` files |
| `play(sound, volume)` | | Plays it once; `volume` is 0 to 255. Gives a [`Voice`](../reference.md#voice) |
| `play_looped(sound, volume)` | | Plays it over and over until stopped |
| `set_volume(voice, volume)`, `stop(voice)` | | Change or stop one playback |
| `set_pitch(voice, per_mille)` | 1000 | 2000 is an octave higher, 500 one lower (50 to 8000) |
| `is_playing(voice)`, `playing()` | | Whether that sound still plays; how many voices are busy |
| `stop_all()` | | Stops every voice, not the music |
| `peak()` | | The loudest sample of the last frame's mix, 0 to 32767 |
| `available()` | | False if the console's sound driver could not be loaded |

## Blender properties

None: this is set in code.

## Example program

- [`beep`](../examples/beep.md): a test tone, then notes and noises on the controller.
- [`jukebox`](../examples/jukebox.md): tones, a looped voice with its pitch bent, a
  tune sequenced in code.
- [`assets`](../examples/assets.md): a sound loaded from a WAV file by name.
- [`bricks`](../examples/bricks.md): a bat-and-ball game with generated sounds.

## Used in

Every example in which `Audio`, `Sound`, `SoundId` or `Voice` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`assets`](../examples/assets.md) | `Audio` at `examples/assets/src/lib.rs` line 50 |  |
| [`beep`](../examples/beep.md) | `Audio` at `examples/beep/src/lib.rs` line 39; `Sound` at line 41; `SoundId` at line 22; `Voice` at line 24 |  |
| [`bricks`](../examples/bricks.md) | `Audio` at `examples/bricks/src/lib.rs` line 137; `Sound` at line 149; `SoundId` at line 119 |  |
| [`echoes`](../examples/echoes.md) | `Audio` at `examples/echoes/src/lib.rs` line 122; `Sound` at line 124; `SoundId` at line 58; `Voice` at line 70 |  |
| [`forage`](../examples/forage.md) | `Audio` at `examples/forage/src/lib.rs` line 227; `Sound` at line 271; `SoundId` at line 207 |  |
| [`gleamway`](../examples/gleamway.md) | `Audio` at `examples/gleamway/src/demo.rs` line 533; `Sound` at `examples/gleamway/src/lib.rs` line 406; `SoundId` at line 265; `Voice` at line 298 |  |
| [`hopper`](../examples/hopper.md) | `Audio` at `examples/hopper/src/lib.rs` line 142; `Sound` at line 196; `SoundId` at line 119 |  |
| [`jukebox`](../examples/jukebox.md) | `Audio` at `examples/jukebox/src/lib.rs` line 129; `Sound` at line 132; `SoundId` at line 62; `Voice` at line 86 |  |
| [`music`](../examples/music.md) | `Audio` at `examples/music/src/lib.rs` line 37; `Sound` at line 43; `SoundId` at line 20 |  |
| [`rally`](../examples/rally.md) | `Audio` at `examples/rally/src/lib.rs` line 251; `Sound` at line 253; `SoundId` at line 75; `Voice` at line 79 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2**. The output of `beep` was recorded
  from the audio jack: its 1000 Hz test tone came out at 999 Hz.
- Eight sounds at once. With all busy, the one that started earliest and is not looping
  gives way; if all eight loop, the new sound is not played and `play` returns `None`.
- A sound is 16-bit mono at 24,000 samples a second: 48 KB a second in memory.
- WAV files must be uncompressed: 8 or 16 bits, mono or stereo, any rate.
- Compressed sounds (the chip's ADPCM) are not built. Sounds are not unloaded.
- There is no message when a sound ends: ask `is_playing`.

## Guide and reference

- Guide: [Sound and music: Sounds made in code](../audio.md#sounds-made-in-code),
  [Sounds from files](../audio.md#sounds-from-files),
  [Voices](../audio.md#voices-changing-a-sound-while-it-plays)
- Reference: [`Audio`](../reference.md#audio), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Voice`](../reference.md#voice)
- Related features: [Music from a file](music.md),
  [Volume groups, fades and crossfades](volume-groups.md),
  [Sounds placed in the world](positional-sound.md), [Assets by name](assets.md)
