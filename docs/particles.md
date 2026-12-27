# Particles

Sparks from a fire, smoke from a chimney, dust behind a car, the pop when a coin is
picked up: none of these is one object. Each is many small pictures that are born, fly
for a moment, fade and die. One such small picture is a *particle*
([glossary](glossary.md)), and the thing that makes them is an *emitter*.

You want them because they are the cheapest way to make a scene look alive. You set a
handful of numbers (how many a second, how fast, how long, which colours) and the engine
does the rest, every frame, without your game spawning or removing anything.

![A fountain of sparks, a fire, a burst of blue dots and still squares of light](images/particles/embers-40.png)
*The `embers` example at its 40th frame: a fountain (bottom left), a fire (middle), a
burst (bottom right), and still particles that its checks read back from the screen.*

> **Passed on a console** on 27 December 2026 (`examples/embers`, 33 checks, the same picture
> as on a PC); the [cost table](#what-particles-cost) has its times. Particles are added to
> the picture by default, so what is said about `Blend::Add` [in the effects
> chapter](effects/blend-modes.md#what-is-not-confirmed) holds for them too.
> (`examples/sparks`, which makes its particles by hand, has passed on a real PlayStation 2.)

## In this chapter

- [Emitters](#emitters): the one feature of this chapter, from the smallest emitter to
  what it costs.
  - [The smallest emitter: a fountain](#the-smallest-emitter-a-fountain)
  - [Two kinds: 2D and 3D](#two-kinds-2d-and-3d), with a fire
  - [Bursts](#bursts): on demand, and a one-shot that removes itself
  - [Smoke and dust, trails and torches](#smoke-and-dust-trails-and-torches)
  - [A picture instead of a square](#a-picture-instead-of-a-square)
  - [The settings](#the-settings)
  - [How particles are drawn](#how-particles-are-drawn)
  - [The same particles every time](#the-same-particles-every-time): random, and yet
    checked
  - [Try changing](#try-changing), [Common mistakes](#common-mistakes),
    [Used in](#used-in), [What particles cost](#what-particles-cost), [Limits](#limits)
- [The `embers` example](particles/examples.md#the-embers-example): every kind of emitter, checked pixel by
  pixel.
- [The `sparks` example](particles/examples.md#the-sparks-example): the same fountain made by hand from
  rectangles, to show what an emitter saves you.
- [Related chapters](#related-chapters)

## Emitters

In Bevy, the library this engine is built on, a thing in the game is an *entity* and
what it has are its *components* ([Bevy in brief](bevy-in-brief.md)). The obvious way to
make 200 sparks would be 200 entities. That works (it is what
[`sparks`](particles/examples.md#the-sparks-example) does) but it is slow and it is a lot of code.

An [`Emitter`](reference.md#emitter) is **one** component that holds all of its
particles itself, in an array of a fixed size that is made once. A particle is not an
entity. Nothing is spawned, despawned or allocated while an emitter runs, and each
emitter is sent to the graphics chip as one run of rectangles (one *batch*).

There are no Blender properties for particles: an emitter is made in code.

### The smallest emitter: a fountain

Make an emitter, change the settings that should differ from the defaults, and spawn it
on an entity. The entity's `Transform` is where particles start. This is the fountain of
`embers`:

From `examples/embers/src/lib.rs`, lines 270-284:

```rust
// --- 2D. A fountain: 100 sparks a second, each for 0.99 seconds.
let mut fountain = Emitter::new_2d(128);
fountain.rate = 100.0;
fountain.lifetime = (0.99, 0.99);
fountain.velocity = Vec3::new(0.0, 330.0, 0.0);
fountain.spread = Spread::Cone(12.0);
fountain.speed = (0.8, 1.2);
fountain.gravity = Vec3::new(0.0, -520.0, 0.0);
fountain.size = (6.0, 2.0);
fountain.colors = HEAT;
commands.spawn((
    Fountain,
    fountain,
    Transform::from_xyz(-200.0, -half_h + 26.0, 5.0),
));
```

Line by line:

- `Emitter::new_2d(128)` makes a 2D emitter with room for 128 particles: its
  *capacity*, the most that can be alive at once. The room is made here, once.
- `rate` is how many new particles start every second.
- `lifetime` is how long each one lives, in seconds: every particle gets a time between
  the two numbers. Here both are the same, so every spark lives 0.99 seconds.
- `velocity` is what a particle starts with: 330 pixels a second, straight up (in 2D
  `+y` is up).
- `spread` makes the particles differ. `Spread::Cone(12.0)` turns each start direction
  up to 12 degrees to the left or right: a narrow fan.
- `speed` multiplies the start speed by a number between the two: some sparks start at
  0.8 times 330 pixels a second, some at 1.2 times.
- `gravity` is added to every particle's velocity each second: 520 pixels a second
  downwards, so the sparks rise, slow, and fall back.
- `size` is a particle's width and height at the start and at the end of its life:
  6 pixels, shrinking to 2.
- `colors` is four colours that a particle goes through, evenly, over its life. `HEAT`
  is white, yellow, red, dark red: a spark that cools.
- `commands.spawn((...))` puts it in the game. `Fountain` is a marker component of the
  example's own, so that its systems can find this emitter again. The `z` of the
  `Transform` (5.0) places a 2D emitter in front of or behind other 2D things.

**How many it must hold.** 100 a second that each live 0.99 seconds are at most 100
alive at once, so 128 is enough. The rule: capacity is about `rate` times the longest
lifetime, plus the largest burst. When an emitter is full, new particles are simply not
started.

**What runs when.** You write no system for an emitter. The first `Emitter` that is
added to the world puts the emitters' job in place (the function `enlist` in
`crates/bevy_ps2/src/particles.rs`). From then on, every frame, after your `Update`
systems and after every entity's place in the world is known, the job (`run`, in the
same file) does three things for each emitter:

```text
1. the living particles: older; dead ones removed; the others moved
   (velocity += gravity, velocity loses its drag, position += velocity)
2. new particles: every burst asked for, and what the rate has earned
3. a list of what there is to draw, for the renderer
```

Then the renderer draws each emitter's list as one batch.

**Colours are light.** Particles are added to the picture
([`Blend::Add`](effects/blend-modes.md#blend-modes-glow-and-shade), explained in the effects
chapter): where they overlap they get brighter, black adds nothing, and a particle fades
out by its colour going to black. Keep colours dark where many overlap, or the middle
burns out to white.

### Two kinds: 2D and 3D

There are two kinds of emitter, with the same settings:

| | Made with | Units | Drawn |
|---|---|---|---|
| 2D | `Emitter::new_2d(capacity)` | pixels, +y up, like a `Quad` | among quads and sprites, by its `translation.z`; follows `Camera2d` and `Parallax` |
| 3D | `Emitter::new_3d(capacity)` | metres | through the `Camera3d`: smaller with distance, hidden by solid things in front of it |

A fire in a 3D world is the same recipe with metres for pixels:

From `examples/embers/src/lib.rs`, lines 353-368:

```rust
// A small fire: soft dots that rise, shrink and cool.
let mut fire = Emitter::new_3d(96);
fire.rate = 60.0;
fire.lifetime = (0.5, 0.9);
fire.velocity = Vec3::new(0.0, 1.8, 0.0);
fire.spread = Spread::Cone(18.0);
fire.area = Vec3::new(0.25, 0.0, 0.25);
fire.size = (0.5, 0.1);
fire.colors = [
    Color(120, 110, 90),
    Color(120, 70, 20),
    Color(90, 20, 10),
    Color(20, 4, 4),
];
fire.texture = Some((parts.sheet, 1));
commands.spawn((Fire, fire, Transform::from_xyz(0.0, -1.2, 0.0)));
```

What is new here:

- `lifetime = (0.5, 0.9)`: each particle lives between half a second and 0.9 seconds,
  so the flame has a ragged top. 60 a second that live up to 0.9 seconds need room for
  54; the emitter has 96.
- `velocity` is 1.8 metres a second upwards, and `Spread::Cone(18.0)` in 3D is a real
  cone: up to 18 degrees off that, any way round.
- `area` makes particles start anywhere in a box this far each way around the emitter:
  a patch of floor half a metre square (the `y` of the box is 0).
- `size` is in metres: half a metre wide at first, 10 centimetres at the end.
- The colours are dark on purpose: many particles overlap in a flame, and their colours
  add up.
- `texture` gives each particle a picture, a soft round dot: see
  [A picture instead of a square](#a-picture-instead-of-a-square).

In a 2D game the same fire is `Emitter::new_2d(96)` with pixels for metres: a `velocity`
of about 150, a `size` of about (24, 6), and a `translation.z` above what it should
light.

### Bursts

A rate is a steady stream. A *burst* is so many particles at once: an explosion, a
splash, the pop of a pickup. `emitter.burst(40)` starts 40 particles at the emitter's
next step, with the settings it has then. Set `rate` to 0 for an emitter that only
bursts:

From `examples/embers/src/lib.rs`, lines 285-296:

```rust
// Soft dots thrown out in every direction when asked for, slowing down as they go.
let mut burster = Emitter::new_2d(64);
burster.rate = 0.0;
burster.lifetime = (0.59, 0.59);
burster.velocity = Vec3::new(0.0, 260.0, 0.0);
burster.spread = Spread::Cone(180.0);
burster.speed = (0.4, 1.0);
burster.drag = 2.0;
burster.size = (20.0, 8.0);
burster.color(Color(120, 160, 255), Color(20, 20, 120));
burster.texture = Some((parts.sheet, 1));
commands.spawn((Burster, burster, Transform::from_xyz(190.0, -150.0, 5.0)));
```

- `Spread::Cone(180.0)` is every direction.
- `speed = (0.4, 1.0)` makes some dots fast and some slow, so the burst is a filled
  disc and not a ring.
- `drag` is the share of its speed a particle loses each second: with 2.0 the dots slow
  down quickly as they go.
- `color(start, end)` is a short way to fill the four `colors` evenly from one colour to
  another.

Nothing comes out of this emitter until a system asks. In `embers` that is the press of
a button:

From `examples/embers/src/lib.rs`, lines 404-408:

```rust
if gamepad.just_pressed(GamepadButton::South)
    && let Ok(mut burster) = bursters.single_mut()
{
    burster.burst(40);
}
```

`bursters` is a query for `&mut Emitter` with the marker `Burster`. An emitter can burst
as often as wanted; what does not fit in its capacity is left out.

**A one-shot.** Often the burst is all there is: a coin is taken, a puff appears where
it was, and that is the end of it. `Emitter::burst_once(emitter, count)` sets the rate
to 0, asks for the burst, and makes the emitter despawn its own entity when the last
particle has died:

From `examples/embers/src/lib.rs`, lines 297-308:

```rust
// A burst that is made, plays and is gone, entity and all.
let mut pop = Emitter::new_2d(20);
pop.lifetime = (0.39, 0.39);
pop.velocity = Vec3::new(0.0, 90.0, 0.0);
pop.spread = Spread::Cone(180.0);
pop.size = (5.0, 1.0);
pop.color(Color(140, 255, 160), Color(0, 60, 20));
commands.spawn((
    OneShot,
    Emitter::burst_once(pop, 20),
    Transform::from_xyz(-60.0, -180.0, 5.0),
));
```

In a game you would run exactly this in the system that notices the pickup, with the
`Transform` of the thing that was taken instead of a fixed place. There is nothing to
clean up afterwards.

### Smoke and dust, trails and torches

**Smoke and dust are not light.** Added to the picture, grey smoke would glow. Put a
[`Blend`](reference.md#blend) component beside the emitter and its particles are mixed
the ordinary way instead, by their `opacity`. The grey square of `embers` does it (the
helper `square` makes an emitter whose one particle stands still, so that the example
can read its colour from the screen):

From `examples/embers/src/lib.rs`, lines 328-334:

```rust
let mut smoke = square(1, SMOKE);
smoke.opacity = (128, 128);
commands.spawn((
    smoke,
    Blend::Over,
    Transform::from_translation(SMOKE_AT.extend(5.0)),
));
```

`opacity` is how strongly a particle is drawn at the start and at the end of its life:
255 in full, 0 not at all. For a puff of dust that grows and fades you would set, for
example, `size` to (0.15, 0.6) and `opacity` to (140, 0), and give all four `colors` the
same dusty grey.

**A trail.** Make the emitter's entity a child of the thing that moves (a car, a
rocket). Particles live in the world once they have started, so they stay behind as the
thing moves on. Switch the stream on and off with `emitter.emitting` (only while the car
skids, say); bursts work either way. No example does this yet.

**A torch.** The opposite is `emitter.local = true`: the particles move with the emitter
(with its place, not its turn), as the flame of a torch that is carried does.

**A nozzle.** The emitter's turn and scale turn and scale the start velocity and the
`area`, so an emitter that is the child of a nozzle sprays wherever the nozzle points.
Gravity is always in the world: down stays down.

**A fire that already burns.** A new emitter is empty, so a fire needs a second to grow.
`emitter.step(seconds, &transform)` moves an emitter on by hand, as the engine does
every frame; call it fifty times with 0.02 before you spawn the emitter and the fire is
there in full in its first frame.

### A picture instead of a square

A plain particle is a square of one colour. `texture` gives it a picture: a frame of a
[`SpriteSheet`](reference.md#spritesheet), which is a texture cut into equal cells (see
[2D games](2d/sheets-and-tiles.md#sprite-sheets-and-animation)). A soft round dot makes fire and smoke
look far better than squares. `embers` paints its sheet in code, 16 by 8 pixels, two
frames of 8 by 8:

From `examples/embers/src/lib.rs`, lines 221-224:

```rust
let texture = display.load_texture(16, 8, &picture());
let parts = Parts {
    sheet: SpriteSheet::grid(texture, 8, 8, 2, 1),
};
```

and gives frame 1 of it, the dot, to the fire and to the burst:

From `examples/embers/src/lib.rs`, line 367:

```rust
fire.texture = Some((parts.sheet, 1));
```

The particle's colour multiplies the picture and its opacity multiplies the picture's
alpha, so a white dot takes whatever colour the particle has at that age. All particles
of an emitter show the same frame. In a game the picture would be a file: load it as any
other image (see [2D games](2d.md)) and make the sheet from it.

![The fire as overlapping squares](images/particles/fire-no-picture.png)
*The line `fire.texture = ...` taken out: the same fire as plain squares. Compare the
fire in the picture at the top of the chapter, which uses the soft dot.*

### The settings

Every setting is a public field of the emitter and can be changed at any time, also
while it runs.

| Field | Default (2D / 3D) | What it is |
|---|---|---|
| `rate` | 30 | New particles a second. 0: only bursts |
| `emitting` | `true` | Whether the rate runs; bursts work either way |
| `lifetime` | (1, 1) | Seconds a particle lives: each gets a time between the two |
| `velocity` | (0, 200, 0) / (0, 2, 0) | What a particle starts with, in units a second |
| `spread` | `Cone(20.0)` | How start velocities differ ([`Spread`](reference.md#spread)): `Spread::None`; `Cone(degrees)`, turned up to that far off `velocity` (180 is every direction; in 2D a fan); `Box(Vec3)`, up to that much more or less on each axis |
| `speed` | (1, 1) | The start speed is multiplied by a number between the two |
| `area` | zero | Particles start anywhere in a box this far each way around the emitter |
| `gravity` | zero | Added to the velocity every second: (0, -500, 0) falls in 2D, (0, -9.8, 0) in 3D |
| `drag` | 0 | The share of its speed a particle loses a second |
| `size` | (6, 2) / (0.2, 0.05) | Width and height at the start and at the end of its life, in pixels or metres |
| `colors` | white | Four colours, evenly through its life: at the start, a third, two thirds, the end. `emitter.color(start, end)` fills them from two |
| `opacity` | (255, 255) | How strongly it is drawn at the start and at the end |
| `texture` | `None` | `Some((sheet, frame))`: a picture instead of a square |
| `local` | `false` | Particles move with the emitter instead of staying behind |
| `once` | `false` | Despawn the entity when nothing is left (what `burst_once` sets) |
| [`Blend`](reference.md#blend) (a component beside the emitter) | added (`Blend::Add`) | `Blend::Over` for dust and smoke |

A change to `rate`, `lifetime`, `velocity`, `spread`, `speed` or `area` applies to
particles that start from then on. A change to `gravity`, `drag`, `size`, `colors`,
`opacity` or `texture` applies to every particle at once, the living ones too: gravity
and drag are read from the emitter at every step (`Emitter::advance`), and size and
colour are worked out from a particle's age when it is listed for drawing
(`Emitter::size_at`, `Emitter::color_at`).

What an emitter can tell you and do, besides:

| Method | What it does |
|---|---|
| `burst(count)` | Starts so many particles at the next step; what does not fit is left out |
| `Emitter::burst_once(emitter, count)` | A burst, and the entity despawned when the last particle has died |
| `color(start, end)` | Fills `colors` evenly from one to the other |
| `seed(number)` | Chooses the seed of its random numbers ([below](#the-same-particles-every-time)) |
| `live()`, `capacity()`, `particles()` | How many are alive, how many fit, and the living ones ([`Particle`](reference.md#particle): position, velocity, age from 0 to 1) |
| `finished()` | Nothing alive, no burst waiting, no rate running |
| `clear()` | Removes every particle at once |
| `step(seconds, &transform)` | What the engine does each frame, by hand |

### How particles are drawn

- A particle is a square that faces the screen, drawn as one rectangle of the graphics
  chip: two corners and one depth. A 3D particle's size on screen is its size in the
  world seen from its distance; one nearer than the camera's `near` or farther than its
  `far` is left out.
- **One batch an emitter.** The renderer begins a run of rectangles, writes every
  particle of the emitter into it, and goes on to the next thing (the function `draw` in
  `crates/bevy_ps2/src/particles.rs`). The blend mode and the picture are set once for
  the whole run, which is why all particles of an emitter share them.
- **3D emitters are see-through things.** They are drawn after every solid mesh, among
  the see-through meshes, the farthest first, by the distance of the *emitter* (not of
  each particle) from the camera. A particle behind a wall is hidden by it (the depth
  test is on: see *depth buffer* in the [glossary](glossary.md)); particles hide nothing
  (they do not write depth).
- **2D emitters** take their place among quads and sprites by `translation.z`.
- The particles of one emitter are drawn in no particular order. For light
  (`Blend::Add`) that makes no difference. With `Blend::Over` and strong opacities it
  can show where particles of one emitter overlap; keep such particles faint.
- A screen full of large particles costs fill rate like any see-through thing: the
  chip reads and writes each pixel once for every particle on it.

### The same particles every time

Particles are random: no two sparks of the fountain fly alike. And yet `embers` checks
that after 39 frames exactly 78 sparks are alive, and that the whole picture is the same
to the last pixel in every run. Two things make that possible.

**1. The random numbers repeat.** Each emitter has its own generator of random numbers
([`Rng`](reference.md#rng), explained in [Time, tweens and random
numbers](time.md)). It is whole-number arithmetic, the same on the console, a PC and the
web, and it is *seeded*: started from a number, the seed, that fixes every number that
follows. An emitter's seed comes from a counter of the emitters made so far (the
function `seed_for` in `crates/bevy_ps2/src/particles.rs`), so the first emitter of a
game always gets the same one, the second always the same, and so on.
`emitter.seed(7)` chooses it instead, and two emitters with the same seed and settings
make the same particles.

An example that makes its particles by hand does the same with a generator of its own.
`sparks` puts one in the world with a fixed seed:

From `examples/sparks/src/lib.rs`, lines 94-97:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .insert_resource(ClearColor(DARK))
    .insert_resource(Rng::new(0x1234_ABCD))
```

and every roll of the dice for a new spark comes from it:

From `examples/sparks/src/lib.rs`, lines 79-90:

```rust
fn launch(rng: &mut Rng, burst: bool) -> Vec2 {
    if burst {
        let turn = rng.next_f32() * core::f32::consts::TAU;
        let speed = 120.0 + rng.next_f32() * 260.0;
        Vec2::new(ps2_rt::float::cos(turn), ps2_rt::float::sin(turn)) * speed
    } else {
        Vec2::new(
            (rng.next_f32() - 0.5) * 220.0,
            330.0 + rng.next_f32() * 170.0,
        )
    }
}
```

`rng.next_f32()` is a number from 0 up to 1. The same seed gives the same sequence of
them in every run, so the same sparks fly.

**2. The clock is fixed.** What also decides where particles are is time. An emitter
moves by `Time::delta`, like the rest of a game, and that is the measured length of the
last frame: a little different every frame, on a console and on a PC alike. For a test
that counts particles or compares pictures, fix the clock, as `embers` does in its
`main`:

From `examples/embers/src/lib.rs`, lines 155-162:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .insert_resource(ClearColor(DARK))
    .init_resource::<Story>()
    // The script's clock: one PAL frame a frame. `control` hands time back.
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        20,
    )))
```

Every frame now counts as a fiftieth of a second, whatever the real clock says. 100
sparks a second are then exactly two a frame. When the checks are done, `embers` gives
the clock back so that a person sees the fountain at its real speed:

From `examples/embers/src/lib.rs`, lines 390-392:

```rust
if !matches!(*clock, TimeUpdateStrategy::Automatic) {
    *clock = TimeUpdateStrategy::Automatic;
}
```

Three small things to know when you count particles in a check of your own:

- Bevy's clock starts with the first frame, which therefore has no time in it: a burst
  starts in it, but a rate starts counting with the second frame. That is why `embers`
  expects 18 sparks, not 20, at its 10th frame.
- The fountain's lifetime is 0.99 seconds, not 1. At a fiftieth of a second a frame, a
  particle of 0.99 seconds is gone at its 50th step for certain; with exactly 1 second it
  would depend on how the last bit of fifty additions is rounded whether that is the
  50th step or the 51st.
- `sparks` does not fix the clock. Its checks are written so that they hold whatever the
  frames' lengths were ("no spark outlives its time", "most sparks are in the air"), and
  it never lets one frame count for more than a twentieth of a second.

With the clock fixed, `embers` draws the same picture, pixel for pixel, in the PC debug
build, the PC release build and the browser. On a console the arithmetic is the same but
its processor rounds the last bit of a multiplication differently, so a particle can
land a pixel off; that has not been looked at on a console yet.

### Try changing

All of these are changes to `examples/embers/src/lib.rs`, in the function `populate`.
After each, `./x pc embers --run` shows it and `./x pc embers --test` runs the checks.
The pictures are the example's 40th frame, as its checks see it. The check "the picture
is the software model's reference" compares the whole picture with a stored checksum, so
it fails after any change that can be seen: that is its job.

| Change | What you see | What the checks report |
|---|---|---|
| `fountain.rate = 100.0` to `200.0` | A fountain twice as dense, until the emitter is full: it holds 128, so from then on a new spark waits for an old one to die | 4 fail: "100 a second, two a frame: 18 sparks after 9 frames of time" (there are 36), "78 sparks after 39 frames of time" and "the fountain holds at 100: as many die as are born" (it is full, at 128), and the picture's checksum |
| `fountain.gravity` to `Vec3::ZERO` | The sparks never slow or fall back: a straight jet that climbs on | Only the picture's checksum fails: the counts do not depend on where particles are |
| `fountain.lifetime = (0.99, 0.99)` to `(0.49, 0.49)` | A short fountain: sparks cool and die on the way up, before they turn | 3 fail: "78 sparks after 39 frames of time" and "the fountain holds at 100: as many die as are born" (it holds at 50 now), and the checksum |
| `fire.size = (0.5, 0.1)` to `(1.0, 0.2)` | A fire twice as wide whose middle burns out to white: four times the area of light on the same spot | Only the checksum fails |
| `fountain.colors = HEAT` to `[HEAT[0]; 4]` | The sparks stay white to the end instead of cooling to red | Only the checksum fails |
| `fountain.spread = Spread::Cone(12.0)` to `Cone(60.0)` | A wide fan instead of a jet ([picture](images/particles/fountain-cone-60.png)); some sparks leave the screen at the left | 2 fail: the checksum, and "every particle alive was sent to the graphics chip": a particle wholly off the screen is left out and not counted (the closure `put` in `draw`, `crates/bevy_ps2/src/particles.rs`) |
| `burster.drag = 2.0` to `0.0` | The burst keeps its speed: a wider cloud at the same moment ([picture](images/particles/burst-no-drag.png)) | Only the checksum fails; "the burst has burnt out" still passes, because drag does not change how long a particle lives |
| Take out the line `fire.texture = Some((parts.sheet, 1));` | The fire as overlapping squares (the pictures [above](#a-picture-instead-of-a-square)) | Only the checksum fails |

![The example as it is](images/particles/embers-40.png)
*As it is. Look at the fountain, bottom left, and the fire in the middle.*

![A denser fountain](images/particles/fountain-rate-200.png)
*`rate` doubled to 200: denser, and full at 128 particles.*

![A jet of sparks that does not fall back](images/particles/fountain-no-gravity.png)
*`gravity` zero: nothing pulls the sparks down.*

![A short fountain](images/particles/fountain-half-life.png)
*`lifetime` halved: the sparks die before they turn.*

![A larger, whiter fire](images/particles/fire-size-doubled.png)
*The fire's `size` doubled: the overlapping light adds up to white.*

![White sparks](images/particles/fountain-one-colour.png)
*One colour for the whole life: the sparks no longer cool.*

### Common mistakes

- **Nothing appears.** The rate is 0 and no burst was asked for, or `emitting` is
  `false`; or the capacity is 0; or the colours are black (added to the picture, black
  is nothing); or a 2D emitter's `translation.z` is below a quad that covers it; or a 3D
  particle is nearer than the camera's `near` or farther than its `far`.
- **The stream thins out or stutters.** The emitter is full: capacity is less than
  `rate` times the longest lifetime. New particles are not started until old ones die.
  Give it more room.
- **A burst is smaller than asked for.** The same: what does not fit is left out.
- **The middle of a fire is a white blob.** Many bright particles overlap and add up.
  Use darker colours, fewer particles or smaller ones.
- **Smoke glows, or dark particles do not show at all.** They are being added to the
  picture. Put `Blend::Over` beside the emitter.
- **The entity is gone.** It was made with `burst_once` (or `once` is `true`) and its
  last particle has died. Queries for it find nothing from then on; that is how `embers`
  checks it.
- **Particles come in clumps behind a fast thing.** All particles of a frame start where
  the emitter is at the end of the frame. Raise the `area`, or lower the speed.
- **A count in a check is right on one machine and wrong on another.** The clock is not
  fixed: see [The same particles every time](#the-same-particles-every-time).
- **Adding one emitter changed the particles of another.** Seeds come from a counter of
  the emitters made so far, so an emitter made earlier moves the seeds of all that
  follow. Give an emitter whose exact particles matter a seed of its own with
  `emitter.seed(number)`.
- **Changing `gravity` bent the particles already in the air.** It applies to all of
  them at once, as `drag`, `size`, `colors` and `opacity` do.

### Used in

Every example in which `Emitter`, `Spread` or `Particle` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `Emitter` at `examples/draw-distance/src/lib.rs` line 294 | Smoke that is left out when it is out of range |
| [`embers`](particles/examples.md#the-embers-example) | `Emitter` at `examples/embers/src/lib.rs` line 209; `Spread` at line 213 | Every kind of emitter: a fountain, a burst on demand, a one-shot, a 3D fire, and still particles that are read back from the screen |
| [`playground`](blender/playground.md#the-playground-example) | `Emitter` at `examples/playground/src/lib.rs` line 108; `Spread` at line 152 | The game's own property `Puff` makes one of a colour typed in Blender; five objects have it |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Emitter` at `examples/reactions/src/lib.rs` line 226; `Spread` at line 230 | Sparks from the point of a hit |

No other example has an emitter yet. [`sparks`](particles/examples.md#the-sparks-example) makes its
particles by hand, from one entity a spark, for comparison.

### What particles cost

Console status: **passed on a console**, in `embers` (27 December 2026).

An emitter costs twice: its *step* (moving the particles on, starting new ones and
listing them for the renderer; 32 bytes a particle are read and written) and its
*drawing* (putting each one on screen and writing its registers).
`FrameStats::profile` has both, as `particle_step_micros` and `particle_draw_micros`,
and `FrameStats::particles` says how many were sent to the graphics chip (see
[Frame counters](debugging/counters-and-example.md#frame-counters)). `embers` shows the three on screen:

From `examples/embers/src/lib.rs`, lines 416-421:

```rust
if let Ok(mut text) = meters.single_mut() {
    text.text = format!(
        "{} PARTICLES  STEP {} US  DRAW {} US",
        stats.particles, stats.profile.particle_step_micros, stats.profile.particle_draw_micros
    );
}
```

What is sent to the graphics chip, by count:

| | Register writes (16 bytes each) |
|---|---|
| An emitter | 1, or 2 with a picture; 1 more where the blend mode changes |
| A particle without a picture | 3: colour, corner, corner |
| A particle with a picture | 5: colour, texture point, corner, texture point, corner |

1000 plain particles are 48 KB for the graphics chip, 1000 with a picture 80 KB. Two
triangles facing the camera, the other way to draw a particle, would be 12 to 18
writes and four points put through the camera instead of one.

Times for one emitter holding that many particles, small ones, from `embers`:

| Particles | Step, PC figure | Drawing, PC figure | Step, console | Drawing, console |
|---|---|---|---|---|
| 200, 2D | under 1 µs | 1 µs | 361 µs | 322 µs |
| 500, 2D | 1 µs | 3 µs | 895 µs | 796 µs |
| 1000, 2D | 3 µs | 7 µs | 1,767 µs | 1,586 µs |
| 200, 3D | under 1 µs | 1 µs | 360 µs | 712 µs |
| 500, 3D | 1 µs | 5 µs | 895 µs | 1,760 µs |
| 1000, 3D | 3 µs | 10 µs | 1,766 µs | 3,508 µs |

The PC figures are whole microseconds on a desktop processor (release build; three times as
much was seen while the machine was busy) and say only that the work grows with the number of
particles; a console is some five hundred times slower, and its columns are what `embers`
measured there on 27 December 2026: about 1.8 µs a particle for the step, 1.6 for drawing it
in 2D and 3.5 in 3D. So 500 particles in 3D take 2.7 ms of a frame's 20, and 1000 take 5.3.
Before the first 3D emitter of a frame is drawn the engine waits for the vector unit to finish
the solid meshes, as it does for any see-through thing that the CPU draws.

A game that has no `Emitter` has none of this code in its program and does none of
this work: the emitters' job and their drawing are put in place by the first emitter
that is made.

### Limits

- **4096 particles** (`Emitter::MOST`) is the most one emitter can hold and the most
  that are drawn in a frame from all emitters together; particles past that are still
  moved but not drawn. The renderer's list of them is one array of that size (80 KB),
  made when the first emitter is. The packet for the graphics chip has no fixed size:
  it grows, and is sent and started again whenever it passes 30,000 register writes, so
  no number of particles can overflow it. Long before 4096 the console's processor is
  the limit: measure with `embers`.
- An emitter never moves on by more than a tenth of a second in one step: a frame that
  took longer (a level was loading) does not fling particles across the screen.
- A particle is at most 512 pixels wide on screen.
- Particles are squares: no rotation, and one picture for all particles of an emitter
  (no animation through a sheet's frames yet).
- An emitter that moves fast leaves its new particles in clumps, one clump a frame:
  they all start where the emitter is at the end of the frame.
- No collision: particles pass through floors and walls.
- 3D particles are not lit and take no fog.

## Related chapters

- [Fog, glows and moving textures](effects.md): blend modes, which decide how a particle
  joins the picture behind it.
- [2D games](2d.md): rectangles, sprites and sprite sheets, and the `z` order that 2D
  emitters share with them.
- [Time, tweens and random numbers](time.md): the frame's time and `Rng`.
- [Testing](testing.md): checks, and a clock that is the same in every run.
- [Debugging](debugging.md): `FrameStats` and its counters.
- [The reference](reference.md#emitter): `Emitter`, `Spread`, `Particle`.
