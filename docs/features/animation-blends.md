# Mixing and cross-fading animations

Category: [Features](README.md) › Animation

## What it is

An `AnimationPlayer` plays one animation. An `AnimationBlend` beside it mixes a second
one in: a cross-fade from walk to run over a quarter of a second, or two animations
held together by a weight the game sets, such as half walk and half run at half speed.

## Turn it on

Put an [`AnimationBlend`](../reference.md#animationblend) on the entity with the
`AnimationPlayer`: the entity the character was spawned under. Its work is a job
enlisted when the first one appears: it costs nothing unless used.

## Smallest example

```rust
let hero = commands.spawn((Hero, AnimationBlend::new(), Transform::default())).id();
scenes.spawn_under(character, hero, &mut commands);

fn start_running(scenes: Res<Scenes>, mut heroes: Query<(&AnimationPlayer, &mut AnimationBlend)>) {
    for (player, mut blend) in &mut heroes {
        if let Some(run) = scenes.animation(player.scene(), "Run") {
            blend.cross_fade(run, 0.25);    // a quarter of a second
        }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AnimationBlend::new()` | nothing mixed | The player plays as without it |
| `cross_fade(animation, seconds)` | | Fades the animation in; at the end the player plays it alone |
| `hold(animation, weight)` | | Keeps it mixed in: 0 is the player's animation alone, 1 this one alone |
| `clear()` | | Stops mixing at once |
| `in_step` | `false` | Keep the second animation as far through its length as the first is through its own, so both put the same foot down together |
| `weight` | 0 | The second animation's share of the pose |
| `time`, `speed`, `repeat` | | The second animation's own, as the player's. `speed` is not used while `in_step` is set |
| `fading()` | | Whether a cross-fade is under way |

## Blender properties

None: this is set in code.

## Example program

- [`extras`](../examples/extras.md): a fish that mixes and cross-fades its animations.

## Used in

Every example in which `AnimationBlend` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `AnimationBlend` at `examples/extras/src/lib.rs` line 300 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Two animations, not more. A fade started during a fade starts from the player's
  animation, not from the mix on screen: let a fade end or accept the small jump.
- While two are mixed both are sampled: twice the animation work for that character.
- Positions and scales are mixed along a straight line, rotations the shorter way round.
- An object that only one of the two moves is mixed with its rest pose.
- Author the two animations so that they start on the same foot.

## Guide and reference

- Guide: [More for models: 3. Mixing two animations](../models.md#3-mixing-two-animations)
- Reference: [`AnimationBlend`](../reference.md#animationblend),
  [`AnimationPlayer`](../reference.md#animationplayer)
- Related features: [Animations from Blender](animations.md),
  [Animation layers](animation-layers.md), [Animation events](animation-events.md)
