# Text fields

Example: `Sign` of the door (several lines) and `Contents` of the crate (a list) in
[`examples/workflow`](../examples.md#workflow).

```rust
Field::text("Title", "").about("Shown over its head")

let title: &str = fields.text("Title");
```

| | |
|---|---|
| Godot | `@export var title := ""` |
| Editor | A text field |
| Stored in Blender | A String custom property |
| In the glTF and scene files | The text |
| Read with | `fields.text("Title")`, which borrows from the object's `Properties`: copy it (`.into()`) to keep it in a component |

## Several lines

```rust
// examples/workflow/src/kinds/door.rs
Field::multiline("Sign", "").about("The words on it")
```

![The door's sign on two lines](../images/workflow/panel-door.png)

Blender's text field shows one line; the panel shows the lines under it (up to six).
Line breaks survive the export: the add-on's test writes `"Keep out\nBy order"` and
finds those bytes in the `.scn`. To type a break in Blender, paste text that has one,
or write the sign in the Text editor and copy it.

## Text is not a place for numbers

A game on a console should not parse text every frame. Read a text field once in
`setup` and keep what it means in the component (an index, an `Entity`, a `Color`).
For a fixed set of words use [a choice](field-choice.md); for the name of a file or
another object use [a reference](field-asset.md), which the tools can check.

## Try changing

| Change | What happens |
|---|---|
| Put a number, 5, into a text field | The converter keeps the number, and warns that the field should be text. `fields.text` gives the default |
| Leave `Sign` empty | `fields.text("Sign")` is `""`, and `fields.is_set("Sign")` is true: the object *has* the property, with nothing in it |

Back to [Fields and their types](fields.md)
