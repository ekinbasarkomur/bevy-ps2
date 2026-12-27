# Time, tweens and random numbers

What a game needs to make things happen *over time* and *by chance*: how long a frame
took, timers, waits, a rate of its own for the rules, things that slide and fade along a
curve, and dice that fall the same way on every machine.

![Sixteen small squares, each part of the way along its own easing curve, two bars, a square on a path, a cube and twelve stars](images/examples/tweens.png)
*`examples/tweens`: every part of this chapter on one screen. Each of the sixteen small
squares travels between the two thin lines along a different curve.*

```sh
./x pc tweens --run      # or: ./x web tweens --run, ./x ps2 tweens --release --run
```

> **Not run on a console yet.** Everything in this chapter passes its checks on a PC and
> on the web (`examples/tweens`, 21 checks) and is built for the console; nobody has
> watched it on a TV or measured what it costs there. What that run should look at is
> listed in [`console-todo/tween.md`](../console-todo/tween.md).

| Want | Use | Whose |
|---|---|---|
| Movement that does not depend on the frame rate | `Time::delta_secs()` | Bevy |
| Something every so often, or after a while | `Timer` | Bevy |
| One thing after a wait, on an entity | [`Delay`](reference.md#delay) | this engine |
| Any commands after a wait | `commands.delayed()` | Bevy |
| A wait between two uses of a button | [`Cooldown`](reference.md#cooldown) | this engine |
| Game rules at a rate of their own | the `FixedUpdate` schedule | Bevy |
| A thing that slides, grows, changes colour or fades | [`Tween`](reference.md#tween) with an [`Ease`](reference.md#ease) | this engine, Bevy's curves |
| Chance that is the same on every platform | [`Rng`](reference.md#rng) | this engine |

In this chapter:

- [The frame's time](#the-frames-time): `Time`, and why every speed is multiplied by it.
- [Timers, delays and cooldowns](#timers-delays-and-cooldowns): three ways to wait.
- [Fixed steps](#fixed-steps): rules that run 25 times a second whatever the TV does.
- [Tweens](time/tweens.md#tweens): from one state to another along a curve, in steps, repeating.
- [Random numbers that repeat](time/tweens.md#random-numbers-that-repeat): the seeded generator.
- [The `tweens` example](time/tweens.md#the-tweens-example), which shows and checks all of it.

A game's `Cargo.toml` needs `bevy_time` to name `Time`, `Timer` and `Fixed` (see the
list at the top of the [reference](reference.md)); the rest comes from `bevy_ps2`.

A game that uses none of this pays for three small systems that each look at an empty
list every frame (`crates/bevy_ps2/src/jobs.rs`), and for about 20 KB of program
(measured on the web build of `examples/quads`: 22 KB of 2.7 MB). The code for a kind of
tween, for delays and for cooldowns is only part of a game that makes one.

## The frame's time

The game is updated once for every frame the TV shows: 50 times a second on a PAL
console, 60 times on an NTSC one. A game that moves something "2 pixels a frame" runs a
fifth faster on the second than on the first. `Time` is Bevy's resource for how long
the last frame took; multiply every speed by it and the game runs the same on both.

From `examples/quads/src/lib.rs`, lines 145-149:

```rust
    // Speed in pixels per second: the same on 50 Hz and 60 Hz consoles.
    let step = direction * 240.0 * time.delta_secs();
    let limit = arena.0 - quad.size / 2.0;
    transform.translation.x = (transform.translation.x + step.x).clamp(-limit.x, limit.x);
    transform.translation.y = (transform.translation.y + step.y).clamp(-limit.y, limit.y);
```

`time` is a `Res<Time>` among the system's parameters (`use bevy_time::Time;`).
`delta_secs()` is the seconds since the last update, `elapsed_secs()` the seconds since
the start:

| | `time.delta_secs()` | `time.elapsed_secs()` |
|---|---|---|
| Console | The real time since the last update, from the CPU's cycle counter: 0.020 at 50 Hz, 0.0167 at 60 Hz, and twice that when the game missed a frame | Real time since the program started, loading included |
| PC and web | One TV frame for every update, however fast or slow the machine is; a game sees the timing of a console that holds its frame rate | The frames so far times the frame's length, plus the moment of start-up |

Four things to know on every platform:

- In the very first update `delta_secs()` is 0.
- Bevy never reports more than a quarter of a second for one frame. After a long stop
  (loading a level) the game sees 0.25 s, not 3 s. That is still a large step for
  something that bounces off walls; the examples that do so cut it down further (the
  quote under this list).
- The frame rate is the TV's: `display.hz()` is 50 on a PAL screen and 60 on an NTSC
  one (see [`Display`](reference.md#display)).
- A game can ask for a clock that steps exactly one TV frame per update instead
  (`Clock::Frame`): the same numbers in every run, and a game that slows down rather
  than jumps when a frame is late. See [Display options](display.md#a-clock-that-steps-one-tv-frame).

From `examples/sparks/src/lib.rs`, lines 184-185:

```rust
    // A long frame must not fling sparks across the screen.
    let dt = time.delta_secs().min(0.05);
```

**Stopping and slowing time.** `Time` can be paused and slowed, and everything else in
this chapter stops and slows with it: timers ticked by `time.delta()`, delays,
cooldowns, tweens, fixed steps. The clock to tell is `Time<Virtual>`. `examples/gleamway`
pauses it when its pause menu opens and lets it go when the menu closes:

From `examples/gleamway/src/lib.rs`, lines 825-828:

```rust
/// Stops the game's clock, and with it everything the engine moves by itself (tweens,
/// animations); the menu runs on real time.
fn open_paused(mut commands: Commands, mut clock: ResMut<Time<Virtual>>, kept: Res<Kept>) {
    clock.pause();
```

From `examples/gleamway/src/lib.rs`, lines 855-857:

```rust
fn resume_clock(mut clock: ResMut<Time<Virtual>>) {
    clock.unpause();
}
```

`clock.set_relative_speed(0.5)` runs the game at half speed in the same way; no example
does, but the first row below tried it on `examples/tweens`.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| In `examples/tweens`, give `setup` one more parameter, `mut clock: ResMut<Time<bevy_time::Virtual>>`, and make its first line `clock.set_relative_speed(0.5);` | Everything runs at half speed: the squares, the bars, the cube, the shots, and the counters at the bottom. The stars come after 3 seconds instead of 1.5 | 14 passed, 7 failed, the first of them "Time matches the frame count": frame 200 is 2.0 s of `Time`, not 4.0. The checks that compare things with `Time` itself (the sixteen curves, the timer, the fixed steps per 40 ms) still pass |
| In `examples/quads`, `direction * 240.0 * time.delta_secs()` becomes `direction * 4.8` | The square moves 4.8 pixels a frame: the same speed as before at 50 Hz, a fifth faster on a 60 Hz screen (`control` in `examples/quads/src/lib.rs` is the only thing that moves it) | All 7 pass: the script does not hold the stick |

## Timers, delays and cooldowns

Three ways to wait. A `Timer` is Bevy's: a plain value that the game moves on itself. A
[`Delay`](reference.md#delay) is one wait on an entity and a
[`Cooldown`](reference.md#cooldown) the wait between two uses of something; the engine
moves those two for you.

### Timers

A Bevy `Timer` counts up to a length of time, once or again and again. Keep it in a
resource or a component:

From `examples/tweens/src/lib.rs`, lines 143-145:

```rust
/// A Bevy timer the game ticks itself.
#[derive(Resource)]
struct Beat(Timer);
```

`main` inserts it with `.insert_resource(Beat(Timer::from_seconds(BEAT,
TimerMode::Repeating)))`, where `BEAT` is 0.25. A system moves it on with the frame's
time and asks what happened:

From `examples/tweens/src/lib.rs`, lines 385-389:

```rust
/// A Bevy `Timer` moves only when the game ticks it.
fn beat(time: Res<Time>, mut beat: ResMut<Beat>, mut counts: ResMut<Counts>) {
    beat.0.tick(time.delta());
    counts.beats += beat.0.times_finished_this_tick();
}
```

- `tick(time.delta())` is the whole trick: a `Timer` that nothing ticks stands still.
- `times_finished_this_tick()` says how often the timer ran out in this tick. For a
  timer longer than a frame that is 0 or 1, and `just_finished()` asks the same as a
  `bool`. A repeating timer *shorter* than a frame can run out several times in one
  tick, and only the count gets them all.
- `TimerMode::Once` stops at the end; `is_finished()` then stays true. `fraction()`
  runs from 0 to 1 over the timer's length, for a bar on the screen.

### Delays

For one thing that should happen after a wait, put a `Delay` on an entity. Nothing has
to tick it. `examples/tweens` has an entity that is nothing but a marker and a wait of
1.5 seconds:

From `examples/tweens/src/lib.rs`, line 247:

```rust
    commands.spawn((Scatter, Delay::new(STARS_AFTER)));
```

and a system that asks it, every frame, whether the time is up:

From `examples/tweens/src/lib.rs`, lines 360-369:

```rust
fn scatter(
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut counts: ResMut<Counts>,
    delays: Query<&Delay, With<Scatter>>,
) {
    if !delays.iter().any(Delay::just_finished) {
        return;
    }
    counts.scatters += 1;
```

`just_finished()` is true in exactly one frame, `finished()` from then on.
`remaining()` and `fraction()` say how far it is. `restart()` begins the same wait
again; `examples/gleamway` uses that for a camera that watches a gate open and is sent
back when its delay is over:

From `examples/gleamway/src/world.rs`, lines 766-771:

```rust
    // Cut over to the camera at the gate (it glides: it has a `CameraBlend`), and back
    // when its delay is over (`tidy`).
    for (mut priority, mut delay) in &mut watchers {
        priority.0 = 2;
        delay.restart();
    }
```

An entity can carry only one `Delay`. For a wait that belongs to no entity, spawn one
for it, as above.

**Bevy's delayed commands** are the other way. They take any commands at all:

From `examples/tweens/src/lib.rs`, lines 248-251:

```rust
    commands
        .delayed()
        .secs(STARS_AFTER + 1.0)
        .spawn((Later, words("DELAYED COMMAND", 1, PALE, 60.0, -195.0)));
```

(`use bevy_time::DelayedCommandsExt;` brings `delayed()` in.) The text is spawned 2.5
seconds from now. Each call allocates a small queue, so this is for things that happen
now and then; do not call it every frame.

### Cooldowns

A `Cooldown` is the wait between two uses of something: a shot, a dash, a step in a
menu. It is ready at first. The launcher of `examples/tweens` is an entity with one:

From `examples/tweens/src/lib.rs`, line 236:

```rust
    commands.spawn((Launcher, Cooldown::new(RELOAD)));
```

`RELOAD` is half a second. `trigger()` uses the cooldown if it is ready, and says
whether it was:

From `examples/tweens/src/lib.rs`, lines 323-326:

```rust
    for mut cooldown in &mut launchers {
        if fire.0 && cooldown.trigger() {
            counts.shots += 1;
            commands.spawn((
```

`fire.0` is "the button is held". The order matters: `trigger()` is only called while
the button is held, so the cooldown is used only for a real shot. However long the
button is held, a shot leaves twice a second.

`ready()` asks without using it. `fraction()` goes from 0 (just used) to 1 (ready
again), which is the length of a reload bar:

From `examples/tweens/src/lib.rs`, lines 408-410:

```rust
    for (cooldown, (mut at, mut quad)) in launchers.iter().zip(&mut reload) {
        bar(100.0 * cooldown.fraction(), &mut at, &mut quad);
    }
```

`reset()` makes it ready at once.

**A bigger use.** The character of `examples/gleamway` carries a `Cooldown::new(0.3)`
for its footsteps. `step` is that cooldown; a step is heard while the character walks
on the ground, at most every 0.3 seconds, each at a pitch the generator picks (see
[Random numbers that repeat](time/tweens.md#random-numbers-that-repeat)):

From `examples/gleamway/src/world.rs`, lines 673-679:

```rust
        // A footstep now and then, each at a pitch of its own.
        if character.grounded
            && step.trigger()
            && let Some(voice) = audio.play(sounds.step, 110)
        {
            audio.set_pitch(voice, 800 + rng.below(500));
        }
```

An entity that needs two cooldowns (a shot and a dash) keeps the second inside a
component of its own and ticks it itself, like a `Timer`:
`dash.cooldown.tick(time.delta())`. The same goes for a `Delay` or a `Cooldown` kept in
a resource. No example does this yet.

### When they move

Delays and cooldowns are moved once a frame, *after* the game's `Update` systems, by
the frame's `Time::delta()`. So what a system reads in `Update` is how things stood at
the end of the frame before, and a `Delay::new(1.5)` spawned in frame 1 reports
`just_finished()` in the first `Update` after 1.5 seconds have been counted.

### Settings and defaults

There are no defaults: each takes its length in seconds (a negative length counts as 0).

| Setting | What it is |
|---|---|
| `Delay::new(seconds)` | Counts down once. `just_finished()` is true in one frame, `finished()` from then on |
| `Delay::remaining()`, `fraction()`, `restart()` | Seconds left; 0 to 1; the same wait again |
| `Cooldown::new(seconds)` | Ready at first. `trigger()` uses it if it is ready and says whether it was |
| `Cooldown::ready()`, `remaining()`, `fraction()`, `reset()` | Asks without using it; seconds until ready; 0 (just used) to 1, for a reload bar; ready at once |
| `tick(delta)` on either | Only for one kept in a resource or inside a component of yours |
| `Timer::from_seconds(seconds, TimerMode::Once)` or `Repeating` | Bevy's timer; nothing ticks it but the game |
| `commands.delayed().secs(seconds)` | Bevy's delayed commands: any commands after a wait. Allocates a small queue each call |

### Try changing

Edits to `examples/tweens/src/lib.rs`. `./x pc tweens --run` to look (Space is the fire
button; F1 lets it play by itself), `./x pc tweens --test` for the 21 checks,
`git checkout examples/tweens` to put the file back.

| Change | What you see | What the checks report |
|---|---|---|
| Delete the line `beat.0.tick(time.delta());` (put `let _ = &time;` in its place, or the unused parameter is a warning) | BEATS stays at 0 | 20 passed, 1 failed: "a repeating Timer beat once for every 250 ms" |
| `const BEAT: f32 = 0.25;` becomes `0.01`, shorter than a frame | BEATS runs up by 100 a second | All 21 checks still pass: `times_finished_this_tick()` counts two beats in a frame of 20 ms |
| The same, and `beat.0.times_finished_this_tick()` becomes `beat.0.just_finished() as u32` | BEATS counts one a frame, 50 a second at 50 Hz | 20 passed, 1 failed: "a repeating Timer beat once for every 250 ms" |
| `const RELOAD: f32 = 0.5;` becomes `0.1` | A stream of shots, eight to ten a second | 20 passed, 1 failed: "shots are removed when their tween finishes; one or two are in flight" (there are more in flight now) |
| In `fire`, `fire.0 && cooldown.trigger()` becomes `fire.0 && cooldown.ready()` | A shot every frame: a solid bar of them. The cooldown is never used, so it is always ready and its bar stays full | 19 passed, 2 failed: "holding the button fired a shot every half second, not more" and the check of shots in flight |
| `const STARS_AFTER: f32 = 1.5;` becomes `5.0` | The stars come after 5 seconds and DELAYED COMMAND after 6 | 17 passed, 4 failed at frame 200 (4 seconds): "the delay ran out once", the stars' places, "Bevy's delayed command was carried out" and "everything is drawn" |

### Common mistakes

- **A `Timer` never finishes**: nothing calls `tick`. Only `Delay` and `Cooldown`
  components are moved by the engine.
- **Something fires every frame while a button is held**: the code asks `ready()` and
  never `trigger()`, so the cooldown is never used.
- **A cooldown is used up without a shot**: `cooldown.trigger() && held` calls
  `trigger()` first, every frame. Put the button first: `held && cooldown.trigger()`.
- **`just_finished()` is missed**: the system that asks does not run every frame (it is
  in a state that was left, or in `FixedUpdate`). Ask `finished()` and keep a note of
  your own, or ask every frame.
- **A wait goes on while the game is paused**, or stops when it should not: delays and
  cooldowns follow `Time`, which stops with `Time<Virtual>`. A wait that must run
  through a pause is a `Timer` ticked with `Res<Time<Real>>`.

### Used in

Every example in which `Delay`, `Cooldown` or `Timer` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bot`](ecs/the-bot.md#the-bot-example) | `Delay` at `examples/bot/src/lib.rs` line 244 | How long a bot notices and searches |
| [`gleamway`](examples/gleamway.md) | `Delay` at `examples/gleamway/src/world.rs` line 445; `Cooldown` at line 342 | A `Cooldown` of 0.3 s between footsteps; a `Delay` that sends the gate's camera back and one that removes a popup |
| [`guards`](sight/guards.md#the-guards-example) | `Delay` at `examples/guards/src/lib.rs` line 101 | How long a guard waits, searches and returns |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Timer` at `examples/lifecycle/src/lib.rs` line 195 | Rings once every half second |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Delay` at `examples/reactions/src/lib.rs` line 432 | A crate that goes after a second |
| [`tweens`](time/tweens.md#the-tweens-example) | `Delay` at `examples/tweens/src/lib.rs` line 247; `Cooldown` at line 236; `Timer` at line 145 | A delay that brings the stars, a cooldown on the fire button with its bar, a repeating `Timer` counted |

### What it costs

- Console status: **built for the console, not run on one yet**. They pass their checks
  on a PC and on the web.
- Nothing is allocated per frame or per `Delay`. A delay that has finished is ticked
  once more (which takes `just_finished` back) and then left alone; a cooldown that is
  ready is not ticked.
- An entity can carry one `Delay` and one `Cooldown`.
- There are no messages: a finished delay or a ready cooldown is asked, not told.

## Fixed steps

Some rules must come out the same at 50 Hz and at 60 Hz, and the same in every run:
physics with a step of its own, a simulation that is replayed, a game that counts in
ticks. Multiplying by `delta_secs()` does not give that, because the steps still differ
in length. Systems in Bevy's `FixedUpdate` schedule run at a rate of their own instead.
Bevy counts the time that has passed and runs the schedule as often as it takes to keep
up, which may be not at all, once, or several times in a frame.

From `examples/tweens/src/lib.rs`, lines 161-178:

```rust
fn main() {
    println!("tweens");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        // Bevy's fixed schedule runs 64 times a second unless told otherwise.
        .insert_resource(Time::<Fixed>::from_duration(STEP))
        .insert_resource(Beat(Timer::from_seconds(BEAT, TimerMode::Repeating)))
        .init_resource::<Counts>()
        .init_resource::<Fire>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, step)
        .add_systems(
            Update,
            (button, fire, land, scatter, beat, bars, hud, checks).chain(),
        )
        .run();
}
```

Two lines do it. `Time::<Fixed>::from_duration(STEP)` sets the length of a step (`STEP`
is `Duration::from_millis(40)`: 25 steps a second), and `.add_systems(FixedUpdate,
step)` puts a system on that schedule. The schedule and its clock come with `Ps2Plugin`.
The example's system only counts:

From `examples/tweens/src/lib.rs`, lines 391-394:

```rust
/// Runs in `FixedUpdate`: every 40 ms of game time, not every frame.
fn step(mut counts: ResMut<Counts>) {
    counts.steps += 1;
}
```

A system in `FixedUpdate` that asks for `Res<Time>` gets the fixed clock: its
`delta_secs()` is always the step, 0.04 here.

What follows from steps that are not frames:

- **The steps do not line up with the frames.** At 25 steps a second a 50 Hz game steps
  every second frame, a 60 Hz game in five frames out of twelve. What is drawn between
  two steps stands still unless the game smooths it:
  `Res<Time<Fixed>>::overstep_fraction()` says how far the next step is, 0 to 1.
- **Give the step as a `Duration`.** `Time::<Fixed>::from_hz` and `from_seconds` take
  64-bit floats, which the console has to work out in software.
- **A step costs what its systems cost**, and a game that is too slow has to run more
  steps a frame to keep up. Keep the step's work well inside the frame.
- **Input.** `just_pressed` is true for one *frame*, which may hold no step or two.
  Read the buttons in `Update`, keep what was asked for in a resource, and act on it in
  `FixedUpdate`.

**One step per frame.** With the frame clock
([`Clock::Frame`](display.md#a-clock-that-steps-one-tv-frame)) the engine makes the
step as long as a TV frame, so `FixedUpdate` runs exactly once per update.
`examples/display` counts both and checks it:

From `examples/display/src/lib.rs`, lines 352-355:

```rust
    t.check(
        "FixedUpdate ran once per update after the first",
        run.fixed_steps == run.updates - 1,
    );
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Time::<Fixed>::from_duration(duration)` | Bevy's own: 64 steps a second | The length of one step |
| `Res<Time<Fixed>>::overstep_fraction()` | | How far the next step is, 0 to 1: for smoothing what is drawn between two steps |
| [`Clock::Frame`](reference.md#clock) in `DisplaySettings` | `Clock::Real` | The engine makes the step as long as a TV frame |

### Try changing

Edits to `examples/tweens/src/lib.rs`, as above. The number to watch is FIXED STEPS at
the bottom of the screen.

| Change | What you see | What the checks report |
|---|---|---|
| In `STEP`, `Duration::from_millis(40)` becomes `Duration::from_millis(20)` | FIXED STEPS counts twice as fast: 50 a second | All 21 checks still pass: they work the expected count out from `STEP` |
| Delete the line `.insert_resource(Time::<Fixed>::from_duration(STEP))` | FIXED STEPS counts 64 a second, Bevy's own rate | 19 passed, 2 failed: "FixedUpdate ran once for every 40 ms of Time" and the check after it |
| Halve the game's speed (the first row under [The frame's time](#the-frames-time)) | FIXED STEPS counts 12 or 13 a second: fixed steps follow the game's clock, not the TV | "FixedUpdate ran once for every 40 ms of Time" still passes (50 steps in 2.0 s); "which is about one run for every 2 frames" fails |
| Move `step` from `FixedUpdate` to `Update`: delete `.add_systems(FixedUpdate, step)` and write `step` in front of `button` in the chain | FIXED STEPS counts frames: 50 a second on a PAL screen, 60 on an NTSC one. That difference is what `FixedUpdate` is there to remove | 19 passed, 2 failed: "FixedUpdate ran once for every 40 ms of Time" and "which is about one run for every 2 frames at 50 Hz, 2.4 at 60 Hz" |

### Common mistakes

- **Something moved in `FixedUpdate` judders**: it moves 25 times a second and is drawn
  50 or 60 times. Raise the rate, or draw it between its last two places by
  `overstep_fraction()`.
- **A button press is lost, or counted twice**: `just_pressed` was read in
  `FixedUpdate`.
- **`time.delta_secs()` in `FixedUpdate` is not the frame's**: there `Time` is the fixed
  clock. Ask for `Res<Time<Virtual>>` if the frame's time is wanted.
- **The game slows to a crawl after one slow frame**: the step's work does not fit a
  frame, so every frame owes more steps. Make the step longer or its work smaller.

### Used in

Every example in which `FixedUpdate` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`display`](display.md#the-display-example) | `FixedUpdate` at `examples/display/src/lib.rs` line 95 | Counts the runs of `FixedUpdate`: with the frame clock, exactly one per update |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `FixedUpdate` at `examples/lifecycle/src/lib.rs` line 394 | A system that writes down when it runs |
| [`tweens`](time/tweens.md#the-tweens-example) | `FixedUpdate` at `examples/tweens/src/lib.rs` line 172 | Counts steps of 40 ms and checks the count against `Time` |

### What it costs

- Console status: **built for the console, not run on one yet** (the checks pass on a
  PC and on the web).
- A game with no system in `FixedUpdate` still has the schedule looked at once a frame;
  that is Bevy's own.
- Nothing else is known: no step has been timed on a console.

## Related chapters

- [Display options](display.md): the clock that steps one TV frame per update, and the
  TV's 50 or 60 Hz.
- [Screens, menus and fades](ui.md): a pause that stops `Time`, and fades between
  screens, which are tweens of the whole picture.
- [2D: sprite sheets](2d/sheets-and-tiles.md#sprite-sheets-and-animation): animations
  that use the same [`Repeat`](reference.md#repeat).
- [Cameras](camera/more-cameras.md#several-cameras-and-glides-between-them): glides
  between cameras along the same [`Ease`](reference.md#ease) curves.
- [Testing a game](testing.md) and
  [recorded input](input/more.md#recorded-input-and-games-that-play-by-themselves): why
  a game that plays out the same way every time can be checked.
- [The `gleamway` game](examples/gleamway.md): delays, cooldowns, tweens and the
  generator in a whole small game.
- [Reference](reference.md#tween): `Tween`, `Ease`, `Repeat`, `Delay`, `Cooldown`, `Rng`.
