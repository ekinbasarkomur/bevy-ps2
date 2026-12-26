# Vector fields

Two or three numbers: an offset, a size, a direction.

`examples/workflow` has no vector field; the reading is checked by the engine's unit
tests (`cargo test -p bevy_ps2 fields::`) and the storage by
`python3 tools/props.py --self-test`.

```rust
Field::vector3("Offset", [0.0, 1.6, 0.0]).about("Where on it to aim, from its origin")
Field::vector2("Size", [1.0, 1.0])
Field::direction("Wind", [1.0, 0.0, 0.0])

let offset: Vec3 = fields.vector3("Offset");
let size: Vec2 = fields.vector2("Size");
```

| | |
|---|---|
| Godot | `@export var offset: Vector3`, `Vector2` |
| Editor | Two or three number fields in a row. A `direction` gets Blender's direction ball |
| Stored in Blender | A Float Array of 2 or 3 |
| In the glTF file | `"Offset": [0.0, 1.6, 0.0]` |
| In the scene file | The text `0 1.6 0` |
| Read with | `fields.vector3`, `fields.vector2`; outside a kind `value.vector3()`, `value.numbers::<3>()` |

## Which way is up

**The numbers are not converted between Blender's axes and the game's.** Blender has
Z up; the game has Y up, and the exporter turns object positions for you, but a custom
property is just three numbers. Write a vector field **in the game's axes**: X right,
Y up, Z towards the viewer. `[0.0, 1.6, 0.0]` is 1.6 m up.

If a value is really a place in the level, do not use a vector: put an empty there and
use [a reference to it](field-object.md). The empty's position is converted, can be
seen and can be moved with the mouse.

## Try changing

| Change | What happens |
|---|---|
| Give a `vector3` field two numbers | The converter warns that it should be three numbers; `fields.vector3` gives the default |
| Type a single number, 2, into a vector field | The same warning: a single number is not a vector |

Back to [Fields and their types](fields.md)
