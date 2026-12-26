# `COL_<Name>` collections

Category: [Properties](README.md) › Naming conventions

## What it does

A collection whose name starts with `COL_` holds the surfaces of a level that things
collide with: floors, walls, ramps. It is never drawn. It belongs to the
[`LVL_`](LVL.md) collection of the same name, and it is optional.

## Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Give the
collection a glTF exporter that writes to `assets/collision/COL_<Name>.glb`. Keep its
meshes simple: plain boxes and slopes, far fewer triangles than what you see.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](../images/blender/collections.png)

## Value and default

| | |
|---|---|
| Value | The rest of the name must be the level's name: `COL_Island` goes with `LVL_Island` |
| Default | No `COL_` collection: the level has collision only from its [`ColliderMarker`](ColliderMarker.md) objects |

## What it becomes in the game

The level's [`Collision`](../reference.md#collision), which `scenes.collision(level)`
gives ([Level collision from Blender](../features/level-collision.md)), and its grab
points, the [`Ledges`](../reference.md#ledges) the converter finds in it
([Grab points and vaulting](../features/grab-points.md)).

## Example

In Blender, a collection named:

```text
COL_Island        exported to //../assets/collision/COL_Island.glb
```

In Rust, it comes with its level:

```rust
let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
let floor = scenes.collision(island).and_then(|collision| collision.ground(point, 0.5));
```

## Shown by

- [`scene`](../examples/scene.md): `COL_Hamlet`, which the walker stands on.
- [`hopper`](../examples/hopper.md): `COL_Pond`, the stones a character jumps between.
- [`rally`](../examples/rally.md): `COL_Circuit`, the track's ground.
- [`dusk`](../examples/dusk.md): `COL_Yard`, the floor the blob shadows lie on.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): `COL_Hamlet`
  and `COL_Pond`, loaded and unloaded with their levels.

## Used in

Every example in which `file:assets/collision/COL_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](../examples/dusk.md) | the file `examples/dusk/assets/collision/COL_Yard.glb` |  |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/collision/COL_Hamlet.glb` |  |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/collision/COL_Pond.glb` |  |
| [`levels`](../examples/levels.md) | the file `examples/levels/assets/collision/COL_Hamlet.glb` |  |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/collision/COL_Circuit.glb` |  |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/collision/COL_Hamlet.glb` |  |

## Limits and messages

- The build prints two more lines for a `COL_` file, for example
  `gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)`
  and a line starting `gltf2scene:   collision: lookup cell`.
- Too many triangles stops the build: `gltf2scene: the collision has N triangles; a level
  holds 65535 at most. Cut the level into tiles (one COL_ collection each), or make the
  collision coarser.`
- A level wider than 512 m gets a line starting `gltf2scene:   WARNING: the collision is`.
- A `COL_` file never gets automatic levels of detail.
- [`NoGrab`](NoGrab.md) and [`Ledge`](Ledge.md) are read only on objects of this
  collection.
- The guide: [Level collision from Blender](../collision.md#1-level-collision-from-blender).
