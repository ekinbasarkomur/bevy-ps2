# Sound and music

A game's sound is mixed in software, one TV frame's worth per frame, and handed to
whatever plays it: the console's sound chip (through PS2SDK's `audsrv` driver), the
browser (Web Audio), or a PC's sound device or a WAV file. The mixer and the samples are the same on
all three. Everything goes through the [`Audio`](reference.md#audio) resource.

`examples/jukebox` plays with all of it; `examples/beep` and `examples/music` are the
tests that were recorded from a console's audio output.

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

One piece of music plays at a time; starting another replaces it. A file that cannot be
opened is `MusicError::File`, and the music already playing carries on.

Today the file is read on the game's own thread, a frame's worth per frame
(`examples/music`, read over the network link, takes 3.9 ms of work a frame on a
console). A reader thread, so that a slow disc cannot cost frame time, is on the
[roadmap](ROADMAP.md).

## On each platform

| | |
|---|---|
| PS2 | The driver `audsrv.irx` is loaded at start-up from next to the program: `host:` under ps2link, the disc, or the USB stick. `./x` puts it in `target/ps2/<profile>/` and on disc images. If it is missing the game runs silent, `Audio::available()` is false, and the reason is printed |
| Web | Browsers only allow sound after a key press or a click, so nothing is heard until then |
| PC, in a window (`./x pc <game> --run`) | Played by the default sound device. The mixer's 24,000 mono samples a second are stretched to the device's own rate and given to each of its channels. Between the game and the device is a buffer kept about three frames full, as on the console, so a late frame is not heard. If there is no device, or it cannot be opened, one line says so and the game runs silent |
| PC, in a test or a plain build | Silent: no sound device is touched |
| PC, either way | With `PS2_AUDIO_DUMP=out.wav` the whole mix is also written to that file |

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

On a console the examples' output was also recorded from the audio jack and measured
(the 1000 Hz test tone of `examples/beep` came out at 999 Hz).
