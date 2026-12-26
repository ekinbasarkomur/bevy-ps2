# Particles

Sparks, smoke, dust and embers: many small pictures that are born, move, fade and
die, drawn in one batch. This chapter has the guide, the feature in short and the two
examples that show it.

## Particles

> **Not run on a console yet.** Everything here passes on a PC and in a browser
> (`examples/embers`, 34 checks) and compiles for the console. Its times on a console
> are not known: the [cost table](#what-particles-cost) has an empty column for them.
> Particles are added to the picture by default, so the note about `Blend::Add`
> [above](effects.md#what-is-not-confirmed) holds for them too.

A particle effect is many small squares that are born, fly for a moment and die:
sparks, fire, smoke, dust, the pop when something is picked up. An
[`Emitter`](reference.md#emitter) is one component that holds all of its particles in
an array of a fixed size, made once. A particle is not an entity. Nothing is spawned,
despawned or allocated while an emitter runs, and each emitter is sent to the graphics
chip as one run of rectangles.

There are two kinds, with the same settings:

| | Made with | Units | Drawn |
|---|---|---|---|
| 2D | `Emitter::new_2d(capacity)` | pixels, +y up, like a `Quad` | among quads and sprites, by its `translation.z`; follows `Camera2d` and `Parallax` |
| 3D | `Emitter::new_3d(capacity)` | metres | through the `Camera3d`: smaller with distance, hidden by solid things in front of it |

`examples/embers` shows both, checks them and measures them:

```sh
./x pc embers --run        # or: ./x web embers --run
```

### 1. A fire

Make an emitter, set what differs from the defaults, and spawn it where the fire is.
The `Transform` of the entity is where particles start.

```rust
use bevy_ps2::{Color, Emitter, Spread};

// At most 96 particles alive at once: 60 a second that live up to 0.9 seconds need 54.
let mut fire = Emitter::new_3d(96);
fire.rate = 60.0;                           // new particles a second
fire.lifetime = (0.5, 0.9);                 // each lives between these, in seconds
fire.velocity = Vec3::new(0.0, 1.8, 0.0);   // they start upwards, 1.8 m a second,
fire.spread = Spread::Cone(18.0);           // up to 18 degrees off that,
fire.area = Vec3::new(0.25, 0.0, 0.25);     // from anywhere on a patch of the floor
fire.size = (0.5, 0.1);                     // half a metre wide at first, 10 cm at the end
fire.colors = [                             // from pale yellow to almost nothing
    Color(120, 110, 90),
    Color(120, 70, 20),
    Color(90, 20, 10),
    Color(20, 4, 4),
];
commands.spawn((fire, Transform::from_xyz(0.0, 0.0, -3.0)));
```

- **How many it holds.** `capacity` is the most particles alive at once: about `rate`
  times the longest lifetime, plus the largest burst. When an emitter is full, new
  particles are simply not started.
- **Colours are light.** Particles are added to the picture
  ([`Blend::Add`](effects.md#glow-additive-and-subtractive-blending)): where they overlap they
  get brighter, black adds nothing, and a particle fades out by its colour going to
  black. Keep colours dark where many overlap, or the middle burns out to white.
- In a 2D game the same fire is `Emitter::new_2d(96)` with pixels for metres:
  `velocity` 150, `size` (24, 6), and a `translation.z` above what it should light.

### 2. A burst when a pickup is taken

`Emitter::burst_once` makes an emitter that throws out so many particles at once and
despawns its own entity when the last one has died. Spawn it where the thing was:

```rust
fn pick_up(mut commands: Commands, taken: Query<&Transform, Added<Taken>>) {
    for at in &taken {
        let mut pop = Emitter::new_2d(24);
        pop.lifetime = (0.3, 0.5);
        pop.velocity = Vec3::new(0.0, 160.0, 0.0);
        pop.spread = Spread::Cone(180.0);    // every direction
        pop.speed = (0.5, 1.0);              // some faster, some slower
        pop.drag = 2.0;                      // they slow down as they go
        pop.size = (6.0, 1.0);
        pop.color(Color(255, 240, 120), Color(80, 30, 0));
        commands.spawn((Emitter::burst_once(pop, 24), Transform::from_translation(at.translation)));
```

An emitter that stays can burst too, as often as wanted: `emitter.burst(40)` starts 40
particles at its next step, with the settings it has then. Set `rate` to 0 for an
emitter that only bursts.

### 3. Dust behind something that moves

Make the emitter a child of the thing. Particles live in the world once they have
started, so they stay behind as the thing moves on: a trail. Dust is not light, so mix
it the ordinary way with a [`Blend`](reference.md#blend) beside the emitter:

```rust
let mut dust = Emitter::new_3d(64);
dust.rate = 40.0;
dust.lifetime = (0.4, 0.8);
dust.velocity = Vec3::new(0.0, 0.6, 0.0);
dust.spread = Spread::Box(Vec3::new(0.4, 0.2, 0.4));
dust.drag = 1.5;
dust.size = (0.15, 0.6);                    // a puff grows
dust.color(Color(150, 140, 120), Color(150, 140, 120));
dust.opacity = (140, 0);                    // and fades away
let puffs = commands.spawn((dust, Blend::Over, Transform::from_xyz(0.0, 0.1, 0.8))).id();
commands.entity(car).add_child(puffs);
```

Switch it on and off with `emitter.emitting` (only while the car skids, say). The
opposite is `emitter.local = true`: the particles move with the emitter, as the flame
of a torch that is carried does.

### 4. A picture instead of a square

`texture` is a frame of a [`SpriteSheet`](reference.md#spritesheet): a soft round dot
makes fire and smoke look far better than squares. The particle's colour multiplies the
picture, its opacity the picture's alpha.

```rust
let dot = display.load_image_asset("dot.qoi")?;       // 16x16, white, soft at the rim
let (width, height) = display.texture_size(dot);
fire.texture = Some((SpriteSheet::grid(dot, width, height, 1, 1), 0));
```

All particles of an emitter show the same frame.

### The settings

| Field | Default (2D / 3D) | |
|---|---|---|
| `rate` | 30 | New particles a second. 0: only bursts |
| `emitting` | `true` | Whether the rate runs; bursts work either way |
| `lifetime` | (1, 1) | Seconds a particle lives: each gets a time between the two |
| `velocity` | (0, 200, 0) / (0, 2, 0) | What a particle starts with, in units a second |
| `spread` | `Cone(20.0)` | How start velocities differ: `Spread::None`; `Cone(degrees)`, turned up to that far off `velocity` (180 is every direction; in 2D a fan); `Box(Vec3)`, up to that much more or less on each axis |
| `speed` | (1, 1) | The start speed is multiplied by a number between the two |
| `area` | zero | Particles start anywhere in a box this far each way around the emitter |
| `gravity` | zero | Added to the velocity every second: (0, -500, 0) falls in 2D, (0, -9.8, 0) in 3D |
| `drag` | 0 | The share of its speed a particle loses a second |
| `size` | (6, 2) / (0.2, 0.05) | Width and height at the start and at the end of its life, in pixels or metres |
| `colors` | white | Four colours, evenly through its life. `emitter.color(start, end)` fills them from two |
| `opacity` | (255, 255) | How strongly it is drawn at the start and at the end |
| `texture` | `None` | `Some((sheet, frame))`: a picture instead of a square |
| `local` | `false` | Particles move with the emitter instead of staying behind |
| `once` | `false` | Despawn the entity when nothing is left (what `burst_once` sets) |

The emitter's turn and scale turn and scale the start velocity and the `area`, so an
emitter that is the child of a nozzle sprays wherever the nozzle points. Gravity is
always in the world.

### How particles are drawn

- A particle is a square that faces the screen, drawn as one rectangle of the graphics
  chip: two corners and one depth. A 3D particle's size on screen is its size in the
  world seen from its distance; one nearer than the camera's `near` or farther than its
  `far` is left out.
- **3D emitters are see-through things.** They are drawn after every solid mesh, among
  the see-through meshes, the farthest first, by the distance of the *emitter* (not of
  each particle) from the camera. A particle behind a wall is hidden by it (the depth
  test is on); particles hide nothing (they do not write depth).
- **2D emitters** take their place among quads and sprites by `translation.z`.
- The particles of one emitter are drawn in no particular order. For light
  (`Blend::Add`) that makes no difference. With `Blend::Over` and strong opacities it
  can show where particles of one emitter overlap; keep such particles faint.
- A screen full of large particles costs fill rate like any see-through thing: the
  chip reads and writes each pixel once for every particle on it.

### The same particles every time

Each emitter has its own random numbers ([`Rng`](reference.md#rng): whole-number
arithmetic, the same on the console, a PC and the web). Its seed comes from a counter
of the emitters made so far, so the first emitter of a game always gets the same one;
`emitter.seed(7)` chooses it instead, and two emitters with the same seed and settings
make the same particles.

What also decides where particles are is time. An emitter moves by `Time::delta`, like
the rest of a game, and that is the measured length of the last frame: a little
different every frame, on a console and on a PC alike. For a test that compares
pictures, fix the clock, as `examples/embers` and `examples/tiles` do:

```rust
// Every frame counts as a fiftieth of a second, whatever the clock says.
app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)));
```

With the clock fixed, `embers` draws the same picture, pixel for pixel, in the PC
debug build, the PC release build and the browser. (Bevy's clock starts with the first
frame, which therefore has no time in it: a rate starts counting with the second.) On
a console the arithmetic is the same but its processor rounds the last bit of a
multiplication differently, so a particle can land a pixel off; that has not been
looked at on a console yet.

### What particles cost

An emitter costs twice: its *step* (moving the particles on, starting new ones and
listing them for the renderer; 32 bytes a particle are read and written) and its
*drawing* (putting each one on screen and writing its registers).
`FrameStats::profile` has both, as `particle_step_micros` and `particle_draw_micros`,
and `FrameStats::particles` says how many were sent to the graphics chip.

What is sent, by count:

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
| 200, 2D | under 1 µs | 1 µs | | |
| 500, 2D | 1 µs | 3 µs | | |
| 1000, 2D | 3 µs | 7 µs | | |
| 200, 3D | under 1 µs | 1 µs | | |
| 500, 3D | 1 µs | 5 µs | | |
| 1000, 3D | 3 µs | 10 µs | | |

The PC figures are whole microseconds on a desktop processor (release build; three
times as much was seen while the machine was busy) and say only that the work grows
with the number of particles; a console is far slower, and its column is
empty until `embers` has run on one (`console-todo/particles.md`). Before the first 3D
emitter of a frame is drawn the engine waits for the vector unit to finish the solid
meshes, as it does for any see-through thing that the CPU draws.

A game that has no `Emitter` has none of this code in its program and does none of
this work: the emitters' job and their drawing are put in place by the first emitter
that is made.

### Limits

- **4096 particles** (`Emitter::MOST`) is the most one emitter can hold and the most
  that are drawn in a frame from all emitters together; particles past that are still
  moved but not drawn. The renderer's list of them is one array of that size (80 KB),
  made when the first emitter is. The packet for the graphics chip has no fixed size:
  it grows, and is sent and started again whenever it passes 30,000 register writes, so no
  number of particles can overflow it. Long before 4096 the console's processor is the
  limit: measure with `embers`.
- A particle is at most 512 pixels wide on screen.
- Particles are squares: no rotation, and one picture for all particles of an emitter
  (no animation through a sheet's frames yet).
- An emitter that moves fast leaves its new particles in clumps, one clump a frame:
  they all start where the emitter is at the end of the frame.
- No collision: particles pass through floors and walls.
- 3D particles are not lit and take no fog.

## The features of this chapter, one by one

### Particles

#### What it is

Many small squares that are born, fly for a moment and die: sparks, fire, smoke, dust,
the pop when something is picked up. An `Emitter` is one component that holds all of its
particles in an array of a fixed size, made once. A particle is not an entity, and
nothing is spawned or allocated while an emitter runs. There are 2D and 3D emitters.

#### Turn it on

Spawn an [`Emitter`](reference.md#emitter) with a `Transform`, which is where
particles start. The emitters' job and their drawing are put in place by the first
emitter that is made: a game without one has none of this code and does none of this
work.

#### Smallest example

```rust
use bevy_ps2::{Color, Emitter, Spread};

let mut sparks = Emitter::new_2d(128);                // at most 128 alive at once
sparks.rate = 100.0;
sparks.velocity = Vec3::new(0.0, 400.0, 0.0);
sparks.spread = Spread::Cone(15.0);
sparks.gravity = Vec3::new(0.0, -500.0, 0.0);
sparks.color(Color(255, 220, 110), Color(110, 36, 44));
commands.spawn((sparks, Transform::from_xyz(0.0, -150.0, 5.0)));
```

#### Settings and defaults

| Setting | Default (2D / 3D) | What it is |
|---|---|---|
| `Emitter::new_2d(capacity)` / `new_3d(capacity)` | | Pixels, drawn among quads and sprites by `translation.z` / metres, drawn through the camera |
| `burst(count)`, `Emitter::burst_once(emitter, count)` | | So many particles at once; `burst_once` also despawns the entity when the last has died |
| `rate`, `emitting` | 30, `true` | New particles a second, and whether that runs |
| `lifetime` | (1, 1) | Seconds a particle lives: between the two |
| `velocity` | (0, 200, 0) / (0, 2, 0) | What a particle starts with, in units a second |
| `spread`, `speed` | `Cone(20.0)`, (1, 1) | How start velocities differ ([`Spread`](reference.md#spread)), and a factor on their length |
| `area`, `gravity`, `drag` | zero, zero, 0 | The box particles start in; what is added to the velocity every second; the share of speed lost a second |
| `size` | (6, 2) / (0.2, 0.05) | Width and height at the start and the end of its life |
| `colors`, `opacity` | white, (255, 255) | Four colours through its life (`color(start, end)` fills them); strength at the start and the end |
| `texture` | `None` | `Some((sheet, frame))`: a picture instead of a square |
| `local`, `once` | `false`, `false` | Particles move with the emitter; despawn the entity when nothing is left |
| [`Blend`](reference.md#blend) (component) | added (`Blend::Add`) | Beside the emitter: `Blend::Over` for dust and smoke |

#### Blender properties

None: this is set in code.

#### Example program

- [`embers`](#the-embers-example): a fountain, a burst on demand and a one-shot, with
  and without a picture, in 2D and in 3D behind and in front of a wall and glass; the
  cost of 200, 500 and 1000 particles printed.
- [`sparks`](#the-sparks-example): the older way, for comparison: one entity with a
  `Quad` per spark.

#### Used in

Every example in which `Emitter`, `Spread`, `Particle` or `Rng` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](#the-embers-example) | `Emitter` at `examples/embers/src/lib.rs` line 209; `Spread` at line 213 |  |
| [`forage`](examples/forage.md) | `Rng` at `examples/forage/src/lib.rs` line 193 |  |
| [`gleamway`](examples/gleamway.md) | `Rng` at `examples/gleamway/src/world.rs` line 585 |  |
| [`sparks`](#the-sparks-example) | `Rng` at `examples/sparks/src/lib.rs` line 79 |  |
| [`tweens`](time.md#the-tweens-example) | `Rng` at `examples/tweens/src/lib.rs` line 362 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. Its times on a console
  are not known.
- Each emitter is sent to the graphics chip as one run of rectangles: 3 register writes
  a particle, 5 with a picture. `FrameStats::particles` counts them.
- 4096 particles (`Emitter::MOST`) is the most one emitter holds and the most drawn in
  a frame from all emitters together. A full emitter starts no new particles.
- Particles are squares: no rotation, one picture for all particles of an emitter, at
  most 512 pixels wide on screen.

#### Guide and reference

- Guide: [Effects: Particles](#particles-1),
  [what particles cost](#what-particles-cost)
- Reference: [`Emitter`](reference.md#emitter), [`Spread`](reference.md#spread),
  [`Particle`](reference.md#particle), [`Rng`](reference.md#rng)
- Related features: [Blend modes: glow and shade](effects.md#blend-modes-glow-and-shade),
  [Billboards](models.md#billboards), [Random numbers that repeat](time.md#random-numbers-that-repeat)

## The examples of this chapter

### The `sparks` example

#### What it shows

A fountain of sparks made of small quads, one entity for each spark, with the frame's work
time on screen. The engine's own particle system is in [`embers`](#the-embers-example).

#### Picture

![The example sparks on screen](images/examples/sparks.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sparks --run` |
| In a browser | `./x web sparks --run` |
| On a console | `./x ps2 sparks --release --run` |
| Its checks | `./x pc sparks --test`, `./x web sparks --test`, `./x ps2 sparks --release --test` |

#### Controls

Left stick or d-pad left and right: move the nozzle. Cross: a burst. D-pad up and down:
more or fewer sparks (40 to 400). In a test and on a console a script plays the first
seconds.

#### What it checks

6 checks in a run on a PC (`./x pc sparks --test`); the program prints each with `ok` or
`FAIL`:

- there are as many sparks as asked for, all drawn
- no spark outlives its time
- sparks stay near the fountain
- most sparks are in the air
- sparks of every heat are on screen
- a spark shrinks as it cools

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 168 |
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 113 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 95 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 120 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 122; `GamepadButton` at line 140 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 125 |
| [Particles](#particles-2) | `Rng` at `src/lib.rs` line 79 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 239 |
| [Random numbers that repeat](time.md#random-numbers-that-repeat) | `Rng` at `src/lib.rs` line 79 |
- **Engine types:** [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad), [`Rng`](reference.md#rng),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/sparks/src/lib.rs`.

#### See also

- Guide: [Particles](#particles-1)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `embers` example

#### What it shows

Particles from the engine's `Emitter`: a fountain, a burst on demand and a one-shot, with
and without a picture, in 2D and in 3D behind and in front of a wall and a pane of glass.
In a test it also prints what 200, 500 and 1000 particles cost.

#### Picture

![The example embers on screen](images/examples/embers.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc embers --run` |
| In a browser | `./x web embers --run` |
| On a console | `./x ps2 embers --release --run` |
| Its checks | `./x pc embers --test`, `./x web embers --test`, `./x ps2 embers --release --test` |

#### Controls

Left stick or d-pad: move the fountain. Cross: a burst. In a test and on a console a
script plays the first seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 242 |
| [Sprite sheets and animation](2d.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 137 |
| [Tile maps](2d.md#tile-maps) | `SpriteSheet` at `src/lib.rs` line 137 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 156 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 374 |
| [Blend modes: glow and shade](effects.md#blend-modes-glow-and-shade) | `Blend` at `src/lib.rs` line 238; `AlphaMode` at line 238 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 377; `GamepadButton` at line 404 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 476 |
| [Baked light](lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 204 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 202; `Camera3d` at line 227 |
| [Materials](models.md#materials) | `AlphaMode` at `src/lib.rs` line 238; `.unlit` at line 204 |
| [Particles](#particles-2) | `Emitter` at `src/lib.rs` line 209; `Spread` at line 213 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 142 |
- **Engine types:** [`AlphaMode`](reference.md#alphamode),
  [`Blend`](reference.md#blend), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`Emitter`](reference.md#emitter),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`MeshId`](reference.md#meshid),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Spread`](reference.md#spread), [`SpriteSheet`](reference.md#spritesheet),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/embers/src/lib.rs`.

#### See also

- Guide: [Particles](#particles-1)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
