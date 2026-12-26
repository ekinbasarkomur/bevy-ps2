# `LVL_<Name>` collections

Category: [Properties](README.md) › Naming conventions

## What it does

A collection whose name starts with `LVL_` is the part of a level you see: the ground,
the walls, the camera, the sun, and the empties that say where things go. With the
[`COL_`](COL.md) collection of the same name it makes one level.

## Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Give the
collection a glTF exporter that writes to `assets/levels/LVL_<Name>.glb`.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](../images/blender/collections.png)

## Value and default

| | |
|---|---|
| Value | The rest of the name is the level's name: `LVL_Island` is the level `Island`. Spelt exactly, capitals included |
| Default | A collection with no prefix is not exported at all |

## What it becomes in the game

The scene that [`Scenes::load_level("<Name>", ..)`](../reference.md#scenes) loads, from
`levels/LVL_<Name>.scn`, together with `collision/COL_<Name>.scn` if there is one and the
props its [`PropSpawn`](PropSpawn.md) objects ask for. See
[Scenes from Blender](../features/scenes-from-blender.md) and
[Switching and unloading levels](../features/levels.md).

## Example

In Blender, a collection named:

```text
LVL_Island        exported to //../assets/levels/LVL_Island.glb
```

In Rust:

```rust
let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
scenes.spawn(island, &mut commands);
```

## Shown by

- [`scene`](../examples/scene.md): `LVL_Hamlet`, the starter level, with `COL_Hamlet`.
- [`hopper`](../examples/hopper.md): `LVL_Pond`, a platform level with its gems.
- [`rally`](../examples/rally.md): `LVL_Circuit`, a race track.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): `LVL_Hamlet`
  and `LVL_Pond`, switched between while the game runs.
- [`dusk`](../examples/dusk.md): `LVL_Yard`, a level with baked light.
- [`gallery`](../examples/gallery.md) and [`puppet`](../examples/puppet.md): `LVL_Gallery`
  and `LVL_Tank`, levels with no `COL_` collection.
- [`aim-targets`](../examples/aim-targets.md): `LVL_Range`, written by a script as Blender
  would export it.
- [`bumps`](../examples/bumps.md): `LVL_Bumps`, a `.gltf` written by hand and loaded with
  `Scenes::load("levels/LVL_Bumps.scn", ..)`.

## Used in

Every example in which `file:assets/levels/LVL_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | the file `examples/aim-targets/assets/levels/LVL_Range.glb` |  |
| [`bumps`](../examples/bumps.md) | the file `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |
| [`dusk`](../examples/dusk.md) | the file `examples/dusk/assets/levels/LVL_Yard.glb` |  |
| [`gallery`](../examples/gallery.md) | the file `examples/gallery/assets/levels/LVL_Gallery.glb` |  |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](../examples/levels.md) | the file `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`puppet`](../examples/puppet.md) | the file `examples/puppet/assets/levels/LVL_Tank.glb` |  |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/levels/LVL_Circuit.glb` |  |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

## Limits and messages

- A file in the wrong folder gets this line from the build, and `load_level` will not
  find it: `assets: note: props/LVL_X.glb is a LVL_ collection; it belongs in levels/`
- For each file the converter prints one line, for example
  `gltf2scene: target/assets/hopper/levels/LVL_Pond.scn: 19 objects, 16 meshes, 336
  triangles, ...`
- Objects in `levels/` get a triangle budget of 4,000 each from the
  [automatic levels of detail](LodTopTriangles.md).
- The guide: [From Blender to the PS2: the layout](../BLENDER.md#the-layout).
