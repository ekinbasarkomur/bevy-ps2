# Animation names: the names of NLA tracks

Category: [Properties](README.md) › Naming conventions

## What it does

Every NLA track name becomes one animation of the exported collection. Tracks with the
same name on several objects are played together as that one animation: that is how a
character made of separate parts walks.

## Where to put it in Blender

It is the name of a **track** in the Nonlinear Animation editor. Animate the object or
the armature, press **Push Down** in the Dope Sheet's Action Editor, then double-click
the new track's name and type the animation's name. The collection's exporter must have
**Animation mode: NLA Tracks**.

![Blender's Nonlinear Animation editor: the objects Body, Leg.L and Leg.R each have two tracks, named Walk and Idle, with one strip each](../images/blender/nla-tracks.png)

## Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included: `Walk`, `Idle` |
| Default | An action that was never pushed down to a track is not an animation of its own |

## What it becomes in the game

A number the game asks for by the name, `scenes.animation(scene, "<name>")`, and plays
with the [`AnimationPlayer`](../reference.md#animationplayer) on the scene's root. See
[Animations from Blender](../features/animations.md) and
[Mixing and cross-fading animations](../features/animation-blends.md).

## Example

In Blender, on each of `Body`, `Leg.L` and `Leg.R`:

```text
track "Walk"      track "Idle"
```

In Rust:

```rust
if let Some(walk) = scenes.animation(player.scene(), "Walk") {
    player.play(walk);     // from the start, repeating
}
```

## Shown by

- [`scene`](../examples/scene.md): `Idle` and `Walk` on `CH_Walker`, `Wave` on the flag,
  `Bob` on the lantern.
- [`puppet`](../examples/puppet.md) and [`extras`](../examples/extras.md): `Idle`, `Swim`
  and `Roll` on `CH_Lumen`.
- [`gallery`](../examples/gallery.md): `Bob` on `PROP_Buoy`.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): `Idle` and
  `Walk`.
- [`climb`](../examples/climb.md) and [`feet`](../examples/feet.md): `Stand` and `March`;
  [`layers`](../examples/layers.md): `Walk`, `Aim` and `Breathe`. Their files are written
  by scripts, with the names an export would have.

## Used in

Every example in which `.animation` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `.animation` at `examples/climb/src/lib.rs` line 469 |  |
| [`extras`](../examples/extras.md) | `.animation` at `examples/extras/src/lib.rs` line 295 |  |
| [`feet`](../examples/feet.md) | `.animation` at `examples/feet/src/lib.rs` line 304 |  |
| [`gleamway`](../examples/gleamway.md) | `.animation` at `examples/gleamway/src/world.rs` line 665 |  |
| [`layers`](../examples/layers.md) | `.animation` at `examples/layers/src/lib.rs` line 170 |  |
| [`puppet`](../examples/puppet.md) | `.animation` at `examples/puppet/src/lib.rs` line 181 |  |
| [`scene`](../examples/scene.md) | `.animation` at `examples/scene/src/lib.rs` line 163 |  |

## Limits and messages

- The name is the *track's*, not the action's.
- Time is in seconds: frames divided by the scene's frame rate.
- `note: animation 'X': shape keys left out`: shape keys are not carried over.
- `note: animation 'X': curves are played as straight lines`: cubic spline keys were
  flattened.
- `gltf2scene: animation 'X' has more than 65535 keys on one object` stops the build.
- An [`Event.<animation>.<name>`](Event.md) property names its animation by this name.
- The guide: [Animations](../BLENDER.md#animations).
