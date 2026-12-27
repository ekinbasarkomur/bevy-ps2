# Lists

Several values in one field.

Example: `Contents` of the crate (texts) and `Round` of the guard (objects) in
[`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/crate_.rs
Field::text("Contents", "").list().about("What falls out when it breaks: names with commas between")

// in setup:
Crate { contents: fields.list("Contents").map(String::from).collect(), .. }
```

![Contents: coin, key, with + and −](../images/workflow/panel-crates.png)

| | |
|---|---|
| Godot | `@export var contents: Array[String]` |
| Editor | The list as text, **+** to add one (from a picker where the type has one) and **−** to take the last off. Double-click the property in Custom Properties to edit the text itself |
| Stored in Blender | **One String**: the items with commas between, `coin, key` |
| In the glTF and scene files | The same text |
| Read with | `fields.list("Contents")`: an iterator over the items, spaces trimmed. `fields.entities("Round")` for a list of objects |

`.list()` works on text, object and asset fields. `Field::objects("Round")` is
`Field::object("Round").list()`.

A list is one text so that it survives the export in a form the scene file has: the
file has numbers and text, no arrays. The cost: an item cannot contain a comma.

## Lists of numbers

The converter's level-of-detail settings (`LodDistances` and the rest) are lists of
numbers. Those are stored as a Float Array, and the panel edits them as rows:
[Levels of detail from the panel](addon-lod.md). They are settings for the converter
and never reach the game. A game field cannot be a list of numbers; use
[a vector](field-vector.md) for two to four, or several fields.

## Try changing

| Change | What happens |
|---|---|
| Press **+** on the guard's `Round` and pick `Post.A` again | `Round` is `Post.A, Post.B, Post.C, Post.A`: `fields.entities` has four entries, the first and last the same entity |
| Press **−** until the list is empty | The property is removed, not left as empty text: the default applies |
| Write `coin,key,,` by hand | `fields.list` yields `coin` and `key`: empty items are skipped |

Back to [Fields and their types](fields.md)
