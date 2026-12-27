# Vector fields

Two or three numbers: an offset, a size, a direction.

Example: `Spill` of the crate and `Facing` of the guard in
[`examples/workflow`](../examples.md#workflow).

```rust
// examples/workflow/src/kinds/crate_.rs
Field::vector3("Spill", [0.0, 0.5, 0.0])
    .unit(Unit::Metres)
    .about("Where its contents land, from its middle")

// in setup:
Crate { spill: fields.vector3("Spill"), .. }          // a Vec3
```

![Spill on Crate.002: three numbers](../images/workflow/panel-vector.png)

```rust
// examples/workflow/src/kinds/guard.rs
Field::direction("Facing", [0.0, 0.0, -1.0]).about("The way it looks when it begins")

Guard { facing: fields.vector3("Facing"), .. }        // a Vec3 of length 1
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

## Which way is up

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
use [a reference to it](field-object.md). The empty can be seen and moved with the
mouse.

## Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Give `Spill` two numbers, `[0.5, 1.0]` | The build warns `object 'Crate.002': 'Spill' should be 3 numbers, and is a list of 2`. `fields.vector3` gives the default, `(0, 0.5, 0)`, and the example's two crate checks fail |
| Set `Facing` on `Nest` to 0, 1, 0 in Blender (along Blender's +Y) | The spawned guards get the game's `(0, 0, -1)` (printed from the game: `facing: spawned true, Vec3(0.0, 0.0, -1.0)`): Blender's +Y is the game's −Z. The check "a direction field: the spawned guards look the way the spawner's Facing says" fails, as it expects +X |
| Remove `Spill` from `Crate.002` | `(0, 0.5, 0)`, the default written in Rust: half a metre up. The panel shows it as "0 0 0.5 · the default of Crate" |
| Type a single number, 2, into a vector field | The converter warns that it should be 3 numbers; `fields.vector3` gives the default |

Back to [Fields and their types](fields.md)
