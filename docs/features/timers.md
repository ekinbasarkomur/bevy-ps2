# Timers, delays and cooldowns

Category: [Features](README.md) › Time and tweens

## What it is

Three ways to wait. Bevy's `Timer` counts up to a length of time, once or again and
again, and the game moves it on itself. A [`Delay`](../reference.md#delay) is one wait on
an entity; a [`Cooldown`](../reference.md#cooldown) is the wait between two uses of
something, such as a shot. The plugin counts those two for you.

## Turn it on

Put a `Delay` or a `Cooldown` on an entity: the plugin moves them on once a frame, after
the game's `Update` systems. Their code is only part of a game that makes one. A `Timer`
is a plain value from `bevy_time`: keep it in a resource or a component and call `tick`.

## Smallest example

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

## Settings and defaults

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

## Blender properties

None: this is set in code.

## Example program

- [`tweens`](../examples/tweens.md): a delay, a cooldown on a button, a Bevy `Timer` and
  Bevy's delayed commands, each checked.
- [`gleamway`](../examples/gleamway.md): delays and cooldowns inside a whole small game.

## Used in

Every example in which `Delay`, `Cooldown` or `Timer` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Delay` at `examples/gleamway/src/world.rs` line 427; `Cooldown` at line 321 |  |
| [`tweens`](../examples/tweens.md) | `Delay` at `examples/tweens/src/lib.rs` line 247; `Cooldown` at line 236; `Timer` at line 145 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. They pass their checks on
  a PC and on the web.
- An entity can carry one `Delay` and one `Cooldown`. A second one lives inside a
  component of the game's own and is ticked by the game.
- They follow `Time`: pause or slow Bevy's `Time<Virtual>` and they stop or slow with it.
- There are no messages: a finished delay or a ready cooldown is asked, not told.
- Nothing is allocated per frame or per `Delay`.

## Guide and reference

- Guide: [Time: 2. Timers](../time.md#2-timers), [4. Delays](../time.md#4-delays),
  [5. Cooldowns](../time.md#5-cooldowns)
- Reference: [`Delay`](../reference.md#delay), [`Cooldown`](../reference.md#cooldown)
- Related features: [Tweens](tweens.md), [Fixed steps](fixed-steps.md), [Pause](pause.md)
