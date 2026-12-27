# Fields and their types

A **field** is one parameter of a kind (or of a property rule): a name, a type and a
default, declared in Rust. In Blender a field is an ordinary custom property, and the
add-on gives it an editor that fits its type.

The first part of this page is what all fields share. After it comes a part for each
type: numbers, switches, text, choices, flags, colours, vectors, angles, references to
objects and to assets, and lists. Every type is used by some kind of
[`examples/workflow`](example.md#the-workflow-example), and all code here is from it.

## Fields

These are all the fields of the guard:

From `examples/workflow/src/kinds/guard.rs`, lines 41-60:

```rust
const FIELDS: &'static [Field] = &[
    Field::number("Speed", 2.0)
        .range(0.0, 10.0)
        .step(0.5)
        .unit(Unit::MetresPerSecond)
        .renamed_from("WalkSpeed")
        .about("How fast it walks its round"),
    Field::objects("Round")
        .group("Patrol")
        .about("The objects it walks between, in order"),
    Field::number("Reach", 0.3)
        .range(0.05, 5.0)
        .unit(Unit::Metres)
        .group("Patrol")
        .about("How near a point counts as reached"),
    Field::choice("Mood", &["calm", "alert"], "calm").about("How it begins"),
    Field::flags("Team", &["red", "blue", "green"], 0b001)
        .about("Whose side it is on; the same side does not fight itself"),
    Field::direction("Facing", [0.0, 0.0, -1.0]).about("The way it looks when it begins"),
];
```

`setup` reads each by its name and its type, and gets the object's value if it has
one, or else the default:

From `examples/workflow/src/kinds/guard.rs`, lines 74-82:

```rust
Guard {
    round: fields.entities("Round"),
    next: 0,
    reached: 0,
    speed,
    team: fields.flags("Team"),
    mood: fields.choice("Mood"),
    facing: fields.vector3("Facing"),
}
```

![The guard's fields in the panel](../images/workflow/panel-guard.png)

### Every type

| Godot | Here | Editor in Blender | Stored in Blender as | The game reads | More |
|---|---|---|---|---|---|
| `@export var x: float`, `@export_range(0, 10, 0.5)` | `Field::number("X", 2.0).range(..).step(..).unit(..)` | A number field with the range, step and unit | Float | `fields.number("X")` → `f32` | [Number](#numbers) |
| `@export var n: int` | `Field::whole("N", 3)` | A whole-number field | Integer | `fields.whole("N")` → `i32` | [Number](#whole-numbers) |
| `@export var on: bool` | `Field::switch("On", false)` | A checkbox | Boolean | `fields.switch("On")` → `bool` | [Switch](#switches) |
| `@export var s: String` | `Field::text("S", "")` | A text field | String | `fields.text("S")` → `&str` | [Text](#text) |
| `@export_multiline` | `Field::multiline("S", "")` | A text field, shown on several lines | String with line breaks | `fields.text("S")` | [Text](#several-lines) |
| `@export_enum("calm", "alert")` | `Field::choice("Mood", &["calm", "alert"], "calm")` | A dropdown | String: the chosen name | `fields.choice("Mood")` → `usize`, the index | [Choice](#choices) |
| `@export_flags("red", "blue")` | `Field::flags("Team", &["red", "blue"], 0b01)` | A row of toggles | Integer: one bit a name | `fields.flags("Team")` → `u32` | [Flags](#flags) |
| `@export var c: Color`, `@export_color_no_alpha` | `Field::color("Tint", Color(..))`, `Field::color_alpha(..)` | Blender's colour picker | Float array of 3 (or 4) | `fields.color("Tint")` → `Color` | [Colour](#colours) |
| `@export var v: Vector3`, `Vector2` | `Field::vector3("Offset", [0.0; 3])`, `vector2`, `direction` | Three (two) number fields | Float array | `fields.vector3("Offset")` → `Vec3` | [Vector](#vectors) |
| `@export_range(0, 180, 1, "radians_as_degrees")` | `Field::angle("Swing", 90.0)` | A field in degrees | Float, in radians | `fields.number("Swing")`, radians | [Angle](#angles) |
| `@export var target: Node`, `NodePath` | `Field::object("Opens")`, `Field::objects("Round")` | An object picker | A pointer to the object (a list: names with commas) | `fields.entity("Opens")` → `Option<Entity>` | [A reference to another object](#a-reference-to-another-object) |
| `@export var scene: PackedScene`, `Texture2D`, `AudioStream`, `@export_file` | `Field::asset("Drops", Asset::Prop, "")` | A picker that lists only what fits | String: a name | `fields.text("Drops")` | [A reference to an asset](#a-reference-to-an-asset) |
| `@export var items: Array[String]` | `.list()` on a text, object or asset field | The value, with **+** and **−** | String: items with commas | `fields.list("Contents")`, `fields.entities(..)` | [Lists](#lists) |
| `@export_group("Patrol")`, `@export_subgroup` | `.group("Patrol")`, `.group("Patrol/Timing")` | A heading that folds | (nothing) | | [below](#what-every-field-can-carry) |
| The doc comment over a variable | `.about("...")` | The tooltip | (nothing) | | [below](#what-every-field-can-carry) |

### What every field can carry

| Note | What it does | Where it shows |
|---|---|---|
| `.about("text")` | A description | The editor's tooltip; `about` in [the list file](checks.md#the-list-file) |
| `.group("Name")` | Puts the field under a heading. `"A/B"` is a heading inside a heading. Fields keep the order of `FIELDS` | A folding heading in the panel |
| `.range(min, max)` | The allowed values | The editor will not go past them; the converter warns outside them |
| `.step(0.5)` | How much one click or drag step changes | The number editor |
| `.unit(Unit::Metres)` | `Metres`, `Seconds`, `MetresPerSecond`, `Degrees`, `DegreesPerSecond`, `Percent` | "3 m/s" in the editor; a length also gets [a ring in the 3D view](addon.md#hints-in-the-3d-view) |
| `.renamed_from("Old")` | The name the field had before | The converter says `'Old' is now called 'New'`; **Fix renamed** renames it |
| `.list()` | Several values instead of one | [Lists](#lists) |

These notes are **for the tools only**. They are compiled when the build makes
[the list file](checks.md#the-list-file) and are not in the game: a field in a console build is
its name, type and default. The game does not enforce a range: `fields.number` returns
what the file says ([Checks](checks.md#what-the-game-does-with-a-wrong-value)).

### Only changed values are written

A field you have not touched is **not** a custom property of the object. The panel
shows the value that applies, greyed, with where it comes from:

![A copy of the lamp: one value its own, two from elsewhere](../images/workflow/panel-lamp-plain.png)

The pencil gives the object a value of its own, starting from the default. The arrow
(**Reset to default**) removes it. A row with a dot is the object's own value. So the
file holds only what differs, and a default changed in Rust reaches every object that
did not set its own.

### Fields of a property rule

A property that becomes a component by a rule (`app.property::<Points>("Points")`)
has no kind to declare its fields. Describe it with `.describe`, on the same `App`:

From `examples/workflow/src/lib.rs`, lines 182-189:

```rust
.property::<Points>("Points")
// ...
.describe(
    Field::whole("Points", 10)
        .range(0.0, 1000.0)
        .about("What the object is worth when collected"),
)
```

It then appears in the panel's **Add a property** menu under "The game's own", with a
whole-number editor from 0 to 1000. Without `.describe` the property is still known
by name (so it is no typing mistake), with a plain editor.

`Field::..companion_of("Points")` marks a second property that only makes sense beside
the first: the panel shows it under it, and **Remove** takes both.

### Try changing

| Change | What happens |
|---|---|
| `.range(0.0, 10.0)` → `.range(0.0, 2.0)` on `Speed`, build | The guard's `Speed` = 3 turns red in the panel, and the build warns `'Speed' is 3, outside 0 to 2`. The game still walks it at 3 |
| Rename `Speed` to `Pace` and write `.renamed_from("Speed")` | The build warns `object 'Guard': 'Speed' is now called 'Pace'` (and the same for `Nest`). Guards walk at the default, 2, until the files are fixed: **Fix renamed** in Blender does all of them at once |
| Remove `.group("Patrol")` from `Round` and `Reach` | The list file has them without a group, and the heading "Patrol" is gone. Before, the plain rows came first (`Speed`, `Mood`, `Team`, `Facing`) and the heading after them; now all six are under the kind's name in the order of `FIELDS`: `Speed`, `Round`, `Reach`, `Mood`, `Team`, `Facing` |
| Press the pencil on `Reach`, then **Reset** | The object gets `Reach` = 0.3 as a custom property, then loses it again: the file is as before |

### Common mistakes

- **The value is always 0, off or empty**: the name in `setup` is not the name in
  `FIELDS`. A name that is neither declared nor set reads so, without a message.
- **The default was changed and an object did not follow**: that object has a value of
  its own. Press **Reset** on it.
- **A range is expected to hold in the game**: it is for the tools. Clamp in `setup`
  if the game needs it ([what the game does with a wrong value](checks.md#what-the-game-does-with-a-wrong-value)).

### Used in

Every example in which `Field` or `Fields` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `Field` at `examples/city/src/kinds/bin.rs` line 25; `Fields` at line 28 | The city's kinds declare what an object may set: a bin its weight, a car and a pedestrian how they move |
| [`playground`](../blender/playground.md#the-playground-example) | `Field` at `examples/playground/src/lib.rs` line 133 | Describes `Puff` for the add-on: a colour |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Field` at `examples/thicket/src/kinds/beetle.rs` line 48; `Fields` at line 72 | Each kind's health, speed and bite, with ranges and units, and the gate as an object to pick |
| [`workflow`](example.md#the-workflow-example) | `Field` at `examples/workflow/src/lib.rs` line 186; `Fields` at `examples/workflow/src/kinds/crate_.rs` line 37 | The four kinds use every type of field between them; `Points` is described for a property rule |

## Numbers

A number with a decimal point (`f32`), or a whole number.

The example has `Speed` and `Reach` of the guard, `Brightness` of the lamp and `Weight`
of the crate.

From `examples/workflow/src/kinds/lamp.rs`, lines 38-41:

```rust
Field::number("Brightness", 1.0)
    .range(0.0, 4.0)
    .step(0.1)
    .about("How strongly it shines: 4 is full"),
```

From `examples/workflow/src/kinds/guard.rs`, lines 42-47:

```rust
Field::number("Speed", 2.0)
    .range(0.0, 10.0)
    .step(0.5)
    .unit(Unit::MetresPerSecond)
    .renamed_from("WalkSpeed")
    .about("How fast it walks its round"),
```

`setup` reads each by name, as an `f32`:

From `examples/workflow/src/kinds/lamp.rs`, line 50:

```rust
brightness: fields.number("Brightness"),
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

### Units

| `Unit::` | Shown as | Stored as |
|---|---|---|
| `Metres` | `2 m` (Blender's length unit) | metres |
| `Seconds` | `500 ms`, `2 s` (Blender's time unit) | seconds |
| `MetresPerSecond` | `3 m/s` | metres a second |
| `Degrees`, `DegreesPerSecond` | `60°` | **radians**: see [Angle](#angles) |
| `Percent` | a slider, 0 % to 100 % | 0 to 1 |

A field in metres is also drawn as [a ring in the 3D view](addon.md#hints-in-the-3d-view).

### Whole numbers

From `examples/workflow/src/lib.rs`, lines 186-188:

```rust
Field::whole("Points", 10)
    .range(0.0, 1000.0)
    .about("What the object is worth when collected"),
```

In a kind it is read with `fields.whole("Points")`, an `i32`.

Stored as an Integer custom property; the editor has no decimals. The converter warns
if the file has 2.5 where a whole number belongs. In the example: `Points` on
`Crate.002`, and the spawner's `SpawnCount`.

![Points and Weight on the crates](../images/workflow/panel-crates.png)

### Try changing

| Change | What happens |
|---|---|
| In Blender, type 9 into the lamp's `Brightness` (range 0 to 4) by way of the Custom Properties panel | The row turns red: `'Brightness' is 9, outside 0 to 4`. The build warns the same. The game uses 9: `Lamp.Far` in the example's second level checks it |
| Type the text `heavy` into `Weight` | Red: `'Weight' should be a number, and is the text 'heavy'`. In the game `fields.number("Weight")` is the default, 10 (`Crate.Odd` in the example) |
| `Field::number("Weight", 10.0)` → `25.0` | `Crate.001` (nothing set) weighs 25; `Crate.002` keeps its 40 |

## Switches

On or off.

The example has `Open` of the door and `Lit` of the lamp.

From `examples/workflow/src/kinds/door.rs`, line 31:

```rust
Field::switch("Open", false).about("Whether it stands open"),
```

From `examples/workflow/src/kinds/door.rs`, line 42:

```rust
open: fields.switch("Open"),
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

### A property that is a switch by being there

Some of the engine's own properties are **markers** in the panel: `NoFog`,
`ColliderMarker`. They have no value to choose: the panel shows such a property as "on"
with **Remove**, not as a checkbox. (Typed by hand with an unticked box, 0 or `off`, the
engine takes them as not there: [Switches](../blender-properties.md#switches-on-and-off).)
`Field::marker("Frozen")` declares one for a rule of the game's own. Read it with
`fields.is_set("Frozen")`, which asks only whether the property is there, whatever its
value.

### Try changing

| Change | What happens |
|---|---|
| Untick `Open` on the door | `door.open` is false: `swing` leaves it shut. The example's check on the door fails, since it expects it open |
| **Reset** `Open` | The property is removed; the kind's default (`false`) applies. The same game, a smaller file |
| `Field::switch("Lit", true)` → `false` | Every lamp that does not set `Lit` starts dark: its head is painted `Color(40, 40, 45)` |

## Text

One line of text, or several. The example has `Sign` of the door (several lines) and
`Contents` of the crate (a list: [Lists](#lists)). One line is
`Field::text("Title", "")`, read with `fields.text("Title")`, a `&str`.

| | |
|---|---|
| Godot | `@export var title := ""` |
| Editor | A text field |
| Stored in Blender | A String custom property |
| In the glTF and scene files | The text |
| Read with | `fields.text("Title")`, which borrows from the object's `Properties`: copy it (`.into()`) to keep it in a component |

### Several lines

From `examples/workflow/src/kinds/door.rs`, line 35:

```rust
Field::multiline("Sign", "").about("The words on it"),
```

![The door's sign on two lines](../images/workflow/panel-door.png)

Blender's text field shows one line; the panel shows the lines under it (up to six).
Line breaks survive the export: the add-on's test writes `"Keep out\nBy order"` and
finds those bytes in the `.scn`. To type a break in Blender, paste text that has one,
or write the sign in the Text editor and copy it.

### Text is not a place for numbers

A game on a console should not parse text every frame. Read a text field once in
`setup` and keep what it means in the component (an index, an `Entity`, a `Color`).
For a fixed set of words use [a choice](#choices); for the name of a file or
another object use [a reference](#a-reference-to-an-asset), which the tools can check.

### Try changing

| Change | What happens |
|---|---|
| Put a number, 5, into the door's `Sign` | The build warns `object 'Door': 'Sign' should be text, and is 5`, and keeps the number. `fields.text("Sign")` gives the default, `""`; `fields.is_set("Sign")` is true, since the object has the property |
| Leave `Sign` empty (press **Set** and type nothing) | Blender exports the empty text and the converter keeps it: `fields.text("Sign")` is `""`, and `fields.is_set("Sign")` is true: the object *has* the property, with nothing in it |

## Choices

One of a fixed set of names.

The example has `Mood` of the guard.

From `examples/workflow/src/kinds/guard.rs`, line 56:

```rust
Field::choice("Mood", &["calm", "alert"], "calm").about("How it begins"),
```

From `examples/workflow/src/kinds/guard.rs`, line 80:

```rust
mood: fields.choice("Mood"),
```

`mood` is a `usize`: 0 for "calm", 1 for "alert".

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

To have an enum of the game's own in place of the number, pick from an array in the
same order: `[Mood::Calm, Mood::Alert][fields.choice("Mood")]`.

### Try changing

| Change | What happens |
|---|---|
| Add `"asleep"` to the end of the list in Rust | The dropdown has three entries after the next build. Old files mean what they meant |
| Swap the list to `&["alert", "calm"]` | Files still say `alert` or `calm`; `fields.choice` now returns 0 for `alert`. Code that used the index directly (`if mood == 1`) is now wrong, which is why the snippet above maps it to an enum by the same list |
| Type `angry` into `Mood` by hand | Red in the panel and a build warning: `'Mood' is 'angry', which is not one of calm, alert`. The game uses `calm`: `mood: 0` |

## Flags

Any number of a fixed set of names at once.

The example has `Team` of the guard.

From `examples/workflow/src/kinds/guard.rs`, lines 57-58:

```rust
Field::flags("Team", &["red", "blue", "green"], 0b001)
    .about("Whose side it is on; the same side does not fight itself"),
```

From `examples/workflow/src/kinds/guard.rs`, line 79:

```rust
team: fields.flags("Team"),
```

`team` is a `u32`: bit 0 is red, bit 1 blue, bit 2 green. `team & 0b010 != 0` asks
whether it is on the blue side.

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

### Try changing

| Change | What happens |
|---|---|
| Click `blue` on the guard | `Team` goes from 5 to 7. The add-on's test does this from 1: the bit for `green` turns 1 into 5 |
| Select three guards and click `red` | All three get the active one's new value: the click sets the same number on every selected object, it does not flip each one's own bit |
| Type 9 into `Team` by hand (three names: bits up to 7) | The build warns `'Team' is 9, which has bits beyond its 3 names`. The game gets 9 as it is |
| Insert a name at the front of the list in Rust | Every stored number now means other names. Add new names **at the end** |

## Colours

A colour, without or with how solid it is. The example has `Tint` and `Glow` of the
lamp.

From `examples/workflow/src/kinds/lamp.rs`, line 42:

```rust
Field::color("Tint", Color(255, 255, 255)).about("The colour of its light"),
```

From `examples/workflow/src/kinds/lamp.rs`, line 51:

```rust
tint: fields.color("Tint"),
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

### A colour with alpha

How solid the colour is, as a fourth number:

From `examples/workflow/src/kinds/lamp.rs`, lines 44-45:

```rust
Field::color_alpha("Glow", Color(255, 240, 200), 128)
    .about("The haze round it: a colour, and how solid it is"),
```

From `examples/workflow/src/kinds/lamp.rs`, line 53:

```rust
glow: fields.color_alpha("Glow"),
```

`glow` is a `(Color, u8)`: the colour, and 0 (nothing of it) to 255 (solid).

![Glow on Lamp.C: a colour with an alpha slider](../images/workflow/panel-color-alpha.png)

| | |
|---|---|
| Godot | `@export var glow: Color` |
| Editor | Blender's colour picker with an **A** slider |
| Stored in Blender | A Float Array of 4, each 0 to 1 |
| In the glTF file | `"Glow": [0.2, 0.6, 1.0, 0.2]` |
| In the scene file | The text `0.2 0.6 1 0.2` |
| Read with | `fields.color_alpha("Glow")` → `(Color(51, 153, 255), 51)` |

The example checks both ends: `Lamp.C` sets `Glow` and has
`(Color(51, 153, 255), 51)`; `Lamp.A` does not and has the default,
`(Color(255, 240, 200), 128)`.

`fields.color` on a four-number value drops the alpha; `fields.color_alpha` on a
three-number value gives 255.

Outside a kind, any `Value` reads the same way: `value.color()`,
`value.color_alpha()`.

### A game-wide colour

From `examples/workflow/src/lib.rs`, lines 177-178:

```rust
// A lamp that says nothing shines warm, not white.
.property_default("Tint", "1 0.902 0.706")
```

The field's declared default is white, but this game overrides it for every object.
The panel shows it: "1 0.902 0.706 · the game's setting". See
[where a value comes from](copies-and-rules.md#where-a-value-comes-from).

### Try changing

| Change | What happens |
|---|---|
| Pick another colour on `Lamp.B` | Only that lamp's head changes. `Lamp.A` stays warm |
| Delete the `.property_default("Tint", ..)` line | `Lamp.A` and `Lamp.C` are white (the field's default). `Lamp.B` keeps its orange. The check "the copy that sets Brightness and Tint..." fails on its second half, which expects warm |
| Press **Reset** on `Lamp.B`'s `Tint` (remove the property) | `Lamp.B` has the game's warm tint, `Color(255, 230, 180)`, like the others, and keeps its `Brightness` of 3.5. The check "the copy that sets Brightness and Tint on its marker has them" fails, as it expects orange |
| Give `Glow` on `Lamp.C` three numbers, `[0.2, 0.6, 1.0]` | No warning: a colour with alpha may leave the alpha out, and it is then 255, fully solid. The check "a colour with alpha arrived as four parts" fails, as it expects 51 |

## Vectors

Two or three numbers: an offset, a size, a direction.

The example has `Spill` of the crate and `Facing` of the guard.

From `examples/workflow/src/kinds/crate_.rs`, lines 31-33:

```rust
Field::vector3("Spill", [0.0, 0.5, 0.0])
    .unit(Unit::Metres)
    .about("Where its contents land, from its middle"),
```

From `examples/workflow/src/kinds/crate_.rs`, line 41:

```rust
spill: fields.vector3("Spill"),
```

`spill` is a `Vec3`.

![Spill on Crate.002: three numbers](../images/workflow/panel-vector.png)

A **direction** is a vector of length 1, with an editor of its own:

From `examples/workflow/src/kinds/guard.rs`, line 59:

```rust
Field::direction("Facing", [0.0, 0.0, -1.0]).about("The way it looks when it begins"),
```

![Facing on the spawner Nest: Blender's direction ball](../images/workflow/panel-direction.png)

A field of two numbers is `Field::vector2("Size", [1.0, 1.0])`, read with
`fields.vector2("Size")` (a `Vec2`).

| | |
|---|---|
| Godot | `@export var offset: Vector3`, `Vector2` |
| Editor | Two or three number fields in a row. A `direction` gets Blender's direction ball |
| Stored in Blender | A Float Array of 2 or 3 |
| In the glTF file | `"Spill": [0.5, 0.0, 1.0]`, as typed in Blender |
| In the scene file | The text `0.5 1 0`: turned to the game's axes (see below) |
| Read with | `fields.vector3`, `fields.vector2`; outside a kind `value.vector3()`, `value.numbers::<3>()` |

### Which way is up

Blender has Z up; the game has Y up. For a `vector3` and a `direction` **the converter
turns the three numbers**, the same way the exporter turns an object's place:

| | x | y | z |
|---|---|---|---|
| In Blender, as you type it | 0.5 | 0 | 1 (up) |
| In the game, as `fields.vector3` gives it | 0.5 | 1 (up) | 0 |

So in Blender a vector means what it looks like there: `Spill` = 0.5, 0, 1 is half a
metre along X and one metre **up**. In Rust everything is in the game's axes: the
default (`[0.0, 0.5, 0.0]` is half a metre up) and the value read. The panel shows an
unset field's default turned to Blender's axes, so the two agree: `Facing` not set
reads "0 1 0 · the default of Guard", which is the game's `[0, 0, -1]`.

The example's check: `Crate.002` has `Spill` = `[0.5, 0.0, 1.0]` in the file and
`Vec3::new(0.5, 1.0, 0.0)` in the game; the spawner's `Facing` = `[1.0, 0.0, 0.0]`
makes its guards look along the game's +X.

Two cases are **not** turned, because the converter cannot know they are vectors:

- a `vector2` (two numbers have no up);
- three numbers on a property the list file does not know as a `vector3` or
  `direction` (a property nobody described, or a build without
  `assets/properties.json`).

If a value is really a place in the level, do not use a vector: put an empty there and
use [a reference to it](#a-reference-to-another-object). The empty can be seen and moved with the
mouse.

### Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Give `Spill` two numbers, `[0.5, 1.0]` | The build warns `object 'Crate.002': 'Spill' should be 3 numbers, and is a list of 2`. `fields.vector3` gives the default, `(0, 0.5, 0)`, and the example's two crate checks fail |
| Set `Facing` on `Nest` to 0, 1, 0 in Blender (along Blender's +Y) | The spawned guards get the game's `(0, 0, -1)` (printed from the game: `facing: spawned true, Vec3(0.0, 0.0, -1.0)`): Blender's +Y is the game's −Z. The check "a direction field: the spawned guards look the way the spawner's Facing says" fails, as it expects +X |
| Remove `Spill` from `Crate.002` | `(0, 0.5, 0)`, the default written in Rust: half a metre up. The panel shows it as "0 0 0.5 · the default of Crate" |
| Type a single number, 2, into a vector field | The converter warns that it should be 3 numbers; `fields.vector3` gives the default |

## Angles

A turn: degrees for people, radians for the game. The example has `Swing` of the door.

From `examples/workflow/src/kinds/door.rs`, lines 32-34:

```rust
Field::angle("Swing", 90.0)
    .range(0.0, 180.0)
    .about("How far it swings when open"),
```

From `examples/workflow/src/kinds/door.rs`, line 43:

```rust
swing: fields.number("Swing"),
```

`swing` is in radians, 1.5708 for 90°, ready to turn the door with:

From `examples/workflow/src/kinds/door.rs`, line 74:

```rust
at.rotation = Quat::from_rotation_y(door.turned);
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

### Typing it by hand

Without the add-on, a Float custom property has no subtype and shows radians. Either
type 1.0472 for 60°, or set the property's subtype to Angle (the gear beside it in
Custom Properties → Subtype). The converter checks the range in degrees either way:
it turns the stored radians back before comparing.

### Try changing

| Change | What happens |
|---|---|
| Set `Swing` to 60° in the panel | `door.swing` is 1.0472. The example checks `(door.swing - 60f32.to_radians()).abs() < 1e-4`, and that the door has turned that far after six seconds |
| Type 200° | Red, and the build warns `'Swing' is 200, outside 0 to 180`. The door swings 200° anyway: `swing: 3.4906585` |
| Change the default to `Field::angle("Swing", 45.0)` | Doors without their own `Swing` open half as far |

## A reference to another object

A field that names another object of the same scene. In the game it is that object's
`Entity`.

The example has `Opens` of the door (one object) and `Round` of the guard (several).

From `examples/workflow/src/kinds/door.rs`, line 30:

```rust
Field::object("Opens").about("What the door leads to: another object of the level"),
```

From `examples/workflow/src/kinds/door.rs`, line 41:

```rust
opens: fields.entity("Opens"),
```

`opens` is an `Option<Entity>`: `None` when the field is empty or names nothing.

From `examples/workflow/src/kinds/guard.rs`, lines 48-50:

```rust
Field::objects("Round")
    .group("Patrol")
    .about("The objects it walks between, in order"),
```

From `examples/workflow/src/kinds/guard.rs`, line 75:

```rust
round: fields.entities("Round"),
```

`round` is a `Vec<Entity>`, in the order the objects were picked.

![Opens: Lamp.B, picked from the scene's objects](../images/workflow/panel-door.png)

| | |
|---|---|
| Godot | `@export var opens: Node3D`, `@export var round: Array[Node3D]` |
| Editor | A picker that lists the scene's other objects; a list has **+** and **−** |
| Stored in Blender | One object: a **pointer** to it (a custom property of the type Object), so renaming the object does not break the reference. A list: the names, with commas |
| In the glTF file | `"Opens": {"name": "Lamp.B", "type": "Object"}`; the converter keeps the name |
| In the scene file | The text `Lamp.B`; a list `Post.A, Post.B, Post.C` |
| Read with | `fields.entity("Opens")`, `fields.entities("Round")` |

### A mesh object

`Field::mesh` is a reference whose picker offers only mesh objects: for a field that
means "this part of the model".

From `examples/workflow/src/kinds/crate_.rs`, line 34:

```rust
Field::mesh("Lid").about("The mesh object that is its lid"),
```

From `examples/workflow/src/kinds/crate_.rs`, line 42:

```rust
lid: fields.entity("Lid"),
```

`lid` is an `Option<Entity>`: the entity with the `Mesh3d`.

![Lid on Crate.002: picked from the scene's mesh objects](../images/workflow/panel-mesh.png)

In the yard `Crate.002` has a child `Crate.002.Lid` and names it. The example checks
that `crate.lid` is that child's entity and that it carries a `Mesh3d`. Stored, kept
and read exactly as `Field::object`.

### Lines in the 3D view

In the 3D view the add-on draws a line from the object to each object it names:

![Lines from the guard to its round and from the door to the lamp](../images/workflow/view-hints.png)

### When the entity is known

A scene's objects are spawned one after another, so when the door is spawned the lamp
may not exist yet. The engine therefore builds kinds only **after every object of the
scene exists** ([the order](kinds.md#the-order-things-happen-in)): in `setup`, `fields.entity` already finds any
object of the same scene, earlier or later in the file.

A name is looked up among the objects of the same scene. An object of a level can
name another object of that level, not something inside a prop. Naming a copy's
marker (`Lamp.B` is one) gives the marker's entity; the prop's root is its child.

### Outside a kind

A property that is no kind's field can name an object too. The component is a struct
round the entity, and the rule is one line. The engine's own tests have both forms:

From `crates/bevy_ps2/src/properties.rs`, lines 1090-1091:

```rust
.property_object("Opens", Opens)
.property_objects("Visits", Visits)
```

The second argument makes the component: `Opens` is a struct with one `Entity` in it,
`Visits` one with a `Vec<Entity>`.

The component is inserted at the same moment: after the scene's objects all exist,
before kinds are built.

### Try changing

| Change | What happens |
|---|---|
| Rename `Lamp.B` in Blender | `Opens` follows: it is a pointer. The add-on's test renames the object and reads the new name from the property |
| Set `Opens` to `Lamp.Z`, which does not exist, by typing | The build warns: `object 'Door': 'Opens' names 'Lamp.Z', and there is no object called that in this file`. `door.opens` is `None` |
| Remove `Post.B` from the guard's `Round` | It walks between two points. `guard.round.len()` is 2 and the example's check for three fails |
| Set `Lid` to `Crate.009`, which does not exist | The build warns `object 'Crate.002': 'Lid' names 'Crate.009', and there is no object called that in this file`; the game prints `Lid: there is no object called 'Crate.009'` and `crate.lid` is `None` |
| Set `Lid` to `Nest` (an empty, not a mesh) by typing | Nothing warns: the picker only offers meshes, but the stored name is a name like any other. `crate.lid` is `Nest`'s entity, which has no `Mesh3d`; the example's check for that fails |
| Rename `Post.A` (a member of a **list**) | The list holds names, not pointers: `Round` still says `Post.A`, and the build warns that there is no such object. Pick it again |

## A reference to an asset

A field that names something the game loads: a prop, a character, a level, a picture,
a sound, an animation, a spawn point, or a kind.

The example has `Leads` of the door, which names a level. The engine's own `Spawner` (on `Nest`, a kind) and `PropSpawn` (on the
lamps' markers, a prop) are asset fields too.

From `examples/workflow/src/kinds/door.rs`, line 36:

```rust
Field::asset("Leads", Asset::Level, "").about("The level behind it"),
```

From `examples/workflow/src/kinds/door.rs`, line 45:

```rust
leads: String::from(fields.text("Leads")),
```

The component keeps the name. When the door is used, the game would hand it on:
`levels.switch_to(&door.leads)`. (The yard's door stays where it is.)

![Leads on the door: a picker of the game's levels](../images/workflow/panel-asset.png)

The example checks that the door of the yard has `leads == "Wrong"`: the name of its
second level, as picked.

Every asset field is written the same way, with another word after `Asset::`:
`Field::asset("Drops", Asset::Prop, "")` is the name of a `PROP_` collection,
`Field::asset("Cry", Asset::Sound, "")` a sound file, and `fields.text("Drops")` reads
it.

![Spawner: a picker of the game's kinds](../images/workflow/panel-spawner.png)

Every asset field is **stored as text**: a name. What differs is what the panel's
picker offers and what **Check scene** looks for.

| `Asset::` | The picker lists | The stored text | Load it with |
|---|---|---|---|
| `Prop` | `PROP_` collections of the .blend, and `PROP_*.glb` in `assets/props/` | `Lamp` (without `PROP_`) | `Model::prop(name)` |
| `Character` | `CH_` collections and files | `Guard` | `Model::character(name)` |
| `Scene` | Both, with their prefix | `PROP_Lamp`, `CH_Guard` | `Model::collection(name)` (an `Option`) |
| `Level` | `LVL_` collections and files | `Yard` | `levels.switch_to(name)` |
| `Texture` | Pictures in the game's assets folder | `ui/heart` (the path inside `assets/`, without its ending) | the game's own loading: [Assets and file names](../assets.md) |
| `Sound` | `.wav` files | `sounds/step` | [Sound and music](../audio.md) |
| `Music` | `.mp3`, `.ogg`, `.flac`, `.m4a`, `.wav` files | `music/yard` | [Sound and music](../audio.md) |
| `Animation` | The names of all NLA tracks in the .blend | `Wave` | the character's `AnimationPlayer` |
| `SpawnPoint` | The spawn points of the scene | `north gate` | `scenes.spawn_point(level, name)` |
| `Kind` | The game's kinds, from the list file | `Guard` | `commands.spawn_kind(name, ..)`, a `Spawner` |

A text name costs nothing until the game loads it, and loading is the game's choice:
a field only carries the name.

A reference to a **mesh object** of the same scene is `Field::mesh("Shape")`: like
[`Field::object`](#a-reference-to-another-object), with a picker that lists only meshes.

**Materials** are not offered. A material has no name on the game's side: what a
material sets (texture, both sides, see-through, baked light) is read from the
material itself at export. The panel's "Material" section shows those settings, with
where Blender sets each.

### What is checked

| Asset | Converter | **Check scene** in Blender |
|---|---|---|
| `Kind` | **An error** (a warning with `unknown_kind = "warn"`): the list file names every kind | The same, red |
| Prop, character, level | Not checked: the converter sees one file at a time | A warning if neither the .blend nor the assets folder has it |
| Texture, sound, music | Not checked | A warning if the assets folder has no such file |
| Animation, spawn point | Not checked | A warning if the .blend has none by that name |

### Try changing

| Change | What happens |
|---|---|
| Set `Spawner` to `Gard` by hand | Red in the panel with "did you mean 'Guard'?". The build stops: `'Spawner' is 'Gard', and the game has no kind called that`. With `unknown_kind = "warn"` it goes on, with the warning `object 'Nest': 'Spawner' is 'Gard', and the game has no kind called that (did you mean 'Guard'?)`. At run time the game prints `Kind: there is no kind called 'Gard'` once and the spawner makes nothing: `spawner Some((0, 0, 0)), spawned 0`. Eight of the example's checks fail, among them the one that expects `Gost` to be the only unknown kind |
| Set `Leads` to `Wrnog` | The converter says nothing: it sees one file at a time and cannot know the game's levels. **Check scene** in Blender warns `'Leads' names the level 'Wrnog', which is not there`. In the game `door.leads` is `"Wrnog"`, and the example's check for the name fails |
| Rename the collection `PROP_Lamp` to `PROP_Lantern` | The copies in the level still say `PropSpawn` = `Lamp`, and **Check scene** lists each twice: `'PropSpawn' names the prop 'Lamp', which is not there` and `a copy of PROP_Lantern that does not say so yet: press Mark copies`. **Mark copies** (and every export) writes `PropSpawn` = `Lantern` on them. The add-on's test does exactly this |
| Write `Model::character("Gard")` in `Guard::setup` | The game prints `Model: could not load characters/CH_Gard.scn: File(Error(-1))` for every guard, placed or spawned. The guards are there and walk, without a figure, a skin or a player |

## Lists

Several values in one field.

The example has `Contents` of the crate (texts) and `Round` of the guard (objects).

From `examples/workflow/src/kinds/crate_.rs`, lines 28-30:

```rust
Field::text("Contents", "")
    .list()
    .about("What falls out when it breaks: names with commas between"),
```

From `examples/workflow/src/kinds/crate_.rs`, line 40:

```rust
contents: fields.list("Contents").map(String::from).collect(),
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

### Lists of numbers

The converter's level-of-detail settings (`LodDistances` and the rest) are lists of
numbers. Those are stored as a Float Array, and the panel edits them as rows:
[Levels of detail from the panel](addon.md#levels-of-detail-from-the-panel). They are settings for the converter
and never reach the game. A game field cannot be a list of numbers; use
[a vector](#vectors) for two to four, or several fields.

### Try changing

| Change | What happens |
|---|---|
| Press **+** on the guard's `Round` and pick `Post.A` again | `Round` is `Post.A, Post.B, Post.C, Post.A`: `fields.entities` has four entries, the first and last the same entity |
| Press **−** until the list is empty | The property is removed, not left as empty text: the default applies |
| Write `coin,key,,` by hand | `fields.list` yields `coin` and `key`: empty items are skipped |

Next: [Copies of a prop, and properties that name other things](copies-and-rules.md).
