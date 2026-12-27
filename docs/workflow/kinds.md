# Kinds

A **kind** says what an object *is*: a guard, a crate, a lamp. The game describes a
kind once, in Rust. In Blender an object says which kind it is with one custom
property, `Kind`. When the object's scene is spawned, the engine builds the kind on
its entity.

Example: [`examples/workflow`](../examples.md#workflow), `src/kinds/`.

## The smallest kind

```rust
use bevy_ps2::{Field, Fields, Kind, PropertyApp};

#[derive(Component)]
struct Crate { weight: f32 }

impl Kind for Crate {
    const NAME: &'static str = "Crate";                       // what Blender's `Kind` says
    const FIELDS: &'static [Field] = &[Field::number("Weight", 10.0)];
    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Crate { weight: fields.number("Weight") }
    }
}

App::new().add_plugins(Ps2Plugin).add_kind::<Crate>();
```

Every object with `Kind` = `Crate` now gets a `Crate` component. `Weight` is 10 unless
the object has a custom property `Weight`.

## One file a kind

The example keeps each kind in a file of its own. The file holds everything about the
kind, and `lib.rs` only lists them:

```
examples/workflow/src/
    lib.rs            the App: add_kind::<Guard>() and so on
    kinds/
        mod.rs        pub mod guard; pub use guard::Guard; ...
        guard.rs      the Guard component, its fields, setup, its system `patrol`
        crate_.rs     (`crate` is a Rust keyword, so the file has a `_`)
        lamp.rs
        door.rs
```

```rust
// examples/workflow/src/lib.rs
App::new()
    .add_plugins((Ps2Plugin, LevelFlowPlugin))
    .add_kind::<Guard>()
    .add_kind::<Crate>()
    .add_kind::<Lamp>()
    .add_kind::<Door>()
```

And a whole kind, from `examples/workflow/src/kinds/door.rs`:

```rust
#[derive(Component, Debug)]
pub struct Door {
    pub opens: Option<Entity>,   // the object it leads to
    pub open: bool,
    pub swing: f32,              // how far it swings, in radians
    pub turned: f32,             // how far it has swung
}

impl Kind for Door {
    const NAME: &'static str = "Door";
    const FIELDS: &'static [Field] = &[
        Field::object("Opens").about("What the door leads to: another object of the level"),
        Field::switch("Open", false).about("Whether it stands open"),
        Field::angle("Swing", 90.0).range(0.0, 180.0).about("How far it swings when open"),
        Field::multiline("Sign", "").about("The words on it"),
    ];

    // Once for each door, when its scene is spawned.
    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Door {
            opens: fields.entity("Opens"),
            open: fields.switch("Open"),
            swing: fields.number("Swing"),
            turned: 0.0,
        }
    }

    // Once for the game.
    fn systems(app: &mut App) {
        app.add_systems(Update, swing);
    }

    // Only for the tools: what the Blender add-on shows.
    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Swings open and leads somewhere")
            .group("Things")
            .shape(KindShape::SingleArrow, 1.0)
    }
}

/// Every door, towards open or shut, a radian a second.
fn swing(time: Res<Time>, mut doors: Query<(&mut Door, &mut Transform)>) { /* ... */ }
```

In Blender, the door is one mesh object:

![The Door in the panel](../images/workflow/panel-door.png)

## The parts of a kind

| Part | What it is | Godot's word for it |
|---|---|---|
| The type (`Door`) | A component. `setup` returns it and the engine inserts it | The script class |
| `NAME` | What `Kind` says in Blender | `class_name` |
| `FIELDS` | The kind's parameters with types and defaults: [Fields](fields.md) | `@export var` |
| `setup(entity, fields)` | Runs **once for each object**. Reads the fields, inserts more components with `entity.insert(..)`, spawns children with `entity.with_children(..)` | `_ready()` |
| `systems(app)` | Runs **once**, when the kind is added. Adds the systems that drive all objects of the kind | `_process`, `_physics_process` |
| `info()` | A description, a group, a shape and colour for Blender's empties, a collection it looks like. Compiled only for the tools | The class's icon and doc comment |

**There is no instance per object.** `Door` is data on an entity. `swing` is one
function that runs once a frame over every door:
[When code runs](systems.md) explains it.

Besides the kind's own component, the entity gets a [`KindOf`](../reference.md#kindof)
with the kind's name.

## What `setup` may do

`entity` is an `EntityCommands` for the object's entity. From `guard.rs`:

```rust
fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
    let speed = fields.number("Speed");
    entity.insert((
        Model::character("Guard"),                           // what it looks like: CH_Guard, spawned under it
        MoveIntent::default().speeds(speed, speed * 2.0, speed / 2.0),   // the engine walks it
        FaceMovement::default(),
        Reach(fields.number("Reach")),
    ));
    Guard { round: fields.entities("Round"), next: 0, reached: 0, speed, /* ... */ }
}
```

[`Model`](../reference.md#model) loads a prop or character file and spawns it as a
child: `Model::prop("Lamp")`, `Model::character("Guard")`, or
`Model::collection("CH_Guard")` (an `Option`: `None` for a name without `PROP_` or `CH_`). This is how an empty in Blender becomes a figure in
the game.

`fields` reads values: `number`, `whole`, `switch`, `text`, `choice`, `flags`, `color`,
`vector3`, `list`, `entity`, `entities`. Each returns the object's value if it has
one, otherwise the default: see [where a value comes from](overrides.md#where-a-value-comes-from).
`fields.is_set("Speed")` says whether the object set it.
`fields.properties()` gives every custom property of the object.

## The short form

For a kind too small for a type:

```rust
app.kind("Pickup", &[Field::whole("Points", 10)], |entity, fields| {
    entity.insert(Points(fields.whole("Points") as u32));
});
```

It is the same machinery. `add_kind::<T>()` is this call with `T::setup` and
`T::systems`.

## Finding them (groups)

```rust
fn count(guards: Query<&Guard>, kinds: Query<(&KindOf, &Name)>) {
    let guards = guards.iter().count();                       // one kind
    for (kind, name) in &kinds {                              // every object of any kind
        println!("{} is a {}", name, kind.0);
    }
}
```

## Kinds and property rules together

`app.property::<T>("Name")` ([Your own properties as components](../BLENDER.md#your-own-properties-as-components))
still works, and an object gets both. `Crate.002` in the example has `Kind` = `Crate`
and `Points` = 50: the kind gives it `Crate`, the rule gives it `Points(50)`.

## Another name than `Kind`

`app.kind_property("Type")` makes the engine read `Type` instead. The list file says
so, and the add-on follows.

## What kinds cost a program

On the console, where a program may take 4 MiB: the first `app.property` rule of a
game brings in about 106 KiB (the two observers, the list of rules, what settles a
copy of a prop, `Ready`), and the first kind 15 KiB on top (what builds a kind,
`KindOf`, `UnknownKind`). Measured by adding a rule, then a kind, to
[`examples/scene`](../examples.md#scene): 1948, 2054 and 2069 KiB. After that a kind
costs what its own `setup` and systems are; a field is its name, type and default. A
game with neither a rule nor a kind has none of it.
[Program size](../inside/program-size.md#2-the-fix-features-become-jobs) tells how
that was kept true.

## Try changing

Each was done on `examples/workflow`; the result is what happened.

| Change | What happens |
|---|---|
| In `lamp.rs`, `Field::number("Brightness", 1.0)` → `1.5` | `Lamp.C` (which sets nothing) has 1.5. `Lamp.A` keeps 2 (its prop's root says so), `Lamp.B` keeps 3.5 (its own). The check "a lamp of the level itself has the kind's default" fails, as it should |
| Delete `.add_kind::<Door>()` from `lib.rs` | The build warns: `object 'Door': 'Kind' is 'Door', and the game has no kind called that`. `Opens`, `Open`, `Swing` are reported as unknown. At run time the door gets an [`UnknownKind`](../reference.md#unknownkind) and stands still |
| In Blender, remove `Kind` from the object `Guard` | It is a plain empty: no `Guard`, no figure, nothing walks. The build warns nothing, since `Speed` and `Round` are still fields the game knows |
| `.kind_property("Type")` before the kinds | Every `Kind` in the files is now an unknown property: the converter says `'Kind' is not a property the game knows (did you mean 'Type'?)` for each object, and no object gets its kind until the files say `Type`. The spawner still makes guards: `Spawner` names the kind itself |
| Add a kind in Rust, build | It is in the panel's `Kind` list and in **Add → bevy-ps2** within two seconds: [the list file](list-file.md) |

Next: [When code runs](systems.md) · [Fields and their types](fields.md)
