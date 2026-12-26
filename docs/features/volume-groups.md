# Volume groups, fades and crossfades

Category: [Features](README.md) › Sound

## What it is

Every sound belongs to a group (effects, music or voice), and each group has a volume
control, with a master over all of them: what an options menu shows. A sound can also
fade in and out instead of starting and stopping dead, and music can crossfade from
one file to the next.

## Turn it on

It is part of the [`Audio`](../reference.md#audio) resource. Do nothing, and every
sound is an effect and the music stream is in the music group. With all four controls
at full, which is how a game starts, every sample is exactly what it was without them.

## Smallest example

```rust
let mut volumes = audio.volumes();          // Volumes { master, music, effects, voice }
volumes.music = 128;                        // half
audio.set_volumes(volumes);                 // heard at once, by what is playing too

// A line of speech: the voice control applies to it.
audio.play_with(sounds.hello, Playback { group: Group::Voice, ..Default::default() });

audio.fade_out(engine, 300);                // silent after 300 ms, then its voice is free
audio.crossfade_music("battle.wav", true, 1500)?;    // over 1.5 seconds
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Volumes { master, music, effects, voice }` | 255 each (`Volumes::FULL`) | The controls, 0 (silent) to 255 (full) |
| `Playback::volume` | 255 | 0 to 255 |
| `Playback::looped` | `false` | Repeats until stopped |
| `Playback::group` | `Group::Effects` | The volume control it obeys |
| `Playback::pan` | 0 | −127 (left speaker only) to 127 (right only) |
| `Playback::priority` | 0 | With all voices busy, a new sound only replaces one whose priority is not higher |
| `Playback::fade_in` | 0 | Milliseconds to rise from silence |
| `fade_out(voice, millis)`, `fade_in(voice, millis)` | | Dies away and frees its voice; rises from silence |
| `crossfade_music(name, repeat, millis)`, `fade_out_music(millis)` | | The same for music; `music_fading()` is true meanwhile |

## Blender properties

None: this is set in code.

## Example program

- [`echoes`](../examples/echoes.md): volume controls set from a menu, a hum that fades
  in and out, a crossfade between two tunes.
- [`gleamway`](../examples/gleamway.md): sound groups set from an options menu and
  kept as settings, music that crossfades.

## Used in

Every example in which `Volumes`, `Group` or `Playback` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](../examples/echoes.md) | `Volumes` at `examples/echoes/src/lib.rs` line 377; `Group` at line 303; `Playback` at line 268 |  |
| [`gleamway`](../examples/gleamway.md) | `Volumes` at `examples/gleamway/src/lib.rs` line 154; `Group` at line 632; `Playback` at line 645 |  |
| [`slots`](../examples/slots.md) | `Volumes` at `examples/slots/src/lib.rs` line 101 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The controls cost nothing while a sound plays: they are folded into each voice's
  volume once per frame.
- A fade costs one more multiplication per sample, for the fading voice only.
- During a crossfade two files are read every frame instead of one. Expect about twice
  the reading; that has not been measured on a console.
- At most two pieces of music play: a crossfade started during another ends the one
  that was on its way out.
- The engine does not save the controls: write the four numbers into the game's save.

## Guide and reference

- Guide: [Sound and music: Volume controls](../audio.md#volume-controls-master-music-effects-voice),
  [Fading a sound in and out](../audio.md#fading-a-sound-in-and-out),
  [Crossfading music](../audio.md#crossfading-music)
- Reference: [`Volumes`](../reference.md#volumes), [`Group`](../reference.md#group),
  [`Playback`](../reference.md#playback), [`Audio`](../reference.md#audio)
- Related features: [Sound effects](sound-effects.md), [Music from a file](music.md),
  [Settings that are kept](saved-settings.md), [Menus](menus.md)
