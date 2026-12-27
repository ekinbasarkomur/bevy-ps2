# Spawn points, markers and templates

Where things stand in a level is decided in Blender: an empty marks where the character
starts, and other empties mark where copies of a prop go. This page covers spawn points,
markers and templates, and the two properties that do the same from an object's panel:
`SpawnPoint` and `PropSpawn`.

## Spawn points

A level must say where the player starts, and a level with several entrances must say
where each one is. A *spawn point* is an object of the level with the custom property
[`SpawnPoint`](#the-spawnpoint-property), usually an *empty* (Blender's object with a
place and nothing to draw). The engine does not move the player: the game reads the
place and uses it.

The shortest way reads the place from the level's file, by name:

From `examples/levels/src/lib.rs`, lines 346-349:

```rust
    let start = scenes.spawn_point(level, "Start");
    if let (Some(start), Ok(mut player)) = (start, walkers.single_mut()) {
        *player = start;
    }
```

`walkers` is `Query<&mut Transform, With<Player>>`: the character, found by its marker.

`spawn_point` answers an `Option<Transform>`: the place and the direction the empty has
in Blender, or `None` when the level has no spawn point of that name. The name is the
object's name, unless the property's value is text: then that text is the name
(`SpawnPoint` = `north gate`). `scenes.spawn_points(level)` gives all of them as
(name, `Transform`) pairs, in the order of the file; a level with one start can take the first
and need no name, as [`hopper` does](#the-same-from-code).

A character with the component `PlaceAtSpawn` is put at a spawn point by the engine each time a
level comes in: [Moving between levels](flow.md#level-flow-by-components-and-messages).

The other way waits for the level's entities and asks for the component the property
became. It needs no name, so it suits a level with one start:

From `examples/scene/src/lib.rs`, lines 105-113:

```rust
    spawn_points: Query<&GlobalTransform, With<SpawnPoint>>,
    // ...
    let Some(start) = spawn_points.iter().next().map(|at| at.translation()) else {
        return;
    };
```

The places are relative to the scene's root. A level's root is not moved, so they are
places in the world.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| The property's value | anything | Text names the spawn point (`SpawnPoint` = `north gate`) |
| The spawn point's name | the object's name | Used when the value is not text |
| `scenes.spawn_point(level, name)` | `None` | The place of the first one with that name |
| `scenes.spawn_points(level)` | | Every spawn point as (name, `Transform`), in file order |

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| In `examples/levels`, ask for another name: `scenes.spawn_point(level, "Start")` becomes `"start"` | The character is never moved from the middle of the world, where it was spawned. In the hamlet that is between the hut and the mill, behind the fence, instead of in front of the pond; the pond's start is less than a metre from the middle, so it hardly shows there | 19 passed, 1 failed: "the character is put on the level's spawn point" |
| In `examples/levels`, delete the marker: `commands.spawn((Player, Transform::IDENTITY))` becomes `commands.spawn(Transform::IDENTITY)` | The same picture as in the row above: `arrive` asks for the entity with `Player` and finds none, so nobody is moved | All 20 checks pass: the check about the spawn point looks for the `Player` too, and has nothing to compare |
| In Blender, give the hamlet's `Start` the text value `north gate` and leave the code | The character is not moved when the hamlet arrives; it stays where the last level left it. The place is now called `north gate`, and `"Start"` finds nothing in the hamlet | All 20 checks still pass: the check about the spawn point looks at the last visit only, and that is the pond |
| In Blender, turn the empty `Start` | The character faces the way the empty does: `*player = start;` copies the whole `Transform`, rotation and scale included | Turned by a quarter: all 20 checks pass, for they look at the place only |
| A second spawn point of the same name in one level | `spawn_point` answers the first in the file | With a second `Start` later in the hamlet's file, 9 metres off, all 20 checks pass: the character still goes to the first |
| In `examples/scene`, a second object with the property (it was tried on the level's `Camera`) | The player is put at the camera's place, 4.5 metres up and 5 metres behind the start: the query's first answer was the wrong one. With several spawn points, ask by name | 15 passed, 3 failed: "the player starts on the spawn point", "the character's parts follow the player", "the lawn is green" |

### Common mistakes

- **The player starts at the middle of the world**: `spawn_point` answered `None` and
  the code fell back to zero. The name is compared exactly, capitals included, and a
  text value replaces the object's name.
- **The player starts at the first level's start in the second level too**: the place
  was read once. Read it every time a level arrives (`OnEnter` of the playing state, or
  `levels.just_loaded()`).
- **No spawn point at all**: the exporter's **Include → Custom Properties** is off; see
  [the property](#the-spawnpoint-property).

### Used in

Every example in which `SpawnPoint` or `.spawn_point` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `SpawnPoint` at `examples/bumps/src/lib.rs` line 671 | Reads the start from its hand-written level's objects by the property's name; a check counts one `SpawnPoint` component |
| [`doors`](flow.md#the-doors-example) | `.spawn_point` at `examples/doors/src/lib.rs` line 294 | For its checks: where the level says the player should have arrived |
| [`gleamway`](../examples/gleamway.md) | `.spawn_point` at `examples/gleamway/src/world.rs` line 321 | Asks each level for `Start` when it arrives, and falls back to the middle of the world |
| [`hopper`](../examples/hopper.md) | `SpawnPoint` at `examples/hopper/src/lib.rs` line 203 | Takes the first of `scenes.spawn_points(level)`, before any entity exists, and stops with a message if there is none |
| [`levels`](example.md#the-levels-example) | `.spawn_point` at `examples/levels/src/lib.rs` line 346 | Puts the character on each level's `Start` when the level arrives |
| [`scene`](../examples/scene.md) | `SpawnPoint` at `examples/scene/src/lib.rs` line 105 | Finds the one start by a query for the component |
| [`workflow`](../workflow/example.md#the-workflow-example) | `SpawnPoint` at `examples/workflow/src/lib.rs` line 707 | Named in a check that the described properties list the engine's own too |

### What it costs

Console status: the `SpawnPoint` property and its component **run on a real PlayStation 2**
(`scene`, `hopper`). Asking by name with `spawn_point` came later and passed there in `levels`
and `doors` (27 December 2026). `spawn_point` walks the level's objects once per call
(`Scenes::spawn_points`): call it when a level arrives, not every frame.

## The `SpawnPoint` property

### What it does

Marks where the player starts. A level with several gives each a name, so that the game
can ask for "the north gate" when the player comes in from the north.

### Where to put it in Blender

On an **object** of a level, usually an empty (Add > Empty > Plain Axes): Object tab →
Custom Properties → New. Any type will do; choose **String** to give the place a name
of its own.

![The Custom Properties panel of an empty named Start, with SpawnPoint set to the text north gate](../images/blender/properties-spawn-point.png)
*An empty named `Start` whose `SpawnPoint` is the text `north gate`: the game asks for
`north gate`, not for `Start`.*

How custom properties travel in general is in
[Properties in Blender, components in the game](../blender-properties.md).

### Value and default

| | |
|---|---|
| Value | On, or a text. A text names the place (`north gate`); with a ticked box or a number the place is called by the object's own name |
| Default | Not there: the object is not a spawn point. An unticked checkbox, 0 or `off` is the same ([switch](../blender-properties.md#switches-on-and-off)) |

### What it becomes in the game

The component [`SpawnPoint`](../reference.md#spawnpoint) on the object's entity (a marker
without fields). The place can also be read from the file without waiting for entities:
`scenes.spawn_point(level, "<name>")` and `scenes.spawn_points(level)`
([Spawn points](#spawn-points)).

### Example

In `examples/levels`, both `assets/levels/LVL_Hamlet.glb` and `assets/levels/LVL_Pond.glb`
have an empty `Start` with a ticked checkbox:

```text
SpawnPoint = true
```

so each is called by its object's name, and the game asks for `"Start"`
([above](#spawn-points)).

### The same from code

No example puts the `SpawnPoint` component on an entity of its own: a start made in code
is simply a place the code already knows. What code does with the property is read it.
`examples/hopper` takes the level's first spawn point, whatever its name, before any entity
exists, and stops with a message if the level has none:

From `examples/hopper/src/lib.rs`, lines 201-205:

```rust
    // Where the hopper starts: the level's spawn point.
    let Some((_, start)) = scenes.spawn_points(level).next() else {
        panic!("the level needs an object with SpawnPoint");
    };
    let start = start.translation;
```

### What the converter and the loader do

1. **Export** (Blender): the glTF exporter writes the object's custom properties into
   the file as that node's `extras`: `"extras": {"SpawnPoint": true}`.
2. **Build**: `tools/gltf2scene.py`, function `properties_of`, writes every property
   into the scene file (`LVL_Hamlet.scn`) as a name and a number or a text. A checkbox
   becomes 1 or 0. Any value is allowed, so it prints nothing for it.
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads the pairs back into each
   object's list. From then on `Scenes::spawn_points` answers from that list: the name
   is the value if it is text, otherwise the object's name.
4. **Spawn**: `Scenes::spawn_under` inserts the `SpawnPoint` component on the entity of
   every object whose property is switched on (`properties.on("SpawnPoint")`,
   [the rule](../blender-properties.md#switches-on-and-off)).

Every property is also kept in the entity's [`Properties`](../reference.md#properties).

### Try changing

Tried on the empty `Start` of `examples/scene` (`assets/levels/LVL_Hamlet.glb`), whose
value is a ticked checkbox. To try one yourself, change the property in
`examples/scene/art/Hamlet.blend`, export, and run `./x pc scene --test`:

| Change | What you see | What the checks report |
|---|---|---|
| Zero, or the checkbox not ticked: `SpawnPoint` = 0 | The same as the property removed: no spawn point, and so no player at all | 15 passed, 3 failed: "the player starts on the spawn point", "the character's parts follow the player", "the character has Idle and Walk, and idles" |
| Another number: `SpawnPoint` = -3 | Nothing changes: every number but 0 is on | All 18 checks still pass |
| Text: `SpawnPoint` = `north gate` | In `scene` nothing changes (its query needs no name). In a game that asks by name, the name is now `north gate` | All 18 checks still pass; for the other case see [Spawn points](#try-changing) |
| Missing: the property removed | No player at all: `scene` waits for a spawn point before it spawns one. The level stands empty | 15 passed, 3 failed: "the player starts on the spawn point", "the character's parts follow the player", "the character has Idle and Walk, and idles" |
| On another kind of object as well: `SpawnPoint` on the level's `Camera` | Any object can be a spawn point. `scene` takes the first its query gives, now the camera: the player starts 4.5 metres up | 15 passed, 3 failed: "the player starts on the spawn point", "the character's parts follow the player", "the lawn is green" |
| Together with `PropSpawn` = `Lantern` on the same empty | Both work: the player starts there, and a third lantern stands at the start | 17 passed, 1 failed: "a lantern appears at each PropSpawn" (it counts three props and two lanterns) |

### Common mistakes

- **The place is not found, and the property is there**: its checkbox is not ticked, or its
  value is 0 or `off`. Then the object is no spawn point.
- **`spawn_point(level, "Start")` is `None` although the empty is called `Start`**: the
  property's value is text, and that text is the name now.
- **It is on the collection, the mesh data or a material**: it must be on the object.

### Used in

Every example in which `"SpawnPoint"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `"SpawnPoint"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` | `Start` in its hand-written level; the first of `scenes.spawn_points(level)` |
| [`doors`](flow.md#the-doors-example) | `"SpawnPoint"` at `examples/doors/make-assets.py` line 105 | Named places, `start` and `from hall` among them, that `SpawnAt` and `PlaceAtSpawn` ask for |
| [`dusk`](../lighting/examples.md#the-dusk-example) | `"SpawnPoint"` in `examples/dusk/assets/levels/LVL_Yard.glb` | Its level has a `Start` with the property; the example's code does not ask for it |
| [`gleamway`](../examples/gleamway.md) | `"SpawnPoint"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` | Each level has a `Start`, asked for with `scenes.spawn_point(level, "Start")` |
| [`hopper`](../examples/hopper.md) | `"SpawnPoint"` in `examples/hopper/assets/levels/LVL_Pond.glb` | Where the hopper starts, and returns to after a splash; the first of `scenes.spawn_points(level)` |
| [`levels`](example.md#the-levels-example) | `"SpawnPoint"` in `examples/levels/assets/levels/LVL_Hamlet.glb` | Each level has a `Start`; the character is put there when the level arrives |
| [`scene`](../examples/scene.md) | `"SpawnPoint"` in `examples/scene/assets/levels/LVL_Hamlet.glb` | The empty `Start`; the walker is put there with a query for `With<SpawnPoint>` |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"SpawnPoint"` at `examples/workflow/make-assets.py` line 276 | `start`, where the yard is entered |

### Limits and messages

- Console status: `examples/scene`, which uses it, has passed its checks on a real
  PlayStation 2.
- Two spawn points with the same name: `spawn_point` gives the first in the file. Give
  each its own name.
- The converter prints nothing for it. The exporter must have
  **Include → Custom Properties** on, or it does not arrive.

## Markers and templates

A level says *where* things are; the game decides *what* they are. A **marker** is an
object with a name, usually an empty, that the game asks for by that name. A
**template** is a prop made once in Blender, of which the game spawns one more copy at
every marker: an enemy, a pickup.

### Finding things by name

One object, by its whole name:

From `examples/surfaces/src/lib.rs`, lines 140-147:

```rust
    let place = |name: &str| {
        scenes
            .marker(level, name)
            .unwrap_or_else(|| panic!("the yard has no object called {name}"))
            .translation
    };
    commands.insert_resource(Yard {
        wall: place("Wall"),
```

`marker` answers where the object is as an `Option<Transform>`, read from the file: no
entity is needed, and none is searched. `surfaces` keeps the places of eight objects this
way, to know which pixels its checks have to look at, and stops with a message when the
level lacks one.

A family of objects, by the start of their names (Blender names copies `Crate`,
`Crate.001`, `Crate.002`), is `scenes.markers(level, "Crate")`: every object whose name
starts so, with its place, in the order of the names. It is used
[below](#templates).

What an object *is* is better said by a property than by its name: `gleamway` finds the end of
its second level by a component made from the property `Goal`, and the object may be called
anything ([Properties that become components](../blender-properties.md#properties-that-become-components)).

The *entity* spawned for an object, when the game wants to change it rather than know
where it is:

From `examples/levels/src/lib.rs`, lines 390-393:

```rust
        let hut = players
            .get(root)
            .ok()
            .and_then(|player| scenes.entity_named(player, "Hut"));
```

`players` is a `Query<&AnimationPlayer>` and `root` the level's root: the
`AnimationPlayer` on a scene's root knows the entity of each of its objects.

Names are looked up in a sorted list made when the scene was loaded, so the cost does
not grow with the number of entities. The places are relative to the scene's root; a
level's root is not moved, so they are places in the world.

### Templates

A template is a prop: a collection [`PROP_<Name>`](../blender/names.md#prop_name-collections),
exported once (`assets/props/PROP_Gem.glb`). `spawn_prop` makes one more copy of it:

From `examples/levels/src/lib.rs`, lines 356-372:

```rust
    let markers: Vec<Transform> = scenes
        .markers(level, place.markers)
        .map(|(_, at)| at)
        .collect();
    for at in &markers {
        let above = Transform::from_translation(at.translation + Vec3::Y * 1.6);
        let copy = scenes
            .spawn_prop(
                place.template,
                above,
                &mut commands,
                &mut display,
                &mut meshes,
            )
            .unwrap_or_else(|error| panic!("could not spawn {}: {error:?}", place.template));
        commands.entity(copy).insert(ChildOf(root));
    }
```

`place.markers` is `"Lantern."` in the hamlet and `"Stone."` in the pond;
`place.template` is `"Gem"` and `"Lantern"`. So a gem floats 1.6 metres over each of
the hamlet's two lanterns, and a lantern over each of the pond's four stepping stones.
The places are collected first because `markers` borrows `scenes` and `spawn_prop`
changes it. `spawn_prop` returns the copy's root; as a child of the level's root it
leaves with the level.

Every copy draws from the same meshes and textures: the file is read once, and a
hundred bats take the memory of one plus a hundred sets of entities.

The first `spawn_prop` of a prop that is not loaded reads its file, which stops the
game for a moment. Load it with the level instead, part by part:

From `examples/levels/src/lib.rs`, lines 253-255:

```rust
    levels
        .switch_to(PLACES[0].level)
        .with_prop(PLACES[0].template);
```

A prop loaded this way belongs to the level
([the rule](../levels.md#the-rule-what-is-unloaded)) and is loaded again with the next level that
asks for it. A prop every level uses can be loaded once, before the first switch:

From `examples/extras/src/lib.rs`, lines 224-226:

```rust
    let crates = scenes
        .load_prop("Crate", &mut display, &mut meshes)
        .unwrap();
```

When the level itself should say which prop appears where, use
[the `PropSpawn` property](#the-propspawn-property) instead: that needs no code at all.

### Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `scenes.marker(level, name)` | `None` | Where that object is, read from the file |
| `scenes.markers(level, prefix)` | | Every object whose name starts so, in the order of the names |
| `scenes.entity_named(player, name)` | `None` | The entity spawned for an object |
| `scenes.spawn_prop(name, at, ..)` | | One more copy of `PROP_<name>` at a place; returns its root |
| `scenes.load_prop(name, ..)` | | Loads a prop before it is needed; a second call returns the same scene |
| `levels.switch_to(..).with_prop(name)` | | Loads a prop with the level, so the first copy does not stop the game |

### Try changing

Edits to `examples/levels/src/lib.rs`, as [above](../levels.md#try-changing).

| Change | What you see | What the checks report |
|---|---|---|
| A shorter start of the name: `markers: "Stone.",` becomes `markers: "S",` | Six lanterns in the pond instead of four: `Start` and `Sun` begin with S too, so one floats over the character's head (first pair of pictures) | 19 passed, 1 failed: "a template at every marker: two gems, four lanterns" |
| No dot: `markers: "Lantern.",` becomes `markers: "Lantern",` | Nothing changes: the hamlet has only `Lantern.Hut` and `Lantern.Pond`. An object named `Lanterns` would now be found too | All 20 checks pass. (In a copy of `scene` with an empty called `Lanterns` added, `markers(level, "Lantern")` gave three names and `markers(level, "Lantern.")` two) |
| Another template: `template: "Gem",` becomes `template: "Flag",` | A flag flies over each of the hamlet's lanterns (second pair). The hamlet places a flag itself with `PropSpawn`, so the file was loaded already | All 20 checks still pass |
| A template that does not exist: `template: "Gem",` becomes `template: "Coin",` | The program stops on the first loading screen with `could not load the level: File(Error(-1))`: `with_prop` asked for `PROP_Coin` | No check line is printed: the test ends as a crash |
| Lower the copies: `Vec3::Y * 1.6` becomes `Vec3::Y * 0.0` | Each copy sits at its marker's own place: the gems inside the lanterns, the lanterns sunk into the stones | All 20 checks pass: they count copies, not places |

![The pond with a lantern over each of four stepping stones](../images/levels/pond-as-it-is.png)
![The same with markers "S": a fifth lantern floats over the character's head](../images/levels/pond-prefix-s.png)
*Markers `"Stone."` (above) and `"S"` (below), which also finds `Start` and `Sun`.*

![The hamlet with a small gem over each of its two lanterns](../images/examples/levels.png)
![The same with a flag over each lantern](../images/levels/hamlet-flags.png)
*The template `"Gem"` (above) and `"Flag"` (below).*

### Common mistakes

- **Too many copies**: `markers` matches the start of a name. `"Bat"` also finds
  `Battery`. End a family's name with a dot (`"Bat."`), as `examples/levels` does.
- **`marker` answers `None`**: names are compared exactly, capitals included, and
  Blender may have renamed a copy (`Goal.001`).
- **A hitch when the first enemy appears**: its prop was not loaded. Use `with_prop` or
  `load_prop`.
- **A prop loaded with `load_prop` is gone after a change of level**: it was loaded
  after the first switch. Load what stays before it.

### Used in

Every example in which `.marker`, `.markers` or `.spawn_prop` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | `.spawn_prop` at `examples/auto-lod/src/lib.rs` line 125 | Spawns its one model, the prop `Statue`, at the middle of the world |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `.spawn_prop` at `examples/extras/src/lib.rs` line 286 | Spawns the prop `Rock`, whose three objects become one entity with levels of detail |
| [`gleamway`](../examples/gleamway.md) | `.marker` at `examples/gleamway/src/demo.rs` line 605 | Finds the pond's `Goal`: the game puts a trigger and a hum there, and its checks measure the distance to it |
| [`levels`](example.md#the-levels-example) | `.marker` at `examples/levels/src/lib.rs` line 603; `.markers` at line 357; `.spawn_prop` at line 363 | One copy of a prop at every object whose name starts with the level's marker name |
| [`surfaces`](../effects.md#the-surfaces-example) | `.marker` at `examples/surfaces/src/lib.rs` line 142 | Reads where the yard's named objects are, to know which pixels to look at |

### What it costs

Console status: **passed on a console**, in `levels` and `extras` (27 December 2026). A name
is at most 255 bytes. `marker` is a search in a sorted list; `markers` finds the first match
the same way and walks on from there (`Scenes::markers` in `crates/bevy_ps2/src/scene.rs`). A
copy costs its entities, nothing else: `examples/levels` checks that spawning the copies
changes neither the number of meshes and scenes nor the free video memory.

## The `PropSpawn` property

### What it does

A prop appears at the object: the level itself says which prop goes where, with no
code. One empty per lantern, each naming the prop `Lantern`.

### Where to put it in Blender

On an **object** of a level, usually an empty: Object tab → Custom Properties → New,
type **String**. The prop is a [`PROP_<Name>`](../blender/names.md#prop_name-collections)
collection exported to `assets/props/`.

### Value and default

| | |
|---|---|
| Value | Text: the prop's name without `PROP_` (`Lantern` for `PROP_Lantern`) |
| Default | Not there: nothing appears |

### What it becomes in the game

The component [`PropSpawn { prop }`](../reference.md#propspawn) on the object's entity.
Loading the level (`Scenes::load_level`, `Levels::switch_to`) loads the prop's file
along with it, and spawning the level spawns the prop as the entity's child, with an
[`AnimationPlayer`](../reference.md#animationplayer) on the entity, whether or not the
prop has animations. Despawning the entity removes the prop.

### Example

In `examples/scene`, the level `assets/levels/LVL_Hamlet.glb` has three empties with
the property: `Lantern.Pond` and `Lantern.Hut` with

```text
PropSpawn = Lantern
```

and `Flag.Spot` with `PropSpawn` = `Flag`. The game finds what was placed by the
component; here to start each prop's animation, if it has one:

From `examples/scene/src/lib.rs`, lines 154-162:

```rust
fn start_props(
    scenes: Res<Scenes>,
    mut fresh: Query<(&mut AnimationPlayer, Has<PropSpawn>, Has<Player>), Added<AnimationPlayer>>,
) {
    for (mut player, is_prop, is_player) in &mut fresh {
        let scene = player.scene();
        if is_prop && scenes.animations(scene).next().is_some() {
            player.play(0);
        }
```

A level's own properties can ride on the same empty. In `examples/hopper` the five
empties `Gem.1` to `Gem.5` carry `PropSpawn` = `Gem` and the game's own `Pickup`, which the
game has registered as a component. One query finds everything there is to take:

From `examples/hopper/src/lib.rs`, line 303:

```rust
    gems: Query<(Entity, &GlobalTransform), With<Pickup>>,
```

When the hopper reaches one, the marker's entity is despawned, and the gem, its child, goes
with it.

### The same from code

Putting a `PropSpawn` component on an entity in code makes nothing appear: the prop is
spawned when the level is, from the level's file. From code, the same is
`Scenes::spawn_prop` at the place of a marker, with the copy made a child of the
level's root, as in [Templates](#templates):

From `examples/levels/src/lib.rs`, lines 362-371:

```rust
        let copy = scenes
            .spawn_prop(
                place.template,
                above,
                // ...
            )
            .unwrap_or_else(|error| panic!("could not spawn {}: {error:?}", place.template));
        commands.entity(copy).insert(ChildOf(root));
```

The difference: `spawn_prop` makes a new root entity for the copy; `PropSpawn` hangs
the prop under the object's own entity.

### What the converter and the loader do

1. **Export** (Blender): the object's custom properties become the node's `extras`:
   `"extras": {"PropSpawn": "Lantern"}`.
2. **Build**: `tools/gltf2scene.py`, function `properties_of`, writes the pair into the
   level's scene file as a name and a text. A `PROP_` at the front of the text is taken
   off. It does not check that the prop exists. `tools/assets.py` converts `PROP_Lantern.glb` into
   `props/PROP_Lantern.scn` like any other file.
3. **Load**: `Job::accept` in `crates/bevy_ps2/src/scene.rs` notes every object whose
   `PropSpawn` is text; `Loading::step` then loads `props/PROP_<value>.scn` for each,
   part by part, before the level is finished (a file loaded before is not read again).
4. **Spawn**: `Scenes::spawn_under` inserts `PropSpawn { prop }` on the entity
   (`properties.text("PropSpawn")`) and spawns the prop's objects as its children.

### Try changing

Tried on the level of `examples/scene` (`assets/levels/LVL_Hamlet.glb`); to try one
yourself, change the property in `examples/scene/art/Hamlet.blend` and export:

| Change | What you see | What the checks report |
|---|---|---|
| A number instead of text: `PropSpawn` = 3 on `Lantern.Hut` (zero and negative numbers are the same) | No lantern on the hut. `scene` prints nothing. A game with a [list file](../workflow/checks.md#without-a-list-file) gets a warning in the build: `'PropSpawn' should be text, and is 3` | 17 passed, 1 failed: "a lantern appears at each PropSpawn" |
| A prop that does not exist: `PropSpawn` = `Lamp` on `Lantern.Hut` | The program stops at once with `could not load the level or the character: Err(File(Error(-1))) Ok(SceneId(1))` | No check line is printed: the test ends as a crash |
| The prefix in the value: `PropSpawn` = `PROP_Lantern` | Nothing changes: the build takes the prefix off (`strip_prefix` in `tools/props.py`) | All 18 checks still pass |
| Missing: the property removed from `Flag.Spot` | No flag | 14 passed, 4 failed: "a lantern appears at each PropSpawn", "the flag's cloth hangs on four bones", "the bones bend the cloth", "the cloth keeps moving" |
| On a mesh object: `PropSpawn` = `Lantern` on `Hut` | The hut is still drawn, and a third lantern hangs at the hut's own origin as its child | 17 passed, 1 failed: "a lantern appears at each PropSpawn" (it counts three props and two lanterns) |
| Together with `Rotate` = 2 on `Lantern.Pond` | The lantern turns with its empty, about a third of a turn a second, while it bobs | 17 passed, 1 failed: "the windmill's Rotate property turns it" (it counts one turning object) |

### Common mistakes

- **The level does not load at all**: a `PropSpawn` names a prop whose file is not in
  `assets/props/`. Compare the names letter by letter, capitals included.
- **Nothing appears**: the value is a number or a checkbox, not text; or the name is
  spelt otherwise (`Propspawn` is not `PropSpawn`); or the exporter's **Include → Custom
  Properties** is off.
- **The prop stands at an odd angle or size**: it is a child of the empty, so it takes
  the empty's rotation and scale.

### Used in

Every example in which `"PropSpawn"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `"PropSpawn"` in `examples/city/assets/levels/LVL_City_0x0.glb` | Buildings, lamps, cars and bins: every tile is laid out from copies |
| [`fields`](../tiles/examples.md#the-fields-example) | `"PropSpawn"` in `examples/fields/assets/levels/LVL_Field_10x20.glb` | A post in the first tile and a beacon in a later one |
| [`gleamway`](../examples/gleamway.md) | `"PropSpawn"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` | The same lanterns, flag and gems, loaded and unloaded with their levels |
| [`hopper`](../examples/hopper.md) | `"PropSpawn"` in `examples/hopper/assets/levels/LVL_Pond.glb` | `PropSpawn` = `Gem` on five empties, which also carry the game's own `Pickup` property (a component by `.property`) |
| [`levels`](example.md#the-levels-example) | `"PropSpawn"` in `examples/levels/assets/levels/LVL_Hamlet.glb` | Two lanterns and a flag in the hamlet, five gems in the pond, gone and back with each switch |
| [`lod`](../lod/examples.md#the-lod-example) | `"PropSpawn"` at `examples/lod/make-assets.py` line 34 | The tower, on an empty that also carries `LodHide` |
| [`playground`](../blender/playground.md#the-playground-example) | `"PropSpawn"` at `examples/playground/make-assets.py` line 172 | The machine: the empty `Machine` puts the prop `Swinger` there |
| [`rally`](../examples/rally.md) | `"PropSpawn"` in `examples/rally/assets/levels/LVL_Circuit.glb` | 89 empties place the posts, the trees and the sign around the circuit |
| [`scene`](../examples/scene.md) | `"PropSpawn"` in `examples/scene/assets/levels/LVL_Hamlet.glb` | Two lanterns and a flag appear on three empties |
| [`streaming`](../tiles/examples.md#the-streaming-example) | `"PropSpawn"` at `examples/streaming/make-assets.py` line 48 | A line of crates; one of them has a `SpawnRadius` of its own |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"PropSpawn"` at `examples/workflow/make-assets.py` line 179 | The lamps of the yard |

### Limits and messages

- Console status: `examples/scene` and `examples/rally` have passed their checks on a
  real PlayStation 2.
- All copies share the prop's meshes and textures.
- In a game with a [list file](../workflow/checks.md#without-a-list-file) the build warns about a value that is not text:
  `'PropSpawn' should be text, and is 3`. A missing prop shows only when the level is
  loaded: the load fails with the file's error.
