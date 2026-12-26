# Particles

Category: [Features](README.md) › Lighting and effects

## What it is

Many small squares that are born, fly for a moment and die: sparks, fire, smoke, dust,
the pop when something is picked up. An `Emitter` is one component that holds all of its
particles in an array of a fixed size, made once. A particle is not an entity, and
nothing is spawned or allocated while an emitter runs. There are 2D and 3D emitters.

## Turn it on

Spawn an [`Emitter`](../reference.md#emitter) with a `Transform`, which is where
particles start. The emitters' job and their drawing are put in place by the first
emitter that is made: a game without one has none of this code and does none of this
work.

## Smallest example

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

## Settings and defaults

| Setting | Default (2D / 3D) | What it is |
|---|---|---|
| `Emitter::new_2d(capacity)` / `new_3d(capacity)` | | Pixels, drawn among quads and sprites by `translation.z` / metres, drawn through the camera |
| `burst(count)`, `Emitter::burst_once(emitter, count)` | | So many particles at once; `burst_once` also despawns the entity when the last has died |
| `rate`, `emitting` | 30, `true` | New particles a second, and whether that runs |
| `lifetime` | (1, 1) | Seconds a particle lives: between the two |
| `velocity` | (0, 200, 0) / (0, 2, 0) | What a particle starts with, in units a second |
| `spread`, `speed` | `Cone(20.0)`, (1, 1) | How start velocities differ ([`Spread`](../reference.md#spread)), and a factor on their length |
| `area`, `gravity`, `drag` | zero, zero, 0 | The box particles start in; what is added to the velocity every second; the share of speed lost a second |
| `size` | (6, 2) / (0.2, 0.05) | Width and height at the start and the end of its life |
| `colors`, `opacity` | white, (255, 255) | Four colours through its life (`color(start, end)` fills them); strength at the start and the end |
| `texture` | `None` | `Some((sheet, frame))`: a picture instead of a square |
| `local`, `once` | `false`, `false` | Particles move with the emitter; despawn the entity when nothing is left |
| [`Blend`](../reference.md#blend) (component) | added (`Blend::Add`) | Beside the emitter: `Blend::Over` for dust and smoke |

## Blender properties

None: this is set in code.

## Example program

- [`embers`](../examples/embers.md): a fountain, a burst on demand and a one-shot, with
  and without a picture, in 2D and in 3D behind and in front of a wall and glass; the
  cost of 200, 500 and 1000 particles printed.
- [`sparks`](../examples/sparks.md): the older way, for comparison: one entity with a
  `Quad` per spark.

## Used in

Every example in which `Emitter`, `Spread`, `Particle` or `Rng` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](../examples/embers.md) | `Emitter` at `examples/embers/src/lib.rs` line 209; `Spread` at line 213 |  |
| [`forage`](../examples/forage.md) | `Rng` at `examples/forage/src/lib.rs` line 193 |  |
| [`gleamway`](../examples/gleamway.md) | `Rng` at `examples/gleamway/src/world.rs` line 585 |  |
| [`sparks`](../examples/sparks.md) | `Rng` at `examples/sparks/src/lib.rs` line 79 |  |
| [`tweens`](../examples/tweens.md) | `Rng` at `examples/tweens/src/lib.rs` line 362 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. Its times on a console
  are not known.
- Each emitter is sent to the graphics chip as one run of rectangles: 3 register writes
  a particle, 5 with a picture. `FrameStats::particles` counts them.
- 4096 particles (`Emitter::MOST`) is the most one emitter holds and the most drawn in
  a frame from all emitters together. A full emitter starts no new particles.
- Particles are squares: no rotation, one picture for all particles of an emitter, at
  most 512 pixels wide on screen.

## Guide and reference

- Guide: [Effects: Particles](../effects.md#particles),
  [what particles cost](../effects.md#what-particles-cost)
- Reference: [`Emitter`](../reference.md#emitter), [`Spread`](../reference.md#spread),
  [`Particle`](../reference.md#particle), [`Rng`](../reference.md#rng)
- Related features: [Blend modes: glow and shade](blend-modes.md),
  [Billboards](billboards.md), [Random numbers that repeat](random-numbers.md)
