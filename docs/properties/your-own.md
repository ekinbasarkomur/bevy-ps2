# Your own properties

Category: [Properties](README.md) › Your own properties

## What it does

Any custom property the engine does not know is yours: `Health`, `Opens`, `Waypoint`.
It arrives with its object, and the game gives it a meaning.

## Where to put it in Blender

On any **object**: Object tab → Custom Properties → New. A property on a collection, a
mesh or a material is not carried over.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](../images/blender/properties-trigger.png)

## Value and default

| | |
|---|---|
| Name | Any name the engine does not use, spelt exactly, capitals included; at most 255 bytes |
| Value | A number, an on/off switch (which arrives as 1 or 0) or text |
| Default | Not there: `properties.number("Health")` gives `None` |

## What it becomes in the game

Always: an entry of the entity's [`Properties`](../reference.md#properties) component,
read with `has`, `number` and `text`, and listed by `scenes.objects(level)` without
spawning anything ([Behaviour from custom properties](../features/custom-properties.md)).

If the game registers the name: a component of its own on every object that has the
property, made by [`FromProperty`](../reference.md#fromproperty) or by a function
([`PropertyApp`](../reference.md#propertyapp);
[Properties that become components](../features/properties-as-components.md)).

## Example

In Blender, on the object `Boss`:

```text
Points = 500
Team = red
```

In Rust:

```rust
impl FromProperty for Points {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}

app.property::<Points>("Points")
    .property_with("Team", |value, _| Some(Team(value.text()?.into())));
```

## Shown by

- [`aim-targets`](../examples/aim-targets.md): `Points` (registered with
  `.property::<Points>`) and `Team` (with `.property_with`) become components, and its
  checks see `Points(500)` and `Team("red")` on `Boss`.
- [`rally`](../examples/rally.md): `Waypoint` = a number on 66 empties; the track is built
  from them in order with `properties.number("Waypoint")`.
- [`hopper`](../examples/hopper.md): `Pickup` on each gem's empty and `Goal` on the end;
  [`gleamway`](../examples/gleamway.md) reads the same `Pickup`.
  [`gallery`](../examples/gallery.md): `Stand` says where the props are shown.
- [`bumps`](../examples/bumps.md): `Opens` = `Door` on a trigger says what it opens.

## Used in

Every example in which `.property`, `.property_with` or `Properties` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | `.property` at `examples/aim-targets/src/lib.rs` line 153; `.property_with` at line 155; `Properties` at line 70 |  |
| [`bumps`](../examples/bumps.md) | `Properties` at `examples/bumps/src/lib.rs` line 464 |  |
| [`gleamway`](../examples/gleamway.md) | `Properties` at `examples/gleamway/src/world.rs` line 395 |  |
| [`hopper`](../examples/hopper.md) | `Properties` at `examples/hopper/src/lib.rs` line 211 |  |

## Limits and messages

- Console status: reading `Properties` runs on a real PlayStation 2 (`examples/rally`);
  properties as components are built for the console, not run on one yet.
- `note: object 'X': property 'Y' is neither a number nor text, left out`: lists and
  nested tables are not carried over. An object keeps at most 255 properties.
- A game that registers nothing has none of the registering code. A rule acts when an
  entity is given its `Properties`: once per object spawned, nothing per frame.
- Register a name the engine reads itself ([`SpawnPoint`](SpawnPoint.md), ...) only to
  add a component of your own beside the engine's.
- The guide:
  [Your own properties as components](../BLENDER.md#your-own-properties-as-components).
