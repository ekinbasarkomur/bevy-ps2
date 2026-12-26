# Random numbers that repeat

Category: [Features](README.md) › Time and tweens

## What it is

[`Rng`](../reference.md#rng) is a small seeded generator of random numbers. The same seed
gives the same numbers on the console, on a PC and on the web, so a game plays out the
same way in every run: that is what checks and recorded input need.

## Turn it on

Nothing to do: the plugin inserts an `Rng` resource in every game, always started from
`Rng::SEED`. Ask for it with `ResMut<Rng>`. For a generator of your own (one for the
level's layout, one for effects), keep an `Rng::new(seed)` in a resource or a component.

## Smallest example

```rust
use bevy_ps2::Rng;

fn scatter(mut rng: ResMut<Rng>, mut commands: Commands) {
    for _ in 0..12 {
        let at = Vec2::new(rng.range(-300.0, 300.0), rng.range(-200.0, 200.0));
        commands.spawn((Quad { size: Vec2::splat(6.0), color: GOLD }, Transform::from_xyz(at.x, at.y, 0.0)));
    }
}
```

## Settings and defaults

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

## Blender properties

None: this is set in code.

## Example program

- [`tweens`](../examples/tweens.md): stars placed by the seeded generator, and checked.
- [`sparks`](../examples/sparks.md): launches its sparks with an `Rng` seeded in `main`.
- [`gleamway`](../examples/gleamway.md): the generator in a whole small game.

## Used in

Every example in which `Rng` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`forage`](../examples/forage.md) | `Rng` at `examples/forage/src/lib.rs` line 193 |  |
| [`gleamway`](../examples/gleamway.md) | `Rng` at `examples/gleamway/src/world.rs` line 585 |  |
| [`sparks`](../examples/sparks.md) | `Rng` at `examples/sparks/src/lib.rs` line 79 |  |
| [`tweens`](../examples/tweens.md) | `Rng` at `examples/tweens/src/lib.rs` line 362 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The algorithm is xorshift32 (shifts 13, 17 and 5; a period of 2^32 - 1): good for games,
  not for anything that must not be guessed.
- `next_u32`, `below`, `choose`, `shuffle` and `next_f32` give exactly the same on every
  platform. `range` multiplies and adds floats, which can differ in the last bit on the
  console: where a check compares positions exactly, place things with `below`.

## Guide and reference

- Guide: [Time: 7. Random numbers](../time.md#7-random-numbers)
- Reference: [`Rng`](../reference.md#rng)
- Related features: [Checks that run the same everywhere](self-checks.md),
  [Recorded input and games that play by themselves](recorded-input.md),
  [A clock that steps one TV frame](frame-clock.md)
