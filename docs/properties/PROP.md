# `PROP_<Name>` collections

Category: [Properties](README.md) › Naming conventions

## What it does

A collection whose name starts with `PROP_` is a thing used on its own, any number of
times: a lantern, a gem, a crate, an enemy. It is made once, at the collection's origin,
and every copy in the game shares its meshes and textures.

## Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Model the
prop around the world's origin and give the collection a glTF exporter that writes to
`assets/props/PROP_<Name>.glb`.

![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](../images/blender/exporter.png)

## Value and default

| | |
|---|---|
| Value | The rest of the name is the prop's name: `PROP_Lantern` is the prop `Lantern` |
| Default | A collection with no prefix is not exported at all |

## What it becomes in the game

A scene loaded from `props/PROP_<Name>.scn`. Three things place it:
a [`PropSpawn`](PropSpawn.md) property in a level (no code), and
`Scenes::load_prop` and `Scenes::spawn_prop` from code
([`Scenes`](../reference.md#scenes)). See
[Markers and templates](../features/markers-and-templates.md) and
[Scenes from Blender](../features/scenes-from-blender.md).

## Example

In Blender, a collection named:

```text
PROP_Bat          exported to //../assets/props/PROP_Bat.glb
```

In Rust, one copy at each marker:

```rust
let bat = scenes
    .spawn_prop("Bat", at, &mut commands, &mut display, &mut meshes)
    .unwrap();
```

## Shown by

- [`scene`](../examples/scene.md): `PROP_Lantern` and `PROP_Flag`, placed by `PropSpawn`.
- [`hopper`](../examples/hopper.md): `PROP_Gem`, five copies placed by `PropSpawn`.
- [`rally`](../examples/rally.md): `PROP_PostRed`, `PROP_PostWhite`, `PROP_Tree` and
  `PROP_Sign`, 89 copies around the track.
- [`levels`](../examples/levels.md): `PROP_Lantern` and `PROP_Gem`, copied onto markers
  with `spawn_prop`.
- [`gallery`](../examples/gallery.md): five props shown one at a time, loaded from code.
- [`extras`](../examples/extras.md): `PROP_Rock` and `PROP_Crate`, with `load_prop` and
  `spawn_prop`.
- [`auto-lod`](../examples/auto-lod.md): `PROP_Statue`, a high-detail model the converter
  cuts down.
- [`gleamway`](../examples/gleamway.md): the lanterns, the flag and the gems of its levels.

## Used in

Every example in which `file:assets/props/PROP_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | the file `examples/auto-lod/assets/props/PROP_Statue.glb` |  |
| [`extras`](../examples/extras.md) | the file `examples/extras/assets/props/PROP_Crate.glb` |  |
| [`gallery`](../examples/gallery.md) | the file `examples/gallery/assets/props/PROP_Buoy.glb` |  |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/props/PROP_Flag.glb` |  |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/props/PROP_Gem.glb` |  |
| [`levels`](../examples/levels.md) | the file `examples/levels/assets/props/PROP_Flag.glb` |  |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/props/PROP_PostRed.glb` |  |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/props/PROP_Flag.glb` |  |

## Limits and messages

- The first `spawn_prop` of a prop reads its file, which stops the game for a moment:
  load it with the level (`levels.switch_to("Cave").with_prop("Bat")`) or with
  `load_prop`.
- A file in the wrong folder: `assets: note: levels/PROP_X.glb is a PROP_ collection; it
  belongs in props/`
- Objects in `props/` get a triangle budget of 2,000 each from the
  [automatic levels of detail](LodTopTriangles.md).
- The guide: [Templates](../levels.md#templates) and
  [the layout](../BLENDER.md#the-layout).
