# Setup and teardown of one object

Where is `_ready` for one enemy, and `_exit_tree` for one coin? There is no script on
the object, so there is no such function on it. There are three tools instead, and each
answers "run this when an object of this kind appears, or goes":

| Tool | Runs | Good for |
|---|---|---|
| A **hook** on the component: `on_add`, `on_remove` | At the very moment the component is put on an entity, or taken off | What must always hold for that component, whoever adds it. The engine's own way |
| An **observer**: `On<Add<T>>` | At the same moment, right after the hook | The game's reaction to it, added from outside the component |
| A **query filter** in a system: `Added<T>`, and `RemovedComponents<T>` | When the system next runs, in its schedule | Ordinary game logic: greet the new ones once a frame |

Part of [How a game runs](README.md). Shown by `examples/lifecycle`.

## The smallest one

Most of the time the third tool is all you need. A system that sets up every new
enemy, whoever spawned it and wherever:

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

```rust
/// A star the player caught. The hooks run at the very moment the component is put on
/// an entity or taken off it, whoever does that.
#[derive(Component)]
#[component(on_add = star_added, on_remove = star_removed)]
struct Star;
```

```rust
/// `Star`'s `on_add` hook.
fn star_added(mut world: DeferredWorld, _: HookContext) {
    world.resource_mut::<Log>().note("  hook: on_add of Star");
}
```

an observer, added to the app with `.add_observer(star_arrived)`:

```rust
/// An observer: runs whenever a `Star` is added to any entity.
fn star_arrived(_: On<Add<Star>>, mut log: ResMut<Log>) {
    log.note("  observer: On<Add<Star>>");
}
```

and two systems with query filters, one for arrivals and one for departures:

```rust
/// `Order::Rules`, after [`press`] and the commands it gave: the star is there now.
fn welcome(new: Query<(), Added<Star>>, mut log: ResMut<Log>) {
    log.note("Rules: welcome");
    if !new.is_empty() {
        log.note("  Added<Star>: this frame's star");
    }
}
```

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
| The component to turn up on objects made in Blender | Register the property once: [Your own properties as components](../BLENDER.md#your-own-properties-as-components). The hooks, observers and `Added<T>` above then run for those objects exactly as for ones spawned in code |

### Kinds

A *kind* (a garbage bin, a guard, a door: one Rust type per kind of object, with its own
`setup` function that runs when an object of that kind is spawned, chosen in Blender)
**arrives with the Blender workflow** and is not part of the engine yet. Until then, a
kind is written with the tools on this page: a marker component for the kind, the
property registered so that Blender objects get it, and one `Added<Bin>` system as its
setup.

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

## See it in

- [`examples/lifecycle`](../../examples/lifecycle/src/lib.rs): `Star`, `star_added`,
  `star_removed`, `star_arrived`, `welcome`, `farewell`; the checks "a star" and "the
  frame after: the sub-state exits first".
- [`examples/aim-targets`](../../examples/aim-targets/src/lib.rs): components that
  arrive from Blender properties.
- [`examples/motor`](../../examples/motor/src/lib.rs): `Changed<CharacterState>` to act
  once when a character's state changes.
