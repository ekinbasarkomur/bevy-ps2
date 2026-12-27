# Tweens and random numbers

Two helpers for things that move and things that vary: a tween slides a value from one
number to another over a time, with a curve; a random number generator that repeats
gives the same game every run, so a game can test itself. The `tweens` example shows
both, with the timers of the chapter.

## Tweens

A menu that slides in, a pickup that pops, a title that changes colour: each goes from
one state to another over a time. Written by hand that is a timer, a formula and a
system for every one of them. A [`Tween`](../reference.md#tween) is all three as one
component: put it on the entity it should change.

### Move something

From `examples/tweens/src/lib.rs`, lines 210-219:

```rust
        commands.spawn((
            Row(row),
            Quad {
                size: Vec2::splat(9.0),
                color: STARS[row % 4],
            },
            Tween::translate(Vec3::new(FROM, y, 1.0), Vec3::new(TO, y, 1.0), ONE_WAY)
                .ease(ease)
                .repeat(Repeat::PingPong),
        ));
```

This is one of the sixteen small squares. `Tween::translate(from, to, seconds)` moves
the entity from one place to another, here from x = -110 to x = 190 in 2 seconds. No
system of yours is needed, and the quad needs no `Transform` of its own: a `Quad`
brings one, and the tween writes to it. The first frame shows the start, and a tween
ends exactly on its end, in the frame in which its time is up. The two lines after it
are explained below: the curve, and what happens at the end.

### What it changes

One constructor for each kind:

| Constructor | Changes | On |
|---|---|---|
| `Tween::translate(from, to, seconds)` | `Transform::translation` (`Vec3`) | anything with a `Transform` |
| `Tween::scale(from, to, seconds)` | `Transform::scale` (`Vec3`) | anything with a `Transform`; a quad, sprite or text grows about its middle |
| `Tween::rotate(from, to, seconds)` | `Transform::rotation` (`Quat`), the short way round | 3D meshes; quads, sprites and text are never drawn turned |
| `Tween::tint(from, to, seconds)` | the colour (`Color`) | `Quad`, `Text`, `Mesh3d`; the tint of a `Sprite` |
| `Tween::fade(from, to, seconds)` | the opacity, 0 to 255 | `Sprite`; `Mesh3d` with `AlphaMode::Blend` |
| `Tween::value(from, to, seconds)` | nothing: a number (`f32`) the game reads | see [A number of your own](#a-number-of-your-own) |

An entity can carry one tween of each kind at once. A shot of `examples/tweens` flies
and changes colour:

From `examples/tweens/src/lib.rs`, lines 326-340:

```rust
            commands.spawn((
                Shot,
                Quad {
                    size: Vec2::new(14.0, 6.0),
                    color: GOLD,
                },
                Transform::from_xyz(20.0, -105.0, 1.0),
                Tween::translate(
                    Vec3::new(20.0, -105.0, 1.0),
                    Vec3::new(300.0, -105.0, 1.0),
                    FLIGHT,
                )
                .ease(Ease::QuadraticOut),
                Tween::tint(GOLD, RED, FLIGHT),
            ));
```

### Curves

`.ease(...)` sets the shape of the way. The curves are Bevy's
(`bevy_curve::EaseFunction`, exported as [`Ease`](../reference.md#ease)). Without
`.ease`, a tween is `Ease::Linear`: a steady pace.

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
`SmoothStep`, `Steps`) work too.

![The sixteen squares spread out between the two lines, each at a different place](../images/time/curves-as-they-are.png)
![The sixteen squares in one straight column](../images/time/curves-all-linear.png)
*Frame 60 of `examples/tweens`, 1.2 seconds in. Above, as it is: every row along its
own curve. Below, with the line `.ease(ease)` deleted: all sixteen keep a steady pace
and stay in a column.*

### Steps

`.then(to, seconds)` goes on from where the last step ended, `.wait(seconds)` stays
there. An `.ease(...)` belongs to the step before it. The square at the bottom of the
example runs round four corners, each side along another curve:

From `examples/tweens/src/lib.rs`, lines 260-267:

```rust
        Tween::translate(PATH[0], PATH[1], 0.5)
            .ease(Ease::QuadraticInOut)
            .then(PATH[2], 0.5)
            .ease(Ease::BackOut)
            .then(PATH[3], 0.5)
            .ease(Ease::BounceOut)
            .then(PATH[0], 0.5)
            .repeat(Repeat::Loop),
```

A tween holds up to four steps (`bevy_ps2::tween::STEPS`); a fifth panics where the
tween is built. That keeps a tween a fixed size, with nothing allocated.
`examples/gleamway` needs steps for another reason: a rotation tween goes the short way
round, so a whole turn is three steps of a third each.

From `examples/gleamway/src/world.rs`, lines 468-477:

```rust
            // A turn in three steps of a third: a rotation tween goes the short way round.
            let third = |n: f32| Quat::from_rotation_y(n * core::f32::consts::TAU / 3.0);
            commands.spawn((
                Glint,
                Mesh3d::new(kept.glint, GOLD),
                things(Collider::sphere(0.55)),
                Tween::rotate(third(0.0), third(1.0), 0.5)
                    .then(third(2.0), 0.5)
                    .then(third(3.0), 0.5)
                    .repeat(Repeat::Loop),
```

### Repeating

`.repeat(Repeat::Loop)` starts again from the beginning for ever;
`.repeat(Repeat::PingPong)` runs back the way it came and forwards again.
[`Repeat::Once`](../reference.md#repeat) is what a tween does unless told otherwise. The
example's sprite fades out and in, and its title goes from gold to blue and back:

From `examples/tweens/src/lib.rs`, lines 272-281:

```rust
    commands.spawn((
        Sprite::new(white, Vec2::splat(28.0)),
        Transform::from_xyz(40.0, -160.0, 1.0),
        Tween::fade(255, 0, 1.0).repeat(Repeat::PingPong),
    ));
    commands.spawn((
        Title,
        words("TWEENS", 2, GOLD, 60.0, -170.0),
        Tween::tint(GOLD, BLUE, 1.5).repeat(Repeat::PingPong),
    ));
```

### Knowing when it is over

A tween played once reports it. The type says which tween is meant: the shot above has
two, and its flight is the `Tween<Translation>`.

From `examples/tweens/src/lib.rs`, lines 346-357:

```rust
fn land(
    mut commands: Commands,
    mut counts: ResMut<Counts>,
    shots: Query<(Entity, &Tween<Translation>), With<Shot>>,
) {
    for (shot, flight) in &shots {
        if flight.just_finished() {
            counts.landed += 1;
            commands.entity(shot).despawn();
        }
    }
}
```

`just_finished()` is true in exactly one `Update`, `finished()` from then on. The kinds
are `Tween<Translation>`, `Tween<Rotation>`, `Tween<Scale>`, `Tween<Tint>`,
`Tween<Opacity>` (all in `bevy_ps2::tween`) and `Tween<f32>`. A finished tween stays on
its entity and costs next to nothing; `restart()` plays it again, and inserting a new
`Tween` of the same kind replaces it. A tween that loops never finishes.

### A number of your own

`Tween::value` changes nothing by itself. Read it with `get()` and do what you like
with it: the length of a bar, a camera's field of view, the pitch of a sound, an angle
of more than half a turn. The example's VALUE bar is a quad with such a tween,
`Tween::value(0.0, VALUE, VALUE_SECONDS).ease(Ease::CubicInOut)`, and a system that
makes the number the bar's length:

From `examples/tweens/src/lib.rs`, lines 402-407:

```rust
    for (tween, mut at, mut quad) in &mut value {
        // Once the tween has finished there is nothing new to write.
        if quad.size.x != tween.get() {
            bar(tween.get(), &mut at, &mut quad);
        }
    }
```

### Good to know

- Tweens move after the game's `Update` systems, by the frame's `Time::delta()`, like
  delays and cooldowns. What a system reads in `Update` is what the last frame showed.
- `translate`, `scale` and `rotate` need a `Transform` on the entity. A `Quad`, a
  `Sprite`, a `Text` and a `Mesh3d` bring one (at the middle of the screen, until the
  tween first writes to it later in the same frame; nothing is drawn in between). An
  entity with nothing but a marker and a `Tween::translate` is not moved (`advance` of
  `Translation` in `crates/bevy_ps2/src/tween.rs` asks for both).
- A tween writes its value every frame while it runs. If a system of yours writes the
  same field, the tween wins. Remove the tween
  (`commands.entity(e).remove::<Tween<Translation>>()`) to take the entity back.
- A tween kept somewhere else than on an entity (in a resource, inside a component)
  moves when you call `tick(time.delta_secs())`, which also returns the value. The
  first call does not move it: it gives the start.
- For an easing curve without a tween: `bevy_ps2::tween::ease_at(Ease::CubicOut, t)`.
  The example's checks use it to work out where each square should be.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Tween::translate`, `scale`, `rotate` `(from, to, seconds)` | | Change the `Transform`'s translation, scale or rotation |
| `Tween::tint(from, to, seconds)` | | The colour of a `Quad`, `Text` or `Mesh3d`, the tint of a `Sprite` |
| `Tween::fade(from, to, seconds)` | | Opacity, 0 to 255: a `Sprite`, or a `Mesh3d` with `AlphaMode::Blend` |
| `Tween::value(from, to, seconds)` | | Changes nothing: a number the game reads with `get()` |
| `.ease(Ease)` | `Ease::Linear` | The curve of the step added last |
| `.then(to, seconds)`, `.wait(seconds)` | | Another step from where the last ended, or a stay there. Four steps at most |
| `.repeat(Repeat)` | `Repeat::Once` | [`Repeat`](../reference.md#repeat): `Once`, `Loop` or `PingPong` |
| `get()`, `seconds()` | | The value now; the seconds all steps take together |
| `just_finished()`, `finished()`, `restart()` | | Asked on `Tween<Translation>` and the other kinds in `bevy_ps2::tween` |

### Try changing

Edits to `examples/tweens/src/lib.rs`, as above.

| Change | What you see | What the checks report |
|---|---|---|
| Delete the line `.ease(ease)` under `Tween::translate` in the loop over `CURVES` | All sixteen squares move together in one column, at a steady pace (the pictures under [Curves](#curves)) | 19 passed, 2 failed: "all 16 quads are where their curves say" and "the linear one by plain arithmetic, the quadratic one by its square" |
| In the same tween, `.repeat(Repeat::PingPong)` becomes `.repeat(Repeat::Loop)` | Each square runs to the right line and jumps back to the left one | The same 2 fail |
| Give the path a fifth step: a line `.then(PATH[1], 0.5)` before `.repeat(Repeat::Loop)` | Nothing: the program stops in `setup` | No check line; the run prints `panicked at crates/bevy_ps2/src/tween.rs` ... `a Tween holds at most 4 steps` |
| `const VALUE_SECONDS: f32 = 2.5;` becomes `10.0` | The VALUE bar takes ten seconds to grow | 19 passed, 2 failed at frame 200: "a finished Tween<f32> holds its end exactly, and the bar took it" and "the bar is drawn at its full length" |
| In `fire`, delete the line `Transform::from_xyz(20.0, -105.0, 1.0),` of the shot | Nothing different: the `Quad` brings a `Transform`, and the tween puts it in place before anything is drawn | All 21 checks still pass |
| In `land`, delete the line `commands.entity(shot).despawn();` | Red shots pile up at the right end of their flight | 19 passed, 2 failed: "shots are removed when their tween finishes; one or two are in flight" and "a shot in flight has two tweens at work: its place and its colour" |

### Common mistakes

- **A quad, a sprite or a text does not turn**: 2D things are never drawn turned, so
  `Tween::rotate` shows only on 3D meshes.
- **A fade does nothing on a mesh**: the mesh is not `AlphaMode::Blend`. `Tween::fade`
  on a `Quad` or a `Text` does nothing either: they have no opacity. Fade a `Sprite`.
- **A turn of more than half a circle goes the wrong way**: a rotation tween takes the
  short way round. Use steps of less than half a turn, or tween an angle with
  `Tween::value` and make the rotation from it.
- **The entity snaps back when moved by hand**: its tween is still running and writes
  every frame. Remove the tween first.
- **A panic "a Tween holds at most 4 steps"**: a fifth `.then` or `.wait`. Start a
  second tween when the first has `just_finished()`.
- **`just_finished()` never comes**: the tween repeats. Only a `Repeat::Once` tween
  finishes.

### Used in

Every example in which `Tween`, `Ease` or `Repeat` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Tween` at `examples/gleamway/src/world.rs` line 461; `Ease` at line 443; `Repeat` at line 463 | A stone that swells and shrinks, glints that turn in three steps, a gate that sinks, a pickup that pops |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `Tween` at `examples/lifecycle/src/lib.rs` line 589; `Repeat` at line 589 | A square that slides to and fro and stands still in a pause |
| [`tiles`](../examples/tiles.md) | `Repeat` at `examples/tiles/src/lib.rs` line 656 | `Repeat::Once` on a sprite animation: the same enum, for an animation that plays once |
| [`tweens`](#the-tweens-example) | `Tween` at `examples/tweens/src/lib.rs` line 216; `Ease` at line 59; `Repeat` at line 218 | All six kinds, sixteen curves, a path of four steps, `Loop` and `PingPong` |

### What it costs

- Console status: **passed on a console**, in `tweens` (27 December 2026). What it costs there is
  not known.
- A tween is a fixed size and nothing is allocated per frame. Each kind is moved by a
  job of its own, which is only part of a game that makes a tween of that kind.
- A finished tween is not written to and its entity is not marked as changed.
- There are no messages: a finished tween is asked, not told. And there is no tween for
  a field of your own other than through `Tween::value`.

## Random numbers that repeat

Where a star appears, which way a spark flies, what an enemy does next: games roll dice
all the time. [`Rng`](../reference.md#rng) is a small generator of random numbers with one
property that matters more than any other here: **the same seed gives the same numbers,
on the console, on a PC and on the web.** A game that never seeds it plays out the same
way in every run, which is what checks and recorded input need.

It is there as a resource in every game. Ask for it with `ResMut<Rng>`:

From `examples/tweens/src/lib.rs`, lines 370-372:

```rust
    for _ in 0..STAR_COUNT {
        let at = PATCH + Vec2::new(rng.below(180) as f32, rng.below(66) as f32);
        let color = *rng.choose(&STARS).unwrap_or(&GOLD);
```

(`rng` is the `ResMut<Rng>` of the `scatter` system quoted under
[Delays](../time.md#delays).) Twelve stars, each at a whole number of pixels inside a patch of
180 by 66, each in one of four colours.

| Method | Gives |
|---|---|
| `next_u32()` | any `u32` but 0 |
| `next_f32()` | 0 up to, not including, 1 |
| `below(count)` | a whole number, 0 up to, not including, `count` (0 when `count` is 0) |
| `range(low, high)` | an `f32`, `low` up to, not including, `high` |
| `chance(probability)` | `true` that often: `chance(0.25)` one time in four |
| `choose(&slice)` | one element, `None` if there are none |
| `shuffle(&mut slice)` | the slice in a random order |
| `seed(number)` | starts the sequence again from that seed (0 counts as `Rng::SEED`) |

**Seeds.** The plugin's generator always starts from the same seed (`Rng::SEED`). A
game can start it from a seed of its own by inserting its own `Rng`, as
`examples/sparks` does:

From `examples/sparks/src/lib.rs`, lines 93-97:

```rust
    println!("sparks");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        .insert_resource(Rng::new(0x1234_ABCD))
```

For a game that differs from run to run, seed it with something the player decides
without knowing, such as the frame in which START was first pressed:
`rng.seed(stats.frame)` with the [`FrameStats`](../debugging/counters-and-example.md#frame-counters) resource.
No example does that, because the examples' checks want the same run every time.

A generator of your own, apart from the plugin's (one for the level's layout, one for
effects, so that an extra spark does not move a wall), is an `Rng::new(seed)` kept in a
resource or a component of yours.

**How it works, and what is exact.** The algorithm is xorshift32 (Marsaglia, shifts 13,
17 and 5): three shifts and three exclusive-ors on one 32-bit number. It goes through
all 2^32 - 1 numbers before it repeats. It is good for games and fast on this CPU; it
is not for anything that must not be guessed. `next_u32`, `below`, `choose` and
`shuffle` use whole-number arithmetic only and are the same everywhere. `next_f32` is
too (24 bits, exactly). `range` multiplies and adds floats, where the console's
arithmetic can differ from a PC's in the last bit (see
[Three platforms](../PLATFORMS.md)); where a check compares positions exactly, place
things with `below`, as the stars are. The example checks the numbers themselves
against known ones:

From `examples/tweens/src/lib.rs`, lines 637-650:

```rust
    let mut fresh = Rng::default();
    let mut marsaglia = Rng::new(2463534242);
    let mut deck = [0u8, 1, 2, 3, 4, 5, 6, 7];
    Rng::new(1).shuffle(&mut deck);
    println!("shuffled: {deck:?}");
    t.check(
        "the generator's numbers are the known ones",
        [fresh.next_u32(), fresh.next_u32(), fresh.next_u32()]
            == [3777279546, 2342155435, 1692513196]
            && marsaglia.next_u32() == 723471715
            && marsaglia.next_u32() == 2497366906
            && Rng::new(1).next_f32() == 1056.0 / 16777216.0
            && deck == SHUFFLED,
    );
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| The `Rng` resource | seeded with `Rng::SEED` (`0x2545_F491`) | The plugin's generator, in every game |
| `Rng::new(seed)` | | A generator of your own; the seed 0 is replaced by `Rng::SEED` |
| `seed(number)` | | Starts the sequence again |

### Try changing

Edits to `examples/tweens/src/lib.rs`, as above. The stars are in the bottom left
corner, from 1.5 seconds on.

| Change | What you see | What the checks report |
|---|---|---|
| In `scatter`, add `rng.seed(7);` after `counts.scatters += 1;` | The twelve stars are in other places, and in those places in every run (the pictures below) | 20 passed, 1 failed: "twelve stars are where the seeded generator puts them on every platform" |
| `rng.below(180) as f32, rng.below(66) as f32` becomes `rng.range(0.0, 180.0), rng.range(0.0, 66.0)` | Twelve stars in the same patch, now at fractions of a pixel | 20 passed, 1 failed: the same check, which holds whole numbers |
| `const STAR_COUNT: usize = 12;` becomes `13` | Does not build: the list `STAR_PLACES` of the checks has twelve places and its type says `STAR_COUNT` | No program: `error[E0308]: mismatched types`, "expected array `[(f32, f32); 13]`" |
| In `examples/sparks`, delete the line `.insert_resource(Rng::new(0x1234_ABCD))` | The fountain still plays the same in every run, with other sparks than before: the plugin's own generator starts from `Rng::SEED` (`Default for Rng` in `crates/bevy_ps2/src/random.rs`) | All 6 checks still pass |

![Twelve stars in the bottom left corner of the tweens example](../images/time/stars-as-they-are.png)
![The same screen with the twelve stars in other places](../images/time/stars-seed-7.png)
*Frame 150 of `examples/tweens`. Above, as it is: the stars where the plugin's own seed
puts them, in every run and on every platform. Below, with `rng.seed(7);` before the
loop (the first row): twelve other places, the same twelve every time.*

### Common mistakes

- **A check that passes on a PC fails on the console by a hair**: positions came from
  `range` or from other float arithmetic and were compared exactly. Use `below`, or
  compare with a tolerance.
- **One more spark and the whole level is laid out differently**: everything draws from
  the one resource, in the order the systems happen to ask. Give the layout a generator
  of its own.
- **The game is the same every time and should not be**: nothing seeds the generator.
  Seed it from the player's timing.
- **`rng.next_u32() % n`** for a number below `n`: it works (`examples/forage` places
  its things so), but a remainder is a division, which this CPU is slow at. `below(n)`
  scales the number down instead, without one.

### Used in

Every example in which `Rng` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`forage`](../examples/forage.md) | `Rng` at `examples/forage/src/lib.rs` line 193 | Places things on the lawn from a generator seeded in `main` |
| [`gleamway`](../examples/gleamway.md) | `Rng` at `examples/gleamway/src/world.rs` line 602 | `below(500)` gives each footstep a pitch of its own |
| [`sparks`](../particles/examples.md#the-sparks-example) | `Rng` at `examples/sparks/src/lib.rs` line 79 | Each spark's direction and speed from `next_f32`, seeded in `main` |
| [`tweens`](#the-tweens-example) | `Rng` at `examples/tweens/src/lib.rs` line 362 | Twelve stars placed with `below` and coloured with `choose`; the first numbers checked |

### What it costs

- Console status: **passed on a console**, in `tweens` and `forage` (27 December 2026).
- One number is three shifts and three exclusive-ors: no multiplication and no
  division. `below` adds one 64-bit multiplication. The generator's whole state is one
  `u32`.

## The `tweens` example

### What it shows

Every part of this chapter on one screen: sixteen easing curves side by side, a number
that grows into a bar, a cooldown on a button with its reload bar, a delay that brings
twelve stars placed by the seeded generator, Bevy's delayed commands, a square on a
path of four steps, a sprite that fades, a title that changes colour, a cube that
turns, and counters for shots, fixed steps and timer beats.

![The tweens example: curves, bars, a path, a cube, stars and the line SHOTS 6 FIXED STEPS 74 BEATS 11](../images/examples/tweens.png)
*`examples/tweens` three seconds in.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc tweens --run` |
| In a browser | `./x web tweens --run` |
| On a console | `./x ps2 tweens --release --run` |
| Its checks | `./x pc tweens --test`, `./x web tweens --test`, `./x ps2 tweens --release --test` |

### Controls

✕ (Space on the keyboard), held: fire, twice a second at most. Nothing else is read.

In the PC's window and on the web page the button is yours from the start, and the
checks do not run. F1 (or "Play by itself" on the page) starts the program again
playing by itself. In a test and on a console ✕ counts as held for the first 200
frames, so that the checks see the same thing every time; after that it is yours.

### Its assets

None: everything is made in code. The sprite's texture is 64 white pixels made in
`setup`, and the cube is `Mesh::cube(1.0)`.

### A tour of the source

All of it is `examples/tweens/src/lib.rs`.

**The app** is quoted under [Fixed steps](../time.md#fixed-steps). It inserts the step of the
fixed schedule and the `Beat` timer, puts `step` on `FixedUpdate`, and chains eight
systems in `Update` so that they run in the order written: `button`, `fire`, `land`,
`scatter`, `beat`, `bars`, `hud`, `checks`.

**The numbers** the screen is made from are constants at the top, which is where to
change it:

From `examples/tweens/src/lib.rs`, lines 77-92:

```rust
/// Where a row's quad starts and ends, and how long one way takes.
const FROM: f32 = -110.0;
const TO: f32 = 190.0;
const ONE_WAY: f32 = 2.0;
/// The left edge of the words and of the two bars.
const LEFT: f32 = -310.0;
const BARS: f32 = -110.0;
/// The VALUE bar grows to this many pixels in this many seconds.
const VALUE: f32 = 300.0;
const VALUE_SECONDS: f32 = 2.5;
/// Seconds between two shots, and how long a shot flies.
const RELOAD: f32 = 0.5;
const FLIGHT: f32 = 0.8;
/// When the stars appear, how many, and the corner of the patch they appear in.
const STARS_AFTER: f32 = 1.5;
const STAR_COUNT: usize = 12;
```

**`setup`** spawns everything that is there from the start, and almost all of it is a
tween that then runs by itself: the sixteen rows ([Move something](#move-something)),
the VALUE bar ([A number of your own](#a-number-of-your-own)), the launcher with its
[cooldown](../time.md#cooldowns), the [delay](../time.md#delays) and the delayed command, the square on its
path ([Steps](#steps)), the sprite and the title ([Repeating](#repeating)), and the
cube:

From `examples/tweens/src/lib.rs`, lines 289-295:

```rust
    commands.spawn((
        Mesh3d::new(cube, RED),
        Transform::from_xyz(5.8, -3.3, 0.0),
        Tween::rotate(turned(-0.9), turned(0.9), 1.5)
            .ease(Ease::CubicInOut)
            .repeat(Repeat::PingPong),
    ));
```

`turned(angle)` is a rotation tipped forwards and turned about the upright axis; the
tween swings the cube between two of them.

**`button`** decides whether ✕ counts as held, and is the part that plays by itself:

From `examples/tweens/src/lib.rs`, lines 309-314:

```rust
fn button(stats: Res<FrameStats>, gamepads: Query<&Gamepad>, mut fire: ResMut<Fire>) {
    fire.0 = (stats.frame <= CHECK_FRAME && bevy_ps2::self_play())
        || gamepads
            .iter()
            .any(|gamepad| gamepad.pressed(GamepadButton::South));
}
```

`bevy_ps2::self_play()` is true in a test, on a console and after F1 (see
[Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves)).
Keeping the answer in the resource `Fire` means that `fire` does not care who holds the
button.

**`fire`** and **`land`** are the life of a shot: spawned with two tweens when the
cooldown lets it, despawned when its flight has `just_finished()`
([What it changes](#what-it-changes), [Knowing when it is over](#knowing-when-it-is-over)).

**`scatter`** waits for the delay and then spawns the stars. Each pops up with a scale
tween from nothing to full size, with a small overshoot:

From `examples/tweens/src/lib.rs`, lines 373-381:

```rust
        commands.spawn((
            Star,
            Quad {
                size: Vec2::splat(7.0),
                color,
            },
            Transform::from_xyz(at.x, at.y, 1.0).with_scale(Vec3::ZERO),
            Tween::scale(Vec3::ZERO, Vec3::ONE, 0.4).ease(Ease::BackOut),
        ));
```

The `Transform` starts at scale zero as well, so that the star is not drawn at full
size in the frame it is spawned: the tween writes only after `Update`.

**`beat`**, **`step`** and **`bars`** are quoted under [Timers](../time.md#timers),
[Fixed steps](../time.md#fixed-steps), [A number of your own](#a-number-of-your-own) and
[Cooldowns](../time.md#cooldowns). **`hud`** writes the line of counters, and only when a number
has changed, because new words allocate.

**`checks`** runs once, in frame 200, last in the chain. It does not take the engine's
word for where things are: it works the places out again from the clock. Tweens last
moved after the `Update` of the frame before, so the time that counts is one frame
back:

From `examples/tweens/src/lib.rs`, lines 491-493:

```rust
    // Game time now, and when the tweens last moved: after the last frame's Update.
    let now = time.elapsed_secs();
    let then = now - time.delta_secs();
```

From `examples/tweens/src/lib.rs`, lines 523-528:

```rust
    let mut worst = 0.0f32;
    for (row, at) in &rows {
        let way = there_and_back(then, ONE_WAY);
        let wanted = FROM + (TO - FROM) * tween::ease_at(CURVES[row.0].1, way);
        worst = worst.max((at.translation.x - wanted).abs());
    }
```

### What it checks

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
The twenty-second, "a frame's work fits the frame", runs on a console only.

What they prove, in groups:

- **Time, fixed steps and the timer** (the first four): 200 frames are 200 TV frames of
  `Time`; the fixed schedule and the repeating timer each ran exactly as often as the
  elapsed time holds their period, neither once per frame nor by a count of frames.
- **Tweens** (the next seven): every one of the sixteen curves, the two simplest also
  by a formula written out; that a finished tween rests exactly on its end value; that
  steps, `Loop` and `PingPong` are where the clock says; and that each kind writes to
  its own field: place, opacity, colour, rotation.
- **The cooldown and the shots** (three): a held button gives one shot per half second;
  `just_finished` removes each shot once; two tweens work on one entity.
- **The delay, the generator and delayed commands** (five): `just_finished` was true in
  one frame only; the stars are at twelve places written into the source, which were
  worked out apart from the engine; the first numbers of the generator are the known
  ones of xorshift32.
- **The picture** (two): the VALUE bar is on screen at its full length, pixel for pixel,
  and the renderer drew as many quads, sprites and texts as the scene has.

### Ideas to change

Edits to `examples/tweens/src/lib.rs`; `git checkout examples/tweens` puts it back. The
tables of the parts above have more, each with what the checks say:
[time](../time.md#the-frames-time), [waits](../time.md#timers-delays-and-cooldowns),
[fixed steps](../time.md#fixed-steps), [tweens](#tweens),
[random numbers](#random-numbers-that-repeat).

| Change | What happens |
|---|---|
| `const ONE_WAY: f32 = 2.0;` becomes `0.5` | The sixteen squares cross four times as fast; the shapes of the curves are harder to tell apart. The checks work from the constant (`there_and_back(then, ONE_WAY)` in `checks`) |
| `const FLIGHT: f32 = 0.8;` becomes `0.3` | Shots cross faster and go from gold to red faster, because both tweens of a shot take `FLIGHT` seconds (`fire`) |
| In `scatter`, `Tween::scale(Vec3::ZERO, Vec3::ONE, 0.4).ease(Ease::BackOut)` loses its `.ease(Ease::BackOut)` | The stars grow to full size at a steady pace, without swelling past it first (`Ease::Linear` is what `Tween::new` starts with) |
| `Tween::fade(255, 0, 1.0)` becomes `Tween::fade(255, 128, 1.0)` | The white square fades to half and back, never away: the two numbers are the opacity at each end (`Tween::fade`) |
| `const CHECK_FRAME: u32 = 200;` becomes `400` | In a test, ✕ counts as held for 8 seconds and the checks run then (`button` and `checks` both use the constant) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 191 |
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 273 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 181 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 164 |
| [Several cameras and glides between them](../camera/more-cameras.md#several-cameras-and-glides-between-them) | `Ease` at `src/lib.rs` line 59 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 309 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 309; `GamepadButton` at line 313 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 310 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 354 |
| [Time and the fixed frame](../lifecycle/fixed-frame.md) | `FixedUpdate` at `src/lib.rs` line 172; `Time::<Fixed>` at line 167; `Timer` at line 145 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 290; `Camera3d` at line 285 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 485 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Delay` at `src/lib.rs` line 247; `Cooldown` at line 236; `Timer` at line 145 |
| [Fixed steps](../time.md#fixed-steps) | `FixedUpdate` at `src/lib.rs` line 172 |
| [Tweens](#tweens) | `Tween` at `src/lib.rs` line 216; `Ease` at line 59; `Repeat` at line 218 |
| [Random numbers that repeat](#random-numbers-that-repeat) | `Rng` at `src/lib.rs` line 362 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Cooldown`](../reference.md#cooldown), [`Delay`](../reference.md#delay),
  [`Display`](../reference.md#display), [`Ease`](../reference.md#ease),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Repeat`](../reference.md#repeat), [`Rng`](../reference.md#rng),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text),
  [`Tween`](../reference.md#tween). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 22 of 22 checks. On a console the example has one
check more: that a frame's work fits the frame.

### Files

`examples/tweens/src/lib.rs`. [The examples' gallery](../gallery.md) runs it in a web page,
with its code beside it.
