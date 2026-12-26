# Music from a file

Category: [Features](README.md) › Sound

## What it is

Music is not loaded: each frame the next frame's worth of samples is read from the
file and added to the mix, so its length costs no memory. Three minutes of music would
otherwise take 8 MB of the console's 32.

## Turn it on

Call `play_music` on the [`Audio`](../reference.md#audio) resource with the name of a
file in the game's `assets/`. Put an `.mp3`, `.ogg`, `.flac` or `.m4a` there and the
build converts it with `ffmpeg` to a `.wav` of the same name, which is what the game
asks for.

## Smallest example

```rust
audio.play_music("theme.wav", true)?;       // true: start over at the end
audio.set_music_volume(180);
// audio.music_seconds() -> Some(12.4): how far it has played
// audio.stop_music();
```

## Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `play_music(name, repeat)` | | Starts music from a file, replacing any already playing |
| `set_music_volume(volume)` | | 0 to 255 |
| `music_seconds()` | `None` | How far it has played |
| `stop_music()` | | Stops it at once |
| `crossfade_music(name, repeat, millis)` | | Starts music fading in while the old fades out: see [volume groups](volume-groups.md) |
| `fade_out_music(millis)` | | Lets the music die away |

## Blender properties

None: this is set in code.

## Example program

- [`music`](../examples/music.md): music played from a file as it goes, with a sound
  effect over it.
- [`jukebox`](../examples/jukebox.md): music from a file beside a tune sequenced in
  code.
- [`echoes`](../examples/echoes.md): two tunes that change places with a crossfade.

## Used in

Every example in which `.play_music`, `.crossfade_music`, `.stop_music` or `MusicError` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](../examples/echoes.md) | `.crossfade_music` at `examples/echoes/src/lib.rs` line 253; `MusicError` at line 75 |  |
| [`gleamway`](../examples/gleamway.md) | `.crossfade_music` at `examples/gleamway/src/lib.rs` line 444 |  |
| [`jukebox`](../examples/jukebox.md) | `.play_music` at `examples/jukebox/src/lib.rs` line 262; `.stop_music` at line 266; `MusicError` at line 90 |  |
| [`music`](../examples/music.md) | `.play_music` at `examples/music/src/lib.rs` line 39; `MusicError` at line 21 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2**. `music`, with its file read over
  the network link, takes 3.9 ms of work a frame there. Crossfades and fading the music
  out are not run on a console yet.
- The file must be a WAV with 16-bit mono samples at 24,000 a second (48 KB per second
  of music); anything else is refused with `MusicError::Format`.
- One piece of music plays at a time. A file that cannot be opened is
  `MusicError::File`, and the music already playing carries on.
- The file is read on the game's own thread, so a slow disc costs frame time. A reader
  thread is on the roadmap.
- Music does not have to be a file: a tune can be sequenced in code from short sounds.

## Guide and reference

- Guide: [Sound and music: Music from a file](../audio.md#music-from-a-file),
  [A tune sequenced in code](../audio.md#a-tune-sequenced-in-code)
- Reference: [`Audio`](../reference.md#audio), [`MusicError`](../reference.md#musicerror)
- Related features: [Sound effects](sound-effects.md),
  [Volume groups, fades and crossfades](volume-groups.md), [Assets by name](assets.md)
