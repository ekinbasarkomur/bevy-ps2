# Levels and loading

A game with more than one level: taking a level away so that its memory comes back,
bringing the next one in behind a loading screen, and putting enemies and pickups where
the level says. `examples/levels` does all of it with two levels and is the place to
copy from; `examples/doors` is the one for doors between levels set up with components
([step 7](#7-level-flow-by-components-and-messages)):

```sh
./x pc levels --test      # or: ./x web levels --run, ./x ps2 levels --release --run
```

**Not run on a console yet.** Everything on this page passes its checks on a PC and in
a browser, and compiles for the console. How long a part of a level takes to load from
a disc has not been measured.

| Want | Use |
|---|---|
| One level for the whole game | `Scenes::load_level`, as before: [step 1](#1-one-level) |
| Several levels, one at a time | [`Levels`](reference.md#levels): [step 2](#2-switching-levels) |
| To know what is unloaded and what stays | the rule in [step 3](#3-the-rule-what-is-unloaded) |
| A picture that moves while a level loads | `Levels::progress`: [step 4](#4-a-loading-screen) |
| The player's start, enemies, pickups placed in Blender | markers and templates: [step 5](#5-markers-and-templates-from-blender) |
| The score line, the pause menu, bullets gone with the level | [step 6](#6-what-the-game-spawned-itself) |
| Doors between levels with no code, the player put on a named spawn point, messages for the game's state machine | `LevelExit`, `Traveller`, `PlaceAtSpawn`, `LevelLoaded`: [step 7](#7-level-flow-by-components-and-messages) |

> **Laying a level out in Blender, with parameters.** What each object of a level *is*
> (a guard, a door, a spawner) and its settings can be chosen in Blender and built by
> the game without code that knows the level: [From Godot to Blender + bevy-ps2](workflow/README.md).
> `Ready` is sent for a level before its `LevelLoaded`: [The order things happen in](workflow/order.md).

## 1. One level

Nothing changes for a game with one level, and it pays nothing for what follows: it
draws as it did, and no faster or slower (see [costs](#8-costs-and-limits)).

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let level = scenes.load_level("Island", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
    scenes.spawn(level, &mut commands);
}
```

To start such a level again, despawn its root and spawn it once more
(`examples/hopper` does); nothing needs to be unloaded for that.

## 2. Switching levels

The [`Levels`](reference.md#levels) resource holds the level in play. One call asks
for another:

```rust
fn setup(mut scenes: ResMut<Scenes>, mut display: ResMut<Display>,
         mut meshes: ResMut<Meshes>, mut levels: ResMut<Levels>) {
    // First, what stays for the whole game (see step 3).
    let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
    // Then the first level.
    levels.switch_to("Island");
}

fn at_the_exit(mut levels: ResMut<Levels>) {
    levels.switch_to("Cave");
}
```

What happens then, without more code:

1. Before the next frame is drawn, the level in play is despawned (its root and
   everything under it) and unloaded: its meshes and what was prepared from them for
   the vector unit, its textures and their video memory, its collision, its animations,
   its props. The same file will be read again when it is next asked for.
2. Over the following frames the new level comes in, a part each frame
   ([step 4](#4-a-loading-screen)). `levels.scene()` is `None` meanwhile and
   `levels.progress()` says how far it is.
3. The level is spawned, as `Scenes::spawn` does it. `levels.scene()` and
   `levels.root()` are set, and `levels.just_loaded()` is true for one frame.

```rust
fn walk(levels: Res<Levels>, scenes: Res<Scenes>) {
    let Some(level) = levels.scene() else { return };     // none while loading
    let Some(collision) = scenes.collision(level) else { return };
    // ...
}
```

`levels.unload()` takes the level away without loading another (back to a title
screen). If a level cannot be loaded (a missing file), `levels.error()` says why,
whatever had been loaded of it is unloaded again, and no level is in play.

## 3. The rule: what is unloaded

**Everything loaded after the first `switch_to` belongs to a level, and goes at the
next switch.** Not only the level's own files: also a texture, a mesh, a font or a prop
your code loads while a level is in play.

So a game loads in this order:

1. What stays for the whole game: the player's character, the font, the pictures of the
   user interface, props every level uses.
2. `levels.switch_to(first level)`.
3. From then on, only what belongs to the level in play.

Why all or nothing? Textures live in the console's 4 MB of video memory, one after
another, like a stack of plates. Taking one from the middle would leave a hole that
only a texture of the same size or smaller could fill, and after a few levels the free
memory would be all holes. Giving back everything above a mark has no holes, ever, and
costs nothing. Meshes and scenes follow the same rule so that there is one rule to
remember.

### Ids of things that are gone

A `SceneId`, `MeshId`, `TextureId` or `FontId` of something that was unloaded is
*stale*. A stale id is harmless:

- a `Mesh3d` with a stale mesh or texture is not drawn; neither is a `Sprite` or a
  `TileMap` with a stale texture; `Text` in a stale font is drawn in the built-in one;
- `Scenes` answers `None`, 0 or nothing about a stale scene, and spawning one gives an
  empty root;
- a stale id never comes to name something loaded later.

`scenes.is_loaded(id)`, `meshes.get(id).is_some()` and `display.has_texture(id)` tell
whether an id is still good.

### Doing it by hand

`Levels` is a few lines over three calls that a game can use directly, for something
that is not a level (a boss's own pictures, a cut-scene):

```rust
let mark = scenes.mark(&display, &meshes);          // what is loaded now
let boss = scenes.load("characters/CH_Boss.scn", &mut display, &mut meshes)?;
// ... later:
scenes.unload_since(mark, &mut display, &mut meshes);   // everything since the mark
```

Marks nest like the stack they stand for: unload the later mark first. Unloading to an
earlier mark takes the later one's things with it. A 2D game without scenes has the same
on [`Display`](reference.md#display) alone (`display.mark()`,
`display.unload_since(mark)`), and `Meshes` has `mark()` and `unload_since` too.

## 4. A loading screen

A loading screen is ordinary text, quads and sprites; what makes it move is that the
level comes in a part each frame, and a frame is drawn after each part.

```rust
#[derive(Component)]
struct Bar;

fn loading_screen(levels: Res<Levels>, mut bars: Query<(&mut Quad, &mut Transform), With<Bar>>) {
    let (Some(done), Ok((mut bar, mut at))) = (levels.progress(), bars.single_mut()) else {
        return;
    };
    bar.size.x = 400.0 * done;                     // 0..1
    at.translation.x = -200.0 + 200.0 * done;      // grows from its left end
}
```

A part is one of:

- 64 KB of a file (the scene, a texture, the collision);
- one texture decoded and copied into video memory;
- about 2000 triangles of meshes handed to the renderer;
- a level's collision put into its lookup grid.

With a [fade](ui.md#4-a-fade-between-screens) round the switch (cover, switch, load,
uncover) the fade's sprite stays in front of everything up to `Fade::Z`: give the
loading screen's text and bar a `z` above it, as `examples/gleamway` does, or they are
loaded behind a black screen.

A small level is a dozen parts, so its loading screen is up for a dozen frames at
least. The parts are counted as they become known (a level's props are only known once
its file is read), so the bar can step back a little once.

**What still stops the picture.** A part is not interrupted. Reading 64 KB takes as
long as the device takes: a disc must first find the file, and the development link
(`host:`) is slow. A large texture is decoded and copied in one go. During such a part
the picture stands and music from a file may stutter. The cure is a thread that reads
ahead while the game draws, as planned for music (see the [roadmap](ROADMAP.md)); it is
not written. Keep a loading screen calm: a bar and a word, not an animation that shows
every missed frame.

The same machine without `Levels` is [`Loading`](reference.md#loading):
`Loading::level("Cave")`, then `loading.step(..)` once a frame until it returns the
scene.

## 5. Markers and templates from Blender

A level says *where* things are; the game decides *what* they are. In Blender that is
an **empty** (Add > Empty > Plain Axes) with a name. The naming rules are in
[From Blender to the PS2](BLENDER.md#markers-and-templates).

### Finding things by name

```rust
// Where an object is, read from the file: no entity needed.
let door: Option<Transform> = scenes.marker(level, "Door");

// Every object whose name starts so. Blender names copies Crate, Crate.001, Crate.002.
for (name, at) in scenes.markers(level, "Crate") { /* ... */ }

// The entity spawned for an object: `player` is the AnimationPlayer on the scene's root.
fn open(levels: Res<Levels>, scenes: Res<Scenes>, players: Query<&AnimationPlayer>) {
    let Some(root) = levels.root() else { return };
    let Ok(player) = players.get(root) else { return };
    let door: Option<Entity> = scenes.entity_named(player, "Door");
}
```

Names are looked up in a sorted list made when the scene was loaded. No entity is
searched, however many there are.

The places are relative to the scene's root. A level's root is not moved, so they are
places in the world.

### Spawn points

An object with a `SpawnPoint` custom property is a spawn point. Its name is the
property's value if that is text (`SpawnPoint` = `north gate`), otherwise the object's
name:

```rust
let start = scenes.spawn_point(level, "Start");                 // Option<Transform>
for (name, at) in scenes.spawn_points(level) { /* all of them, in file order */ }
```

### Templates

A template is a prop: a collection `PROP_<name>`, exported once
(`assets/props/PROP_Bat.glb`). `spawn_prop` makes one more copy of it:

```rust
fn enter_level(mut commands: Commands, levels: Res<Levels>, mut scenes: ResMut<Scenes>,
               mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let (Some(level), Some(root)) = (levels.scene(), levels.root()) else { return };
    let places: Vec<Transform> = scenes.markers(level, "Bat").map(|(_, at)| at).collect();
    for at in places {
        let bat = scenes
            .spawn_prop("Bat", at, &mut commands, &mut display, &mut meshes)
            .unwrap();
        // A child of the level's root: gone when the level goes.
        commands.entity(bat).insert((Enemy, ChildOf(root)));
    }
}
```

Every copy draws from the same meshes and textures: the file is read once, and a
hundred bats take the memory of one plus a hundred sets of entities.

The first `spawn_prop` of a prop reads its file, which stops the game for a moment.
Load it with the level instead:

```rust
levels.switch_to("Cave").with_prop("Bat").with_prop("Coin");
```

A prop loaded this way belongs to the level (step 3) and is loaded again with the next
one that asks for it. A prop every level uses can be loaded once, before the first
switch, with `scenes.load_prop("Coin", ..)`.

When the level itself should say what appears where, use the `PropSpawn` property
instead: that needs no code at all (see [BLENDER.md](BLENDER.md#behaviour-custom-properties)).

## 6. What the game spawned itself

The level's own entities go with it. So does every entity a scene was spawned under
(`spawn_prop`'s root, the entity given to `spawn_under`) once that scene is unloaded.
What else the game spawned for a level needs one of these:

- **Make it a child of the level's root**: `commands.entity(it).insert(ChildOf(root))`
  with `root` from `levels.root()`. Right for things that live in the level's space:
  enemies, pickups, bullets.
- **Tie it to a state.** With Bevy's states (`bevy_state`, as in `examples/menu`),
  whatever is spawned with `DespawnOnExit(Game::Playing)` is despawned when that state
  is left. Right for the score line, the pause menu, and the loading screen itself:

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game { #[default] Loading, Playing }

fn open_loading_screen(mut commands: Commands) {
    commands.spawn((Text::new("LOADING", 3, Color(255, 232, 150)),
                    Transform::from_xyz(0.0, 40.0, 2.0),
                    DespawnOnExit(Game::Loading)));
}

fn loading_screen(levels: Res<Levels>, mut next: ResMut<NextState<Game>>) {
    if levels.progress().is_none() {      // no switch under way: the level is in
        next.set(Game::Playing);
    }
}

fn at_the_exit(mut levels: ResMut<Levels>, mut next: ResMut<NextState<Game>>) {
    levels.switch_to("Cave");
    next.set(Game::Loading);
}
```

  with `.add_systems(OnEnter(Game::Loading), open_loading_screen)`,
  `.add_systems(OnEnter(Game::Playing), enter_level)` and
  `loading_screen.run_if(in_state(Game::Loading))`. The dependency line is in
  `examples/levels/Cargo.toml`.

An entity that is forgotten does no harm (its stale ids draw nothing), but it stays in
the world and is looked at every frame. `examples/levels` counts its entities each time
round to show that none are left.

## 7. Level flow by components and messages

Steps 2 to 6 switch levels by calling `Levels` and asking it every frame how far it
is. This step does the same with **components put on entities** and **messages that
say what happened**, so that a door needs no code of its own and the game's state
machine has something to follow. It sits on top of `Levels`; nothing above changes.
`examples/doors` walks a character through two levels this way:

```sh
./x pc doors --test      # or: ./x web doors --run, ./x ps2 doors --release --run
```

| Want | Put |
|---|---|
| A door, a pit, the edge of the map: a way to another level | [`LevelExit`](reference.md#levelexit) on a trigger |
| To say who may use it | [`Traveller`](reference.md#traveller) on the player |
| A thing on a named spawn point when a level arrives | [`PlaceAtSpawn`](reference.md#placeatspawn) on it |
| A fade round the change | the [`LevelFade`](reference.md#levelfade) resource |
| To know what is going on | [`LevelPhase`](reference.md#levelphase) and the messages below |

### A door

```rust
// The way out of the hall: a box to walk into, which leads to the level "Yard" and
// puts whoever took it on that level's spawn point "from hall".
commands.spawn((
    LevelExit::new("Yard", "from hall"),
    Collider::cuboid(Vec3::new(1.0, 1.0, 0.3)).as_trigger(),
    Transform::from_xyz(0.0, 1.0, -6.0),
    ChildOf(levels.root().unwrap()),          // goes with its level
));

// The player: may use exits. Spawned before the first level, so it stays.
commands.spawn((
    Player,
    Traveller,
    PlaceAtSpawn::new("start"),               // where it stands in the first level
    Collider::sphere(0.4),
    Transform::IDENTITY,
));
levels.switch_to("Hall");
```

That is the whole of it. When the player's collider begins to overlap the door's:

1. `LevelExitTaken { exit, traveller }` is sent. The phase is `FadingOut`.
2. The level is asked for (`levels.switch_to("Yard")`, as you would), and the player
   gets a `PlaceAtSpawn("from hall")`. The phase is `Loading`; `LevelUnloaded` is sent
   for the hall.
3. The yard arrives. `LevelLoaded` is sent, the player is put on the spawn point
   (place and turn; its scale stays) and the `PlaceAtSpawn` is removed. The phase is
   `FadingIn`.
4. The phase is `Idle` again.

Rules worth knowing:

- **Both need a `Collider`**, and their layers and masks must make them a pair
  ([Colliders and layers](collision.md#3-colliders-and-layers)). The exit is usually a
  trigger.
- **Only a `Traveller` takes an exit.** An enemy, a crate or a bullet that overlaps the
  door does nothing.
- **An exit fires once**, when the overlap begins, and only in the phase `Idle`. A
  player who arrives standing inside a door (a spawn point in the doorway) does not go
  straight back: it has to walk out and in again.
- **The traveller must not belong to a level**, or it goes with the level it leaves.
- **A spawn point's name** is the one `Scenes::spawn_point` knows
  ([step 5](#spawn-points)). An empty name (`LevelExit::new("Yard", "")`,
  `PlaceAtSpawn::first()`) is the level's first spawn point. If the level has no spawn
  point of that name, the entity stays where it is and a line is printed.

`PlaceAtSpawn` also works by itself. Put it on anything while a level is in play and
the thing is moved there after this frame's `Update`; put it on while a level is
loading and it waits for the level:

```rust
// Back to the last checkpoint.
commands.entity(player).insert(PlaceAtSpawn::new("checkpoint 2"));
```

### Doors made in Blender

A door is an object with three custom properties (an empty scaled to the doorway's
size does it; see [BLENDER.md](BLENDER.md#behaviour-custom-properties)):

| Property | Value | |
|---|---|---|
| `Trigger` | anything | the engine makes the trigger collider |
| `LevelExit` | the level's name, as text: `Yard` | where it leads |
| `SpawnAt` | a spawn point's name, as text: `from hall` | where to arrive; left out: the level's first spawn point |

The game says once that the property makes the component
([your own properties as components](BLENDER.md#your-own-properties-as-components)),
and every door of every level becomes a `LevelExit` as its level is spawned:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .property::<LevelExit>("LevelExit")
```

(`LevelExit::from_properties(&properties)` does the same by hand, for a game that
wants to decide per object.)

### A fade round the change

Insert one resource, and add `UiPlugin` (the [fade](ui.md#4-a-fade-between-screens) is
its):

```rust
app.add_plugins((Ps2Plugin, UiPlugin))
    .insert_resource(LevelFade { color: Color(0, 0, 0), seconds: 0.3 });
```

Taking an exit then covers the screen first (the phase stays `FadingOut` until nothing
of the game can be seen), the level changes behind it, and the screen clears in the
phase `FadingIn`. Without the resource the level changes at once and those two phases
last a frame each. The fade is only put round a `LevelExit`: a switch your code asks
for with `levels.switch_to` is yours to cover. A loading screen that should be seen
during the change needs a `translation.z` above `Fade::Z`, as in
[step 4](#4-a-loading-screen).

### The phase and the messages

[`LevelPhase`](reference.md#levelphase) is a resource to read:

```rust
fn walk(phase: Res<LevelPhase>) {
    if *phase != LevelPhase::Idle {
        return;                    // a level is on its way: nobody moves
    }
    // ...
}
```

| Phase | Meaning | Left when |
|---|---|---|
| `Idle` | a level is in play (or none was asked for); exits are open | an exit is taken, or `switch_to` is called |
| `FadingOut` | an exit was taken; the screen is being covered | the screen is covered (one frame without a fade) |
| `Loading` | the old level is gone, the new one is coming in; `levels.progress()` says how far | the level has arrived (or failed: `levels.error()`) |
| `FadingIn` | the level is in, things are on their spawn points; the screen clears | the fade has finished (one frame without a fade) |

The phases always come in this order, and each lasts at least one frame. A switch asked
for with `levels.switch_to` goes `Idle` → `Loading` → `FadingIn` → `Idle`.

| Message | Sent when | Fields |
|---|---|---|
| [`LevelExitTaken`](reference.md#levelexittaken) | a traveller has walked into an exit | `exit`, `traveller` |
| [`LevelUnloaded`](reference.md#levelunloaded) | the level in play has gone | `level` (its name) |
| [`LevelLoaded`](reference.md#levelloaded) | a level has arrived and things are on their spawn points | `level`, `scene`, `root` |
| [`LevelPhaseChanged`](reference.md#levelphasechanged) | the phase has changed | `from`, `to` |

```rust
/// A level has arrived: put its enemies in.
fn enter_level(mut loaded: MessageReader<LevelLoaded>, scenes: Res<Scenes>,
               mut commands: Commands) {
    for level in loaded.read() {
        for (_, at) in scenes.markers(level.scene, "Bat") {
            commands.spawn((Enemy, at, ChildOf(level.root)));
        }
    }
}
```

**How long they stay.** `LevelExitTaken`, `LevelUnloaded` and `LevelPhaseChanged` are
ordinary messages: there for the frame they were sent in and the one after.
`LevelLoaded` stays **until its level goes**, and each reader gets it once. So a system
that does not run while a level comes in still learns of it when it runs again:

```rust
// Runs only while the game plays, which begins a frame or more after the level arrived.
app.add_systems(Update, greet.run_if(in_state(Game::Playing)));

fn greet(mut loaded: MessageReader<LevelLoaded>, mut hud: ResMut<Banner>) {
    for level in loaded.read() {
        hud.show(&level.level);     // once for each level, in its first frame of play
    }
}
```

(The other three are over in two frames whoever was not looking: read those in a system
without a condition, as `follow` is.)

**When they arrive.** The level flow runs before the game's `Update` systems (in
`PreUpdate`), right after `Levels` has done its part of the frame. A message it writes
is read by a system in `Update` in the same frame, and `LevelPhase` never changes in the
middle of `Update`. The frame a level arrives, things are already on its spawn points
when the game's `Update` systems run: there is no frame in which `levels.scene()` is
the new level but nothing has been placed. A `PlaceAtSpawn` the game inserts in
`Update` is done at the start of the next frame.

**The messages need registering.** The first `LevelExit` or `PlaceAtSpawn` of a game
registers the four messages and inserts `LevelPhase`. A system that reads them before
that (or a game that uses neither component and only wants the messages for its own
`switch_to` calls) adds the plugin, which does the same when the app is built:

```rust
app.add_plugins((Ps2Plugin, LevelFlowPlugin));
```

### The game's own state machine follows

Which screen a game is on is a Bevy `States` enum of the game's ([Menus and HUDs,
"Pause"](ui.md#5-pause) has the dependency line). The engine does not know that type, and
`bevy_ps2` does not depend on `bevy_state`. The game maps the phase to its states in
one system:

```rust
use bevy_state::prelude::*;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Loading,
    Arriving,
    Playing,
    Leaving,
}

fn follow(mut changes: MessageReader<LevelPhaseChanged>, mut next: ResMut<NextState<Game>>) {
    for change in changes.read() {
        next.set(match change.to {
            LevelPhase::FadingOut => Game::Leaving,
            LevelPhase::Loading => Game::Loading,
            LevelPhase::FadingIn => Game::Arriving,
            LevelPhase::Idle => Game::Playing,
        });
    }
}

app.add_plugins((Ps2Plugin, LevelFlowPlugin, bevy_state::app::StatesPlugin))
    .init_state::<Game>()
    .add_systems(PreUpdate, follow.after(Ps2Systems::EarlyJobs))
    .add_systems(OnEnter(Game::Loading), open_loading_screen)   // DespawnOnExit(Game::Loading)
    .add_systems(OnEnter(Game::Playing), start_music)
    .add_systems(Update, walk.run_if(in_state(Game::Playing)));
```

`follow` is in `PreUpdate` because Bevy changes states between `PreUpdate` and
`Update`, and `.after(Ps2Systems::EarlyJobs)` puts it after the level flow, which is one
of the engine's early jobs ([`Ps2Systems`](reference.md#ps2systems)): the game's
`Update` systems then run in the new state in the very frame the phase changed.
(Without the order, or in `Update`, it works too, one frame later.)
The frames of a level change one by one are in
[Levels in the cycle](lifecycle/levels.md); when states change, in
[States](lifecycle/states.md#when-does-the-change-happen).

A game with fewer states maps fewer arms, or follows one message only:

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game { #[default] Loading, Playing }

fn follow(mut taken: MessageReader<LevelExitTaken>, mut loaded: MessageReader<LevelLoaded>,
          mut next: ResMut<NextState<Game>>) {
    if taken.read().last().is_some() {
        next.set(Game::Loading);
    }
    if loaded.read().last().is_some() {
        next.set(Game::Playing);
    }
}
```

And a game without `bevy_state` reads `Res<LevelPhase>` where it would have asked for
its state, as in `walk` above.

### What it costs

One job, in the program only if the game names `LevelExit`, `PlaceAtSpawn` or
`LevelFlowPlugin`: `hello`, `quads` and `rally`, which name none of them, did not grow
(the size guard). Each
frame it compares a counter, looks at the frame's new overlaps and at the entities
that carry a `PlaceAtSpawn` (none, mostly). Nothing is allocated per frame: the names
in `LevelLoaded` and `LevelUnloaded` are copied when a level comes or goes.

## 8. Costs and limits

- **A game that never unloads** pays nothing per mesh or per sprite. Until the first
  unload an id is the place in a list, exactly as before, and the renderer finds a mesh
  or a texture with the same single lookup. Two small systems are added to every game:
  the one that switches levels and the one that cleans up after an unload. Each looks
  at one number and returns.
- **After the first unload**, things loaded from then on have ids of a second kind. The
  first lookup misses, and a second one compares a number kept with the thing: a few
  instructions more for each mesh drawn. Not measured on a console.
- **Memory comes back exactly, once lists have reached their size.** `examples/levels`
  checks it two ways. By hand, with no entities: a level is loaded and unloaded five
  times; the memory in use with the level loaded is the same to the byte from the
  second load on, and free video memory from the first. (The first unload of a
  program's life moves the lists of meshes, textures and scenes to the kind whose
  places are used again; they keep their room, a few kilobytes, once.) And with
  `Levels`, entities and all, round two levels six times: memory in use is the same to
  the byte in rounds three to six, and video memory and the numbers of entities, meshes
  and scenes in every round. In the first two rounds Bevy's own lists grow to the size
  they keep. Bevy's table of entities grows in steps of its own: in a longer run (60
  visits) it doubled once more, 6 KB at the fifteenth visit, and nothing changed after.
- An id kept through 32 767 unloads could be taken for a new one. No game gets there.
- At most 65 536 meshes, and as many textures and scenes, can be loaded at once after
  the first unload.
- One level at a time. Two levels in memory at once (streaming a world) is possible by
  hand with marks, as long as they are unloaded in the reverse order.
- Sounds are not unloaded.
