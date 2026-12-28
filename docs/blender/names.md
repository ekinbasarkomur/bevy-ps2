# Collection names and marker names

Names carry meaning in a Blender file made for this engine: the prefix of a collection
says what it becomes (a level, its collision, a prop, a character, or nothing), and an
object's name ending says it is a marker. One section per name.

## `LVL_<Name>` collections

### What it does

A collection whose name starts with `LVL_` is the part of a level you see: the ground,
the walls, the camera, the sun, and the empties that say where things go. With the
[`COL_`](#col_name-collections) collection of the same name it makes one level.

### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property: double-click
the collection's name to change it. Give the collection a glTF exporter that writes to
`assets/levels/LVL_<Name>.glb`
([the steps](../BLENDER.md#setting-up-the-exporters-step-by-step)). The pictures under
[The layout](../BLENDER.md#the-layout) show `LVL_Hamlet` in the Outliner and in the viewport.

### Value and default

| | |
|---|---|
| Value | The rest of the name is the level's name: `LVL_Hamlet` is the level `Hamlet`. Spelt exactly, capitals included |
| Default | A collection with no prefix is not exported at all |

### What it becomes in the game

The scene that [`Scenes::load_level("<Name>", ..)`](../reference.md#scenes) loads, from
`levels/LVL_<Name>.scn`, together with `collision/COL_<Name>.scn` if there is one and the
props its [`PropSpawn`](../levels/placing.md#the-propspawn-property) objects ask for. See
[Scenes from Blender](in-the-game.md#scenes-from-blender) and
[Switching and unloading levels](../levels.md#switching-and-unloading-levels).

### Example

In `examples/scene/art/Hamlet.blend`, a collection named:

```text
LVL_Hamlet        exported to //../assets/levels/LVL_Hamlet.glb
```

### The same from code

The name appears in code without its prefix, once:

From `examples/scene/src/lib.rs`, lines 82-83:

```rust
    // The level is LVL_Hamlet plus COL_Hamlet; its lanterns (PROP_Lantern) come with it.
    let level = scenes.load_level("Hamlet", &mut display, &mut meshes);
```

A level need not come from Blender: a script can write the same `.glb`
(`examples/aim-targets/make-assets.py` writes `LVL_Range.glb`).

### What the converter and the loader do

1. **Export**: Blender writes the collection's objects to
   `assets/levels/LVL_<Name>.glb`.
2. **Build**: `tools/assets.py` looks at the file's name. A file that starts with
   `LVL_` and is not in `levels/` gets a note (below). `tools/gltf2scene.py`, function
   `convert`, writes `levels/LVL_<Name>.scn`. It does not treat a level's file
   differently from a prop's, except for the triangle budget of the automatic levels of
   detail.
3. **Load**: `Loading::level` in `crates/bevy_ps2/src/scene.rs` puts the path together:
   `levels/LVL_` + the name + `.scn`. After the level's own file, `Loading::step` reads
   its props and then `collision/COL_<Name>.scn`.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| The game asks for a name no file has: `load_level("Village", ..)` in `examples/scene` | The game stops with the panic of `setup` | Run: no check runs, the program panics before the first frame |
| The file is exported to `assets/props/LVL_Hamlet.glb` | The build prints `assets: note: props/LVL_Hamlet.glb is a LVL_ collection; it belongs in levels/`, and `load_level("Hamlet", ..)` gives `SceneError::File` | No check runs: `scene` stops at its start with "could not load the level or the character: Err(File(..)) .." |
| The prefix in small letters: `lvl_Hamlet.glb` | Converted without a note to `levels/lvl_Hamlet.scn`, which `load_level` does not ask for | On a Mac, whose files are found whatever their capitals, all 18 of `scene` pass, so you do not notice. Where capitals count, on Linux for one, it is as in the row above |
| No `COL_` collection of the same name | The level loads and is drawn. Its collision holds only the triangles of its `ColliderMarker` objects, so there may be no floor | `scene` without the file: 12 passed, 6 failed, among them "the ground is under the player" and "the hut's wall pushes back" |
| The level is loaded by its path instead: `scenes.load("levels/LVL_Hamlet.scn", ..)` | The same picture, with the lanterns and the flag: the props of `PropSpawn` objects come with any scene. But `scenes.collision(level)` is `None`: only `Loading::level` asks for the collision | `scene`: 13 passed, 1 failed, "the level's collision came with it". Four more need a collision and are not reached |

### Common mistakes

- **`load_level("LVL_Hamlet", ..)`**: the prefix is added for you; this asks for
  `LVL_LVL_Hamlet`.
- **The collection is named right but the file is not**: the game sees only the file.
  The exporter's File Path decides its name and folder.

### Used in

Every example in which `file:assets/levels/LVL_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | the file `examples/aim-targets/assets/levels/LVL_Range.glb` | `LVL_Range`, written by a script as Blender would export it |
| [`blast`](../blast/example.md#the-blast-example) | the file `examples/blast/assets/levels/LVL_Yard.glb` | The yard |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | the file `examples/bumps/assets/levels/LVL_Bumps.gltf` | `LVL_Bumps`, a `.gltf` written by hand and loaded by its path |
| [`city`](../city.md#the-city-example) | the file `examples/city/assets/levels/LVL_City_0x0.glb` | Eight tiles, `City_0x0` to `City_3x1` |
| [`doors`](../levels/flow.md#the-doors-example) | the file `examples/doors/assets/levels/LVL_Hall.glb` | The hall and what is behind its door |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | the file `examples/draw-distance/assets/levels/LVL_Plain.glb` | The plain, whole and cut into pieces |
| [`dusk`](../lighting/examples.md#the-dusk-example) | the file `examples/dusk/assets/levels/LVL_Yard.glb` | `LVL_Yard`, a level with baked light |
| [`fields`](../tiles/examples.md#the-fields-example) | the file `examples/fields/assets/levels/LVL_Field_10x20.glb` | The tiles of the field |
| [`gallery`](../examples/gallery.md) | the file `examples/gallery/assets/levels/LVL_Gallery.glb` | `LVL_Gallery`, a room with no `COL_` collection |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/levels/LVL_Hamlet.glb` | `LVL_Hamlet` and `LVL_Pond`, the two places of the game |
| [`grabs`](../climbing.md#the-grabs-example) | the file `examples/grabs/assets/levels/LVL_Grabs.glb` | `LVL_Grabs`, written by a script beside its `COL_Grabs` |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/levels/LVL_Pond.glb` | `LVL_Pond`, a platform level with its gems |
| [`levels`](../levels/example.md#the-levels-example) | the file `examples/levels/assets/levels/LVL_Hamlet.glb` | `LVL_Hamlet` and `LVL_Pond`, switched between while the game runs |
| [`lod`](../lod/examples.md#the-lod-example) | the file `examples/lod/assets/levels/LVL_Lookout.glb` | The hill |
| [`occluders`](../occluders.md#the-occluders-example) | the file `examples/occluders/assets/levels/LVL_Street.glb` | The street |
| [`playground`](playground.md#the-playground-example) | the file `examples/playground/assets/levels/LVL_Annexe.glb` | The playground and a second floor far off |
| [`puppet`](../animation/bones.md#the-puppet-example) | the file `examples/puppet/assets/levels/LVL_Tank.glb` | `LVL_Tank`, a level with no `COL_` collection |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/levels/LVL_Circuit.glb` | `LVL_Circuit`, a race track |
| [`rope`](../rope.md#the-rope-example) | the file `examples/rope/assets/levels/LVL_Rig.glb` | The floor and the frame of the bell rope |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/levels/LVL_Hamlet.glb` | `LVL_Hamlet`, the starter level, with `COL_Hamlet` |
| [`streaming`](../tiles/examples.md#the-streaming-example) | the file `examples/streaming/assets/levels/LVL_Meadow.glb` | The meadow |
| [`surfaces`](../effects.md#the-surfaces-example) | the file `examples/surfaces/assets/levels/LVL_Surfaces.glb` | `LVL_Surfaces`, written by a script, with the drawing properties on its objects |
| [`thicket`](../rules/thicket.md#the-thicket-example) | the file `examples/thicket/assets/levels/LVL_Garden.glb` | The one level |
| [`workflow`](../workflow/example.md#the-workflow-example) | the file `examples/workflow/assets/levels/LVL_Wrong.glb` | The yard, and one wrong on purpose |

### Limits and messages

- A file in the wrong folder gets this line from the build, and `load_level` will not
  find it: `assets: note: props/LVL_X.glb is a LVL_ collection; it belongs in levels/`
- Objects in `levels/` get a triangle budget of 4,000 each from the
  [automatic levels of detail](../lod/automatic.md#the-lodtoptriangles-property).
- Console status: levels made this way have run on a real PlayStation 2 (`scene`,
  `rally`).

## `COL_<Name>` collections

### What it does

A collection whose name starts with `COL_` holds the surfaces of a level that things
collide with: floors, walls, ramps. It is never drawn. It belongs to the
[`LVL_`](#lvl_name-collections) collection of the same name, and it is optional.

### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Give the
collection a glTF exporter that writes to `assets/collision/COL_<Name>.glb`. Keep its
meshes simple: plain boxes and slopes, far fewer triangles than what you see. The
picture of `COL_Hamlet` under [The layout](../BLENDER.md#the-layout) shows how little is needed.

### Value and default

| | |
|---|---|
| Value | The rest of the name must be the level's name: `COL_Hamlet` goes with `LVL_Hamlet` |
| Default | No `COL_` collection: the level has collision only from its [`ColliderMarker`](../collision.md#the-collidermarker-property) objects |

### What it becomes in the game

The level's [`Collision`](../reference.md#collision), which `scenes.collision(level)`
gives ([Level collision from Blender](../collision.md#level-collision-from-blender)), and its
grab points, the [`Ledges`](../reference.md#ledges) the converter finds in it
([Grab points and vaulting](../climbing.md#grab-points-and-vaulting)).

### Example

In `examples/scene/art/Hamlet.blend`, a collection named:

```text
COL_Hamlet        exported to //../assets/collision/COL_Hamlet.glb
```

with three mesh objects: `Floor`, `Blocks` and `Edge`, 40 triangles in all.

### The same from code

A level's collision can be made in code instead, from triangles, with no file at all:

From `examples/walker/src/lib.rs`, lines 251-260:

```rust
    let mut triangles = Vec::new();
    for (low, high, color) in boxes() {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let level = scenes.add_collision(Collision::from_triangles(triangles));
```

`add_collision` returns a `SceneId`, as `load_level` does.

### What the converter and the loader do

1. **Build**: `tools/gltf2scene.py`, function `convert`, writes
   `collision/COL_<Name>.scn` like any scene. Because the file's name starts with
   `COL_`, it also works out a lookup grid for the triangles (`collision_grid`) and
   finds the grab points (`find_ledges`), and stores both at the end of the file.
2. **Load**: the last step of `Loading::step` in `crates/bevy_ps2/src/scene.rs` opens
   `collision/COL_<Name>.scn`. Every triangle of every mesh in it becomes collision.
   A file that cannot be opened is taken for "not there". The triangles of the level's
   `ColliderMarker` objects are added, and the level's `Collision` is built.
3. **Spawn**: nothing. The collision file's objects never become entities.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| The level is loaded but never spawned (`examples/scene`, the `scenes.spawn` line deleted) | Nothing of the level is drawn, and its collision is all there | Run: "the level's collision came with it", "the ground is under the player" and the three `push_out` checks still pass |
| The file is missing, or named `COL_hamlet.glb` | The level is drawn, but only its `ColliderMarker` objects collide. In `scene` the player falls through the lawn and is put back at the start again and again | 12 passed, 6 failed, among them "the level's collision came with it", "the ground is under the player" and "the hut's wall pushes back". (Run with the file missing. With the other name a Mac still finds it: capitals do not count there) |
| A `ColliderMarker` property on an object of the `COL_` collection | No difference: every mesh of the file collides anyway | All 18 pass |
| More than 65,535 triangles in the collection | The build stops: `gltf2scene: the collision has N triangles; a level holds 65535 at most. ...` | No game to run. Seen with a collection of 93,390 triangles |

### Common mistakes

- **The player falls through the floor**: the file is not in `assets/collision/`, or its
  name does not match the level's (`COL_hamlet` is not `COL_Hamlet`).
- **The player walks through a wall that is there in Blender**: the wall is in the
  `LVL_` collection only. What you see does not collide.
- **A collision mesh shows up in the game**: it is in the `LVL_` collection. Move it, or
  give it a [`ColliderMarker`](../collision.md#the-collidermarker-property) property.

### Used in

Every example in which `file:assets/collision/COL_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | the file `examples/city/assets/collision/COL_City_0x0.glb` | One for each tile |
| [`dusk`](../lighting/examples.md#the-dusk-example) | the file `examples/dusk/assets/collision/COL_Yard.glb` | `COL_Yard`, the floor the blob shadows lie on |
| [`fields`](../tiles/examples.md#the-fields-example) | the file `examples/fields/assets/collision/COL_Field_10x20.glb` | One for each tile |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/collision/COL_Hamlet.glb` | `COL_Hamlet` and `COL_Pond`, loaded and unloaded with their levels |
| [`grabs`](../climbing.md#the-grabs-example) | the file `examples/grabs/assets/collision/COL_Grabs.glb` | `COL_Grabs`, whose objects carry `NoGrab` and `Ledge` |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/collision/COL_Pond.glb` | `COL_Pond`, the stones a character jumps between |
| [`levels`](../levels/example.md#the-levels-example) | the file `examples/levels/assets/collision/COL_Hamlet.glb` | `COL_Hamlet` and `COL_Pond`, loaded and unloaded with their levels |
| [`lod`](../lod/examples.md#the-lod-example) | the file `examples/lod/assets/collision/COL_Lookout.glb` | The hill |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/collision/COL_Circuit.glb` | `COL_Circuit`, the track's ground |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/collision/COL_Hamlet.glb` | `COL_Hamlet`, which the walker stands on and is stopped by |
| [`streaming`](../tiles/examples.md#the-streaming-example) | the file `examples/streaming/assets/collision/COL_Meadow.glb` | The meadow |

### Limits and messages

- The build prints two more lines for a `COL_` file, for example
  `gltf2scene:   ledges: 14 pieces, 30.4 m in all, in 3x2 squares of 4 m (488 bytes)`
  (that is `COL_Hamlet`) and a line starting `gltf2scene:   collision: lookup cell`.
- A level wider than 512 m gets a line starting `gltf2scene:   WARNING: the collision is`.
- A `COL_` file never gets automatic levels of detail.
- [`NoGrab`](../climbing.md#the-nograb-property) and
  [`Ledge`](../climbing.md#the-ledge-property) are read only on objects of this collection.

## `PROP_<Name>` collections

### What it does

A collection whose name starts with `PROP_` is a thing used on its own, any number of
times: a lantern, a gem, a crate, an enemy. It is made once, at the collection's origin,
and every copy in the game shares its meshes and textures.

### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Model the
prop around the world's origin and give the collection a glTF exporter that writes to
`assets/props/PROP_<Name>.glb`.

![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](../images/blender/exporter.png)
*The exporter of a prop: the same settings as a level's, with a path into `props/`.*

### Value and default

| | |
|---|---|
| Value | The rest of the name is the prop's name: `PROP_Lantern` is the prop `Lantern` |
| Default | A collection with no prefix is not exported at all |

### What it becomes in the game

A scene loaded from `props/PROP_<Name>.scn`. Three things place it:
a [`PropSpawn`](../levels/placing.md#the-propspawn-property) property in a level (no code), and
`Scenes::load_prop` and `Scenes::spawn_prop` from code
([`Scenes`](../reference.md#scenes)). See
[Markers and templates](../levels/placing.md#markers-and-templates).

### Example

In `examples/scene/art/Hamlet.blend`, two collections:

```text
PROP_Lantern      exported to //../assets/props/PROP_Lantern.glb
PROP_Flag         exported to //../assets/props/PROP_Flag.glb
```

The level names them without the prefix, in the `PropSpawn` property of three empties:
`Lantern.Pond` and `Lantern.Hut` say `Lantern`, `Flag.Spot` says `Flag`.

### The same from code

One more copy of a prop at a place, by its name without the prefix:

From `examples/levels/src/lib.rs`, lines 360-370:

```rust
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
```

### What the converter and the loader do

1. **Build**: `tools/gltf2scene.py`, function `convert`, writes
   `props/PROP_<Name>.scn`. A prop's file is an ordinary scene.
2. **Load**: `Scenes::load_prop` in `crates/bevy_ps2/src/scene.rs` asks `load` for
   `props/PROP_` + the name + `.scn`. A level asks for its props in the same way while
   it loads (the step `Stage::Props` of `Loading::step`), one for every object whose
   `PropSpawn` is text.
3. **Spawn**: `spawn_prop` makes a root entity at the place given, named after the
   prop, and spawns the scene under it. For a `PropSpawn` object the level's
   `spawn_under` does the same under that object's entity.

### Try changing

The rows were run in copies of `examples/scene` and `examples/surfaces`.

| Change | What you see | What the checks report |
|---|---|---|
| `spawn_prop` for the same prop many times | One copy per call. The file is read the first time only: `Scenes::load` returns the scene it loaded before | Three calls gave three copies; `examples/levels` checks that its copies add no mesh and no texture |
| The prop is modelled two metres from the world's origin | Every copy stands two metres from its place: `Scenes::spawn_under` keeps each object's own transform under the root | Copies asked for at x = 0, 1 and 2 had their lantern at 2, 3 and 4 |
| The file is exported to `assets/levels/PROP_Lantern.glb` | The build prints `assets: note: levels/PROP_Lantern.glb is a PROP_ collection; it belongs in props/`, and nothing finds the prop | No check runs: `scene` stops at its start with "could not load the level or the character: Err(File(..)) ..", because a level asks for the props of its `PropSpawn` objects |
| The prop has an animation | It does not play by itself. The root of each copy carries an `AnimationPlayer`; the game starts it: in `scene` the system `start_props` plays animation 0 of every prop | `scene` without `start_props`: 14 passed, 4 failed, among them "the props' animation plays" and "the cloth keeps moving" |

What happens when a `PropSpawn` names a prop that has no file is in
[The `PropSpawn` property](../levels/placing.md#the-propspawn-property).

### Common mistakes

- **The prop stands beside its marker**: it was not modelled around the world's origin.
  The marker is where the collection's origin goes.
- **A hitch the first time a prop appears**: the first `spawn_prop` reads the file. Load
  it with the level (`levels.switch_to("Cave").with_prop("Bat")`) or with `load_prop`.

### Used in

Every example in which `file:assets/props/PROP_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | the file `examples/auto-lod/assets/props/PROP_Statue.glb` | `PROP_Statue`, a high-detail model the converter cuts down |
| [`city`](../city.md#the-city-example) | the file `examples/city/assets/props/PROP_Bin.glb` | Buildings, a car, a bin and a lamp |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | the file `examples/extras/assets/props/PROP_Crate.glb` | `PROP_Rock` and `PROP_Crate`, with `load_prop` and `spawn_prop` |
| [`fields`](../tiles/examples.md#the-fields-example) | the file `examples/fields/assets/props/PROP_Beacon.glb` | A post, and a beacon in three versions |
| [`gallery`](../examples/gallery.md) | the file `examples/gallery/assets/props/PROP_Buoy.glb` | Five props shown one at a time, loaded by path |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/props/PROP_Flag.glb` | The lanterns, the flag and the gems of its levels |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/props/PROP_Gem.glb` | `PROP_Gem`, five copies placed by `PropSpawn` |
| [`levels`](../levels/example.md#the-levels-example) | the file `examples/levels/assets/props/PROP_Flag.glb` | `PROP_Lantern` and `PROP_Gem`, copied onto markers with `spawn_prop` |
| [`lod`](../lod/examples.md#the-lod-example) | the file `examples/lod/assets/props/PROP_Tower.glb` | A tower in four versions |
| [`lod-props`](../lod/examples.md#the-lod-props-example) | the file `examples/lod-props/assets/props/PROP_Urns.glb` | `PROP_Urns`, urns with level-of-detail properties |
| [`playground`](playground.md#the-playground-example) | the file `examples/playground/assets/props/PROP_Swinger.glb` | The machine that swings |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/props/PROP_PostRed.glb` | `PROP_PostRed`, `PROP_PostWhite`, `PROP_Tree` and `PROP_Sign`, 89 copies around the track |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/props/PROP_Flag.glb` | `PROP_Lantern` and `PROP_Flag`, placed by `PropSpawn` |
| [`streaming`](../tiles/examples.md#the-streaming-example) | the file `examples/streaming/assets/props/PROP_Barrel.glb` | Barrels and other things of the meadow |
| [`thicket`](../rules/thicket.md#the-thicket-example) | the file `examples/thicket/assets/props/PROP_Beetle.glb` | The model of the kind `Beetle`; each kind has one |
| [`workflow`](../workflow/example.md#the-workflow-example) | the file `examples/workflow/assets/props/PROP_Lamp.glb` | The lamp, whose copies may differ |

### Limits and messages

- A file in the wrong folder: `assets: note: levels/PROP_X.glb is a PROP_ collection; it
  belongs in props/`
- Objects in `props/` get a triangle budget of 2,000 each from the
  [automatic levels of detail](../lod/automatic.md#the-lodtoptriangles-property).
- Console status: props placed by `PropSpawn` have run on a real PlayStation 2 (`scene`,
  `rally`).

## `CH_<Name>` collections

### What it does

A collection whose name starts with `CH_` is a character: its meshes, its armature if
it has one, and its animations. The game loads it by its file's name and puts it on an
entity of its own.

### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Put the
armature in the collection too. Give the collection a glTF exporter that writes to
`assets/characters/CH_<Name>.glb`, with **Animation Mode: NLA Tracks**. Model the
character standing on the world's origin, facing Blender's **+Y**.

### Value and default

| | |
|---|---|
| Value | The rest of the name is the character's name: `CH_Walker` |
| Default | A collection with no prefix is not exported at all |

### What it becomes in the game

A scene loaded with
[`Scenes::load("characters/CH_<Name>.scn", ..)`](../reference.md#scenes).
Spawned, its root has an [`AnimationPlayer`](../reference.md#animationplayer), and a
boned mesh has a [`Skin`](../reference.md#skin). See
[Animations from Blender](../animation.md#animations-from-blender) and
[Bones and skins](../animation/bones.md#bones-and-skins).

### Example

In `examples/scene/art/Hamlet.blend`, a collection named:

```text
CH_Walker         exported to //../assets/characters/CH_Walker.glb
```

with six rigid parts (`Torso`, `Head`, two arms, two legs) and the tracks `Idle` and
`Walk`.

### The same from code

There is no `load_character`: a character is loaded by its path, and spawned under the
entity the game moves.

From `examples/scene/src/lib.rs`, line 84:

```rust
    let walker = scenes.load("characters/CH_Walker.scn", &mut display, &mut meshes);
```

From `examples/scene/src/lib.rs`, line 134:

```rust
    scenes.spawn_under(game.walker, player, &mut commands);
```

### What the converter and the loader do

1. **Build**: `tools/gltf2scene.py`, function `convert`, writes
   `characters/CH_<Name>.scn` with the animations and, for a boned character, the
   armature and each corner's two strongest bone weights.
2. **Load**: `Scenes::load` reads the file. Neither the converter nor the loader looks
   at the `CH_` prefix; only `tools/assets.py` does, for its note about folders, and
   the automatic levels of detail for their budget.
3. **Spawn**: `Scenes::spawn_under` makes the entities and gives the root the
   `AnimationPlayer`.

### Try changing

The rows were run in copies of `examples/scene` and `examples/surfaces`.

| Change | What you see | What the checks report |
|---|---|---|
| The character is loaded like a level: `load_level("Walker", ..)` | `Err(SceneError::File(..))`: `Loading::level` looks for `levels/LVL_Walker.scn` | Printed so in the copy |
| The game asks for an animation the file does not have: `scenes.animation(scene, "Run")` | `None`, and nothing plays. `walk` in `examples/scene` plays only inside `if let Some(clip)`, so it simply keeps the animation it had | Printed so in the copy |
| The file is exported to `assets/props/CH_Walker.glb` | The build prints `assets: note: props/CH_Walker.glb is a CH_ collection; it belongs in characters/`. `Scenes::load` takes any path, so a game could still load it from there | `scene`, which asks for `characters/CH_Walker.scn`, stops at its start with "could not load the level or the character: Ok(..) Err(File(..))" |
| The character faces the wrong way in Blender | It arrives exactly so. `scene` turns its player from "faces −z" (`walk`: `Quat::from_rotation_arc(Vec3::NEG_Z, ..)`), so one that faces the other way walks backwards | Turned by half a turn: all 18 checks pass, for none looks at the way it faces |

### Common mistakes

- **The character walks backwards or sideways**: it does not face Blender's +Y, which
  the examples' code assumes.
- **No animations**: Animation Mode is not NLA Tracks, or the actions were never pushed
  down to tracks.
- **The build stops with "a bone is outside the exported scene"**: the armature is not
  in the collection.

### Used in

Every example in which `file:assets/characters/CH_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | the file `examples/city/assets/characters/CH_Walker.glb` | The walker: the player and the pedestrians |
| [`climb`](../climbing/climb.md#the-climb-example) | the file `examples/climb/assets/characters/CH_Climber.glb` | `CH_Climber`, a boned figure written by a script |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | the file `examples/draw-distance/assets/characters/CH_Reed.glb` | A reed that sways |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | the file `examples/extras/assets/characters/CH_Lumen.glb` | `CH_Lumen`, a fish of 200 triangles on 5 bones |
| [`feet`](../ik.md#the-feet-example) | the file `examples/feet/assets/characters/CH_Strider.glb` | `CH_Strider`, a boned figure written by a script |
| [`gleamway`](../examples/gleamway.md) | the file `examples/gleamway/assets/characters/CH_Walker.glb` | `CH_Walker`, the player |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | the file `examples/hitboxes/assets/characters/CH_Fencer.glb` | The fencer |
| [`hopper`](../examples/hopper.md) | the file `examples/hopper/assets/characters/CH_Hopper.glb` | `CH_Hopper`, the player |
| [`layers`](../animation/layers.md#the-layers-example) | the file `examples/layers/assets/characters/CH_Layered.glb` | `CH_Layered`, a boned figure written by a script |
| [`levels`](../levels/example.md#the-levels-example) | the file `examples/levels/assets/characters/CH_Walker.glb` | `CH_Walker`, who stays while the levels change |
| [`occluders`](../occluders.md#the-occluders-example) | the file `examples/occluders/assets/characters/CH_Reed.glb` | A reed that sways |
| [`puppet`](../animation/bones.md#the-puppet-example) | the file `examples/puppet/assets/characters/CH_Lumen.glb` | `CH_Lumen`, the boned fish the example is about |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | the file `examples/ragdoll/assets/characters/CH_Doll.glb` | The figure that goes limp |
| [`rally`](../examples/rally.md) | the file `examples/rally/assets/characters/CH_Car.glb` | `CH_Car`, the player's car |
| [`reactions`](../hits/reactions.md#the-reactions-example) | the file `examples/reactions/assets/characters/CH_Walker.glb` | The walker |
| [`scene`](../examples/scene.md) | the file `examples/scene/assets/characters/CH_Walker.glb` | `CH_Walker`, made of six separate rigid parts |
| [`states`](../animation/states.md#the-states-example) | the file `examples/states/assets/characters/CH_States.glb` | The figure with its animations |
| [`workflow`](../workflow/example.md#the-workflow-example) | the file `examples/workflow/assets/characters/CH_Guard.glb` | The guard |

### Limits and messages

- A boned mesh is bent on the main CPU every frame: keep it to a few hundred triangles.
  Objects in `characters/` get a triangle budget of 1,000 each from the
  [automatic levels of detail](../lod/automatic.md#the-lodtoptriangles-property).
- `gltf2scene: armature 'X': a bone is outside the exported scene` stops the build: the
  armature is not in the collection.
- Console status: `CH_Walker` (rigid parts) and the boned flag of `scene` have run on a
  real PlayStation 2.

## `DEV_<Name>` collections

### What it does

A collection whose name starts with `DEV_`, or has none of the four prefixes, stays in
the `.blend` file. It is the place for notes, reference pictures, size guides and
things not finished yet.

### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Do not give
it an exporter: **File → Export All Collections** writes only the collections that have
one. The Outliner picture with `DEV_Notes` is under [The layout](../BLENDER.md#the-layout).

### Value and default

| | |
|---|---|
| Value | Any name: `DEV_Notes`, `DEV_Reference` |
| Default | A collection without `LVL_`, `COL_`, `PROP_` or `CH_` is treated the same way |

### What it becomes in the game

Nothing. No file is written for it, so the build and the game never see it.

### Example

In the small file of the Blender pictures (`tools/doc-shots/blender_shots.py`, function
`build`), a collection with one object, `Reference`:

```text
DEV_Notes         no exporter, no file
```

### The same from code

There is nothing to write: the game cannot ask for something that is in no file.

### What the converter and the loader do

Nothing, and that is the point. Neither `tools/assets.py` nor `tools/gltf2scene.py` nor
the engine knows the prefix `DEV_`. What keeps the collection out of the game is that
it has no exporter.

### Try changing

The rows were run in copies of `examples/scene` and `examples/surfaces`.

| Change | What you see | What the checks report |
|---|---|---|
| Give a `DEV_` collection an exporter into `assets/props/` | It is converted like any other file, without a note, and the game can load it by its path: `scenes.load("props/DEV_Notes.scn", ..)` | The lantern's file under that name loaded in the copy |

### Used in

Every example in which `"DEV_` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

**None.** No example's code or assets have it.

No example shows this yet.

### Limits and messages

- The prefix itself is a habit, not a rule the tools check.
- The build prints nothing about it.
- An exporter taken away from a collection removes no file: a `.glb` it wrote before stays
  in `assets/`, and the game goes on loading it. Delete the file as well.

## Marker names: `<name>`, `<name>.001`, `<name>.002`

### What it does

A marker is an object that says "something goes here" and nothing else. The game asks
for it by its name, so the name is the contract between the level and the code. Copies
that share the start of a name are a family: every bat, every crate.

### Where to put it in Blender

It is the name of an **object**, usually an **empty**: an object with a place and no
mesh (Add → Empty → Plain Axes), in a `LVL_` collection. Rename it with F2. Duplicate
it with Shift+D: Blender numbers the copies `Bat.001`, `Bat.002` by itself.

![The hamlet in the viewport with the names of its empties shown: Lantern.Hut by the hut, Flag.Spot by the fence, Start in front, and Lantern.Pond, selected, at the pond](../images/blender/marker-empty.png)
*The four empties of `LVL_Hamlet`, with their names shown (Object tab → Viewport Display
→ Name). The selected one, `Lantern.Pond`, is where a lantern appears.*

### Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included; at most 255 bytes |
| Default | Every object already has a name, so every object can be asked for |

### What it becomes in the game

A place the game reads from the file, with no entity needed:
`scenes.marker(level, "<name>")` for one and `scenes.markers(level, "<name>")` for all
whose names start so, in the order of their names
([`Scenes`](../reference.md#scenes)). `scenes.entity_named` gives the entity spawned
for one. See [Markers and templates](../levels/placing.md#markers-and-templates).

### Example

In `LVL_Hamlet` two empties have names that start alike, and `examples/levels` asks for
the family `Lantern.`:

```text
Lantern.Hut
Lantern.Pond
```

### The same from code

One marker by its whole name:

From `examples/surfaces/src/lib.rs`, lines 140-145:

```rust
    let place = |name: &str| {
        scenes
            .marker(level, name)
            .unwrap_or_else(|| panic!("the yard has no object called {name}"))
            .translation
    };
```

A family by the start of its names:

From `examples/levels/src/lib.rs`, lines 356-359:

```rust
    let markers: Vec<Transform> = scenes
        .markers(level, place.markers)
        .map(|(_, at)| at)
        .collect();
```

### What the converter and the loader do

1. **Build**: `tools/gltf2scene.py`, function `convert`, writes every object's name,
   parent and transform into the scene file. It prints nothing about markers.
2. **Load**: when the scene is in, `Loading::step` sorts the objects' numbers by name
   once (the list `by_name`).
3. **Ask**: `Scenes::marker` finds the name in that sorted list (`object_named`) and
   `Scenes::markers` takes the run of names that start with the prefix. `place_of`
   then multiplies the object's transform by its parents', so the answer is the place
   in the level, not the place inside the parent.

### Try changing

The rows were run in copies of `examples/scene` and `examples/surfaces`.

| Change | What you see | What the checks report |
|---|---|---|
| Ask for a name no object has, or with other capitals: `place("wall")` in `setup` of `examples/surfaces` | `marker` gives `None`: whole names are compared exactly. The example turns that into the panic "the yard has no object called wall" | No check runs: the program stops at its start |
| Ask for a family without the dot: `markers(level, "Lantern")` | Every object whose name starts so | With an empty called `Lanterns` in the level: `Lantern.Hut`, `Lantern.Pond` and `Lanterns`. With the dot, the first two |
| Put a marker inside another object (a parent) and move the parent | The marker's place moves with it: `Scenes::place_of` walks up the parents | A marker at x = 1 in a parent at x = 10 gave x = 11 |
| Move the level's root entity in the game | `marker` still gives the place as it is in the file: it reads the scene's data, not the entities | The root moved by 50 metres: the hub's entity was at x = 54, its marker at x = 4 |
| Rotate or scale the empty | The `Transform` that comes back has that rotation and scale | A marker turned by a quarter and twice as large came back so |

### Common mistakes

- **`markers(level, "Bat")` also returns `Battery`**: it matches the start of a name.
  End the family's name with a dot (`"Bat."`) and name the first one `Bat.000`.
- **The marker is where it should be, but the thing put there is not**: `marker` gives
  the place relative to the scene's root. If the game moved the root, apply the root's
  transform too.

### Used in

Every example in which `.marker` or `.markers` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `.marker` at `examples/gleamway/src/demo.rs` line 606 | `scenes.marker(level, "Goal")` is where the pond level ends |
| [`levels`](../levels/example.md#the-levels-example) | `.marker` at `examples/levels/src/lib.rs` line 603; `.markers` at line 357 | `markers(level, "Lantern.")` in the hamlet and `markers(level, "Stone.")` in the pond; a prop is copied onto each |
| [`surfaces`](../effects.md#the-surfaces-example) | `.marker` at `examples/surfaces/src/lib.rs` line 142 | Reads where its objects stand, for the camera and the checks |

### Limits and messages

- Any object can be a marker, not only an empty.
- A level that should say which prop appears where, with no code, uses
  [`PropSpawn`](../levels/placing.md#the-propspawn-property) instead. A named place for the
  player is a
  [`SpawnPoint`](../levels/placing.md#the-spawnpoint-property).
- The tools print nothing about markers.
