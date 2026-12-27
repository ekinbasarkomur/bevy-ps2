# Copies and what they may change

A prop is a saved scene. Its **root** holds the values every copy starts with. A copy
may set some of them again, for itself alone.

Example: `PROP_Lamp` and its copies `Lamp.A` and `Lamp.B` in
[`examples/workflow`](../examples.md#workflow).

## The prop

The collection `PROP_Lamp` has two objects: `Lamp` (the post) and its child
`Lamp.Head`. `Lamp` is the collection's first top-level object: its **root**. The
root says what the prop is:

![The root of PROP_Lamp: Kind = Lamp, Brightness = 2](../images/workflow/panel-lamp-root.png)

`Kind` = `Lamp` and `Brightness` = 2. Every copy of the prop is a lamp of brightness 2.

## A plain copy

`Lamp.A` is a collection instance of `PROP_Lamp` in the level
([how to place one](addon-copies.md)). It sets nothing:

![Lamp.A: every value from elsewhere](../images/workflow/panel-lamp-plain.png)

The panel shows where each value comes from: `Brightness` 2 from the root of
`PROP_Lamp`, `Tint` from the game's setting, `Lit` from the kind's default.

## A copy with values of its own

`Lamp.B` sets `Brightness` = 3.5 and a `Tint`:

![Lamp.B: Brightness and Tint its own](../images/workflow/panel-lamp-copy.png)

```rust
// what examples/workflow checks
lamp_of("Lamp.A")  // Lamp { brightness: 2.0, tint: Color(255, 230, 180), lit: true }
lamp_of("Lamp.B")  // Lamp { brightness: 3.5, tint: Color(255, 128, 64),  lit: true }
own                // Lamp.C, a level object with only Kind = Lamp:
                   // Lamp { brightness: 1.0, tint: Color(255, 230, 180), lit: true }
```

No code knows about `Lamp.B`. `Lamp::setup` reads `fields.number("Brightness")` and
gets 3.5 for that copy.

## Where a value comes from

The first of these that has the field:

| | Source | Set where | In the example |
|---|---|---|---|
| 1 | **The copy** | A custom property on the copy's object in the level | `Lamp.B`: `Brightness` = 3.5 |
| 2 | **The prop's root** | A custom property on the root object of the `PROP_` collection | `PROP_Lamp`: `Brightness` = 2 |
| 3 | **The game's setting** | `app.property_default("Tint", "1 0.902 0.706")` | A warm `Tint` for every lamp |
| 4 | **The field's default** | `Field::number("Brightness", 1.0)` | `Lamp.C`: 1.0 |

For an object that is not a copy (like `Lamp.C`), 1 is the object itself and 2 does
not exist.

`app.property_default(name, value)` takes the value as it is stored: a number, or
text (a colour is the text of its three numbers, an angle is in radians).

## Which properties of a copy count

A copy's object is also an object of the level, with properties of its own (it has
`PropSpawn`; it might have `Rotate`). A property on it is **handed to the prop** only
if the prop has it too:

- the prop's root has a property of that name, or
- it is a field of the root's kind (or, when the copy changes the root's `Kind`, of
  the kind it names).

Anything else stays the copy object's own. So `Brightness` on `Lamp.B` reaches the
lamp, and `Rotate` on `Lamp.B` turns the marker (and the lamp with it, being its
child) without the prop knowing.

A copy may even set `Kind`: the prop's objects with another kind's behaviour.

## A copy that switches something off

A property rule may make nothing of a value: `from_property` returns `None`
([Kinds](kinds.md)). If the prop's own value made a component and the copy's value
makes none, that copy has no such component: it is taken off before the copy's values
are applied.

```rust
#[derive(Component)]
struct Worth(u32);

impl FromProperty for Worth {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        let worth = value.number()?;
        (worth >= 0.0).then_some(Worth(worth as u32))     // a negative number: worth nothing
    }
}
```

| Object | `Worth` in Blender | In the game |
|---|---|---|
| The root of `PROP_Coin` | 5 | |
| The copy `Coin.A` | (not set) | `Worth(5)` |
| The copy `Coin.B` | -1 | no `Worth` at all |
| The copy `Coin.C` | 9 | `Worth(9)` |

(The engine's test `a_copy_whose_value_makes_nothing_loses_the_component` is exactly
this table.) Only components made by rules are taken off. What a kind's `setup`
inserted is the kind's business: `setup` runs once, on the merged values.

## Copies made in code, and props that arrive later

The level's own spawning is not the only way a prop gets under something. The same
rule holds in two more cases:

**A `Model` on an entity that has properties.** The entity's values that the prop's
root also has (or that are fields of the root's kind) are that copy's values:

```rust
// A lamp of the prop PROP_Lamp, brighter than the prop says.
commands.spawn((
    Transform::from_xyz(2.0, 0.0, 5.0),
    Properties::default().with("Brightness", 3.5),
    Model::prop("Lamp"),
));
```

The entity's own `Kind` stays its own: a guard with a `Model` does not turn its
figure's root into a guard.

**A prop streamed in a world of tiles** ([Large worlds](../tiles.md)). There the
marker is spawned first and its prop comes under a child of it when the player is near
(and again when a coarser or finer version takes over). Each time, the marker's values
are applied to the new root as above. Two differences from a level loaded whole, both
because the prop is not there when the marker is settled: the marker keeps the rule
components of all its properties too, and a value that names another object is not
looked up for the prop's root.

**Not this way:** putting a `PropSpawn` component on an entity yourself. `PropSpawn`
is what the loader leaves on a marker; by itself it spawns nothing, and its property
rules wait for a level to settle it. In code, use `Properties` with a `Model` as
above, or `scenes.spawn_prop` for a plain copy.

## In the game: who has what

```
Lamp.B            the copy's object: Transform, PropSpawn("Lamp"), Properties (its own)
 └─ Lamp          the prop's root: Lamp { brightness: 3.5, .. }, KindOf("Lamp"), Properties (merged)
     └─ Lamp.Head
```

The `Lamp` component is on the prop's root, not on the marker. The example checks it:
"a marker is only a place: the Lamp is on the prop's root". The root's `Properties`
hold the merged values, so `Query<(&Lamp, &Properties)>` sees `Brightness` = 3.5.

## Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Remove `Brightness` from `Lamp.B` (**Reset** in the panel) | `Lamp.B` has 2.0, the root's value; it keeps its own `Tint`. The check "the copy that sets Brightness and Tint..." fails, as it expects 3.5 |
| Set `Brightness` = 4 on the root of `PROP_Lamp` | `Lamp.A` has 4. `Lamp.B` keeps 3.5. `Lamp.C` (not a copy) keeps 1 |
| Delete `.property_default("Tint", ..)` | `Lamp.A` and `Lamp.C` turn white (the field's default); `Lamp.B` keeps its orange |
| Change `Field::number("Brightness", 1.0)` to `1.5` | Only `Lamp.C` changes: the copies get their value from the root or themselves |
| Put `Weight` = 5 on `Lamp.B` | Nothing: `Weight` is not a property of the prop nor a field of `Lamp`. It stays on the marker, and the panel lists it under "Fields of a kind this object is not" |

Next: [Placing copies of a prop](addon-copies.md) · [The order things happen in](order.md)
