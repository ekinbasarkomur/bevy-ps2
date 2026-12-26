# Hands on points

Category: [Features](README.md) › Animation

## What it is

`HandIk` does for the arms what `FootIk` does for the legs, with the points given by
the game: a ledge held while climbing, the top of a wall vaulted over, a door handle.
Each arm with a target is turned at the shoulder and the elbow so its hand comes
there, or as near as the arm reaches.

## Turn it on

Put a [`HandIk`](../reference.md#handik) on the entity the character was spawned under
and name the arms' bones. Set its `targets` every frame. A game without one has none of
its code: it costs nothing unless used.

## Smallest example

```rust
commands.entity(hero).insert(HandIk::new([
    // No hand bones: each hand is 0.25 m along its forearm.
    Leg::without_foot("UpperArm.L", "LowerArm.L", 0.25),
    Leg::without_foot("UpperArm.R", "LowerArm.R", 0.25),
]));

// Each frame, while climbing:
hand_ik.targets = climb.hands().map(Some);
foot_ik.weight = 0.0; // no floor under the feet while hanging
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `targets` | `[None, None]` | Where each hand is to be, in the world; `None` leaves the arm as animated |
| `pole` | −z (backwards) | Which way the elbows bend, in the character's axes; each also bends out to its own side |
| `weight` | 1 | 0 is the animation alone; 1 puts the hands on their targets |
| `Leg::new(upper, fore, hand)` | | An arm with a hand bone |
| `Leg::without_foot(upper, fore, length)` | | An arm without one: the hand is that far along the forearm |
| `solved()` | | Hands placed last frame |
| `bones_found()` | `None` before the spawn | Whether every bone named was found |

## Blender properties

- [A bone's name](../properties/bone-names.md): the arms are named by their bones.

The component and its targets are set in code.

## Example program

- [`climb`](../examples/climb.md): a figure without a climbing animation, its hands
  held to the ledge it hangs from; a check that they are within 3 cm of it.

## Used in

Every example in which `HandIk`, `Leg` or `two_bone_ik` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `HandIk` at `examples/climb/src/lib.rs` line 230; `Leg` at line 231 |  |
| [`feet`](../examples/feet.md) | `Leg` at `examples/feet/src/lib.rs` line 210 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- It runs after the animations, the blends and `FootIk`.
- A hand out of reach is put as near as the arm goes.
- With a `FootIk` on the same character, set that one's `weight` to 0 while the hands
  hold something: hanging, there is no floor under the feet.
- Two arms. `two_bone_ik` is there on its own for any other two-bone limb.

## Guide and reference

- Guide: [More for models: 8. Hands on points](../models.md#8-hands-on-points)
- Reference: [`HandIk`](../reference.md#handik), [`Leg`](../reference.md#leg),
  [`two_bone_ik`](../reference.md#two_bone_ik)
- Related features: [Feet on the ground](foot-ik.md), [Climbing](climbing.md),
  [Grab points and vaulting](grab-points.md), [Bones and skins](bones.md)
