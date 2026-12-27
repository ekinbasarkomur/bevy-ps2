# A tour of the `levels` example

The example program of the chapter [Levels and loading](../levels.md), read from top to
bottom: what it shows, its source in reading order, what its checks prove, and changes to try.
It makes the calls itself, so that each can be seen and measured. The same job by components
(a door that is a trigger, a character that travels) is
[the `doors` example](flow.md#the-doors-example).

## The `levels` example

### What it shows

Two levels switched back and forth behind a loading screen: unloading with memory and
video memory counted each time round, loading a part each frame, a character put on
each level's spawn point, props placed at named markers.

![The hamlet: a hut, a windmill, a pond, and a gem floating over each of two lanterns](../images/examples/levels.png)
![The pond level: stepping stones over water, a lantern floating over each](../images/levels/pond-as-it-is.png)
*The two levels: the hamlet with a gem over each of its two lanterns (above), the pond
with a lantern over each of its four stepping stones (below).*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc levels --run` |
| In a browser | `./x web levels --run` |
| On a console | `./x ps2 levels --release --run` |
| Its checks | `./x pc levels --test`, `./x web levels --test`, `./x ps2 levels --release --test` |

### Controls

✕ (Space on the keyboard): the other level. Nothing else is read; the character stands.

In the PC's window and on the web page the button is yours from the first level, and
the checks do not run. F1 (or "Play by itself" on the page) starts the game again with
its script. In a test and on a console the script switches twelve times by itself, 40
frames in each level; after that the button is yours.

### Its assets

Eight files in `examples/levels/assets/`, all copies of other examples' exports:

| File | From | What it is |
|---|---|---|
| `levels/LVL_Hamlet.glb`, `collision/COL_Hamlet.glb` | `examples/scene` (`art/Hamlet.blend`) | The hamlet: 17 objects, among them `Start`, `Lantern.Pond`, `Lantern.Hut`, `Flag.Spot`, `Hut` |
| `props/PROP_Lantern.glb`, `props/PROP_Flag.glb` | `examples/scene` | A lantern that bobs; a flag on bones |
| `characters/CH_Walker.glb` | `examples/scene` | The character that stays |
| `levels/LVL_Pond.glb`, `collision/COL_Pond.glb` | `examples/hopper` (`art/Pond.blend`) | The pond: `Stone.1` to `Stone.4`, `Start`, `Goal`, `Gem.1` to `Gem.5` |
| `props/PROP_Gem.glb` | `examples/hopper` | A gem that turns (`Rotate`) |

To change a level, open the `.blend` of the example it came from, export, and copy the
`.glb` here; the build converts it ([Assets and file names](../assets.md)).

### A tour of the source

All of it is `examples/levels/src/lib.rs`.

**The app.** Two plugins (the engine's, and Bevy's states), a resource `Tour` for what
the checks look at, and the state `Game` with its two values. `setup` runs once;
`open_loading_screen` and `arrive` run when their state is entered; `loading_screen`
and `play` run every frame of their state; `checks` runs first in every frame.

From `examples/levels/src/lib.rs`, lines 176-201:

```rust
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(PAPER))
        // ...
        .init_state::<Game>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Game::Loading), open_loading_screen)
        .add_systems(OnEnter(Game::Playing), arrive)
        .add_systems(
            Update,
            (
                loading_screen.run_if(in_state(Game::Loading)),
                play.run_if(in_state(Game::Playing)),
            ),
        )
        .add_systems(First, checks)
        .run();
```

**The two places.** Which level, which prop the game puts into it, and the start of the
names that say where:

From `examples/levels/src/lib.rs`, lines 66-79:

```rust
const PLACES: [Place; 2] = [
    // A gem over each of the hamlet's two lanterns.
    Place {
        level: "Hamlet",
        template: "Gem",
        markers: "Lantern.",
    },
    // A lantern on each of the pond's four stepping stones.
    Place {
        level: "Pond",
        template: "Lantern",
        markers: "Stone.",
    },
];
```

Each level gets the *other* level's prop on purpose: the gem is not among the hamlet's
own files, so it must be asked for with `with_prop`.

**`setup`** loads the character, which stays: its scene is kept in the resource `Kept`, its
entity is found by the marker `Player` wherever it is needed
([Switching and unloading levels](../levels.md#switching-and-unloading-levels)), then loads and
unloads the hamlet five times by hand and notes the memory each time
([Doing it by hand](../levels.md#doing-it-by-hand)), then asks for the first level. On the first
round it also keeps the ids of what it is about to unload, on two entities that are
never despawned: these are stale from the first frame on.

**`open_loading_screen`** and **`loading_screen`** are the whole of
[A loading screen](../levels.md#a-loading-screen). `loading_screen` also counts, for the checks, the
frames it ran and how often the bar grew.

**`arrive`** runs once per visit, when the state becomes `Game::Playing`. It sets the
sky's colour, puts the character (the entity with `Player`) on the spawn point ([Spawn points](placing.md#spawn-points)),
spawns the copies ([Templates](placing.md#templates)) and notes whether spawning them loaded
anything:

From `examples/levels/src/lib.rs`, lines 355-374:

```rust
    let before = (meshes.len(), scenes.len(), display.free_texture_kb());
    // ...
    tour.copies.push(markers.len());
    tour.copies_shared = before == (meshes.len(), scenes.len(), display.free_texture_kb());
```

Then it spawns the line of text over the level with `DespawnOnExit(Game::Playing)`. On
the first visit only, it finds the hut by its name and keeps a mesh and a texture *of
this level* on two entities that do not belong to the level: a white mesh and a small
picture at the top of the screen. They are there to become stale.

**`play`** runs every frame in a level. It measures:

From `examples/levels/src/lib.rs`, lines 438-444:

```rust
    let figures = Figures {
        heap: ps2_rt::heap::used(),
        video_kb: display.free_texture_kb(),
        entities: entities.iter().len(),
        meshes: meshes.len(),
        scenes: scenes.len(),
    };
```

keeps the figures of the thirtieth frame of each visit, and switches
([above](../levels.md#switching-and-unloading-levels)) when the script's 40 frames are over or ✕ is
pressed. **The part that plays by itself** is that one condition:
`bevy_ps2::self_play()` is true in a test and on a console, and for twelve visits the
script stands in for the button
([Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves)).

**`checks`** waits for the twelfth visit to be measured, then compares. The heart of it
is one helper: every visit from `first` on must equal the visit of the same level in
the reference round.

From `examples/levels/src/lib.rs`, lines 537-550:

```rust
    let same_from = |first: usize, what: fn(&Figures) -> usize| {
        tour.figures.len() == VISITS
            && tour
                .figures
                .iter()
                .enumerate()
                .skip(first)
                .all(|(visit, figures)| what(figures) == what(&tour.figures[first + visit % 2]))
    };
    let same = |what: fn(&Figures) -> usize| same_from(0, what);
    t.check(
        "memory in use is the same to the byte, three rounds running",
        same_from(SETTLED, |f| f.heap),
    );
```

### What it checks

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

What they prove, by group:

- **The first three**: loading really is spread over frames (at least 5 each time) and
  `progress()` really grows (at least 4 times), so a loading screen moves.
- **The two "by hand"**: `mark` and `unload_since` alone give memory and video memory
  back exactly, with no entity involved.
- **The next five**: the same with `Levels`, entities and all. Nothing grows from visit
  to visit: not memory (from the third round on), not video memory, not the number of
  entities, meshes or scenes. "Different amounts of video memory" shows that the
  comparison is not between two equal numbers by accident.
- **Spawn point, template, copies, name, collision**: what `arrive` did worked, and the
  level came with its collision. The spawn point's check reflects the last visit only.
- **"Still there"**: the character loaded before the first switch survived twelve of
  them.
- **The last four**: stale ids. They answer nothing, the entities that carry them were
  not despawned and broke nothing in hundreds of frames, and the pixel under the small
  picture changed when its texture was unloaded and stayed so.

### Ideas to change

The tables above have more: [switching](../levels.md#try-changing), [the loading
screen](../levels.md#try-changing-1), [markers](placing.md#try-changing-2).

| Change | What happens |
|---|---|
| Stay longer: `const STAY: u32 = 40;` becomes `120` | The script waits 120 frames in each level before it switches (`play`); it measures at frame 30 as before |
| Another button: `GamepadButton::South` becomes `GamepadButton::East` | ○ (V on the keyboard) switches, ✕ does nothing; the script does not use the button (`play`) |
| Another sky: the three numbers of `const SKY` | The background of both levels (`arrive` sets it); the loading screen keeps its own, `PAPER` |
| Bigger letters: the `3` in `Text::new("LOADING", 3, BRIGHT)` becomes `5` | A larger word on the loading screen: letters of 40 pixels instead of 24 (`Text::new` takes 8 pixels times this number) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 268 |
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 244; `TextureId` at line 135 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 263 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 335 |
| [Bone names](../animation/bones.md#bone-names) | `.entity_named` at `src/lib.rs` line 393 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Walker.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 177 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 207; `SceneId` at line 104 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Hamlet.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Hamlet.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Flag.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](../blender/names.md#marker-names-name-name001-name002) | `.marker` at `src/lib.rs` line 603; `.markers` at line 357 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.collision` at `src/lib.rs` line 589 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 473 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 433; `GamepadButton` at line 462 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 459 |
| [Switching and unloading levels](../levels.md#switching-and-unloading-levels) | `Levels` at `src/lib.rs` line 210 |
| [A loading screen](../levels.md#a-loading-screen) | `Loading` at `src/lib.rs` line 97 |
| [Spawn points](placing.md#spawn-points) | `.spawn_point` at `src/lib.rs` line 346 |
| [The `SpawnPoint` property](placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [Markers and templates](placing.md#markers-and-templates) | `.marker` at `src/lib.rs` line 603; `.markers` at line 357; `.spawn_prop` at line 363 |
| [The `PropSpawn` property](placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [States](../lifecycle/states.md) | `OnEnter` at `src/lib.rs` line 191; `NextState` at line 291; `DespawnOnExit` at line 265 |
| [Update systems](../lifecycle/update.md) | `run_if` at `src/lib.rs` line 196 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 240 |
| [Materials](../models/materials.md) | `.textured` at `src/lib.rs` line 240 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 502 |

- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Levels`](../reference.md#levels), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Sprite`](../reference.md#sprite),
  [`Text`](../reference.md#text), [`TextureId`](../reference.md#textureid). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** 8 files in `examples/levels/assets/`. The build converts them ([Assets and
  file names](../assets.md)).

### Console status

Passed on a console on 27 December 2026: 20 of 20 checks. Everything is in
`examples/levels/src/lib.rs`; `assets/` holds the levels and props of `scene` and `hopper`.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
