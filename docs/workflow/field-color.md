# Colour fields

Example: `Tint` of the lamp in [`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/lamp.rs
Field::color("Tint", Color(255, 255, 255)).about("The colour of its light")

let tint: Color = fields.color("Tint");
```

![Lamp.B with a tint of its own](../images/workflow/panel-lamp-copy.png)

| | |
|---|---|
| Godot | `@export_color_no_alpha var tint: Color` |
| Editor | Blender's colour picker (click the swatch) |
| Stored in Blender | A Float Array of 3, each 0 to 1, with the subtype "Gamma-corrected colour": what you pick is what the game shows |
| In the glTF file | `"Tint": [1.0, 0.5, 0.25]` |
| In the scene file | The text `1 0.5 0.25`: the scene file has numbers and text, no arrays |
| Read with | `fields.color("Tint")` → `Color(255, 128, 64)` |

With see-through:

```rust
Field::color_alpha("Glass", Color(120, 200, 255), 128)

let (color, alpha): (Color, u8) = fields.color_alpha("Glass");
```

A Float Array of 4. `fields.color` on a four-number value drops the alpha;
`fields.color_alpha` on a three-number value gives 255.

Outside a kind, any `Value` reads the same way: `value.color()`,
`value.color_alpha()`.

## A game-wide colour

```rust
// examples/workflow/src/lib.rs
.property_default("Tint", "1 0.902 0.706")     // a lamp that says nothing shines warm, not white
```

The field's declared default is white, but this game overrides it for every object.
The panel shows it: "1 0.902 0.706 · the game's setting". See
[where a value comes from](overrides.md#where-a-value-comes-from).

## Try changing

| Change | What happens |
|---|---|
| Pick another colour on `Lamp.B` | Only that lamp's head changes. `Lamp.A` stays warm |
| Delete the `.property_default("Tint", ..)` line | `Lamp.A` and `Lamp.C` are white (the field's default). `Lamp.B` keeps its orange. The check "the copy that sets Brightness and Tint..." fails on its second half, which expects warm |
| Press **Reset** on `Lamp.B`'s `Tint` | The property is removed; the lamp is warm like the others |

Back to [Fields and their types](fields.md)
