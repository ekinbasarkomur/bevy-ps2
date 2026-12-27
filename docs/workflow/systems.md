# When code runs

Godot calls functions on each node: `_ready`, `_process`, `_enter_tree`. Bevy has no
functions on objects. It has **systems**: plain functions the game adds to a
**schedule**, and the schedule says when they run. A system asks for the entities it
wants with a **query** and goes over all of them.

Example: [`examples/workflow`](../examples.md#workflow). The state examples are
[`examples/screens`](../examples.md#screens) and [`examples/doors`](../examples.md#doors).

This page is the short tour for someone writing a kind. The full account, one page a
question, each with a measured example, is the chapter
[How a game runs](../lifecycle/README.md): startup, update and its order, states,
pausing, messages, commands, the fixed frame, levels.

## Where each Godot callback went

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

## Startup: once, when the game starts

```rust
// examples/workflow/src/lib.rs
fn setup(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    commands.spawn((Camera3d { fov_degrees: 55.0, near: 0.3, far: 80.0 },
                    Transform::from_xyz(0.0, 11.0, 13.0).looking_at(Vec3::new(0.0, 0.0, -1.0), Vec3::Y)));
    // The guards' figure is read now, not when the first guard appears.
    if let Err(error) = scenes.load("characters/CH_Guard.scn", &mut display, &mut meshes) {
        println!("CH_Guard: {error:?}");
    }
    levels.switch_to("Yard");                       // load the level
}

app.add_systems(Startup, setup);
```

`Startup` systems run once, before the first frame. Nothing from Blender exists yet:
the level arrives some frames later. Do not look for a guard here.

## Setup of one object: the kind's `setup`

```rust
// examples/workflow/src/kinds/lamp.rs
fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
    Lamp { brightness: fields.number("Brightness"), tint: fields.color("Tint"), lit: fields.switch("Lit") }
}
```

This is the nearest thing to `_ready()`. It runs once for each lamp, when the lamp's
scene is spawned, and again for a lamp spawned later. It cannot read other entities'
components (they may not exist yet): it gets the object's fields, and may insert
components and children. [The order things happen in](order.md) has the exact order
inside a scene, and
[Setup and teardown of one object](../lifecycle/objects.md#when-setup-runs) shows where
in the frame it falls, measured: before `Update` of the frame the level arrives in.

## Every frame: a system over all of a kind

```rust
// examples/workflow/src/kinds/guard.rs
fn patrol(
    mut guards: Query<(&mut Guard, &mut MoveIntent, &Reach, &Transform)>,
    points: Query<&Transform>,
) {
    for (mut guard, mut intent, reach, at) in &mut guards {
        // where is my next point; tell the engine to walk there; am I there
    }
}

// in `impl Kind for Guard`:
fn systems(app: &mut App) {
    app.add_systems(Update, patrol);
}
```

This is `_process`, turned inside out. Godot calls `_process` on each guard. Here
`patrol` runs **once a frame** and the `for` loop visits each guard. With no guards
in the level the loop runs zero times. A guard spawned later is in the loop from the
next frame; nothing has to register it.

The time of a frame is `Res<Time>`: `time.delta_secs()` is Godot's `delta`.

## Only when something changed

```rust
// examples/workflow/src/kinds/lamp.rs
fn shine(lamps: Query<(Entity, &Lamp, Option<&Children>), Changed<Lamp>>, mut meshes: Query<(&mut Mesh3d, &Name)>) {
    for (entity, lamp, children) in &lamps { /* paint its head in lamp.shown() */ }
}
```

`Changed<Lamp>` leaves only the lamps whose `Lamp` was written since the system last
ran, which includes new ones. So `shine` paints a lamp once when it appears and again
whenever the game changes `lamp.lit`. `Added<Lamp>` is "new ones only". This replaces
most uses of a setter with a signal.

## When a whole scene is ready

```rust
fn on_ready(mut ready: MessageReader<Ready>, names: Query<&Name>) {
    for ready in ready.read() {
        // `ready.root` is the scene's root entity; every object under it has its components and kind.
    }
}

// examples/workflow/src/lib.rs: the level has arrived
fn arrive(mut loaded: MessageReader<LevelLoaded>, /* ... */) {
    for level in loaded.read() {
        // level.level is its name, level.root its root entity, level.scene its scene
    }
}
```

`Ready` is for any spawned scene (a level, a copy of a prop). `LevelLoaded` is for a
level and comes after its `Ready`. Use these where Godot's level script would use
`_ready()` to wire things together.

## On entering and leaving a state

A game's big states (title, playing, paused, game over) are a Bevy **state**. The
engine does not depend on `bevy_state`; a game adds it, as `examples/screens` does:

```rust
use bevy_state::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
enum Screen { #[default] Title, Playing, Paused }

App::new()
    .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
    .init_state::<Screen>()
    .add_systems(OnEnter(Screen::Title), open_title)          // once, on arriving
    .add_systems(OnExit(Screen::Title), close_title)          // once, on leaving
    .add_systems(Update, patrol.run_if(in_state(Screen::Playing)))   // each frame while playing
```

```rust
fn start(pad: Res<Pad>, mut next: ResMut<NextState<Screen>>) {
    if pad.just_pressed(Button::Start) {
        next.set(Screen::Playing);        // OnExit(Title), then OnEnter(Playing), before the next Update
    }
}
```

A kind's systems can be limited the same way. In `systems`, write
`app.add_systems(Update, patrol.run_if(in_state(Screen::Playing)))` and every guard
stands still while the game is paused.

Levels have their own phases without `bevy_state`: `LevelPhase` and the messages
`LevelLoaded`, `LevelUnloaded`, `LevelPhaseChanged` ([Levels and loading](../levels.md)).

## When something goes away

```rust
fn gone(mut removed: RemovedComponents<Guard>) {
    for entity in removed.read() {
        // a guard was despawned (or lost its Guard) since last frame
    }
}
```

For what a [`Spawner`](spawners.md) made there is a message, `SpawnedGone`.

## The order inside one frame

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

## Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| In `guard.rs`, `app.add_systems(Update, patrol)` → `add_systems(Startup, patrol)` | `patrol` runs once, before the level exists: its loop sees no guard. The guard is set up as before (`speed: 3.0`, three points in its round) and never moves: `reached: 0`, and the check "it walked" fails. Everything else passes |
| In `door.rs`, delete the line `app.add_systems(Update, swing);` | The door still gets its `Door` from `setup` (`open: true`, `swing: 1.0471976`), but nothing turns it: `turned: 0.0`. A kind without systems is only data |
| Delete `.add_kind::<Door>()` in `lib.rs` | Neither `setup` nor `swing` exists for the game: the object keeps its properties and gets an `UnknownKind` ([Checks](validation.md)) |

Next: [Fields and their types](fields.md) · [The order things happen in](order.md)
