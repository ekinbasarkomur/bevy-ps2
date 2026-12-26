# Bones and skins

Category: [Features](README.md) › Animation

## What it is

A mesh with an armature in Blender arrives with it. Each bone becomes an entity, named
as in Blender, that animations move; the mesh gets a `Skin`, which bends it to its
bones once a frame. Nothing about it is set up in code.

## Turn it on

Rig the mesh in Blender the ordinary way (an armature, an Armature modifier, a vertex
group per bone) and export the collection. `Scenes::spawn` gives the mesh its
[`Skin`](../reference.md#skin). The bending is a job enlisted when the first `Skin`
appears: a game without a boned mesh does not run it.

## Smallest example

```rust
// The character is loaded and spawned like any scene: the bones and the Skin come
// with it, and the AnimationPlayer on `hero` moves the bones.
let hero = commands.spawn((Hero, Transform::default())).id();
scenes.spawn_under(character, hero, &mut commands);
```

In Blender: parent the mesh to the armature (**Ctrl+P → With Automatic Weights**),
animate the bones in Pose Mode, and push each action down to an NLA track on the
armature.

## Settings and defaults

There is nothing to set. These are fixed:

| Setting | Default | What it is |
|---|---|---|
| Bones per corner | 2 | Blender allows four; the converter keeps the two strongest and scales them to add up to one |
| Bones in an armature | at most 256 | |
| Armatures in a file | at most 255 | |
| `skin.bone_count()` | | How many bones the mesh follows |
| `skin.bounds()` | `None` before the first frame | The box around the bent mesh this frame, in the mesh's own space |

## Blender properties

- [A bone's name](../properties/bone-names.md): the bone's entity carries it as a `Name`.
- [`CH_<Name>` collections](../properties/CH.md): where a character with bones goes.

## Example program

- [`puppet`](../examples/puppet.md): a fish of 200 triangles bent by five bones.
- [`scene`](../examples/scene.md): a flag of 24 triangles on four bones.
- [`extras`](../examples/extras.md): the same fish, with a box riding on its fin.

## Used in

Every example in which `Skin` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `Skin` at `examples/extras/src/lib.rs` line 427 |  |
| [`puppet`](../examples/puppet.md) | `Skin` at `examples/puppet/src/lib.rs` line 196 |  |
| [`scene`](../examples/scene.md) | `Skin` at `examples/scene/src/lib.rs` line 255 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2** (`puppet` and `scene` ran there).
- Bending costs time on the main CPU, once per position of the mesh per frame: keep a
  boned mesh to a few hundred triangles.
- Two bones per corner: paint weights so that no corner needs more.
- A bent mesh is always shaded smoothly.
- A character of separate rigid parts, each animated as an object, costs no bending.

## Guide and reference

- Guide: [From Blender to the PS2: Bones](../BLENDER.md#bones)
- Reference: [`Skin`](../reference.md#skin),
  [`AnimationPlayer`](../reference.md#animationplayer)
- Related features: [Animations from Blender](animations.md),
  [Things attached to bones](bone-attachments.md), [Feet on the ground](foot-ik.md),
  [Hands on points](hand-ik.md)
