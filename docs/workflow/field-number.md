# Number fields

A number with a decimal point (`f32`), or a whole number.

Example: `Speed` and `Reach` of the guard, `Brightness` of the lamp, `Weight` of the
crate in [`examples/workflow`](../examples.md#workflow).

```rust
Field::number("Brightness", 1.0).range(0.0, 4.0).step(0.1).about("How strongly it shines: 4 is full")
Field::number("Speed", 2.0).range(0.0, 10.0).step(0.5).unit(Unit::MetresPerSecond)

// in setup:
let brightness: f32 = fields.number("Brightness");
```

![Speed as "3 m/s" in the guard's panel](../images/workflow/panel-guard.png)

| | |
|---|---|
| Godot | `@export var speed := 2.0`, `@export_range(0, 10, 0.5, "suffix:m/s")` |
| Editor | Blender's number field: drag, or double-click and type. `range` is its limits, `step` its drag step, `unit` its suffix |
| Stored in Blender | A Float custom property |
| In the glTF file | `"Speed": 3.0` in the object's `extras` |
| In the scene file | A number |
| Read with | `fields.number("Speed")` |

## Units

| `Unit::` | Shown as | Stored as |
|---|---|---|
| `Metres` | `2 m` (Blender's length unit) | metres |
| `Seconds` | `500 ms`, `2 s` (Blender's time unit) | seconds |
| `MetresPerSecond` | `3 m/s` | metres a second |
| `Degrees`, `DegreesPerSecond` | `60°` | **radians**: see [Angle](field-angle.md) |
| `Percent` | a slider, 0 % to 100 % | 0 to 1 |

A field in metres is also drawn as [a ring in the 3D view](addon-hints.md).

## Whole numbers

```rust
Field::whole("Points", 10).range(0.0, 1000.0)

let points: i32 = fields.whole("Points");
```

Stored as an Integer custom property; the editor has no decimals. The converter warns
if the file has 2.5 where a whole number belongs. In the example: `Points` on
`Crate.002`, and the spawner's `SpawnCount`.

![Points and Weight on the crates](../images/workflow/panel-crates.png)

## Try changing

| Change | What happens |
|---|---|
| In Blender, type 9 into the lamp's `Brightness` (range 0 to 4) by way of the Custom Properties panel | The row turns red: `'Brightness' is 9, outside 0 to 4`. The build warns the same. The game uses 9: `Lamp.Far` in the example's second level checks it |
| Type the text `heavy` into `Weight` | Red: `'Weight' should be a number, and is the text 'heavy'`. In the game `fields.number("Weight")` is the default, 10 (`Crate.Odd` in the example) |
| `Field::number("Weight", 10.0)` → `25.0` | `Crate.001` (nothing set) weighs 25; `Crate.002` keeps its 40 |

Back to [Fields and their types](fields.md)
