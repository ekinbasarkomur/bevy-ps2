# Animation layers

Category: [Features](README.md) › Animation

## What it is

A layer plays another animation on part of the body, over whatever the player plays:
an aim on the upper body while the legs walk, crouch or run, without an animation for
each pair. A layer has its own time, speed and weight, and a mask that names its bones.
It replaces the pose under it, or adds to it (a breath, a flinch).

## Turn it on

Put [`AnimationLayers`](../reference.md#animationlayers) on the entity with the
`AnimationPlayer` (beside an `AnimationBlend` if there is one). A game without it has
none of its code: it costs nothing unless used.

## Smallest example

```rust
const UPPER: usize = 0;                                     // the game numbers its layers
const UPPER_BODY: BoneMask = BoneMask::from_bone("spine_02"); // that bone and all under it

let hero = commands.spawn((Hero, AnimationLayers::new(), Transform::default())).id();
scenes.spawn_under(character, hero, &mut commands);

// Start the aim once and let it ease in over 0.2 seconds:
layers.layer(UPPER, aim, 0.0, UPPER_BODY).fade_to(1.0, 0.2);
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `layer(slot, animation, weight, mask)` | | The layer in a slot plays an animation on a mask at a weight; can be called every frame |
| `weight` | 0 | 0 is the pose under it, exactly; 1 is the layer's pose |
| `fade_to(weight, seconds)`, `speed_to(speed, seconds)` | | Ease the weight or the speed there |
| `ease` | `Ease::SmoothStep` | The curve of the fades |
| `mode` | `LayerMode::Override` | `Additive` adds what the animation changes from the rest pose, times the weight |
| `time`, `speed`, `repeat` | `speed` 1, `repeat` `true` | As the player's own |
| `in_step` | `false` | Keep as far through its animation as the player is through its own |
| `BoneMask::from_bone(name)` | | That bone and everything under it |
| `BoneMask::bones(&[names])` | | Exactly those bones |
| `.and_below`, `.and_bone`, `.except_below` | | Add or take out more bones |
| `MAX_LAYERS` | 8 | Layers in one `AnimationLayers` |
| `MASK_NAMES` | 8 | Names in one mask besides a `bones` list |

## Blender properties

- [A bone's name](../properties/bone-names.md): masks name bones as they are in Blender.

Layers themselves are set in code.

## Example program

- [`layers`](../examples/layers.md): five copies of one figure walking, aiming, both,
  and breathing on top, with the bones compared every frame.

## Used in

Every example in which `AnimationLayers`, `Layer`, `BoneMask` or `LayerMode` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`layers`](../examples/layers.md) | `AnimationLayers` at `examples/layers/src/lib.rs` line 129; `BoneMask` at line 50; `LayerMode` at line 188 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Each layer at a weight above 0 samples one more animation a frame; its mask costs a
  bit test a bone. Nothing is allocated per frame once every layer has played.
- Layers send no animation events.
- A mask is matched against the scene once; `mask_size()` of 0 means a name is wrong.
- Mask names made while the game runs must live as long as the game.

## Guide and reference

- Guide: [More for models: Layers](../models.md#layers-another-animation-on-part-of-the-body)
- Reference: [`AnimationLayers`](../reference.md#animationlayers),
  [`Layer`](../reference.md#layer), [`BoneMask`](../reference.md#bonemask),
  [`LayerMode`](../reference.md#layermode)
- Related features: [Mixing and cross-fading animations](animation-blends.md),
  [Bones and skins](bones.md), [Tweens](tweens.md)
