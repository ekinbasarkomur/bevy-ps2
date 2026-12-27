# Music from a file

Three minutes of music kept in memory as a sound effect would take 8 MB of the console's
32. So music is not loaded. It stays in its file, and each frame only the next frame's
worth of samples is read and added to the mix. Its length costs no memory. This is
called *streaming*.

## Starting, stopping and the volume

`examples/music` starts its tune in one line, and tries two files that must fail first:

From `examples/music/src/lib.rs`, lines 37-43:

```rust
fn setup(mut commands: Commands, mut audio: ResMut<Audio>) {
    // What must fail, first; then the music that keeps playing.
    let missing = audio.play_music("nothing.wav", true);
    let stereo = audio.play_music("stereo.wav", true);
    let started = audio.play_music("tune.wav", true);
    audio.set_music_volume(200);
    let ping = audio.add(Sound::tone(1320, 90, 160));
```

- `play_music(name, repeat)` opens a file of the game's `assets/` and starts it. With
  `true` it starts over at its end; with `false` it plays once and is then gone.
- It gives a `Result`. A file that cannot be opened is `Err(MusicError::File)`. A file
  that is not in the one format music must have is `Err(MusicError::Format)`. Either
  way the music that was already playing carries on.
- `set_music_volume(volume)` is 0 to 255. It speaks to the music that is playing **at
  that moment**: before `play_music` it does nothing, and every newly started piece
  begins at 255. Call it after starting the music.
- One piece plays at a time. Starting another replaces it at once; to change without a
  cut see [Crossfading music](volumes-and-places.md#crossfading-music).

`stop_music()` ends it at once, and `music_seconds()` says how far it has played:
`Some(12.4)` (of this pass, when it repeats) or `None` when no music plays.
`examples/jukebox` switches its music on and off with a button, and keeps what
`play_music` answered:

From `examples/jukebox/src/lib.rs`, lines 259-275:

```rust
    if intent.toggle_music {
        desk.music = !desk.music;
        if desk.music {
            let started = audio.play_music(MUSIC_FILE, true);
            desk.music = started.is_ok();
            desk.music_started = Some(started);
        } else {
            audio.stop_music();
        }
    }
    if intent.volume_step != 0 {
        desk.music_volume =
            (desk.music_volume as i32 + intent.volume_step * 25).clamp(0, 250) as u8;
    }
    if desk.music {
        audio.set_music_volume(desk.music_volume);
    }
```

It sets the volume every frame while the music is on, which is the simple way to be
sure a newly started piece has it.

## The file

The file must be a WAV with **16-bit mono samples at 24,000 a second**: 48 KB per second
of music on the disc. Anything else is refused with `MusicError::Format`, because music
is added to the mix as it is read, with no time to convert it.

You do not have to make that format yourself. Put an `.mp3`, `.ogg`, `.flac` or `.m4a`
in `assets/` and the build converts it with `ffmpeg` to a `.wav` of the same name
(`tools/assets.py`), which is the name the game asks for: `theme.mp3` in the folder,
`play_music("theme.wav", true)` in the code. The examples' music is written by small
Python scripts instead, so that no recording from anywhere is needed.

## Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `play_music(name, repeat)` | | Starts music from a file, replacing any already playing. `Result<(), MusicError>` |
| `set_music_volume(volume)` | 255 for each new piece | 0 to 255, for the piece playing now |
| `music_seconds()` | `None` | How far it has played, in seconds of this pass |
| `stop_music()` | | Stops it at once |
| `crossfade_music(name, repeat, millis)`, `fade_out_music(millis)` | | See [Crossfading music](volumes-and-places.md#crossfading-music) |

## Try changing

All in `examples/music` (`./x pc music --test`, 6 checks), except the last. The
example prints the loudest sample it heard before its checks.

| Change | What you hear | What the checks report |
|---|---|---|
| `audio.play_music("tune.wav", true)` to `false` | The tune plays once, 3.2 seconds, then silence | "the music moves on and repeats" fails: four seconds in, `music_seconds()` is `None` |
| the same line moved above `let started = ...` | The music at full volume: there was no music yet to set | all 6 checks still pass, and the loudest sample is 22,337 instead of 17,519: 255 to 200 |
| `audio.set_music_volume(200);` to `(0)` | No music; the ping still plays | "the mix is not silent" fails; the music still moves on |
| the `stereo.wav` line moved below the `tune.wav` line | No difference: the refused file leaves the tune playing | Not run. `Audio::play_music` in `crates/bevy_ps2/src/audio.rs` returns the error before it touches the music that plays; `jukebox` checks the same for a missing file in every run |
| `t.finish()` to `t.report()` at the end of `checks` | The program no longer ends after four seconds: the tune loops for as long as you like | Not run. `Checks::report` in `crates/ps2-rt/src/test.rs` prints the same result as `finish` and returns, so the 6 checks are as before |
| `jukebox`: `"drift.wav"` to `"drift.mp3"` | △ (F) starts no music: there is no file of that name | Not run. `play_music` gives `Err(MusicError::File)`, so "the music file starts" fails, and with it the checks that need music to be playing (`checks` of `jukebox`) |

## Common mistakes

- **`MusicError::Format` for a WAV that plays everywhere else**: it is stereo, or at
  44,100 samples a second. Give the build the `.mp3` or `.flac` instead, or convert it:
  `ffmpeg -i in.wav -ac 1 -ar 24000 -c:a pcm_s16le out.wav`.
- **The game asks for `theme.mp3`**: ask for `theme.wav`; the build made it.
- **The volume set at start-up is lost**: `set_music_volume` came before `play_music`,
  or new music was started later. Set it after every start.
- **The same file as a sound effect and as music**: `load_wav` loads it whole into
  memory. Long recordings belong to `play_music`.
- **The music stutters on a slow disc**: the file is read on the game's own thread, a
  frame's worth per frame. See the costs below.

## Used in

Every example in which `.play_music`, `.crossfade_music`, `.stop_music` or `MusicError` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](volumes-and-places.md#the-echoes-example) | `.crossfade_music` at `examples/echoes/src/lib.rs` line 253; `MusicError` at line 75 | Two tunes change places with a crossfade; each call's answer is kept for a check |
| [`gleamway`](../examples/gleamway.md) | `.crossfade_music` at `examples/gleamway/src/lib.rs` line 445 | Each place has its tune: `play_tune` crossfades to it unless it is the one playing |
| [`jukebox`](#the-jukebox-example) | `.play_music` at `examples/jukebox/src/lib.rs` line 262; `.stop_music` at line 266; `MusicError` at line 90 | △ starts and stops `drift.wav`; a check asks for a file that is not there |
| [`music`](#the-music-example) | `.play_music` at `examples/music/src/lib.rs` line 39; `MusicError` at line 21 | Starts `tune.wav` looping, after a missing file and one in the wrong format |

## What it costs

- Console status: **run on a real PlayStation 2**. `examples/music`, with its file read
  over the network link, takes 3.9 ms of work a frame there. Crossfades and fades ran
  there too, in [`echoes`](volumes-and-places.md#the-echoes-example).
- Each frame one read of a frame's worth of samples: 960 bytes on a PAL console.
- Today the file is read on the game's own thread, so a slow disc costs frame time. A
  reader thread, so that it cannot, is on the [roadmap](../ROADMAP.md).
- The music is always in the middle: it goes to both speakers alike.

## The `music` example

### What it shows

Music played from a file as it goes: a short tune loops, and a sound effect plays over
it on a button. The file is never loaded whole. It is also the test of what must *not*
play: a missing file and a file in the wrong format.

![The words MUSIC FROM A FILE and X: PING on a dark screen](../images/examples/music.png)
*`music`: a plucked tune of 3.2 seconds, over and over. ✕ adds a short high ping.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc music --run` |
| In a browser | `./x web music --run` |
| On a console | `./x ps2 music --release --run` |
| Its checks | `./x pc music --test`, `./x web music --test`, `./x ps2 music --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| ✕ | Space | A ping over the music |

The music starts by itself. The program ends when its checks are done, 200 frames in
(four seconds on a PAL console). The first row of "Ideas to change" below keeps it
running.

### Its assets

Two files in `examples/music/assets/`, both written by `make-tune.py`:

- `tune.wav`: the melody, 3.2 seconds, 150 KB, in the format music must have.
- `stereo.wav`: a fraction of a second of the same with two channels, 4 KB. It exists
  to be refused.

The script works the melody out from sine waves, a note at a time:

From `examples/music/make-tune.py`, lines 12-15:

```python
RATE = 24000
# Steps of a pentatonic scale above 220 Hz, and how many eighth notes each lasts.
NOTES = [(0, 1), (2, 1), (4, 2), (7, 1), (4, 1), (2, 2), (0, 1), (4, 1), (9, 2), (7, 1), (4, 1), (2, 2), (0, 4)]
EIGHTH = 0.16
```

To change the tune, change `NOTES` (a step is a semitone above 220 Hz) and run
`python3 examples/music/make-tune.py`; the next build picks the new file up.

### A tour of the source

`main` registers a start-up system, the button, and the checks in `First`, the first
schedule of a frame:

From `examples/music/src/lib.rs`, lines 26-35:

```rust
fn main() {
    println!("music");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(24, 20, 44)))
        .add_systems(Startup, setup)
        .add_systems(Update, ping)
        .add_systems(First, checks)
        .run();
}
```

**`setup`** is quoted under
[Starting, stopping and the volume](#starting-stopping-and-the-volume). It asks for the
two files that must fail before the real one, and keeps all three answers in the
resource `Loaded` for the checks. Then it makes the ping.

**`ping`** plays the ping with a plain `play` when ✕ goes down: sound effects and music
share the mix.

**`checks`** listens every frame (the mix is made at the end of a frame, so at the start
of the next one `peak()` is ready) and reports in frame 200:

From `examples/music/src/lib.rs`, lines 91-101:

```rust
    // 200 frames are 4.0 s at 50 Hz and 3.3 s at 60 Hz, and the tune is 3.2 s long: it
    // has started over and is less than a second into its second pass.
    t.check(
        "the music moves on and repeats",
        seconds.is_some_and(|s| s > 0.05 && s < 1.2),
    );
    t.check(
        "a frame with music fits the frame",
        stats.work_micros < 16_000,
    );
    t.finish();
```

`music_seconds()` counts within one pass, so a value under 1.2 after four seconds can
only mean that the tune started over. `stats.work_micros` is the time the frame's work
took ([Frame counters](../debugging/counters-and-example.md#frame-counters)): reading a file every frame must
not eat the frame. `t.finish()` ends the program.

### What it checks

6 checks (`./x pc music --test`); the program prints each with `ok` or `FAIL`:

- the music starts
- a missing file is reported
- a file in another format is refused
- the mix is not silent
- the music moves on and repeats
- a frame with music fits the frame

The program ends when they are done.

The first three prove the three answers of `play_music`: `Ok`, `MusicError::File` and
`MusicError::Format`, and that the two failures did not stop the music that came after
them. "The mix is not silent" proves samples from the file reach the mix. "Moves on and
repeats" proves the file is read at the right pace and started over at its end. The
last proves that streaming is cheap enough to fit a frame; on a console that figure was
3.9 ms.

### Ideas to change

The "Try changing" table of [music from a file](#music-from-a-file) has more changes
to this example.

| Change | What happens |
|---|---|
| `t.finish()` to `t.report()` | The program keeps running after its checks, so there is time to press ✕ (Space) |
| `Sound::tone(1320, 90, 160)` to `Sound::tone(330, 400, 160)` | The ping is a longer, lower note that stands out less against the tune |
| `EIGHTH = 0.16` to `0.32` in `make-tune.py`, then run the script | The tune is twice as slow and 6.4 seconds long. "the music moves on and repeats" fails: after four seconds it has not reached its end (`checks` asks for less than 1.2 seconds) |
| `write("stereo.wav", 2, samples[:2000])` to `write("stereo.wav", 1, samples[:2000])`, then run the script | The file is now in the right format: it is accepted, and replaced by the tune before a frame is mixed, so nothing new is heard. "a file in another format is refused" fails (`Music::open` in `crates/ps2-audio/src/music.rs` accepts it) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 51 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/stereo.wav` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 37; `Sound` at line 43; `SoundId` at line 20 |
| [Music from a file](music.md) | `.play_music` at `src/lib.rs` line 39; `MusicError` at line 21 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 29 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 69 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 60; `GamepadButton` at line 63 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 75 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`MusicError`](../reference.md#musicerror),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/music/assets/`, made by `make-tune.py` (run it again to
  change them). The build converts them ([Assets and file names](../assets.md)).

### Console status

Passed on a real PlayStation 2: 3.9 ms of work a frame, with the file read over the
network link. Its files are `examples/music/src/lib.rs`, `make-tune.py` and the two
files in `assets/`. [The examples' gallery](../gallery.md) runs it in a web page, with its
code beside it.

## The `jukebox` example

### What it shows

A sound desk to play with. Three ways to make noise stand side by side: single sounds
(with a looped siren whose pitch is bent), a tune sequenced in code, and music from a
file. A bar shows how loud the mix is.

![The word JUKEBOX, a line TUNE OFF MUSIC ON (200), and a green bar half way across its slot](../images/examples/jukebox.png)
*`jukebox` with the music file playing: the green bar is `audio.peak()`, the loudest
sample of the last frame, so it jumps with the music.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc jukebox --run` |
| In a browser | `./x web jukebox --run` |
| On a console | `./x ps2 jukebox --release --run` |
| Its checks | `./x pc jukebox --test`, `./x web jukebox --test`, `./x ps2 jukebox --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| ✕ | Space | The tune sequenced in code, on and off |
| △ | F | The music file, on and off |
| ○ | V | A thud |
| □ | C | A chirp: a tone whose pitch climbs |
| R1, held | E | The siren, for as long as it is held |
| Left stick up and down | W and S | Bends the siren: up to an octave higher or lower |
| D-pad up and down | arrow keys | The music's volume, in steps of 25 between 0 and 250 |

In a test and on a console a script plays the first 200 frames: the tune, a thud, a
chirp, the siren, then the music file. After that the buttons are yours. In the PC's
window and on the web page there is no script; F1 (or "Play by itself" on the page)
starts it with the script
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

### Its assets

One file, `examples/jukebox/assets/drift.wav`: eight seconds of slow music that loops,
375 KB, written by `make-music.py` from sine waves. It is four chords, each a low note
with a rising run of four notes over it:

From `examples/jukebox/make-music.py`, lines 13-16:

```python
RATE = 24000
BAR = 2.0                                   # seconds a chord lasts
# Each chord: semitones above 146.83 Hz (the D below middle C) for the bass and four notes.
CHORDS = [(0, [12, 15, 19, 22]), (-2, [10, 14, 17, 22]), (-4, [8, 12, 15, 20]), (-5, [7, 14, 17, 19])]
```

A note that runs past the end of the file carries on at its beginning, so the loop has
no seam. Change `CHORDS` or `BAR` and run `python3 examples/jukebox/make-music.py`.

### A tour of the source

From `examples/jukebox/src/lib.rs`, lines 112-127:

```rust
fn main() {
    println!("jukebox");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(26, 18, 40)))
        .init_resource::<Sequencer>()
        .init_resource::<Intent>()
        .insert_resource(Desk {
            music_volume: 200,
            ..Desk::default()
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (control, desk, sequence, show).chain())
        .add_systems(First, checks)
        .run();
}
```

Four systems run in a fixed order every frame, and each has one job. Three resources
carry what they share: `Intent` (what is asked for this frame), `Desk` (what is switched
on, and the voices to remember) and `Sequencer` (where the tune is).

**`setup`** makes twenty sounds: eight melody notes, eight bass notes, a tick, a thud, a
chirp and the siren. Then it spawns the texts and the meter, a dark slot with a bright
bar over it.

**`control`** turns the controller into an `Intent`. For the first 200 frames of a test
it ignores the controller and follows a script instead:

From `examples/jukebox/src/lib.rs`, lines 183-196:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script. Frames 5 to 70: the tune in code. 80 to 110: a thud, a chirp and
        // the siren, bent upwards. 120 on: the music file.
        match stats.frame {
            5 | 70 => intent.toggle_tune = true,
            80 => intent.thud = true,
            85 => intent.chirp = true,
            120 => intent.toggle_music = true,
            _ => {}
        }
        intent.siren = (90..110).contains(&stats.frame);
        intent.bend = (stats.frame as f32 - 90.0) / 20.0;
        return;
    }
```

Because the script and the buttons both end in the same `Intent`, the rest of the
program does not know which of the two is playing. That is what lets the checks test
the very code a player uses.

**`desk`** acts on the intent. Its three parts are quoted earlier in this chapter: the
[chirp and the siren](../audio.md#voices-changing-a-sound-while-it-plays) and the
[music file](#starting-stopping-and-the-volume).

**`sequence`** plays the tune: see
[A tune sequenced in code](../audio.md#a-tune-sequenced-in-code).

**`show`** sizes the meter from the mix:

From `examples/jukebox/src/lib.rs`, lines 319-324:

```rust
    if let Ok((mut bar, mut at)) = meters.single_mut() {
        // Left end fixed, right end at the level: a quad is placed by its centre.
        let width = METER * audio.peak() as f32 / 32767.0;
        bar.size.x = width;
        at.translation.x = (width - METER) / 2.0;
    }
```

**`checks`** runs first in every frame, when `peak()` is the mix of the frame before. It
sorts what it hears by the part of the script that was playing:

From `examples/jukebox/src/lib.rs`, lines 361-369:

```rust
    let peak = audio.peak();
    match stats.frame {
        6..=70 => heard.tune = heard.tune.max(peak),
        81..=110 => heard.singles = heard.singles.max(peak),
        // The tune's last notes and the siren have died away; the music has not begun.
        117..=119 => heard.silence_between = heard.silence_between.max(peak),
        122..=200 => heard.music = heard.music.max(peak),
        _ => {}
    }
```

In frame 200 it turns those numbers into checks, and ends with one that asks for a file
that is not there while the music plays:

From `examples/jukebox/src/lib.rs`, lines 419-426:

```rust
    // A file that is not there is an answer, not a crash, and the music that is
    // playing carries on.
    t.check(
        "a missing music file is reported",
        audio.play_music("nothing.wav", true) == Err(MusicError::File)
            && audio.music_seconds().is_some(),
    );
    t.report(); // the test runner stops here; the buttons are yours from now on
```

### What it checks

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

- "The sequencer steps eight times a second" proves the tune keeps time by the clock:
  65 frames must give 8 to 12 steps, at 50 and at 60 frames a second.
- "Is heard" three times (tune, single sounds, music) proves each of the three ways
  reaches the mix, with a loudest sample over 2000.
- "A looped voice plays until it is stopped" and "with everything stopped the mix is
  silent" prove that `stop` and the end of a sound free their voices: three frames
  between the parts of the script are exactly 0.
- "The music file starts" and "moves on" prove the stream is read at the right pace: 80
  frames after it began it is between 1 and 2 seconds in.
- "The meter shows the level" proves `peak()` reaches the screen.
- "A missing music file is reported" proves a failed `play_music` is an answer and does
  not stop the music that plays.

### Ideas to change

More changes to this example are in the tables of [sound effects](../audio.md#sound-effects) and
of [music from a file](#music-from-a-file).

| Change | What happens |
|---|---|
| `b"4-67-6-4-2-46-7-"` to `b"0123456776543210"` | The melody is the scale up and down. All 11 checks still pass: they ask whether the tune is heard, not which notes (`sequence`) |
| `desk.chirp = Some((voice, pitch + 60));` to `pitch + 200` | The chirp shoots up and is over sooner: a higher pitch plays the recording faster (`Mixer::set_pitch` in `crates/ps2-audio/src/mixer.rs`) |
| `intent.volume_step * 25` to `* 125` | Two presses of d-pad down (arrow down) take the music from 200 to silence |
| `const METER: f32 = 400.0;` to `200.0` | The bar and its slot are half as long; all 11 checks still pass, because the meter's check uses `METER` |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 152 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 142 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/drift.wav` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 129; `Sound` at line 132; `SoundId` at line 62; `Voice` at line 86 |
| [Music from a file](music.md) | `.play_music` at `src/lib.rs` line 262; `.stop_music` at line 266; `MusicError` at line 90 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 115 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 181 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 181; `GamepadButton` at line 201 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 183 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 376 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`MusicError`](../reference.md#musicerror),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Text`](../reference.md#text), [`Voice`](../reference.md#voice). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/jukebox/assets/`, made by `make-music.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

### Console status

Passed on a real PlayStation 2. Its files are `examples/jukebox/src/lib.rs`,
`make-music.py` and `assets/drift.wav`. [The examples' gallery](../gallery.md) runs it in a
web page, with its code beside it.
