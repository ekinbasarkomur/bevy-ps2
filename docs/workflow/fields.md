# Fields and their types

A **field** is one parameter of a kind (or of a property rule): a name, a type and a
default, declared in Rust. In Blender a field is an ordinary custom property, and the
add-on gives it an editor that fits its type.

Example: [`examples/workflow`](../examples.md#workflow), the `FIELDS` of each file in
`src/kinds/`.

```rust
// examples/workflow/src/kinds/guard.rs
const FIELDS: &'static [Field] = &[
    Field::number("Speed", 2.0)
        .range(0.0, 10.0).step(0.5).unit(Unit::MetresPerSecond)
        .renamed_from("WalkSpeed")
        .about("How fast it walks its round"),
    Field::objects("Round").group("Patrol").about("The objects it walks between, in order"),
    Field::number("Reach", 0.3).range(0.05, 5.0).unit(Unit::Metres).group("Patrol")
        .about("How near a point counts as reached"),
    Field::choice("Mood", &["calm", "alert"], "calm").about("How it begins"),
    Field::flags("Team", &["red", "blue", "green"], 0b001)
        .about("Whose side it is on; the same side does not fight itself"),
];
```

![The guard's fields in the panel](../images/workflow/panel-guard.png)

## Every type

| Godot | Here | Editor in Blender | Stored in Blender as | The game reads | Page |
|---|---|---|---|---|---|
| `@export var x: float`, `@export_range(0, 10, 0.5)` | `Field::number("X", 2.0).range(..).step(..).unit(..)` | A number field with the range, step and unit | Float | `fields.number("X")` → `f32` | [Number](field-number.md) |
| `@export var n: int` | `Field::whole("N", 3)` | A whole-number field | Integer | `fields.whole("N")` → `i32` | [Number](field-number.md#whole-numbers) |
| `@export var on: bool` | `Field::switch("On", false)` | A checkbox | Boolean | `fields.switch("On")` → `bool` | [Switch](field-switch.md) |
| `@export var s: String` | `Field::text("S", "")` | A text field | String | `fields.text("S")` → `&str` | [Text](field-text.md) |
| `@export_multiline` | `Field::multiline("S", "")` | A text field, shown on several lines | String with line breaks | `fields.text("S")` | [Text](field-text.md#several-lines) |
| `@export_enum("calm", "alert")` | `Field::choice("Mood", &["calm", "alert"], "calm")` | A dropdown | String: the chosen name | `fields.choice("Mood")` → `usize`, the index | [Choice](field-choice.md) |
| `@export_flags("red", "blue")` | `Field::flags("Team", &["red", "blue"], 0b01)` | A row of toggles | Integer: one bit a name | `fields.flags("Team")` → `u32` | [Flags](field-flags.md) |
| `@export var c: Color`, `@export_color_no_alpha` | `Field::color("Tint", Color(..))`, `Field::color_alpha(..)` | Blender's colour picker | Float array of 3 (or 4) | `fields.color("Tint")` → `Color` | [Colour](field-color.md) |
| `@export var v: Vector3`, `Vector2` | `Field::vector3("Offset", [0.0; 3])`, `vector2`, `direction` | Three (two) number fields | Float array | `fields.vector3("Offset")` → `Vec3` | [Vector](field-vector.md) |
| `@export_range(0, 180, 1, "radians_as_degrees")` | `Field::angle("Swing", 90.0)` | A field in degrees | Float, in radians | `fields.number("Swing")`, radians | [Angle](field-angle.md) |
| `@export var target: Node`, `NodePath` | `Field::object("Opens")`, `Field::objects("Round")` | An object picker | A pointer to the object (a list: names with commas) | `fields.entity("Opens")` → `Option<Entity>` | [A reference to another object](field-object.md) |
| `@export var scene: PackedScene`, `Texture2D`, `AudioStream`, `@export_file` | `Field::asset("Drops", Asset::Prop, "")` | A picker that lists only what fits | String: a name | `fields.text("Drops")` | [A reference to an asset](field-asset.md) |
| `@export var items: Array[String]` | `.list()` on a text, object or asset field | The value, with **+** and **−** | String: items with commas | `fields.list("Contents")`, `fields.entities(..)` | [Lists](field-list.md) |
| `@export_group("Patrol")`, `@export_subgroup` | `.group("Patrol")`, `.group("Patrol/Timing")` | A heading that folds | (nothing) | | below |
| The doc comment over a variable | `.about("...")` | The tooltip | (nothing) | | below |

## What every field can carry

| Note | What it does | Where it shows |
|---|---|---|
| `.about("text")` | A description | The editor's tooltip; `about` in [the list file](list-file.md) |
| `.group("Name")` | Puts the field under a heading. `"A/B"` is a heading inside a heading. Fields keep the order of `FIELDS` | A folding heading in the panel |
| `.range(min, max)` | The allowed values | The editor will not go past them; the converter warns outside them |
| `.step(0.5)` | How much one click or drag step changes | The number editor |
| `.unit(Unit::Metres)` | `Metres`, `Seconds`, `MetresPerSecond`, `Degrees`, `DegreesPerSecond`, `Percent` | "3 m/s" in the editor; a length also gets [a ring in the 3D view](addon-hints.md) |
| `.renamed_from("Old")` | The name the field had before | The converter says `'Old' is now called 'New'`; **Fix renamed** renames it |
| `.list()` | Several values instead of one | [Lists](field-list.md) |

These notes are **for the tools only**. They are compiled when the build makes
[the list file](list-file.md) and are not in the game: a field in a console build is
its name, type and default. The game does not enforce a range: `fields.number` returns
what the file says ([Checks](validation.md#what-the-game-does-with-a-wrong-value)).

## Only changed values are written

A field you have not touched is **not** a custom property of the object. The panel
shows the value that applies, greyed, with where it comes from:

![A copy of the lamp: one value its own, two from elsewhere](../images/workflow/panel-lamp-plain.png)

The pencil gives the object a value of its own, starting from the default. The arrow
(**Reset to default**) removes it. A row with a dot is the object's own value. So the
file holds only what differs, and a default changed in Rust reaches every object that
did not set its own.

## Fields of a property rule

A property that becomes a component by a rule (`app.property::<Points>("Points")`)
has no kind to declare its fields. Describe it beside the rule:

```rust
// examples/workflow/src/lib.rs
.property::<Points>("Points")
.describe(Field::whole("Points", 10).range(0.0, 1000.0).about("What the object is worth when collected"))
```

It then appears in the panel's **Add a property** menu under "The game's own", with a
whole-number editor from 0 to 1000. Without `.describe` the property is still known
by name (so it is no typing mistake), with a plain editor.

`Field::..companion_of("Points")` marks a second property that only makes sense beside
the first: the panel shows it under it, and **Remove** takes both.

## Try changing

| Change | What happens |
|---|---|
| `.range(0.0, 10.0)` → `.range(0.0, 2.0)` on `Speed`, build | The guard's `Speed` = 3 turns red in the panel, and the build warns `'Speed' is 3, outside 0 to 2`. The game still walks it at 3 |
| Rename `Speed` to `Pace` and write `.renamed_from("Speed")` | The build warns `object 'Guard': 'Speed' is now called 'Pace'` (and the same for `Nest`). Guards walk at the default, 2, until the files are fixed: **Fix renamed** in Blender does all of them at once |
| Remove `.group("Patrol")` from `Round` and `Reach` | The list file has them without a group, and the heading "Patrol" is gone. Before, the plain rows came first (`Speed`, `Mood`, `Team`, `Facing`) and the heading after them; now all six are under the kind's name in the order of `FIELDS`: `Speed`, `Round`, `Reach`, `Mood`, `Team`, `Facing` |
| Press the pencil on `Reach`, then **Reset** | The object gets `Reach` = 0.3 as a custom property, then loses it again: the file is as before |
