# A reference to another object

A field that names another object of the same scene. In the game it is that object's
`Entity`.

Example: `Opens` of the door and `Round` of the guard in
[`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/door.rs
Field::object("Opens").about("What the door leads to: another object of the level")

// in setup:
Door { opens: fields.entity("Opens"), .. }       // Option<Entity>
```

```rust
// examples/workflow/src/kinds/guard.rs
Field::objects("Round").about("The objects it walks between, in order")

Guard { round: fields.entities("Round"), .. }    // Vec<Entity>
```

![Opens: Lamp.B, picked from the scene's objects](../images/workflow/panel-door.png)

| | |
|---|---|
| Godot | `@export var opens: Node3D`, `@export var round: Array[Node3D]` |
| Editor | A picker that lists the scene's other objects; a list has **+** and **−** |
| Stored in Blender | One object: a **pointer** to it (a custom property of the type Object), so renaming the object does not break the reference. A list: the names, with commas |
| In the glTF file | `"Opens": {"name": "Lamp.B", "type": "Object"}`; the converter keeps the name |
| In the scene file | The text `Lamp.B`; a list `Post.A, Post.B, Post.C` |
| Read with | `fields.entity("Opens")`, `fields.entities("Round")` |

In the 3D view the add-on draws a line from the object to each object it names:

![Lines from the guard to its round and from the door to the lamp](../images/workflow/view-hints.png)

## When the entity is known

A scene's objects are spawned one after another, so when the door is spawned the lamp
may not exist yet. The engine therefore builds kinds only **after every object of the
scene exists** ([the order](order.md)): in `setup`, `fields.entity` already finds any
object of the same scene, earlier or later in the file.

A name is looked up among the objects of the same scene. An object of a level can
name another object of that level, not something inside a prop. Naming a copy's
marker (`Lamp.B` is one) gives the marker's entity; the prop's root is its child.

## Outside a kind

```rust
#[derive(Component)]
struct Target(Entity);

app.property_object::<Target>("Target", Target);                  // one object
app.property_objects::<Route>("Route", Route);                    // a list: fn(Vec<Entity>) -> Route
```

The component is inserted at the same moment: after the scene's objects all exist,
before kinds are built.

## Try changing

| Change | What happens |
|---|---|
| Rename `Lamp.B` in Blender | `Opens` follows: it is a pointer. The add-on's test renames the object and reads the new name from the property |
| Set `Opens` to `Lamp.Z`, which does not exist, by typing | The build warns: `object 'Door': 'Opens' names 'Lamp.Z', and there is no object called that in this file`. `door.opens` is `None` |
| Remove `Post.B` from the guard's `Round` | It walks between two points. `guard.round.len()` is 2 and the example's check for three fails |
| Rename `Post.A` (a member of a **list**) | The list holds names, not pointers: `Round` still says `Post.A`, and the build warns that there is no such object. Pick it again |

Back to [Fields and their types](fields.md)
