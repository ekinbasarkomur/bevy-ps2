# Spawners and bots

A **bot** is a character the game moves by itself: a guard, a villager, a rival. Here
a bot is nothing special: it is a [kind](kinds.md) whose `setup` gives the entity a
`MoveIntent` (so the engine walks it) and the game's own component for its thinking.

A **spawner** makes objects of a kind where it stands, over time.

Example: the kind `Guard` and the empty `Nest` in
[`examples/workflow`](../examples.md#workflow).

## A bot is a kind

```rust
// examples/workflow/src/kinds/guard.rs
fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
    let speed = fields.number("Speed");
    entity.insert((
        Model::prop("Bot"),                                              // its figure
        MoveIntent::default().speeds(speed, speed * 2.0, speed / 2.0),   // the engine walks it
        FaceMovement::default(),                                         // it turns the way it walks
        Reach(fields.number("Reach")),
    ));
    Guard { round: fields.entities("Round"), next: 0, reached: 0, speed, /* ... */ }   // its "brain"
}
```

The brain is one system. It decides; the engine moves:

```rust
// examples/workflow/src/kinds/guard.rs
fn patrol(
    mut guards: Query<(&mut Guard, &mut MoveIntent, &Reach, &Transform)>,
    points: Query<&Transform>,
) {
    for (mut guard, mut intent, reach, at) in &mut guards {
        let Some(point) = guard.round.get(guard.next).and_then(|&to| points.get(to).ok()) else {
            intent.stop();                            // no round: stand
            continue;
        };
        // "Walk that way"; the answer is how far it still is.
        if intent.head_for(at.translation, point.translation) < reach.0 {
            guard.next = (guard.next + 1) % guard.round.len();
            guard.reached += 1;
        }
    }
}
```

`MoveIntent` is the same component a player's stick writes to
([Collision and movement](../collision.md)): a bot is a character whose intent comes
from code.

## A spawner in Blender

An empty with the property `Spawner`:

![Nest: Spawner = Guard, and Speed handed to each guard](../images/workflow/panel-spawner.png)

| Property | Type | Default | Meaning |
|---|---|---|---|
| `Spawner` | the name of a kind | | What it makes |
| `SpawnCount` | whole number | 1 | How many in all. 0: no end |
| `SpawnEvery` | seconds | 0 | The pause between two. 0: one a frame, as fast as the other limits allow |
| `SpawnMaxAlive` | whole number | 0 | How many may be alive at once. 0: no limit |
| `SpawnScatter` | metres | 0 | They appear within this distance of the spawner. 0: on it |
| `SpawnRespawn` | switch | off | Whether one that is gone is made again |

The game registers it once:

```rust
// examples/workflow/src/lib.rs
.property::<Spawner>("Spawner")
```

**The spawner's other properties are handed to each one it makes.** `Nest` has
`Speed` = 1.5, so its guards walk at 1.5 while the level's own guard walks at 3. The
panel shows the kind's fields under "Handed to each Guard it makes".

What a spawner makes:

- is a **sibling** of the spawner, so it leaves with the spawner's level;
- stands at the spawner's place, or within `SpawnScatter` of it;
- carries [`SpawnedBy`](../reference.md#spawnedby) with the spawner's entity;
- is built exactly as an object with that `Kind` would be: `setup` runs, `Ready`
  follows for its model.

## A spawner in code

```rust
commands.spawn((
    Spawner { count: 6, every: 2.0, max_alive: 3, radius: 4.0, ..Spawner::new("Guard") },
    Transform::from_xyz(10.0, 0.0, -4.0),
));
```

`Spawner::new("Guard")` alone makes one guard, at once, and rests. A spawner added in
code needs no `app.property` line.

## Making one in code

Without a spawner:

```rust
use bevy_ps2::{KindCommands, Properties};

let guard = commands.spawn_kind(
    "Guard",
    Transform::from_xyz(4.0, 0.0, 2.0),
    Properties::default().with("Speed", 3.0),       // the values this one sets itself
);
```

This is Godot's `scene.instantiate()` followed by setting exported variables.

## Counting them, and keeping the dead dead

```rust
fn count(mut spawned: MessageReader<Spawned>, mut gone: MessageReader<SpawnedGone>, spawners: Query<&Spawner>) {
    for one in spawned.read() {
        // one.spawner, one.entity, one.number (1 for the spawner's first)
    }
    for one in gone.read() {
        // one.spawner, one.entity: it was despawned
    }
    for spawner in &spawners {
        // spawner.made, spawner.gone, spawner.alive() (the entities), spawner.finished()
    }
}
```

A game removes a bot the usual way: `commands.entity(bot).despawn()`. The spawner
notices.

- With `SpawnRespawn` **off** (the default) the dead stay dead: the spawner makes
  `SpawnCount` in all. In the example the game removes one guard at frame 150; the
  spawner had made two (its limit alive), so it makes its third and last. The checks:
  `made == 3`, `gone == 1`, never more than 2 alive, two guards left.
- With `SpawnRespawn` **on**, one that is gone does not count: the spawner keeps
  `SpawnCount` of them in the world (or `SpawnMaxAlive`, if that is fewer) for ever.

To keep the dead dead across a level reload, remember it in the game (a resource
with the spawner's name) and despawn the spawner when the level arrives: a spawner is
a component like any other.

## Characters with bones

`Model::character("Guard")` loads `characters/CH_Guard.scn` the same way
`Model::prop` loads a prop: the same loader, the same spawn. The example uses a prop
(two boxes) as the figure. A boned `CH_` file spawned through `Model` has **not been
run** yet in an example; nothing in the code treats it differently from
`Scenes::load("characters/..")`, which `examples/character` uses.

## Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| `SpawnMaxAlive` 2 → 3 | All three are alive at once before the game removes one. The check "it never had more alive than its limit" fails: most alive is 3 |
| `SpawnRespawn` on | The same picture here: three made, one gone, two alive (the limit). But the spawner is never `finished()`: every one the game removes is made again. The check "...and made its count in all" fails on that |
| Remove `Speed` from `Nest` | Its guards walk at the kind's default, 2 |
| Delete `.property::<Spawner>("Spawner")` | `Nest` is a plain empty: nothing is made. The panel says under the property: "This game does not read it. In Rust: `app.property::<Spawner>("Spawner")`" |

Next: [The list file](list-file.md)
