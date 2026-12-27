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
> [One speaker or two](#one-speaker-or-two)) pass their checks on a PC, in a browser and
> on a console (`examples/echoes`, 18 checks of what is mixed). Nobody has listened to
> them on a console yet.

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

## Sounds that play themselves: reactions

Many sounds belong to something that happens to a thing: it is hit, it dies, its foot
lands, something walks into it. For these you do not need a system that reads a message
and calls `audio.play`. Put a component on the thing. (`SoundOnDeath` is not the engine's, which knows no death:
it is a rule from the library beside it, added with `HealthPlugin` and
`SoundOnDeathPlugin`: [Rules are yours](rules.md).)

```rust
commands.entity(enemy).insert((
    SoundOnHit::new(Cue::new(sounds.thud).with_pitch_spread(0.15)),
    SoundOnDeath::new(sounds.groan),
));
commands.entity(hero).insert((AnimationEvents::default(), SoundOnEvent::new("Step", sounds.step)));
commands.spawn((Collider::sphere(1.5).with_layers(0, PLAYER).as_trigger(), SoundOnEnter::new(sounds.chime), Transform::from_xyz(4.0, 1.0, -6.0)));
```

| Component | Plays when |
|---|---|
| [`SoundOnHit`](reference.md#soundonhit) | the entity is hit (or lands a hit) |
| [`SoundOnDeath`](rules-reference.md#soundondeath) | its health reaches zero (the rules library's: `use rules::SoundOnDeath`) |
| [`SoundOnEvent`](reference.md#soundonevent) | its animation plays through an event of that name |
| [`SoundOnEnter`](reference.md#soundonenter) | something begins to overlap its collider |

A [`Cue`](reference.md#cue) is the sound with a volume, a group and a `pitch_spread`,
which plays it a little higher or lower each time. And a one-shot
[`SoundEmitter`](#sounds-in-the-world) with `DespawnWhenFinished::sound()` beside it
removes its entity when it has played.

The whole of it, with particles, flashes and clean-up, is in
[Hits, section 14: Reactions](hits.md#14-reactions-sounds-sparks-and-clean-up-by-component);
`examples/reactions` shows and checks them.

In a test, each of these components counts what it has played (`played`), and
`audio.playing()` says how many voices are busy.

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
| PS2, two speakers | The driver is opened with one channel. At the first frame mixed for two speakers it is asked for two, and keeps them. The change works on a console; whether it is heard (a blip is expected, once) nobody has listened for yet |
| PS2, the first sound | What the game mixes is heard about a twentieth of a second later: up to three frames wait in the driver's buffer, so that a late frame is not heard. The driver is started with a hundredth of a second of silence when the sound opens, in the first frame, and takes samples in blocks of 256, so a frame mixes 256 or 512 of them and not always the same number |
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
