# Spawn points

Category: [Features](README.md) › Levels and worlds

## What it is

A spawn point is an object of the level that says where the player starts. A level
with several gives each a name, and the game asks for the one it wants: the north gate
when the player came in from the north.

## Turn it on

Put the `SpawnPoint` custom property on an object in Blender. The engine understands
it without any registering: the entity gets the
[`SpawnPoint`](../reference.md#spawnpoint) component, and
[`Scenes`](../reference.md#scenes) can be asked for the place straight from the file.

## Smallest example

```rust
// From the file, without waiting for the entities:
let start = scenes.spawn_point(level, "Start");                 // Option<Transform>
for (name, at) in scenes.spawn_points(level) { /* all of them, in file order */ }

// Or from the spawned entities:
fn place(spawn_points: Query<&GlobalTransform, With<SpawnPoint>>) {
    if let Some(start) = spawn_points.iter().next().map(|at| at.translation()) { /* … */ }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| The property's value | anything | Text names the spawn point (`SpawnPoint` = `north gate`) |
| The spawn point's name | the object's name | Used when the value is not text |
| `scenes.spawn_point(level, name)` | `None` | The place of the one with that name |
| `scenes.spawn_points(level)` | | Every spawn point as (name, `Transform`), in file order |

## Blender properties

- [`SpawnPoint`](../properties/SpawnPoint.md): marks the object and can name it.

## Example program

- [`scene`](../examples/scene.md): the character starts at the level's one spawn point,
  found by the component.
- [`hopper`](../examples/hopper.md): where the hopper starts, and returns to after a
  splash.
- [`levels`](../examples/levels.md): the character is put on each level's spawn point
  when the level arrives.
- [`gleamway`](../examples/gleamway.md): asks each level for its spawn point `Start`.

## Used in

Every example in which `SpawnPoint` or `.spawn_point` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `SpawnPoint` at `examples/bumps/src/lib.rs` line 311 |  |
| [`gleamway`](../examples/gleamway.md) | `.spawn_point` at `examples/gleamway/src/world.rs` line 300 |  |
| [`hopper`](../examples/hopper.md) | `SpawnPoint` at `examples/hopper/src/lib.rs` line 157 |  |
| [`levels`](../examples/levels.md) | `.spawn_point` at `examples/levels/src/lib.rs` line 337 |  |
| [`scene`](../examples/scene.md) | `SpawnPoint` at `examples/scene/src/lib.rs` line 105 |  |

## Cost and limits

- Console status: the `SpawnPoint` property and its component **run on a real
  PlayStation 2** (`scene`, `hopper`). Asking by name with `spawn_point` came with
  levels and loading: built for the console, not run on one yet.
- The places are relative to the scene's root. A level's root is not moved, so they
  are places in the world.
- Names are compared exactly, capitals included.
- The engine does not move the player: the game reads the place and uses it.

## Guide and reference

- Guide: [Levels and loading: Spawn points](../levels.md#spawn-points),
  [From Blender to the PS2: Markers and templates](../BLENDER.md#markers-and-templates)
- Reference: [`SpawnPoint`](../reference.md#spawnpoint), [`Scenes`](../reference.md#scenes)
- Related features: [Markers and templates](markers-and-templates.md),
  [Behaviour from custom properties](custom-properties.md),
  [Switching and unloading levels](levels.md)
