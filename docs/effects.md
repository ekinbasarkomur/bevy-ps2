# Effects

How to add the things that make a picture lively: light that glows, particles, fog and
moving water. Each section is one effect, independent of the
others: what to add to a game, step by step, and what it costs on a console.

| Effect | Add | Cost on a console |
|---|---|---|
| [A glow, fire, sparks, a beam](#glow-additive-and-subtractive-blending) | `Blend::Add` (component) beside a `Quad`, `Sprite` or `Mesh3d` | one register write where the mode changes; for meshes, a wait where it changes |
| [Dark smoke, shade, ink](#glow-additive-and-subtractive-blending) | `Blend::Subtract` | the same |
| [Sparks, fire, dust, a burst](#particles) | an `Emitter` (component) | 3 register writes a particle, 5 with a picture; not timed on a console yet |
| [Fog by distance](#fog) | the `Fog` resource | not measured; see the section |
| [Water, lava, a conveyor belt](#water-and-other-moving-textures) | `UvScroll` (component) beside a `Mesh3d` | not measured; see the section |

A game that adds none of this draws exactly what it drew before, and sends the graphics
chip exactly what it sent before.

## Glow: additive and subtractive blending

> **Not run on a console yet.** On a PC and in a browser these two modes are drawn by
> the software model of the graphics chip with arithmetic taken **from the chip's
> public documentation, not measured on a console**. Everything else the model draws
> was measured first. Until `examples/blends` has been run on a console (see
> [What is not confirmed](#what-is-not-confirmed)), a glow can come out a step
> brighter or darker on a console than on a PC, and `examples/mixes` has no console
> checksum.

Something see-through is normally mixed *over* what is behind it: half-clear red glass
in front of a white wall gives pink. That is wrong for light. A flame does not cover
the wall behind it, it adds its light to it. [`Blend`](reference.md#blend) says how a
thing is mixed with what is already drawn:

| `Blend` | What the screen gets | For |
|---|---|---|
| `Over` (the default) | the thing over the background, by its alpha | glass, water, smoke, every ordinary sprite |
| `Add` | background + thing × alpha, stopping at white | glows, fire, sparks, beams, lamps, magic |
| `Subtract` | background − thing × alpha, stopping at black | dark smoke, shade, ink, a vignette |

With `Add`, black adds nothing, so a picture on a black background needs no alpha at
all: the black simply is not there. With `Subtract`, black takes nothing away.

`examples/mixes` shows all three on rectangles, sprites and meshes, and checks each
pixel against the formula:

```sh
./x pc mixes --run        # or: ./x web mixes --run
```

### 1. A glowing rectangle or sprite

Put a `Blend` on the entity, next to its `Quad` or `Sprite`. Nothing else changes:

```rust
use bevy_ps2::{Blend, Color, Quad, Sprite};

// A beam of light: its colour is added to whatever it crosses.
commands.spawn((
    Quad { size: Vec2::new(300.0, 6.0), color: Color(90, 60, 20) },
    Blend::Add,
    Transform::from_xyz(0.0, 40.0, 5.0),
));

// A soft round glow from a picture: bright in the middle, black (or clear) at the rim.
commands.spawn((
    Sprite::new(glow_picture, Vec2::splat(96.0)),
    Blend::Add,
    Transform::from_xyz(120.0, -30.0, 5.0),
));
```

- A `Quad` adds (or takes away) its `color` in full. To make it fainter, make the
  colour darker: half the numbers is half the glow.
- A `Sprite` adds its texels times its `tint`, by the texture's alpha times its
  `opacity`. Fade a glow out by lowering `opacity`.
- The layer rule is the one for all 2D: a higher `translation.z` is drawn later. A glow
  lights what was drawn before it, so give it a higher `z` than what it should light.
  Among glows the order does not matter: adding gives the same sum either way.
- Several glows on one spot add up, and each channel stops at full brightness. Keep
  the colours of things that overlap a lot dark (sparks: 40 to 80 a channel), or the
  middle burns out to white, which is sometimes exactly what is wanted.

### 2. A glowing mesh

The same component beside a [`Mesh3d`](reference.md#mesh3d):

```rust
use bevy_ps2::{Blend, Color, Mesh, Mesh3d};

// The light of a lamp: a ball that is added to what is behind it.
let ball = meshes.add(Mesh::sphere(0.6, 8, 12));
let mut halo = Mesh3d::new(ball, Color(120, 90, 30));
halo.unlit = true;        // its own colour, whatever the lights do
halo.opacity = 200;       // how much of it is added
commands.spawn((halo, Blend::Add, Transform::from_xyz(2.0, 1.5, -3.0)));
```

A mesh with `Blend::Add` or `Blend::Subtract` is see-through, whatever its
`alpha_mode` says. The rules for see-through meshes hold for it:

- It is drawn after every solid mesh, with the other see-through ones, farthest first.
- It is hidden by solid things in front of it (the depth test is on) and it hides
  nothing itself (it does not write depth): two glows that cross both show.
- How much is added is the texture's alpha times `opacity`. `AlphaMode::Cutout` still
  leaves out the pixels below its number.
- Mark it `unlit` unless the glow should be shaded by the lights like a solid thing.
- A closed shape adds its front only (its back faces are not drawn). Set
  `double_sided` to add both, which doubles the glow where they overlap.

### 3. From Blender

Give the **object** a custom property named `Blend` with the text `add` (or
`subtract`): Object Properties → Custom Properties → New, then the gear to set the
name and the type "String". The object's meshes arrive with the `Blend` component.
Give its material an Emission shader as well, so that it is unlit. More in
[From Blender to the PS2](BLENDER.md#glows).

### What it costs

The mode is one register of the graphics chip, and the engine writes it only where the
mode changes from one thing to the next:

- **2D**: one register write when a quad or sprite with another `Blend` follows, and
  one to put ordinary mixing back. Give glows that belong together neighbouring `z`
  values and they share one write.
- **3D**: the same write, but before it the engine must wait until the vector unit has
  drawn everything queued so far (the same wait a see-through mesh at the edge of the
  view already causes). Glows that follow each other, far to near, share it; a glow
  between two panes of glass costs two.
- Filling pixels costs what any see-through thing costs: the chip reads each pixel
  before it writes it. A screen-sized glow is a screen of blended pixels.

None of this has been timed on a console yet.

### What is not confirmed

The graphics chip mixes a pixel by one formula, per colour channel:

```text
((A - B) * C >> 7) + D
```

A, B and D are each the source colour, the destination colour or zero; C is an alpha,
where 0x80 means 1.0. Ordinary transparency is `(source − destination) × alpha +
destination`, and the software model's version of that was measured on a console.
`Add` is `(source − 0) × alpha + destination` and `Subtract` is `(0 − source) × alpha +
destination`. For those two the model follows the public documentation of the chip:

| | The model does | Known from |
|---|---|---|
| The formula and which input each setting chooses | as above | documentation |
| Rounding of the product | shifted down 7 bits, towards minus infinity | measured for `Over`; assumed the same for the others |
| A result above 255 or below 0 | stops at 255 or 0 (the engine always sets "clamp") | documentation |
| The alpha left in the picture | the source's | measured for `Over` |

`examples/blends` is the measurement: 14 grids of 512 blended cells each (every
combination of eight source values, eight alphas and eight destination values, with
and without a texture, with the alpha coming from the texture and from the corner),
each read back and compared with the formula. On a PC it compares the model with
itself and passes. Run on a console it lists every pixel that differs. Until then:

- pictures with `Add` and `Subtract` are the model's, and `mixes` prints its checksum
  as such;
- a game that uses neither is not affected in any way.

## Particles

> **Not run on a console yet.** Everything here passes on a PC and in a browser
> (`examples/embers`, 34 checks) and compiles for the console. Its times on a console
> are not known: the [cost table](#what-particles-cost) has an empty column for them.
> Particles are added to the picture by default, so the note about `Blend::Add`
> [above](#what-is-not-confirmed) holds for them too.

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
  ([`Blend::Add`](#glow-additive-and-subtractive-blending)): where they overlap they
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

### Bursts that start themselves: reactions

Sparks where a blade lands, dust under a foot, smoke where something died: a burst
tied to something that happens. A component does it, with no system of the game:

```rust
let mut sparks = Emitter::new_3d(96);
sparks.rate = 0.0;               // only bursts
sparks.velocity = Vec3::Y * 3.0; // along its own +y
sparks.spread = Spread::Cone(50.0);
let sparks = commands.spawn(sparks).id();

commands.entity(enemy).insert((BurstOnHit::new(sparks, 8), BurstOnDeath::new(smoke, 12)));
commands.entity(hero).insert(BurstOnEvent::new("Step", dust, 4).at(left_foot));
```

| Component | Bursts when | Where |
|---|---|---|
| [`BurstOnHit`](reference.md#burstonhit) | the entity is hit | at the point of the hit, thrown off the surface |
| [`BurstOnEvent`](reference.md#burstonevent) | its animation plays through an event of that name | where it is, or at another entity (a foot) |
| [`BurstOnDeath`](rules-reference.md#burstondeath) | its health reaches zero | where it stands, plus an offset |

One emitter entity holds the particles of every burst of its kind, wherever they start:
nothing is spawned for a burst. [`burst_at`](reference.md#burst_at) is the same for a
burst of your own at any point, and `DespawnWhenFinished::particles()` removes an
emitter's entity when its last particle has died.

The guide is
[Hits, section 14: Reactions](hits.md#14-reactions-sounds-sparks-and-clean-up-by-component);
`examples/reactions` shows and checks them.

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
## Fog

Fog by distance: the further a mesh is from the camera, the more of one colour it
takes, until it is that colour and nothing else. It hides the far end of a level, gives
depth to a long view, and with the sky's horizon in the same colour it makes the ground
melt into the sky. `examples/mist` is the place to copy from, and `examples/fog` shows
a world-sized view (blocks out to 100 metres, the fog changed while it runs):

```sh
./x pc mist --run        # or: ./x web mist --run
./x pc fog --run
```

> **Not run on a console yet.** Fog passes its checks on a PC and on the web, and the
> console build links. On a console fogged meshes go to the vector unit, through two
> programs of their own; those programs were checked on a PC on a model of the vector
> unit, not on the chip. How the graphics chip mixes the fog's colour in and how it
> steps fog across a triangle are taken from open documentation, not measured; the
> picture on a console may differ by a step of colour until they have been (see
> [What it costs](#what-fog-costs)).

### 1. Switch it on

Fog is one resource: a colour, the distance where it begins and the distance where
nothing else is left, in metres from the camera.

```rust
use bevy_ps2::{Color, Fog};

const MIST: Color = Color(168, 178, 190);

App::new()
    .add_plugins(Ps2Plugin)
    .insert_resource(Fog::new(MIST, 8.0, 30.0))
    // ...
```

Every mesh is fogged from then on, lit or baked, textured or not, see-through or solid.
Remove the resource (`commands.remove_resource::<Fog>()`) to switch it off again, or
change its fields at any time: a `start` and `end` that close in over a few seconds make
weather.

The three numbers are all there is to set, and any values work: a thin haze over a big
world (`Fog::new(grey, 45.0, 95.0)` with the camera's `far` at 100), thick fog in a
cave (`Fog::new(dark, 3.0, 12.0)`), a coloured one for a poisoned swamp. The fog is a
straight line over distance between `start` and `end`: that is the one kind the
graphics chip does in hardware, at no cost per pixel. (A curved fog, thinning out
slowly, would need more work per corner on the vector unit; it is not offered.)

### 2. Make the horizon join

The [`Sky`](reference.md#sky) is not fogged, and neither is the
[`ClearColor`](reference.md#clearcolor). Give the fog the colour the sky has at the
horizon, and where the level fades out the sky takes over without a seam:

```rust
app.insert_resource(ClearColor(MIST))
    .insert_resource(Sky::new(Color(70, 100, 150), MIST, MIST))
    .insert_resource(Fog::new(MIST, 8.0, 30.0));
```

Set the camera's `far` at or a little beyond the fog's `end`: what is further away is
all one colour anyway, and need not be drawn.

### 3. Leave something out

An entity with `NoFog` beside its `Mesh3d` is drawn as if there were no fog: a beacon
that must be seen from anywhere, a pickup's marker, or a sky dome and far mountains
that are meshes of their own.

```rust
commands.spawn((Mesh3d::new(beacon, Color(255, 220, 40)), NoFog, Transform::from_xyz(-2.0, 1.5, -24.0)));
```

From Blender: a custom property `NoFog` on the object
([From Blender to the PS2](BLENDER.md#behaviour-custom-properties)).

2D things (quads, sprites, text) are never fogged.

### 4. Cut long surfaces into pieces

Fog is worked out at the corners of triangles and blended in between, the way light is.
A floor made of one triangle that runs from your feet to the far distance has "no fog"
at one corner and "all fog" at another, and a straight blend between the two is not
what the middle should look like. Give floors and long walls an edge every few metres
(`examples/mist` uses ground pieces of four metres). A level cut into tiles for baked
light is already fine.

### 5. Pair it with a draw distance

Fog hides the far end of the world; a [draw distance](draw-distance.md) stops drawing
it. Together nothing is seen to appear: let the fog close a little before the distance
at which things come back.

```rust
commands.insert_resource(DrawDistance::new(60.0));    // out from 66 m, back from 54 m
commands.insert_resource(Fog::new(SKY, 30.0, 52.0));
```

### How it works

- The distance is the mesh corner's depth straight ahead of the camera, not the length
  of the line of sight. That number is there anyway, so fog costs the vector unit
  almost nothing; the price is that turning on the spot changes the fog at the edges of
  the picture a little.
- A corner gets a fog value from 255 (nearer than `start`: no fog) to 0 (beyond `end`).
  The graphics chip steps the value across the triangle and shows, per colour channel,
  `(colour × value + fog colour × (256 − value)) / 256`, after the texture and before
  see-through mixing. A value of 255 is therefore 255 parts in 256: with fog on, the
  nearest things can be one step darker or lighter than without.
- A [`BlobShadow`](reference.md#blobshadow) fades with distance as the ground under it
  does.

### What fog costs

| | Per fogged triangle | State |
|---|---|---|
| PC and web | nothing you would notice | works today |
| Console | the vector unit: 73 cycles a triangle instead of 70 (one white light or baked), 85 instead of 82 (coloured lights), on a model of the vector unit; the frame time is not measured | built; not run |

A game without the `Fog` resource runs the code it ran before: same programs, same
packets, same speed, and its program does not carry the fog programs.

The vector unit runs fogged meshes with two more programs (`mesh_fog.vsm`,
`mesh_lit_fog.vsm`, 1.8 KB together). The first frame with fog loads them, behind the
two it always has; until then (one frame) fogged meshes are drawn by the main CPU. They
are assembled, and on a PC the engine's tests run their bytes on a model of the vector
unit and find them equal to their Rust references word for word. They have not run on a
console: `console-todo/fog.md` says what to run there.

## Water and other moving textures

A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a
waterfall. The mesh stays as it is; a number is added to its texture coordinates when it
is drawn. The pond in `examples/mist` does it.

> **Not run on a console yet.** It passes its checks on a PC and on the web and
> links for the console, where such a mesh goes to the vector unit in a game with fog
> and is drawn by the main CPU in one without (see
> [What it costs](#what-a-moving-texture-costs)).

### 1. A mesh with a repeating texture

Any textured mesh will do. Its texture must repeat, which is what `Mesh3d` does unless
you set `repeat` to false, and should tile: its left edge must continue its right edge
(and top continue bottom, if it moves that way).

```rust
let water = display.load_image_asset("water.qoi").expect("water.qoi");
let mut pond = Mesh3d::new(pond_mesh, Color(255, 255, 255)).textured(water);
pond.unlit = true;
```

### 2. Add `UvScroll`

```rust
use bevy_ps2::UvScroll;

// A quarter of the texture's width a second across, a tenth of its height down.
commands.spawn((pond, UvScroll::new(Vec2::new(0.25, 0.1)), Transform::default()));
```

`speed` is in turns of the texture a second: 1.0 slides the whole picture past once a
second. The picture moves towards smaller texture coordinates; a negative speed moves it
the other way. Change `speed` at any time (a belt that stops, a river that rises).

From Blender, two custom properties on the object do the same: `ScrollU` and `ScrollV`,
each a speed in turns a second
([From Blender to the PS2](BLENDER.md#behaviour-custom-properties)).

### 3. Or place the texture yourself

`UvScroll` has a second field, `offset`: what is added to the texture coordinates right
now. With `speed` at zero nothing moves by itself and the game writes `offset`: a dial,
a scrolling display, an animation in steps.

```rust
fn tick(mut dials: Query<&mut UvScroll, With<Dial>>, score: Res<Score>) {
    for mut dial in &mut dials {
        dial.offset.x = score.0 as f32 / 10.0;   // a strip of ten digits
    }
}
```

The engine keeps `offset` within 0..1 each way (−0.25 becomes 0.75): a whole turn of a
repeating texture changes nothing, and it keeps the coordinates within what the
graphics chip can address. That limit is about 2047 texels from the texture's corner,
whatever the texture's size: a mesh's own coordinates times the texture's width, plus
one more width for the offset, must stay under it. A 64-texel water texture can repeat
30 times across one mesh; a 256-texel one, 7 times.

### What a moving texture costs

| | | State |
|---|---|---|
| PC and web | nothing you would notice | works today |
| Console, in a game with fog | the offset rides on instructions that are there anyway; the program is the one fog uses, 73 cycles a triangle instead of 70 (85 instead of 82 with coloured lights), on a model of the vector unit | built; not run |
| Console, in a game without fog | **the main CPU draws the mesh** instead of the vector unit: the programs are loaded by the fog only (the scene loader names `UvScroll`, so loading them for moving textures would put them into every game with scenes) | built; not run |

A game without a `UvScroll` pays nothing: the one system that moves the offsets finds
none and returns. A `UvScroll` whose offset is zero (at rest) is drawn by the ordinary
program, like any other mesh.
