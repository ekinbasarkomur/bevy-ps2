# Tweens

Category: [Features](README.md) › Time and tweens

## What it is

A [`Tween`](../reference.md#tween) takes something from one state to another over a time:
a thing slides in, grows, turns, changes colour or fades. It moves along one of Bevy's
easing curves ([`Ease`](../reference.md#ease)), can have up to four steps, and can repeat.

## Turn it on

Put a `Tween` on the entity it should change; no system of yours is needed. The code for a
kind of tween is only part of a game that makes one. An entity can carry one tween of each
kind at once.

## Smallest example

```rust
use bevy_ps2::{Ease, Tween};

commands.spawn((
    Quad { size: Vec2::splat(48.0), color: Color(255, 200, 40) },
    // From the left edge to the middle in half a second, with a small overshoot.
    Tween::translate(Vec3::new(-400.0, 0.0, 0.0), Vec3::ZERO, 0.5).ease(Ease::BackOut),
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Tween::translate`, `scale`, `rotate` `(from, to, seconds)` | | Change the `Transform`'s translation, scale or rotation |
| `Tween::tint(from, to, seconds)` | | The colour of a `Quad`, `Text` or `Mesh3d`, the tint of a `Sprite` |
| `Tween::fade(from, to, seconds)` | | Opacity, 0 to 255: a `Sprite`, or a `Mesh3d` with `AlphaMode::Blend` |
| `Tween::value(from, to, seconds)` | | Changes nothing: a number the game reads with `get()` |
| `.ease(Ease)` | `Ease::Linear` | The curve of the step added last |
| `.then(to, seconds)`, `.wait(seconds)` | | Another step from where the last ended, or a stay there |
| `.repeat(Repeat)` | `Repeat::Once` | [`Repeat`](../reference.md#repeat): `Once`, `Loop` or `PingPong` |
| `just_finished()`, `finished()`, `restart()` | | Asked on `Tween<Translation>` and the other kinds in `bevy_ps2::tween` |

## Blender properties

None: this is set in code.

## Example program

- [`tweens`](../examples/tweens.md): sixteen easing curves side by side, a sequence of
  steps, a tween that repeats.
- [`gleamway`](../examples/gleamway.md): tweens in a whole small game.

## Used in

Every example in which `Tween`, `Ease` or `Repeat` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Tween` at `examples/gleamway/src/world.rs` line 443; `Ease` at line 425; `Repeat` at line 445 |  |
| [`tiles`](../examples/tiles.md) | `Repeat` at `examples/tiles/src/lib.rs` line 656 |  |
| [`tweens`](../examples/tweens.md) | `Tween` at `examples/tweens/src/lib.rs` line 216; `Ease` at line 59; `Repeat` at line 218 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. What it costs there is
  not known.
- At most four steps (`bevy_ps2::tween::STEPS`); a fifth panics where the tween is built.
  That keeps a tween a fixed size, with nothing allocated.
- 2D things are never drawn turned, so `Tween::rotate` shows only on 3D meshes.
- While it runs a tween writes its value every frame, over what a system of the game
  wrote to the same field. Remove the tween to take the entity back.
- There are no messages: a finished tween is asked, not told.

## Guide and reference

- Guide: [Time: 6. Tweens](../time.md#6-tweens)
- Reference: [`Tween`](../reference.md#tween), [`Ease`](../reference.md#ease),
  [`Repeat`](../reference.md#repeat)
- Related features: [Timers, delays and cooldowns](timers.md),
  [Fades between screens](fades.md), [Sprite sheets and animation](sprite-animation.md)
