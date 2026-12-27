# Choice fields

One of a fixed set of names.

Example: `Mood` of the guard in [`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/guard.rs
Field::choice("Mood", &["calm", "alert"], "calm").about("How it begins")

let mood: usize = fields.choice("Mood");     // 0 for "calm", 1 for "alert"
```

![Mood as a dropdown: "alert"](../images/workflow/panel-guard.png)

| | |
|---|---|
| Godot | `@export_enum("calm", "alert") var mood: String` |
| Editor | A dropdown with a search box (useful for long lists) |
| Stored in Blender | A String custom property: the chosen **name** |
| In the glTF and scene files | The text `alert` |
| Read with | `fields.choice("Mood")`: the name's place in the list, so the game compares numbers, not text. A name that is not in the list gives the default's place |

The name is stored, not the number, so a list can grow or be put in another order in
Rust without old files changing meaning.

Turn the index into the game's own enum in `setup`:

```rust
#[derive(Clone, Copy)]
enum Mood { Calm, Alert }

let mood = [Mood::Calm, Mood::Alert][fields.choice("Mood")];
```

## Try changing

| Change | What happens |
|---|---|
| Add `"asleep"` to the end of the list in Rust | The dropdown has three entries after the next build. Old files mean what they meant |
| Swap the list to `&["alert", "calm"]` | Files still say `alert` or `calm`; `fields.choice` now returns 0 for `alert`. Code that used the index directly (`if mood == 1`) is now wrong, which is why the snippet above maps it to an enum by the same list |
| Type `angry` into `Mood` by hand | Red in the panel and a build warning: `'Mood' is 'angry', which is not one of calm, alert`. The game uses `calm`: `mood: 0` |

Back to [Fields and their types](fields.md)
