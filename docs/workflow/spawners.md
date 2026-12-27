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
        Model::character("Guard"),                                       // its figure: CH_Guard, with bones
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

References are the exception: a field that names another object (`Round`) is not
handed on, because what a spawner makes belongs to no scene in which the name could be
looked up. The example's spawned guards have no round, and stand.

**A spawner whose kind the game does not have makes nothing.** It gets an
[`UnknownKind`](../reference.md#unknownkind) with the name it asked for, the game
prints `Kind: there is no kind called 'Gard'` once, and the spawner waits: `made`
stays 0 and it is never `finished()`. `Query<(&UnknownKind, &Spawner)>` finds such
spawners. The build catches the same mistake earlier ([Checks](validation.md)).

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

## Bots with bones

A guard's figure is a character: the collection `CH_Guard`, one mesh on three bones
(the hips and two legs) with two animations, `Walk` and `Idle`. `Model::character`
loads `characters/CH_Guard.scn` and spawns it under the guard, bones and all. The
file is read once, however many guards there are; every guard gets entities of its own
for the bones and an [`AnimationPlayer`](../reference.md#animationplayer) of its own,
**on the guard's entity**. So the kind's system reaches the player with an ordinary
query:

```rust
// examples/workflow/src/kinds/guard.rs
fn animate(scenes: Res<Scenes>, mut guards: Query<(&MoveIntent, &mut AnimationPlayer), With<Guard>>) {
    for (intent, mut player) in &mut guards {
        // Walking if it wants to go somewhere, looking about if not.
        let name = if intent.wish == Vec2::ZERO { "Idle" } else { "Walk" };
        let wanted = scenes.animation(player.scene(), name);
        if wanted.is_some() && player.playing() != wanted {
            player.play(wanted.unwrap_or(0)).repeat = true;
        }
    }
}
```

A guard has no player in the frame its `setup` runs: the figure is spawned a moment
later (it has a [`Ready`](order.md) of its own). The query above simply does not match
until then.

To keep the first guard from stopping the game while the file is read, read it at
startup:

```rust
// examples/workflow/src/lib.rs, in setup
if let Err(error) = scenes.load("characters/CH_Guard.scn", &mut display, &mut meshes) {
    println!("CH_Guard: {error:?}");
}
```

What the example checks, for the guard placed in the level and the two the spawner
made:

```
bots 3, player times [0.059997477, 0.5399965, 0.17999758], legs walking 0.28418982 standing 0, hips standing 0.124674715
  ok    every guard, placed or spawned, has the boned figure: a mesh with a Skin under it
  ok    each has a player of its own: the one on its round plays Walk, the spawned ones Idle
  ok    each animates in its own time: no two players are at the same moment
  ok    the bones moved: the walker's legs swung, the standing ones' hips turned and their legs did not
```

In Blender the character is an ordinary `CH_` collection: an armature, a mesh with
vertex groups, and the animations as NLA tracks ([More for models](../models.md)).
`KindInfo::model("CH_Guard")` makes **Add → bevy-ps2 → Guard** place a copy of it to
look at ([Placing copies](addon-copies.md)).

## Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| `SpawnMaxAlive` 2 → 3 | All three are alive at once before the game removes one. The check "it never had more alive than its limit" fails: most alive is 3 |
| `SpawnRespawn` on | The same picture here: three made, one gone, two alive (the limit). But the spawner is never `finished()`: every one the game removes is made again. The check "...and made its count in all" fails on that |
| Remove `Speed` from `Nest` | Its guards walk at the kind's default, 2 |
| `Spawner` = `Gard` (with `unknown_kind = "warn"`, or the build stops) | The game prints `Kind: there is no kind called 'Gard'` once. Nothing is made: `spawner Some((0, 0, 0)), spawned 0`, and `Nest` has an `UnknownKind("Gard")` |
| Take `animate` out of the guard's systems | Every guard stands in its rest pose and slides along: `player times [0.0, 0.0, 0.0]`. Three checks fail ("each has a player of its own: ... plays Walk", "each animates in its own time", "the bones moved") |
| Delete the `scenes.load("characters/CH_Guard.scn", ..)` lines in `setup` | Nothing changes in what is checked: the file is read when the first guard appears instead. On a console that is a pause in the middle of play |
| Set `Facing` on `Nest` to another direction | The spawned guards look that way; the guard placed in the level keeps the default. See [Vector fields](field-vector.md#which-way-is-up) for the axes |
| Delete `.property::<Spawner>("Spawner")` | `Nest` is a plain empty: nothing is made. The panel says under the property: "This game does not read it. In Rust: `app.property::<Spawner>("Spawner")`" |

Next: [The list file](list-file.md)
