# Flags fields

Any number of a fixed set of names at once.

Example: `Team` of the guard in [`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/guard.rs
Field::flags("Team", &["red", "blue", "green"], 0b001)

let team: u32 = fields.flags("Team");        // bit 0 red, bit 1 blue, bit 2 green
if team & 0b010 != 0 { /* on the blue side */ }
```

![Team: red and green on](../images/workflow/panel-guard.png)

| | |
|---|---|
| Godot | `@export_flags("red", "blue", "green") var team := 1` |
| Editor | A row of toggles, one a name |
| Stored in Blender | An Integer custom property: the first name is bit 0 (worth 1), the second bit 1 (worth 2), the third bit 2 (worth 4) |
| In the glTF and scene files | A number: red and green together are 5 |
| Read with | `fields.flags("Team")` → `u32` |

At most 24 names: the scene file keeps numbers as 32-bit floats, which hold whole
numbers exactly up to 16,777,216.

The engine's own `Layers` and `Mask` (what a trigger is, and what it notices) are the
same kind of number, with bits the game names itself.

## Try changing

| Change | What happens |
|---|---|
| Click `blue` on the guard | `Team` goes from 5 to 7. The add-on's test does this from 1: the bit for `green` turns 1 into 5 |
| Select three guards and click `red` | All three get the active one's new value: the click sets the same number on every selected object, it does not flip each one's own bit |
| Type 9 into `Team` by hand (three names: bits up to 7) | The build warns `'Team' is 9, which has bits beyond its 3 names`. The game gets 9 as it is |
| Insert a name at the front of the list in Rust | Every stored number now means other names. Add new names **at the end** |

Back to [Fields and their types](fields.md)
