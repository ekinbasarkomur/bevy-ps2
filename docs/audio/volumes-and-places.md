# Volumes, fades and sounds placed in the world

Once sounds and music play, a game wants to balance them: a slider for music and one
for effects, a tune that fades into the next, a waterfall that is louder near it and
comes from its side. This page covers volume groups, fades and crossfades, sounds placed
in the world, and the `echoes` example.

## Volume groups, fades and crossfades

An options menu has a slider for the music, one for the effects, often one for speech,
and a master over all. A sound that stops dead clicks, and music that is cut off is
noticed. This part is about turning sound up and down: by group, over time, and from one
piece of music to the next. All of it is part of the [`Audio`](../reference.md#audio)
resource; nothing has to be switched on.

### Volume controls: master, music, effects, voice

Every sound belongs to a *group*: `Group::Effects`, `Group::Music` or `Group::Voice`
(speech). Each group has a volume control, and there is a master over all three. A
control is a number from 0 (silent) to 255 (full), the same units as a sound's own
volume. The four controls together are a [`Volumes`](../reference.md#volumes): four plain
numbers.

Do nothing, and every sound is an effect, the music stream is in the music group, and
all four controls are at full. The menu of `examples/echoes` changes one control at a
time:

From `examples/echoes/src/lib.rs`, lines 239-249:

```rust
    if intent.change != 0 {
        let mut volumes = audio.volumes();
        let control = match desk.line {
            0 => &mut volumes.master,
            1 => &mut volumes.music,
            2 => &mut volumes.effects,
            _ => &mut volumes.voice,
        };
        *control = (*control as i32 + intent.change * STEP).clamp(0, 255) as u8;
        audio.set_volumes(volumes);
    }
```

`audio.volumes()` reads the controls, `audio.set_volumes(volumes)` sets them. The change
is heard from this frame on, by sounds that are already playing too.

A sound comes out at **its own volume × its group's control × the master**, each as a
fraction of 255. With all at full, which is how a game starts, every sample is exactly
what it would be without the controls.

To put a sound in another group, start it with `play_with` and a
[`Playback`](../reference.md#playback) that names the group. `examples/gleamway` plays a
short tone as a line of speech when its text box opens:

From `examples/gleamway/src/lib.rs`, lines 786-793:

```rust
    // A voice, in the voice group: its own slider in the options.
    audio.play_with(
        sounds.speak,
        Playback {
            group: Group::Voice,
            ..Default::default()
        },
    );
```

A tune sequenced in code is music too: give its notes `group: Group::Music` and the
music control applies to them.

**Keeping the settings.** The engine does not save the controls. A game writes its
settings into its save ([Saves](../saves.md)) and sets the controls from them at start-up.
`gleamway` keeps three sliders of 0 to 10 and turns them into a `Volumes`:

From `examples/gleamway/src/lib.rs`, lines 152-163:

```rust
impl Settings {
    /// The mixer's controls for these settings: 0 to 10 becomes 0 to 255.
    fn volumes(&self) -> Volumes {
        let full = |steps: u8| (steps as u32 * 255 / 10) as u8;
        Volumes {
            master: 255,
            music: full(self.music),
            effects: full(self.effects),
            voice: full(self.voice),
        }
    }
}
```

### Fading a sound in and out

A looped sound that is stopped dead clicks, because the speaker's cone is thrown from
the middle of a wave to rest. Let it die away instead. The hum of `echoes` rises over a
tenth of a second and dies away over three tenths:

From `examples/echoes/src/lib.rs`, lines 264-277:

```rust
    if intent.toggle_hum {
        match desk.hum.take().filter(|hum| audio.is_playing(*hum)) {
            Some(hum) => audio.fade_out(hum, 300),
            None => {
                let rising = Playback {
                    volume: 200,
                    looped: true,
                    fade_in: 100,
                    ..Playback::default()
                };
                desk.hum = audio.play_with(sounds.hum, rising);
            }
        }
    }
```

- `fade_in: 100` in the `Playback` starts the sound at silence and brings it to its
  volume in 100 milliseconds.
- `fade_out(voice, millis)` lets it fall to silence, then stops it and frees its voice.
  `is_playing(voice)` is true until the fade has ended.
- The time is the time from full. A sound that is faded out part of the way into its
  fade in is gone that much sooner. `fade_out(voice, 0)` is a plain `stop`.
- `fade_in(voice, millis)` on a sound that is already playing drops it to silence first
  and then lets it rise.

A fade moves the level a little with every sample, not once a frame, so it is smooth
however long a frame takes.

### Everything `Playback` says

`play_with(sound, Playback { .. })` is the full form of `play`. Name the fields that
differ and end with `..Default::default()`:

| Field | What it is | Default |
|---|---|---|
| `volume` | 0 to 255 | 255 |
| `looped` | Repeats until stopped | `false` |
| `group` | The volume control it obeys | `Group::Effects` |
| `pan` | −127 (left speaker only) to 127 (right only); see [One speaker or two](#one-speaker-or-two) | 0 |
| `priority` | When all eight voices are busy, a new sound may only take the place of a sound whose priority is not higher than its own: the lowest first, the oldest among equals. A looping sound still never gives way | 0 |
| `fade_in` | Milliseconds to rise from silence | 0 |

Give a line of speech `priority: 1` and effects, which have 0, cannot cut it off. No
example sets `pan` or `priority`; one row of the "Try changing" table of
[sound effects](../audio.md#sound-effects) was run with a priority.

### Crossfading music

To change the music without a cut, let the old piece fade out while the new one fades
in. `echoes` swaps its two tunes this way, and lets the music die away at the end:

From `examples/echoes/src/lib.rs`, lines 250-262:

```rust
    // The other tune fades in over 0.4 s while the one playing fades out.
    if intent.swap_tune {
        let next = desk.tune.map_or(0, |tune| 1 - tune);
        let started = audio.crossfade_music(TUNES[next], true, 400);
        if started.is_ok() {
            desk.tune = Some(next);
        }
        desk.started[next] = Some(started);
    }
    if intent.fade_music {
        audio.fade_out_music(200);
        desk.tune = None;
    }
```

- `crossfade_music(name, repeat, millis)` is `play_music` with a fade. With no music
  playing it is simply a fade in. If the file cannot be played it gives the same errors
  as `play_music`, and the old music is left alone.
- `fade_out_music(millis)` lets the music die away and then closes its file.
- `music_fading()` is true while a piece is still on its way out.
- From the moment a crossfade starts, `music_seconds()` and `set_music_volume` speak of
  the *new* piece. After `fade_out_music`, `music_seconds()` is `None` at once, though
  the music is heard a little longer.
- At most two pieces play. A crossfade started during another ends the piece that was
  already on its way out.

A game with a tune per place wants "this tune, unless it is already playing".
`gleamway` wraps that in a small function:

From `examples/gleamway/src/lib.rs`, lines 442-451:

```rust
/// Starts `tune` unless it is the one playing: it fades in while the other fades out.
fn play_tune(tune: usize, playing: &mut Tune, audio: &mut Audio) {
    if playing.0 != Some(tune)
        && audio
            .crossfade_music(PLACES[tune].tune, true, CROSSFADE)
            .is_ok()
    {
        playing.0 = Some(tune);
    }
}
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Volumes { master, music, effects, voice }` | 255 each (`Volumes::FULL`) | The controls, 0 (silent) to 255 (full) |
| `volumes()`, `set_volumes(Volumes)` | | Read and set the controls |
| `play_with(sound, Playback { .. })` | | Starts a sound with everything said: see [the table above](#everything-playback-says) |
| `fade_out(voice, millis)` | | Dies away, then frees its voice; 0 stops at once |
| `fade_in(voice, millis)` | | Rises from silence; 0 does nothing |
| `crossfade_music(name, repeat, millis)` | | New music fades in while the old fades out |
| `fade_out_music(millis)`, `music_fading()` | | Lets the music die away; true while a piece is on its way out |

### Try changing

All in `examples/echoes` (`./x pc echoes --test`, 18 checks). Its script presses the
menu's buttons at fixed frames, so the checks notice each of these. The checks' column
was run; what you hear follows from the code.

| Change | What you hear | What the checks report |
|---|---|---|
| `const STEP: i32 = 32;` to `64` | A press of left or right moves a control twice as far: four presses now silence the music instead of halving it | "the music control at half halves the music" fails: the level is 0, not 5,975. The effects part still passes, because eight presses reach 0 and full either way |
| `audio.crossfade_music(TUNES[next], true, 400)` to `audio.play_music(TUNES[next], true)` | The tunes start at full and change with a cut | "music fades in" and "a crossfade plays both tunes and is never silent" fail: the level two frames in is 12,000, not 1,175 |
| the same line, `400` to `2000` | A slow change: for two seconds both tunes are heard | Three fail: "music fades in", "the music control at half halves the music" and "after the crossfade only the new tune plays": the script moves on before the fades are over |
| `fade_in: 100,` to `fade_in: 0,` | The hum starts at full at once | "a sound fades in" fails: two frames in, the hum is already at its full 16,124 |
| `audio.fade_out(hum, 300)` to `audio.stop(hum)` | The hum stops dead, with a click | "a looped sound fades out and frees its voice" fails: three frames after the button there is nothing left to hear |
| add `group: Group::Music,` to the hum's `Playback` | The hum obeys the music control: the effects control no longer silences it | "the effects control at zero silences it while it plays on" fails: the hum is still at 16,124 |
| `audio.fade_out_music(200);` to `audio.stop_music();` | The music is cut off instead of dying away | Not run. Nothing in `checks` can tell a cut from a quick fade: it looks at the mix 14 frames later, when both are silent |

### Common mistakes

- **The music control does nothing to a tune made in code**: its notes are effects
  unless they are started with `group: Group::Music`.
- **A control at 128 is not "half as loud" to the ear**: the controls scale the samples
  in a straight line, and hearing does not work in a straight line. A slider that feels
  even needs its own curve from steps to 0 to 255.
- **The settings are back at full after a restart**: the engine keeps nothing. Write
  them into the save and call `set_volumes` at start-up, as `gleamway` does.
- **`fade_in` on a playing sound makes a gap**: it starts from silence. To *raise* a
  sound that is playing use `set_volume`.
- **After `fade_out` the `Voice` is kept and used again**: once the fade has ended the
  voice is free, and the calls do nothing. Ask `is_playing`, or drop the voice as
  `echoes` does with `desk.hum.take()`.
- **A crossfade on every frame**: each call opens the file again and starts the new
  piece from its beginning. Remember which piece plays, as `play_tune` does.

### Used in

Every example in which `.set_volumes`, `Group`, `Playback`, `.fade_out` or
`.fade_out_music` is found (looked for by `tools/doc-page.py index` in every example's
code, asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](#the-echoes-example) | `.set_volumes` at `examples/echoes/src/lib.rs` line 248; `Group` at line 303; `Playback` at line 268; `.fade_out` at line 266; `.fade_out_music` at line 260 | A menu of the four controls; a hum that fades in and out; music that fades out; a ping in the voice group |
| [`gleamway`](../examples/gleamway.md) | `.set_volumes` at `examples/gleamway/src/lib.rs` line 418; `Group` at line 634; `Playback` at line 647 | Sliders in an options menu, kept in the save; a sample of each group played when its slider moves; speech in the voice group |

### What it costs

- Console status: **run on a real PlayStation 2** (the checks of `echoes`); nobody has
  listened to it there yet.
- The controls cost nothing while a sound plays: they are folded into each voice's
  volume once per frame.
- A fade costs one more multiplication per sample, for the fading voice only and only
  while it fades.
- During a crossfade **two files are read every frame instead of one** (960 bytes each
  on a PAL console), and the reading is what music costs: `examples/music` takes 3.9 ms
  of work a frame on a console with one file read over the network link. Expect about
  twice the reading for the length of the fade; that has not been measured on a
  console. Keep crossfades short on a slow medium, and do not start one in a frame that
  is already full.
- The longest fade is ten minutes; a longer time asked for is taken as ten minutes.

## Sounds placed in the world

A waterfall should be heard when the player comes near, louder with every step, and
from the left when it is on the left. Working that out by hand means setting a volume
and a side for every such sound every frame. A
[`SoundEmitter`](../reference.md#soundemitter) does it for you: put it on an entity, and
the engine sets the sound's volume and side from where the entity is.

Its work is a job that is added to the frame when the first emitter appears. A game
without emitters has no code for them and is mixed for one speaker, as before.

### An emitter

`examples/echoes` has a small square that circles the middle of the screen and buzzes:

From `examples/echoes/src/lib.rs`, lines 279-290:

```rust
    if intent.spawn_circling {
        let entity = commands.spawn((
            Circling::default(),
            SoundEmitter::looped(sounds.buzz, RANGE),
            Quad {
                size: Vec2::splat(12.0),
                color: Color(255, 200, 90),
            },
            Transform::from_xyz(RADIUS, 0.0, 1.0),
        ));
        desk.circling = Some(entity.id());
    }
```

That is all of it. `SoundEmitter::looped(sound, range)` is a sound that repeats, heard
within `range` units of its entity. Nothing plays it and nothing updates it: the game
only moves the entity (the system `circle` changes its `Transform`), and the buzz moves
with it. In a 3D game it is the same line on a model, as on the humming stone of
`examples/gleamway`:

From `examples/gleamway/src/world.rs`, lines 458-466:

```rust
        commands.spawn((
            Mesh3d::new(kept.stone, white).textured(kept.stone_picture),
            SoundEmitter::looped(sounds.hum, HUM_RANGE).with_volume(220),
            Tween::scale(Vec3::ONE, Vec3::splat(1.08), 0.5)
                .ease(Ease::QuadraticInOut)
                .repeat(Repeat::PingPong),
            Transform::from_translation(STONE_AT),
            ChildOf(root),
        ));
```

For something that happens once at a place, an explosion or a door, use
`SoundEmitter::new(sound, range)`: it plays once from the moment it is added.

From `examples/echoes/src/lib.rs`, lines 301-306:

```rust
    if intent.ping {
        // Played once, in the voice group, from the listener's left.
        let once = SoundEmitter::new(sounds.ping, RANGE).with_group(Group::Voice);
        let entity = commands.spawn((once, Transform::from_xyz(-RADIUS, 0.0, 0.0)));
        desk.pinging = Some(entity.id());
    }
```

`emitter.finished()` says when such a sound is over. The entity is not despawned for
you.

### Who listens

Distance and side are measured from the *listener*. The engine takes the first that
exists of:

1. an entity with the marker [`SoundListener`](../reference.md#soundlistener);
2. the first `Camera3d`: so a 3D game needs nothing;
3. the point (0, 0, 0) of the world. In a 2D game that does not scroll, that is the
   middle of the screen.

Mark an entity when the camera is not where the ears should be. `gleamway` has a camera
high above its character, and listens from the character:

From `examples/gleamway/src/world.rs`, lines 337-344:

```rust
                .spawn((
                    Player,
                    Session,
                    Character::default(),
                    // The wait between two footsteps.
                    Cooldown::new(0.3),
                    // Sounds in the world are heard from where the character stands.
                    SoundListener,
```

A 2D game that scrolls (see [2D](../2d.md)) should mark its player too: the third rule
does not follow the scrolling.

### How it is heard

```text
 volume
  255 |*                              the emitter's `volume`, right at the listener
      |   *
  127 |       *                       half the range away: half the volume
      |           *
    0 +---------------*-----------    at `range` and beyond: silent
      0     range/2   range   distance

            ahead (or above, below, behind): both speakers alike
                        |
   left speaker  <--  listener  -->  right speaker     (+x of the listener's Transform)
```

- **Loudness** falls in a straight line from the emitter's `volume` right at the
  listener to nothing at `range`. The distance is measured in all three directions, the
  `z` of a 2D game included.
- **Side**: a sound to the listener's right (the +x of its `Transform`, so the right of
  the screen for a camera) comes from the right speaker. Straight ahead, behind, above
  and below sound alike: in the middle. In between, the far speaker is quieter.
- Within a tenth of the range the side eases to the middle, so a sound passing through
  the listener does not jump from ear to ear.
- A **looped** emitter holds one of the eight voices while it is in range and gives it
  back beyond. It starts from the beginning when it comes back into range. Twenty
  torches in a level take voices only for the ones in earshot, but more than eight in
  earshot at once will not all play.
- One that is **not looped** plays once from when it is added, in range or not, and
  holds a voice for that long. If no voice is free at that moment it does not play at
  all, and `finished()` is true.
- Removing the component or despawning the entity stops the sound, over 20
  milliseconds so that it does not click.
- `emitter.voice()` is the voice it plays on now, for `set_pitch`. The volume and the
  side are the engine's: to make it louder or reach farther, change `emitter.volume`
  or `emitter.range`, and move the entity to move the sound.
- `stop_all()` silences a looped emitter for one frame only: it takes a voice again in
  the next.

The numbers of `echoes` show the rule. Its buzz is a tone that peaks at 20,559, heard
from 150 units with a range of 300, so at half volume (127 of 255):

| Where the sound is | Left speaker | Right speaker |
|---|---|---|
| To the right | 0 | 10,239 |
| Half way between right and straight ahead | 2,983 | 10,239 |
| Straight ahead | 10,239 | 10,239 |
| To the left | 10,239 | 0 |

![The yellow square to the right of the white one; only the right bar is filled](../images/audio/echoes-right.png)
*`echoes`, the sound to the right: the right speaker's bar only.*

![The yellow square above the white one; both bars are filled alike](../images/audio/echoes-above.png)
*A quarter turn later the sound is straight ahead: both bars alike.*

### One speaker or two

The mixer makes one stream, for one speaker, for as long as nothing asks for more. A
sound is *off the middle* when it is started with a `pan` in its `Playback`, moved with
`set_pan(voice, pan)`, or belongs to an emitter that is to one side. `pan` runs from
−127 (left speaker only) through 0 (the middle) to 127 (right only).

In the middle a sound has its volume in both speakers. Towards one side the far speaker
falls away in a straight line and the near one stays as it is. So a sound in the middle
is exactly as loud as it always was, and a sound hard to one side is a little quieter in
total than one in the middle.

Each frame the engine looks at the playing voices. **If none is off the middle, the
frame is mixed for one speaker, with the same code and the same samples as before
panning existed** (a unit test of the mixer holds it to that, sample for sample).
Otherwise the frame is mixed for two. `audio.levels()` gives the loudest sample of each
side, and `audio.peak()` the louder of the two.

No example calls `set_pan` itself; the emitters of `echoes` and `gleamway` do it through
the engine.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SoundEmitter::new(sound, range)` | | Plays once from when it is added |
| `SoundEmitter::looped(sound, range)` | | Repeats while the entity has it and is in range |
| `range` | | The distance at which it is no longer heard, in the world's units |
| `.with_volume(v)`, `volume` | 255 | How loud right at the listener, 0 to 255 |
| `.with_group(g)`, `group` | `Group::Effects` | The volume control it obeys |
| `voice()`, `finished()` | | The voice it plays on now; whether a sound that is not looped is over |
| [`SoundListener`](../reference.md#soundlistener) | the first `Camera3d` | Who hears; with neither, the world's point (0, 0, 0) |
| `Audio::set_pan(voice, pan)` | 0 | By hand: −127 left speaker only, 127 right only |
| `Audio::levels()` | | The loudest sample of the left and of the right speaker in the last frame |

An emitter needs a `Transform`, and gets one at (0, 0, 0) if it is spawned without.

### Try changing

All in `examples/echoes` (`./x pc echoes --test`, 18 checks). The numbers are the
(left, right) levels the example prints before its checks; they and the checks' column
were run.

| Change | What you hear | What the checks report |
|---|---|---|
| `const RANGE: f32 = 300.0;` to `150.0` | No buzz at all: the square circles exactly at the edge of its range | Six fail: the four speaker checks (every level is 0), "out of range a looped emitter gives its voice back, and takes one again", and "an emitter that is not looped plays once" (the ping is at the edge of its range too) |
| `const RANGE: f32 = 300.0;` to `600.0` | The buzz is louder: a quarter of the range away, three quarters of the volume | The four speaker checks fail: the levels are 15,399 where they expect 10,239 |
| `SoundEmitter::looped(sounds.buzz, RANGE)` to `SoundEmitter::new(sounds.buzz, RANGE)` | The buzz lasts one second, a little over half a turn, and is not heard again | "out of range a looped emitter gives its voice back, and takes one again" fails; the four speaker checks pass, because the sound lasts until it has been to the left |
| `.with_volume(128)` added to the same emitter | The buzz at half its loudness on every side | Not run. `emit` in `crates/bevy_ps2/src/audio.rs` halves the volume again, to 64 of 255, so the levels are near 5,160 and the four speaker checks, which expect 10,239, fail |
| delete the line `SoundListener,` | No difference: with no listener and no 3D camera the point (0, 0, 0) listens, and that is where the white square is | all 18 checks still pass, with the same levels |
| the listener's `Transform::from_xyz(0.0, 0.0, 0.0)` to `Transform::from_rotation(bevy_math::Quat::from_rotation_z(core::f32::consts::PI))` | Left and right change places: the listener has turned its back, and its +x now points to the left of the screen | Four fail: right, left, "in between, the far speaker is quieter", and the ping. The levels are mirrored: to the right (10239, 0), to the left (0, 10239). Straight ahead still passes |
| the ping's `Transform::from_xyz(-RADIUS, 0.0, 0.0)` to `(-10.0, 0.0, 0.0)` | The ping is close: nearly full volume, and nearly in the middle, because within a tenth of the range the side eases off | "an emitter that is not looped plays once" fails: it expects the right speaker to be silent, and the ping is at (24791, 16527) |

### Common mistakes

- **An emitter is never heard**: it is `range` or more away from the listener. Check
  who listens: with a `Camera3d` far above the scene, distances are measured from up
  there.
- **Left and right are swapped**: the listener faces the other way. Its +x is the right
  speaker.
- **In a 2D game a sound is quieter than expected**: `z` counts as distance. Keep the
  emitter's and the listener's `z` close, or allow for it in the range.
- **A sound that plays once holds a voice for nothing**: an emitter that is not looped
  plays even out of range. Spawn it only when it could be heard.
- **Entities of one-shot sounds pile up**: nothing despawns them. Despawn when
  `finished()` is true.
- **`set_volume` or `set_pan` on an emitter's voice has no effect**: the engine sets
  both again every frame. Change the emitter's fields.
- **Some of many looped emitters are silent**: more than eight sounds in earshot. A
  looped emitter that finds no free voice tries again every frame.

### Used in

Every example in which `SoundEmitter` or `SoundListener` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`echoes`](#the-echoes-example) | `SoundEmitter` at `examples/echoes/src/lib.rs` line 282; `SoundListener` at line 142 | A looped buzz that circles the listener, with the two speakers' levels as bars; a ping played once from the left |
| [`gleamway`](../examples/gleamway.md) | `SoundEmitter` at `examples/gleamway/src/world.rs` line 460; `SoundListener` at line 344 | A humming stone and a humming beacon, heard from where the character stands, not from the camera |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `SoundEmitter` at `examples/reactions/src/lib.rs` line 425 | The pop of a crate, heard from where it stood |

### What it costs

- Console status: **run on a real PlayStation 2** (the 18 checks of `echoes`, which look
  at what is mixed); nobody has listened to it there yet. The driver is opened with one
  channel and asked for two at the first frame mixed for two speakers; whether that
  change is heard (a blip is expected, once) is not known.
- Per emitter and frame: a subtraction, a rotation, a square root and a few
  multiplications, then two calls that set numbers on its voice. Nothing is allocated.
- A looped emitter holds one of the eight voices while in range.
- Only left and right: ahead, behind, above and below sound alike.
- Mixing, per voice and per sample, on the console's 300 MHz CPU:

| | Work per sample |
|---|---|
| One speaker (a game that pans nothing): unchanged | 1 sample read, 1 multiply and 1 divide by a constant for the volume, 1 add with limiting into the mix |
| Two speakers, a sound in the middle | the same, and a second add with limiting |
| Two speakers, a sound to one side | 2 multiplies, 2 divides, 2 adds with limiting |
| A sound that is fading, either way | 1 more multiply and shift per speaker, and the fade's own step |

So a frame for two speakers costs between a third more and twice the mixing of a frame
for one, only in frames with a panned sound; the music is read once either way. On top
of that the console's driver is sent twice the bytes for such a frame. None of this has
been timed on a console yet.

## The `echoes` example

### What it shows

Sound with controls, in one screen: the four volume controls as a menu, a hum that
fades in and out, two tunes that change places with a crossfade, and a sound that
circles the listener. Two bars at the bottom show the loudness of the left and of the
right speaker, so that what the ears should hear can also be seen.

![The word ECHOES, a menu of four volume controls at 255, a white square in the middle and two green bars of equal length](../images/examples/echoes.png)
*`echoes` while its script plays the hum: the menu at the top left, the listener in the
middle, the two speakers' bars below. Nothing is off the middle, so the bars are equal.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc echoes --run` |
| In a browser | `./x web echoes --run` |
| On a console | `./x ps2 echoes --release --run` |
| Its checks | `./x pc echoes --test`, `./x web echoes --test`, `./x ps2 echoes --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| D-pad up and down | arrow keys | Picks a volume control: master, music, effects, voice |
| D-pad left and right | arrow keys | Changes it, 32 a press |
| ✕ | Space | The other tune, with a crossfade |
| □ | C | The hum, on and off, with its fades |

On a console and in a test a script plays the first 330 frames and goes through all of
it; then the buttons are yours, with a tune playing and the sound circling. In the PC's
window and on the web page there is no script: the tune and the circling sound start at
once. F1 (or "Play by itself" on the page) starts it with the script.

### Its assets

Two files in `examples/echoes/assets/`, `day.wav` and `night.wav`: two seconds each,
94 KB each, written by `make-tunes.py`. They are plain sine notes at one steady loudness
each, so that a check can tell from the level of the mix which tune is playing and how
far a fade has come:

From `examples/echoes/make-tunes.py`, lines 17-21:

```python
# Semitones above 220 Hz, one per note; two seconds each.
TUNES = {
    "day": (12000, [12, 16, 19, 16, 14, 17, 21, 17]),
    "night": (6000, [0, 3, 7, 3, -2, 2, 5, 2]),
}
```

The first number is the loudness (of 32,767), the list the notes. Change them and run
`python3 examples/echoes/make-tunes.py`; the checks that compare with 12,000 and 6,000
will then need the new numbers.

### A tour of the source

From `examples/echoes/src/lib.rs`, lines 109-120:

```rust
fn main() {
    println!("echoes");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(16, 28, 34)))
        .init_resource::<Desk>()
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, desk, circle, show).chain())
        .add_systems(First, checks)
        .run();
}
```

The shape is that of [`jukebox`](music.md#the-jukebox-example): `control` turns the buttons or
a script into an `Intent`, `desk` acts on it, `show` draws, and `checks` listens at the
start of every frame.

**`setup`** makes three tones (a hum, a buzz, a ping), the menu's four lines of text,
the bars, and the listener:

From `examples/echoes/src/lib.rs`, lines 139-148:

```rust
    // The listener, in the middle. (Without one the first 3D camera listens, and in a
    // game without either, as here, the middle of the screen: this marks it anyway.)
    commands.spawn((
        SoundListener,
        Quad {
            size: Vec2::splat(18.0),
            color: Color(240, 250, 250),
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
```

**`control`** holds the script. It is a list of frames, in the order of this chapter:
music, then the hum, then the sound in the world.

From `examples/echoes/src/lib.rs`, lines 184-203:

```rust
        match frame {
            2 | 70 => intent.swap_tune = true,
            45 => intent.line = 1, // to MUSIC
            46..=49 => intent.change = -1,
            62..=65 => intent.change = 1,
            112 => intent.fade_music = true,
            // The hum: fades in, is muted and restored from the menu, fades out.
            132 | 175 => intent.toggle_hum = true,
            150 => intent.line = 1, // to EFFECTS
            151..=158 => intent.change = -1,
            164..=171 => intent.change = 1,
            // A sound goes once round the listener, then far away and back, and is removed.
            210 => intent.spawn_circling = true,
            295 => intent.away = Some(true),
            300 => intent.away = Some(false),
            305 => intent.despawn_circling = true,
            // A single ping, to the left.
            312 => intent.ping = true,
            _ => {}
        }
```

**`desk`** is where the features of this chapter are used, and each part of it is
quoted above: [the menu](#volume-controls-master-music-effects-voice),
[the crossfade](#crossfading-music), [the hum](#fading-a-sound-in-and-out), and
[the two emitters](#an-emitter).

**`circle`** moves the buzzing square round the listener, a step a frame, and knows
nothing of sound. Its "away" puts the square 1000 units to the right, far out of its
range of 300: that is how the script tests that a looped emitter gives its voice back.

**`show`** writes the menu and sizes the two bars from `audio.levels()`, as the meter
of `jukebox` is sized from `peak()`.

**`checks`** notes, frame by frame, what the mix was in each part of the script, and
where the circling sound stood when its levels were taken:

From `examples/echoes/src/lib.rs`, lines 446-456:

```rust
            Some(circling) if !circling.away && emitter.voice().is_some() => {
                if x > RADIUS - 1.0 {
                    heard.right = levels;
                } else if x < 1.0 - RADIUS {
                    heard.left = levels;
                } else if x.abs() < 0.5 && y > 0.0 {
                    heard.ahead = levels;
                } else if (x - RADIUS * 0.707).abs() < 2.0 && y > 0.0 {
                    heard.diagonal = levels;
                }
            }
```

In frame 330 it compares them with what the rules of this chapter say they must be,
within a tenth:

From `examples/echoes/src/lib.rs`, lines 535-539:

```rust
    // Half the range away, the sound is at half volume: 20,559 × 127 / 255.
    t.check(
        "a sound to the right is in the right speaker only",
        h.right.0 == 0 && about(h.right.1, 10_239),
    );
```

Before the checks it prints three lines of levels. On a PC they are:

```text
music: rising 1175, day 11999, halved 5975, crossing 9704, night 5999 at Some(0.6) s, after 0
hum: rising 6422, full 16124, muted 0, fading 13971, after 0
circling (left, right): to the right (0, 10239), above right (2983, 10239), ahead (10239, 10239), to the left (10239, 0); ping (12799, 0)
```

### What it checks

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

- The two after the first prove a crossfade with no music playing is a fade in: the
  level two frames in is low, and later it is the tune's own 12,000.
- "The music control at half" proves a control scales its group: 12,000 × 127 / 255.
- The two crossfade checks prove both files play during the fade (the level never
  drops under 4,000), and that afterwards only the new tune is left and
  `music_seconds()` speaks of it.
- "Fades out to silence and is gone" proves `fade_out_music` ends in exact silence and
  closes the music.
- The four hum checks prove a fade in, a control at zero that silences a sound *without
  stopping it*, the menu's way back to full, and a fade out that frees the voice
  (`playing()` is 0).
- The four speaker checks prove the side and the distance: the numbers in the table
  under [How it is heard](#how-it-is-heard).
- The last three prove the life of an emitter: a voice given back out of range and
  taken again, silence once the entity is despawned, and a sound that plays once and is
  then `finished()`.

All of them read the mix, not the speakers. That the two channels reach a console's
sound chip the right way round has to be heard there, and has not been yet.

### Ideas to change

The two [Try changing](#volume-groups-fades-and-crossfades) tables above (volume groups,
and [sounds in the world](#sounds-placed-in-the-world)) hold fourteen changes to this
example. Four more:

| Change | What happens |
|---|---|
| `const ROUND: f32 = 80.0;` to `240.0` | The sound takes three times as long to go round. In the 85 frames the script gives it, it gets a third of the way round and never reaches the left: "a sound to the left is in the left speaker only" fails, and so does "a sound to the right is in the right speaker only", which now takes its levels a step past the right, where the left speaker is at 80 and not 0 |
| `const RADIUS: f32 = 150.0;` to `30.0` | The square circles close to the listener, at the edge of the tenth of the range in which the side eases off: loud (nine tenths of the volume) and still fully to one side when it is beside the listener (`emit` in `crates/bevy_ps2/src/audio.rs`) |
| `Sound::tone(330, 1000, 160)` to `Sound::noise(1000, 160)` for the buzz | A hiss that dies away and starts over every second goes round instead of a tone; the side is easier to hear with noise |
| `(12000, [12, 16, 19, 16, 14, 17, 21, 17])` to `(3000, ...)` in `make-tunes.py`, then run the script | The first tune is a quarter as loud. "music fades in" and "the music control at half halves the music" fail: they compare with 12,000 (`checks`) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 143 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 129 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/day.wav` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 122; `Sound` at line 124; `SoundId` at line 58; `Voice` at line 70 |
| [Music from a file](music.md) | `.crossfade_music` at `src/lib.rs` line 253; `MusicError` at line 75 |
| [Volume groups, fades and crossfades](#volume-groups-fades-and-crossfades) | `.set_volumes` at `src/lib.rs` line 248; `Group` at line 303; `Playback` at line 268; `.fade_out` at line 266; `.fade_out_music` at line 260 |
| [Sounds placed in the world](#sounds-placed-in-the-world) | `SoundEmitter` at `src/lib.rs` line 282; `SoundListener` at line 142 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 178 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 178; `GamepadButton` at line 220 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 181 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 299 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 483 |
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

### Console status

Its 18 checks passed on a real PlayStation 2 on 27 December 2026, with 2.2 ms of work in a
frame that plays music and a panned voice. The checks look at what is mixed; nobody has
listened to it there yet. Its files are `examples/echoes/src/lib.rs`, `make-tunes.py`
and the two tunes in `assets/`. [The examples' gallery](../gallery.md) runs it in a web
page, with its code beside it.
