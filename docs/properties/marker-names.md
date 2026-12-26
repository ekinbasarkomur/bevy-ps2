# Marker names: `<name>`, `<name>.001`, `<name>.002`

Category: [Properties](README.md) › Naming conventions

## What it does

A marker is an object that says "something goes here" and nothing else. The game asks
for it by its name, so the name is the contract between the level and the code. Copies
that share the start of a name are a family: every bat, every crate.

## Where to put it in Blender

It is the name of an **object**, usually an empty (Add → Empty → Plain Axes) in a
`LVL_` collection. Duplicate it with Shift+D: Blender numbers the copies `Bat.001`,
`Bat.002` by itself.

## Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included; at most 255 bytes |
| Default | Every object already has a name, so every object can be asked for |

## What it becomes in the game

A place the game reads from the file, with no entity needed:
`scenes.marker(level, "<name>")` for one and `scenes.markers(level, "<name>")` for all
whose names start so, in the order of their names
([`Scenes`](../reference.md#scenes)). `scenes.entity_named` gives the entity spawned
for one. See [Markers and templates](../features/markers-and-templates.md).

## Example

In Blender, three empties:

```text
Bat
Bat.001
Bat.002
```

In Rust:

```rust
let door: Option<Transform> = scenes.marker(level, "Door");
for (name, at) in scenes.markers(level, "Bat") { /* a bat at each */ }
```

## Shown by

- [`levels`](../examples/levels.md): `markers(level, "Lantern.")` in the hamlet and
  `markers(level, "Stone.")` in the pond; a prop is copied onto each with `spawn_prop`.
- [`gleamway`](../examples/gleamway.md): `scenes.marker(level, "Goal")` is where the pond
  level ends.
- [`layers`](../examples/layers.md), [`climb`](../examples/climb.md) and
  [`feet`](../examples/feet.md): `scenes.entity_named(player, name)` finds a bone's
  entity by its name.

## Used in

Every example in which `.marker` or `.markers` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `.marker` at `examples/gleamway/src/demo.rs` line 605 |  |
| [`levels`](../examples/levels.md) | `.marker` at `examples/levels/src/lib.rs` line 594; `.markers` at line 348 |  |

## Limits and messages

- `markers` matches the **start** of a name: `markers(level, "Bat")` also finds an
  object called `Battery`. End a family's name with a dot (`"Bat."`) if that can happen,
  and name the first one `Bat.000`.
- A marker's rotation and scale arrive too. A marker inside another object is given
  where it ends up in the level, after its parents.
- Any object can be a marker, not only an empty.
- A level that should say which prop appears where, with no code, uses
  [`PropSpawn`](PropSpawn.md) instead. A named place for the player is a
  [`SpawnPoint`](SpawnPoint.md).
- The tools print nothing about markers.
- The guides: [Markers and templates](../BLENDER.md#markers-and-templates) and
  [Finding things by name](../levels.md#finding-things-by-name).
