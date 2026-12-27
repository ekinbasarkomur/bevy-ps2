# Kinds, and when their code runs

A **kind** says what an object *is*: a guard, a crate, a lamp. This page explains
kinds first, then the functions a kind brings and when each of them runs, and last the
order things happen in when a level arrives.

Every snippet here is from [`examples/workflow`](example.md#the-workflow-example)
unless the line above it says otherwise.

## Kinds

The game describes a kind once, in Rust. In Blender an object says which kind it is
with one custom property, `Kind`. When the object's scene is spawned, the engine
builds the kind on its entity.

### The smallest kind

A kind is a component with three things beside it: a name, a list of fields, and a
function that sets an object up. This is the whole of the crate:

From `examples/workflow/src/kinds/crate_.rs`, lines 22-54:

```rust
impl Kind for Crate {
    const NAME: &'static str = "Crate";
    const FIELDS: &'static [Field] = &[
        Field::number("Weight", 10.0)
            .range(0.0, 100.0)
            .about("Kilograms: how hard it is to push"),
        // ...
        Field::mesh("Lid").about("The mesh object that is its lid"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Crate {
            weight: fields.number("Weight"),
            contents: fields.list("Contents").map(String::from).collect(),
            spill: fields.vector3("Spill"),
            lid: fields.entity("Lid"),
        }
    }

    // (No systems: a crate does nothing by itself.)

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A box with a weight and something in it")
            .group("Things")
            .shape(KindShape::Cube, 0.4)
    }
}
```

and one line in `main` adds it to the game:

From `examples/workflow/src/lib.rs`, lines 172-176:

```rust
// The kinds: each brings its fields, its setup and its systems.
.add_kind::<Guard>()
.add_kind::<Crate>()
.add_kind::<Lamp>()
.add_kind::<Door>()
```

Every object with `Kind` = `Crate` now gets a `Crate` component. `Weight` is 10 unless
the object has a custom property `Weight`.

### One file a kind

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

A kind that also *does* something each frame has a system too. The door:

From `examples/workflow/src/kinds/door.rs`, lines 14-76:

```rust
#[derive(Component, Debug)]
pub struct Door {
    /// The object it leads to, if it names one.
    pub opens: Option<Entity>,
    pub open: bool,
    /// How far it swings, in radians.
    pub swing: f32,
    /// How far it has swung.
    pub turned: f32,
    /// The level behind it: a name for `levels.switch_to`, or empty.
    pub leads: String,
}

impl Kind for Door {
    const NAME: &'static str = "Door";
    const FIELDS: &'static [Field] = &[
        Field::object("Opens").about("What the door leads to: another object of the level"),
        Field::switch("Open", false).about("Whether it stands open"),
        Field::angle("Swing", 90.0)
            .range(0.0, 180.0)
            .about("How far it swings when open"),
        Field::multiline("Sign", "").about("The words on it"),
        Field::asset("Leads", Asset::Level, "").about("The level behind it"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Door {
            opens: fields.entity("Opens"),
            open: fields.switch("Open"),
            swing: fields.number("Swing"),
            turned: 0.0,
            leads: String::from(fields.text("Leads")),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, swing);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Swings open and leads somewhere")
            .group("Things")
            .shape(KindShape::SingleArrow, 1.0)
    }
}

/// Every door, towards open or shut, a radian a second.
fn swing(time: Res<Time>, mut doors: Query<(&mut Door, &mut Transform)>) {
    for (mut door, mut at) in &mut doors {
        let wanted = if door.open { door.swing } else { 0.0 };
        if door.turned == wanted {
            continue;
        }
        let step = time.delta_secs();
        door.turned = if door.turned < wanted {
            (door.turned + step).min(wanted)
        } else {
            (door.turned - step).max(wanted)
        };
        at.rotation = Quat::from_rotation_y(door.turned);
    }
}
```

- `Door` is the data every door carries: what it opens, whether it is open, how far it
  swings and how far it has swung.
- `FIELDS` is what Blender may set. `setup` runs once for each door, when its scene is
  spawned, and turns the fields into the component.
- `systems` runs once for the game. It adds `swing`, which goes over every door in
  every frame.
- `info` is only for the tools: what the Blender add-on shows.

In Blender, the door is one mesh object:

![The Door in the panel](../images/workflow/panel-door.png)

### The parts of a kind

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
[When code runs](#when-code-runs) explains it.

Besides the kind's own component, the entity gets a [`KindOf`](../reference.md#kindof)
with the kind's name.

### What `setup` may do

`entity` is an `EntityCommands` for the object's entity: `setup` may put more
components on it. The guard gets its figure and its walk that way:

From `examples/workflow/src/kinds/guard.rs`, lines 62-83:

```rust
/// Once for each guard, when its scene is spawned (or a spawner makes it).
fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
    let speed = fields.number("Speed");
    entity.insert((
        // What it looks like: the character CH_Guard, spawned under it, with
        // its bones and animations.
        Model::character("Guard"),
        // A character the engine walks: the guard only says where to.
        MoveIntent::default().speeds(speed, speed * 2.0, speed / 2.0),
        FaceMovement::default(),
        Reach(fields.number("Reach")),
    ));
    Guard {
        round: fields.entities("Round"),
        next: 0,
        reached: 0,
        speed,
        team: fields.flags("Team"),
        mood: fields.choice("Mood"),
        facing: fields.vector3("Facing"),
    }
}
```

[`Model`](../reference.md#model) loads a prop or character file and spawns it as a
child: `Model::prop("Lamp")`, `Model::character("Guard")`, or
`Model::collection("CH_Guard")` (an `Option`: `None` for a name without `PROP_` or
`CH_`). This is how an empty in Blender becomes a figure in the game.

`fields` reads values: `number`, `whole`, `switch`, `text`, `choice`, `flags`, `color`,
`vector3`, `list`, `entity`, `entities`. Each returns the object's value if it has
one, otherwise the default: see [where a value comes from](copies-and-rules.md#where-a-value-comes-from).
`fields.is_set("Speed")` says whether the object set it.
`fields.properties()` gives every custom property of the object.

### The short form

For a kind too small for a type there is `app.kind(name, fields, setup)`. The engine's
own tests make their lamp so:

From `crates/bevy_ps2/src/properties.rs`, lines 1092-1101:

```rust
.kind("Lamp", LAMP, |entity, fields| {
    let tag = String::from(fields.properties().text("Tag").unwrap_or("?"));
    entity.insert(Lamp {
        brightness: fields.number("Brightness"),
        warm: fields.switch("Warm"),
    });
    entity
        .commands()
        .queue(move |world: &mut World| world.resource_mut::<Built>().0.push(tag));
})
```

It is the same machinery. `add_kind::<T>()` is this call with `T::setup` and
`T::systems`.

### Finding them (groups)

A group is a query. `Query<&Guard>` goes over every guard: `guards.iter().count()` is
how many there are. Any object of any kind also carries a `KindOf` with the kind's
name, so `Query<(&KindOf, &Name)>` goes over all of them, and `kind.0` is the text
`"Guard"`. Nothing has to be added to a list, and nothing taken off when a guard is
gone.

### Kinds and property rules together

`app.property::<T>("Name")` ([Your own properties as components](../blender-properties.md#your-own-properties))
still works, and an object gets both. `Crate.002` in the example has `Kind` = `Crate`
and `Points` = 50: the kind gives it `Crate`, the rule gives it `Points(50)`.

### Another name than `Kind`

`app.kind_property("Type")` makes the engine read `Type` instead. The list file says
so, and the add-on follows.

### Try changing

Each was done on `examples/workflow`; the result is what happened.

| Change | What happens |
|---|---|
| In `lamp.rs`, `Field::number("Brightness", 1.0)` → `1.5` | `Lamp.C` (which sets nothing) has 1.5. `Lamp.A` keeps 2 (its prop's root says so), `Lamp.B` keeps 3.5 (its own). The check "a lamp of the level itself has the kind's default" fails, as it should |
| Delete `.add_kind::<Door>()` from `lib.rs` | The build warns: `object 'Door': 'Kind' is 'Door', and the game has no kind called that`. `Opens`, `Open`, `Swing` are reported as unknown. At run time the door gets an [`UnknownKind`](../reference.md#unknownkind) and stands still |
| In Blender, remove `Kind` from the object `Guard` | It is a plain empty: no `Guard`, no figure, nothing walks. The build warns nothing, since `Speed` and `Round` are still fields the game knows |
| `.kind_property("Type")` before the kinds | Every `Kind` in the files is now an unknown property: the converter says `'Kind' is not a property the game knows (did you mean 'Type'?)` for each object, and no object gets its kind until the files say `Type`. The spawner still makes guards: `Spawner` names the kind itself |
| Add a kind in Rust, build | It is in the panel's `Kind` list and in **Add → bevy-ps2** within two seconds: [the list file](checks.md#the-list-file) |

### Common mistakes

- **The object stands there and does nothing**: its `Kind` is misspelt, or the kind was
  never added with `add_kind`. The build says which, and in the game the entity has an
  [`UnknownKind`](../reference.md#unknownkind) ([Checks](checks.md#checks)).
- **`setup` looks for another entity's component**: it may not exist yet. Take the
  other object's entity from a field (`fields.entity("Opens")`) and read its
  components in a system.
- **A guard is looked for in `Startup`**: the level has not been loaded then. Read
  `LevelLoaded` ([When a whole scene is ready](#when-a-whole-scene-is-ready)).
- **A field is read by a name that is not in `FIELDS`**: declare it there, or it has no
  default and the tools do not know it.

### Used in

Every example in which `.add_kind`, `KindOf` or `"Kind"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `.add_kind` at `examples/city/src/lib.rs` line 156; `"Kind"` in `examples/city/assets/levels/LVL_City_0x0.glb` | Seven kinds, one file each: what stands and moves in a city of tiles is set up as each tile arrives |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `.add_kind` at `examples/thicket/src/lib.rs` line 112; `KindOf` at line 399; `"Kind"` at `examples/thicket/make-assets.py` line 201 | Seven kinds, a file each; `arrive` counts what stood in the garden by `KindOf` |
| [`workflow`](example.md#the-workflow-example) | `.add_kind` at `examples/workflow/src/lib.rs` line 173; `KindOf` at line 328; `"Kind"` at `examples/workflow/make-assets.py` line 167 | The four kinds of this page; the checks count the objects of any kind by `KindOf` |

### What kinds cost a program

On the console, where a program may take 4 MiB: the first `app.property` rule of a game
brings in about 106 KiB (the two observers, the list of rules, what settles a copy of a
prop, `Ready`), and the first kind 15 KiB on top (what builds a kind, `KindOf`,
`UnknownKind`). Measured by adding a rule, then a kind, to
[`examples/scene`](../examples/scene.md): 1948, 2054 and 2069 KiB. After
that a kind costs what its own `setup` and systems are; a field is its name, type and
default. A game with neither a rule nor a kind has none of it.
[Program size](../inside/program-size.md#2-the-fix-features-become-jobs) tells how that
was kept true.

## When code runs

Godot calls functions on each node: `_ready`, `_process`, `_enter_tree`. Bevy has no
functions on objects. It has **systems**: plain functions the game adds to a
**schedule**, and the schedule says when they run. A system asks for the entities it
wants with a **query** and goes over all of them.

This is the short tour for someone writing a kind. The full account, one page a
question, each with a measured example, is the chapter
[How a game runs](../lifecycle/README.md): startup, update and its order, states,
pausing, messages, commands, the fixed frame, levels.

### Where each Godot callback went

| In Godot | Here | Runs |
|---|---|---|
| `_ready()` of a script | `Kind::setup` | Once for each object, when its scene is spawned |
| `_ready()` of the level's root | A system reading the `Ready` or `LevelLoaded` message | Once for each scene, after everything in it is set up |
| `_process(delta)` | A system in `Update` with `Query<&mut Guard>` | Once a frame, over all guards |
| `_physics_process(delta)` | A system in `FixedUpdate` | At a fixed rate, whatever the frame rate |
| An autoload's `_ready()` | A system in `Startup` | Once, when the game starts |
| `_enter_tree()` / `_exit_tree()` of a screen | `OnEnter(State)` / `OnExit(State)` | Once, when the game's state changes |
| "only while playing" | `.run_if(in_state(Screen::Playing))` | Every frame that state is current |
| `queue_free()` in `_process` | `commands.entity(e).despawn()` | Takes effect at the end of the system |
| A signal | A message: `MessageWriter<T>`, `MessageReader<T>` | Read by any system the same or the next frame |
| `tree_exiting`, cleanup | A `RemovedComponents<Guard>` reader, or `LevelUnloaded` | The frame after it happened |

### Startup: once, when the game starts

From `examples/workflow/src/lib.rs`, lines 208-228:

```rust
fn setup(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(0.0, 11.0, 13.0).looking_at(Vec3::new(0.0, 0.0, -1.0), Vec3::Y),
    ));
    // The guards' figure is read now, not when the first guard appears.
    if let Err(error) = scenes.load("characters/CH_Guard.scn", &mut display, &mut meshes) {
        println!("CH_Guard: {error:?}");
    }
    levels.switch_to("Yard");
}
```

`Startup` systems run once, before the first frame. Nothing from Blender exists yet:
`switch_to` only asks for the level, which arrives some frames later. Do not look for
a guard here.

### Setup of one object: the kind's `setup`

From `examples/workflow/src/kinds/lamp.rs`, lines 48-55:

```rust
fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
    Lamp {
        brightness: fields.number("Brightness"),
        tint: fields.color("Tint"),
        lit: fields.switch("Lit"),
        glow: fields.color_alpha("Glow"),
    }
}
```

This is the nearest thing to `_ready()`. It runs once for each lamp, when the lamp's
scene is spawned, and again for a lamp spawned later. It cannot read other entities'
components (they may not exist yet): it gets the object's fields, and may insert
components and children. [The order things happen in](#the-order-things-happen-in) has the exact order
inside a scene, and
[Setup and teardown of one object](../lifecycle/objects.md#when-setup-runs) shows where
in the frame it falls, measured: before `Update` of the frame the level arrives in.

### Every frame: a system over all of a kind

From `examples/workflow/src/kinds/guard.rs`, lines 104-123:

```rust
/// Every frame, for every guard there is: towards the next point of its round.
fn patrol(
    mut guards: Query<(&mut Guard, &mut MoveIntent, &Reach, &Transform)>,
    points: Query<&Transform>,
) {
    for (mut guard, mut intent, reach, at) in &mut guards {
        let Some(point) = guard
            .round
            .get(guard.next)
            .and_then(|&to| points.get(to).ok())
        else {
            intent.stop();
            continue;
        };
        if intent.head_for(at.translation, point.translation) < reach.0 {
            guard.next = (guard.next + 1) % guard.round.len();
            guard.reached += 1;
        }
    }
}
```

The kind adds it, with two more systems of the guard, in the order they run:

From `examples/workflow/src/kinds/guard.rs`, lines 85-88:

```rust
/// Once for the game.
fn systems(app: &mut App) {
    app.add_systems(Update, (face, patrol, animate).chain());
}
```

This is `_process`, turned inside out. Godot calls `_process` on each guard. Here
`patrol` runs **once a frame** and the `for` loop visits each guard. With no guards
in the level the loop runs zero times. A guard spawned later is in the loop from the
next frame; nothing has to register it.

The time of a frame is `Res<Time>`: `time.delta_secs()` is Godot's `delta`.

### Only when something changed

From `examples/workflow/src/kinds/lamp.rs`, lines 71-89:

```rust
/// Every lamp that is new or has changed: its head (the child called `….Head`), or the
/// lamp's own mesh if it has one, in the colour it shines in.
fn shine(
    lamps: Query<(Entity, &Lamp, Option<&Children>), Changed<Lamp>>,
    mut meshes: Query<(&mut Mesh3d, &Name)>,
) {
    for (entity, lamp, children) in &lamps {
        if let Ok((mut mesh, _)) = meshes.get_mut(entity) {
            mesh.color = lamp.shown();
        }
        for child in children.into_iter().flatten() {
            if let Ok((mut mesh, name)) = meshes.get_mut(*child)
                && name.as_str().ends_with("Head")
            {
                mesh.color = lamp.shown();
            }
        }
    }
}
```

`Changed<Lamp>` leaves only the lamps whose `Lamp` was written since the system last
ran, which includes new ones. So `shine` paints a lamp once when it appears and again
whenever the game changes `lamp.lit`. `Added<Lamp>` is "new ones only". This replaces
most uses of a setter with a signal.

### When a whole scene is ready

Two messages say it. `Ready` is for any spawned scene (a level, a copy of a prop):
`ready.root` is the scene's root entity, and every object under it has its components
and its kind. `LevelLoaded` is for a level and comes after its `Ready`: `level.level`
is its name, `level.root` its root entity, `level.scene` its scene. The example spawns
its second level when the first has arrived:

From `examples/workflow/src/lib.rs`, lines 246-272:

```rust
/// The yard has arrived: beside it, the level with mistakes, to see what they do.
fn arrive(
    mut commands: Commands,
    mut loaded: MessageReader<LevelLoaded>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    // ...
    for level in loaded.read() {
        log.level = Some(level.root);
        log.ready_before_loaded = log.ready.contains(&level.root);
        match scenes.load("levels/LVL_Wrong.scn", &mut display, &mut meshes) {
            Ok(wrong) => {
                let root = commands
                    .spawn((
                        Transform::from_xyz(0.0, 0.0, 30.0),
                        Name::new("wrong"),
                        ChildOf(level.root),
                    ))
        // ...
        }
    }
}
```

Use these where Godot's level script would use `_ready()` to wire things together.

### On entering and leaving a state

A game's big states (title, playing, paused, game over) are a Bevy **state**. The
engine does not depend on `bevy_state`; a game adds it. `examples/bot` has two states
of the whole game:

From `examples/bot/src/lib.rs`, lines 126-132:

```rust
/// The state of the whole game.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Playing,
    /// A bot has reached the player. START plays again.
    Caught,
```

It says in `main` what runs once on arriving in each, and what runs every frame while
it lasts:

From `examples/bot/src/lib.rs`, lines 151-165:

```rust
.init_state::<Game>()
// ...
.add_systems(OnEnter(Game::Playing), begin)
.add_systems(OnEnter(Game::Caught), say_caught)
.add_systems(
    Update,
    (
        start_script,
        // The game's rules, in this order, and only while it is played.
        (control, decide, enter, act, catch)
            .chain()
            .run_if(in_state(Game::Playing)),
        again.run_if(in_state(Game::Caught)),
        // In every state: a message is read whatever the game is doing.
```

and one system asks for the change:

From `examples/bot/src/lib.rs`, lines 333-341:

```rust
/// In `Game::Caught`: START plays again. (`begin` runs when `Playing` is entered.)
fn again(gamepads: Query<&Gamepad>, mut next: ResMut<NextState<Game>>) {
    if gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::Start))
    {
        next.set(Game::Playing);
    }
}
```

`next.set` takes effect at the start of the next frame, before `Update`: `OnExit` of
the old state, then `OnEnter` of the new one.

A kind's systems can be limited the same way. In `systems`, write
`app.add_systems(Update, patrol.run_if(in_state(Game::Playing)))` and every guard
stands still while the game is not `Playing`. The whole pattern, with menus and a
pause, is in [`examples/screens`](../ui/screens.md#the-screens-example) and
[ECS and state machines](../ecs-and-state-machines.md#4-two-kinds-of-state).

Levels have their own phases without `bevy_state`: `LevelPhase` and the messages
`LevelLoaded`, `LevelUnloaded`, `LevelPhaseChanged` ([Levels and loading](../levels.md)).

### When something goes away

`RemovedComponents<T>` lists the entities that lost their `T`, by being despawned or
by a `remove`. `examples/lifecycle` reads it for its stars:

From `examples/lifecycle/src/lib.rs`, lines 885-890:

```rust
/// `Order::Show`: what went since this system last ran.
fn farewell(mut gone: RemovedComponents<Star>, mut log: ResMut<Log>) {
    if gone.read().count() > 0 {
        log.note("Show: RemovedComponents<Star>");
    }
}
```

For what a [`Spawner`](spawners.md) made there is a message, `SpawnedGone`.

### The order inside one frame

The one table of what runs in which schedule is
[The engine's place in the frame](../lifecycle/engine.md#the-engines-work-in-order).
What a kind's author needs of it:

| Schedule | What happens there |
|---|---|
| `PreUpdate` | The engine spawns a level that has finished loading: its kinds are set up, `Ready` and `LevelLoaded` are written |
| state transitions | `OnExit`, `OnEnter` (with `bevy_state`) |
| `FixedUpdate` | Fixed-rate game logic, zero or more times a frame |
| `Update` | The game: kinds' systems, input, rules. A level that arrived this frame is all there |
| `PostUpdate` | The engine: movement from `MoveIntent`, cameras, transforms |
| `Last` | The engine draws the frame |

Inside one schedule, systems run in no fixed order unless told:
`(read_input, patrol).chain()` runs them in that order;
`patrol.after(read_input)` says the same for two systems added apart.

### Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| In `guard.rs`, `app.add_systems(Update, patrol)` → `add_systems(Startup, patrol)` | `patrol` runs once, before the level exists: its loop sees no guard. The guard is set up as before (`speed: 3.0`, three points in its round) and never moves: `reached: 0`, and the check "it walked" fails. Everything else passes |
| In `door.rs`, delete the line `app.add_systems(Update, swing);` | The door still gets its `Door` from `setup` (`open: true`, `swing: 1.0471976`), but nothing turns it: `turned: 0.0`. A kind without systems is only data |
| Delete `.add_kind::<Door>()` in `lib.rs` | Neither `setup` nor `swing` exists for the game: the object keeps its properties and gets an `UnknownKind` ([Checks](checks.md#checks)) |

## The order things happen in

Godot loads a scene top-down and calls `_ready` bottom-up: a node's children are ready
before the node. bevy-ps2 keeps that promise for **scenes**: a copy of a prop is ready
before the level it stands in. The example records every `Ready` and checks the order.

This part is the order **inside one spawn**. Where that spawn falls in a frame (before
the game's `Update`, so that nothing is ever seen half set up) is measured in
[Setup and teardown of one object](../lifecycle/objects.md#when-setup-runs) and listed
in [The engine's place in the frame](../lifecycle/engine.md#the-engines-work-in-order).

### What happens when a scene is spawned

A scene is one converted file: a level, a prop, a character. It is spawned by a level
switch, by a copy's marker, by `scenes.spawn(..)`, or by a kind's `Model`.

| Step | What | For whom |
|---|---|---|
| 1 | **Entities.** Each object of the file becomes an entity, in file order. A parent always comes before its children. Each gets `Name`, `Transform`, its meshes, and its `Properties` | every object |
| 2 | **Property rules.** The moment an object gets its `Properties`, each `app.property::<T>` rule that matches inserts its component | every object, except a copy's marker (it waits for step 3) |
| | *Every object of the scene now exists.* | |
| 3 | **Copies.** Going through the objects in file order again: for a copy's marker, its whole prop goes through steps 3 to 6 first, with the copy's values handed in. Then the marker's own rules apply | each copy |
| 4 | **References.** An object's references to other objects (`property_object`) are looked up and their components inserted; then its rules that wait for the scene run (`property_in_scene`: [Properties that name other things](copies-and-rules.md#properties-that-name-other-things)) | each object |
| 5 | **Kinds.** The object's kind is built: `setup` runs. `fields.entity(..)` finds any object of the scene | each object with a `Kind` |
| 6 | **`Ready`.** The scene's root gets a `SceneReady` component and the message `Ready { root, scene }` is sent | the scene |
| 7 | **`LevelLoaded`**, if the scene is a level | the level |

So, for the yard with its two lamp copies:

```
Lamp.A's prop:  rules → kind (Lamp::setup) → Ready { root: Lamp.A }
Lamp.B's prop:  rules → kind (Lamp::setup) → Ready { root: Lamp.B }
the yard:       references → kinds (Guard, Crate, Door...) → Ready { root: the level }
LevelLoaded { level: "Yard" }
later the same frame: each guard's Model (CH_Guard) is spawned → Ready { root: the guard }
```

The example prints what it recorded:

```
ready [59v0, 60v0, 49v0, 55v0, 79v0, 85v0, 90v0, 95v0], level Some(49v0)
```

`59v0` and `60v0` are the markers `Lamp.A` and `Lamp.B`; `49v0` is the level; `55v0`
is the guard (its figure); the rest are the spawner's guards and the second level. (The
numbers are Bevy's own and differ from build to build; the order does not.)

### Reading `Ready`

The example writes every root down, in the order they came:

From `examples/workflow/src/lib.rs`, lines 230-243:

```rust
/// Writes down what the engine reports.
fn note(
    mut ready: MessageReader<Ready>,
    mut spawned: MessageReader<Spawned>,
    mut gone: MessageReader<SpawnedGone>,
    spawners: Query<&Spawner>,
    mut log: ResMut<Log>,
) {
    log.ready.extend(ready.read().map(|ready| ready.root));
    log.spawned += spawned.read().count() as u32;
// ...
}
```

To know when the **level** is complete, compare the root with the level's:
`Some(ready.root) == levels.root()`, with `levels: Res<Levels>`. Every copy in it is
complete then too: kinds built, references found.

Or ask without a message: a root that is ready has the component `SceneReady`, so
`Query<Entity, Added<SceneReady>>` finds the scenes that became ready this frame, and
`Has<SceneReady>` says whether a given one is.

`Ready` is sent only by a game that registers a kind or a property rule: the first
`app.kind`, `app.add_kind` or `app.property` adds the two observers that do steps 2
to 6. A game with none has none of this code.

### What "ready" does not mean

- **Not "drawn"**. `Ready` is sent in the frame the scene is spawned; the picture
  comes at the end of that frame.
- **Not "its models are there"**. A kind that inserts `Model::character("Guard")` gets its
  figure a moment later, with a `Ready` of its own (the root is the kind's entity).
  The example checks that too: "a model a kind asked for has a Ready of its own".
- **Not per object**. There is one `Ready` a scene, not one an object. An object's own
  "ready" is its kind's `setup`.

### Try changing

| Change | What happens |
|---|---|
| Read `Ready` in a system and print `ready.root`'s `Name` | For the yard: `Lamp.A`, `Lamp.B`, then the level's root, then `Guard` |
| In `make-assets.py`, move the guard's line above the posts it names, so that the guard comes **first** in the file | Nothing changes: all checks pass (28 at the time), and the guard's round has its three posts. Kinds are built after every object exists (step 5), so a reference may point forward |
| In a system that reads `LevelLoaded`, query `&Lamp` | Every lamp is there, copies included: `LevelLoaded` comes after the level's `Ready` (the example checks "the level's Ready came before its LevelLoaded") |

### Used in

Every example in which `MessageReader<Ready>`, `SceneReady` or `LevelLoaded` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bot`](../ecs/the-bot.md#the-bot-example) | `LevelLoaded` at `examples/bot/tests/guide.rs` line 692 | Only in the guide's piece of code about a reader behind a run condition, a mistake |
| [`doors`](../levels/flow.md#the-doors-example) | `LevelLoaded` at `examples/doors/src/lib.rs` line 271 | `arrive` fills a level each time one has come: the start, or through a door |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `LevelLoaded` at `examples/lifecycle/tests/pages.rs` line 261 | A snippet of the chapter on levels: one enemy is made for each level that arrives, as its child |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `LevelLoaded` at `examples/thicket/src/lib.rs` line 422 | `arrive` notes who is in the garden and what each was given |
| [`workflow`](example.md#the-workflow-example) | `MessageReader<Ready>` at `examples/workflow/src/lib.rs` line 146; `SceneReady` at line 350; `LevelLoaded` at line 147 | Writes down every root that became ready, and compares the order with the copies and the level |

Next: [Fields and their types](fields.md), the values Blender may set.

