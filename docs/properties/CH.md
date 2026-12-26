# `CH_<Name>` collections

Category: [Properties](README.md) › Naming conventions

## What it does

A collection whose name starts with `CH_` is a character: its meshes, its armature if
it has one, and its animations. The game loads it by its file's name and puts it on an
entity of its own.

## Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Put the
armature in the collection too. Give the collection a glTF exporter that writes to
`assets/characters/CH_<Name>.glb`, with **Animation mode: NLA Tracks**.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](../images/blender/collections.png)

## Value and default

| | |
|---|---|
| Value | The rest of the name is the character's name: `CH_Hero` |
| Default | A collection with no prefix is not exported at all |

## What it becomes in the game

A scene loaded with
[`Scenes::load("characters/CH_<Name>.scn", ..)`](../reference.md#scenes).
Spawned, its root has an [`AnimationPlayer`](../reference.md#animationplayer), and a
boned mesh has a [`Skin`](../reference.md#skin). See
[Scenes from Blender](../features/scenes-from-blender.md),
[Animations from Blender](../features/animations.md) and
[Bones and skins](../features/bones.md).

## Example

In Blender, a collection named:

```text
CH_Hero           exported to //../assets/characters/CH_Hero.glb
```

In Rust:

```rust
let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
let player = commands.spawn(Transform::IDENTITY).id();
scenes.spawn_under(hero, player, &mut commands);
```

## Shown by

- [`scene`](../examples/scene.md): `CH_Walker`, made of separate rigid parts.
- [`puppet`](../examples/puppet.md) and [`extras`](../examples/extras.md): `CH_Lumen`, a
  fish of 200 triangles on 5 bones.
- [`hopper`](../examples/hopper.md): `CH_Hopper`. [`rally`](../examples/rally.md): `CH_Car`.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): `CH_Walker`.
- [`climb`](../examples/climb.md), [`feet`](../examples/feet.md) and
  [`layers`](../examples/layers.md): `CH_Climber`, `CH_Strider` and `CH_Layered`, boned
  figures written by scripts as Blender would export them.

## Used in

Every example in which `file:assets/characters/CH_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | the file `examples/climb/assets/characters/CH_Climber.glb` |  |
| [`extras`](../examples/extras.md) | the file `examples/extras/assets/characters/CH_Lumen.glb` |  |
| [`feet`](../examples/feet.md) | the file `examples/feet/assets/characters/CH_Strider.glb` |  |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/characters/CH_Walker.glb` |  |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/characters/CH_Hopper.glb` |  |
| [`layers`](../examples/layers.md) | the file `examples/layers/assets/characters/CH_Layered.glb` |  |
| [`levels`](../examples/levels.md) | the file `examples/levels/assets/characters/CH_Walker.glb` |  |
| [`puppet`](../examples/puppet.md) | the file `examples/puppet/assets/characters/CH_Lumen.glb` |  |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/characters/CH_Car.glb` |  |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/characters/CH_Walker.glb` |  |

## Limits and messages

- The examples' characters are modelled facing Blender's **+Y**, and their code turns
  them from there.
- A boned mesh is bent on the main CPU every frame: keep it to a few hundred triangles.
  Objects in `characters/` get a triangle budget of 1,000 each from the
  [automatic levels of detail](LodTopTriangles.md).
- `gltf2scene: armature 'X': a bone is outside the exported scene` stops the build: the
  armature is not in the collection.
- A file in the wrong folder: `assets: note: props/CH_X.glb is a CH_ collection; it
  belongs in characters/`
- The guide: [From Blender to the PS2: in the game](../BLENDER.md#in-the-game).
