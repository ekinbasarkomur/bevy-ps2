# Switch fields

On or off.

Example: `Open` of the door and `Lit` of the lamp in
[`examples/workflow`](../examples.md#workflow).

```rust
Field::switch("Open", false).about("Whether it stands open")

let open: bool = fields.switch("Open");
```

![Open as a checkbox on the door](../images/workflow/panel-door.png)

| | |
|---|---|
| Godot | `@export var open := false` |
| Editor | A checkbox |
| Stored in Blender | A Boolean custom property |
| In the glTF file | `"Open": true` |
| In the scene file | The number 1 or 0 |
| Read with | `fields.switch("Open")`. Any number but 0 is on; the texts `off`, `false`, `no` and an empty text are off |

## A property that is a switch by being there

Many of the engine's own properties are **markers**: `NoFog`, `ColliderMarker`,
`Ledge`. The object has the property or it does not, and the value does not matter.
The panel shows such a property as "on" with **Remove**, not as a checkbox, so that
nobody believes unticking it would switch it off. `Field::marker("Frozen")` declares
one for a rule of the game's own.

## Try changing

| Change | What happens |
|---|---|
| Untick `Open` on the door | `door.open` is false: `swing` leaves it shut. The example's check on the door fails, since it expects it open |
| **Reset** `Open` | The property is removed; the kind's default (`false`) applies. The same game, a smaller file |
| `Field::switch("Lit", true)` → `false` | Every lamp that does not set `Lit` starts dark: its head is painted `Color(40, 40, 45)` |

Back to [Fields and their types](fields.md)
