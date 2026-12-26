# Properties that become components

Category: [Features](README.md) › Levels and worlds

## What it is

Say once which Blender custom property becomes which component, and the engine puts
that component on every object that has the property. Systems then find those objects
with an ordinary query, and what an object does is decided in Blender.

## Turn it on

Register a rule on the `App` with [`PropertyApp`](../reference.md#propertyapp):
`.property::<T>("Name")` or `.property_with("Name", function)`. A game that registers
nothing has none of this code: the first registration adds the one observer that does
it. It costs nothing unless used.

## Smallest example

```rust
#[derive(Component)]
struct Points(u32);

impl FromProperty for Points {
    fn from_property(value: &Value, _all: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}

App::new()
    .add_plugins(Ps2Plugin)
    .property::<Points>("Points")
    .property_with("Team", |value, _| Some(Team(value.text()?.into())))
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `property::<T>(name)` | no rules | Objects with the property `name` get a `T`, made by [`FromProperty`](../reference.md#fromproperty) |
| `property_with(name, make)` | no rules | The same with a function: for a component from another crate |
| `from_property(value, all)` | | Returns the component, or `None` to give none (a value of the wrong kind) |
| `value.number()`, `value.text()`, `value.is_on()` | | The property's value as a number, as text, as a switch |

## Blender properties

- [Your own properties](../properties/your-own.md): any name the game registers.
- [`AimTarget`](../properties/AimTarget.md) and
  [`AimHeight`](../properties/AimHeight.md): an engine component registered this way.

## Example program

- [`aim-targets`](../examples/aim-targets.md): a range made by a script as Blender
  would export it; its properties become `AimTarget` and the game's own components,
  and the checks look at what they became.

## Used in

Every example in which `PropertyApp`, `FromProperty`, `PropertyComponents` or `Value` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | `FromProperty` at `examples/aim-targets/src/lib.rs` line 69; `Value` at line 70 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The rule acts when an entity is given its `Properties`: when a scene is spawned (each
  copy of a prop too), or when the game inserts `Properties` itself.
- Each object pays a look along the list of rules when it is spawned, nothing per frame.
- The engine's own properties (`SpawnPoint`, `Rotate` and the others) work without
  registering. Register one of their names only to add a component of your own beside
  theirs.
- There is no derive: `FromProperty` is written by hand, a few lines per component.

## Guide and reference

- Guide: [From Blender to the PS2: Your own properties as components](../BLENDER.md#your-own-properties-as-components)
- Reference: [`PropertyApp`](../reference.md#propertyapp),
  [`FromProperty`](../reference.md#fromproperty),
  [`PropertyComponents`](../reference.md#propertycomponents),
  [`Properties`](../reference.md#properties), [`Value`](../reference.md#value)
- Related features: [Behaviour from custom properties](custom-properties.md),
  [Aim assist by property](aim-targets.md)
