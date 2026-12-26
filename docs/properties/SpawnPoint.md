# `SpawnPoint`

Category: [Properties](README.md) › Level and spawning

## What it does

Marks where the player starts. A level with several gives each a name, so that the game
can ask for "the north gate" when the player comes in from the north.

## Where to put it in Blender

On an **object** of a level, usually an empty: Object tab → Custom Properties → New.

![The Custom Properties panel of an empty named Start, with SpawnPoint set to the text north gate](../images/blender/properties-spawn-point.png)

## Value and default

| | |
|---|---|
| Value | Anything. A text value names the place (`north gate`); with any other value the place is called by the object's own name |
| Default | Not there: the object is not a spawn point. `SpawnPoint` = 0 is still one: remove the property to switch it off |

## What it becomes in the game

The component [`SpawnPoint`](../reference.md#spawnpoint) on the object's entity. The
place can also be read from the file without waiting for entities:
`scenes.spawn_point(level, "<name>")` and `scenes.spawn_points(level)`
([`Scenes`](../reference.md#scenes)). See [Spawn points](../features/spawn-points.md).

## Example

In Blender, on the empty `Start`:

```text
SpawnPoint = north gate
```

In Rust:

```rust
let start = scenes.spawn_point(level, "north gate");            // Option<Transform>
for (name, at) in scenes.spawn_points(level) { /* all of them, in file order */ }
```

## Shown by

- [`scene`](../examples/scene.md): the empty `Start`; the walker is put there with a
  query for `With<SpawnPoint>`.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): each level
  has a `Start`, asked for with `scenes.spawn_point(level, "Start")`.
- [`hopper`](../examples/hopper.md): the start is found among `scenes.objects(level)`
  with `properties.has("SpawnPoint")`.
- [`bumps`](../examples/bumps.md): `Start` in its hand-written level, found the same way.
- [`dusk`](../examples/dusk.md): its level has a `Start` with the property; the
  example's code does not ask for it.

## Used in

Every example in which `"SpawnPoint"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `"SpawnPoint"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |
| [`dusk`](../examples/dusk.md) | `"SpawnPoint"` in `examples/dusk/assets/levels/LVL_Yard.glb` |  |
| [`gleamway`](../examples/gleamway.md) | `"SpawnPoint"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](../examples/hopper.md) | `"SpawnPoint"` in `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](../examples/levels.md) | `"SpawnPoint"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`scene`](../examples/scene.md) | `"SpawnPoint"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

## Limits and messages

- Console status: `examples/scene`, which uses it, has passed its checks on a real
  PlayStation 2.
- Two spawn points with the same name: `spawn_point` gives the first in the file. Give each
  its own name.
- The converter prints nothing for it. The exporter must have
  **Include → Custom Properties** on, or it does not arrive.
- The guide: [Spawn points](../levels.md#spawn-points).
