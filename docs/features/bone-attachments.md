# Things attached to bones

Category: [Features](README.md) › Drawing 3D and models

## What it is

Every bone of a character from Blender is an entity that the animations move. A
`BoneAttachment` makes its own entity a child of one of them, found by its Blender name:
a sword in a hand, a hat on a head, a lantern on a belt.

## Turn it on

Put a [`BoneAttachment`](../reference.md#boneattachment) on the entity to attach. Its
work is a job enlisted when the first one appears: a game without one has no code for it.

## Smallest example

```rust
commands.spawn((
    Mesh3d::new(sword, Color(200, 200, 210)),
    // `hero` is the entity the character was spawned under.
    BoneAttachment::new(hero, "Hand.R"),
    // Where the sword is in the hand: relative to the bone.
    Transform::from_xyz(0.0, 0.1, 0.0),
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `BoneAttachment::new(root, bone)` | | `root` is the entity the scene was spawned on or under; `bone` the name in Blender |
| `in_metres` (`.in_metres()`) | `false` | Keep the `Transform` in metres even if the armature is scaled in Blender; without it, what hangs on a scaled armature is scaled too |
| `Transform` | | Relative to the bone, whose own y axis runs along it, from its head to its tail |
| `bone_entity()` | `None` until attached | The bone's entity |

To let go, remove the `ChildOf` and the `BoneAttachment`; to move the thing to the other
hand, insert a new `BoneAttachment`.

## Blender properties

- [Bone names](../properties/bone-names.md): the bone is found by the name it has in
  Blender, such as `Hand.R`. Nothing else is set there.

## Example program

- [`extras`](../examples/extras.md): a box that rides on a fish's fin while the fish
  mixes its animations.

## Used in

Every example in which `BoneAttachment` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `BoneAttachment` at `examples/extras/src/lib.rs` line 310 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and in a browser.
- It costs nothing per frame beyond being a child: after the first frame it is an
  ordinary child of the bone.
- It can be spawned before the character: it attaches in the first frame the bone is
  there. If the scene has no object of that name, one line is printed
  (`BoneAttachment: no object called "..."`) and the entity stays where it is.
- It works for any named object of a scene, not only bones.
- The world position is ready in `GlobalTransform` after `PostUpdate`, like any child's.

## Guide and reference

- Guide: [More for models: 5. Attaching to a bone](../models.md#5-attaching-to-a-bone),
  [From Blender to the PS2: Bones](../BLENDER.md#bones)
- Reference: [`BoneAttachment`](../reference.md#boneattachment),
  [`Skin`](../reference.md#skin), [`Scenes`](../reference.md#scenes)
- Related features: [Bones and skins](bones.md),
  [Animations from Blender](animations.md), [Hands on points](hand-ik.md)
