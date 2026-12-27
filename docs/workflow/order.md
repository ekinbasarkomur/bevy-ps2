# The order things happen in

Godot loads a scene top-down and calls `_ready` bottom-up: a node's children are ready
before the node. bevy-ps2 keeps that promise for **scenes**: a copy of a prop is ready
before the level it stands in.

Example: [`examples/workflow`](../examples.md#workflow) records every `Ready` and
checks the order.

This page is the order **inside one spawn**. Where that spawn falls in a frame (before
the game's `Update`, so that nothing is ever seen half set up) is measured in
[Setup and teardown of one object](../lifecycle/objects.md#when-setup-runs) and listed
in [The engine's place in the frame](../lifecycle/engine.md#the-engines-work-in-order).

## What happens when a scene is spawned

A scene is one converted file: a level, a prop, a character. It is spawned by a level
switch, by a copy's marker, by `scenes.spawn(..)`, or by a kind's `Model`.

| Step | What | For whom |
|---|---|---|
| 1 | **Entities.** Each object of the file becomes an entity, in file order. A parent always comes before its children. Each gets `Name`, `Transform`, its meshes, and its `Properties` | every object |
| 2 | **Property rules.** The moment an object gets its `Properties`, each `app.property::<T>` rule that matches inserts its component | every object, except a copy's marker (it waits for step 3) |
| | *Every object of the scene now exists.* | |
| 3 | **Copies.** Going through the objects in file order again: for a copy's marker, its whole prop goes through steps 3 to 6 first, with the copy's values handed in. Then the marker's own rules apply | each copy |
| 4 | **References.** An object's references to other objects (`property_object`) are looked up and their components inserted; then its rules that wait for the scene run (`property_in_scene`: [Properties that name other things](scene-rules.md)) | each object |
| 5 | **Kinds.** The object's kind is built: `setup` runs. `fields.entity(..)` finds any object of the scene | each object with a `Kind` |
| 6 | **`Ready`.** The scene's root gets a `SceneReady` component and the message `Ready { root, scene }` is sent | the scene |
| 7 | **`LevelLoaded`**, if the scene is a level | the level |

So, for the yard with its two lamp copies:

```
Lamp.A's prop:  rules → kind (Lamp::setup) → Ready { root: Lamp.A }
Lamp.B's prop:  rules → kind (Lamp::setup) → Ready { root: Lamp.B }
the yard:       references → kinds (Guard, Crate, Door...) → Ready { root: the level }
LevelLoaded { level: "Yard" }
later the same frame: each guard's Model (CH_Guard) is spawned → Ready { root: the guard }
```

The example prints what it recorded:

```
ready [57v0, 58v0, 47v0, 53v0, 76v0, 82v0, 87v0, 92v0], level Some(47v0)
```

`56v0` and `57v0` are the markers `Lamp.A` and `Lamp.B`; `47v0` is the level; `53v0`
is the guard (its figure); the rest are the spawner's guards and the second level.

## Reading `Ready`

```rust
use bevy_ps2::{Ready, Levels};

fn wire(mut ready: MessageReader<Ready>, levels: Res<Levels>) {
    for ready in ready.read() {
        if Some(ready.root) == levels.root() {
            // the level and every copy in it are complete: kinds built, references found
        }
    }
}
```

```rust
// examples/workflow/src/lib.rs: record them all, in order
fn note(mut ready: MessageReader<Ready>, mut log: ResMut<Log>, /* ... */) {
    log.ready.extend(ready.read().map(|ready| ready.root));
}
```

Or ask without a message: a root that is ready has the component `SceneReady`, so
`Query<Entity, Added<SceneReady>>` finds the scenes that became ready this frame, and
`Has<SceneReady>` says whether a given one is.

`Ready` is sent only by a game that registers a kind or a property rule: the first
`app.kind`, `app.add_kind` or `app.property` adds the two observers that do steps 2
to 6. A game with none has none of this code.

## What "ready" does not mean

- **Not "drawn"**. `Ready` is sent in the frame the scene is spawned; the picture
  comes at the end of that frame.
- **Not "its models are there"**. A kind that inserts `Model::character("Guard")` gets its
  figure a moment later, with a `Ready` of its own (the root is the kind's entity).
  The example checks that too: "a model a kind asked for has a Ready of its own".
- **Not per object**. There is one `Ready` a scene, not one an object. An object's own
  "ready" is its kind's `setup`.

## Try changing

| Change | What happens |
|---|---|
| Read `Ready` in a system and print `ready.root`'s `Name` | For the yard: `Lamp.A`, `Lamp.B`, then the level's root, then `Guard` |
| In `make-assets.py`, move the guard's line above the posts it names, so that the guard comes **first** in the file | Nothing changes: all checks pass (28 at the time), and the guard's round has its three posts. Kinds are built after every object exists (step 5), so a reference may point forward |
| In a system that reads `LevelLoaded`, query `&Lamp` | Every lamp is there, copies included: `LevelLoaded` comes after the level's `Ready` (the example checks "the level's Ready came before its LevelLoaded") |

Next: [When code runs](systems.md) · [Spawners and bots](spawners.md)
