# Feet on the ground

Category: [Features](README.md) › Animation

## What it is

An animation is made on flat ground. On a step, one foot of a standing character hangs
in the air and the other sinks into the stair. A `FootIk` mends that every frame: it
finds the floor under each ankle, lowers the hips when a foot must reach lower, and
turns each thigh and shin so the foot comes to its place.

## Turn it on

Put a [`FootIk`](../reference.md#footik) on the entity the character was spawned
under, the one whose `Transform` is where its feet are, and name the leg bones as they
are in Blender. A game without a `FootIk` has none of its code: it costs nothing unless
used.

## Smallest example

```rust
let hero = commands.spawn(Transform::from_translation(start)).id();
scenes.spawn_under(strider, hero, &mut commands);
commands.entity(hero).insert(
    FootIk::new(
        "Hips",                                      // the bone that carries both legs
        [
            Leg::new("Thigh.L", "Shin.L", "Foot.L"), // thigh, shin, foot: Blender names
            Leg::new("Thigh.R", "Shin.R", "Foot.R"),
        ],
    )
    .reach(0.35, 0.35),                              // a foot moves at most 35 cm up or down
);
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `max_lift`, `max_drop` | 0.5 each | Metres a foot may be moved up and down; `.reach(lift, drop)` sets both |
| `pole` | +z (forwards) | Which way the knees bend where the animation holds a leg straight |
| `weight` | 1 | 0 is the animation alone; set it towards 0 in a jump |
| `follow` | 15 | How quickly the feet follow a change of floor, a rate a second; 0 is at once |
| `pelvis` | the bone given | `None`: the hips stay where the animation has them |
| `Leg::without_foot(hip, knee, length)` | | For an armature without foot bones: the leg ends that far along the shin |
| `solved()`, `rise()` | | Feet placed last frame; how far each was moved |
| `bones_found()` | `None` before the spawn | Whether every bone named was found |

## Blender properties

- [A bone's name](../properties/bone-names.md): the legs are named by their bones.

The component itself is set in code.

## Example program

- [`feet`](../examples/feet.md): a character on stairs and a slope, each foot on the
  floor under it, the hips lowered, the knees bending forwards.

## Used in

Every example in which `FootIk`, `Leg`, `Ankle`, `two_bone_ik` or `turn_in_parent` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `Leg` at `examples/climb/src/lib.rs` line 231 |  |
| [`feet`](../examples/feet.md) | `FootIk` at `examples/feet/src/lib.rs` line 207; `Leg` at line 210 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- For a character: two floor lookups, two solves and the bones' rotations changed; a
  few hundred float operations, not measured on a console.
- The floor is looked up in every loaded level's collision (from Blender, or handed
  over with `Scenes::add_collision`). Where there is no floor the foot stays as animated.
- Two legs. `two_bone_ik` is there on its own for any other two-bone limb.
- A bone that is not found is printed once (`FootIk: no bone called "..."`).

## Guide and reference

- Guide: [More for models: 7. Feet on the ground](../models.md#7-feet-on-the-ground)
- Reference: [`FootIk`](../reference.md#footik), [`Leg`](../reference.md#leg),
  [`Ankle`](../reference.md#ankle), [`two_bone_ik`](../reference.md#two_bone_ik),
  [`turn_in_parent`](../reference.md#turn_in_parent)
- Related features: [Hands on points](hand-ik.md), [Bones and skins](bones.md),
  [Level collision from Blender](level-collision.md)
