# From Godot to Blender + bevy-ps2

In Godot you build a scene out of nodes, attach a script to a node, export some of the
script's variables, and set them in the Inspector. bevy-ps2 has no editor of its own.
**Blender is the editor**, and the game's ECS components do the work:

- Blender's object tree is the scene tree.
- A `PROP_` or `CH_` collection is a saved scene; a collection instance is a copy of it.
- Custom properties are the exported variables.
- A **kind** is the script: one Rust type that says what an object of that kind is made
  of. The object says which kind it is with the custom property `Kind`.
- A Blender add-on shows all of it in one panel, with an editor for each type.

Everything on these pages runs in [`examples/workflow`](../examples.md#workflow): a
yard with a guard, crates, lamps, a door and a spawner. Each page quotes it.

```sh
./x pc workflow        # look at it
./x pc workflow --release --test    # its 38 checks
```

![The yard in Blender, seen from above, with the add-on's hints](../images/workflow/view-hints.png)

## The same ideas, side by side

| In Godot | Here | Page |
|---|---|---|
| The scene tree of nodes | Blender's objects and their parents, exported as they are | [From Blender to the PS2](../BLENDER.md) |
| Nodes nested in nodes, shown as a tree | Objects parented to objects are the tree. Collections are not nodes: one with a role is a file, and a plain one inside it only a folder for the eye | [Collections inside collections](addon-roles.md#collections-inside-collections) |
| A saved scene (`.tscn`), instanced many times | A `PROP_` or `CH_` collection; a collection instance places a copy | [Copies and what they may change](overrides.md) |
| "Editable children" / changing an instance's exported variable | A field set on the copy: only that copy changes | [Copies and what they may change](overrides.md) |
| A script attached to a node | A kind: `Kind` = `Guard` on the object, `impl Kind for Guard` in Rust | [Kinds](kinds.md) |
| `class_name Guard` | The type `Guard`, one file: `src/kinds/guard.rs` | [Kinds](kinds.md#one-file-a-kind) |
| `@export var speed = 2.0` | `Field::number("Speed", 2.0)` | [Fields and their types](fields.md) |
| `_ready()` | `Kind::setup`, once for each object | [Kinds](kinds.md), [The order things happen in](order.md) |
| `_process(delta)` | A system that queries the kind's component | [When code runs](systems.md) |
| `_enter_tree`, `_exit_tree`, a scene change | `OnEnter(State)`, `OnExit(State)`, `LevelLoaded` | [When code runs](systems.md), and the chapter [How a game runs](../lifecycle/README.md) |
| The order of `_ready`: children first | `Ready`: a copy's before its level's | [The order things happen in](order.md) |
| A group (`add_to_group("guards")`) | A query: `Query<&Guard>`, or `Query<&KindOf>` for any kind | [Kinds](kinds.md#finding-them-groups) |
| `NodePath` / an exported `Node` | `Field::object("Opens")`: arrives as an `Entity` | [A reference to another object](field-object.md) |
| `PackedScene.instantiate()` in code | `commands.spawn_kind("Guard", ..)` | [Spawners and bots](spawners.md#making-one-in-code) |
| A spawner node with a timer | The `Spawner` component, also from Blender | [Spawners and bots](spawners.md) |
| The Inspector | The add-on's panel | [The panel](addon-panel.md) |
| Configuration warnings on a node (the yellow triangle) | Red rows in the panel; **Check scene**; warnings from the converter | [Checks](validation.md) |

One difference matters more than the rest. **There is no object per node.** A Godot
script is instanced once for each node, and its `_process` is called once for each. A
kind is not: `setup` runs once for each object and leaves *components* on its entity;
after that the kind's *systems* run once a frame and go over every entity that has the
component. [When code runs](systems.md) shows the difference with code.

## Which way the truth flows

**Rust is where kinds and fields are declared. Blender is where objects get values.**

```
Rust (impl Kind, Field::…)  ──build──▶  assets/properties.json  ──read──▶  Blender add-on
                                              │                                 │ writes custom properties
                                              ▼                                 ▼
                                        the converter's checks  ◀──export──  .glb files
```

- Changing a value in Blender changes the level or prop file, never the code.
- Changing a default in Rust changes every object that did not set its own value. An
  object that set one keeps it. The panel writes a custom property only when you give
  a field a value of its own; **Reset** removes it again.
- A field removed or renamed in Rust shows red in the panel and makes the converter
  warn, with the name that was probably meant. `renamed_from` lets **Fix renamed** put
  a whole file right with one button.

More on [the list file](list-file.md) that carries it across.

## The pages

**The game's side (Rust)**

| Page | What is in it |
|---|---|
| [Kinds](kinds.md) | A kind as a type in its own file; `setup`, `systems`; the short closure form; finding all of a kind |
| [When code runs](systems.md) | Startup, every frame, on entering and leaving a state, when a level has loaded: where each of Godot's callbacks went |
| [Fields and their types](fields.md) | Every type a field can have, with Godot's `@export` beside it; one page for each type |
| [Copies and what they may change](overrides.md) | A prop's root, its copies, and where a value comes from |
| [Properties that name other things](scene-rules.md) | `property_in_scene`: a component that names another object or a sound, for any object; the engine's own (`LookFor`, `Follow`, `Hurtbox`, the sounds and bursts on a hit) |
| [The order things happen in](order.md) | Properties, kinds, children, `Ready`, `LevelLoaded` |
| [Spawners and bots](spawners.md) | A bot is a kind; `Spawner` makes them over time; keeping the dead dead |
| [The list file](list-file.md) | `assets/properties.json`: who writes it, when, what is in it |
| [Checks](validation.md) | What the converter and the panel catch, and how to make a wrong `Kind` stop the build |

**The Blender side (the add-on)**

| Page | What is in it |
|---|---|
| [Installing the add-on](addon-install.md) | The zip, where it finds the game, how it follows the code by itself |
| [The panel](addon-panel.md) | Every part of the Object panel and every button |
| [Roles: what a name makes of a collection](addon-roles.md) | Levels, collision, props, characters, coarser versions |
| [Placing copies of a prop](addon-copies.md) | Collection instances, **Add → bevy-ps2**, and what the export does with them |
| [Levels of detail from the panel](addon-lod.md) | The converter's settings as rows, where each value comes from, a preview |
| [Hints in the 3D view](addon-hints.md) | Distances as rings, references as lines, kinds as labels |
| [The Scene / Game tab](addon-game.md) | Which game, **Export for bevy-ps2**, **Check scene**, **Fix renamed** |
