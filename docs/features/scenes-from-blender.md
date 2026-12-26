# Scenes from Blender

Category: [Features](README.md) › Drawing 3D and models

## What it is

A level, a prop or a character is made in Blender, exported as a glTF file (`.glb`) per
collection, and converted by the build into a `.scn` file the console reads without
parsing. Loading it gives its meshes and textures; spawning it makes one entity per
object, with Blender's name, parent and transform.

## Turn it on

Name the collection by what it is (`LVL_`, `COL_`, `PROP_`, `CH_`), give it a glTF
exporter that writes into the game's `assets/` folder, and build with `./x`. In the
game, use the [`Scenes`](../reference.md#scenes) resource.

## Smallest example

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    // LVL_Island and COL_Island, and the props its objects ask for.
    let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
    scenes.spawn(island, &mut commands);
}
```

## Settings and defaults

| Setting | What it is |
|---|---|
| `scenes.load_level(name, ..)` | `levels/LVL_<name>` with `collision/COL_<name>` if there is one, and the props it asks for |
| `scenes.load(path, ..)` | Any scene file by its place in `assets/`, with `.scn` for `.glb` |
| `scenes.load_prop(name, ..)`, `spawn_prop(name, transform, ..)` | `props/PROP_<name>`, once; then one more copy at a place |
| `scenes.spawn(scene, &mut commands)` | Makes the entities; returns the root, which carries the scene's `AnimationPlayer` |
| `scenes.spawn_under(scene, root, &mut commands)` | The same under an entity of your own |
| `scenes.collision(level)` | What to collide with in a level |
| `scenes.objects(scene)`, `marker(scene, name)` | What the file says, without spawning it |
| Exporter: Custom Properties, Cameras, Punctual Lights on; +Y Up; Vertex Color "Active"; Animation mode "NLA Tracks" | The settings the exporter needs; the rest stays at its defaults |

## Blender properties

- Names: [`LVL_<Name>`](../properties/LVL.md), [`COL_<Name>`](../properties/COL.md),
  [`PROP_<Name>`](../properties/PROP.md), [`CH_<Name>`](../properties/CH.md),
  [`DEV_<Name>`](../properties/DEV.md) collections.
- [`PropSpawn`](../properties/PropSpawn.md): a prop appears at the object.
- [`SpawnPoint`](../properties/SpawnPoint.md), [`Rotate`](../properties/Rotate.md),
  [`ColliderMarker`](../properties/ColliderMarker.md): behaviour for a level's objects.
- [Your own properties](../properties/your-own.md): anything else arrives as an entry of
  the entity's `Properties`.

## Example program

- [`scene`](../examples/scene.md): a level, its collision, two props and a character,
  laid out the way a Blender game is.
- [`gallery`](../examples/gallery.md): props loaded and swapped by hand.
- [`rally`](../examples/rally.md), [`hopper`](../examples/hopper.md): whole games on
  Blender levels.

## Used in

Every example in which `Scenes`, `SceneId` or `SceneError` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | `Scenes` at `examples/aim-targets/src/lib.rs` line 171; `SceneId` at line 136 |  |
| [`auto-lod`](../examples/auto-lod.md) | `Scenes` at `examples/auto-lod/src/lib.rs` line 102 |  |
| [`bumps`](../examples/bumps.md) | `Scenes` at `examples/bumps/src/lib.rs` line 268 |  |
| [`cameras`](../examples/cameras.md) | `Scenes` at `examples/cameras/src/lib.rs` line 185; `SceneId` at line 97 |  |
| [`climb`](../examples/climb.md) | `Scenes` at `examples/climb/src/lib.rs` line 196; `SceneId` at line 104 |  |
| [`debugs`](../examples/debugs.md) | `Scenes` at `examples/debugs/src/lib.rs` line 131 |  |
| [`dusk`](../examples/dusk.md) | `Scenes` at `examples/dusk/src/lib.rs` line 110; `SceneId` at line 64 |  |
| [`extras`](../examples/extras.md) | `Scenes` at `examples/extras/src/lib.rs` line 210; `SceneId` at line 108 |  |
| [`feet`](../examples/feet.md) | `Scenes` at `examples/feet/src/lib.rs` line 137; `SceneId` at line 79 |  |
| [`gallery`](../examples/gallery.md) | `Scenes` at `examples/gallery/src/lib.rs` line 103; `SceneId` at line 64 |  |
| [`gleamway`](../examples/gleamway.md) | `Scenes` at `examples/gleamway/src/demo.rs` line 334; `SceneId` at `examples/gleamway/src/lib.rs` line 222 |  |
| [`hopper`](../examples/hopper.md) | `Scenes` at `examples/hopper/src/lib.rs` line 139; `SceneId` at line 76 |  |
| [`lantern`](../examples/lantern.md) | `Scenes` at `examples/lantern/src/lib.rs` line 218; `SceneId` at line 113 |  |
| [`layers`](../examples/layers.md) | `Scenes` at `examples/layers/src/lib.rs` line 111; `SceneId` at line 74 |  |
| [`levels`](../examples/levels.md) | `Scenes` at `examples/levels/src/lib.rs` line 197; `SceneId` at line 98 |  |
| [`motor`](../examples/motor.md) | `Scenes` at `examples/motor/src/lib.rs` line 292 |  |
| [`puppet`](../examples/puppet.md) | `Scenes` at `examples/puppet/src/lib.rs` line 98; `SceneId` at line 55 |  |
| [`rally`](../examples/rally.md) | `Scenes` at `examples/rally/src/lib.rs` line 141; `SceneId` at line 134 |  |
| [`scene`](../examples/scene.md) | `Scenes` at `examples/scene/src/lib.rs` line 78; `SceneId` at line 53 |  |
| [`walker`](../examples/walker.md) | `Scenes` at `examples/walker/src/lib.rs` line 237; `SceneId` at line 141 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2** (objects, parents, materials,
  textures, camera, sun). `scene` takes 3.3 ms a frame there.
- Not carried over: shape keys, modifiers other than Armature unless applied,
  roughness, metal, normal maps, point and spot lights, orthographic cameras, the world
  background.
- Textures are at most 256x256 by default, with 256 colours; about 0.9 MB of video
  memory is left for all textures of a 3D game.

## Guide and reference

- Guide: [From Blender to the PS2](../BLENDER.md#the-layout),
  [setting up the exporters](../BLENDER.md#setting-up-the-exporters-step-by-step),
  [what carries over](../BLENDER.md#what-carries-over)
- Reference: [`Scenes`](../reference.md#scenes), [`SceneId`](../reference.md#sceneid),
  [`SceneError`](../reference.md#sceneerror)
- Related features: [Materials](materials.md), [Animations from Blender](animations.md),
  [Level collision from Blender](level-collision.md),
  [Behaviour from custom properties](custom-properties.md)
