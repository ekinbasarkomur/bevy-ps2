# Sound and music

Sound is what tells a player that a jump landed, that a coin was taken, that a place is
calm or dangerous. In this engine a game's sound is made by the engine itself: every
frame it adds up everything that is playing into one stream of numbers and hands that to
whatever plays it. The adding up is called *mixing*, and the part of the engine that does
it is the *mixer*. What plays the result is the console's sound chip (through PS2SDK's
`audsrv` driver), the browser (Web Audio), or a PC's sound device. The mixer and the
sounds are the same on all three, so a game sounds the same everywhere.

A game reaches all of it through one resource, [`Audio`](reference.md#audio), which every
game with `Ps2Plugin` has. There is nothing to switch on.

![A white square in the middle, a small yellow square to its left; of two bars at the bottom only the left one is filled](images/audio/echoes-left.png)
*[`echoes`](audio/volumes-and-places.md#the-echoes-example): the yellow square carries a buzzing sound and is to
the left of the white listener, so the buzz is in the left speaker only. The two bars
are the loudness of the left and of the right speaker.*

In this chapter:

- [Sound effects](#sound-effects): short sounds made in code or loaded from a file,
  played on one of eight *voices*, changed while they play; a tune made of them; how a
  test checks sound (the [`beep`](#the-beep-example) example).
- [Music from a file](audio/music.md#music-from-a-file): music of any length, read from its file while
  it plays (the [`music`](audio/music.md#the-music-example) and [`jukebox`](audio/music.md#the-jukebox-example)
  examples).
- [Volume groups, fades and crossfades](audio/volumes-and-places.md#volume-groups-fades-and-crossfades): the volume
  controls of an options menu, sounds that fade in and out, music that changes without a
  cut.
- [Sounds placed in the world](audio/volumes-and-places.md#sounds-placed-in-the-world): a sound that belongs to an
  entity, louder when near and heard from its side; one speaker or two (the
  [`echoes`](audio/volumes-and-places.md#the-echoes-example) example).
- [On each platform](#on-each-platform), and
  [what sounds weigh](#what-sounds-weigh-and-compressed-sounds).
- [What is not built](#what-is-not-built): reverb and echo, compressed sounds, and more.

A frame of a game with sound goes like this:

```text
Update       your systems call audio.play(...), set_pitch(...), spawn emitters
PostUpdate   transforms are passed down; then every emitter gets its volume and its side
Last         the picture is drawn, then the mixer mixes one frame's worth of sound
             (a fiftieth or a sixtieth of a second) and hands it to the output
```

So a sound started in `Update` is in the mix of that same frame.

> **On a console.** Sound effects and music from a file have run on a real PlayStation 2
> (`beep`, `music`, `jukebox`). Volume groups, fades, crossfades, panning and sounds in
> the world pass their checks on a PC, in a browser and on a console (`examples/echoes`,
> 18 checks of what is mixed). Nobody has listened to them on a console yet.

## Sound effects

A sound effect is a short recording kept in memory: a beep, a thud, a footstep. A game
makes or loads its sounds once at start-up, and then plays them whenever something
happens. A recording is a row of numbers called *samples*: each says where the speaker's
cone should be at one moment. This engine keeps 24,000 samples for a second of sound, 16
bits each, for one speaker (mono). So a second of sound is 48 KB of memory.

### Sounds made in code

The quickest sound needs no file. `examples/beep` makes all of its sounds from two
functions:

From `examples/beep/src/lib.rs`, lines 39-52:

```rust
fn setup(mut commands: Commands, mut audio: ResMut<Audio>) {
    // Four notes of a major chord and the octave: 440, 554, 659, 880 Hz.
    let notes = [440, 554, 659, 880].map(|hz| audio.add(Sound::tone(hz, 250, 200)));
    let thud = audio.add(Sound::noise(180, 220));
    let hum_sound = audio.add(Sound::tone(110, 1000, 120));
    let tone = audio.add(Sound::tone(1000, 3000, 200));
    let test_tone = audio.play(tone, 255);
    commands.insert_resource(Sounds {
        notes,
        thud,
        hum: None,
        hum_sound,
        test_tone,
    });
```

- `Sound::tone(frequency, millis, volume)` is a steady tone: so many hertz (a higher
  number is a higher note), for so many milliseconds, at a volume from 0 to 255. Its
  first and last 5 milliseconds are faded so that it does not click.
- `Sound::noise(millis, volume)` is a burst of hiss that dies away: a thud, a crash, a
  splash.
- `audio.add(sound)` stores the recording and gives back a
  [`SoundId`](reference.md#soundid), a small number that names it. Keep the ids in a
  resource, as `Sounds` here, so that every system can reach them.
- `audio.play(id, volume)` plays it once. Here the three-second test tone starts at once.

A sound has two volumes, and they multiply: the one it was made with (200 of 255 above)
and the one it is played at. Make sounds near full and turn them down when playing.

Later, when a button goes down, the same call plays a note:

From `examples/beep/src/lib.rs`, lines 106-110:

```rust
    for (button, note) in buttons.into_iter().zip(sounds.notes) {
        if gamepad.just_pressed(button) {
            audio.play(note, 255);
        }
    }
```

### Sounds from files

A recorded sound is a `.wav` file in the game's `assets/` folder. It must be
uncompressed, with 8 or 16 bits a sample, mono or stereo, at any sample rate: when it is
loaded, stereo is mixed down to one channel and the rate is converted to 24,000.
`examples/assets` loads one beside a model and a picture:

From `examples/assets/src/lib.rs`, lines 55-67:

```rust
    let chime = audio.load_wav("chime.wav");
    // ...
    if let Some(chime) = chime {
        audio.play(chime, 255);
    }
```

`load_wav` gives `None` if the file is missing or is not a WAV it can read, so the game
decides what to do without the sound. How a game finds its files on a disc, a USB stick
or the development machine is in [Assets and file names](assets.md).

A sound can also be built into the program: `Sound::from_wav(bytes)` reads the bytes of a
WAV file (for example from Rust's `include_bytes!`) and gives a `Result`. No example does
that, so there is no code to quote.

### Voices: changing a sound while it plays

The mixer has eight *voices*: eight sounds can play at the same moment. `play` gives back
an `Option<Voice>`. A [`Voice`](reference.md#voice) names that one playback, and with it
you can change the sound while it plays. The engine hum of `examples/rally` is one voice
that never stops:

From `examples/rally/src/lib.rs`, lines 508-523:

```rust
/// A hum that rises with the player's speed.
fn engine_sound(
    player: Query<&Car, With<Player>>,
    mut audio: ResMut<Audio>,
    mut sounds: ResMut<Sounds>,
) {
    let Ok(car) = player.single() else { return };
    if sounds.engine.is_none() {
        sounds.engine = audio.play_looped(sounds.engine_sound, 110);
    }
    if let Some(engine) = sounds.engine {
        let revs = car.speed().abs() / car::TOP_SPEED;
        audio.set_pitch(engine, 700 + (revs * 2300.0) as u32);
        audio.set_volume(engine, 80 + (car.controls.throttle * 60.0) as u8);
    }
}
```

- `play_looped` plays the sound over and over until it is stopped. The recording is only
  0.4 seconds long; looped, it is an engine.
- `set_pitch(voice, per_mille)` changes the speed of the playback and with it the pitch.
  1000 is as recorded, 2000 is twice as fast and an octave higher, 500 an octave lower.
  The allowed range is 50 to 8000; anything outside is brought to the nearest end.
- `set_volume(voice, volume)` is 0 to 255, as in `play`.
- The `Voice` is kept in the resource (`sounds.engine`), because without it the hum
  could never be changed or stopped again.

`stop(voice)` ends a sound at once. The siren of `examples/jukebox` exists only while a
button is held:

From `examples/jukebox/src/lib.rs`, lines 241-248:

```rust
    match (intent.siren, desk.siren) {
        (true, None) => desk.siren = audio.play_looped(sounds.siren, 200),
        (false, Some(voice)) => {
            audio.stop(voice);
            desk.siren = None;
        }
        _ => {}
    }
```

There is no message when a sound ends. Ask `is_playing(voice)` in the system that cares.
The chirp of `jukebox` raises its pitch every frame for as long as it sounds, and forgets
its voice when the sound is over:

From `examples/jukebox/src/lib.rs`, lines 228-238:

```rust
    if intent.chirp {
        desk.chirp = audio.play(sounds.chirp, 255).map(|voice| (voice, 1000));
    }
    if let Some((voice, pitch)) = desk.chirp {
        if audio.is_playing(voice) {
            audio.set_pitch(voice, pitch);
            desk.chirp = Some((voice, pitch + 60));
        } else {
            desk.chirp = None;
        }
    }
```

A `Voice` that has ended is harmless: `set_pitch`, `set_volume` and `stop` do nothing
with it, even when its place among the eight has been given to another sound.

**When all eight voices are busy**, a new sound takes the place of the one that started
earliest among those that are not looping. A looping sound never gives way. If all eight
are looping, the new sound is not played and `play` gives `None`. A sound can also be
protected by a priority: see [Everything `Playback` says](audio/volumes-and-places.md#everything-playback-says).

**Too loud together.** Sounds are added, and a sum beyond the largest number a sample
can hold (32,767) is held at that number rather than wrapped around. That is heard as
distortion. `audio.peak()` is the loudest sample of the last frame's mix, 0 to 32,767:
when it reaches the top, turn something down.

Two more calls: `stop_all()` stops every voice at once (a level ends), and leaves the
music playing; `playing()` says how many of the eight voices are busy.

### A tune sequenced in code

Music does not have to be a file. A pattern of notes and a clock make a tune that costs
a few bytes. `examples/jukebox` writes a melody and a bass line as two rows of sixteen
characters, a digit for a note of a scale and `-` for a rest:

From `examples/jukebox/src/lib.rs`, lines 47-53:

```rust
/// Seconds one step of the sequencer lasts: eight steps a second.
const STEP: f32 = 0.125;
/// The melody and the bass, one entry a step: a note of [`SCALE`], or `-` for a rest.
const MELODY: &[u8; 16] = b"4-67-6-4-2-46-7-";
const BASS: &[u8; 16] = b"0---0---3---2---";
/// Frequencies of the notes the patterns name with the digits 0 to 7.
const SCALE: [u32; 8] = [196, 220, 262, 294, 330, 392, 440, 523];
```

At start-up it makes one short tone for every note of the scale (twice: high and short
for the melody, low and long for the bass). Then one system counts time and plays the
notes of each step:

From `examples/jukebox/src/lib.rs`, lines 289-308:

```rust
    sequencer.wait -= time.delta_secs();
    if sequencer.wait > 0.0 {
        return;
    }
    // Not `= STEP`: what the frame overshot by is taken off the next wait, so the tune
    // keeps time on a 50 Hz and a 60 Hz console alike.
    sequencer.wait += STEP;
    let step = sequencer.step;
    let note = |pattern: &[u8; 16]| pattern[step].checked_sub(b'0').filter(|n| *n < 8);
    if let Some(n) = note(BASS) {
        audio.play(sounds.bass[n as usize], 220);
    }
    if let Some(n) = note(MELODY) {
        audio.play(sounds.melody[n as usize], 200);
    }
    if step % 2 == 1 {
        audio.play(sounds.tick, 160);
    }
    sequencer.step = (step + 1) % 16;
    sequencer.played += 1;
```

- Time is counted with Bevy's `Time`, not in frames: a PAL console shows 50 frames a
  second and an NTSC one 60, and a tune counted in frames would be faster on one of
  them.
- `pattern[step].checked_sub(b'0')` turns the character `'4'` into the number 4; the
  `-` of a rest is below `'0'`, so it gives `None` and nothing is played.
- Each note is a plain `play`. A step can start three voices (bass, melody, tick), and
  no note outlasts the wait for the next of its kind, so the tune never holds more
  than three of the eight voices.

### Checking sound in a test

A test cannot listen, but it can look at the mix. `audio.peak()` is the loudest sample
of the last frame, so a check can say "something was heard". `examples/music` keeps the
loudest value it has seen in a `Local` and checks it once:

From `examples/music/src/lib.rs`, lines 69-90:

```rust
fn checks(stats: Res<FrameStats>, loaded: Res<Loaded>, audio: Res<Audio>, mut loudest: Local<i16>) {
    *loudest = (*loudest).max(audio.peak());
    // ...
    t.check("the mix is not silent", *loudest > 2000);
```

`audio.levels()` gives the same for the left and the right speaker, for checks on which
side a sound is ([`echoes`](audio/volumes-and-places.md#the-echoes-example) uses it), and `audio.available()` says
whether the sound output opened at all. On a PC the whole mix can be written to a file
to listen to or to measure: see [On each platform](#on-each-platform).

On a console the examples' output was also recorded from the audio jack and measured:
the 1000 Hz test tone of `examples/beep` came out at 999 Hz.

### Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `Sound::tone(frequency, millis, volume)` | | A steady tone; volume 0 to 255 |
| `Sound::noise(millis, volume)` | | Noise that dies away |
| `add(Sound)`, `load_wav(name)` | | Stores a sound made in code, or one of the game's `.wav` files. Gives a `SoundId`, or `Option<SoundId>` |
| `play(sound, volume)` | | Plays it once; `volume` is 0 to 255. Gives an `Option<Voice>` |
| `play_looped(sound, volume)` | | Plays it over and over until stopped |
| `set_volume(voice, volume)`, `stop(voice)` | | Change or stop one playback |
| `set_pitch(voice, per_mille)` | 1000 | 2000 is an octave higher, 500 one lower (50 to 8000) |
| `is_playing(voice)`, `playing()` | | Whether that sound still plays; how many voices are busy |
| `stop_all()` | | Stops every voice, not the music |
| `peak()` | | The loudest sample of the last frame's mix, 0 to 32,767 |
| `available()` | `true` | False once the console's sound driver could not be loaded: the game then runs silent |

### Try changing

Each change is in the example named first; run it with `./x pc <name> --run`, and its
checks with `./x pc <name> --test`. What the checks report was found by making the
change and running them. What you hear follows from the code: no test can listen.

| Change | What you hear | What the checks report |
|---|---|---|
| `beep`: `Sound::tone(1000, 3000, 200)` to `Sound::tone(1000, 500, 200)` | The test tone lasts half a second instead of three | "the test tone is playing" fails: it looks one second in, and the voice is free by then |
| `beep`: `audio.play(tone, 255)` to `audio.play(tone, 0)` | No test tone at all | both checks still pass: a sound at volume 0 still holds its voice and `is_playing` is true |
| `beep`: after the line `let test_tone = audio.play(tone, 255);` add `for _ in 0..8 { audio.play(thud, 20); }` | Eight quiet thuds at once, and no test tone: it was the oldest of nine sounds for eight voices | "the test tone is playing" fails |
| `beep`: the same eight thuds, and the tone started with `audio.play_looped(tone, 255)` | The test tone plays, and never ends; seven thuds are heard, because the eighth takes the place of the first | Not run: `Mixer::play_with` in `crates/ps2-audio/src/mixer.rs` never lets a looping sound give way |
| `beep`: the same eight thuds, and the tone started with `audio.play_with(tone, bevy_ps2::Playback { priority: 1, ..Default::default() })` | The same: the tone matters more than the thuds, so a thud gives way | both checks pass |
| `jukebox`: `const STEP: f32 = 0.125;` to `0.25` | The tune in code at half speed | "the sequencer steps eight times a second" fails |
| `jukebox`: `sequencer.wait += STEP;` to `sequencer.wait = STEP;` | The tune a little slow, and not equally slow at 50 and at 60 frames a second: every step now waits for whole frames | all 11 checks still pass: 10 steps in 65 frames instead of 11, inside what the check allows |
| `jukebox`: delete the line `audio.stop(voice);` | The siren never stops once R1 (E) is let go: its `Voice` is forgotten, and nothing can stop it but `stop_all` | "with everything stopped the mix is silent" fails |

### Common mistakes

- **`is_playing` does not compile with `Res<Audio>`**: it takes `&mut self`. Ask for
  `ResMut<Audio>`, as the checks of `beep` do.
- **A looped sound cannot be stopped**: its `Voice` was not kept. Store what
  `play_looped` gives back.
- **A sound is made again every time it is played**: `audio.add` in a system that runs
  every frame stores a new copy each time, and sounds are never unloaded. Make sounds in
  a `Startup` system.
- **A new sound cuts off another**: more than eight at once. Play fewer, shorter ones,
  or give the one that matters a `priority`.
- **Nothing is heard in a browser**: browsers allow sound only after a key press or a
  click.
- **Nothing is heard on a console, and a line "no sound: ..." is printed**: the driver
  `audsrv.irx` is not next to the program. `./x` puts it there; a disc made by hand must
  have it too.
- **`load_wav` gives `None` for a file that is there**: it is compressed, or has 24 or
  32 bits a sample. Save it as 16-bit PCM.

### Used in

Every example in which `Audio`, `Sound`, `SoundId` or `Voice` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`assets`](assets.md#the-assets-example) | `Audio` at `examples/assets/src/lib.rs` line 50 | Loads `chime.wav` by name with `load_wav` and plays it once at start-up |
| [`beep`](#the-beep-example) | `Audio` at `examples/beep/src/lib.rs` line 39; `Sound` at line 41; `SoundId` at line 22; `Voice` at line 24 | A test tone at start-up, four notes and a thud on the buttons, a looped hum whose pitch follows the stick |
| [`bricks`](examples/bricks.md) | `Audio` at `examples/bricks/src/lib.rs` line 173; `Sound` at line 196; `SoundId` at line 137 | A tone for the bat, one for the walls and one per row of bricks; noise for a lost ball |
| [`echoes`](audio/volumes-and-places.md#the-echoes-example) | `Audio` at `examples/echoes/src/lib.rs` line 122; `Sound` at line 124; `SoundId` at line 58; `Voice` at line 70 | A hum that fades in and out, and a buzz and a ping played by emitters |
| [`forage`](examples/forage.md) | `Audio` at `examples/forage/src/lib.rs` line 227; `Sound` at line 271; `SoundId` at line 207 | The next note of five for every drop gathered; a low tone when the time is up |
| [`gleamway`](examples/gleamway.md) | `Audio` at `examples/gleamway/src/demo.rs` line 533; `Sound` at `examples/gleamway/src/lib.rs` line 407; `SoundId` at line 263; `Voice` at line 296 | Nine sounds made in code: menu clicks, a gate, splashes, and footsteps each at a pitch of its own |
| [`hopper`](examples/hopper.md) | `Audio` at `examples/hopper/src/lib.rs` line 187; `Sound` at line 254; `SoundId` at line 152 | A jump, a gem, a splash and a tone at the end |
| [`jukebox`](audio/music.md#the-jukebox-example) | `Audio` at `examples/jukebox/src/lib.rs` line 129; `Sound` at line 132; `SoundId` at line 62; `Voice` at line 86 | Single sounds, a chirp and a siren with their pitch changed, a tune sequenced from sixteen short tones |
| [`music`](audio/music.md#the-music-example) | `Audio` at `examples/music/src/lib.rs` line 37; `Sound` at line 43; `SoundId` at line 20 | A ping played over the music on ✕ |
| [`rally`](examples/rally.md) | `Audio` at `examples/rally/src/lib.rs` line 251; `Sound` at line 253; `SoundId` at line 75; `Voice` at line 79 | Beeps for the countdown, a bump as loud as the hit, a looped engine hum whose pitch follows the speed |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Audio` at `examples/reactions/src/lib.rs` line 244; `Sound` at line 253; `SoundId` at line 461 | A thud, a pop and a step, made in code |

Try it in `rally`: open `examples/rally/src/lib.rs` and delete the line
`audio.set_pitch(engine, 700 + (revs * 2300.0) as u32);`. Run `./x pc rally --run`: the
engine hums at one low note whatever the speed, and only gets louder with the throttle.
All 7 checks still pass: none of them listens. Put it back with `git checkout examples/rally`.

### What it costs

- Console status: **run on a real PlayStation 2**. The output of `beep` was recorded
  from the audio jack: its 1000 Hz test tone came out at 999 Hz.
- Eight sounds at once, mixed by the main CPU in plain integer code: per voice and per
  sample one read, one multiplication and one division by a constant for the volume, and
  one addition into the mix. A voice that is not playing costs nothing.
- A sound is 48 KB a second in memory, and sounds are not unloaded:
  [What sounds weigh](#what-sounds-weigh-and-compressed-sounds).
- WAV files must be uncompressed: 8 or 16 bits, mono or stereo, any rate.
- There is no message when a sound ends: ask `is_playing`.

## The `beep` example

### What it shows

The smallest program with sound: three seconds of a 1000 Hz test tone, then notes and
noises on the controller's buttons. It is the program whose output was recorded from a
console's audio jack to prove that sound comes out at the right pitch.

![The words SOUND TEST, 1000 Hz for 3 seconds, and a line of help](images/examples/beep.png)
*`beep`: there is nothing to see but the help. For three seconds a steady high tone is
heard; after that a quiet low hum, and a note for each face button.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc beep --run` |
| In a browser | `./x web beep --run` |
| On a console | `./x ps2 beep --release --run` |
| Its checks | `./x pc beep --test`, `./x web beep --test`, `./x ps2 beep --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| ✕ ○ □ △ | Space, V, C, F | Four notes: 440, 554, 659 and 880 Hz |
| D-pad, any direction | arrow keys | A thud |
| Left stick up and down | W and S | The pitch of the hum: up to an octave higher, down to an octave lower |

Nothing plays by itself except the test tone. The buttons do nothing during its three
seconds (150 frames). The keys are the fixed ones of
[Keyboard and mouse](input.md#keyboard-and-mouse).

### Its assets

None. Every sound is made in code, and there is no `assets/` folder.

### A tour of the source

`main` registers three systems:

From `examples/beep/src/lib.rs`, lines 29-37:

```rust
fn main() {
    println!("beep");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(18, 22, 40)))
        .add_systems(Startup, setup)
        .add_systems(Update, (report, play))
        .run();
}
```

**`setup`** makes the seven sounds, starts the test tone and puts three lines of text on
the screen. Its first half is quoted under [Sounds made in code](#sounds-made-in-code).
The `Sounds` resource holds the ids, and two `Option<Voice>`: the test tone's, for the
check, and the hum's, to bend its pitch.

**`report`** is the check. It runs every frame and does nothing except in frame 50, one
second in:

From `examples/beep/src/lib.rs`, lines 72-83:

```rust
fn report(stats: Res<FrameStats>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    if stats.frame != 50 {
        return;
    }
    let mut t = Checks::new();
    t.check("the sound output opened", audio.available());
    t.check(
        "the test tone is playing",
        sounds.test_tone.is_some_and(|v| audio.is_playing(v)),
    );
    t.report();
}
```

`t.report()` prints the result and lets the program run on, so that a person can play
with the buttons after the test is over.

**`play`** waits for the test tone to end, then starts the hum once and keeps its voice:

From `examples/beep/src/lib.rs`, lines 91-96:

```rust
    if stats.frame < TONE_FRAMES {
        return;
    }
    if sounds.hum.is_none() {
        sounds.hum = audio.play_looped(sounds.hum_sound, 90);
    }
```

After that it plays a note for each face button that went down (quoted above), a thud
for the d-pad, and sets the hum's pitch from the stick every frame:

From `examples/beep/src/lib.rs`, lines 120-131:

```rust
    if let Some(hum) = sounds.hum {
        // Stick up: an octave higher. Stick down: an octave lower.
        let pitch = 1000.0
            * (1.0
                + gamepad.left_stick().y
                    * if gamepad.left_stick().y > 0.0 {
                        1.0
                    } else {
                        0.5
                    });
        audio.set_pitch(hum, pitch as u32);
    }
```

The stick's `y` runs from −1 to 1. Upwards it is added whole (1000 to 2000), downwards
only half of it (1000 down to 500), because an octave down is half the speed, not zero.

### What it checks

2 checks (`./x pc beep --test`); the program prints each with `ok` or `FAIL`:

- the sound output opened
- the test tone is playing

The first proves that the platform's output is there: on a console, that the driver
`audsrv.irx` was found and started. The second proves that a sound started at start-up
still holds its voice a second later. Neither proves that anything is *heard*; for that
the console's output was recorded once and measured (999 Hz for the 1000 Hz tone).

### Ideas to change

The "Try changing" table of [sound effects](#sound-effects) has five more changes to
this example.

| Change | What happens |
|---|---|
| `[440, 554, 659, 880]` to `[262, 330, 392, 523]` | The four buttons play a lower chord (C, E, G and the C above). Both checks still pass |
| `Sound::tone(hz, 250, 200)` to `Sound::tone(hz, 1000, 200)` | Each note lasts a second, so quick presses pile up; from the ninth note at once the oldest is cut off (`Mixer::play_with` in `crates/ps2-audio/src/mixer.rs`) |
| `audio.play_looped(sounds.hum_sound, 90)` to `audio.play_looped(sounds.hum_sound, 0)` | No hum; the stick still sets the pitch of a voice nobody hears |
| `const TONE_FRAMES: u32 = 150;` to `0` | The buttons work from the first frame, over the test tone. Both checks still pass: nothing presses a button in a test |
| `0.5` to `1.0` in `play` | Stick fully down asks for pitch 0, which `set_pitch` brings up to its lowest, 50: the hum plays at a twentieth of its speed, too low to hear as a note (`Mixer::set_pitch`) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 54 |
| [Sound effects](#sound-effects) | `Audio` at `src/lib.rs` line 39; `Sound` at line 41; `SoundId` at line 22; `Voice` at line 24 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 32 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 72 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 87; `GamepadButton` at line 101 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 76 |
- **Engine types:** [`Audio`](reference.md#audio),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`FrameStats`](reference.md#framestats), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Sound`](reference.md#sound), [`SoundId`](reference.md#soundid),
  [`Text`](reference.md#text), [`Voice`](reference.md#voice). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2. Its one file is `examples/beep/src/lib.rs`.
[The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## On each platform

The game's code is the same everywhere. What differs is where the mixed frame goes.

| | |
|---|---|
| PS2 | The driver `audsrv.irx` is loaded at start-up from next to the program: `host:` under ps2link, the disc, or the USB stick. `./x` puts it in `target/ps2/<profile>/` and on disc images. If it is missing the game runs silent, `Audio::available()` is false, and the reason is printed |
| PS2, pacing | The driver plays from a small buffer at its own steady pace. Each frame the engine asks how much it still holds and tops it up to three frames' worth, so a late frame is not heard as a click |
| PS2, two speakers | The driver is opened with one channel. At the first frame mixed for two speakers it is asked for two, and keeps them. The change works on a console; whether it is heard (a blip is expected, once) nobody has listened for yet |
| PS2, the first sound | What the game mixes is heard about a twentieth of a second later: up to three frames wait in the driver's buffer, so that a late frame is not heard. The driver is started with a hundredth of a second of silence when the sound opens, in the first frame, and takes samples in blocks of 256, so a frame mixes 256 or 512 of them and not always the same number |
| Web | Browsers only allow sound after a key press or a click, so nothing is heard until then. A frame for two speakers is played on two channels |
| PC, in a window (`./x pc <game> --run`) | Played by the default sound device. The mixer's 24,000 samples a second are stretched to the device's own rate; a frame for one speaker goes to each of the device's channels alike, a frame for two to its left and right. Between the game and the device is a buffer kept about three frames full, as on the console. If there is no device, or it cannot be opened, one line says so and the game runs silent |
| PC, in a test or a plain build | Silent: no sound device is touched |
| PC, either way | With `PS2_AUDIO_DUMP=out.wav` in the environment the whole mix is also written to that file. The file has one channel until the first frame mixed for two speakers; from then on it has two (what was written before is kept, the same in both) |

`audsrv` and its client library are LGPL; what that means for a game you hand out is in
[THIRD_PARTY.md](../THIRD_PARTY.md).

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

Sounds are not unloaded: what is added stays until the program ends.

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

## What is not built

- **Reverb and echo.** The mixer adds sounds up and does nothing else to them: there is
  no reverb, no echo and no filter, on any platform, and the reverb of the console's
  sound chip is not used. The example is called `echoes`, but nothing in it echoes. A
  single echo can be had by hand: play the same sound again a little later and quieter.
- **Front and behind, above and below, speed.** A sound in the world has a loudness and
  a left-right side only. It does not change pitch as it rushes past.
- **Emitters from Blender.** No custom property places a sound: a `SoundEmitter` is
  added in code, for example to an object the level brings
  ([Levels and loading](levels.md)).
- **Compressed sounds, and unloading a sound**: see
  [above](#what-sounds-weigh-and-compressed-sounds).
- **A message when a sound ends.** Ask `is_playing`, or `finished()` of an emitter.
- **Music in stereo, or more than one stream.** Music is mono and in the middle; two
  files play only for the length of a crossfade.
- **Reading music on its own thread**: on the [roadmap](ROADMAP.md).

## Related chapters

- [Assets and file names](assets.md): where `load_wav` and `play_music` find their
  files, and what the build converts.
- [Saves](saves.md): where the four volume controls are kept between runs.
- [Menus, HUDs and screens](ui.md): the options menu the controls are set from.
- [Input](input.md): the buttons that start sounds, the fixed PC keys, and games that
  play by themselves.
- [Time, tweens and random numbers](time.md): the clock a tune in code keeps time by.
- [Testing a game](testing.md): checks such as the ones that read `peak()` here.
- [Performance](performance.md): what a frame may cost, music included.
- [Reference](reference.md#audio): every method of `Audio` and every field of the types
  on this page.
