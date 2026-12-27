# Time, tweens and random numbers

What a game needs to make things happen *over time* and *by chance*: the frame's time,
Bevy's timers and fixed steps, delays, cooldowns, tweens along easing curves, and a
seeded random number generator. `examples/tweens` shows all of it on one screen and is
the place to copy from:

```sh
./x pc tweens --test     # or: ./x web tweens --run, ./x ps2 tweens --release --run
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

A paused clock stops what moves by `Time` (tweens, delays, cooldowns, animations,
`Rotate`, `FixedUpdate`). It does not stop your own systems, and it does not keep
messages: one written during a pause is gone after two frames, as always. The whole
recipe, with states: [Pausing a game](lifecycle/pause.md#pausing-a-game).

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
`Time`, on a PC and on the web. Where `FixedUpdate` sits in the frame, and what a pause
does to it: [Time and the fixed frame](lifecycle/fixed-frame.md).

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
