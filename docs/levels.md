# Levels and loading

A game with more than one level: taking a level away so that its memory comes back,
bringing the next one in behind a loading screen, and putting enemies and pickups where
the level says. `examples/levels` does all of it with two levels and is the place to
copy from:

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

## 1. One level

Nothing changes for a game with one level, and it pays nothing for what follows: it
draws as it did, and no faster or slower (see [costs](#7-costs-and-limits)).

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
[From Blender to the PS2](blender-properties.md#markers-and-templates).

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
instead: that needs no code at all (see [BLENDER.md](blender-properties.md#behaviour-custom-properties)).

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

## 7. Costs and limits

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

## The features of this chapter, one by one

### Switching and unloading levels

#### What it is

A game with more than one level keeps one in memory at a time. One call asks for the
next: the level in play is despawned and unloaded, its memory and video memory come
back, and the new level is loaded a part each frame and spawned.

#### Turn it on

Call `switch_to` on the [`Levels`](reference.md#levels) resource, which every game
has. The work of switching is a job put on the engine's list at the first `switch_to`:
a game with one level, loaded with `Scenes::load_level`, has none of it.

#### Smallest example

```rust
fn setup(mut scenes: ResMut<Scenes>, mut display: ResMut<Display>,
         mut meshes: ResMut<Meshes>, mut levels: ResMut<Levels>) {
    // First, what stays for the whole game.
    let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
    // Then the first level.
    levels.switch_to("Island");
}

fn at_the_exit(mut levels: ResMut<Levels>) {
    levels.switch_to("Cave");
}
```

#### Settings and defaults

There is nothing to set: these are the calls and what they answer.

| Call | Default | What it is |
|---|---|---|
| `switch_to(name)` | | Asks for the level `LVL_<name>`; the old one goes at the start of the next frame |
| `with_prop(name)` | no props | Also loads `PROP_<name>` with the level just asked for |
| `unload()` | | Takes the level away without loading another |
| `scene()`, `root()`, `name()` | `None` | The level in play; `None` while there is none or one is loading |
| `just_loaded()` | `false` | True for the first frame in which the game sees a new level |
| `error()` | `None` | Why the last switch failed; no level is in play then |
| `Scenes::mark`, `Scenes::unload_since` | | The same by hand, for something that is not a level |

#### Blender properties

- [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections): what `switch_to("Name")` loads.
- [`COL_<Name>` collections](BLENDER.md#col_name-collections): the level's collision, loaded with it.
- [`PROP_<Name>` collections](BLENDER.md#prop_name-collections): what `with_prop` loads.

#### Example program

- [`levels`](#the-levels-example): two levels switched back and forth, with the
  memory in use compared each time round.
- [`gleamway`](examples/gleamway.md): a whole game in two levels, the change behind
  a fade.

#### Used in

Every example in which `Levels` or `LoadMark` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Levels` at `examples/gleamway/src/demo.rs` line 334 |  |
| [`levels`](#the-levels-example) | `Levels` at `examples/levels/src/lib.rs` line 200 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Everything loaded after the first `switch_to` belongs to a level and goes at the next
  switch: load what stays for the whole game first.
- One level at a time. Two at once is possible by hand with marks, unloaded in the
  reverse order.
- After the first unload each mesh drawn costs a few instructions more for its lookup.
  Not measured on a console.
- Sounds are not unloaded. An id of something unloaded is harmless: it draws nothing.

#### Guide and reference

- Guide: [Levels and loading: 2. Switching levels](#2-switching-levels),
  [3. The rule: what is unloaded](#3-the-rule-what-is-unloaded)
- Reference: [`Levels`](reference.md#levels), [`LoadMark`](reference.md#loadmark),
  [`Scenes`](reference.md#scenes)
- Related features: [A loading screen](#a-loading-screen),
  [Markers and templates](#markers-and-templates), [Spawn points](#spawn-points-1),
  [Scenes from Blender](BLENDER.md#scenes-from-blender)

### A loading screen

#### What it is

A level comes in a part each frame, and a frame is drawn after each part. So a loading
screen is ordinary text, quads and sprites that the game keeps drawing while it reads
`Levels::progress`, a number from 0 to 1.

#### Turn it on

Nothing more than [switching levels](#switching-and-unloading-levels) with
[`Levels`](reference.md#levels): every switch loads this way. A game that does not
use `Levels` steps a [`Loading`](reference.md#loading) itself, once a frame.

#### Smallest example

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

#### Settings and defaults

The size of a part is fixed. One part is one of the four below.

| Setting | Default | What it is |
|---|---|---|
| `Levels::progress()` | `None` | 0 to 1 while a switch is asked for or under way |
| `Levels::is_loading()` | `false` | Whether a switch is under way |
| A part of a file | 64 KB | Of the scene, a texture or the collision |
| A part of textures | one texture | Decoded and copied into video memory |
| A part of meshes | about 2000 triangles | Handed to the renderer |
| A part of collision | one level's | Put into its lookup grid |
| `Loading::level(name)`, `Loading::scene(path)`, `Loading::prop(name)` | | The same machine without `Levels`: call `step(..)` once a frame |

#### Blender properties

None: this is set in code.

#### Example program

- [`levels`](#the-levels-example): a word and a bar that grows, shown through a Bevy
  state and removed with `DespawnOnExit`.
- [`gleamway`](examples/gleamway.md): a loading screen in front of a fade, its text
  and bar above `Fade::Z`.

#### Used in

Every example in which `Loading` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Loading` at `examples/gleamway/src/demo.rs` line 319 |  |
| [`levels`](#the-levels-example) | `Loading` at `examples/levels/src/lib.rs` line 91 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. How long a part takes
  to load from a disc has not been measured.
- A part is not interrupted: one slow read (a disc that seeks, the development link)
  still stops the picture, and music from a file may stutter. A thread that reads ahead
  is not written.
- A small level is a dozen parts, so its screen is up for a dozen frames at least.
- Parts are counted as they become known, so the bar can step back a little once.
- Behind a fade, give the text and the bar a `z` above `Fade::Z`, or they are drawn
  behind a covered screen.

#### Guide and reference

- Guide: [Levels and loading: 4. A loading screen](#4-a-loading-screen),
  [6. What the game spawned itself](#6-what-the-game-spawned-itself)
- Reference: [`Levels`](reference.md#levels), [`Loading`](reference.md#loading)
- Related features: [Switching and unloading levels](#switching-and-unloading-levels),
  [Fades between screens](ui.md#fades-between-screens), [Panels, bars and icons](ui.md#panels-bars-and-icons)

### Spawn points

#### What it is

A spawn point is an object of the level that says where the player starts. A level
with several gives each a name, and the game asks for the one it wants: the north gate
when the player came in from the north.

#### Turn it on

Put the `SpawnPoint` custom property on an object in Blender. The engine understands
it without any registering: the entity gets the
[`SpawnPoint`](reference.md#spawnpoint) component, and
[`Scenes`](reference.md#scenes) can be asked for the place straight from the file.

#### Smallest example

```rust
// From the file, without waiting for the entities:
let start = scenes.spawn_point(level, "Start");                 // Option<Transform>
for (name, at) in scenes.spawn_points(level) { /* all of them, in file order */ }

// Or from the spawned entities:
fn place(spawn_points: Query<&GlobalTransform, With<SpawnPoint>>) {
    if let Some(start) = spawn_points.iter().next().map(|at| at.translation()) { /* … */ }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| The property's value | anything | Text names the spawn point (`SpawnPoint` = `north gate`) |
| The spawn point's name | the object's name | Used when the value is not text |
| `scenes.spawn_point(level, name)` | `None` | The place of the one with that name |
| `scenes.spawn_points(level)` | | Every spawn point as (name, `Transform`), in file order |

#### Blender properties

- [`SpawnPoint`](#the-spawnpoint-property): marks the object and can name it.

#### Example program

- [`scene`](examples/scene.md): the character starts at the level's one spawn point,
  found by the component.
- [`hopper`](examples/hopper.md): where the hopper starts, and returns to after a
  splash.
- [`levels`](#the-levels-example): the character is put on each level's spawn point
  when the level arrives.
- [`gleamway`](examples/gleamway.md): asks each level for its spawn point `Start`.

#### Used in

Every example in which `SpawnPoint` or `.spawn_point` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](collision.md#the-bumps-example) | `SpawnPoint` at `examples/bumps/src/lib.rs` line 311 |  |
| [`gleamway`](examples/gleamway.md) | `.spawn_point` at `examples/gleamway/src/world.rs` line 300 |  |
| [`hopper`](examples/hopper.md) | `SpawnPoint` at `examples/hopper/src/lib.rs` line 157 |  |
| [`levels`](#the-levels-example) | `.spawn_point` at `examples/levels/src/lib.rs` line 337 |  |
| [`scene`](examples/scene.md) | `SpawnPoint` at `examples/scene/src/lib.rs` line 105 |  |

#### Cost and limits

- Console status: the `SpawnPoint` property and its component **run on a real
  PlayStation 2** (`scene`, `hopper`). Asking by name with `spawn_point` came with
  levels and loading: built for the console, not run on one yet.
- The places are relative to the scene's root. A level's root is not moved, so they
  are places in the world.
- Names are compared exactly, capitals included.
- The engine does not move the player: the game reads the place and uses it.

#### Guide and reference

- Guide: [Levels and loading: Spawn points](#spawn-points),
  [From Blender to the PS2: Markers and templates](blender-properties.md#markers-and-templates)
- Reference: [`SpawnPoint`](reference.md#spawnpoint), [`Scenes`](reference.md#scenes)
- Related features: [Markers and templates](#markers-and-templates),
  [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties),
  [Switching and unloading levels](#switching-and-unloading-levels)

### Markers and templates

#### What it is

A level says where things are; the game decides what they are. A marker is an object
with a name, usually an empty, that the game asks for by that name. A template is a
prop made once, of which the game spawns one more copy at every marker: an enemy, a
pickup.

#### Turn it on

Nothing to switch on: name the objects in Blender and ask
[`Scenes`](reference.md#scenes) for them. Names are looked up in a sorted list made
when the scene was loaded, so no entity is searched.

#### Smallest example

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

#### Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `scenes.marker(level, name)` | `None` | Where that object is, read from the file |
| `scenes.markers(level, prefix)` | | Every object whose name starts so, in the order of the names |
| `scenes.entity_named(player, name)` | `None` | The entity spawned for an object |
| `scenes.spawn_prop(name, at, ..)` | | One more copy of `PROP_<name>` at a place |
| `scenes.load_prop(name, ..)` | | Loads a prop before it is needed, to stay for the whole game |
| `levels.switch_to(..).with_prop(name)` | | Loads a prop with the level, so the first copy does not stop the game |

#### Blender properties

- [Marker names](BLENDER.md#marker-names-name-name001-name002): `Bat`, `Bat.001`, `Bat.002`.
- [`PROP_<Name>` collections](BLENDER.md#prop_name-collections): the template itself.
- [`PropSpawn`](#the-propspawn-property): the level says which prop appears where,
  with no code.

#### Example program

- [`levels`](#the-levels-example): one copy of a prop at every object whose name
  starts with the level's marker name.
- [`gleamway`](examples/gleamway.md): each level's goal found by the marker `Goal`.

#### Used in

Every example in which `.marker`, `.markers` or `.spawn_prop` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod.md#the-auto-lod-example) | `.spawn_prop` at `examples/auto-lod/src/lib.rs` line 123 |  |
| [`extras`](models.md#the-extras-example) | `.spawn_prop` at `examples/extras/src/lib.rs` line 286 |  |
| [`gleamway`](examples/gleamway.md) | `.marker` at `examples/gleamway/src/demo.rs` line 605 |  |
| [`levels`](#the-levels-example) | `.marker` at `examples/levels/src/lib.rs` line 594; `.markers` at line 348; `.spawn_prop` at line 354 |  |
| `surfaces` | `.marker` at `examples/surfaces/src/lib.rs` line 142 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Every copy draws from the same meshes and textures: a hundred bats take the memory
  of one plus a hundred sets of entities.
- The first `spawn_prop` of a prop that is not loaded reads its file, which stops the
  game for a moment.
- `markers` matches the start of a name: `"Bat"` also finds `Battery`. End a family's
  name with a dot (`"Bat."`) if that can happen.
- A name is at most 255 bytes, and compared exactly, capitals included.

#### Guide and reference

- Guide: [Levels and loading: 5. Markers and templates from Blender](#5-markers-and-templates-from-blender),
  [From Blender to the PS2: Markers and templates](blender-properties.md#markers-and-templates)
- Reference: [`Scenes`](reference.md#scenes), [`Levels`](reference.md#levels),
  [`PropSpawn`](reference.md#propspawn)
- Related features: [Spawn points](#spawn-points-1),
  [Switching and unloading levels](#switching-and-unloading-levels), [Scenes from Blender](BLENDER.md#scenes-from-blender)

## The Blender properties and names of this chapter

### The `SpawnPoint` property

#### What it does

Marks where the player starts. A level with several gives each a name, so that the game
can ask for "the north gate" when the player comes in from the north.

#### Where to put it in Blender

On an **object** of a level, usually an empty: Object tab → Custom Properties → New.

![The Custom Properties panel of an empty named Start, with SpawnPoint set to the text north gate](images/blender/properties-spawn-point.png)

#### Value and default

| | |
|---|---|
| Value | Anything. A text value names the place (`north gate`); with any other value the place is called by the object's own name |
| Default | Not there: the object is not a spawn point. `SpawnPoint` = 0 is still one: remove the property to switch it off |

#### What it becomes in the game

The component [`SpawnPoint`](reference.md#spawnpoint) on the object's entity. The
place can also be read from the file without waiting for entities:
`scenes.spawn_point(level, "<name>")` and `scenes.spawn_points(level)`
([`Scenes`](reference.md#scenes)). See [Spawn points](#spawn-points-1).

#### Example

In Blender, on the empty `Start`:

```text
SpawnPoint = north gate
```

In Rust:

```rust
let start = scenes.spawn_point(level, "north gate");            // Option<Transform>
for (name, at) in scenes.spawn_points(level) { /* all of them, in file order */ }
```

#### Shown by

- [`scene`](examples/scene.md): the empty `Start`; the walker is put there with a
  query for `With<SpawnPoint>`.
- [`levels`](#the-levels-example) and [`gleamway`](examples/gleamway.md): each level
  has a `Start`, asked for with `scenes.spawn_point(level, "Start")`.
- [`hopper`](examples/hopper.md): the start is found among `scenes.objects(level)`
  with `properties.has("SpawnPoint")`.
- [`bumps`](collision.md#the-bumps-example): `Start` in its hand-written level, found the same way.
- [`dusk`](lighting.md#the-dusk-example): its level has a `Start` with the property; the
  example's code does not ask for it.

#### Used in

Every example in which `"SpawnPoint"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](collision.md#the-bumps-example) | `"SpawnPoint"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |
| [`dusk`](lighting.md#the-dusk-example) | `"SpawnPoint"` in `examples/dusk/assets/levels/LVL_Yard.glb` |  |
| [`gleamway`](examples/gleamway.md) | `"SpawnPoint"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](examples/hopper.md) | `"SpawnPoint"` in `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](#the-levels-example) | `"SpawnPoint"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`scene`](examples/scene.md) | `"SpawnPoint"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

#### Limits and messages

- Console status: `examples/scene`, which uses it, has passed its checks on a real
  PlayStation 2.
- Two spawn points with the same name: `spawn_point` gives the first in the file. Give each
  its own name.
- The converter prints nothing for it. The exporter must have
  **Include → Custom Properties** on, or it does not arrive.
- The guide: [Spawn points](#spawn-points).

### The `PropSpawn` property

#### What it does

A prop appears at the object: the level itself says which prop goes where, with no
code. One empty per lantern, each naming the prop `Lantern`.

#### Where to put it in Blender

On an **object** of a level, usually an empty: Object tab → Custom Properties → New,
type **String**. The prop is a [`PROP_<Name>`](BLENDER.md#prop_name-collections) collection exported to
`assets/props/`.

#### Value and default

| | |
|---|---|
| Value | Text: the prop's name without `PROP_` (`Lantern` for `PROP_Lantern`) |
| Default | Not there: nothing appears |

#### What it becomes in the game

The component [`PropSpawn { prop }`](reference.md#propspawn) on the object's entity.
`Scenes::load_level` loads the prop's file along with the level, and spawning the level
spawns the prop as the entity's child, with an
[`AnimationPlayer`](reference.md#animationplayer) if the prop has animations.
Despawning the entity removes the prop. See
[Markers and templates](#markers-and-templates) and
[Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties).

#### Example

In Blender, on the empty `LanternPost`:

```text
PropSpawn = Lantern
```

In Rust, finding what was placed (from `examples/hopper`):

```rust
gems: Query<(&GlobalTransform, &Properties), With<PropSpawn>>,
```

#### Shown by

- [`scene`](examples/scene.md): two lanterns and a flag appear on three empties.
- [`hopper`](examples/hopper.md): `PropSpawn` = `Gem` on five empties, which also carry
  the game's own `Pickup` property.
- [`rally`](examples/rally.md): 89 empties place the posts, the trees and the sign
  around the circuit.
- [`levels`](#the-levels-example) and [`gleamway`](examples/gleamway.md): the same
  lanterns, flag and gems, loaded and unloaded with their levels.

#### Used in

Every example in which `"PropSpawn"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `"PropSpawn"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](examples/hopper.md) | `"PropSpawn"` in `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](#the-levels-example) | `"PropSpawn"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`rally`](examples/rally.md) | `"PropSpawn"` in `examples/rally/assets/levels/LVL_Circuit.glb` |  |
| [`scene`](examples/scene.md) | `"PropSpawn"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

#### Limits and messages

- Console status: `examples/scene` and `examples/rally` have passed their checks on a
  real PlayStation 2.
- The value must be text, and `PropSpawn` = `Lantern` needs
  `assets/props/PROP_Lantern.glb`: the value is the name without the prefix.
- The name is spelt exactly: `Propspawn` is not `PropSpawn`.
- All copies share the prop's meshes and textures.
- The converter prints nothing for it.
- The guide: [Behaviour: custom properties](blender-properties.md#behaviour-custom-properties).
  To place props from code instead, see [Templates](#templates).

## The examples of this chapter

### The `levels` example

#### What it shows

Two levels switched back and forth behind a loading screen: unloading with memory and
video memory counted each time round, loading a part each frame, props placed at named
markers.

#### Picture

![The example levels on screen](images/examples/levels.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc levels --run` |
| In a browser | `./x web levels --run` |
| On a console | `./x ps2 levels --release --run` |
| Its checks | `./x pc levels --test`, `./x web levels --test`, `./x ps2 levels --release --test` |

#### Controls

Cross: the other level. In a test and on a console a script switches twelve times first.

#### What it checks

20 checks (`./x pc levels --test`); the program prints each with `ok` or `FAIL`:

- twelve levels came in, one after another
- the loading screen was up for several frames each time
- the bar grew part by part
- by hand: memory is back exactly after load, unload, load, three times
- by hand: video memory is back exactly every time, the first included
- memory in use is the same to the byte, three rounds running
- free video memory is the same on every visit
- the two levels take different amounts of video memory
- no entity is left behind by a level
- no mesh or scene is left behind by a level
- the character is put on the level's spawn point
- a template at every marker: two gems, four lanterns
- the copies share the template's meshes and textures
- an entity is found by its Blender name
- the level's collision came with it
- what was loaded before the first level is still there
- ids from before the first unload name nothing now
- ids of the first visit name nothing now
- the entities that still carry them are there, and harmless
- a sprite with an unloaded texture is not drawn

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 258 |
| [Sprites](2d.md#sprites) | `Sprite` at `src/lib.rs` line 234; `TextureId` at line 125 |
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 253 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 197; `SceneId` at line 98 |
| [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections) | the file `assets/levels/LVL_Hamlet.glb` |
| [`COL_<Name>` collections](BLENDER.md#col_name-collections) | the file `assets/collision/COL_Hamlet.glb` |
| [`PROP_<Name>` collections](BLENDER.md#prop_name-collections) | the file `assets/props/PROP_Flag.glb` |
| [`CH_<Name>` collections](BLENDER.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](BLENDER.md#marker-names-name-name001-name002) | `.marker` at `src/lib.rs` line 594; `.markers` at line 348 |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 326 |
| [Bone names](animation.md#bone-names) | `.entity_named` at `src/lib.rs` line 384 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Walker.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 167 |
| [The `Rotate` property](blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [The `ColliderMarker` property](collision.md#the-collidermarker-property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 464 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 424; `GamepadButton` at line 453 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 450 |
| [Switching and unloading levels](#switching-and-unloading-levels) | `Levels` at `src/lib.rs` line 200 |
| [A loading screen](#a-loading-screen) | `Loading` at `src/lib.rs` line 91 |
| [Spawn points](#spawn-points-1) | `.spawn_point` at `src/lib.rs` line 337 |
| [Markers and templates](#markers-and-templates) | `.marker` at `src/lib.rs` line 594; `.markers` at line 348; `.spawn_prop` at line 354 |
| [The `SpawnPoint` property](#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [The `PropSpawn` property](#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 230 |
| [Materials](models.md#materials) | `.textured` at `src/lib.rs` line 230 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 493 |
| [Panels, bars and icons](ui.md#panels-bars-and-icons) | `Bar` at `src/lib.rs` line 104 |
- **Engine types:** [`AnimationPlayer`](reference.md#animationplayer),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Levels`](reference.md#levels), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`MeshId`](reference.md#meshid),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Sprite`](reference.md#sprite),
  [`Text`](reference.md#text), [`TextureId`](reference.md#textureid). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** 8 files in `examples/levels/assets/`. The build converts them ([Assets and
  file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/levels/src/lib.rs`; `assets/` holds the levels and props of `scene` and `hopper`.

#### See also

- Guide: [Levels and loading](levels.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
