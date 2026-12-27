# Spawners and bots

A **bot** is a character the game moves by itself: a guard, a villager, a rival. Here
a bot is nothing special: it is a [kind](kinds.md) whose `setup` gives the entity a
`MoveIntent` (so the engine walks it) and the game's own component for its thinking.

A **spawner** makes objects of a kind where it stands, over time.

The example is the kind `Guard` and the empty `Nest` in
[`examples/workflow`](example.md#the-workflow-example).

![The yard: a guard on its round at the back, two of the spawner's guards standing at the right, crates, lamps and an open door](../images/examples/workflow.png)
*The guard at the back walks its round; the two at the right came from the spawner.*

## A bot is a kind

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

The figure, the walk and the turning are the engine's; the `Guard` component is the
bot's "brain". One system works it. It decides; the engine moves:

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

`head_for` writes "walk that way" into the intent and answers how far it still is.
`MoveIntent` is the same component a player's stick writes to
([Characters moved by intent](../characters/intent.md)): a bot is a character whose intent comes
from code. A bot that also sees the player and gives chase is built up step by step in
[ECS and state machines](../ecs/the-bot.md).

## Bots with bones

A guard's figure is a character: the collection `CH_Guard`, one mesh on three bones
(the hips and two legs) with two animations, `Walk` and `Idle`. `Model::character`
loads `characters/CH_Guard.scn` and spawns it under the guard, bones and all. The
file is read once, however many guards there are; every guard gets entities of its own
for the bones and an [`AnimationPlayer`](../reference.md#animationplayer) of its own,
**on the guard's entity**. So the kind's system reaches the player with an ordinary
query:

From `examples/workflow/src/kinds/guard.rs`, lines 133-150:

```rust
/// Every frame, for every guard: the animation for what it is doing. The player is on
/// the guard itself, put there when its figure was spawned, so each guard has one.
fn animate(
    scenes: Res<Scenes>,
    mut guards: Query<(&MoveIntent, &mut AnimationPlayer), With<Guard>>,
) {
    for (intent, mut player) in &mut guards {
        let name = if intent.wish == Vec2::ZERO {
            "Idle"
        } else {
            "Walk"
        };
        let wanted = scenes.animation(player.scene(), name);
        if wanted.is_some() && player.playing() != wanted {
            player.play(wanted.unwrap_or(0)).repeat = true;
        }
    }
}
```

A guard has no player in the frame its `setup` runs: the figure is spawned a moment
later (it has a [`Ready`](kinds.md#the-order-things-happen-in) of its own). The query above simply does not match
until then.

To keep the first guard from stopping the game while the file is read, read it at
startup:

From `examples/workflow/src/lib.rs`, lines 223-226:

```rust
// The guards' figure is read now, not when the first guard appears.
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
vertex groups, and the animations as NLA tracks ([Animation](../animation.md)).
`KindInfo::model("CH_Guard")` makes **Add → bevy-ps2 → Guard** place a copy of it to
look at ([Placing copies](copies-and-rules.md#placing-copies-of-a-prop)).

### Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Take `animate` out of the guard's systems | Every guard stands in its rest pose and slides along: `player times [0.0, 0.0, 0.0]`. Three checks fail ("each has a player of its own: ... plays Walk", "each animates in its own time", "the bones moved") |
| Delete the `scenes.load("characters/CH_Guard.scn", ..)` lines in `setup` | Nothing changes in what is checked: the file is read when the first guard appears instead. On a console that is a pause in the middle of play |
| Set `Facing` on `Nest` to another direction | The spawned guards look that way; the guard placed in the level keeps the default. See [Vector fields](fields.md#which-way-is-up) for the axes |

## Counting them, and keeping the dead dead

A spawner tells what it does with two messages: `Spawned` (its `spawner`, the new
`entity`, and `number`: 1 for the spawner's first) and `SpawnedGone` (its `spawner`,
and the `entity` that was despawned). The component itself can be asked too:
`spawner.made`, `spawner.gone`, `spawner.alive()` (the entities) and
`spawner.finished()`. The example counts all of it:

From `examples/workflow/src/lib.rs`, lines 230-244:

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
    log.gone += gone.read().count() as u32;
    for spawner in &spawners {
        log.most_alive = log.most_alive.max(spawner.alive().len());
    }
}
```

A game removes a bot the usual way, with `despawn()`. The spawner notices:

From `examples/workflow/src/lib.rs`, lines 275-289:

```rust
/// The game takes one of the spawner's guards away, once: the spawner makes its last.
fn remove_one(
    mut commands: Commands,
    stats: Res<FrameStats>,
    spawners: Query<&Spawner>,
    mut log: ResMut<Log>,
) {
    if stats.frame < REMOVE_AT || log.removed {
        return;
    }
    if let Some(&first) = spawners.iter().find_map(|spawner| spawner.alive().first()) {
        commands.entity(first).despawn();
        log.removed = true;
    }
}
```

- With `SpawnRespawn` **off** (the default) the dead stay dead: the spawner makes
  `SpawnCount` in all. In the example the game removes one guard at frame 150; the
  spawner had made two (its limit alive), so it makes its third and last. The checks:
  `made == 3`, `gone == 1`, never more than 2 alive, two guards left.
- With `SpawnRespawn` **on**, one that is gone does not count: the spawner keeps
  `SpawnCount` of them in the world (or `SpawnMaxAlive`, if that is fewer) for ever.

To keep the dead dead across a level reload, remember it in the game (a resource
with the spawner's name) and despawn the spawner when the level arrives: a spawner is
a component like any other.

## Making one in code

Without a spawner, `commands.spawn_kind(name, place, properties)` makes one object of a
kind and returns its entity. `examples/city` makes its player so, once the ground it
stands on is there:

From `examples/city/src/lib.rs`, lines 270-274:

```rust
let player = commands.spawn_kind(
    "Player",
    Transform::from_translation(START),
    Properties::default(),
);
```

The third argument holds the values this one sets itself:
`Properties::default().with("Speed", 3.0)`. This is Godot's `scene.instantiate()`
followed by setting exported variables.

## The `Spawner`, `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive`, `SpawnScatter` and `SpawnRespawn` properties

### What it does

Makes objects of a kind where the object stands: how many, how often, how many at once,
how far apart, and whether the dead come back.

### Where to put it in Blender

On an **empty**. In the add-on: **Add a property → Spawner**, then pick the kind; the
other five are in the panel under it. By hand: Object tab → Custom Properties → New,
`Spawner` as a String.

![Nest: Spawner = Guard, and Speed handed to each guard](../images/workflow/panel-spawner.png)

The game registers it once:

From `examples/workflow/src/lib.rs`, line 181:

```rust
.property::<Spawner>("Spawner")
```

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Spawner` | the name of a kind | not there: no spawner | What it makes |
| `SpawnCount` | whole number | 1 | How many in all. 0: no end |
| `SpawnEvery` | seconds | 0 | The pause between two. 0: one a frame, as fast as the other limits allow |
| `SpawnMaxAlive` | whole number | 0 | How many may be alive at once. 0: no limit |
| `SpawnScatter` | metres | 0 | They appear within this distance of the spawner. 0: on it |
| `SpawnRespawn` | switch | off | Whether one that is gone is made again |

### What it becomes in the game

The component [`Spawner`](../reference.md#spawner) on the empty's entity.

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
spawners. The build catches the same mistake earlier ([Checks](checks.md#checks)).

### Example

The empty `Nest` of the yard, as the example's asset script writes it:

From `examples/workflow/make-assets.py`, lines 272-275:

```python
yard.node(
    "Nest", (4.0, 0.0, -1.0),
    extras={"Spawner": "Guard", "SpawnCount": 3, "SpawnEvery": 0.5, "SpawnMaxAlive": 2, "SpawnScatter": 2.0, "Speed": 1.5, "Facing": [1.0, 0.0, 0.0]},
)
```

Three guards in all, half a second apart, two at a time, within two metres; each walks
at 1.5 and looks along the game's +X.

### The same from code

The component has a field for each property. The engine's own test spawns one that keeps
two bots in the world:

From `crates/bevy_ps2/src/spawner.rs`, lines 345-359:

```rust
let spawner = app
    .world_mut()
    .spawn((
        Spawner {
            count: 4,
            every: 1.0,
            max_alive: 2,
            radius: 3.0,
            ..Spawner::new("Bot")
        },
        Transform::from_xyz(10.0, 0.0, 0.0),
        ChildOf(level),
        Properties::default()
            .with("Speed", 5.0)
            .with("SpawnCount", 4.0),
```

`Spawner::new("Guard")` alone makes one guard, at once, and rests. A spawner added in
code needs no `app.property` line.

### What the converter and the loader do

1. **Build**: `check_object` in `tools/props.py` compares `Spawner` with the game's
   kinds: a name that is none of them stops the build, as a wrong `Kind` does. The
   values go into the scene file as text and numbers.
2. **Spawn**: `Spawner::from_property` in `crates/bevy_ps2/src/spawner.rs` reads the
   kind's name and the five numbers beside it. A number below 0 counts as 0.
3. **Every frame** after the game's `Update`, `job` in the same file counts the ones
   that are gone, and makes one more if the count, the limit and the pause allow it: at
   most one a frame for each spawner. With `SpawnScatter` they stand on a ring that
   turns, not at random, so a run repeats.

### Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| `SpawnMaxAlive` 2 → 3 | All three are alive at once before the game removes one. The check "it never had more alive than its limit" fails: most alive is 3 |
| `SpawnRespawn` on | The same picture here: three made, one gone, two alive (the limit). But the spawner is never `finished()`: every one the game removes is made again. The check "...and made its count in all" fails on that |
| Remove `Speed` from `Nest` | Its guards walk at the kind's default, 2 |
| `Spawner` = `Gard` (with `unknown_kind = "warn"`, or the build stops) | The game prints `Kind: there is no kind called 'Gard'` once. Nothing is made: `spawner Some((0, 0, 0)), spawned 0`, and `Nest` has an `UnknownKind("Gard")` |
| Delete `.property::<Spawner>("Spawner")` | `Nest` is a plain empty: nothing is made. The panel says under the property: "This game does not read it. In Rust: `app.property::<Spawner>("Spawner")`" |
| `SpawnCount` 3 → 0 | No end: the spawner is never `finished()`, and makes one more whenever one goes. The example removes only one, so the picture is the same: `spawner Some((3, 1, 2))`. Two checks fail, the one that reads the count and "...made its count in all" |
| `SpawnEvery` 0.5 → 5 | The second guard comes five seconds after the first. When the checks run it has made two and the first is gone: `spawner Some((2, 1, 1))`. Five checks that expect more guards fail |
| `SpawnScatter` 2 → 0 | All of them appear on the very spot of `Nest`. The check that reads the settings fails; everything else is as before |
| Remove `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive` and `SpawnScatter` | The defaults: one guard, once. The game removes it at frame 150 and none follows: `spawner Some((1, 1, 0))`. Six checks fail |

### Common mistakes

- **Nothing is made**: the game has no `.property::<Spawner>("Spawner")`, or the kind's
  name is misspelt (the game prints it).
- **Only one comes**: `SpawnCount` is 1 unless it is set.
- **The spawned guards do not walk a round**: a field that names objects is not handed
  on. Give them points in code, when `Spawned` is read.
- **They all stand in one place**: `SpawnScatter` is 0.

### Used in

Every example in which `"Spawner"` or `Spawner` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `"Spawner"` in `examples/city/assets/levels/LVL_City_0x0.glb`; `Spawner` at `examples/city/src/lib.rs` line 166 | The crowds: each makes three pedestrians within a few metres of it |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `"Spawner"` at `examples/thicket/make-assets.py` line 210; `Spawner` at `examples/thicket/src/lib.rs` line 120 | The burrow: three beetles, one every two seconds, two alive at most |
| [`workflow`](example.md#the-workflow-example) | `"Spawner"` at `examples/workflow/make-assets.py` line 274; `Spawner` at `examples/workflow/src/lib.rs` line 181 | `Nest` makes three guards, two at a time, and hands them its `Speed` |

### Limits and messages

- `Kind: there is no kind called 'Gard'`: printed once by the game for each spawner.
- One spawner makes at most one a frame.
- Console status: **passed on a console**, in `workflow` and `city` (27 December 2026).

Next: [The list file and the checks](checks.md).
