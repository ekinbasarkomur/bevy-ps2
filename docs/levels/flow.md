# Doors and level flow

[Levels and loading](../levels.md) changes levels by calling `Levels` and asking it every
frame how far it is. This page does the same with *components put on entities* and
*messages that say what happened*. A door then needs no code of its own, and the game's
state machine has something to follow. It sits on top of `Levels`; nothing in that chapter
changes.

In this page:

- [Level flow by components and messages](#level-flow-by-components-and-messages): a door,
  who may use it, where they arrive, the phase and the messages, the game's states, a fade.
- [The `LevelExit` property](#the-levelexit-property): a door made in Blender.
- [The `doors` example](#the-doors-example): two levels and a door in each.

## Level flow by components and messages

A walk from a hall into a yard and back is the commonest thing a game with levels does.
With level flow it is a door in each level and two components on the player:

| You want | Put |
|---|---|
| A door, a pit, the edge of the map: a way to another level | [`LevelExit`](../reference.md#levelexit) on a trigger |
| To say who may use it | [`Traveller`](../reference.md#traveller) on the player |
| A thing on a named spawn point when a level arrives | [`PlaceAtSpawn`](../reference.md#placeatspawn) on it |
| A fade round the change | the [`LevelFade`](../reference.md#levelfade) resource |
| To know what is going on | the [`LevelPhase`](../reference.md#levelphase) resource, and the messages below |

### A door

In `examples/doors` each level has one object called `Door`, an empty in the doorway with
three custom properties:

From `examples/doors/make-assets.py`, lines 98-101:

```python
            "name": "Door",
            "translation": [0.0, 1.0, -5.0],
            "scale": [3.0, 1.0, 0.4],
            "extras": {"Trigger": 1, "LevelExit": door[0], "SpawnAt": door[1]},
```

(This is the script that makes the example's levels; in Blender the same three are typed
into the object's panel.) `door[0]` is the level the door leads to and `door[1]` the spawn
point to arrive at: `"Yard"` and `"from hall"` in the hall. One line of the app makes a
`LevelExit` component of them, for every door of every level:

From `examples/doors/src/lib.rs`, line 165:

```rust
        .property::<LevelExit>("LevelExit")
```

The player is spawned once, before the first level is asked for, so it belongs to no level
and stays:

From `examples/doors/src/lib.rs`, lines 196-204:

```rust
    commands
        .spawn((
            Player,
            Traveller,
            PlaceAtSpawn::new("start"),
            Character::default(),
            Collider::sphere(0.4).with_offset(Vec3::Y * 0.5),
            Transform::IDENTITY,
        ))
```

From `examples/doors/src/lib.rs`, line 234:

```rust
    levels.switch_to("Hall");
```

- `Traveller` says that this entity may use doors. An enemy, a crate or a bullet that
  overlaps a door does nothing.
- `PlaceAtSpawn::new("start")` puts it on the hall's spawn point `start` when the hall
  arrives. Then the engine removes the component.
- The `Collider` is what the door notices. Both need one.
- `switch_to("Hall")` asks for the first level, as always.

That is the whole of it. When the player's collider begins to overlap the door's:

1. `LevelExitTaken` is sent, with the door and who took it. The phase is `FadingOut`.
2. The engine calls `levels.switch_to("Yard")` as you would, and puts a
   `PlaceAtSpawn("from hall")` on the player. The phase is `Loading`. `LevelUnloaded` is
   sent when the hall has gone.
3. The yard arrives. `LevelLoaded` is sent, and the player is put on the spawn point: its
   place and its turn; its scale stays. The phase is `FadingIn`.
4. The phase is `Idle` again, and doors are open again.

Rules worth knowing:

- **Their layers and masks must make them a pair**
  ([Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers)).
  The door is usually a trigger.
- **A door fires once**, when the overlap begins, and only in the phase `Idle`. A player
  who arrives standing inside a door does not go straight back: it has to walk out and in
  again.
- **The traveller must not belong to a level**, or it goes with the level it leaves. Spawn
  it before the first `switch_to`, and do not make it a child of the level's root.

### Things on spawn points: `PlaceAtSpawn`

`PlaceAtSpawn` also works by itself, on anything. In `doors` a red pole stands on the first
spawn point of whatever level is in play. It asks again each time a level arrives:

From `examples/doors/src/lib.rs`, lines 278-291:

```rust
    for level in loaded.read() {
        // ...
        for pole in &poles {
            commands.entity(pole).insert(PlaceAtSpawn::first());
        }
```

(The lines left out spawn a cart.) `PlaceAtSpawn::first()` is the level's first spawn point,
whatever its name; `PlaceAtSpawn::new(name)` is the one `Scenes::spawn_point` knows by that
name ([Spawn points](placing.md#spawn-points)). Put on while a level is in play, the thing is
moved before the game's next `Update`; put on while a level is loading, it waits for the
level. That makes "back to the last checkpoint" one `insert`. If the level has no spawn point
of that name, the thing stays where it is and a line is printed.

### The phase and the messages

[`LevelPhase`](../reference.md#levelphase) is a resource to read. A game without states of
its own asks `*phase == LevelPhase::Idle` before it lets anybody move.

| Phase | Meaning | Left when |
|---|---|---|
| `Idle` | A level is in play, or none was asked for; doors are open | A door is taken, or `switch_to` is called |
| `FadingOut` | A door was taken; the screen is being covered | The screen is covered (one frame without a fade) |
| `Loading` | The old level is gone, the new one is coming in; `levels.progress()` says how far | The level has arrived, or failed: `levels.error()` |
| `FadingIn` | The level is in, things are on their spawn points; the screen clears | The fade has finished (one frame without a fade) |

The phases always come in this order, and each lasts at least one frame. A switch asked for
with `levels.switch_to` goes `Idle` → `Loading` → `FadingIn` → `Idle`.

| Message | Sent when | Fields |
|---|---|---|
| [`LevelExitTaken`](../reference.md#levelexittaken) | A traveller has walked into a door | `exit`, `traveller` |
| [`LevelUnloaded`](../reference.md#levelunloaded) | The level in play has gone | `level`: its name |
| [`LevelLoaded`](../reference.md#levelloaded) | A level has arrived and things are on their spawn points | `level`, `scene`, `root` |
| [`LevelPhaseChanged`](../reference.md#levelphasechanged) | The phase has changed | `from`, `to` |

`LevelLoaded` is the place to furnish a level. `doors` puts a cart into each one:

From `examples/doors/src/lib.rs`, lines 278-288:

```rust
    for level in loaded.read() {
        // Loaded while this level is in play, so it belongs to it and goes with it; as
        // a child of the level's root the cart goes with it too.
        let cart = meshes.add(Mesh::cube(0.6));
        commands.spawn((
            Cart,
            Collider::sphere(0.3),
            Mesh3d::new(cart, Color(90, 140, 230)),
            Transform::from_translation(CART_FROM),
            ChildOf(level.root),
        ));
```

`level.root` is the level's root entity: as its child the cart leaves with the level. The
mesh was loaded while the level is in play, so it goes with it too
([the rule](../levels.md#the-rule-what-is-unloaded)).

**How long they stay.** `LevelExitTaken`, `LevelUnloaded` and `LevelPhaseChanged` are
ordinary messages: there for the frame they were sent in and the one after. Read them in a
system that runs every frame. `LevelLoaded` stays **until its level goes**, and each reader
gets it once. So a system that does not run while a level comes in still learns of it:

From `examples/doors/src/lib.rs`, lines 307-312:

```rust
/// Runs only while the game plays, two frames after the level arrived: its
/// `LevelLoaded` is still there to read, once.
fn greet(mut loaded: MessageReader<LevelLoaded>, mut log: ResMut<Log>) {
    for level in loaded.read() {
        log.greeted.push(level.level.clone());
    }
```

`greet` has `run_if(in_state(Game::Playing))`, and that state begins only when the phase is
`Idle` again. It still gets every level, once.

**When they arrive.** The level flow is one of the engine's early jobs: it runs in
`PreUpdate`, right after `Levels` has done its part of the frame. A system in `Update` reads
a message in the frame it was sent, and `LevelPhase` never changes in the middle of
`Update`. In the frame a level arrives, things are already on its spawn points when your
`Update` systems run.

**The messages need registering.** The first `LevelExit` or `PlaceAtSpawn` of a game
registers the four messages and inserts `LevelPhase`. A game whose systems read them before
that, or that only wants the messages for its own `switch_to` calls, adds
[`LevelFlowPlugin`](../reference.md#levelflowplugin), which does it when the app is built:

From `examples/doors/src/lib.rs`, lines 148-153:

```rust
        .add_plugins((
            Ps2Plugin,
            UiPlugin,
            LevelFlowPlugin,
            bevy_state::app::StatesPlugin,
        ))
```

### The game's own states follow

Which screen a game is on is a Bevy state of the game's ([States](../lifecycle/states.md)).
The engine does not know that type. The game maps the phase to its states in one system:

From `examples/doors/src/lib.rs`, lines 246-255:

```rust
/// The game's state follows the level flow: one arm for each phase.
fn follow(mut changes: MessageReader<LevelPhaseChanged>, mut next: ResMut<NextState<Game>>) {
    for change in changes.read() {
        next.set(match change.to {
            LevelPhase::FadingOut => Game::Leaving,
            LevelPhase::Loading => Game::Loading,
            LevelPhase::FadingIn => Game::Arriving,
            LevelPhase::Idle => Game::Playing,
        });
    }
```

From `examples/doors/src/lib.rs`, lines 169-180:

```rust
        .add_systems(PreUpdate, follow.after(Ps2Systems::EarlyJobs))
        .add_systems(OnEnter(Game::Loading), loading_word)
        .add_systems(OnEnter(Game::Playing), begin_play)
        .add_systems(
            Update,
            (
                arrive,
                (walk, roll, greet).run_if(in_state(Game::Playing)),
                note,
                hud,
            ),
        )
```

`follow` is in `PreUpdate` because Bevy changes states between `PreUpdate` and `Update`.
`.after(Ps2Systems::EarlyJobs)` puts it after the engine's early jobs
([`Ps2Systems`](../reference.md#ps2systems)), and so after the level flow. The game's
`Update` systems then run in the new state in the very frame the phase changed. In `Update`
it works too, one frame later. The frames of a level change, one by one, are in
[Levels in the cycle](../lifecycle/levels.md).

Everything else hangs on the state: the character walks only in `Game::Playing`, and the word
LOADING belongs to `Game::Loading` and goes with it. A game with fewer states maps several
phases to one of them.

### A fade round the change

From `examples/doors/src/lib.rs`, lines 155-158:

```rust
        .insert_resource(LevelFade {
            color: Color(0, 0, 0),
            seconds: 0.25,
        })
```

With this resource, and `UiPlugin` (the [fade](../ui/screens.md#fades-between-screens) is
its), taking a door covers the screen first. The phase stays `FadingOut` until nothing of the
game can be seen, the level changes behind it, and the screen clears in `FadingIn`. Without
the resource the level changes at once. The fade is only put round a `LevelExit`: a switch
your code asks for with `levels.switch_to` is yours to cover. A loading screen that should be
seen during the change needs a place above the fade:

From `examples/doors/src/lib.rs`, lines 258-265:

```rust
/// The loading screen: one word, above the fade, gone when the state is left.
fn loading_word(mut commands: Commands) {
    commands.spawn((
        Text::new("LOADING", 3, Color(255, 232, 150)),
        Transform::from_xyz(0.0, 0.0, Fade::Z + 1.0),
        DespawnOnExit(Game::Loading),
    ));
}
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `LevelExit::new(to, at)` | | A door to the level `to` (the name `switch_to` takes), arriving at its spawn point `at`. An empty `at` is the level's first spawn point |
| `Traveller` | not there: may not use doors | Marks who may |
| `PlaceAtSpawn::new(name)`, `PlaceAtSpawn::first()` | | Puts the entity on that spawn point once, then goes |
| `LevelFade { color, seconds }` | no resource: no fade. `LevelFade::default()` is black, 0.25 | The colour, and how long each way; 0 or less is no fade |
| `LevelPhase` | `Idle` | Read it, do not write it |
| `LevelFlowPlugin` | not needed when a `LevelExit` or `PlaceAtSpawn` comes first | Registers the messages when the app is built |

### Try changing

Edits to `examples/doors/src/lib.rs`: `./x pc doors --run` to look (F1 lets it play by
itself), `./x pc doors --test` for its 16 checks, `git checkout examples/doors` to put the
file back.

| Change | What you see | What the checks report |
|---|---|---|
| Delete `Traveller,` in `setup` | The player walks into the doorway of the hall and nothing happens | 5 passed, 11 failed, "the walk went through three doors and arrived four times" first: the test gives up after 1500 frames with no door taken |
| `PlaceAtSpawn::new("start")` becomes `PlaceAtSpawn::new("Start")` | The game begins with the player in the middle of the hall, where it was spawned, and prints `PlaceAtSpawn: the level has no spawn point called 'Start'`. Names are compared exactly | 15 passed, 1 failed: "at each arrival the traveller stood on the spawn point the door named" |
| Delete the `.insert_resource(LevelFade { .. })` | The level changes with a cut. The four phases still come, the two fades one frame each: the same walk takes 346 frames and not 418 | 15 passed, 1 failed: "each level went while the fade covered the screen" |
| `seconds: 0.25,` becomes `seconds: 2.0,` | Two seconds to black and two back, at every door (940 frames for the walk) | All 16 checks pass |
| `follow.after(Ps2Systems::EarlyJobs)` becomes `follow` | Nothing you would notice: the game's state is one frame behind the phase, 14 times in the walk. The order is now Bevy's choice | 15 passed, 1 failed: "ordered after the engine's early jobs, the state changed in the very frame the phase did" |
| The same line becomes `.add_systems(Update, follow)` | The same, one frame behind | The same check fails |
| Give the cart a `Traveller,` too (below `Cart,` in `arrive`) | The cart takes doors as well: the level changes when it reaches one, whether the player is there or not | 11 passed, 5 failed, among them "every one of them was taken by the Traveller" and "at each arrival the traveller stood on the spawn point the door named" |

### Common mistakes

- **The program stops at the start with a message about `Messages<LevelLoaded>`**: a
  system reads the messages before the first `LevelExit` or `PlaceAtSpawn` exists. Add
  `LevelFlowPlugin`.
- **The player walks through the door and nothing happens**: it has no `Traveller` or no
  `Collider`, the layers and masks do not pair, or the app lacks
  `.property::<LevelExit>("LevelExit")`.
- **The player is gone in the second level**: it was spawned after the first `switch_to`
  under the level's root, or its model was loaded then. Load and spawn what stays first.
- **The player arrives at the wrong place, and `PlaceAtSpawn: the level has no spawn point
  called ..` is printed**: names are compared exactly, capitals included.
- **The phase messages are missed**: a reader with a `run_if` sleeps through them. Only
  `LevelLoaded` waits.
- **The loading screen cannot be seen**: it is behind the fade. Give it a `z` above
  `Fade::Z`.

### Used in

Every example in which `LevelExit`, `Traveller`, `PlaceAtSpawn`, `LevelLoaded`,
`LevelPhase` or `LevelFlowPlugin` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bot`](../ecs/the-bot.md#the-bot-example) | `LevelLoaded` at `examples/bot/tests/guide.rs` line 692 | Only in a page's snippet, compiled as a test: a system that reads the message and does nothing |
| [`doors`](#the-doors-example) | `LevelExit` at `examples/doors/src/lib.rs` line 165; `Traveller` at line 199; `PlaceAtSpawn` at line 200; `LevelLoaded` at line 271; `LevelPhase` at line 108; `LevelFlowPlugin` at line 151 | Everything of this section: the doors, the traveller, the start, the phases and every message |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `LevelLoaded` at `examples/lifecycle/tests/pages.rs` line 261; `LevelFlowPlugin` at line 250 | In a page's snippet, compiled as a test: enemies are spawned for each level that arrives |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `LevelLoaded` at `examples/thicket/src/lib.rs` line 422; `LevelFlowPlugin` at line 95 | The garden has no way out; `LevelLoaded` tells `arrive` that it is there |
| [`workflow`](../workflow/example.md#the-workflow-example) | `LevelLoaded` at `examples/workflow/src/lib.rs` line 147; `LevelFlowPlugin` at line 168 | Adds the plugin and notes when `LevelLoaded` arrives beside the messages of its kinds |

### What it costs

Console status: **passed on a console**, in `doors` (27 December 2026)
(`console-todo/level-flow.md` says what to look at). It is one job, in the program only if the
game names `LevelExit`, `PlaceAtSpawn` or `LevelFlowPlugin`; `hello`, `quads` and `rally`,
which name none of them, did not grow by it. Each frame it compares a counter, looks at the
frame's new overlaps and at the entities that carry a `PlaceAtSpawn` (none, mostly). Nothing
is allocated per frame: the names in the messages are copied when a level comes or goes.

## The `LevelExit` property

### What it does

Makes an object of a level a door to another level. A second property on the same object,
`SpawnAt`, says at which spawn point of that level to arrive.

### Where to put it in Blender

On an **object** of a level, usually an empty (Add > Empty > Plain Axes) scaled to the size
of the doorway: Object tab → Custom Properties → New, type **String**. The object needs the
[`Trigger` property](../collision/colliders-and-triggers.md#the-trigger-property) too: it
makes the collider that notices the player.

### Value and default

| Property | Value | Default |
|---|---|---|
| `LevelExit` | Text: the level's name without `LVL_` (`Yard` for `LVL_Yard`) | Not there: no door |
| `SpawnAt` | Text: the name of a spawn point of that level (`from hall`) | Left out: the level's first spawn point |

### What it becomes in the game

The component [`LevelExit { to, at }`](../reference.md#levelexit) on the object's entity,
in a game that says `.property::<LevelExit>("LevelExit")` once. Without that line the property
is only kept in the entity's [`Properties`](../reference.md#properties): the engine does not
make the component by itself.

### Example

The empty `Door` of `examples/doors/assets/levels/LVL_Hall.glb`:

```text
Trigger   = 1
LevelExit = Yard
SpawnAt   = from hall
```

and in `LVL_Yard.glb` an empty with

```text
SpawnPoint = from hall
```

The yard's own door leads back: `LevelExit` = `Hall`, `SpawnAt` = `from yard`.

### The same from code

`LevelExit::new(to, at)` beside a trigger collider. No example makes a door in code; the
engine's own test shows that the two are the same:

From `crates/bevy_ps2/src/level_flow.rs`, lines 546-558:

```rust
    fn an_exit_is_read_from_properties() {
        let door = Properties(vec![
            (String::from("Trigger"), Value::Number(1.0)),
            (String::from("LevelExit"), Value::Text(String::from("Yard"))),
            (
                String::from("SpawnAt"),
                Value::Text(String::from("from hall")),
            ),
        ]);
        assert_eq!(
            LevelExit::from_properties(&door),
            Some(LevelExit::new("Yard", "from hall"))
        );
```

For a game that wants to decide per object, `LevelExit::from_properties(&properties)` does by
hand what the line in the app does for all.

### What the converter and the loader do

1. **Export** (Blender): the properties become the node's `extras`:
   `"extras": {"Trigger": 1, "LevelExit": "Yard", "SpawnAt": "from hall"}`.
2. **Build**: `properties_of` in `tools/gltf2scene.py` writes them into the level's scene file
   as names and values. A `LVL_` at the front of the level's name is taken off. It does not
   check that the level or the spawn point exists.
3. **Spawn**: the loader makes the trigger collider from `Trigger`. Then the rule that
   `.property::<LevelExit>("LevelExit")` made calls `LevelExit::from_properties`
   (`crates/bevy_ps2/src/level_flow.rs`), which reads both texts.
4. **In play**: `run` in the same file acts when a `Traveller` begins to overlap the door.
   Only then is the level's file looked for.

### Try changing

In `examples/doors/make-assets.py`, the hall's door is the line `("Yard", "from hall"),`:
the level, then the spawn point. Change it, run the script (`python3
examples/doors/make-assets.py`) and then `./x pc doors --test`. The rows were run with the
property of the object `Door` in `LVL_Hall.glb` changed.

| Change | What happens | What the checks report |
|---|---|---|
| `SpawnAt` missing | The player arrives on the yard's first spawn point, `well` | 15 passed, 1 failed: "at each arrival the traveller stood on the spawn point the door named" |
| `SpawnAt` = `From hall` (a capital) | `PlaceAtSpawn: the level has no spawn point called 'From hall'` is printed, and the player keeps the place it had in the hall. The script never reaches the yard's door from there | 5 passed, 11 failed, "the walk went through three doors and arrived four times" first |
| `LevelExit` = 1, a number | No door. The build says `warning: LVL_Hall: object 'Door': 'LevelExit' should be text, and is 1` | 5 passed, 11 failed, "the walk went through three doors and arrived four times" first |
| `LevelExit` = `LVL_Yard` | Nothing changes: the build takes the prefix off | All 16 checks pass |
| `LevelExit` = `Shed`, a level that does not exist (empty text does the same) | The door is taken, the hall goes, and no level comes: an empty screen. `levels.error()` is set | 4 passed, 12 failed, "no level failed to load" among them |
| `LevelExit` = `Hall`, the level it stands in | The hall goes and comes again. `from hall` is not one of its spawn points, so the player stays where it was, and the message is printed | 5 passed, 11 failed, "the walk went through three doors and arrived four times" first |
| `LevelExit` missing | A trigger that the game may use for something else; not a door | 5 passed, 11 failed, "the walk went through three doors and arrived four times" first |
| `Trigger` missing | Not a door either: without a trigger there is nothing to walk into | 5 passed, 11 failed, "the walk went through three doors and arrived four times" first |

### Common mistakes

- **The door does nothing**: the app does not register the property, the object has no
  `Trigger`, or the value is a number and not text.
- **The game goes to an empty screen**: the level named does not exist. `levels.error()`
  says so; show it.
- **The player arrives at the first spawn point and not at the one meant**: `SpawnAt` is
  missing or not text.

### Used in

Every example in which `"LevelExit"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`doors`](#the-doors-example) | `"LevelExit"` at `examples/doors/make-assets.py` line 101 | On the doorway of each level: `Yard` in the hall, `Hall` in the yard |

### Limits and messages

- Console status: **passed on a console**, in `doors` (27 December 2026).
- One line is printed for a wrong `SpawnAt`: `PlaceAtSpawn: the level has no spawn point
  called '..'`.
- In a game with a [list file](../workflow/checks.md#without-a-list-file), as `doors` is, the build warns about a value that
  is not text: `'LevelExit' should be text, and is 1`. The exporter must have
  **Include → Custom Properties** on, or they do not arrive.

## The `doors` example

### What it shows

Two small levels, a hall and a yard, with a doorway in each, and a character that walks
through them. No system of the game switches a level: the doors do. The game's own state
follows the phase, and a line of text shows both as they change. A cart rolls into every
doorway to show that only a `Traveller` takes a door.

### Picture

![A green floor with a grey doorway at its far end, a yellow character with a pale head on the left, a red pole on the right, a blue cart beside the doorway; the text on top reads YARD, IDLE / PLAYING, DOORS 1](../images/examples/doors.png)
*The yard, just after the first door: the character on `from hall`, the pole on `well`, the
yard's first spawn point.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc doors --run` |
| In a browser | `./x web doors --run` |
| On a console | `./x ps2 doors --release --run` |
| Its checks | `./x pc doors --test`, `./x web doors --test`, `./x ps2 doors --release --test` |

### Controls

| On the controller | On the keyboard | What it does |
|---|---|---|
| Left stick | W A S D | Walks; up is away from the camera |
| D-pad | Arrow keys | The same; read when the stick is near its middle |

In the PC's window and on the web page the walk is yours. In a test and on a console a
[recording](../input/more.md#recorded-input-for-tests) holds the stick forward, and the
character walks from door to door; F1 (or "Play by itself" on the page) starts that in the
window.

### Its assets

`examples/doors/make-assets.py` writes both levels, `LVL_Hall.glb` and `LVL_Yard.glb`, as
Blender would export them. Each has a floor and a doorway to see, the object `Ground` with
[`ColliderMarker`](../collision.md#the-collidermarker-property) to walk on, the empty `Door`,
and two spawn points. The character, the pole and the cart are boxes made in code.

| Level | Its door | Its spawn points, in file order |
|---|---|---|
| `Hall` | to `Yard`, `from hall` | `start`, `from yard` |
| `Yard` | to `Hall`, `from yard` | `well`, `from hall` |

### A tour of the source

All of it is `examples/doors/src/lib.rs`.

**The states** are the game's own, one for each phase:

From `examples/doors/src/lib.rs`, lines 76-87:

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    /// A level is coming in.
    #[default]
    Loading,
    /// The level is in and the screen is clearing.
    Arriving,
    /// The player walks.
    Playing,
    /// A door was taken and the screen is going dark.
    Leaving,
}
```

**`main`** adds four plugins (the engine, the interface for the fade, the level flow, Bevy's
states), the fade, and `.property::<LevelExit>`. `follow` runs in `PreUpdate` after the
engine's early jobs ([above](#the-games-own-states-follow)).

**`setup`** spawns the player and the pole ([above](#a-door)), a camera and a line of text,
and asks for the hall. For the test it plays a recording:

From `examples/doors/src/lib.rs`, lines 236-242:

```rust
        // The stick held forward, long enough for the walk the checks look at and a
        // few doors more.
        let mut script = Recording::new().wait(10);
        for _ in 0..8 {
            script = script.stick(0.0, 1.0, 250);
        }
        controllers.play(Port::ONE, script);
```

**`arrive`** runs every frame and does something only when a `LevelLoaded` is there: it
spawns the cart as a child of the level's root and asks for the pole to be placed. For the
checks it also looks whether the player already stands on the spawn point its door named.

**`walk`** moves the character by the stick with one call of `Character::walk`
([The character controller](../characters.md#the-character-controller)). It asks for the
level first and returns when there is none.

**`roll`** pushes the cart into the doorway, where it stays. It has a `Collider` and no
`Traveller`.

**`note`** writes down what the level flow says, for the checks. This is where a second
reader of the same messages shows that every reader gets them all:

From `examples/doors/src/lib.rs`, lines 393-397:

```rust
    for change in phases.read() {
        let before = log.phases.last().copied().unwrap_or_default();
        log.unbroken &= change.from == before;
        log.phases.push(change.to);
    }
```

**`hud`** shows the level, the phase, the state and the number of doors taken.

**`checks`** waits until the game has played 30 frames after the fourth arrival, then compares
the notes with what should have happened.

### What it checks

16 checks (`./x pc doors --test`); the program prints each with `ok` or `FAIL`:

- the walk went through three doors and arrived four times
- LevelLoaded arrived for each level in turn
- LevelUnloaded was sent for each level that went
- each door fired once: three doors, three LevelExitTaken
- every one of them was taken by the Traveller
- the cart, no Traveller, overlapped the door in every level and nothing happened
- the phases went in order: fading out, loading, fading in, idle
- the game's own state followed the phases
- ordered after the engine's early jobs, the state changed in the very frame the phase did
- a reader that runs only while playing still got each level's LevelLoaded, once
- a LevelLoaded is kept only while its level is in play: never more than one at once
- at each arrival the traveller stood on the spawn point the door named
- an empty PlaceAtSpawn put the pole on each level's first spawn point
- each level went while the fade covered the screen
- no level failed to load
- something was drawn

What they prove, by group:

- **The walk and the messages (the first six).** Three doors, four arrivals, and exactly one
  message for each. The cart overlapped a door in all four levels, and no door was taken by
  it.
- **The phases and the states (the next three).** The phases are compared in one go with the
  list that three doors must give. "In the very frame" counts frames in which the game's state
  was not the one that goes with the phase, and wants none: this is what the order after
  `Ps2Systems::EarlyJobs` buys.
- **`LevelLoaded` waits (the next two).** `greet`, which sleeps while a level comes in, got
  each level once; and an old level's message is not left lying about.
- **Spawn points (the next two).** The player is on the right spot in the frame the level
  arrives, not a frame later. The yard's first spawn point, `well`, is named by no door, so
  the pole on it shows that an empty name means "the first".
- **The fade.** Each level went while nothing of the game could be seen.
- The last two are guards: no level failed, and there was a picture.

### Ideas to change

The tables under [the feature](#try-changing) and [the property](#try-changing-1) have the
edits to the doors. These are to the rest of the example:

| Change | What happens | Was it run? |
|---|---|---|
| Delete `DespawnOnExit(Game::Loading),` in `loading_word` | The word LOADING stays on the screen after the first level is in, and one more is added at every door | Run: all 16 checks pass; none looks at the screen's words |
| Delete `.property::<LevelExit>("LevelExit")` in the app | The doorways are still triggers, but no longer doors: the player walks into the first and nothing happens | Run: 5 passed, 11 failed, no door taken in 1500 frames |
| Another place for the yard's `well`: in `make-assets.py`, `(3.0, 0.0, 0.0)` becomes `(-3.0, 0.0, 0.0)`, then run the script | The red pole stands on the other side of the yard; the player does not notice | All 16 checks pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 231 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 149 |
| [Your own properties](../blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 165 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 273 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Hall.glb` |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 201 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.collision` at `src/lib.rs` line 345 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` at `make-assets.py` line 89 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 202; `OverlapStarted` at line 388 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `"Trigger"` at `make-assets.py` line 101; `OverlapStarted` at `src/lib.rs` line 388 |
| [The `Trigger` property](../collision/colliders-and-triggers.md#the-trigger-property) | `"Trigger"` at `make-assets.py` line 101 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 317 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 142 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 143 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 342 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 242 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 238; `self_play` at line 235 |
| [Switching and unloading levels](../levels.md#switching-and-unloading-levels) | `Levels` at `src/lib.rs` line 189 |
| [A loading screen](../levels.md#a-loading-screen) | `Loading` at `src/lib.rs` line 80 |
| [Level flow by components and messages](#level-flow-by-components-and-messages) | `LevelExit` at `src/lib.rs` line 165; `Traveller` at line 199; `PlaceAtSpawn` at line 200; `LevelLoaded` at line 271; `LevelPhase` at line 108; `LevelFlowPlugin` at line 151 |
| [The `LevelExit` property](#the-levelexit-property) | `"LevelExit"` at `make-assets.py` line 101 |
| [Spawn points](placing.md#spawn-points) | `.spawn_point` at `src/lib.rs` line 294 |
| [The `SpawnPoint` property](placing.md#the-spawnpoint-property) | `"SpawnPoint"` at `make-assets.py` line 105 |
| [The engine's place in the frame](../lifecycle/engine.md) | `Ps2Systems` at `src/lib.rs` line 169 |
| [States](../lifecycle/states.md) | `OnEnter` at `src/lib.rs` line 170; `NextState` at line 247; `DespawnOnExit` at line 263 |
| [Update systems](../lifecycle/update.md) | `run_if` at `src/lib.rs` line 176 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 206; `Camera3d` at line 222 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 465 |
| [Fades between screens](../ui/screens.md#fades-between-screens) | `Fade` at `src/lib.rs` line 262 |
| [The order things happen in](../workflow/kinds.md#the-order-things-happen-in) | `LevelLoaded` at `src/lib.rs` line 271 |

- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Collider`](../reference.md#collider),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`DisplaySettings`](../reference.md#displaysettings), [`Fade`](../reference.md#fade),
  [`FrameStats`](../reference.md#framestats), [`LevelExit`](../reference.md#levelexit),
  [`LevelExitTaken`](../reference.md#levelexittaken), [`LevelFade`](../reference.md#levelfade),
  [`LevelFlowPlugin`](../reference.md#levelflowplugin),
  [`LevelLoaded`](../reference.md#levelloaded), [`LevelPhase`](../reference.md#levelphase),
  [`LevelPhaseChanged`](../reference.md#levelphasechanged),
  [`LevelUnloaded`](../reference.md#levelunloaded), [`Levels`](../reference.md#levels),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`OverlapStarted`](../reference.md#overlapstarted),
  [`PlaceAtSpawn`](../reference.md#placeatspawn), [`Port`](../reference.md#port),
  [`PropertyApp`](../reference.md#propertyapp), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Ps2Systems`](../reference.md#ps2systems), [`Recording`](../reference.md#recording),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text),
  [`Traveller`](../reference.md#traveller), [`UiPlugin`](../reference.md#uiplugin). Crates:
  `ps2-rt`, `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 16 of 16 checks. What a person still has to look at
there is written down in `console-todo/level-flow.md`.

### Files

- `examples/doors/src/lib.rs`: the program
- `examples/doors/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/doors/assets/`: what the game reads by name; `properties.json`; `levels/`:
  `LVL_Hall.glb`, `LVL_Yard.glb`

### See also

- [`levels`](example.md#the-levels-example): the same switch made by calling `Levels`, with a
  loading bar.
- [`lifecycle`](../lifecycle/example.md#the-lifecycle-example): when states, messages and
  systems run in a frame.
- [Colliders and triggers](../collision/colliders-and-triggers.md): what notices the player.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.
