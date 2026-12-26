# Angle fields

Example: `Swing` of the door in [`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/door.rs
Field::angle("Swing", 90.0).range(0.0, 180.0).about("How far it swings when open")

let swing: f32 = fields.number("Swing");     // radians: 1.5708 for 90°
at.rotation = Quat::from_rotation_y(swing);
```

![Swing shown as 60°](../images/workflow/panel-door.png)

| | |
|---|---|
| Godot | `@export_range(0, 180, 1, "radians_as_degrees") var swing: float` |
| Editor | A number field **in degrees** |
| Declared in Rust | **In degrees**: the default and the range |
| Stored in Blender | A Float with the subtype "Angle": **radians** inside, degrees on screen |
| In the glTF and scene files | Radians: 60° is `1.0471976` |
| Read with | `fields.number("Swing")`: **radians**, ready for `Quat::from_rotation_y` and `sin` |

So people see degrees everywhere and the game never converts.

A number field with `.unit(Unit::Degrees)` or `Unit::DegreesPerSecond` is handled the
same way; the engine's `Rotate` (radians a second) is one.

## Typing it by hand

Without the add-on, a Float custom property has no subtype and shows radians. Either
type 1.0472 for 60°, or set the property's subtype to Angle (the gear beside it in
Custom Properties → Subtype). The converter checks the range in degrees either way:
it turns the stored radians back before comparing.

## Try changing

| Change | What happens |
|---|---|
| Set `Swing` to 60° in the panel | `door.swing` is 1.0472. The example checks `(door.swing - 60f32.to_radians()).abs() < 1e-4`, and that the door has turned that far after six seconds |
| Type 200° | Red, and the build warns `'Swing' is 200, outside 0 to 180`. The door swings 200° anyway: `swing: 3.4906585` |
| Change the default to `Field::angle("Swing", 45.0)` | Doors without their own `Swing` open half as far |

Back to [Fields and their types](fields.md)
