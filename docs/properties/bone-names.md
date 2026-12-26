# Bone names

Category: [Properties](README.md) › Naming conventions

## What it does

Each bone of an armature becomes an entity with the bone's name. The game uses the
name to hang something on the bone, to say which part of the body an animation layer
moves, or to find the bone for feet and hands.

## Where to put it in Blender

It is the name of a **bone** of an armature (Edit Mode or Pose Mode, the Bone tab). The
armature must be in the exported collection with its mesh.

## Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included: `Hand.R`, `Torso` |
| Default | Blender names new bones `Bone`, `Bone.001`: rename the ones the game asks for |

## What it becomes in the game

Bevy's `Name` on the bone's entity. It is what
[`BoneAttachment::new(character, "<name>")`](../reference.md#boneattachment) and
[`BoneMask::from_bone("<name>")`](../reference.md#bonemask) look for, and what
`scenes.entity_named(player, "<name>")` finds. See
[Bones and skins](../features/bones.md),
[Things attached to bones](../features/bone-attachments.md) and
[Animation layers](../features/animation-layers.md).

## Example

In Blender, a bone of the armature `LumenRig` named:

```text
Fin
```

In Rust, a thing that rides it (from `examples/extras`):

```rust
BoneAttachment::new(puppet, "Fin"),
```

## Shown by

- [`extras`](../examples/extras.md): `BoneAttachment::new(puppet, "Fin")` hangs a mesh on
  the fish's `Fin` bone.
- [`layers`](../examples/layers.md): `BoneMask::from_bone("Torso")` plays an animation on
  the torso and all under it.
- [`climb`](../examples/climb.md) and [`feet`](../examples/feet.md): the hands' and legs'
  bones are found by name with `scenes.entity_named`.
- [`puppet`](../examples/puppet.md) and [`scene`](../examples/scene.md): boned meshes (the
  fish, the flag) whose bones arrive by name.

## Used in

Every example in which `BoneAttachment`, `BoneMask` or `.entity_named` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `.entity_named` at `examples/climb/src/lib.rs` line 544 |  |
| [`extras`](../examples/extras.md) | `BoneAttachment` at `examples/extras/src/lib.rs` line 310 |  |
| [`feet`](../examples/feet.md) | `.entity_named` at `examples/feet/src/lib.rs` line 349 |  |
| [`layers`](../examples/layers.md) | `BoneMask` at `examples/layers/src/lib.rs` line 50; `.entity_named` at line 258 |  |
| [`levels`](../examples/levels.md) | `.entity_named` at `examples/levels/src/lib.rs` line 384 |  |

## Limits and messages

- At most 256 bones in an armature and 255 armatures in a file:
  `gltf2scene: mesh 'X': more than 256 bones in one armature` and
  `gltf2scene: more than 255 armatures in one file` stop the build.
- `gltf2scene: armature 'X': a bone is outside the exported scene` stops the build: move
  the armature into the collection.
- Two bones per corner: the converter keeps the two strongest weights.
- A name is at most 255 bytes.
- The guide: [Bones](../BLENDER.md#bones) and
  [Attaching to a bone](../models.md#5-attaching-to-a-bone).
