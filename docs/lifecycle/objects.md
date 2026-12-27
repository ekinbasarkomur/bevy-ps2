# Setup and teardown of one object

Where is `_ready` for one enemy, and `_exit_tree` for one coin? There is no script on
the object, so there is no such function on it. There are three tools instead, and each
answers "run this when an object of this kind appears, or goes":

| Tool | Runs | Good for |
|---|---|---|
| A **hook** on the component: `on_add`, `on_remove` | At the very moment the component is put on an entity, or taken off | What must always hold for that component, whoever adds it. The engine's own way |
| An **observer**: `On<Add<T>>` | At the same moment, right after the hook | The game's reaction to it, added from outside the component |
| A **query filter** in a system: `Added<T>`, and `RemovedComponents<T>` | When the system next runs, in its schedule | Ordinary game logic: greet the new ones once a frame |

Part of [How a game runs](README.md). Shown by [`examples/lifecycle`](example.md).

## The smallest one

Most of the time the third tool is all you need. A system that sets up every new
enemy, whoever spawned it and wherever:

From `examples/lifecycle/tests/pages.rs`, lines 168-179:

```rust
#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct Health(u32);

/// Runs every frame; the query is empty unless an `Enemy` was added since last time.
fn equip(new: Query<Entity, Added<Enemy>>, mut commands: Commands) {
    for enemy in &new {
        commands.entity(enemy).insert(Health(3));
    }
}
```

For a component that must simply come with another, there is something even shorter,
with no system at all: `#[require(Health)]` on `Enemy` gives every new `Enemy` a default
`Health` (the engine's `Text` requires a `Transform` this way).

## In the example: all three on one component

A `Star` in `examples/lifecycle` has two hooks:

From `examples/lifecycle/src/lib.rs`, lines 140-144:

```rust
/// A star the player caught. The hooks run at the very moment the component is put on
/// an entity or taken off it, whoever does that.
#[derive(Component)]
#[component(on_add = star_added, on_remove = star_removed)]
struct Star;
```

From `examples/lifecycle/src/lib.rs`, lines 1028-1031:

```rust
/// `Star`'s `on_add` hook.
fn star_added(mut world: DeferredWorld, _: HookContext) {
    world.resource_mut::<Log>().note("  hook: on_add of Star");
}
```

an observer, added to the app with `.add_observer(star_arrived)`:

From `examples/lifecycle/src/lib.rs`, lines 1040-1043:

```rust
/// An observer: runs whenever a `Star` is added to any entity.
fn star_arrived(_: On<Add<Star>>, mut log: ResMut<Log>) {
    log.note("  observer: On<Add<Star>>");
}
```

and two systems with query filters, one for arrivals and one for departures:

From `examples/lifecycle/src/lib.rs`, lines 851-857:

```rust
/// `Order::Rules`, after [`press`] and the commands it gave: the star is there now.
fn welcome(new: Query<(), Added<Star>>, mut log: ResMut<Log>) {
    log.note("Rules: welcome");
    if !new.is_empty() {
        log.note("  Added<Star>: this frame's star");
    }
}
```

From `examples/lifecycle/src/lib.rs`, lines 885-890:

```rust
/// `Order::Show`: what went since this system last ran.
fn farewell(mut gone: RemovedComponents<Star>, mut log: ResMut<Log>) {
    if gone.read().count() > 0 {
        log.note("Show: RemovedComponents<Star>");
    }
}
```

The player presses ✕ in frame 20, and `press` asks for a star with `commands.spawn`.
The log of that frame's `Update`:

```text
Update: always
Input: early_reader
Input: press
  writes Caught, asks for a Star
  hook: on_add of Star
  observer: On<Add<Star>>
Rules: count
  reads Caught the frame it was sent
  observer: On<Scored>
Rules: welcome
  Added<Star>: this frame's star
Rules: twinkle (a Star exists)
Show: hits
```

Read it from the top:

1. `press` **asks**. Nothing has happened to the world yet.
2. Bevy carries out the command, between the set `Input` and the set `Rules`. At that
   moment, in this order: the **hook**, then the **observer**.
3. `welcome`, a system later in the frame, finds the star with `Added<Star>`.
4. `early_reader`, which ran *before* `press`, has the same filter. It finds the star in
   the **next** frame (frame 21: "Added<Star>: last frame's star"). `Added` means "added
   since this system last ran", so nobody misses a star and nobody sees one twice.

When the game is over (frame 61) the stars go with their state, and the same happens
the other way round: the `on_remove` hooks run at the moment of the despawn, during the
state change, and `farewell` reads `RemovedComponents<Star>` later in that frame's
`Update`:

```text
OnExit(Game::Playing)
  hook: on_remove of Star
  hook: on_remove of Star
  hook: on_remove of Star
OnTransition(Playing -> Over)
...
Show: RemovedComponents<Star>
```

## What a hook may do

A hook gets a `DeferredWorld` and a `HookContext` (`context.entity` is the entity). It
can read and change resources and components that exist, and it can queue commands with
`world.commands()`; it cannot spawn or despawn on the spot. Keep hooks tiny. They are
how the engine itself starts its per-frame work only in games that need it: the first
`Tween` or `Collider` of a game puts that feature's job on the engine's list from its
`on_add` hook ([The engine's place in the frame](engine.md)).

## Which one to use

| You want | Use |
|---|---|
| To give new objects their starting values, play a sound when one appears | `Added<T>` in an `Update` system |
| To react when one is gone (count, score) | `RemovedComponents<T>` in an `Update` system, or a message sent by whoever despawns it |
| Something that must be true the instant the component exists, even inside a state change or `Startup` | `on_add` hook |
| To clean up something outside the entity when it goes (free a slot, stop a sound) | `on_remove` hook |
| To react from another part of the game without touching the component's definition | An observer |
| The component to turn up on objects made in Blender | Register the property once: [Your own properties](../blender-properties.md#your-own-properties). The hooks, observers and `Added<T>` above then run for those objects exactly as for ones spawned in code |

## Kinds: the `_ready` of an object made in Blender

A *kind* is one Rust type per kind of object: a lamp, a guard, a door. The object says
which it is in Blender, with the custom property `Kind` = `Lamp`. The type's `setup`
runs **once for each such object, when its scene is spawned**, and what it returns is
put on the object's entity. This is the nearest thing to a script's `_ready`.

The lamp of `examples/workflow`:

From `examples/workflow/src/kinds/lamp.rs`, lines 35-59:

```rust
impl Kind for Lamp {
    const NAME: &'static str = "Lamp";
    ...
    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Lamp {
            brightness: fields.number("Brightness"),
            tint: fields.color("Tint"),
            lit: fields.switch("Lit"),
            glow: fields.color_alpha("Glow"),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, shine);
    }
```

and the game registers it once:

From `examples/workflow/src/lib.rs`, lines 173-176:

```rust
        .add_kind::<Guard>()
        .add_kind::<Crate>()
        .add_kind::<Lamp>()
        .add_kind::<Door>()
```

`setup` is handed the object's `fields` (its custom properties, with the defaults the
kind declares) and its entity's commands, for adding more components and children. It
is **not** handed the world: it cannot read another entity's components, a resource or
the time. `systems` is where the kind's every-frame code is added: `shine` is the
lamp's `_process`, one system for all lamps. The whole of it, with fields, copies of
props and spawners, is the chapter [From Godot to Blender + bevy-ps2](../workflow/README.md);
[Kinds](../workflow/kinds.md) is its page on this.

### When `setup` runs

The same example measures it. An observer notes the moment the `Lamp` is put on its
entity (which is right after `setup` returned it, and the moment an `on_add` hook of
`Lamp` would run), and the first of the game's `Update` systems notes what it can
read:

From `examples/workflow/src/lib.rs`, lines 138-140:

```rust
fn lamp_inserted(_: On<Add<Lamp>>, mut order: ResMut<Order>) {
    order.note("Lamp inserted (its setup has run; on_add hooks and Add observers run)");
}
```

From `examples/workflow/src/lib.rs`, lines 149-158:

```rust
    order.after = "Update";
    if !new.is_empty() {
        order.note("Added<Lamp> matches in Update");
    }
    if ready.read().next().is_some() {
        order.note("Ready is read in Update");
    }
    if loaded.read().next().is_some() {
        order.note("LevelLoaded is read in Update");
    }
```

It prints, for the yard (asked for in `Startup`, read from the disc over a few frames):

```
order: frame 8, after First and before Update: Lamp inserted (its setup has run; on_add hooks and Add observers run)
order: frame 8, in Update: Added<Lamp> matches in Update
order: frame 8, in Update: Ready is read in Update
order: frame 8, in Update: LevelLoaded is read in Update
```

So, in the one frame a level arrives:

| Order | What | Where |
|---|---|---|
| 1 | The level's objects become entities; each property rule's component is inserted (its hooks and observers run then) | `PreUpdate`, as the level is spawned |
| 2 | For each object with a `Kind`: `setup` runs, its component is inserted, and that component's `on_add` hook and `On<Add<T>>` observers run | the same moment, object by object; a copy of a prop before the level it stands in |
| 3 | `Ready` is written for each scene, then `LevelLoaded` for the level | still `PreUpdate` |
| 4 | The game's `Update` systems: `Added<T>` matches the new objects; `Ready` and `LevelLoaded` are read | `Update` of **the same frame** |
| 5 | The engine moves and draws them | `PostUpdate`, `Last` of the same frame |

There is no frame in which an object of a level is on screen and its kind has not been
set up. The example checks it ("a kind is set up before Update of the frame its level
arrives in, where Added, Ready and LevelLoaded are all read").

A scene spawned later (a guard made by a `Spawner`, `commands.spawn_kind(..)` in an
`Update` system, a prop streamed in) is set up the same way at the moment its spawn
command is carried out ([Commands](commands.md)); `Added<T>` then matches in the next
system that runs after it. The order of the steps inside one scene, and between a
level and its copies, has its own page:
[The order things happen in](../workflow/kinds.md#the-order-things-happen-in).

### Which of the four for an object from Blender

| You want | Use |
|---|---|
| To build the object from its properties: components, children, a model | The kind's `setup` |
| To do something to every new object of the kind that needs the world (read a resource, find the player) | An `Update` system with `Added<Lamp>` |
| To act once when the whole level, or one copy of a prop, is complete | A system reading `LevelLoaded` or `Ready` |
| Something that must hold the instant the component exists | An `on_add` hook on the kind's component, as for any component |

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Insert a `Star` on an entity that already has one (tried: `commands.entity(e).insert(Star)` twice in a row on two entities) | `on_add` and the `Add` observer ran once for each entity, not twice: the second insert replaces the value and adds nothing |
| Give the stars `DespawnOnExit(Play::Running)` | `on_remove` runs in the frame of the pause, and `farewell` logs `RemovedComponents<Star>` in that frame's `Update`: the hook follows the entity wherever it is despawned from |
| Take `DespawnOnExit` off the stars | No `on_remove` line and no `RemovedComponents` in frame 61: nothing despawned them. They stay on screen on the last screen (three quads still drawn) |
| Put `count` before `press` instead of after | The hook and the observer still run in the frame of the press: they depend on when the command is carried out, not on who reads what |

## Common mistakes

- **Expecting the hook when `commands.spawn` is called.** It runs when the command is
  carried out: [Commands](commands.md).
- **Using a name the entity may not have.** Systems find objects by their components.
  Give the kind a marker component.
- **Heavy work in a hook.** A hook runs in the middle of whatever caused it (a state
  change, a level being spawned). Queue it or leave a flag, and do the work in `Update`.
- **Reading an entity named by `RemovedComponents`.** It may be gone: check with
  `query.get(entity)`.
- **Expecting `Added<T>` to fire again when the value changes.** That is `Changed<T>`.

## Used in

Every example in which `on_add`, `on_remove`, `add_observer`, `Added` or
`RemovedComponents` is found (looked for by `tools/doc-page.py index` in every example's
code, asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `Added` at `examples/blast/src/lib.rs` line 377 | Dresses each barrel as it appears |
| [`city`](../city.md#the-city-example) | `Added` at `examples/city/src/kinds/bin.rs` line 49 | Paints each bin as it appears |
| [`gallery`](../examples/gallery.md) | `Added` at `examples/gallery/src/lib.rs` line 210 | Starts the lamp's animation as it appears |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `Added` at `examples/hitboxes/src/lib.rs` line 254 | Hangs the hit area on the fencer once it is there |
| [`lifecycle`](example.md#the-lifecycle-example) | `on_add` at `examples/lifecycle/src/lib.rs` line 143; `on_remove` at line 143; `add_observer` at line 343; `Added` at line 772; `RemovedComponents` at line 886 | A hook, an observer and `Added` on one star, side by side |
| [`playground`](../blender/playground.md#the-playground-example) | `Added` at `examples/playground/src/lib.rs` line 231 | Prints what an object was given in Blender, as it arrives, and starts the animation of a figure that arrives |
| [`rally`](../examples/rally.md) | `Added` at `examples/rally/src/lib.rs` line 407 | Paints a car's body as it appears |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `Added` at `examples/reactions/src/lib.rs` line 476 | Starts the walk, and puts a sound on a foot |
| [`scene`](../examples/scene.md) | `Added` at `examples/scene/src/lib.rs` line 156 | Starts the lanterns' animation and the player's as they appear |
| [`workflow`](../workflow/example.md#the-workflow-example) | `on_add` at `examples/workflow/src/lib.rs` line 139; `add_observer` at line 204; `Added` at line 145 | Notes in which order a lamp's parts are ready |

In `examples/lifecycle` the checks to read are "a star" and "the frame after: the
sub-state exits first". The filter's sibling `Changed<T>` ("the value changed since
this system last ran") is in [`examples/motor`](../../examples/motor/src/lib.rs):
`Changed<CharacterState>` acts once when a character's state changes.

## What it costs

- Console status: **built for the console, not run on one yet**. `examples/lifecycle`
  passes its 35 checks on a PC and in a browser and links for the console (2304 KiB of
  the 4096 KiB a program may have).
- A hook is a function pointer in the component's description and an observer an
  entity: neither runs unless its component is added or removed. `Added<T>` is a
  comparison per entity the query visits, every frame.
- The engine's own components use `on_add` to put their job on the engine's list, so a
  game without the component has no code for it
  ([Program size](../inside/program-size.md#2-the-fix-features-become-jobs)).

## Related

- [Commands](commands.md): hooks and observers run when a command is carried out.
- [Kinds](../workflow/kinds.md) and [The order things happen in](../workflow/kinds.md#the-order-things-happen-in):
  objects made in Blender.
- [Your own properties](../blender-properties.md#your-own-properties): components that
  arrive from Blender properties, as in
  [`examples/aim-targets`](../../examples/aim-targets/src/lib.rs).
