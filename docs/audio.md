# Sound and music

A game's sound is mixed in software, one TV frame's worth per frame, and handed to
whatever plays it: the console's sound chip (through PS2SDK's `audsrv` driver), the
browser (Web Audio), or a PC's sound device or a WAV file. The mixer and the samples are the same on
all three. Everything goes through the [`Audio`](reference.md#audio) resource.

`examples/jukebox` plays with the basics; `examples/beep` and `examples/music` are the
tests that were recorded from a console's audio output. `examples/echoes` has the
volume controls, the fades, the crossfade and a sound placed in the world.

> Volume groups, fades, crossfades, panning and sounds in the world (everything from
> [Volume controls](#volume-controls-master-music-effects-voice) to
> [One speaker or two](#one-speaker-or-two)) pass their checks on a PC and in a browser.
> **They have not been run on a console yet.**

## Sounds made in code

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

Make sounds once, at start-up, and keep their `SoundId`s in a resource. A sound is a
recording in memory: 16-bit mono at 24,000 samples a second, so a second of sound is
48 KB.

## Sounds from files

Put a `.wav` in the game's `assets/` (uncompressed, 8 or 16 bits, mono or stereo, any
sample rate: it is converted when loaded) and:

```rust
let chime = audio.load_wav("chime.wav");     // Option<SoundId>: None if missing or unreadable
```

or build it into the program:

```rust
let hit = audio.add(Sound::from_wav(include_bytes!("../assets/hit.wav")).unwrap());
```

## Voices: changing a sound while it plays

Up to **8 sounds** play at once. `play` and `play_looped` return a `Voice`, which names
that one playback:

```rust
let engine = audio.play_looped(sounds.engine, 120);      // Option<Voice>
if let Some(engine) = engine {
    audio.set_pitch(engine, 1500);     // 1000 is as recorded, 2000 an octave up, 500 one down
    audio.set_volume(engine, 200);
    // later
    audio.stop(engine);
}
```

If all eight voices are busy, the one that started earliest and is not looping gives
way; if all eight are looping, the new sound is not played and `play` returns `None`.
Sounds that are too loud together are limited rather than wrapped around, but they do
distort: keep an eye on [`Audio::peak`](reference.md#audio), which reaches 32767 when
the mix is at its ceiling.

## Volume controls: master, music, effects, voice

Every sound belongs to a group, and each group has a volume control, as in any options
menu. There are three groups (`Group::Effects`, `Group::Music`, `Group::Voice`) and a
master over all of them. Each control is a number from 0 (silent) to 255 (full), the
same units as a sound's own volume.

1. Do nothing, and every sound is an effect; the music stream is in the music group.
2. Say so where a sound belongs elsewhere:

   ```rust
   // A line of speech: the voice control applies to it.
   audio.play_with(sounds.hello, Playback { group: Group::Voice, ..Default::default() });
   // A tune sequenced in code is music too.
   audio.play_with(sounds.note, Playback { volume: 200, group: Group::Music, ..Default::default() });
   ```

3. Set the controls from the options menu. `Volumes` is four plain numbers:

   ```rust
   let mut volumes = audio.volumes();          // Volumes { master, music, effects, voice }
   volumes.music = 128;                        // half
   audio.set_volumes(volumes);                 // heard at once, by what is playing too
   ```

4. Keep them: write the four bytes into the game's save
   (`[volumes.master, volumes.music, volumes.effects, volumes.voice]`, see
   [Saves](saves.md)) and call `set_volumes` with them at start-up.

A sound comes out at its own volume × its group's control × the master. The controls
cost nothing while a sound plays: they are folded into each voice's volume once per
frame. With all four at full (how a game starts) every sample is exactly what it was
before the controls existed.

## Fading a sound in and out

A looped sound that is stopped dead clicks. Let it die away instead:

```rust
audio.fade_out(engine, 300);            // silent after 300 ms, then its voice is free
```

`is_playing(engine)` is true until the fade has ended. To bring a sound in gently,
start it with a fade (or call `fade_in(voice, millis)` on one that is playing):

```rust
let wind = audio.play_with(sounds.wind, Playback {
    volume: 160,
    looped: true,
    fade_in: 500,                        // milliseconds
    ..Default::default()
});
```

A fade moves the level a little with every sample, so it is smooth however long a frame
takes. It costs one more multiplication per sample, for the fading voice only and only
while it fades.

### Everything `Playback` says

| Field | | Default |
|---|---|---|
| `volume` | 0 to 255 | 255 |
| `looped` | Repeats until stopped | `false` |
| `group` | The volume control it obeys | `Group::Effects` |
| `pan` | −127 (left speaker only) to 127 (right only); see [One speaker or two](#one-speaker-or-two) | 0 |
| `priority` | When all eight voices are busy, a new sound may only take the place of a sound whose priority is not higher than its own (the lowest first, the oldest among equals). Give speech a 1 and effects cannot cut it off | 0 |
| `fade_in` | Milliseconds to rise from silence | 0 |

### Stopping everything, and knowing when a sound is over

```rust
audio.stop_all();                        // every voice, at once: the level ended
if !audio.is_playing(voice) { /* that sound has finished, or was stopped */ }
audio.playing()                          // how many of the eight voices are busy
```

`stop_all` leaves the music playing (`stop_music`, `fade_out_music`). There is no
message when a sound ends: ask `is_playing` in the system that cares.

## A tune sequenced in code

Music does not have to be a file. A pattern of notes and a clock make a tune that costs
a few bytes; `examples/jukebox` does it in thirty lines:

```rust
const MELODY: &[u8; 16] = b"4-67-6-4-2-46-7-";     // notes of a scale, `-` is a rest

fn sequence(time: Res<Time>, sounds: Res<Sounds>, mut audio: ResMut<Audio>,
            mut sequencer: ResMut<Sequencer>) {
    sequencer.wait -= time.delta_secs();
    if sequencer.wait > 0.0 {
        return;
    }
    sequencer.wait += 0.125;                         // eight steps a second, on PAL and NTSC
    if let Some(note) = MELODY[sequencer.step].checked_sub(b'0').filter(|n| *n < 8) {
        audio.play(sounds.melody[note as usize], 200);
    }
    sequencer.step = (sequencer.step + 1) % 16;
}
```

Count time with `Time`, not frames: a PAL console runs 50 frames a second and an NTSC
one 60.

## Music from a file

```rust
audio.play_music("theme.wav", true)?;       // true: start over at the end
audio.set_music_volume(180);
// audio.music_seconds() -> Some(12.4): how far it has played
// audio.stop_music();
```

Music is not loaded: each frame the next frame's worth of samples is read from the file
and added to the mix, so its length costs no memory. Three minutes of music would
otherwise take 8 MB of the console's 32.

The file must be a WAV with **16-bit mono samples at 24,000 a second** (48 KB per second
of music); anything else is refused with `MusicError::Format`. You do not have to make
that yourself: put an `.mp3`, `.ogg`, `.flac` or `.m4a` in `assets/` and the build
converts it with `ffmpeg` to a `.wav` of the same name, which is what the game asks for.

One piece of music plays at a time; starting another with `play_music` replaces it at
once. A file that cannot be opened is `MusicError::File`, and the music already playing
carries on.

### Crossfading music

To change the music without a cut, let the old fade out while the new fades in:

```rust
audio.crossfade_music("battle.wav", true, 1500)?;    // over 1.5 seconds
// audio.music_fading() is true until the old music is gone
audio.fade_out_music(800);                           // or: just let the music die away
```

With no music playing, `crossfade_music` is a fade in. `music_seconds` and
`set_music_volume` speak of the new music from the moment it starts.

What it costs: for the length of the fade **two files are read every frame instead of
one** (960 bytes each on a PAL console), and the reading is what music costs: on a
console `examples/music` takes 3.9 ms of work a frame with one file read over the
network link. Expect about twice the reading for the fade's duration; that figure has
not been measured on a console yet. Keep crossfades short on a slow medium, and do not
start one in a frame that is already full. At most two pieces play: a crossfade started
during another ends the one that was on its way out.

Today the file is read on the game's own thread, a frame's worth per frame
(`examples/music`, read over the network link, takes 3.9 ms of work a frame on a
console). A reader thread, so that a slow disc cannot cost frame time, is on the
[roadmap](ROADMAP.md).

## Sounds in the world

A sound can belong to a place. Put a `SoundEmitter` on an entity that has a
`Transform`, and it is heard louder the nearer it is to the listener, and from the side
it is on.

1. Add the emitter to the thing that makes the noise:

   ```rust
   // A waterfall: heard within 30 units of it, loudest right at it.
   commands.spawn((
       SoundEmitter::looped(sounds.waterfall, 30.0),
       Transform::from_xyz(4.0, 0.0, -12.0),
   ));
   // Something that happens once at a place: an explosion.
   commands.spawn((SoundEmitter::new(sounds.bang, 60.0).with_volume(220), Transform::from_translation(at)));
   ```

2. Decide who listens. In a 3D game nothing is needed: the first `Camera3d` listens.
   To listen from somewhere else (the player's character in a game with a camera high
   above), mark that entity:

   ```rust
   commands.spawn((Player, SoundListener, Transform::default()));
   ```

   In a 2D game without a listener, the middle of the screen listens.

3. That is all. Move the entities as you like; each frame the engine sets every
   emitter's volume and side from where it is relative to the listener.

How it is heard:

- **Loudness** falls in a straight line from `volume` right at the listener to nothing
  at `range`.
- **Side**: a sound to the listener's right (the +x of its `Transform`, so the right of
  the screen for a camera) comes from the right speaker. Straight ahead, behind, above
  and below sound alike: in the middle. Within a tenth of the range the side eases to
  the middle, so a sound passing through the listener does not jump from ear to ear.
- A **looped** emitter holds one of the eight voices while it is in range and gives it
  back beyond; it starts over when the listener comes back. Twenty torches in a level
  take voices only for the ones in earshot (but more than eight in earshot at once will
  not all play).
- One that is **not looped** plays once from when it is added; `emitter.finished()`
  says when it is over. The entity is not despawned for you.
- Removing the component or despawning the entity stops the sound.
- `emitter.voice()` is the voice it plays on, for `set_pitch`. Volume and side are the
  engine's: set `emitter.volume` and move the entity instead.

A game with no emitters pays for none of this: the system returns at its first line.

## One speaker or two

The mixer made one stream for one speaker, and still does for as long as nothing asks
for more. A sound is off the middle when it is started with a `pan`, moved with
`set_pan(voice, pan)`, or belongs to an emitter that is to one side:

```rust
audio.set_pan(voice, -127);      // −127 left speaker only, 0 the middle, 127 right only
```

In the middle a sound has its volume in both speakers; towards one side the far
speaker falls away in a straight line and the near one stays as it is. So a sound in
the middle is exactly as loud as it always was, and a sound hard to one side is a
little quieter in total than one in the middle.

Each frame the engine looks at the playing voices. **If none is off the middle, the
frame is mixed for one speaker, with the same code and the same samples as before
panning existed** (a test holds the mixer to that, sample for sample). Otherwise the
frame is mixed for two. `Audio::levels()` gives the loudest sample of each side.

What it costs, per voice and per sample, on the console's 300 MHz CPU:

| | Work per sample |
|---|---|
| One speaker (a game that pans nothing): unchanged | 1 sample read, 1 multiply and 1 divide by a constant for the volume, 1 add with limiting into the mix |
| Two speakers, a sound in the middle | the same, and a second add with limiting |
| Two speakers, a sound to one side | 2 multiplies, 2 divides, 2 adds with limiting |
| A sound that is fading, either way | 1 more multiply and shift per speaker, and the fade's own step |

So a stereo frame costs between a third more and twice the mixing of a mono one, only
in frames with a panned sound; the music is read once either way. On top of that the
console's driver is sent twice the bytes for such a frame. None of this has been timed
on a console yet.

## What sounds weigh, and compressed sounds

A sound in memory is 16 bits a sample at 24,000 samples a second: **48,000 bytes a
second**. What the examples keep in memory:

| Example | Sounds | Length | In memory |
|---|---|---|---|
| `jukebox` | 16 notes, a tick, a thud, a chirp, a siren | 5.4 s | 260 KB |
| `beep` | 4 notes, a thud, a hum, the 3-second test tone | 5.2 s | 249 KB |
| `echoes` | a hum, a buzz, a ping | 2.1 s | 101 KB |
| `rally` | 3 tones, a bump, the engine | 1.4 s | 66 KB |
| `music` | a ping (the music itself stays in its file) | 0.09 s | 4 KB |

The console's sound chip plays a compressed format itself (ADPCM, 4 bits a sample in
blocks of 16 bytes for 28 samples: about 3.5 to 1). In that format the table's 260 KB
would be 74 KB, and a minute of recorded speech 0.8 MB instead of 2.9 MB. It is **not
built**. The examples' sounds are too small for it to matter; a game with minutes of
recorded effects or speech in memory is where it would. It could be done two ways:

- **The chip's own voices** play the compressed sound: no mixing work on the CPU for
  them, 48 voices, the chip's pitch and volume. But they are a second path beside the
  software mixer (through another driver call per sound started), exist on the console
  only, so the PC and the web would need a decoder anyway, and `peak`, fades and
  groups would have to be done again for them.
- **Decoding in software** into the mixer: the same on all three platforms, but it adds
  a decoding step per sample per voice on the CPU that the mixer runs on.

Which one, if either, is left until the mixer's cost has been measured on a console
with a real game's sounds (see the [roadmap](ROADMAP.md)).

## On each platform

| | |
|---|---|
| PS2 | The driver `audsrv.irx` is loaded at start-up from next to the program: `host:` under ps2link, the disc, or the USB stick. `./x` puts it in `target/ps2/<profile>/` and on disc images. If it is missing the game runs silent, `Audio::available()` is false, and the reason is printed |
| PS2, two speakers | The driver is opened with one channel. At the first frame mixed for two speakers it is asked for two, and keeps them. Not run on a console yet: whether that change is heard (a blip is expected, once) is on the list for the next console run |
| Web | Browsers only allow sound after a key press or a click, so nothing is heard until then. A frame for two speakers is played on two channels. (The page still gets every frame through the `ps2_audio` import as one sample per moment, and asks the game's export `ps2_audio_pairs` whether there is a left and a right: a page from before that plays such frames on one channel and everything else as it did) |
| PC, in a window (`./x pc <game> --run`) | Played by the default sound device. The mixer's 24,000 samples a second are stretched to the device's own rate; a frame for one speaker goes to each of the device's channels alike, a frame for two to its left and right. Between the game and the device is a buffer kept about three frames full, as on the console, so a late frame is not heard. If there is no device, or it cannot be opened, one line says so and the game runs silent |
| PC, in a test or a plain build | Silent: no sound device is touched |
| PC, either way | With `PS2_AUDIO_DUMP=out.wav` the whole mix is also written to that file. The file has one channel, as it always had, until the first frame mixed for two speakers; from then on it has two (what was written before is kept, the same in both) |

`audsrv` and its client library are LGPL; what that means for a game you hand out is in
[THIRD_PARTY.md](../THIRD_PARTY.md).

## Checking sound in a test

A test cannot listen, but it can look at the mix:

```rust
fn checks(stats: Res<FrameStats>, audio: Res<Audio>, mut loudest: Local<i16>) {
    *loudest = (*loudest).max(audio.peak());
    if stats.frame == 100 {
        let mut t = Checks::new();
        t.check("the sound output opened", audio.available());
        t.check("the mix is not silent", *loudest > 2000);
        t.report();
    }
}
```

`audio.levels()` gives the left and the right speaker's loudest sample, for checks on
panning (`examples/echoes`).

On a console the examples' output was also recorded from the audio jack and measured
(the 1000 Hz test tone of `examples/beep` came out at 999 Hz).

## The features of this chapter, one by one

### Sound effects

#### What it is

Short sounds played through a software mixer with 8 voices. A sound is a recording in
memory, made in code as a tone or a burst of noise, or loaded from a WAV file. The
mixer and the samples are the same on the console, the PC and the web.

#### Turn it on

Use the [`Audio`](reference.md#audio) resource, which every game has: sound is part
of what the plugin always does. On a console the driver `audsrv.irx` must be next to
the program; `./x` puts it there.

#### Smallest example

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

#### Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `add(Sound)`, `load_wav(name)` | | Stores a sound made in code, or one of the game's `.wav` files |
| `play(sound, volume)` | | Plays it once; `volume` is 0 to 255. Gives a [`Voice`](reference.md#voice) |
| `play_looped(sound, volume)` | | Plays it over and over until stopped |
| `set_volume(voice, volume)`, `stop(voice)` | | Change or stop one playback |
| `set_pitch(voice, per_mille)` | 1000 | 2000 is an octave higher, 500 one lower (50 to 8000) |
| `is_playing(voice)`, `playing()` | | Whether that sound still plays; how many voices are busy |
| `stop_all()` | | Stops every voice, not the music |
| `peak()` | | The loudest sample of the last frame's mix, 0 to 32767 |
| `available()` | | False if the console's sound driver could not be loaded |

#### Blender properties

None: this is set in code.

#### Example program

- [`beep`](#the-beep-example): a test tone, then notes and noises on the controller.
- [`jukebox`](#the-jukebox-example): tones, a looped voice with its pitch bent, a
  tune sequenced in code.
- [`assets`](assets.md#the-assets-example): a sound loaded from a WAV file by name.
- [`bricks`](examples/bricks.md): a bat-and-ball game with generated sounds.

#### Used in

Every example in which `Audio`, `Sound`, `SoundId` or `Voice` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`assets`](assets.md#the-assets-example) | `Audio` at `examples/assets/src/lib.rs` line 50 |  |
| [`beep`](#the-beep-example) | `Audio` at `examples/beep/src/lib.rs` line 39; `Sound` at line 41; `SoundId` at line 22; `Voice` at line 24 |  |
| [`bricks`](examples/bricks.md) | `Audio` at `examples/bricks/src/lib.rs` line 137; `Sound` at line 149; `SoundId` at line 119 |  |
| [`echoes`](#the-echoes-example) | `Audio` at `examples/echoes/src/lib.rs` line 122; `Sound` at line 124; `SoundId` at line 58; `Voice` at line 70 |  |
| [`forage`](examples/forage.md) | `Audio` at `examples/forage/src/lib.rs` line 227; `Sound` at line 271; `SoundId` at line 207 |  |
| [`gleamway`](examples/gleamway.md) | `Audio` at `examples/gleamway/src/demo.rs` line 533; `Sound` at `examples/gleamway/src/lib.rs` line 406; `SoundId` at line 265; `Voice` at line 298 |  |
| [`hopper`](examples/hopper.md) | `Audio` at `examples/hopper/src/lib.rs` line 142; `Sound` at line 196; `SoundId` at line 119 |  |
| [`jukebox`](#the-jukebox-example) | `Audio` at `examples/jukebox/src/lib.rs` line 129; `Sound` at line 132; `SoundId` at line 62; `Voice` at line 86 |  |
| [`music`](#the-music-example) | `Audio` at `examples/music/src/lib.rs` line 37; `Sound` at line 43; `SoundId` at line 20 |  |
| [`rally`](examples/rally.md) | `Audio` at `examples/rally/src/lib.rs` line 251; `Sound` at line 253; `SoundId` at line 75; `Voice` at line 79 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**. The output of `beep` was recorded
  from the audio jack: its 1000 Hz test tone came out at 999 Hz.
- Eight sounds at once. With all busy, the one that started earliest and is not looping
  gives way; if all eight loop, the new sound is not played and `play` returns `None`.
- A sound is 16-bit mono at 24,000 samples a second: 48 KB a second in memory.
- WAV files must be uncompressed: 8 or 16 bits, mono or stereo, any rate.
- Compressed sounds (the chip's ADPCM) are not built. Sounds are not unloaded.
- There is no message when a sound ends: ask `is_playing`.

#### Guide and reference

- Guide: [Sound and music: Sounds made in code](#sounds-made-in-code),
  [Sounds from files](#sounds-from-files),
  [Voices](#voices-changing-a-sound-while-it-plays)
- Reference: [`Audio`](reference.md#audio), [`Sound`](reference.md#sound),
  [`SoundId`](reference.md#soundid), [`Voice`](reference.md#voice)
- Related features: [Music from a file](#music-from-a-file-1),
  [Volume groups, fades and crossfades](#volume-groups-fades-and-crossfades),
  [Sounds placed in the world](#sounds-placed-in-the-world), [Assets by name](assets.md#assets-by-name)

### Music from a file

#### What it is

Music is not loaded: each frame the next frame's worth of samples is read from the
file and added to the mix, so its length costs no memory. Three minutes of music would
otherwise take 8 MB of the console's 32.

#### Turn it on

Call `play_music` on the [`Audio`](reference.md#audio) resource with the name of a
file in the game's `assets/`. Put an `.mp3`, `.ogg`, `.flac` or `.m4a` there and the
build converts it with `ffmpeg` to a `.wav` of the same name, which is what the game
asks for.

#### Smallest example

```rust
audio.play_music("theme.wav", true)?;       // true: start over at the end
audio.set_music_volume(180);
// audio.music_seconds() -> Some(12.4): how far it has played
// audio.stop_music();
```

#### Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `play_music(name, repeat)` | | Starts music from a file, replacing any already playing |
| `set_music_volume(volume)` | | 0 to 255 |
| `music_seconds()` | `None` | How far it has played |
| `stop_music()` | | Stops it at once |
| `crossfade_music(name, repeat, millis)` | | Starts music fading in while the old fades out: see [volume groups](#volume-groups-fades-and-crossfades) |
| `fade_out_music(millis)` | | Lets the music die away |

#### Blender properties

None: this is set in code.

#### Example program

- [`music`](#the-music-example): music played from a file as it goes, with a sound
  effect over it.
- [`jukebox`](#the-jukebox-example): music from a file beside a tune sequenced in
  code.
- [`echoes`](#the-echoes-example): two tunes that change places with a crossfade.

#### Used in

Every example in which `.play_music`, `.crossfade_music`, `.stop_music` or `MusicError` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](#the-echoes-example) | `.crossfade_music` at `examples/echoes/src/lib.rs` line 253; `MusicError` at line 75 |  |
| [`gleamway`](examples/gleamway.md) | `.crossfade_music` at `examples/gleamway/src/lib.rs` line 444 |  |
| [`jukebox`](#the-jukebox-example) | `.play_music` at `examples/jukebox/src/lib.rs` line 262; `.stop_music` at line 266; `MusicError` at line 90 |  |
| [`music`](#the-music-example) | `.play_music` at `examples/music/src/lib.rs` line 39; `MusicError` at line 21 |  |

#### Cost and limits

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

#### Guide and reference

- Guide: [Sound and music: Music from a file](#music-from-a-file),
  [A tune sequenced in code](#a-tune-sequenced-in-code)
- Reference: [`Audio`](reference.md#audio), [`MusicError`](reference.md#musicerror)
- Related features: [Sound effects](#sound-effects),
  [Volume groups, fades and crossfades](#volume-groups-fades-and-crossfades), [Assets by name](assets.md#assets-by-name)

### Volume groups, fades and crossfades

#### What it is

Every sound belongs to a group (effects, music or voice), and each group has a volume
control, with a master over all of them: what an options menu shows. A sound can also
fade in and out instead of starting and stopping dead, and music can crossfade from
one file to the next.

#### Turn it on

It is part of the [`Audio`](reference.md#audio) resource. Do nothing, and every
sound is an effect and the music stream is in the music group. With all four controls
at full, which is how a game starts, every sample is exactly what it was without them.

#### Smallest example

```rust
let mut volumes = audio.volumes();          // Volumes { master, music, effects, voice }
volumes.music = 128;                        // half
audio.set_volumes(volumes);                 // heard at once, by what is playing too

// A line of speech: the voice control applies to it.
audio.play_with(sounds.hello, Playback { group: Group::Voice, ..Default::default() });

audio.fade_out(engine, 300);                // silent after 300 ms, then its voice is free
audio.crossfade_music("battle.wav", true, 1500)?;    // over 1.5 seconds
```

#### Settings and defaults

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

#### Blender properties

None: this is set in code.

#### Example program

- [`echoes`](#the-echoes-example): volume controls set from a menu, a hum that fades
  in and out, a crossfade between two tunes.
- [`gleamway`](examples/gleamway.md): sound groups set from an options menu and
  kept as settings, music that crossfades.

#### Used in

Every example in which `Volumes`, `Group` or `Playback` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](#the-echoes-example) | `Volumes` at `examples/echoes/src/lib.rs` line 377; `Group` at line 303; `Playback` at line 268 |  |
| [`gleamway`](examples/gleamway.md) | `Volumes` at `examples/gleamway/src/lib.rs` line 154; `Group` at line 632; `Playback` at line 645 |  |
| [`slots`](saves.md#the-slots-example) | `Volumes` at `examples/slots/src/lib.rs` line 101 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The controls cost nothing while a sound plays: they are folded into each voice's
  volume once per frame.
- A fade costs one more multiplication per sample, for the fading voice only.
- During a crossfade two files are read every frame instead of one. Expect about twice
  the reading; that has not been measured on a console.
- At most two pieces of music play: a crossfade started during another ends the one
  that was on its way out.
- The engine does not save the controls: write the four numbers into the game's save.

#### Guide and reference

- Guide: [Sound and music: Volume controls](#volume-controls-master-music-effects-voice),
  [Fading a sound in and out](#fading-a-sound-in-and-out),
  [Crossfading music](#crossfading-music)
- Reference: [`Volumes`](reference.md#volumes), [`Group`](reference.md#group),
  [`Playback`](reference.md#playback), [`Audio`](reference.md#audio)
- Related features: [Sound effects](#sound-effects), [Music from a file](#music-from-a-file-1),
  [Settings that are kept](saves.md#settings-that-are-kept), [Menus](ui.md#menus)

### Sounds placed in the world

#### What it is

A sound can belong to a place. Put a `SoundEmitter` on an entity that has a
`Transform`, and it is heard louder the nearer it is to the listener, and from the
speaker on the side it is on.

#### Turn it on

Add the [`SoundEmitter`](reference.md#soundemitter) component. Its work is a job
enlisted when the first emitter appears: it costs nothing unless used. A game that
pans nothing is still mixed for one speaker, as before.

#### Smallest example

```rust
// A waterfall: heard within 30 units of it, loudest right at it.
commands.spawn((
    SoundEmitter::looped(sounds.waterfall, 30.0),
    Transform::from_xyz(4.0, 0.0, -12.0),
));

// To listen from somewhere other than the camera:
commands.spawn((Player, SoundListener, Transform::default()));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SoundEmitter::new(sound, range)` | | Plays once from when it is added |
| `SoundEmitter::looped(sound, range)` | | Repeats while the entity has it and is in range |
| `range` | | The distance at which it is no longer heard; loudness falls in a straight line to there |
| `.with_volume(v)` | 255 | How loud right at the listener, 0 to 255 |
| `.with_group(g)` | `Group::Effects` | Its [`Group`](reference.md#group) |
| `voice()`, `finished()` | | The voice it plays on now; whether a sound that is not looped has played |
| [`SoundListener`](reference.md#soundlistener) | the first `Camera3d` | Who hears; in a game with neither, the middle of the screen |
| `Audio::set_pan(voice, pan)` | 0 | By hand: −127 left speaker only, 127 right only |

#### Blender properties

None: this is set in code.

#### Example program

- [`echoes`](#the-echoes-example): a sound that circles the listener, with the left
  and the right speaker's levels as two bars.
- [`gleamway`](examples/gleamway.md): a humming thing in the world.

#### Used in

Every example in which `SoundEmitter` or `SoundListener` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](#the-echoes-example) | `SoundEmitter` at `examples/echoes/src/lib.rs` line 282; `SoundListener` at line 142 |  |
| [`gleamway`](examples/gleamway.md) | `SoundEmitter` at `examples/gleamway/src/world.rs` line 442; `SoundListener` at line 323 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. There the driver is
  asked for two channels at the first frame mixed for two speakers; whether that is
  heard as a blip is not known.
- A looped emitter holds one of the eight voices while in range: more than eight in
  earshot at once will not all play.
- Only left and right: ahead, behind, above and below sound alike, in the middle.
- A frame with a panned sound costs between a third more and twice the mixing of a
  frame for one speaker. Not timed on a console.
- The entity of a sound that has played once is not despawned for you.

#### Guide and reference

- Guide: [Sound and music: Sounds in the world](#sounds-in-the-world),
  [One speaker or two](#one-speaker-or-two)
- Reference: [`SoundEmitter`](reference.md#soundemitter),
  [`SoundListener`](reference.md#soundlistener), [`Audio`](reference.md#audio)
- Related features: [Sound effects](#sound-effects),
  [Volume groups, fades and crossfades](#volume-groups-fades-and-crossfades)

## The examples of this chapter

### The `beep` example

#### What it shows

Sound: three seconds of a 1000 Hz test tone, then notes and noises on the controller's
buttons.

#### Picture

![The example beep on screen](images/examples/beep.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc beep --run` |
| In a browser | `./x web beep --run` |
| On a console | `./x ps2 beep --release --run` |
| Its checks | `./x pc beep --test`, `./x web beep --test`, `./x ps2 beep --release --test` |

#### Controls

Cross, Circle, Square, Triangle: four notes. D-pad: a thud. Left stick up and down: the
pitch of a quiet hum.

#### What it checks

2 checks (`./x pc beep --test`); the program prints each with `ok` or `FAIL`:

- the sound output opened
- the test tone is playing

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 54 |
| [Sound effects](#sound-effects) | `Audio` at `src/lib.rs` line 39; `Sound` at line 41; `SoundId` at line 22; `Voice` at line 24 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 32 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 72 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 87; `GamepadButton` at line 101 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 76 |
- **Engine types:** [`Audio`](reference.md#audio),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`FrameStats`](reference.md#framestats), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Sound`](reference.md#sound), [`SoundId`](reference.md#soundid),
  [`Text`](reference.md#text), [`Voice`](reference.md#voice). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/beep/src/lib.rs`.

#### See also

- Guide: [Sounds made in code](#sounds-made-in-code)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `music` example

#### What it shows

Music played from a file as it goes: a short tune loops and a sound effect plays over it.
The file is never loaded whole.

#### Picture

![The example music on screen](images/examples/music.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc music --run` |
| In a browser | `./x web music --run` |
| On a console | `./x ps2 music --release --run` |
| Its checks | `./x pc music --test`, `./x web music --test`, `./x ps2 music --release --test` |

#### Controls

Cross: the sound effect.

#### What it checks

6 checks (`./x pc music --test`); the program prints each with `ok` or `FAIL`:

- the music starts
- a missing file is reported
- a file in another format is refused
- the mix is not silent
- the music moves on and repeats
- a frame with music fits the frame

The program ends when they are done.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 51 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/stereo.wav` |
| [Sound effects](#sound-effects) | `Audio` at `src/lib.rs` line 37; `Sound` at line 43; `SoundId` at line 20 |
| [Music from a file](#music-from-a-file-1) | `.play_music` at `src/lib.rs` line 39; `MusicError` at line 21 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 29 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 69 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 60; `GamepadButton` at line 63 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 75 |
- **Engine types:** [`Audio`](reference.md#audio),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`FrameStats`](reference.md#framestats), [`MusicError`](reference.md#musicerror),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Sound`](reference.md#sound),
  [`SoundId`](reference.md#soundid), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/music/assets/`, made by `make-tune.py` (run it again to
  change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/music/src/lib.rs`; `assets/` holds `tune.wav`, made by `make-tune.py`, and
`stereo.wav`.

#### See also

- Guide: [Music from a file](#music-from-a-file)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `jukebox` example

#### What it shows

A sound playground: single sounds, a looped voice with its pitch bent, a tune sequenced in
code and music from a file, with a level meter.

#### Picture

![The example jukebox on screen](images/examples/jukebox.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc jukebox --run` |
| In a browser | `./x web jukebox --run` |
| On a console | `./x ps2 jukebox --release --run` |
| Its checks | `./x pc jukebox --test`, `./x web jukebox --test`, `./x ps2 jukebox --release --test` |

#### Controls

Cross: the sequenced tune on and off. Triangle: the music file on and off. Circle: a thud.
Square: a chirp. R1 held: the siren, its pitch on the left stick. D-pad up and down: the
music's volume. In a test and on a console a script plays the first seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 152 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 142 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/drift.wav` |
| [Sound effects](#sound-effects) | `Audio` at `src/lib.rs` line 129; `Sound` at line 132; `SoundId` at line 62; `Voice` at line 86 |
| [Music from a file](#music-from-a-file-1) | `.play_music` at `src/lib.rs` line 262; `.stop_music` at line 266; `MusicError` at line 90 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 115 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 181 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 181; `GamepadButton` at line 201 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 183 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 376 |
- **Engine types:** [`Audio`](reference.md#audio),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`FrameStats`](reference.md#framestats), [`MusicError`](reference.md#musicerror),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Sound`](reference.md#sound), [`SoundId`](reference.md#soundid),
  [`Text`](reference.md#text), [`Voice`](reference.md#voice). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/jukebox/assets/`, made by `make-music.py` (run it again
  to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/jukebox/src/lib.rs`; `assets/` holds one tune, made by `make-music.py`.

#### See also

- Guide: [Sound and music](audio.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `echoes` example

#### What it shows

Sound with controls: volume groups set from a menu, a sound and music that fade, a
crossfade between two tunes, and a sound that circles the listener.

#### Picture

![The example echoes on screen](images/examples/echoes.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc echoes --run` |
| In a browser | `./x web echoes --run` |
| On a console | `./x ps2 echoes --release --run` |
| Its checks | `./x pc echoes --test`, `./x web echoes --test`, `./x ps2 echoes --release --test` |

#### Controls

D-pad up and down: pick a volume control. D-pad left and right: change it. Cross: the
other tune. Square: the hum on and off. In a test and on a console a script plays the
first seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 143 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 129 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/day.wav` |
| [Sound effects](#sound-effects) | `Audio` at `src/lib.rs` line 122; `Sound` at line 124; `SoundId` at line 58; `Voice` at line 70 |
| [Music from a file](#music-from-a-file-1) | `.crossfade_music` at `src/lib.rs` line 253; `MusicError` at line 75 |
| [Volume groups, fades and crossfades](#volume-groups-fades-and-crossfades) | `Volumes` at `src/lib.rs` line 377; `Group` at line 303; `Playback` at line 268 |
| [Sounds placed in the world](#sounds-placed-in-the-world) | `SoundEmitter` at `src/lib.rs` line 282; `SoundListener` at line 142 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 178 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 178; `GamepadButton` at line 220 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 181 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 483 |
- **Engine types:** [`Audio`](reference.md#audio),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`FrameStats`](reference.md#framestats), [`Group`](reference.md#group),
  [`MusicError`](reference.md#musicerror), [`Playback`](reference.md#playback),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Sound`](reference.md#sound), [`SoundEmitter`](reference.md#soundemitter),
  [`SoundId`](reference.md#soundid), [`SoundListener`](reference.md#soundlistener),
  [`Text`](reference.md#text), [`Voice`](reference.md#voice),
  [`Volumes`](reference.md#volumes). Crates under them: `ps2-rt`.
- **Assets:** 2 files in `examples/echoes/assets/`, made by `make-tunes.py` (run it again
  to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/echoes/src/lib.rs`; `assets/` holds two tunes, made by `make-tunes.py`.

#### See also

- Guide: [Volume controls](#volume-controls-master-music-effects-voice)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
