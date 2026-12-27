# Particles: the two examples

Two programs to run and change: `embers`, which shows every kind of emitter on one
screen, and `sparks`, a stress test of many small rectangles.

## The `embers` example

### What it shows

Particles from the engine's `Emitter`: a fountain, a burst on demand and a one-shot, with
and without a picture, in 2D and in 3D behind and in front of a wall and a pane of glass.
In a test it also prints what 200, 500 and 1000 particles cost.

![The example embers on screen](../images/examples/embers.png)
*`embers`: the fountain bottom left, the fire in the middle, the still particles along
the top, the wall on the right and the glass on the left.*

What is where:

```text
 EMBERS            one   two   picture  smoke           crowd of 16
 +-------+                                          +-----------+
 | glass |  (one behind,          one in            |   wall    | (one behind: hidden,
 |       |   one in front)        the open          |           |  one in front: shown)
 +-------+                                          +-----------+
                              fire (3D)
   one-shot pop                                     burst (on demand)
 fountain
```

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc embers --run` |
| In a browser | `./x web embers --run` |
| On a console | `./x ps2 embers --release --run` |
| Its checks | `./x pc embers --test`, `./x web embers --test`, `./x ps2 embers --release --test` |

### Controls

| Controller | Keyboard, in the PC's window and on the web page | What it does |
|---|---|---|
| Left stick, left and right | A and D | Moves the fountain |
| D-pad left and right | Left and right arrow keys | The same |
| ✕ | Space | A burst of 40 dots, bottom right |

In the PC's window and on the web page the controller is yours from the first frame, and
there are no checks. F1 (or "Play by itself" on the web page) starts the example again
as the tests run it. In a test and on a console a script plays first: it asks for one
burst at frame 30, runs the checks, measures, and then hands over the controller. The
keys are the fixed ones of every example: see
[Keyboard and mouse as the controller](../input.md#keyboard-and-mouse-as-the-controller).

### Its assets

None: there is no `assets` folder and no asset script. The one picture, the particles'
sheet of two frames, is painted in code by the function `picture`:

From `examples/embers/src/lib.rs`, lines 171-185:

```rust
fn picture() -> [u32; 128] {
    core::array::from_fn(|i| {
        let (x, y) = ((i % 16) as i32, (i / 16) as i32);
        if x < 4 {
            ORANGE.pixel()
        } else if x < 8 {
            0x00FF_FFFF
        } else {
            // Twice the distance from the middle of the frame, squared: 2 to 98.
            let (dx, dy) = (2 * (x - 8) - 7, 2 * y - 7);
            let alpha = (0x80 - (dx * dx + dy * dy) * 3).max(0) as u32;
            0x00FF_FFFF | alpha << 24
        }
    })
}
```

The left frame (frame 0) is half solid orange and half nothing, so that a check can read
one pixel of each half. The right frame (frame 1) is white with an alpha that falls off
from the middle: the soft dot. To change the dot, change the `3` (larger: a smaller
dot) and run the example again.

### A tour of the source

Everything is in `examples/embers/src/lib.rs`.

**The app.** `main` adds the engine's plugin, fixes the clock for the checks, and
registers four systems:

From `examples/embers/src/lib.rs`, lines 153-167:

```rust
fn main() {
    println!("embers");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        .init_resource::<Story>()
        // The script's clock: one PAL frame a frame. `control` hands time back.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_systems(Startup, setup)
        .add_systems(Update, (control, meter).chain())
        .add_systems(First, checks)
        .run();
}
```

| Schedule | System | What it does |
|---|---|---|
| `Startup` (once) | `setup` | The sheet, the camera, the wall, the glass, the texts, every emitter |
| `First` (start of every frame) | `checks` | Looks at the frame that was just shown: counts, pixels, costs |
| `Update` | `control` | The script's one burst; later the controller |
| `Update`, after it | `meter` | Writes the counters on screen twice a second |

There is no system that moves particles: the engine's job does that after `Update`
([What runs when](../particles.md#the-smallest-emitter-a-fountain)). `Story` is the example's own
resource: the checks so far, which measurement is running, and `free`, which turns true
when the checks are done and the game is the player's.

**Setup.** `setup` makes the sheet ([above](../particles.md#a-picture-instead-of-a-square)), a
`Camera3d` 8 metres in front of the wall, the wall and the glass as flat unlit panels,
two lines of `Text`, and the two emitters of the measurements, empty for now. Then it
calls `populate`, which makes every emitter of the scene: the fountain, the burster and
the one-shot quoted earlier in this chapter, the fire, and the *still* particles. Those
are what makes this example a test. A still particle does not move, does not die and has
one colour, so its pixels can be worked out by hand:

From `examples/embers/src/lib.rs`, lines 208-217:

```rust
/// An emitter whose `count` particles stand still in one colour and never die.
fn still(mut emitter: Emitter, count: u32, color: Color) -> Emitter {
    emitter.rate = 0.0;
    emitter.lifetime = (10_000.0, 10_000.0);
    emitter.velocity = Vec3::ZERO;
    emitter.spread = Spread::None;
    emitter.color(color, color);
    emitter.burst(count);
    emitter
}
```

It is the settings table used backwards: no rate, a lifetime of hours, no velocity,
`Spread::None` so that nothing is random, one colour from start to end, and a burst for
the particles themselves. Five of them stand in the 3D world, each an emitter of its own
with room for exactly one particle:

From `examples/embers/src/lib.rs`, lines 342-352:

```rust
for at in [
    HIDDEN_AT,
    SHOWN_AT,
    OPEN_AT,
    BEHIND_GLASS_AT,
    BEFORE_GLASS_AT,
] {
    let mut emitter = still(Emitter::new_3d(1), 1, GLOW);
    emitter.size = (STILL_SIZE, STILL_SIZE);
    commands.spawn((emitter, Transform::from_translation(at)));
}
```

One is behind the wall, one in front of it, one in the open, one behind the glass and
one in front of it. The last of the still emitters is asked for more than it holds:

From `examples/embers/src/lib.rs`, lines 335-339:

```rust
// Asked for 100, room for 16: the rest are left out.
let mut crowd = still(Emitter::new_2d(16), 100, EMBER);
crowd.area = Vec3::new(30.0, 16.0, 0.0);
crowd.size = (3.0, 3.0);
commands.spawn((Crowd, crowd, Transform::from_xyz(250.0, 225.0, 5.0)));
```

**Every frame: `control`.** While the checks run (`story.free` is false) it does one
thing, the script's only event, and ignores the controller:

From `examples/embers/src/lib.rs`, lines 382-389:

```rust
if !story.free {
    if stats.frame == BURST
        && let Ok(mut burster) = bursters.single_mut()
    {
        burster.burst(40);
    }
    return;
}
```

Afterwards it gives the clock back (quoted [above](../particles.md#the-same-particles-every-time)) and
reads the controller. Moving the fountain is moving its `Transform`: the sparks already
in the air stay where they are, because particles live in the world.

From `examples/embers/src/lib.rs`, lines 396-403:

```rust
let mut steer = gamepad.left_stick().x;
if steer.abs() < 0.2 {
    steer = gamepad.dpad().x; // a worn stick never rests exactly at the centre
}
if let Ok(mut fountain) = fountains.single_mut() {
    fountain.translation.x =
        (fountain.translation.x + steer * 300.0 * time.delta_secs()).clamp(-280.0, 280.0);
}
```

**Every frame: `meter`** writes the three counters on screen
([What particles cost](../particles.md#what-particles-cost)).

**What plays by itself.** There is little to play: the emitters run by themselves, and
the script is the constants at the top of the file (frame 10: first counts; frame 30:
the burst; frame 31: count it; frame 40: look at the picture; frame 62: counts again;
from frame 64: measure). `checks` asks `bevy_ps2::self_play()` first. If a person is
playing it sets `story.free` at once and never checks anything:

From `examples/embers/src/lib.rs`, lines 476-480:

```rust
if !bevy_ps2::self_play() {
    // A person plays: no checks, and the clock and the controller are theirs at once.
    story.free = true;
    return;
}
```

**The checks.** Counts come straight from the emitters with `live()`:

From `examples/embers/src/lib.rs`, lines 486-490:

```rust
if frame == EARLY {
    t.check(
        "100 a second, two a frame: 18 sparks after 9 frames of time",
        live(fountains.single()) == 18,
    );
```

Pixels come from a snapshot of the screen, and are compared with what the graphics
chip's blend formula gives for that pixel, worked out by the example's own function
`mixed`:

From `examples/embers/src/lib.rs`, lines 559-571:

```rust
let dark = rgb(DARK);
let once = mixed(false, rgb(EMBER), 128, dark);
same("the background", look(flat(ALONE_AT, 20.0)), dark);
same(
    "a particle is added to what is behind it",
    look(flat(ALONE_AT, 0.0)),
    once,
);
same(
    "two on one spot are twice as bright",
    look(flat(PAIR_AT, 0.0)),
    mixed(false, rgb(EMBER), 128, once),
);
```

`look` reads one pixel of the snapshot, `flat` turns a place of the 2D world into a
place on screen, and `same` prints both colours when they differ and records the check.
"Twice as bright" is the first result added once more.

**The measurements.** From frame 64 the scene is despawned and one emitter at a time is
filled with 200, 500 and 1000 small, slowly drifting particles, in 2D and then in 3D.
Each run lets
things settle for 3 frames, adds up the two timings for 8 frames, and prints a line such
as `cost: 1000 particles in 3D: step 3 us, draw 10 us a frame`. Then `populate` is
called again, the scene comes back, and the game is the player's.

### What it checks

34 checks in a run on a PC (`./x pc embers --test`); the program prints each with `ok` or
`FAIL`:

- 100 a second, two a frame: 18 sparks after 9 frames of time
- the one-shot burst is all there at once
- the fire, 60 a second: 10 whole ones after 9 frames of time
- nothing comes from an emitter with no rate until it is asked
- a burst on demand: 40 at once
- every particle alive was sent to the graphics chip
- 78 sparks after 39 frames of time
- the one-shot emitter has removed itself
- an emitter asked for more than it holds keeps to what it holds
- the background
- a particle is added to what is behind it
- two on one spot are twice as bright
- a particle with a picture adds its picture
- and nothing where the picture is empty
- with Blend::Over a particle is mixed the ordinary way
- the wall
- a particle behind the wall is not drawn
- a particle in front of the wall is added to it
- a particle in the open is added to the background
- its size on screen is its size in the world seen from that far: inside
- and just outside, to the side
- and just outside, below
- the glass
- a particle behind the glass is seen through it
- a particle in front of the glass is added on top of it
- the picture is the software model's reference
- the fountain holds at 100: as many die as are born
- the burst has burnt out
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn

The source has 11 `.check(` calls: some run more than once, or only on some platforms.

What each group proves:

| Checks | What they prove |
|---|---|
| The first four (frame 10) | A rate is exact over frames (100 a second is 2 a frame; 60 a second is 10 whole ones in 9 frames, with the rest carried over), a burst is there in the very first step, and an emitter with no rate makes nothing by itself |
| "a burst on demand: 40 at once" (frame 31) | `burst(40)` starts all 40 at the emitter's next step |
| "every particle alive was sent to the graphics chip" | `FrameStats::particles` is the sum of every emitter's `live()`: nothing is lost between the emitters and the renderer |
| "78 sparks", "has removed itself", "keeps to what it holds" (frame 40) | The count still adds up after 39 frames; a `burst_once` entity is really despawned; capacity is a hard limit (16 of the 100 asked for) |
| "the background" to "mixed the ordinary way" | The 2D blend arithmetic, pixel by pixel: added once, added twice, a picture's solid and empty halves, and `Blend::Over` at half opacity |
| "the wall" to "added to the background" | 3D particles are tested against depth: hidden behind a solid mesh, drawn in front of it |
| The three size checks | A 3D particle's size on screen: half a metre at 8 metres is 32 pixels wide and 34 high on a 640 by 512 screen, so a pixel just inside the square is lit and pixels just outside are not |
| The three glass checks | See-through things are drawn far to near: the particle behind the glass is drawn before it, the one in front after it |
| "the picture is the software model's reference" | The whole picture, by checksum: the same particles in the PC debug build, the PC release build and the browser. Not checked on a console, and only on a screen 512 lines high |
| "holds at 100", "has burnt out" (frame 62) | Particles die on time: as many die as are born, and the burst of frame 30 (0.59 seconds) is gone |
| "all of an emitter's particles are alive and drawn", six times | Each measurement really had 200, 500 or 1000 particles on screen |

### Ideas to change

All in `examples/embers/src/lib.rs`. Put the file back with `git checkout examples/embers`.

| Change | What happens |
|---|---|
| In `populate`, take the line `Blend::Over,` out of the smoke's `commands.spawn` | The grey square is added to the picture like the others and turns lighter. 2 checks fail: "with Blend::Over a particle is mixed the ordinary way" and the picture's checksum |
| `const HIDDEN_AT: Vec3 = Vec3::new(2.6, 1.5, -1.0);`: make the last number `1.0` | The particle that was behind the wall is now in front of it and shows. "a particle behind the wall is not drawn" fails, and the checksum |
| Add `fountain.seed(7);` after `fountain.colors = HEAT;` | Other sparks, as many as before: every count still passes, and only "the picture is the software model's reference" fails. This is all a seed changes |
| `Emitter::new_2d(128)` (the fountain) to `new_2d(50)` | The fountain stutters: it is full after half a second and starts a spark only when one dies. "78 sparks after 39 frames of time" and "the fountain holds at 100: as many die as are born" fail (it holds 50), and the checksum |
| In `main`, the clock's `20` (milliseconds) to `10` | Everything at half speed while the checks run. 6 fail: both counts of frame 10 (half as many particles were earned), "78 sparks after 39 frames of time", the checksum, "the fountain holds at 100: as many die as are born" and "the burst has burnt out" (it has not had its 0.59 seconds yet) |
| In `control`, the script's `burster.burst(40);` (the first of the two) to `burst(100)` | A bigger burst at frame 30, but of 64 dots, not 100: that is all the emitter holds. "a burst on demand: 40 at once" fails, and the checksum |
| `Emitter::burst_once(pop, 20),` to `{ pop.rate = 0.0; pop.burst(20); pop },` | The same green pop, but its empty entity stays for ever. Only "the one-shot emitter has removed itself" fails; the picture is the same, pixel for pixel |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 137 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 242 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 156 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 374 |
| [Blend modes: glow and shade](../effects/blend-modes.md) | `Blend` at `src/lib.rs` line 238; `AlphaMode` at line 238 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 377; `GamepadButton` at line 404 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 476 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 672 |
| [Baked light](../lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 204 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 202; `Camera3d` at line 227 |
| [Materials](../models/materials.md) | `AlphaMode` at `src/lib.rs` line 238; `.unlit` at line 204 |
| [Emitters](../particles.md#emitters) | `Emitter` at `src/lib.rs` line 209; `Spread` at line 213 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 142 |
- **Engine types:** [`AlphaMode`](../reference.md#alphamode),
  [`Blend`](../reference.md#blend), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`Emitter`](../reference.md#emitter),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Spread`](../reference.md#spread), [`SpriteSheet`](../reference.md#spritesheet),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 33 of 33 checks. Its picture was the software model's
(0xe2eb94a1), though the console is not held to it: that is the 34th check, on a PC and the
web only.

### Files

`examples/embers/src/lib.rs`.

### See also

- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## The `sparks` example

### What it shows

A fountain of sparks made by hand: every spark is an entity of its own with a
[`Quad`](../2d.md#rectangles) (a filled rectangle), and one system of the example moves
them all. It is how far plain rectangles go, and it is here for comparison: everything
its systems do, an [`Emitter`](../particles.md#emitters) does for you, without an entity a spark. The
frame's work time is on screen, and the number of sparks can be changed while it runs.

![The example sparks on screen](../images/examples/sparks.png)
*`sparks`: 240 small rectangles, white at the nozzle and dark red at the end of their
time. The nozzle sways by itself for the first three seconds of a test.*

The same thing, two ways:

| | `sparks`, by hand | An `Emitter` |
|---|---|---|
| A spark is | an entity with `Spark`, `Quad` and `Transform` | 32 bytes in the emitter's array |
| Moved by | the example's system `fly` | the engine's job |
| Random numbers | one `Rng` resource, seeded in `main` | one `Rng` in each emitter |
| Colour over life | five fixed steps | four colours, mixed smoothly |
| Drawn | each quad takes its own place among all 2D things, as a solid rectangle | one batch, added to the picture |

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sparks --run` |
| In a browser | `./x web sparks --run` |
| On a console | `./x ps2 sparks --release --run` |
| Its checks | `./x pc sparks --test`, `./x web sparks --test`, `./x ps2 sparks --release --test` |

### Controls

| Controller | Keyboard, in the PC's window and on the web page | What it does |
|---|---|---|
| Left stick, left and right | A and D | Moves the nozzle |
| D-pad left and right | Left and right arrow keys | The same |
| ✕ | Space | A burst: every spark is thrown out again at once, in all directions |
| D-pad up and down | Up and down arrow keys | 40 more or 40 fewer sparks (40 to 400) |

In a test and on a console a script plays the first 150 frames: the nozzle sways left
and right, and there is one burst at frame 50; the controller is ignored until then. In
the PC's window and on the web page the example waits for you instead; F1 (or "Play by
itself" on the web page) starts it again with the script.

### Its assets

None: there is no `assets` folder and no asset script. Sparks are plain rectangles, and
the text uses the engine's built-in font.

### A tour of the source

Everything is in `examples/sparks/src/lib.rs`.

**The app.**

From `examples/sparks/src/lib.rs`, lines 92-102:

```rust
fn main() {
    println!("sparks");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        .insert_resource(Rng::new(0x1234_ABCD))
        .add_systems(Startup, setup)
        .add_systems(Update, (control, resize, fly, meter).chain())
        .add_systems(First, checks)
        .run();
}
```

| Schedule | System | What it does |
|---|---|---|
| `Startup` (once) | `setup` | The `Fountain` resource (where the nozzle is, how many sparks are wanted) and the text |
| `First` (start of every frame) | `checks` | At frame 150, once: the six checks |
| `Update`, in this order | `control` | The script or the controller: moves the nozzle, asks for a burst, changes the number wanted |
| | `resize` | Spawns or despawns sparks until there are as many as wanted |
| | `fly` | Moves, cools and restarts every spark |
| | `meter` | Writes the count and the work time on screen twice a second |

`insert_resource(Rng::new(0x1234_ABCD))` replaces the engine's generator of random
numbers by one with the example's own seed: the same sparks in every run
([The same particles every time](../particles.md#the-same-particles-every-time)). `.chain()` makes the
four systems run in the order written.

**A spark** is a component with what the engine does not already keep for an entity:

From `examples/sparks/src/lib.rs`, lines 57-63:

```rust
#[derive(Component)]
struct Spark {
    /// Pixels a second.
    velocity: Vec2,
    /// Seconds since it left the nozzle.
    age: f32,
}
```

Its place is its `Transform` and its look is its `Quad`. (An emitter's
[`Particle`](../reference.md#particle) holds the same: position, velocity, age.)

**`resize`** is the only place where entities are spawned and despawned, and only when
the number wanted changes: at the start (from none to 240) and when the d-pad is
pressed.

From `examples/sparks/src/lib.rs`, lines 161-174:

```rust
for _ in have..fountain.wanted {
    // Ages spread over a whole life, so the fountain flows evenly from the start
    // instead of in one clump.
    let age = rng.next_f32() * LIFE;
    let velocity = launch(&mut rng, false);
    commands.spawn((
        Spark { velocity, age },
        Quad {
            size: Vec2::splat(6.0),
            color: HEAT[0],
        },
        Transform::from_xyz(fountain.nozzle.x, fountain.nozzle.y, 0.0),
    ));
}
```

Each new spark gets a random age, so that the 240 do not all burn out in the same frame,
and a start velocity from `launch` (quoted
[above](../particles.md#the-same-particles-every-time)): upwards in a fan, or any way at all for a
burst.

**`fly`** is the particle system itself, in twenty lines:

From `examples/sparks/src/lib.rs`, lines 184-206:

```rust
// A long frame must not fling sparks across the screen.
let dt = time.delta_secs().min(0.05);
let burst = fountain.burst;
for (mut spark, mut at, mut quad) in &mut sparks {
    spark.age += dt;
    if spark.age >= LIFE || burst {
        // A burst throws every spark out anew but leaves its age alone: they still
        // burn out one after another, and the fountain flows evenly afterwards.
        if !burst {
            spark.age = 0.0;
        }
        spark.velocity = launch(&mut rng, burst);
        at.translation.x = fountain.nozzle.x;
        at.translation.y = fountain.nozzle.y + if burst { 200.0 } else { 0.0 };
    }
    spark.velocity.y -= GRAVITY * dt;
    at.translation.x += spark.velocity.x * dt;
    at.translation.y += spark.velocity.y * dt;
    // Cooler and smaller with age: five steps of colour, 6 pixels down to 2.
    let spent = spark.age / LIFE;
    quad.color = HEAT[((spent * HEAT.len() as f32) as usize).min(HEAT.len() - 1)];
    quad.size = Vec2::splat(6.0 - 4.0 * spent);
}
```

Read it beside the three steps of an emitter
([What runs when](../particles.md#the-smallest-emitter-a-fountain)): older; restarted at the nozzle
when its time is up (a burnt-out spark is not removed but used again, so nothing is
spawned while the fountain runs); gravity; movement; colour and size from its age. `dt`
is the frame's time, never more than a twentieth of a second. A burst happens 200 pixels
above the nozzle.

**What plays by itself** is the top of `control`:

From `examples/sparks/src/lib.rs`, lines 125-130:

```rust
if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
    // The script: sway left and right, and one burst a second in.
    fountain.nozzle.x = 180.0 * ps2_rt::float::sin(stats.frame as f32 * 0.05);
    fountain.burst = stats.frame == 50;
    return;
}
```

After frame 150, or at once when a person plays, the rest of `control` reads the stick,
✕ and the d-pad instead.

**The checks** run once, at the start of frame 150, over a query of every spark:

From `examples/sparks/src/lib.rs`, lines 244-253:

```rust
t.check(
    "there are as many sparks as asked for, all drawn",
    sparks.iter().count() == START && stats.quads == START as u32 && stats.texts == 1,
);
t.check(
    "no spark outlives its time",
    sparks
        .iter()
        .all(|(spark, ..)| spark.age >= 0.0 && spark.age < LIFE + 0.05),
);
```

`stats.quads` is the engine's count of rectangles drawn in the frame before
([Frame counters](../debugging/counters-and-example.md#frame-counters)).

### What it checks

6 checks in a run on a PC (`./x pc sparks --test`); the program prints each with `ok` or
`FAIL`:

- there are as many sparks as asked for, all drawn
- no spark outlives its time
- sparks stay near the fountain
- most sparks are in the air
- sparks of every heat are on screen
- a spark shrinks as it cools

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

What each proves:

| Check | What it proves |
|---|---|
| there are as many sparks as asked for, all drawn | `resize` made 240 entities, and the renderer drew 240 rectangles and one text: none was lost or left out |
| no spark outlives its time | `fly` restarts every spark at the end of its 1.6 seconds |
| sparks stay near the fountain | No spark has flown away: gravity and the restart work, and no long frame flung one off |
| most sparks are in the air | More than half are 40 pixels or more above the nozzle: they really fly, and are not piled up at the nozzle |
| sparks of every heat are on screen | Ages are spread over the whole life: each of the five colours is on some spark |
| a spark shrinks as it cools | Every size is between 2 and 6 pixels |
| a frame's work fits the frame (console only) | The seventh `.check(`: 240 sparks cost less than one frame's time (20 ms at 50 frames a second) |

None of them needs the same particles in every run; they hold for any frame lengths.
The seed makes the run repeatable all the same, which matters when a check does fail:
the failure is there again the next time.

### Ideas to change

All in `examples/sparks/src/lib.rs`. Put the file back with `git checkout examples/sparks`.

| Change | What happens |
|---|---|
| `Rng::new(0x1234_ABCD)` to `Rng::new(7)` | Other sparks in the same fountain (the pictures below). All 6 checks still pass: none depends on which sparks fly |
| `const GRAVITY: f32 = 520.0;` to `0.0` | The sparks fly straight on, up and off the top of the screen. All 6 checks still pass: "sparks stay near the fountain" allows 1400 pixels |
| `const START: usize = 240;` to `400` | A denser fountain from the first frame; the text says 400 SPARKS. All 6 checks still pass (they count against `START`) |
| In `control`, `fountain.burst = stats.frame == 50;` to `fountain.burst = false;` | The script has no burst. All 6 checks still pass: at frame 150 a burst of frame 50 has long been forgotten |
| The same line to `fountain.burst = stats.frame == 149;` | A burst in the frame just before the checks. All 6 still pass: a burst starts 200 pixels above the nozzle, so "most sparks are in the air" holds, and it leaves ages (and so colours and sizes) alone |
| In `resize`, `let age = rng.next_f32() * LIFE;` to `let age = 0.0 * rng.next_f32();` | Every spark has the same age: the fountain comes in clumps, one every 1.6 seconds, all of one colour at a time. "sparks of every heat are on screen" fails; the other 5 pass |

![The fountain as it is](../images/particles/sparks-150.png)
*`sparks` at frame 150, with its seed `0x1234_ABCD`.*

![The same fountain with other sparks](../images/particles/sparks-other-seed.png)
*The seed changed to 7: the same shape, but no spark is where it was.*

![Sparks that fly straight on](../images/particles/sparks-no-gravity.png)
*`GRAVITY` zero.*

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 168 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 113 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 95 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 120 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 122; `GamepadButton` at line 140 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 125 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 159 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 239 |
| [Random numbers that repeat](../time/tweens.md#random-numbers-that-repeat) | `Rng` at `src/lib.rs` line 79 |
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Rng`](../reference.md#rng),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2. What its sparks cost there has not been measured (so
says the note at the top of its source).

### Files

`examples/sparks/src/lib.rs`.

### See also

- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
