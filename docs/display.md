# Display options: PAL or NTSC, the clock, wide screen

A television shows either 50 pictures a second (the PAL standard, used in Europe) or 60
(NTSC, used in America and Japan), and it is either the old 4:3 shape or a wide 16:9
one. A game can decide three things about this: which TV standard it puts out, what its
clock follows, and whether the picture is drawn for a wide TV. This chapter is about
those three choices and what each one changes in a game.

![A red square in the middle, a gold disc top left, a small green bar below, and the line PAL 50 HZ 4:3 FRAME CLOCK](images/display/standard.png)
*`examples/display` in its first second: a PAL picture, the 4:3 shape, and a clock that
steps one TV frame per update. The green bar slides to the right.*

```sh
./x pc display --run      # or: ./x web display --run, ./x pc display --test
```

> **Passed on a console** on 27 December 2026, at 50 Hz (`examples/display`, 16 checks, the
> same pictures as on a PC). Nobody has watched it on a TV: what to look for is in
> `console-todo/display.md`. What this chapter says about a real television (which TVs show
> which standard, what a late frame does) is from reading the code and from how the console is
> known to work, and is marked so where it appears.

A game that decides nothing keeps what it had: the console's own standard, a clock
that tells real time, a 4:3 picture. Nothing is added to its frame.

In this chapter:

- [Display options: PAL, NTSC and 16:9](#display-options-pal-ntsc-and-169): one
  resource inserted before the screen opens; the TV standard; a wide screen.
- [A clock that steps one TV frame](#a-clock-that-steps-one-tv-frame): the same run
  every time, on every machine.
- [The `display` example](#the-display-example), which uses and checks all three.
- [What is not here](#what-is-not-here).

## Display options: PAL, NTSC and 16:9

**Why:** the player's TV is not yours to choose. A European console puts out 50
pictures a second and 512 lines; an American one 60 and 448. A wide TV stretches
whatever it is given. A game that knows these things can run at the right speed on
both standards, offer the "60 Hz" and "wide screen" lines that games of the time had in
their options, and keep a ball round.

| Want | Set | Default |
|---|---|---|
| 50 Hz or 60 Hz whatever the console is | `region: Some(Region::Pal)` or `Some(Region::Ntsc)` | `None`: the console's own |
| The same run every time; one step per TV frame | `clock: Clock::Frame` | `Clock::Real` |
| A picture for a wide TV | `aspect: Aspect::Wide`, or `display.set_aspect(Aspect::Wide)` later | `Aspect::Standard` |

### Say what you want before the screen opens

The plugin opens the screen, so the settings go in first. They are one resource,
[`DisplaySettings`](reference.md#displaysettings), with three fields; name the ones you
want and leave the rest to `..Default::default()`:

From `examples/display/src/lib.rs`, lines 79-85:

```rust
    App::new()
        // Before the plugin: it opens the screen.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
```

The other two fields are `region` (`None`, `Some(Region::Pal)` or `Some(Region::Ntsc)`)
and `aspect` (`Aspect::Standard` or `Aspect::Wide`). `Ps2Plugin` reads the resource
once, while it is being added, and opens the screen with it.

Inserted after the plugin, the settings do nothing, and the program says so when it
starts:

```text
DisplaySettings was inserted after Ps2Plugin: too late, the screen is open. Insert it first
```

What the screen then is can be read from [`Display`](reference.md#display) at any time.
The example writes all of it into one line of text:

From `examples/display/src/lib.rs`, lines 189-206:

```rust
fn describe(display: &Display) -> alloc::string::String {
    format!(
        "{} {} HZ  {}  {} CLOCK",
        match display.screen.region {
            Region::Pal => "PAL",
            Region::Ntsc => "NTSC",
        },
        display.hz(),
        match display.aspect() {
            Aspect::Standard => "4:3",
            Aspect::Wide => "16:9",
        },
        match display.clock() {
            Clock::Frame => "FRAME",
            Clock::Real => "REAL",
        }
    )
}
```

`display.screen.region` is the standard in use, `display.hz()` is 50 or 60,
`display.screen.height` is 512 or 448, and `display.aspect()` and `display.clock()` are
what was chosen.

### PAL or NTSC

| | Picture | Updates a second |
|---|---|---|
| `Region::Pal` | 640 x 512 | 50 |
| `Region::Ntsc` | 640 x 448 | 60 |

With `region: None` a European console puts out PAL and every other one NTSC, as
before. With `Some(...)` the game puts out that standard on any console: this is the
"60 Hz mode" many European games offered.

![The same scene on a shorter picture; the line reads NTSC 60 HZ 4:3 FRAME CLOCK](images/display/ntsc.png)
*`display` with `region: Some(Region::Ntsc)`: 448 lines instead of 512, 60 updates a
second. The cube's face is 119 pixels wide as on PAL, but 111 high instead of 127: the
3D picture is fitted to the lines there are. The disc is 2D and stays 80 by 80 pixels.*

The TV has to be able to show the standard. Most PAL TVs show a 60 Hz picture (over RGB
in colour; over composite some show it in black and white); few NTSC TVs show 50 Hz.
(This is known of televisions, not something this project has tried.) So leave it at
`None` unless the player has chosen, and a game that offers the choice should ask "can
you read this?" and go back by itself when nobody answers. The standard cannot change
while the game runs: store the player's choice (see [Saves](saves.md)) and use it at the
next start.

What a game has to do about 50 and 60:

- **Speed:** multiply by the frame's time. The example's bar moves 120 pixels a second
  on both standards because its step is longer when there are fewer steps:

  From `examples/display/src/lib.rs`, line 152:

  ```rust
      bar.translation.x += SPEED * time.delta_secs();
  ```

  A game that moves "2 pixels a frame" is a fifth faster at 60 Hz
  ([Time](time.md#the-frames-time)).
- **Height:** the picture is 512 or 448 lines. Lay 2D out from the centre or with
  [anchors](ui/hud.md#anchors-and-the-tvs-safe-area), never from fixed rows near the
  bottom. The 3D picture has the same shape on both: only the number of lines differs.
  2D is counted in pixels, and a TV's pixels are not square: by the sum the example
  uses for its cube, a shape of 80 by 80 pixels is about 7% wider than high on a PAL TV
  and about 7% higher than wide on an NTSC one.
- **Budget:** a frame is 20 ms at 50 Hz and 16.7 ms at 60 Hz. A game that only just
  holds 50 will miss frames at 60.

On a PC, `PS2_REGION=ntsc` chooses for a game that leaves the choice open; a game that
has set `region` gets what it set. On the web an open choice is PAL.

On the console the mode is set with the same kernel call as before (PS2SDK's
`SetGsCrt`, interlaced, mode 2 for NTSC or 3 for PAL, in `Screen::init_in` of
`crates/ps2-gs/src/display.rs`); only who picks the number has changed.

### A wide screen

A PS2 has no wide video mode. A wide-screen game draws into the same
[frame buffer](glossary.md#hardware) (the memory that holds the picture) and the TV,
set to 16:9 by its owner, stretches the picture sideways by a third. So that a ball is
still round then, the game draws it a quarter narrower.

The shape can be chosen at the start (`aspect: Aspect::Wide` in the settings) or changed
while the game runs, which is what a "wide screen" line in an options menu does. The
example switches after its first checks:

From `examples/display/src/lib.rs`, lines 326-329:

```rust
    if phase == 0 {
        // From the next frame on: a wide screen.
        display.set_aspect(Aspect::Wide);
        run.checks = Some(t);
```

![The cube is now a tall narrow rectangle and the disc a tall oval; the line reads PAL 50 HZ 16:9 FRAME CLOCK](images/display/wide.png)
*After `set_aspect(Aspect::Wide)`, as the frame buffer holds it: the same 640 pixels
across. The cube's face was 119 pixels wide and 127 high and is now 89 by 127; the disc
was 80 by 80 and is now 60 by 80.*

![The same picture stretched sideways: the cube is square and the disc round again](images/display/wide-on-tv.png)
*The same picture stretched to 16:9, as a wide TV does it. (Made by resizing the
picture above; it is not a photograph of a TV.)*

- **3D follows by itself.** The camera's `fov_degrees` stays the angle from top to
  bottom; at `Aspect::Wide` the camera sees a third more to the left and right.
  [`View`](reference.md#view) knows: `world_to_screen` and `screen_to_ray` stay exact.
  The shape enters the 3D maths in one place (`View`), from `display.aspect()`.
- **2D does not change.** One unit is still one pixel of the frame buffer, and the
  screen is still 640 wide: [anchors](ui/hud.md#anchors-and-the-tvs-safe-area) keep
  things in their corners and the safe area is the same. But the TV shows every pixel a
  third wider, so sprites and text look wider. That is how most wide-screen games of
  the time looked, and a HUD survives it. For what must keep its shape, multiply the
  width by `display.aspect().squeeze()` (0.75 on a wide screen, 1 otherwise). The
  example's disc is made of strips, and each strip is squeezed:

  From `examples/display/src/lib.rs`, lines 170-172:

  ```rust
      for (mut quad, strip) in &mut strips {
          quad.size.x = strip.0 * display.aspect().squeeze();
      }
  ```

  A sprite squeezed this way loses a quarter of its columns; art drawn for the wide
  picture looks better than art squeezed into it.
- **The PC's window and the web page** take the shape of the TV the game draws for:
  16:9 when the game asks for wide, and they change when `set_aspect` is called. The
  frame buffer, its checksum and `PS2_DUMP` pictures stay 640 pixels wide.
- On a PC, `PS2_ASPECT=wide` (or `standard`) overrides the game's starting choice.

The console cannot tell what the TV is set to: ask the player, and store the answer.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `region` | `None`: the console's own | `Some(Region::Pal)`: 640x512 at 50 Hz. `Some(Region::Ntsc)`: 640x448 at 60 Hz |
| `clock` | `Clock::Real` | `Clock::Frame`: see [A clock that steps one TV frame](#a-clock-that-steps-one-tv-frame) |
| `aspect` | `Aspect::Standard` | `Aspect::Wide`: the 3D camera sees a third more to the sides; 2D is unchanged |
| `display.set_aspect(Aspect)` | | The shape from the next frame on, for an options menu |
| `display.aspect().ratio()` | | Width over height of the TV's picture: 4/3 or 16/9 |
| `display.aspect().squeeze()` | | What to multiply a 2D width by to keep its shape: 0.75 on a wide screen |
| `PS2_REGION=ntsc` (PC) | PAL | Decides only when the game leaves the choice open |
| `PS2_ASPECT=wide` or `standard` (PC) | the game's | Overrides the game's starting choice |

### Try changing

All in `examples/display/src/lib.rs` (`./x pc display --test`, 16 checks on a PAL
screen). Put the file back with `git checkout examples/display`.

| Change | What you see | What the checks report |
|---|---|---|
| Ask for NTSC: add `region: Some(Region::Ntsc),` under `clock: Clock::Frame,` | The label says `NTSC 60 HZ`, the picture is 448 lines (the picture under [PAL or NTSC](#pal-or-ntsc)), and the bar crosses at the same pace. The run takes 1.1667 s for its 70 frames instead of 1.4 s | All checks pass, and there are 14, not 16: the two "picture is identical to the reference" checks run only on a PAL screen |
| Start wide: add `aspect: Aspect::Wide,` under `clock: Clock::Frame,` | The label says `16:9` from the first frame, and the cube and the disc are narrow from the start (89 and 60 pixels wide). The later `set_aspect` changes nothing | 3 fail: "the game starts at 4:3", "picture is identical to the reference at 4:3" and "at 16:9 the face is three quarters as wide in the frame buffer, and as high" (it was that narrow already). The 16:9 picture still matches its reference |
| Put the `.insert_resource(DisplaySettings { .. })` after `.add_plugins(Ps2Plugin)` | The program prints `DisplaySettings was inserted after Ps2Plugin: too late, the screen is open. Insert it first`, and the label says `REAL CLOCK`: the game runs with the defaults | The same 7 as for the real clock ([below](#try-changing-1)): the first is "the game got the clock it asked for" |
| Never switch: delete `display.set_aspect(Aspect::Wide);` in `checks` | The picture stays 4:3 for good: the label, the cube and the disc never change | 2 fail: "at 16:9 the face is three quarters as wide in the frame buffer, and as high" and "picture is identical to the reference at 16:9". The three checks named "... at 16:9" still pass: they measure against the shape in use, which is 4:3 |
| Do not squeeze the disc: in `squeeze`, `quad.size.x = strip.0 * display.aspect().squeeze();` becomes `quad.size.x = strip.0;` | After the switch the disc stays 80 pixels wide in the frame buffer, and a wide TV stretches it into an egg lying on its side (the picture below). The cube is still square: the camera sees to that | 2 fail: "the disc is as wide as its squeeze says, and as high as ever at 16:9" and "picture is identical to the reference at 16:9" |
| Move the bar by pixels a frame: in `slide`, `bar.translation.x += SPEED * time.delta_secs();` becomes `bar.translation.x += 2.4;` | At 50 Hz 2.4 pixels a frame *is* 120 a second, and the bar looks the same. It is 2.4 pixels ahead all the same (-127.6003 after a second, not -130.0003): a fixed step also moves in the first update, which has no time behind it | 4 fail: both "picture is identical to the reference" checks, "after a second of frames the bar is exactly where the sum puts it" and "a second moves the bar by its speed, at 50 Hz and at 60 Hz" |
| The same, and ask for NTSC as in the first row | The bar is faster: 146.4 pixels in its first second instead of 120 (it is at -103.60029). Sixty steps of 2.4 where fifty were meant, and the first update's step on top | 2 of the 14 fail: the same two about the bar |
| Run it unchanged with `PS2_REGION=ntsc ./x pc display --test`, then with `PS2_ASPECT=wide` | The same two pictures as the first two rows, with no change to the source: an NTSC screen, then a picture that is wide from the first frame | With `PS2_REGION=ntsc`: all 14 pass, as in the first row. With `PS2_ASPECT=wide`: the same 3 fail as in the second |

![On a wide picture the red cube is square but the gold disc is a wide oval](images/display/egg-on-tv.png)
*Without `squeeze()`, stretched to 16:9 as a wide TV does it: the 3D cube is right, the
2D disc is not. (The frame buffer's picture resized; not a photograph of a TV.)*

### Common mistakes

- **The settings do nothing**: they were inserted after `Ps2Plugin`. The program prints
  the line shown [above](#say-what-you-want-before-the-screen-opens) when it starts;
  move the `insert_resource` up.
- **The game is a fifth faster on an American console**: something moves by a fixed
  amount each frame. Multiply speeds by `time.delta_secs()`.
- **The bottom of the HUD is cut off at 60 Hz**: it was placed at fixed rows of a
  512-line picture; NTSC has 448. Use anchors, or `display.screen.height`.
- **Everything 2D looks fat on a wide TV**: that is what `Aspect::Wide` does to 2D. Use
  `squeeze()` on what must keep its shape, or draw art for the wide picture.
- **Round things are eggs on a 4:3 TV**: the game draws for `Aspect::Wide` and the TV
  is not wide. The console cannot know; ask the player.
- **A picture's checksum is wrong at 60 Hz**: the picture has 64 lines fewer. Keep a
  checksum per region, as the example does (it compares only on a PAL screen).
- **No colour on a European TV at 60 Hz**: over a composite cable some PAL TVs show an
  NTSC picture in black and white. Offer 60 Hz as a choice, never as the default.
  (Known of televisions; not tried by this project.)

### Used in

Every example in which `DisplaySettings`, `Region` or `Aspect` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `DisplaySettings` at `examples/actors/src/lib.rs` line 162 | The size and the rate of its picture |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `DisplaySettings` at `examples/auto-lod/src/lib.rs` line 88 | Asks for the frame clock, nothing else: its slide is the same frame by frame |
| [`blast`](blast/example.md#the-blast-example) | `DisplaySettings` at `examples/blast/src/lib.rs` line 217; `Region` at line 218 | Runs at one TV rate everywhere, so that the numbers are the same |
| [`bot`](ecs/the-bot.md#the-bot-example) | `DisplaySettings` at `examples/bot/src/lib.rs` line 143 | The size and the rate of its picture |
| [`city`](city.md#the-city-example) | `DisplaySettings` at `examples/city/src/lib.rs` line 150 | The size and the rate of its picture |
| [`display`](#the-display-example) | `DisplaySettings` at `examples/display/src/lib.rs` line 81; `Region` at line 193; `Aspect` at line 163 | Asks for the frame clock, reads the region back, and switches to 16:9 while running |
| [`doors`](levels/flow.md#the-doors-example) | `DisplaySettings` at `examples/doors/src/lib.rs` line 142 | The size and the rate of its picture |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `DisplaySettings` at `examples/draw-distance/src/lib.rs` line 199 | The size and the rate of its picture |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `DisplaySettings` at `examples/extras/src/lib.rs` line 182 | Asks for the frame clock, so that its camera looks from the same places in each run |
| [`guards`](sight/guards.md#the-guards-example) | `DisplaySettings` at `examples/guards/src/lib.rs` line 385 | The size and the rate of its picture |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `DisplaySettings` at `examples/hitboxes/src/lib.rs` line 133; `Region` at line 134 | Runs at one TV rate everywhere, so that the numbers are the same |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `DisplaySettings` at `examples/lifecycle/src/lib.rs` line 323 | The size and the rate of its picture |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `DisplaySettings` at `examples/lod-props/src/lib.rs` line 167 | Asks for the frame clock, nothing else |
| [`motor`](characters/intent.md#the-motor-example) | `DisplaySettings` at `examples/motor/src/lib.rs` line 199 | Asks for the frame clock, so that its checks can be tight |
| [`moves`](characters/moves.md#the-moves-example) | `DisplaySettings` at `examples/moves/src/lib.rs` line 244; `Region` at line 245 | Runs at one TV rate everywhere, so that the numbers are the same |
| [`occluders`](occluders.md#the-occluders-example) | `DisplaySettings` at `examples/occluders/src/lib.rs` line 295 | The size and the rate of its picture |
| [`playground`](blender/playground.md#the-playground-example) | `DisplaySettings` at `examples/playground/src/lib.rs` line 68; `Region` at line 69 | 60 Hz, so that the script plays the same story everywhere |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `DisplaySettings` at `examples/projectiles/src/lib.rs` line 133; `Region` at line 134 | Runs at one TV rate everywhere, so that the numbers are the same |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `DisplaySettings` at `examples/ragdoll/src/lib.rs` line 325 | The size and the rate of its picture |
| [`reactions`](hits/reactions.md#the-reactions-example) | `DisplaySettings` at `examples/reactions/src/lib.rs` line 199; `Region` at line 200 | Runs at one TV rate everywhere, so that the numbers are the same |
| [`rope`](rope.md#the-rope-example) | `DisplaySettings` at `examples/rope/src/lib.rs` line 150 | The size and the rate of its picture |
| [`states`](animation/states.md#the-states-example) | `DisplaySettings` at `examples/states/src/lib.rs` line 256 | Only the clock, `Clock::Frame`; the region is left as it is |
| [`thicket`](rules/thicket.md#the-thicket-example) | `DisplaySettings` at `examples/thicket/src/lib.rs` line 89; `Region` at line 90 | 60 Hz and the frame clock, so that the script plays the same story everywhere |
| [`walker`](characters.md#the-walker-example) | `DisplaySettings` at `examples/walker/src/lib.rs` line 184 | Asks for the frame clock, so that its recorded input always plays out the same |
| [`workflow`](workflow/example.md#the-workflow-example) | `DisplaySettings` at `examples/workflow/src/lib.rs` line 164 | The size and the rate of its picture |

No example but `display` sets `region` or `aspect`.

### What it costs

- Console status: **passed on a console**, in `display` (27 December 2026). Nobody has watched it
  on a TV.
- A game that inserts no `DisplaySettings` is unchanged: nothing is added to its frame.
- The TV standard cannot change while the game runs: store the player's choice and use
  it at the next start. The TV has to be able to show the standard chosen.
- The console cannot tell what the TV is set to: ask the player.
- A PS2 has no wide video mode. The frame buffer stays 640 wide and the TV stretches it;
  sprites and text look a third wider unless the game squeezes them.
- No progressive scan (480p), no 512-pixel-wide frame buffer, no "PAL60"; see
  [What is not here](#what-is-not-here).

## A clock that steps one TV frame

**Why:** a game asks "how long was the last frame?" and moves things by that. With a
real clock the answer is a little different every frame and in every run, so two runs
of the same game end a hair apart. That is enough to change one pixel, and a check that
compares a position or a picture exactly then fails now and then. With
[`Clock::Frame`](reference.md#clock) every update moves Bevy's `Time` by exactly one TV
frame: 1/50 s on a PAL screen, 1/60 s on an NTSC one. The same run then gives the same
numbers every time, on every platform.

### Turning it on

It is the `clock` field of the settings, inserted before the plugin like the others:

From `examples/motor/src/lib.rs`, lines 198-203:

```rust
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
```

Nothing else in the game changes. Systems go on reading `time.delta_secs()`
([Time](time.md#the-frames-time)); after the first update the value is always 0.02 at
50 Hz, or a sixtieth at 60 Hz.

On a PC, `PS2_CLOCK=frame` (or `real`) overrides the game's choice, to see whether a
game's run is the same every time without changing it:

```sh
PS2_CLOCK=frame ./x pc scene --release --test    # the same "framebuffer crc32" each run
```

### What the two clocks do

`Clock::Real` (the default) is real time: on a console the CPU's cycle counter, so a
frame that came late counts for as long as it took, and `delta_secs()` is a little
different every frame. On a PC and the web each update moves the clock one TV frame,
but *when* within the frame Bevy looks at it depends on the machine, so two runs of the
same game differ in the last digits: `examples/scene` printed a different checksum of
its picture on every run.

`Clock::Frame` makes time follow the TV:

- A game written with `delta_secs()` runs at the same speed at 50 and at 60 Hz, as
  before: the step is longer when there are fewer of them. The example's bar moves 120
  pixels a second, and a check finds it 120 pixels on after 50 PAL frames and after 60
  NTSC ones.
- The same run gives the same numbers every time, on every platform: positions can be
  checked exactly and a picture's checksum holds. With the frame clock `examples/scene`
  prints the same checksum on every run.
- `FixedUpdate` runs exactly once per update, because the plugin makes the fixed step
  as long as a frame. Set another step and it runs at that rate instead, still the
  same in every run: `app.insert_resource(Time::<Fixed>::from_hz(100.0))` after the
  plugin (no example does; a trial of it is in the table below).
- **A frame that comes late slows the game down.** When an update takes longer than a
  TV frame on the console, the picture is shown one vertical blank later and the game's
  time still moves by one frame: for that moment the game runs at half speed instead
  of jumping. With `Clock::Real` the game jumps instead (a longer `delta_secs()`).
  Neither skips an update. (From the code; not measured on a console.) Pick the frame
  clock when the same result matters more than keeping pace: for checks, replays,
  [recorded input](input/more.md#recorded-input-and-games-that-play-by-themselves),
  and games that hold their frame rate anyway.
- In the first update `delta_secs()` is 0, as always.

The example proves the "exactly" by making the same sum as the game and comparing the
bits of the two numbers:

From `examples/display/src/lib.rs`, lines 356-364:

```rust
    // The same sum the game made: the bar is there to the bit, on every run.
    let mut expected = BAR_START;
    for _ in 0..display.hz() {
        expected += SPEED * period.as_secs_f32();
    }
    t.check(
        "after a second of frames the bar is exactly where the sum puts it",
        run.after_a_second.map(f32::to_bits) == Some(expected.to_bits()),
    );
```

### How it is built, and handing time back

This is Bevy's own switch, not another clock: the plugin inserts
`TimeUpdateStrategy::ManualDuration(one frame)` and a fixed step of the same length
(`use_frame_clock` in `crates/bevy_ps2/src/options.rs`). `Time<Real>` therefore counts
frames too, `Time<Virtual>` follows it, and pausing and `set_relative_speed` work as
ever. [`FrameStats`](reference.md#framestats) is not affected: `work_micros` and
`period_micros` are always measured in real time.

A game can set the strategy itself instead, and change it while it runs. `examples/tiles`
steps by one PAL frame only while its script plays, and gives a player the real clock:

From `examples/tiles/src/lib.rs`, lines 405-409:

```rust
        .insert_resource(if bevy_ps2::self_play() {
            TimeUpdateStrategy::ManualDuration(Duration::from_millis(20))
        } else {
            TimeUpdateStrategy::Automatic
        })
```

From `examples/tiles/src/lib.rs`, lines 592-594:

```rust
    if !matches!(*clock, TimeUpdateStrategy::Automatic) {
        *clock = TimeUpdateStrategy::Automatic;
    }
```

Done this way, `display.clock()` still says `Real` and the fixed step is Bevy's default,
not one frame: `Clock::Frame` is the shorter way when the whole run should step by
frames.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `clock` in `DisplaySettings` | `Clock::Real` | `Real`: a late frame counts for as long as it took. `Frame`: one TV frame per update |
| `PS2_CLOCK` (PC) | what the game asked for | `frame` or `real`; wins over the game's choice. Any other word is ignored, with a line saying so |
| `display.clock()` | | What `Time` follows in this run |
| `Time::<Fixed>` inserted after the plugin | one TV frame | Another fixed step; still the same in every run |

### Try changing

All in `examples/display/src/lib.rs` (`./x pc display --test`, 16 checks).

| Change | What you see | What the checks report |
|---|---|---|
| Ask for the real clock: `clock: Clock::Frame,` becomes `clock: Clock::Real,` | The label says `REAL CLOCK`; to the eye the bar moves as before. The numbers no longer repeat: one run printed `elapsed 1.403505541s` and the bar at -129.57901, another 1.402296915 s and -129.72433, where the frame clock prints `1.4s` and -130.0003 every time. `FixedUpdate` ran 88 times in 70 updates (Bevy's own fixed step is 64 a second) | 7 fail: "the game got the clock it asked for", both "picture is identical to the reference" checks, and every clock check but "one update for every frame shown" |
| Run it unchanged with `PS2_CLOCK=real ./x pc display --test` | The same as the row above with no change to the source: the variable wins over what the game asked for, and the label says `REAL CLOCK` | The same 7 fail |
| A fixed step of its own: under `.add_plugins(Ps2Plugin)` add `.insert_resource(Time::<Fixed>::from_hz(100.0))` | Nothing on screen: both pictures still match their references. `FixedUpdate` now runs twice per update, 138 times in 70 updates, the same in every run | 2 fail: "time has moved one TV frame per update, exactly" (it also asks that the fixed step be one frame) and "FixedUpdate ran once per update after the first" |
| Twice the speed: `const SPEED: f32 = 120.0;` becomes `240.0` | The bar crosses twice as fast: after a second it is at -9.999893, 240 pixels on | 2 fail: both "picture is identical to the reference" checks, because the bar is elsewhere in the picture. The clock's checks pass: they work the distance out from `SPEED` |
| Look too early: `const WIDE_FRAME: u32 = 70;` becomes `40` | The second look comes after 0.8 seconds. The bar has not had its second yet, and the program prints `bar at NaN`, a value that is no number | 3 fail: "picture is identical to the reference at 16:9" (the bar is elsewhere) and the two about where the bar is after a second |

### Common mistakes

- **A checksum or a position differs from run to run**: the game runs on the real
  clock. Ask for `Clock::Frame`, or try `PS2_CLOCK=frame` first to see whether that is
  the reason.
- **With the frame clock the game goes into slow motion**: its updates take longer
  than a TV frame, and the frame clock does not catch up. Make the frame cheaper, or
  use the real clock for play.
- **A reference checksum taken at 50 Hz fails at 60**: the step differs, so the numbers
  do. Keep one per region.
- **Sound written with `PS2_AUDIO_DUMP` differs between runs**: the same cause and the
  same cure ([Testing a game](testing.md)).
- **`FixedUpdate` runs twice in some frames**: a fixed step shorter than a frame was
  inserted after the plugin. That is what was asked for; take it out for one step per
  update.

### Used in

Every example in which `Clock::Frame` or `Clock::Real` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `Clock::Frame` at `examples/actors/src/lib.rs` line 163 | Every run is the same, however slow the machine |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Clock::Frame` at `examples/auto-lod/src/lib.rs` line 89 | The frame clock: its slide is the same frame by frame on every machine |
| [`blast`](blast/example.md#the-blast-example) | `Clock::Frame` at `examples/blast/src/lib.rs` line 219 | Every run is the same, however slow the machine |
| [`bot`](ecs/the-bot.md#the-bot-example) | `Clock::Frame` at `examples/bot/src/lib.rs` line 144 | Every run is the same, however slow the machine |
| [`city`](city.md#the-city-example) | `Clock::Frame` at `examples/city/src/lib.rs` line 151 | Every run is the same, however slow the machine |
| [`display`](#the-display-example) | `Clock::Frame` at `examples/display/src/lib.rs` line 82; `Clock::Real` at line 203 | The frame clock, checked: time, the fixed step and a position to the bit |
| [`doors`](levels/flow.md#the-doors-example) | `Clock::Frame` at `examples/doors/src/lib.rs` line 143 | Every run is the same, however slow the machine |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `Clock::Frame` at `examples/draw-distance/src/lib.rs` line 200 | Every run is the same, however slow the machine |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Clock::Frame` at `examples/extras/src/lib.rs` line 183 | The frame clock: the camera's way round is the same in each run |
| [`guards`](sight/guards.md#the-guards-example) | `Clock::Frame` at `examples/guards/src/lib.rs` line 386 | Every run is the same, however slow the machine |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `Clock::Frame` at `examples/hitboxes/src/lib.rs` line 135 | Every run is the same, however slow the machine |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Clock::Frame` at `examples/lifecycle/src/lib.rs` line 324 | Every run is the same, however slow the machine |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Clock::Frame` at `examples/lod-props/src/lib.rs` line 168 | The frame clock: the same slide in every run |
| [`motor`](characters/intent.md#the-motor-example) | `Clock::Frame` at `examples/motor/src/lib.rs` line 200 | The frame clock: every run moves by the same steps, so the checks can be tight |
| [`moves`](characters/moves.md#the-moves-example) | `Clock::Frame` at `examples/moves/src/lib.rs` line 246 | Every run is the same, however slow the machine |
| [`occluders`](occluders.md#the-occluders-example) | `Clock::Frame` at `examples/occluders/src/lib.rs` line 296 | Every run is the same, however slow the machine |
| [`playground`](blender/playground.md#the-playground-example) | `Clock::Frame` at `examples/playground/src/lib.rs` line 70 | One step per TV frame: the checks count frames |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Clock::Frame` at `examples/projectiles/src/lib.rs` line 135 | Every run is the same, however slow the machine |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `Clock::Frame` at `examples/ragdoll/src/lib.rs` line 326 | Every run is the same, however slow the machine |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Clock::Frame` at `examples/reactions/src/lib.rs` line 201 | Every run is the same, however slow the machine |
| [`rope`](rope.md#the-rope-example) | `Clock::Frame` at `examples/rope/src/lib.rs` line 151 | Every run is the same, however slow the machine |
| [`states`](animation/states.md#the-states-example) | `Clock::Frame` at `examples/states/src/lib.rs` line 257 | The fades take the same number of frames in every run |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Clock::Frame` at `examples/thicket/src/lib.rs` line 91 | One step per TV frame: the checks count frames |
| [`walker`](characters.md#the-walker-example) | `Clock::Frame` at `examples/walker/src/lib.rs` line 185 | The frame clock: recorded input meets the same level at the same frames |
| [`workflow`](workflow/example.md#the-workflow-example) | `Clock::Frame` at `examples/workflow/src/lib.rs` line 165 | Every run is the same, however slow the machine |

Five more step their clock by hand with Bevy's `TimeUpdateStrategy`, without
`Clock::Frame`: `tiles`, `screens`, `embers`, `lantern` and `gleamway`.

### What it costs

- Console status: **passed on a console**, in `display` (27 December 2026).
- Nothing per frame: two resources are inserted once, when the plugin is added.
- When an update takes longer than a TV frame on the console, the game runs at half
  speed for that moment (from the code; not measured).
- Between 50 and 60 Hz the numbers differ, as the step does: keep a checksum per region.
- [`FrameStats`](reference.md#framestats) is not affected: its times are always real.

## The `display` example

### What it shows

All three choices at work. A clock that steps one TV frame per update, so a green bar
is at the same place in every run. A switch from 4:3 to 16:9 after the first checks,
with a red cube whose face stays square on the TV, by the camera, and a gold disc that
stays round, by the game's own `squeeze`. The line of text at the top says what the
screen is.

![A narrow red rectangle, a narrow gold oval, a green bar further right, and the line PAL 50 HZ 16:9 FRAME CLOCK](images/examples/display.png)
*`display` after its switch to 16:9, as the frame buffer holds it. A wide TV stretches
this by a third, and the rectangle is a square again.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc display --run` |
| In a browser | `./x web display --run` |
| On a console | `./x ps2 display --release --run` |
| Its checks | `./x pc display --test`, `./x web display --test`, `./x ps2 display --release --test` |

`PS2_REGION=ntsc ./x pc display --test` runs the same checks at 60 Hz. In a window the
window itself changes shape at the switch, as a TV's setting would.

### Controls

None: it runs by itself. The switch to 16:9 comes at frame 30, with or without `--test`.

### Its assets

None: everything is made in code. The cube is `Mesh::cube(2.0)`; the disc is twenty
[rectangles](2d.md#rectangles), each as wide as a circle is at its height; the bar is
one more.

### A tour of the source

One file, `examples/display/src/lib.rs`, 371 lines.

**The `App`.** The settings go in before the plugin
([quoted above](#say-what-you-want-before-the-screen-opens)). Then:

From `examples/display/src/lib.rs`, lines 92-98:

```rust
        .init_resource::<Run>()
        .add_systems(Startup, setup)
        .add_systems(Update, (slide, squeeze, label))
        .add_systems(FixedUpdate, |mut run: ResMut<Run>| run.fixed_steps += 1)
        // After Bevy has moved the clock for the update that is starting.
        .add_systems(First, checks.after(bevy_time::TimeSystems))
        .run();
```

Three systems run each frame. A one-line system in `FixedUpdate` only counts how often
that schedule runs. `checks` is in `First`, after Bevy's own system that moves the
clock, so that the time it reads is this update's.

**`setup`** spawns the camera 8 m in front of a 2 m cube, the disc, the bar and the
label. The disc is built from strips so that it can be squeezed later; each strip
remembers its width on a 4:3 screen in a component of the example's own:

From `examples/display/src/lib.rs`, lines 110-123:

```rust
    let mut y = -DISC_RADIUS + STRIP / 2.0;
    while y < DISC_RADIUS {
        let half = bevy_math::ops::sqrt(DISC_RADIUS * DISC_RADIUS - y * y);
        let width = bevy_math::ops::round(half) * 2.0;
        commands.spawn((
            Quad {
                size: Vec2::new(width, STRIP),
                color: GOLD,
            },
            Transform::from_xyz(DISC_AT.x, DISC_AT.y + y, 1.0),
            Strip(width),
        ));
        y += STRIP;
    }
```

**`slide`** moves the bar by speed times the frame's time, and notes where the bar is
when one second of frames has passed (`hz` updates after the first, which has no time
behind it):

From `examples/display/src/lib.rs`, lines 152-156:

```rust
    bar.translation.x += SPEED * time.delta_secs();
    // The first update has no time behind it; after `hz` more, a second has passed.
    if run.updates == display.hz() + 1 {
        run.after_a_second = Some(bar.translation.x);
    }
```

**`squeeze`** and **`label`** do their work only when the shape has changed. Each keeps
the last shape it saw in a `Local` and returns early when it is the same:

From `examples/display/src/lib.rs`, lines 166-169:

```rust
    if *was == Some(display.aspect()) {
        return;
    }
    *was = Some(display.aspect());
```

**`checks`** runs twice: at frame 30, on the last 4:3 picture, and at frame 70, on a
16:9 one. Both times it reads the picture back and measures the cube's face and the
disc by walking outwards from a point until the colour ends (the helper `extent`). It
then asks the engine where the face's corner should be, which is the test that `View`
knows the shape:

From `examples/display/src/lib.rs`, lines 266-268:

```rust
    let corner = view
        .world_to_screen(Vec3::new(1.0, 1.0, 1.0))
        .unwrap_or_default();
```

"Square on the TV" is worked out from the pixels and the TV's shape:

From `examples/display/src/lib.rs`, lines 281-282:

```rust
    let on_tv = width as f32 / height as f32 * aspect.ratio() * display.screen.height as f32
        / display.screen.width as f32;
```

At frame 30 it then calls `set_aspect(Aspect::Wide)` and keeps its results for later.
At frame 70 it adds the checks of the clock
([quoted above](#what-the-two-clocks-do)) and reports everything. Between the checks it
prints what it measured:

```text
frame 30: PAL 50 HZ  4:3  FRAME CLOCK
  cube face 119 x 127 pixels; expected 118.8 x 126.7
  on the TV its width is 0.999 of its height
  disc 80 x 80 pixels
framebuffer crc32 = 0x5b06ff85
frame 70: PAL 50 HZ  16:9  FRAME CLOCK
  cube face 89 x 127 pixels; expected 89.1 x 126.7
  on the TV its width is 0.997 of its height
  disc 60 x 80 pixels
framebuffer crc32 = 0x14153c84
  70 updates, 69 fixed steps, elapsed 1.4s, bar at -130.0003
```

### What it checks

16 checks in a run on a PC (`./x pc display --test`); the program prints each with `ok` or
`FAIL`:

- the cube's face is where the view says it is at 4:3
- the cube's face is square on the TV at 4:3
- the disc is as wide as its squeeze says, and as high as ever at 4:3
- the game starts at 4:3
- the game got the clock it asked for
- picture is identical to the reference at 4:3
- the cube's face is where the view says it is at 16:9
- the cube's face is square on the TV at 16:9
- the disc is as wide as its squeeze says, and as high as ever at 16:9
- at 16:9 the face is three quarters as wide in the frame buffer, and as high
- picture is identical to the reference at 16:9
- one update for every frame shown
- time has moved one TV frame per update, exactly
- FixedUpdate ran once per update after the first
- after a second of frames the bar is exactly where the sum puts it
- a second moves the bar by its speed, at 50 Hz and at 60 Hz

The source has 12 `.check(` calls: some run more than once, or only on some platforms.

`PS2_REGION=ntsc ./x pc display --test` runs the same checks at 60 Hz.

What they prove:

- The three checks that come once "at 4:3" and once "at 16:9" prove **the wide screen**:
  the 3D picture is where `View` says, a square is square on the TV of that shape, and
  a squeezed 2D shape is exactly three quarters as wide and no less high.
- "At 16:9 the face is three quarters as wide in the frame buffer, and as high" proves
  that the camera's angle from top to bottom did not change: only the sides did.
- The two "picture is identical to the reference" checks compare a checksum of the
  whole picture with two numbers in the source. They hold only because of the frame
  clock, and they run only on a PAL screen: an NTSC run has 14 checks.
- "The game starts at 4:3" and "the game got the clock it asked for" prove the settings
  arrived.
- The last five prove **the frame clock**: one update per frame, time moved by exactly
  that many frames, a fixed step once per update, a position to the bit, and the same
  distance in a second at either rate.

### Ideas to change

The two tables above ([display options](#try-changing), [the clock](#try-changing-1))
hold the edits to the settings, the bar and the squeeze. A few more:

| Change | What happens |
|---|---|
| `const DISC_RADIUS: f32 = 40.0;` becomes `60.0` | A larger disc: 120 by 120 pixels at 4:3 and 90 by 120 at 16:9, so still round on both shapes of TV. The disc's checks measure against `DISC_RADIUS` and pass. 2 fail: both "picture is identical to the reference" checks, because the picture is not the one the numbers were taken from |
| `const RED: Color = Color(220, 60, 60);` becomes `Color(60, 60, 220)` | A blue cube. `extent` looks for the constant's colour, so the measuring checks pass. 2 fail: both "picture is identical to the reference" checks |
| `const STANDARD_FRAME: u32 = 30;` becomes `10` | The first look and the switch to 16:9 come at frame 10. The bar has moved less by then, so the 4:3 picture is not the reference's. 1 fails: "picture is identical to the reference at 4:3". The 16:9 picture at frame 70 still matches: when the switch came does not show in it |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 115 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 134 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 85 |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 267; `View` at line 243 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 241 |
| [Display options: PAL, NTSC and 16:9](#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 81; `Region` at line 193; `Aspect` at line 163 |
| [A clock that steps one TV frame](#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 82; `Clock::Real` at line 203 |
| [Time and the fixed frame](lifecycle/fixed-frame.md) | `FixedUpdate` at `src/lib.rs` line 95 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 107; `Camera3d` at line 103; `Light` at line 88 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 74 |
| [Fixed steps](time.md#fixed-steps) | `FixedUpdate` at `src/lib.rs` line 95 |
- **Engine types:** [`Aspect`](reference.md#aspect),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Clock`](reference.md#clock), [`Color`](reference.md#color),
  [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FrameStats`](reference.md#framestats), [`Light`](reference.md#light),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad), [`Region`](reference.md#region),
  [`Text`](reference.md#text), [`View`](reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 16 of 16 checks. `console-todo/display.md` lists what
a person still has to look for on the TV.

### Files

`examples/display/src/lib.rs`. [The examples' gallery](gallery.md) runs it in a web
page, with its code beside it.

## What is not here

- **Progressive scan (480p)** and a **512-pixel-wide frame buffer** are not built:
  the [roadmap](ROADMAP.md) says what each takes.
- PAL at 60 Hz with PAL colour ("PAL60") is not a mode the kernel call offers; forcing
  `Region::Ntsc` on a PAL console is the 60 Hz mode games used.

## Related chapters

- [Time, tweens and random numbers](time.md): `delta_secs()`, fixed steps, timers.
- [Testing a game](testing.md): checks at fixed frames, and why they want the frame
  clock.
- [Menus and the HUD](ui/hud.md#anchors-and-the-tvs-safe-area): anchors and the safe
  area, which keep 2D in place on 512 and on 448 lines.
- [Saves](saves.md): where to keep the player's choice of 60 Hz and wide screen.
- [One game, three platforms](PLATFORMS.md): what a PC window and a web page do with
  these settings.
- [Recorded input](input/more.md#recorded-input-and-games-that-play-by-themselves):
  replays that need every run to be the same.
- [Reference](reference.md#displaysettings): `DisplaySettings`, `Region`, `Clock`,
  `Aspect`, `Display`.
