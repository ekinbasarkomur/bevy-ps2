# Time, tweens and random numbers

What a game needs to make things happen *over time* and *by chance*: the frame's time,
Bevy's timers and fixed steps, delays, cooldowns, tweens along easing curves, and a
seeded random number generator. `examples/tweens` shows all of it on one screen and is
the place to copy from:

```sh
./x pc tweens --test     # or: ./x web tweens --run, ./x ps2 tweens --run
```

**Not run on a console yet.** Everything on this page passes its checks on a PC and on
the web (`examples/tweens`, 21 checks) and compiles for the console; nobody has watched
it on a TV or measured what it costs there.

| Want | Use | Whose |
|---|---|---|
| Movement that does not depend on the frame rate | `Time::delta_secs()` | Bevy |
| Something every so often, or after a while | `Timer` | Bevy |
| Game rules at a rate of their own | the `FixedUpdate` schedule | Bevy |
| One thing after a wait, on an entity | [`Delay`](reference.md#delay) | this engine |
| Any commands after a wait | `commands.delayed()` | Bevy |
| A wait between two uses of a button | [`Cooldown`](reference.md#cooldown) | this engine |
| A thing that slides, grows, changes colour or fades | [`Tween`](reference.md#tween) with an [`Ease`](reference.md#ease) | this engine, Bevy's curves |
| Chance that is the same on every platform | [`Rng`](reference.md#rng) | this engine |

A game that uses none of this pays for one system that looks at an empty list each
frame, and for about 20 KB of program (measured on the web build of `examples/quads`:
22 KB of 2.7 MB). The code for a kind of tween, for delays and for cooldowns is only
part of a game that makes one.

A game's `Cargo.toml` needs `bevy_time` for the first three and for `Time` itself (see
the list at the top of the [reference](reference.md)); the rest comes from `bevy_ps2`.

## 1. The frame's time

The game is updated once for every frame the TV shows: 50 times a second on a PAL
console, 60 times on an NTSC one. `Time` is Bevy's resource for how long that took:

```rust
use bevy_time::Time;

fn drift(time: Res<Time>, mut clouds: Query<&mut Transform, With<Cloud>>) {
    for mut cloud in &mut clouds {
        // 30 pixels a second, at 50 Hz and at 60 Hz alike.
        cloud.translation.x += 30.0 * time.delta_secs();
    }
}
```

Always multiply speeds by `delta_secs()`. A game that moves "2 pixels a frame" runs a
fifth faster on an NTSC console than on a PAL one.

| | `time.delta_secs()` | `time.elapsed_secs()` |
|---|---|---|
| Console | The real time since the last update, from the CPU's cycle counter: 0.020 at 50 Hz, 0.0167 at 60 Hz, and twice that when the game missed a frame | Real time since the program started, loading included |
| PC and web | One TV frame for every update, however fast or slow the machine is; a game sees the timing of a console that holds its frame rate | The frames so far times the frame's length, plus the moment of start-up |

Three things to know on every platform:

- In the very first update `delta_secs()` is 0.
- Bevy never reports more than a quarter of a second for one frame. After a long stop
  (loading a level) the game sees 0.25 s, not 3 s. That is still a large step for
  something that bounces off walls; the examples that do so cut it down further:
  `let dt = time.delta_secs().min(0.05);`
- The frame rate is the TV's: `display.hz()` is 50 on a PAL screen and 60 on an NTSC
  one (see [`Display`](reference.md#display)).
- A game can ask for a clock that steps exactly one TV frame per update instead
  (`Clock::Frame`): the same numbers in every run, and a game that slows down rather
  than jumps when a frame is late. See [Display options](display.md#3-the-clock).

`Time` can be stopped and slowed, which stops and slows everything else on this page
with it. `Res<Time<Virtual>>` is the clock to tell:

```rust
use bevy_time::{Time, Virtual};

fn pause(mut clock: ResMut<Time<Virtual>>) {
    clock.pause();                 // and `unpause()`
    // clock.set_relative_speed(0.5);   half speed
}
```

## 2. Timers

A Bevy `Timer` counts up to a length of time, once or again and again. It is a plain
value: keep it in a resource or a component, and move it on yourself with `tick`.

```rust
use bevy_time::{Time, Timer, TimerMode};

#[derive(Resource)]
struct Wave(Timer);

app.insert_resource(Wave(Timer::from_seconds(5.0, TimerMode::Repeating)));

fn waves(time: Res<Time>, mut wave: ResMut<Wave>) {
    wave.0.tick(time.delta());
    if wave.0.just_finished() {
        // every five seconds: send the next wave
    }
}
```

`TimerMode::Once` stops at the end; `is_finished()` then stays true. `fraction()` runs
from 0 to 1 over the timer's length, for a bar on the screen. A repeating timer shorter
than a frame can finish several times in one `tick`: `times_finished_this_tick()` says
how often.

A `Timer` that nothing ticks stands still. [`Delay`](#4-delays) and
[`Cooldown`](#5-cooldowns) below are timers the plugin ticks for you.

## 3. Fixed steps

Systems in Bevy's `FixedUpdate` schedule run at a rate of their own, not once a frame:
Bevy counts the time that has passed and runs the schedule as often as it takes to keep
up, which may be no time, once or several times in a frame. Use it for rules that must
come out the same at 50 Hz and at 60 Hz: physics with a fixed step, a simulation that is
replayed, a tick-based game.

```rust
use bevy_time::{Fixed, Time};
use core::time::Duration;

App::new()
    .add_plugins(Ps2Plugin)
    // Bevy's own rate is 64 steps a second. 25 steps: one every 40 ms.
    .insert_resource(Time::<Fixed>::from_duration(Duration::from_millis(40)))
    .add_systems(FixedUpdate, simulate)
    .add_systems(Update, show)
    .run();

fn simulate(time: Res<Time>, mut balls: Query<(&mut Ball, &mut Transform)>) {
    // In FixedUpdate, `Time` is the fixed clock: delta_secs() is always 0.04 here.
}
```

- Give the step as a `Duration`. `Time::<Fixed>::from_hz` and `from_seconds` take 64-bit
  floats, which the console has to work out in software.
- The steps do not line up with the frames. At 25 steps a second a 50 Hz game steps
  every second frame, a 60 Hz game in five frames out of twelve. What is drawn
  between two steps stands still unless the game smooths it:
  `Res<Time<Fixed>>::overstep_fraction()` says how far the next step is, 0 to 1.
- A step costs what its systems cost, and a game that is too slow has to run more
  steps a frame to keep up. Keep the step's work well inside the frame.
- Input: `just_pressed` is true for one *frame*, which may hold no step or two. Read
  the buttons in `Update`, keep what was asked for in a resource, and act on it in
  `FixedUpdate`.

`examples/tweens` counts its steps and checks that there is one for every 40 ms of
`Time`, on a PC and on the web.

## 4. Delays

For one thing that should happen after a wait, put a [`Delay`](reference.md#delay) on an
entity. The plugin counts it down; ask it in `Update`:

```rust
use bevy_ps2::Delay;

commands.spawn((Bomb, Delay::new(3.0), /* a Quad, a Transform, ... */));

fn explode(bombs: Query<(Entity, &Delay), With<Bomb>>, mut commands: Commands) {
    for (bomb, delay) in &bombs {
        if delay.just_finished() {
            commands.entity(bomb).despawn();
        }
    }
}
```

`just_finished()` is true in exactly one frame, `finished()` from then on;
`remaining()` and `fraction()` say how far it is, `restart()` begins again. Nothing is
allocated per frame or per `Delay`. An entity can carry only one; for a wait that belongs to no entity,
spawn an entity with nothing but a marker and the `Delay`, as `examples/tweens` does for
its stars.

Bevy has its own way, which takes any commands at all:

```rust
use bevy_time::DelayedCommandsExt;

fn start(mut commands: Commands) {
    // Spawned two seconds from now.
    commands.delayed().secs(2.0).spawn(Text::new("GO", 4, Color(255, 255, 255)));
}
```

It works here (the example checks it). Each call allocates a small queue, so it is for
things that happen now and then; do not call it every frame.

## 5. Cooldowns

A [`Cooldown`](reference.md#cooldown) is the wait between two uses of something. It is
ready at first; `trigger()` uses it if it is ready and says whether it was:

```rust
use bevy_ps2::Cooldown;

commands.spawn((Player, Cooldown::new(0.4)));

fn shoot(
    mut players: Query<(&mut Cooldown, &Transform), With<Player>>,
    gamepads: Query<&Gamepad>,
    mut commands: Commands,
) {
    let held = gamepads.iter().any(|pad| pad.pressed(GamepadButton::South));
    for (mut cooldown, at) in &mut players {
        // True at most once every 0.4 s, however long the button is held.
        if held && cooldown.trigger() {
            // spawn a shot at `at`
        }
    }
}
```

`ready()` asks without using it. `fraction()` goes from 0 (just used) to 1 (ready
again): the length of a reload bar. `reset()` makes it ready at once.

An entity that needs two (a shot and a dash) keeps the second inside a component of its
own and ticks it itself, like a `Timer`: `dash.cooldown.tick(time.delta())`. The same
goes for a `Delay` or a `Cooldown` kept in a resource.

## 6. Tweens

A [`Tween`](reference.md#tween) takes something from one state to another over a time.
It is a component: put it on the entity it should change.

**Step 1: move something.**

```rust
use bevy_ps2::{Ease, Repeat, Tween};

commands.spawn((
    Quad { size: Vec2::splat(48.0), color: Color(255, 200, 40) },
    // From the left edge to the middle in half a second.
    Tween::translate(Vec3::new(-400.0, 0.0, 0.0), Vec3::ZERO, 0.5),
));
```

No system of yours is needed. The first frame shows the start, and the tween ends
exactly on its end, in the frame in which its time is up.

**Step 2: choose what it changes.** One constructor for each kind:

| Constructor | Changes | On |
|---|---|---|
| `Tween::translate(from, to, seconds)` | `Transform::translation` (`Vec3`) | anything |
| `Tween::scale(from, to, seconds)` | `Transform::scale` (`Vec3`) | anything; a quad, sprite or text grows about its middle |
| `Tween::rotate(from, to, seconds)` | `Transform::rotation` (`Quat`), the short way round | 3D meshes; quads, sprites and text are never drawn turned |
| `Tween::tint(from, to, seconds)` | the colour (`Color`) | `Quad`, `Text`, `Mesh3d`; the tint of a `Sprite` |
| `Tween::fade(from, to, seconds)` | the opacity, 0 to 255 | `Sprite`; `Mesh3d` with `AlphaMode::Blend` |
| `Tween::value(from, to, seconds)` | nothing: a number (`f32`) the game reads | see step 6 |

An entity can carry one tween of each kind at once: slide in *and* fade in.

**Step 3: give it a curve.** `.ease(...)` sets the shape of the way. The curves are
Bevy's (`bevy_curve::EaseFunction`, exported as [`Ease`](reference.md#ease)):

```rust
Tween::translate(from, to, 0.5).ease(Ease::BackOut)
```

| Curve | In | Out | InOut |
|---|---|---|---|
| `Linear` | a steady pace | | |
| `Quadratic…` | starts slowly | ends slowly | both |
| `Cubic…` | the same, more so | | |
| `Back…` | steps back first, then goes | goes a little too far and comes back | both |
| `Bounce…` | hops, then goes | drops onto the end like a ball | both |
| `Elastic…` | winds up like a spring | shoots past the end and settles | both |

`Out` curves suit things that arrive (a menu sliding in), `In` curves things that leave,
`InOut` things that go from one resting place to another. Back and elastic curves leave
the range between start and end for a moment; colours and opacity stop at 0 and 255.
Bevy's other curves (`Sine…`, `Quartic…`, `Quintic…`, `Circular…`, `Exponential…`,
`SmoothStep`, `Steps`) work too. `examples/tweens` shows the sixteen above side by side.

**Step 4: add steps.** `.then(to, seconds)` goes on from where the last step ended,
`.wait(seconds)` stays there; an `.ease(...)` belongs to the step before it.

```rust
// In with an overshoot, stay a second, drop out.
Tween::translate(Vec3::new(-400.0, 0.0, 0.0), Vec3::ZERO, 0.5)
    .ease(Ease::BackOut)
    .wait(1.0)
    .then(Vec3::new(0.0, -300.0, 0.0), 0.4)
    .ease(Ease::QuadraticIn)
```

A tween holds up to four steps (`bevy_ps2::tween::STEPS`); a fifth panics where the
tween is built. That keeps a tween a fixed size, with nothing allocated.

**Step 5: repeat it.** `.repeat(Repeat::Loop)` starts again from the beginning for
ever; `.repeat(Repeat::PingPong)` runs back the way it came and forwards again.
`Repeat::Once` is what a tween does unless told otherwise.

**Step 6: know when it is over.** A tween played once reports it:

```rust
use bevy_ps2::tween::Translation;

fn remove_landed(shots: Query<(Entity, &Tween<Translation>), With<Shot>>, mut commands: Commands) {
    for (shot, flight) in &shots {
        if flight.just_finished() {
            commands.entity(shot).despawn();
        }
    }
}
```

`just_finished()` is true in exactly one `Update`, `finished()` from then on. The type
says which tween is meant: `Tween<Translation>`, `Tween<Rotation>`, `Tween<Scale>`,
`Tween<Tint>`, `Tween<Opacity>` (all in `bevy_ps2::tween`) and `Tween<f32>`. A finished
tween stays on its entity and costs next to nothing; `restart()` plays it again, and
inserting a new `Tween` of the same kind replaces it.

**A number of your own.** `Tween::value` changes nothing by itself. Read it with `get()`
and do what you like with it: the length of a bar, a camera's field of view, the pitch
of a sound, an angle of more than half a turn.

```rust
commands.spawn((Bar, Quad { .. }, Tween::value(0.0, 300.0, 2.5).ease(Ease::CubicInOut)));

fn grow(mut bars: Query<(&Tween<f32>, &mut Quad), With<Bar>>) {
    for (tween, mut quad) in &mut bars {
        if quad.size.x != tween.get() {
            quad.size.x = tween.get();
        }
    }
}
```

Good to know:

- Tweens, delays and cooldowns move after the game's `Update` systems, by the frame's
  `Time::delta()`. What a system reads in `Update` is what the last frame showed.
- Something spawned without a `Transform` gets one at the middle of the screen until
  its tween first writes to it, later in the same frame; nothing is drawn in between.
- A tween writes its value every frame while it runs. If a system of yours writes the
  same field, the tween wins. Remove the tween (`commands.entity(e).remove::<Tween<Translation>>()`)
  to take the entity back.
- A tween kept somewhere else than on an entity (in a resource, inside a component)
  moves when you call `tick(time.delta_secs())`, which also returns the value.
- For an easing curve without a tween: `bevy_ps2::tween::ease_at(Ease::CubicOut, t)`.

## 7. Random numbers

[`Rng`](reference.md#rng) is a small generator of random numbers, there as a resource
in every game:

```rust
use bevy_ps2::Rng;

fn scatter(mut rng: ResMut<Rng>, mut commands: Commands) {
    for _ in 0..12 {
        let at = Vec2::new(rng.range(-300.0, 300.0), rng.range(-200.0, 200.0));
        let color = *rng.choose(&PALETTE).unwrap_or(&WHITE);
        commands.spawn((Quad { size: Vec2::splat(6.0), color }, Transform::from_xyz(at.x, at.y, 0.0)));
    }
}
```

| Method | Gives |
|---|---|
| `next_u32()` | any `u32` but 0 |
| `next_f32()` | 0 up to, not including, 1 |
| `below(count)` | a whole number, 0 up to, not including, `count` |
| `range(low, high)` | an `f32`, `low` up to, not including, `high` |
| `chance(probability)` | `true` that often: `chance(0.25)` one time in four |
| `choose(&slice)` | one element, `None` if there are none |
| `shuffle(&mut slice)` | the slice in a random order |
| `seed(number)` | starts the sequence again from that seed |

**The same seed gives the same numbers, on the console, on a PC and on the web.** The
plugin's generator always starts from the same seed (`Rng::SEED`), so a game that never
seeds it plays out the same way every time. That is what checks need; see
[Testing a game](testing.md). For a game that differs from run to run, seed it with
something the player decides without knowing, such as the frame in which START was
first pressed:

```rust
fn start(stats: Res<FrameStats>, mut rng: ResMut<Rng>) {
    rng.seed(stats.frame);
}
```

A generator of your own, apart from the plugin's (one for the level's layout, one for
effects, so that an extra spark does not move a wall): `Rng::new(seed)`, kept in a
resource or a component of yours.

The algorithm is xorshift32 (Marsaglia, shifts 13, 17 and 5): three shifts and three
exclusive-ors on one 32-bit number. It goes through all 2^32 - 1 numbers before it
repeats. It is good for games and fast on this CPU; it is not for anything that must
not be guessed. `next_u32`, `below`, `choose` and `shuffle` use whole-number arithmetic
only and are the same everywhere. `next_f32` is too (24 bits, exactly). `range`
multiplies and adds floats, where the console's arithmetic can differ from a PC's in
the last bit (see [Three platforms](PLATFORMS.md)); where a check compares positions
exactly, place things with `below`.

## What has not been done

- Nothing on this page has run on a console yet. What that run should look at is listed
  for whoever does it; until then, treat the costs as unknown.
- 2D things are not drawn turned, so `Tween::rotate` shows only on 3D meshes.
- There is no tween for a custom field other than through `Tween::value`, and no
  events: a finished tween, delay or cooldown is asked, not told.

## The features of this chapter, one by one

### Timers, delays and cooldowns

#### What it is

Three ways to wait. Bevy's `Timer` counts up to a length of time, once or again and
again, and the game moves it on itself. A [`Delay`](reference.md#delay) is one wait on
an entity; a [`Cooldown`](reference.md#cooldown) is the wait between two uses of
something, such as a shot. The plugin counts those two for you.

#### Turn it on

Put a `Delay` or a `Cooldown` on an entity: the plugin moves them on once a frame, after
the game's `Update` systems. Their code is only part of a game that makes one. A `Timer`
is a plain value from `bevy_time`: keep it in a resource or a component and call `tick`.

#### Smallest example

```rust
use bevy_ps2::{Cooldown, Delay};

commands.spawn((Bomb, Delay::new(3.0)));        // goes off in three seconds
commands.spawn((Player, Cooldown::new(0.4)));   // one shot every 0.4 seconds at most

fn explode(bombs: Query<(Entity, &Delay), With<Bomb>>, mut commands: Commands) {
    for (bomb, delay) in &bombs {
        if delay.just_finished() {
            commands.entity(bomb).despawn();
        }
    }
}
```

#### Settings and defaults

There are no defaults: each takes its length in seconds.

| Setting | What it is |
|---|---|
| `Delay::new(seconds)` | Counts down once. `just_finished()` is true in one frame, `finished()` from then on |
| `Delay::remaining()`, `fraction()`, `restart()` | Seconds left; 0 to 1; the same wait again |
| `Cooldown::new(seconds)` | Ready at first. `trigger()` uses it if it is ready and says whether it was |
| `Cooldown::ready()`, `fraction()`, `reset()` | Asks without using it; 0 (just used) to 1, for a reload bar; ready at once |
| `tick(delta)` on either | Only for one kept in a resource or inside a component of yours |
| `Timer::from_seconds(seconds, TimerMode::Once)` or `Repeating` | Bevy's timer; nothing ticks it but the game |
| `commands.delayed().secs(seconds)` | Bevy's delayed commands: any commands after a wait. Allocates a small queue each call |

#### Blender properties

None: this is set in code.

#### Example program

- [`tweens`](#the-tweens-example): a delay, a cooldown on a button, a Bevy `Timer` and
  Bevy's delayed commands, each checked.
- [`gleamway`](examples/gleamway.md): delays and cooldowns inside a whole small game.

#### Used in

Every example in which `Delay`, `Cooldown` or `Timer` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Delay` at `examples/gleamway/src/world.rs` line 427; `Cooldown` at line 321 |  |
| [`tweens`](#the-tweens-example) | `Delay` at `examples/tweens/src/lib.rs` line 247; `Cooldown` at line 236; `Timer` at line 145 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. They pass their checks on
  a PC and on the web.
- An entity can carry one `Delay` and one `Cooldown`. A second one lives inside a
  component of the game's own and is ticked by the game.
- They follow `Time`: pause or slow Bevy's `Time<Virtual>` and they stop or slow with it.
- There are no messages: a finished delay or a ready cooldown is asked, not told.
- Nothing is allocated per frame or per `Delay`.

#### Guide and reference

- Guide: [Time: 2. Timers](#2-timers), [4. Delays](#4-delays),
  [5. Cooldowns](#5-cooldowns)
- Reference: [`Delay`](reference.md#delay), [`Cooldown`](reference.md#cooldown)
- Related features: [Tweens](#tweens), [Fixed steps](#fixed-steps), [Pause](ui.md#pause)

### Fixed steps

#### What it is

Systems in Bevy's `FixedUpdate` schedule run at a rate of their own, not once a frame.
Bevy counts the time that has passed and runs the schedule as often as it takes to keep
up: not at all, once, or several times in a frame. Use it for rules that must come out the
same at 50 Hz and at 60 Hz: physics with a fixed step, a tick-based game.

#### Turn it on

Add systems to `FixedUpdate`. The schedule and its clock come with `Ps2Plugin`; the game's
`Cargo.toml` needs `bevy_time` to name `Time` and `Fixed`. Set the length of a step by
inserting a `Time::<Fixed>`.

#### Smallest example

```rust
use bevy_time::{Fixed, Time};
use core::time::Duration;

App::new()
    .add_plugins(Ps2Plugin)
    // 25 steps a second: one every 40 ms.
    .insert_resource(Time::<Fixed>::from_duration(Duration::from_millis(40)))
    .add_systems(FixedUpdate, simulate)
    .add_systems(Update, show)
    .run();

fn simulate(time: Res<Time>) {
    // In FixedUpdate, `Time` is the fixed clock: delta_secs() is always 0.04 here.
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Time::<Fixed>::from_duration(duration)` | Bevy's own: 64 steps a second | The length of one step |
| `Res<Time<Fixed>>::overstep_fraction()` | | How far the next step is, 0 to 1: for smoothing what is drawn between two steps |
| [`Clock::Frame`](reference.md#clock) in `DisplaySettings` | `Clock::Real` | The plugin makes the step as long as a TV frame, so `FixedUpdate` runs exactly once per update |

#### Blender properties

None: this is set in code.

#### Example program

- [`tweens`](#the-tweens-example): counts its steps and checks that there is one for
  every 40 ms of `Time`.
- [`display`](display.md#the-display-example): with the frame clock, one step per update.

#### Used in

Every example in which `FixedUpdate` or `Fixed` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](camera.md#the-cameras-example) | `Fixed` at `examples/cameras/src/lib.rs` line 225 |  |
| [`display`](display.md#the-display-example) | `FixedUpdate` at `examples/display/src/lib.rs` line 95; `Fixed` at line 245 |  |
| [`gleamway`](examples/gleamway.md) | `Fixed` at `examples/gleamway/src/world.rs` line 347 |  |
| [`hopper`](examples/hopper.md) | `Fixed` at `examples/hopper/src/lib.rs` line 179 |  |
| [`tweens`](#the-tweens-example) | `FixedUpdate` at `examples/tweens/src/lib.rs` line 172; `Fixed` at line 167 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet** (the checks pass on a PC
  and on the web).
- Give the step as a `Duration`. `Time::<Fixed>::from_hz` and `from_seconds` take 64-bit
  floats, which the console has to work out in software.
- The steps do not line up with the frames: at 25 steps a second a 50 Hz game steps every
  second frame, a 60 Hz game in five frames out of twelve.
- A game that is too slow has to run more steps a frame to keep up. Keep a step's work
  well inside the frame.
- `just_pressed` is true for one frame, which may hold no step or two: read the buttons
  in `Update`, keep what was asked for in a resource, act on it in `FixedUpdate`.

#### Guide and reference

- Guide: [Time: 3. Fixed steps](#3-fixed-steps)
- Reference: [`Clock`](reference.md#clock), [`Ps2Plugin`](reference.md#ps2plugin)
- Related features: [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame),
  [Timers, delays and cooldowns](#timers-delays-and-cooldowns)

### Tweens

#### What it is

A [`Tween`](reference.md#tween) takes something from one state to another over a time:
a thing slides in, grows, turns, changes colour or fades. It moves along one of Bevy's
easing curves ([`Ease`](reference.md#ease)), can have up to four steps, and can repeat.

#### Turn it on

Put a `Tween` on the entity it should change; no system of yours is needed. The code for a
kind of tween is only part of a game that makes one. An entity can carry one tween of each
kind at once.

#### Smallest example

```rust
use bevy_ps2::{Ease, Tween};

commands.spawn((
    Quad { size: Vec2::splat(48.0), color: Color(255, 200, 40) },
    // From the left edge to the middle in half a second, with a small overshoot.
    Tween::translate(Vec3::new(-400.0, 0.0, 0.0), Vec3::ZERO, 0.5).ease(Ease::BackOut),
));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Tween::translate`, `scale`, `rotate` `(from, to, seconds)` | | Change the `Transform`'s translation, scale or rotation |
| `Tween::tint(from, to, seconds)` | | The colour of a `Quad`, `Text` or `Mesh3d`, the tint of a `Sprite` |
| `Tween::fade(from, to, seconds)` | | Opacity, 0 to 255: a `Sprite`, or a `Mesh3d` with `AlphaMode::Blend` |
| `Tween::value(from, to, seconds)` | | Changes nothing: a number the game reads with `get()` |
| `.ease(Ease)` | `Ease::Linear` | The curve of the step added last |
| `.then(to, seconds)`, `.wait(seconds)` | | Another step from where the last ended, or a stay there |
| `.repeat(Repeat)` | `Repeat::Once` | [`Repeat`](reference.md#repeat): `Once`, `Loop` or `PingPong` |
| `just_finished()`, `finished()`, `restart()` | | Asked on `Tween<Translation>` and the other kinds in `bevy_ps2::tween` |

#### Blender properties

None: this is set in code.

#### Example program

- [`tweens`](#the-tweens-example): sixteen easing curves side by side, a sequence of
  steps, a tween that repeats.
- [`gleamway`](examples/gleamway.md): tweens in a whole small game.

#### Used in

Every example in which `Tween`, `Ease` or `Repeat` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Tween` at `examples/gleamway/src/world.rs` line 443; `Ease` at line 425; `Repeat` at line 445 |  |
| [`tiles`](examples/tiles.md) | `Repeat` at `examples/tiles/src/lib.rs` line 656 |  |
| [`tweens`](#the-tweens-example) | `Tween` at `examples/tweens/src/lib.rs` line 216; `Ease` at line 59; `Repeat` at line 218 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. What it costs there is
  not known.
- At most four steps (`bevy_ps2::tween::STEPS`); a fifth panics where the tween is built.
  That keeps a tween a fixed size, with nothing allocated.
- 2D things are never drawn turned, so `Tween::rotate` shows only on 3D meshes.
- While it runs a tween writes its value every frame, over what a system of the game
  wrote to the same field. Remove the tween to take the entity back.
- There are no messages: a finished tween is asked, not told.

#### Guide and reference

- Guide: [Time: 6. Tweens](#6-tweens)
- Reference: [`Tween`](reference.md#tween), [`Ease`](reference.md#ease),
  [`Repeat`](reference.md#repeat)
- Related features: [Timers, delays and cooldowns](#timers-delays-and-cooldowns),
  [Fades between screens](ui.md#fades-between-screens), [Sprite sheets and animation](2d.md#sprite-sheets-and-animation)

### Random numbers that repeat

#### What it is

[`Rng`](reference.md#rng) is a small seeded generator of random numbers. The same seed
gives the same numbers on the console, on a PC and on the web, so a game plays out the
same way in every run: that is what checks and recorded input need.

#### Turn it on

Nothing to do: the plugin inserts an `Rng` resource in every game, always started from
`Rng::SEED`. Ask for it with `ResMut<Rng>`. For a generator of your own (one for the
level's layout, one for effects), keep an `Rng::new(seed)` in a resource or a component.

#### Smallest example

```rust
use bevy_ps2::Rng;

fn scatter(mut rng: ResMut<Rng>, mut commands: Commands) {
    for _ in 0..12 {
        let at = Vec2::new(rng.range(-300.0, 300.0), rng.range(-200.0, 200.0));
        commands.spawn((Quad { size: Vec2::splat(6.0), color: GOLD }, Transform::from_xyz(at.x, at.y, 0.0)));
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `seed(number)` | `Rng::SEED` | Starts the sequence again from that seed (0 counts as `Rng::SEED`) |
| `next_u32()` | | Any `u32` but 0 |
| `next_f32()` | | 0 up to, not including, 1 |
| `below(count)` | | A whole number, 0 up to, not including, `count` |
| `range(low, high)` | | An `f32`, `low` up to, not including, `high` |
| `chance(probability)` | | `true` that often: `chance(0.25)` one time in four |
| `choose(&slice)`, `shuffle(&mut slice)` | | One element (`None` if there are none); a random order |

For a game that differs from run to run, seed it with something the player decides
without knowing: `rng.seed(stats.frame)` in the frame START was first pressed.

#### Blender properties

None: this is set in code.

#### Example program

- [`tweens`](#the-tweens-example): stars placed by the seeded generator, and checked.
- [`sparks`](particles.md#the-sparks-example): launches its sparks with an `Rng` seeded in `main`.
- [`gleamway`](examples/gleamway.md): the generator in a whole small game.

#### Used in

Every example in which `Rng` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`forage`](examples/forage.md) | `Rng` at `examples/forage/src/lib.rs` line 193 |  |
| [`gleamway`](examples/gleamway.md) | `Rng` at `examples/gleamway/src/world.rs` line 585 |  |
| [`sparks`](particles.md#the-sparks-example) | `Rng` at `examples/sparks/src/lib.rs` line 79 |  |
| [`tweens`](#the-tweens-example) | `Rng` at `examples/tweens/src/lib.rs` line 362 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The algorithm is xorshift32 (shifts 13, 17 and 5; a period of 2^32 - 1): good for games,
  not for anything that must not be guessed.
- `next_u32`, `below`, `choose`, `shuffle` and `next_f32` give exactly the same on every
  platform. `range` multiplies and adds floats, which can differ in the last bit on the
  console: where a check compares positions exactly, place things with `below`.

#### Guide and reference

- Guide: [Time: 7. Random numbers](#7-random-numbers)
- Reference: [`Rng`](reference.md#rng)
- Related features: [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere),
  [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves),
  [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame)

## The examples of this chapter

### The `tweens` example

#### What it shows

Time helpers on one screen: sixteen easing curves side by side, a sequence, a delay, a
cooldown on a button, fixed steps, and stars placed by the seeded random number generator.

#### Picture

![The example tweens on screen](images/examples/tweens.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc tweens --run` |
| In a browser | `./x web tweens --run` |
| On a console | `./x ps2 tweens --release --run` |
| Its checks | `./x pc tweens --test`, `./x web tweens --test`, `./x ps2 tweens --release --test` |

#### Controls

Cross, held: fire, twice a second at most. In a test and on a console Cross counts as held
for the first seconds.

#### What it checks

21 checks in a run on a PC (`./x pc tweens --test`); the program prints each with `ok` or
`FAIL`:

- Time matches the frame count
- FixedUpdate ran once for every 40 ms of Time
- which is about one run for every 2 frames at 50 Hz, 2.4 at 60 Hz
- a repeating Timer beat once for every 250 ms
- all 16 quads are where their curves say
- the linear one by plain arithmetic, the quadratic one by its square
- a finished Tween<f32> holds its end exactly, and the bar took it
- the sequence is on the step the clock says, and loops
- the sprite's opacity follows its tween
- the title's colour is between gold and blue, as far as the clock says
- the cube is turned as far as its curve says
- holding the button fired a shot every half second, not more
- shots are removed when their tween finishes; one or two are in flight
- a shot in flight has two tweens at work: its place and its colour
- the delay ran out once
- twelve stars are where the seeded generator puts them on every platform
- and have popped up to full size
- the generator's numbers are the known ones
- Bevy's delayed command was carried out
- the bar is drawn at its full length
- everything is drawn

The source has 22 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 191 |
| [Sprites](2d.md#sprites) | `Sprite` at `src/lib.rs` line 273 |
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 181 |
| [Sprite sheets and animation](2d.md#sprite-sheets-and-animation) | `Repeat` at `src/lib.rs` line 218 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 164 |
| [Several cameras and glides between them](camera.md#several-cameras-and-glides-between-them) | `Ease` at `src/lib.rs` line 59 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 309 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 309; `GamepadButton` at line 313 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 310 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 290; `Camera3d` at line 285 |
| [Particles](particles.md#particles-2) | `Rng` at `src/lib.rs` line 362 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 485 |
| [Timers, delays and cooldowns](#timers-delays-and-cooldowns) | `Delay` at `src/lib.rs` line 247; `Cooldown` at line 236; `Timer` at line 145 |
| [Fixed steps](#fixed-steps) | `FixedUpdate` at `src/lib.rs` line 172; `Fixed` at line 167 |
| [Tweens](#tweens) | `Tween` at `src/lib.rs` line 216; `Ease` at line 59; `Repeat` at line 218 |
| [Random numbers that repeat](#random-numbers-that-repeat) | `Rng` at `src/lib.rs` line 362 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Cooldown`](reference.md#cooldown), [`Delay`](reference.md#delay),
  [`Display`](reference.md#display), [`Ease`](reference.md#ease),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Repeat`](reference.md#repeat), [`Rng`](reference.md#rng),
  [`Sprite`](reference.md#sprite), [`Text`](reference.md#text),
  [`Tween`](reference.md#tween). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/tweens/src/lib.rs`.

#### See also

- Guide: [Time, tweens and random numbers](time.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
