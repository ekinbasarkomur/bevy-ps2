# Levels and loading

A game with more than one level keeps one of them in memory at a time. This chapter is
about taking a level away so that its memory comes back, bringing the next one in behind
a loading screen that keeps moving, and putting the player, the enemies and the pickups
where the level says they go.

![A hamlet with a hut, a windmill and a pond; a line of text reads HAMLET VISIT 3, 873 KB VIDEO FREE](images/examples/levels.png)
*`examples/levels`: the hamlet on its third visit. The line of text counts the visits
and the free video memory, which is the same on every one.*

```sh
./x pc levels --run       # or: ./x web levels --run, ./x ps2 levels --release --run
```

> **Not run on a console yet.** Switching, unloading and loading by parts pass their
> checks on a PC and in a browser, and compile for the console. How long a part of a
> level takes to load from a disc has not been measured. The two Blender properties of
> this chapter are older: `SpawnPoint` and `PropSpawn` have run on a real PlayStation 2
> in `examples/scene`.

In this chapter:

- [One level](#one-level): the game that needs none of the rest.
- [Switching and unloading levels](#switching-and-unloading-levels): one call, the rule
  for what goes, and what happens to things the game made itself.
- [A loading screen](#a-loading-screen): a bar that grows while the level comes in.
- [Spawn points](levels/placing.md#spawn-points) and [the `SpawnPoint` property](levels/placing.md#the-spawnpoint-property):
  where the player starts.
- [Markers and templates](levels/placing.md#markers-and-templates) and
  [the `PropSpawn` property](levels/placing.md#the-propspawn-property): what appears where.
- [The `levels` example](levels/example.md#the-levels-example), which does all of it with two levels.
- [Level flow by components](levels/flow.md#level-flow-by-components-and-messages): doors that
  lead to other levels (the [`LevelExit` property](levels/flow.md#the-levelexit-property)),
  characters that travel, a fade, a phase and messages, with
  [the `doors` example](levels/flow.md#the-doors-example).

A *level* here is a [scene](BLENDER.md) exported from Blender: the collection
`LVL_<Name>` (what you see) with `COL_<Name>` (what you walk on and bump into). How to
lay one out and export it is [From Blender to the PS2](BLENDER.md); this chapter starts
where the files exist.

## One level

A game with one level loads it once and never unloads anything. Nothing in this chapter
changes that, and such a game pays nothing for the rest (see
[What it costs](#what-it-costs)).

From `examples/scene/src/lib.rs`, lines 76-90:

```rust
fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The level is LVL_Hamlet plus COL_Hamlet; its lanterns (PROP_Lantern) come with it.
    let level = scenes.load_level("Hamlet", &mut display, &mut meshes);
    let walker = scenes.load("characters/CH_Walker.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(walker)) = (level, walker) else {
        // A panic's message is shown on the TV: a game started from a disc has no other
        // way to say that one of its files is missing or damaged.
        panic!("could not load the level or the character: {level:?} {walker:?}");
    };
    scenes.spawn(level, &mut commands);
```

`load_level` reads the files and stops the game until it is done; `spawn` makes the
level's entities under one *root* entity and returns that root. To start such a level
again, despawn the root and spawn the level once more; nothing needs to be unloaded:

From `examples/hopper/src/lib.rs`, lines 403-407:

```rust
    for level in &levels {
        commands.entity(level).despawn();
    }
    let root = scenes.spawn(run.level, &mut commands);
    commands.entity(root).insert(Pond);
```

`Pond` is a marker the game put on the root when it spawned the level, and `levels` is
`Query<Entity, With<Pond>>`: the root is found by what it is, and no resource has to
remember it.

## Switching and unloading levels

The console has 32 MB of memory and 4 MB of [video memory](glossary.md#hardware) (the
graphics chip's own, for the screen and for textures). Two levels rarely fit at once, so
the old one must go before the new one comes. The [`Levels`](reference.md#levels)
resource, which every game has, does both with one call.

First the game loads what stays for the whole game, then it asks for the first level:

From `examples/levels/src/lib.rs`, lines 213-255:

```rust
    let walker = scenes
        .load("characters/CH_Walker.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the character: {error:?}"));
    let player = commands.spawn((Player, Transform::IDENTITY)).id();
    scenes.spawn_under(walker, player, &mut commands);
    commands.insert_resource(Kept { walker });
    // ...
    // From here on, what is loaded belongs to a level.
    levels
        .switch_to(PLACES[0].level)
        .with_prop(PLACES[0].template);
```

`Player` is a marker component: the character stays for the whole game, and every system
that needs it finds it with `With<Player>`.

Later, in play, the same call asks for the other level:

From `examples/levels/src/lib.rs`, lines 463-467:

```rust
    if (scripted && tour.frames_here == STAY) || (!scripted && pressed) {
        let place = &PLACES[tour.visit % 2];
        levels.switch_to(place.level).with_prop(place.template);
        next.set(Game::Loading);
    }
```

`switch_to("Pond")` only notes the wish. The work happens without more code:

1. **At the start of the next frame**, before the game's `Update` systems, the level in
   play is despawned (its root and everything under it) and unloaded: its meshes and
   what was prepared from them for the vector unit (the console's small processor for
   triangles), its textures and their video memory, its collision, its animations, its
   props. That frame is drawn without a level.
2. **Over the following frames** the new level comes in, a part each frame
   ([A loading screen](#a-loading-screen)). `levels.scene()` is `None` meanwhile and
   `levels.progress()` says how far it is.
3. **The level is spawned**, as `Scenes::spawn` does it, again before `Update`.
   `levels.scene()` and `levels.root()` are set, and `levels.just_loaded()` is true for
   that one frame: the moment to place the player.

`with_prop("Gem")` adds a prop (`PROP_Gem`) to the level just asked for; see
[Templates](levels/placing.md#templates). `next.set(Game::Loading)` is the game's own: a Bevy state that
says which screen is up ([below](#what-the-game-spawned-itself)).

Every system that needs the level asks for it and returns when there is none:

From `examples/gleamway/src/world.rs`, lines 314-316:

```rust
    let Some(level) = levels.scene() else {
        return;
    };
```

`levels.unload()` takes the level away without loading another, for the way back to a
title screen:

From `examples/gleamway/src/lib.rs`, lines 474-476:

```rust
    if levels.scene().is_some() || levels.is_loading() {
        levels.unload();
    }
```

If a level cannot be loaded (a missing file, mostly), `levels.error()` says why,
whatever had been loaded of it is unloaded again, and no level is in play. A game on a
disc can do little but say so:

From `examples/levels/src/lib.rs`, lines 293-295:

```rust
    if let Some(error) = levels.error() {
        panic!("could not load the level: {error:?}");
    }
```

### The rule: what is unloaded

**Everything loaded after the first switch belongs to a level, and goes at the next
switch.** Not only the level's own files: also a texture, a mesh, a font or a prop your
code loads while a level is in play.

So a game loads in this order:

1. What stays for the whole game: the player's character, the font, the pictures of the
   user interface, props every level uses.
2. `levels.switch_to(first level)`.
3. From then on, only what belongs to the level in play.

(The line is drawn when the first switch is carried out, at the start of the frame after
the call: `run` in `crates/bevy_ps2/src/levels.rs` takes the *mark* there.)

Why all or nothing? Textures live in the console's 4 MB of video memory, one after
another, like a stack of plates:

```text
video memory      before the switch          after it
                  +------------------+
                  | pond's textures  |       (free again)
  the mark  --->  +------------------+       +------------------+
                  | font, character  |       | font, character  |
                  +------------------+       +------------------+
```

Taking one plate from the middle would leave a hole that only a texture of the same size
or smaller could fill, and after a few levels the free memory would be all holes. Giving
back everything above a mark has no holes, ever, and costs nothing. Meshes and scenes
follow the same rule so that there is one rule to remember.

### Ids of things that are gone

A `SceneId`, `MeshId`, `TextureId` or `FontId` of something that was unloaded is
*stale*. A stale id is harmless:

- a `Mesh3d` with a stale mesh or texture is not drawn; neither is a `Sprite` or a
  `TileMap` with a stale texture; `Text` in a stale font is drawn in the built-in one;
- `Scenes` answers `None`, 0 or nothing about a stale scene, and spawning one gives an
  empty root;
- a stale id never comes to name something loaded later.

`scenes.is_loaded(id)`, `meshes.get(id).is_some()` and `display.has_texture(id)` tell
whether an id is still good. `examples/levels` keeps stale ids on purpose, on four
entities that are never despawned, and asks all of these questions at the end:

From `examples/levels/src/lib.rs`, lines 598-608:

```rust
    let gone = |stale: Option<Stale>| {
        stale.is_some_and(|stale| {
            !scenes.is_loaded(stale.scene)
                && scenes.collision(stale.scene).is_none()
                && scenes.object_count(stale.scene) == 0
                && scenes.marker(stale.scene, "Hut").is_none()
                && meshes.get(stale.mesh).is_none()
                && !display.has_texture(stale.texture)
                && display.texture_size(stale.texture) == (0, 0)
        })
    };
```

### What the game spawned itself

The level's own entities go with it. So does every entity a scene was spawned under
(the root that `spawn_prop` returns, the entity given to `spawn_under`) once that scene
is unloaded: the plugin despawns every entity that carries the `AnimationPlayer` of a
scene that is gone, with its children (`despawn_unloaded` in
`crates/bevy_ps2/src/scene.rs`). What else the game spawned for a level needs one of
these:

- **Make it a child of the level's root.** Right for things that live in the level's
  space: enemies, pickups, bullets.

  From `examples/gleamway/src/world.rs`, lines 403-407:

  ```rust
          commands.spawn((
              Mesh3d::new(kept.wall, white).textured(kept.wall_picture),
              Transform::IDENTITY,
              ChildOf(root),
          ));
  ```

  (`root` is `levels.root()`. The wall's mesh and picture were loaded before the first
  switch, so they stay; only this entity goes with the level.)

- **Tie it to a state.** With Bevy's states (the crate `bevy_state`), whatever is
  spawned with `DespawnOnExit(Game::Playing)` is despawned when that state is left.
  Right for the score line, the pause menu, and the loading screen itself.

  From `examples/levels/src/lib.rs`, lines 88-93:

  ```rust
  #[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
  enum Game {
      #[default]
      Loading,
      Playing,
  }
  ```

  A system added with `OnEnter(Game::Loading)` runs once when that state is entered
  (it puts the loading screen up), one added with `OnEnter(Game::Playing)` once when the
  level is in (it places things), and `.run_if(in_state(..))` keeps a per-frame system
  to its state: [the example's `App`](levels/example.md#a-tour-of-the-source) has all three. The
  dependency line for `bevy_state` is in `examples/levels/Cargo.toml`.

An entity that is forgotten does no harm (its stale ids draw nothing), but it stays in
the world and is looked at every frame. `examples/levels` counts its entities on every
visit to show that none are left.

### Doing it by hand

`Levels` is a few lines over three calls that a game can use directly, for something
that is not a level (a boss's own pictures, a cut-scene). `examples/levels` does it
five times before its first frame, to measure:

From `examples/levels/src/lib.rs`, lines 222-249:

```rust
    let mark = scenes.mark(&display, &meshes);
    for round in 0..5 {
        tour.empty[round] = (ps2_rt::heap::used(), display.free_texture_kb());
        let scene = scenes
            .load_level(PLACES[0].level, &mut display, &mut meshes)
            .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
        let mesh = meshes.add(Mesh::cube(1.0));
        let texture = display.load_texture(8, 8, &[0x80ff_ffff; 64]);
        tour.loaded[round] = (ps2_rt::heap::used(), display.free_texture_kb());
        // ...
        scenes.unload_since(mark, &mut display, &mut meshes);
    }
```

`mark` notes everything that is loaded now ([`LoadMark`](reference.md#loadmark));
`unload_since(mark, ..)` unloads everything loaded after it, whoever loaded it: the
level, and also the cube and the small texture the game made itself.

Marks nest like the stack they stand for: unload the later mark first. Unloading to an
earlier mark takes the later one's things with it. A 2D game without scenes has the same
on [`Display`](reference.md#display) alone (`display.mark()`,
`display.unload_since(mark)`), and `Meshes` has `mark()` and `unload_since` too.

### Letting the engine make the calls

`switch_to` in a system of the game is the plain way, and a good one to learn from. A game
whose levels are joined by doors can leave the calls to the engine: a trigger with
[`LevelExit`](levels/flow.md#the-levelexit-property) set in Blender asks for the next level when
a character with `Traveller` walks in, `PlaceAtSpawn` puts the character at the right spawn
point, and messages such as `LevelLoaded` say what happened. Underneath it is this same
`Levels`: [Level flow by components and messages](levels/flow.md#level-flow-by-components-and-messages).

Two levels in memory at once are possible with marks, as long as they are unloaded in the
reverse order. The engine's own movers then need to be told which level an entity walks
on: put a [`WalkOn(level)`](reference.md#walkon) on it (`collision_for` in
`crates/bevy_ps2/src/level_ref.rs` has the rules). No example does this yet.

### Settings and defaults

There is nothing to set: these are the calls and what they answer.

| Call | Default | What it is |
|---|---|---|
| `switch_to(name)` | | Asks for the level `LVL_<name>`; the old one goes at the start of the next frame. Asking for the level in play loads it afresh |
| `with_prop(name)` | no props | Also loads `PROP_<name>` with the level just asked for. Only right after `switch_to` |
| `unload()` | | Takes the level away without loading another |
| `scene()`, `root()`, `name()` | `None` | The level in play; `None` while there is none or one is loading |
| `just_loaded()` | `false` | True for the first frame in which the game sees a new level |
| `switches()` | 0 | How many levels have been brought in so far |
| `error()` | `None` | Why the last switch failed; no level is in play then |
| `Scenes::mark`, `Scenes::unload_since` | | The same by hand, for something that is not a level |

In Blender the names are what matters:
[`LVL_<Name>` collections](blender/names.md#lvl_name-collections) are what `switch_to("Name")`
loads, [`COL_<Name>` collections](blender/names.md#col_name-collections) the collision loaded
with it, [`PROP_<Name>` collections](blender/names.md#prop_name-collections) what `with_prop`
loads.

### Try changing

Edits to `examples/levels/src/lib.rs`. `./x pc levels --run` to look (Space switches;
F1 lets the script play), `./x pc levels --test` for the checks,
`git checkout examples/levels` to put the file back.

| Change | What you see | What the checks report |
|---|---|---|
| Break a level's name: `level: "Pond",` becomes `level: "Pool",` | The hamlet plays its 40 frames, the loading screen comes up, and the program stops with `could not load the level: File(Error(-1))` | No check line is printed: the test ends as a crash |
| Load the character after the mark: move the line `let mark = scenes.mark(&display, &meshes);` in `setup` up, above `let walker = scenes` | Both levels come and go as before, without the character: the first unload by hand took its scene, and the plugin despawned the entity it hung under | 19 passed, 1 failed: "what was loaded before the first level is still there" |
| In `setup`, delete `scenes.unload_since(mark, &mut display, &mut meshes);` | The hamlet loaded by hand now counts as loaded before the first switch and stays for good: it "arrives" in 4 frames instead of 15 because nothing is read, and it is never unloaded. A white square stands in the middle of the screen: the sprite of `setup`, whose texture should have been stale | 12 passed, 8 failed, among them both "by hand" checks, "ids from before the first unload name nothing now" and "a sprite with an unloaded texture is not drawn" |
| Take `DespawnOnExit(Game::Playing),` off the line of text in `arrive` | Every visit leaves its line of text behind, one on top of the other, and the line no longer shows the free video memory (`play` asks for the one caption, finds several and changes none) | 18 passed, 2 failed: "memory in use is the same to the byte, three rounds running", "no entity is left behind by a level" |
| Delete `commands.entity(copy).insert(ChildOf(root));` | Nothing changes: the copies still leave with the level. Their prop was loaded with the level, so its scene is unloaded with it, and the plugin despawns each copy's root | All 20 checks still pass |

### Common mistakes

- **The character (or the font, or a picture of the user interface) is gone after the
  first change of level**: it was loaded after the first switch, so it belonged to the
  level. Load it in `Startup`, before `switch_to`.
- **A panic in the frames after `switch_to`**: a system used
  `levels.scene().unwrap()`. There is no level while one loads: return early, as above.
- **The game plays in an empty world after a failed load**: the loading screen waited
  only for `progress()` to be `None`. Look at `levels.error()` first, as
  `examples/levels` does, or ask for `levels.scene().is_some()` as well, as
  `examples/gleamway` does.
- **`with_prop` does nothing**: it was called in a later frame than its `switch_to`.
  It adds to a switch that has been asked for and not begun (`Levels::with_prop` in
  `crates/bevy_ps2/src/levels.rs`).
- **The score line of the last level is still on screen**: it was neither a child of the
  level's root nor tied to a state.
- **Less memory is free after every level**: the game loads its sounds again for each
  level. Sounds are not unloaded (see below).

### Used in

Every example in which `Levels` or `LoadMark` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`doors`](levels/flow.md#the-doors-example) | `Levels` at `examples/doors/src/lib.rs` line 189 | Asks for the first level once; from then on the doors do |
| [`gleamway`](examples/gleamway.md) | `Levels` at `examples/gleamway/src/demo.rs` line 334 | A whole game in two levels: switches behind a fade, unloads on the way back to the title |
| [`levels`](levels/example.md#the-levels-example) | `Levels` at `examples/levels/src/lib.rs` line 210 | Two levels switched back and forth twelve times, with the memory in use compared each time round |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Levels` at `examples/lifecycle/tests/pages.rs` line 256 | In a page's snippet, compiled as a test: `switch_to` in `Startup` |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Levels` at `examples/thicket/src/lib.rs` line 151 | One level, the garden, asked for in `setup` |
| [`workflow`](workflow/example.md#the-workflow-example) | `Levels` at `examples/workflow/src/lib.rs` line 210 | Switches to the yard, then reads which level is in play |

### What it costs

Console status: **built for the console, not run on one yet**. No time on a console has
been measured for any of this. What the PC and web runs of `examples/levels` show:

- **A game that never unloads** pays nothing per mesh or per sprite. Until the first
  unload an id is the place in a list, and the renderer finds a mesh or a texture with
  one lookup. The code that switches levels and the code that cleans up after an unload
  are not even part of its program: each is a job that is put on the engine's list at
  the first call of `switch_to` or `unload_since` (`crates/bevy_ps2/src/jobs.rs`).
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
- `Levels` holds one level at a time.
- Sounds are not unloaded: [`Audio`](reference.md#audio) has no call for it. Load the
  sounds of all levels once, before the first switch.

## A loading screen

While a level loads, the player should see that the game is alive. Here that needs no
special screen: the level comes in *a part each frame*, a frame is drawn after each
part, and `levels.progress()` is a number from 0 to 1. So a loading screen is ordinary
text and rectangles that the game keeps drawing.

![The word LOADING over a bar a third full, on a dark background](images/levels/loading-screen.png)
*The loading screen of `examples/levels`, eight frames into the first level.*

The screen is put up when the game enters its loading state:

From `examples/levels/src/lib.rs`, lines 260-284:

```rust
fn open_loading_screen(mut commands: Commands, mut clear: ResMut<ClearColor>) {
    clear.0 = PAPER;
    commands.spawn((
        Text::new("LOADING", 3, BRIGHT),
        Transform::from_xyz(0.0, 40.0, 2.0),
        DespawnOnExit(Game::Loading),
    ));
    // ...
    commands.spawn((
        Bar,
        Quad {
            size: Vec2::new(0.0, 20.0),
            color: BRIGHT,
        },
        Transform::from_xyz(-200.0, -20.0, 2.0),
        DespawnOnExit(Game::Loading),
    ));
}
```

A word, and a [rectangle](2d.md#rectangles) of no width with the game's own `Bar`
component to find it by. (The lines left out spawn a darker rectangle behind it as a
frame.) `DespawnOnExit(Game::Loading)` takes all of it away when the state is left.
Then, every frame of that state:

From `examples/levels/src/lib.rs`, lines 296-308:

```rust
    let Some(done) = levels.progress() else {
        // No switch under way any more: the level is in play.
        if levels.just_loaded() {
            tour.arrivals += 1;
        }
        next.set(Game::Playing);
        return;
    };
    // The bar grows from its left end.
    if let Ok((mut bar, mut at)) = bars.single_mut() {
        bar.size.x = 400.0 * done;
        at.translation.x = -200.0 + 200.0 * done;
    }
```

`progress()` is `Some` while a switch is asked for or under way. The bar's width is 400
pixels times that. A rectangle's place is its middle, so the second line moves the
middle right by half of what the width grew: the left end stays put. When `progress()`
is `None` the level is in, and the game goes to its playing state.

A part is one of:

- 64 KB of a file (the scene, a texture, the collision);
- one texture decoded and copied into video memory;
- about 2000 triangles of meshes handed to the renderer;
- a level's collision put into its lookup grid.

A small level is a dozen parts, so its loading screen is up for a dozen frames at
least: in `examples/levels` 15 frames for the hamlet and 10 for the pond. The parts are
counted as they become known (a level's props are only known once its file is read), so
the bar can step back a little once.

### Behind a fade

With a [fade](ui/screens.md#fades-between-screens) round the switch (cover, switch, load,
uncover) the fade's sprite stays in front of everything up to `Fade::Z`, which is 1000.
Give the loading screen's text and bar a `z` above it, or they are drawn behind a black
screen:

From `examples/gleamway/src/lib.rs`, lines 69-712:

```rust
const Z_LOADING: f32 = Fade::Z + 1.0;
// ...
    commands.spawn((
        LoadingBar,
        Bar::new(Vec2::new(400.0, 16.0), GOLD, Color(60, 64, 100)).value(0.0),
        Anchor::CENTRE.offset(0.0, -20.0),
        Transform::from_xyz(0.0, 0.0, Z_LOADING),
        DespawnOnExit(Screen::Loading),
    ));
```

`gleamway` uses the engine's own [`Bar`](ui/hud.md#panels-bars-and-icons) here, which is
given a value from 0 to 1 and does the arithmetic itself.

### What still stops the picture

A part is not interrupted. Reading 64 KB takes as long as the device takes: a disc must
first find the file, and the development link (`host:`) is slow. A large texture is
decoded and copied in one go. During such a part the picture stands and music from a
file may stutter. The cure is a thread that reads ahead while the game draws, as planned
for music (see the [roadmap](ROADMAP.md)); it is not written. Keep a loading screen
calm: a bar and a word, not an animation that shows every missed frame.

### Settings and defaults

The size of a part is fixed (`PIECE` and `BATCH` in `crates/bevy_ps2/src/scene.rs`).

| Setting | Default | What it is |
|---|---|---|
| `Levels::progress()` | `None` | 0 to 1 while a switch is asked for or under way |
| `Levels::is_loading()` | `false` | Whether a switch is asked for or under way |
| A part of a file | 64 KB | Of the scene, a texture or the collision |
| A part of textures | one texture | Decoded and copied into video memory |
| A part of meshes | about 2000 triangles | Handed to the renderer (whole meshes, until 2048 triangles are passed) |
| A part of collision | one level's | Put into its lookup grid |
| `Loading::level(name)`, `Loading::scene(path)`, `Loading::prop(name)` | | The same machine without `Levels`: call `step(..)` once a frame until it returns the scene |

No example steps a [`Loading`](reference.md#loading) itself; the reference has a sketch.

### Try changing

Edits to `examples/levels/src/lib.rs`, as [above](#try-changing).

| Change | What you see | What the checks report |
|---|---|---|
| Delete `at.translation.x = -200.0 + 200.0 * done;` | The bar grows both ways from the frame's left end and sticks out of it (first pair of pictures) | All 20 checks still pass: they count frames and steps, not pixels |
| Take `DespawnOnExit(Game::Loading),` off the word (the first `spawn` of `open_loading_screen`) | The word LOADING stays over every level (last picture), one more copy on each visit | 18 passed, 2 failed: "memory in use is the same to the byte, three rounds running", "no entity is left behind by a level" |
| Remove both `.with_prop(..)` (in `setup` and in `play`) | The screen is up for 12 and 7 frames instead of 15 and 10: the prop is no longer loaded part by part, but read in one go when `arrive` spawns its first copy | 19 passed, 1 failed: "the copies share the template's meshes and textures" |
| Delete `clear.0 = PAPER;` | From the second switch on, the loading screen stands on the sky's blue: `arrive` set the background and nothing sets it back | Not run: follows from `open_loading_screen` and `arrive`; no check looks at the background |
| In `examples/gleamway/src/lib.rs`: `const Z_LOADING: f32 = Fade::Z + 1.0;` becomes `Fade::Z - 1.0` | The word and the bar are behind the fade's black sprite, which is drawn at `Fade::Z`: a black screen while each level loads (the order follows from `crates/bevy_ps2/src/ui/fade.rs`; the screen was not looked at) | All 33 checks of `gleamway` still pass: none looks at the loading screen's pixels |

![The loading screen: the bar starts at the left end of its frame](images/levels/loading-screen.png)
![The same without the line that moves the bar: it sticks out of the frame on the left](images/levels/loading-bar-middle.png)
*The bar moved as it grows (above) and only widened (below), both at the eighth frame.*

![The hamlet in play with the word LOADING across the middle of the picture](images/levels/loading-word-stays.png)
*The word without `DespawnOnExit(Game::Loading)`: it stays when the state is left.*

### Common mistakes

- **The screen is black while the level loads, then the level appears**: the loading
  screen is behind a fade. Give it a `z` above `Fade::Z`.
- **The bar jumps back once**: the level's props became known. It is at most once per
  level and small; do not drive anything but a bar from `progress()`.
- **The loading screen stays over the level**: its entities carry no
  `DespawnOnExit(..)` of the loading state, or the state is never left.
- **The picture stands still for a moment while loading**: one slow part
  ([above](#what-still-stops-the-picture)).

### Used in

Every example in which `Loading` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`doors`](levels/flow.md#the-doors-example) | `Loading` at `examples/doors/src/lib.rs` line 80 | A state of the game's own, `Loading`: the word on screen goes with it |
| [`gleamway`](examples/gleamway.md) | `Loading` at `examples/gleamway/src/demo.rs` line 319 | A loading screen in front of a fade: its word and its bar (the engine's `Bar`) at a `z` above `Fade::Z` |
| [`levels`](levels/example.md#the-levels-example) | `Loading` at `examples/levels/src/lib.rs` line 97 | A word and a rectangle that grows, shown through a Bevy state and removed with `DespawnOnExit` |

### What it costs

Console status: **built for the console, not run on one yet**. How long a part takes to
load from a disc has not been measured. On a PC the 20 checks of `examples/levels` see
the screen up for 10 to 15 frames per level and the bar grow 8 to 10 times.

## Related chapters

- [Moving between levels](levels/flow.md): doors, travellers, phases and messages.
- [From Blender to the PS2](BLENDER.md): laying out and exporting a level, the `LVL_`,
  `COL_` and `PROP_` collections.
- [Properties in Blender, components in the game](blender-properties.md): how any custom
  property becomes a component, and your own.
- [The `scene` game](examples/scene.md), [`hopper`](examples/hopper.md) and
  [`gleamway`](examples/gleamway.md): whole small games on these levels.
- [Screens, menus and fades](ui.md): the fade round a switch, and bars.
- [Collision](collision.md): walking on the level that was loaded.
- [Distances: load, spawn, draw](distances.md): what is in memory, what exists, what is
  drawn.
- [Reference](reference.md#levels-and-loading): every call of `Levels`, `Loading` and
  `LoadMark`.
