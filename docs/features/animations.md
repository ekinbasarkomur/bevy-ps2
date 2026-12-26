# Animations from Blender

Category: [Features](README.md) › Animation

## What it is

Every NLA track name in a Blender file becomes one animation of the scene: location,
rotation and scale keys of its objects and bones. Tracks with the same name on several
objects play together, which is how a character made of separate parts walks. In the
game an `AnimationPlayer` plays one animation at a time on the scene's entities.

## Turn it on

Nothing to add: the entity a scene is spawned on (or under) gets an
[`AnimationPlayer`](../reference.md#animationplayer). A freshly spawned player plays
nothing; start an animation in a system that looks for `Added<AnimationPlayer>`. The
per-frame work is a job enlisted when the first player appears.

## Smallest example

```rust
fn start(scenes: Res<Scenes>, mut players: Query<&mut AnimationPlayer, With<Player>>) {
    for mut player in &mut players {
        if let Some(walk) = scenes.animation(player.scene(), "Walk") {
            player.play(walk);     // from the start, repeating
        }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `time` | 0 | Seconds into the animation |
| `speed` | 1 | 2 is twice as fast, 0 paused, negative backwards |
| `repeat` | `true` | Start over at the end, or stop on the last pose |
| `play(number)` | | Starts an animation from its beginning |
| `stop()` | | Stops animating; objects stay as they are |
| `playing()` | `None` | The number of the animation that plays |
| `scenes.animation(scene, name)` | | The number of the animation with that name |
| `scenes.animation_length(scene, number)` | | Its length in seconds |

## Blender properties

- [An NLA track's name](../properties/animation-names.md): the animation's name.
- [`CH_<Name>` collections](../properties/CH.md): a character with its animations.
- [`Event.<animation>.<name>`](../properties/Event.md): a named moment in an animation.

## Example program

- [`puppet`](../examples/puppet.md): a fish with three animations, speed and pause.
- [`scene`](../examples/scene.md): a character of rigid parts with "Idle" and "Walk",
  and a flag with "Wave".
- [`gallery`](../examples/gallery.md): a buoy prop with a "Bob" animation.

## Used in

Every example in which `AnimationPlayer` or `.animation` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `AnimationPlayer` at `examples/climb/src/lib.rs` line 350; `.animation` at line 469 |  |
| [`extras`](../examples/extras.md) | `AnimationPlayer` at `examples/extras/src/lib.rs` line 334; `.animation` at line 295 |  |
| [`feet`](../examples/feet.md) | `AnimationPlayer` at `examples/feet/src/lib.rs` line 249; `.animation` at line 304 |  |
| [`gallery`](../examples/gallery.md) | `AnimationPlayer` at `examples/gallery/src/lib.rs` line 210 |  |
| [`gleamway`](../examples/gleamway.md) | `AnimationPlayer` at `examples/gleamway/src/world.rs` line 591; `.animation` at line 665 |  |
| [`layers`](../examples/layers.md) | `AnimationPlayer` at `examples/layers/src/lib.rs` line 162; `.animation` at line 170 |  |
| [`levels`](../examples/levels.md) | `AnimationPlayer` at `examples/levels/src/lib.rs` line 326 |  |
| [`puppet`](../examples/puppet.md) | `AnimationPlayer` at `examples/puppet/src/lib.rs` line 137; `.animation` at line 181 |  |
| [`scene`](../examples/scene.md) | `AnimationPlayer` at `examples/scene/src/lib.rs` line 156; `.animation` at line 163 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2** (`puppet` and `scene` ran there).
- One player plays one animation. For two on different objects use
  `clone_for_another_animation()`; for two mixed on the same objects, a blend.
- Time is in seconds: frames divided by the scene's frame rate.
- Keys are sampled by the exporter: Bézier curves arrive as straight pieces. Shape keys
  are not carried over.
- Starting an animation returns the objects it does not move to their rest pose.

## Guide and reference

- Guide: [From Blender to the PS2: Animations](../BLENDER.md#animations)
- Reference: [`AnimationPlayer`](../reference.md#animationplayer),
  [`Scenes`](../reference.md#scenes)
- Related features: [Bones and skins](bones.md),
  [Mixing and cross-fading animations](animation-blends.md),
  [Animation events](animation-events.md), [Animation layers](animation-layers.md)
