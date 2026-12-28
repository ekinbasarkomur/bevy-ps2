# Blender scenes in the game

What the game does with the files the converter wrote: loading and spawning a scene,
and the one table of every property and name with a link to where each is explained.

## Scenes from Blender

**Why:** the exported files are of no use until the game loads them. One resource does
all of it: [`Scenes`](../reference.md#scenes). *Loading* a scene reads its file and hands
its meshes and textures to the renderer. *Spawning* it makes the entities: one per
Blender object, with Blender's name (Bevy's `Name` component), its parent and its
transform.

### The smallest working code

`examples/scene` loads one level and one character when it starts:

From `examples/scene/src/lib.rs`, lines 76-96:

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
    commands.insert_resource(Game { level, walker });
    // ...
}
```

Line by line:

- `ResMut<Scenes>` is the engine's store of loaded scenes. Loading also needs the
  `Display` (textures go there) and the `Meshes` (the triangles go there).
- `load_level("Hamlet", ..)` reads `levels/LVL_Hamlet.scn`, then every prop that an
  object of the level asks for with a
  [`PropSpawn`](../levels/placing.md#the-propspawn-property) property (here
  `props/PROP_Lantern.scn` and `props/PROP_Flag.scn`), then `collision/COL_Hamlet.scn`
  if there is one. The name is the collection's without its prefix.
- `load("characters/CH_Walker.scn", ..)` reads any one scene by its place in `assets/`,
  with `.scn` where the exported file has `.glb`.
- Both return a `Result`: a [`SceneId`](../reference.md#sceneid), a small number that names
  the loaded scene, or a [`SceneError`](../reference.md#sceneerror). The game stands still
  while a file is read; [Levels and loading](../levels.md) shows how to load a part at a
  time behind a loading screen.
- `scenes.spawn(level, &mut commands)` makes the level's entities under a new root
  entity and returns that root. Nothing is on screen before this line.
- The two ids are kept in a resource of the game's own, for the systems that follow.

All of this runs once, in `Startup`. The entities exist from the next frame on.

### A character on an entity of your own

A level is spawned as it is. A character should hang on an entity that the game moves:

From `examples/scene/src/lib.rs`, lines 117-134:

```rust
    let player = commands
        .spawn((
            Player {
                walking: false,
                start,
            },
            // ...
            Transform::from_translation(start),
        ))
        .id();
    // The character's objects become the player's children, and the player gets the
    // character's animation player.
    scenes.spawn_under(game.walker, player, &mut commands);
```

`spawn_under` is `spawn` with a root you made yourself. Move `player` and the whole
character moves; the root also carries the scene's
[`AnimationPlayer`](../reference.md#animationplayer), which plays `Idle` and `Walk`
([Animations from Blender](../animation.md#animations-from-blender)). The same scene can
be spawned any number of times: every copy draws from the same meshes and textures.

### What spawning gives each object

| The Blender object | Its entity gets |
|---|---|
| Any object | `Name`, `Transform`, `ChildOf(parent)`: its Blender parent, or the root |
| A mesh | A [`Mesh3d`](../reference.md#mesh3d) per material: the first on the entity, the others on children |
| A mesh bent by an armature | Also a [`Skin`](../reference.md#skin) |
| The first camera of the file | A [`Camera3d`](../reference.md#camera3d) with Blender's field of view, near and far |
| A sun | A [`Sun`](../reference.md#sun); the first sun also sets the direction of the `Light` resource |
| An object with custom properties | [`Properties`](../reference.md#properties), and the engine's components for the names it knows |
| The root | The scene's `AnimationPlayer` |

A level's own camera is handy for looking at the level, but a game usually brings its
own. `scene` takes the level's out of use (`remove::<Camera3d>()` in `place_player`) and
spawns one that follows the player.

### Collision comes with the level

`scenes.collision(level)` gives what to collide with: the triangles of the `COL_`
collection and of the level's
[`ColliderMarker`](../collision.md#the-collidermarker-property) objects.

From `examples/scene/src/lib.rs`, lines 219-228:

```rust
    if let Some(collision) = scenes.collision(game.level) {
        // Walls push a ball at waist height back out, the floor carries the feet, a
        // small step is climbed, and off a ledge the player falls.
        at.translation = character.walk(
            collision,
            at.translation,
            velocity,
            false,
            time.delta_secs(),
        );
```

A [`Character`](../reference.md#character) asks the collision the two questions walking
needs. They, rays and triggers are in
[Collision](../collision.md#level-collision-from-blender).
The collision is read from the file when the level is loaded. It does not need the
level to be spawned, and it does not move when the game moves the level's root.

### Reading the file without spawning

`scenes.objects(scene)` lists every object of a loaded scene with its name, transform
and properties, and `scenes.marker(scene, name)` gives one object's place. No entity is
needed for either. `examples/gallery` finds the place for its props this way, and loads
each prop by its path:

From `examples/gallery/src/lib.rs`, lines 112-125:

```rust
    // The object marked `Stand` in Blender says where props go.
    let stand = scenes
        .objects(room)
        .find(|(_, _, properties)| properties.has("Stand"))
        .map(|(_, at, _)| at.translation)
        .expect("the room has no object with a Stand property");
    let props = PROPS
        .iter()
        .map(|name| {
            scenes
                .load(&format!("props/PROP_{name}.scn"), &mut display, &mut meshes)
                .unwrap_or_else(|error| panic!("could not load {name}: {error:?}"))
        })
        .collect();
```

Finding places by name is the subject of
[Marker names](names.md#marker-names-name-name001-name002) and of
[Spawn points, markers and templates](../levels/placing.md).

### Settings and defaults

| Call | What it is |
|---|---|
| `scenes.load_level(name, ..)` | `levels/LVL_<name>` with `collision/COL_<name>` if there is one, and the props it asks for |
| `scenes.load(path, ..)` | Any scene file by its place in `assets/`, with `.scn` for `.glb`. A file loaded before is not loaded again: the same `SceneId` comes back |
| `scenes.load_prop(name, ..)`, `spawn_prop(name, transform, ..)` | `props/PROP_<name>`, once; then one more copy at a place |
| `scenes.spawn(scene, &mut commands)` | Makes the entities; returns the root, which carries the scene's `AnimationPlayer` |
| `scenes.spawn_under(scene, root, &mut commands)` | The same under an entity of your own, which needs a `Transform` |
| `scenes.collision(level)` | What to collide with in a level; `None` for a scene loaded with `load` |
| `scenes.objects(scene)`, `marker(scene, name)`, `markers(scene, prefix)` | What the file says, without spawning it |
| `scenes.object_count(scene)`, `animations(scene)`, `animation(scene, name)` | How many objects; the animations' names; one animation's number |

`SceneError` has three cases: `File` (the file could not be read: usually a wrong name
or folder), `Format` (not a scene file, cut short, or of another version of the engine)
and `Texture` (one of its textures could not be loaded).

### Try changing

Each row is one change to `examples/scene/src/lib.rs`, tried with `./x pc scene --test`
(18 checks pass before any change). Put the file back with `git checkout examples/scene`.

| Change | What you see | What the checks report |
|---|---|---|
| Ask for a level that has no file: `load_level("Village", ..)` | The game stops at once with the panic of `setup`: "could not load the level or the character: ..." | No check runs: the program panics at the `panic!` line of `setup` before the first frame |
| Load, but never spawn: delete `scenes.spawn(level, &mut commands);` | Sky and the line of text, nothing else. No player either: `place_player` waits for an entity with `SpawnPoint` | 7 passed, 11 failed. Still passing: "the level has its 17 objects", "the level's collision came with it", "the ground is under the player", the three `push_out` checks and "sky above the scene". The file is loaded and its collision works; only the entities are missing |
| Lift the level's root: `let root = scenes.spawn(level, &mut commands);` and then `commands.entity(root).insert(Transform::from_xyz(0.0, 2.0, 0.0));` | Everything drawn hangs two metres higher, and the player walks on the unseen floor underneath, where the collision still is (picture below) | 16 passed, 2 failed: "sky above the scene" and "the lawn is green". Every check of the collision and of the player's place still passes |
| Keep the level's camera: replace `commands.entity(camera).remove::<Camera3d>();` by `let _ = camera;` | Two cameras exist, and the picture comes from the level's own, the one placed in Blender: closer, lower, and without a `FollowCamera` to move it (second picture below) | All 18 checks still pass |
| Ask for the exported file: `"characters/CH_Walker.glb"` | The same panic as in the first row. The build converts a `.glb` and does not copy it, so there is no such file beside the game | No check runs: the program panics at the same line |
| Never spawn the character: replace the `spawn_under` line by `let _ = &game;` | The level is whole, the camera looks at a player nobody can see, and the stick does nothing: `walk` asks for the player's `AnimationPlayer`, which only `spawn_under` gives | 15 passed, 3 failed: "the player starts on the spawn point", "the character's parts follow the player", "the character has Idle and Walk, and idles" |

![The hamlet seen from below its lawn: the hut, the fence and the windmill stand on a green band above the camera](../images/blender/scene-level-raised.png)
*The root lifted by two metres: the drawn level went up, the collision stayed. Compare
with the picture of `scene` at the top of this chapter.*

![The hamlet from a lower, closer camera: the player's back fills the bottom of the picture](../images/blender/scene-level-camera.png)
*The level's own camera left in use: this is the view of the camera object in
`Hamlet.blend`.*

### Common mistakes

- **Nothing on screen, no error**: the scene was loaded but never spawned.
- **A panic that names `File(..)`**: the path is wrong. `load` wants the folder and
  `.scn` (`"characters/CH_Walker.scn"`); `load_level` wants only the name (`"Hamlet"`).
  Capitals count.
- **Entities are not found right after `spawn`**: commands are applied at the end of the
  schedule. Look for the entities in a system that runs later (`scene` does it in
  `Update`, after `Startup`).
- **Two pictures on top of each other, or the wrong view**: the level's camera and the
  game's are both there. Remove `Camera3d` from one.
- **`scenes.collision(scene)` is `None`**: the scene was loaded with `load`, not with
  `load_level`.

### Used in

Every example in which `Scenes`, `SceneId` or `SceneError` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](../characters/intent.md#the-actors-example) | `Scenes` at `examples/actors/src/lib.rs` line 202 | A floor made in code, added as a scene's collision |
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | `Scenes` at `examples/aim-targets/src/lib.rs` line 171; `SceneId` at line 136 | Loads and spawns the level `Range`, whose objects carry the properties the example is about |
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | `Scenes` at `examples/auto-lod/src/lib.rs` line 104 | `spawn_prop("Statue", ..)`, then applies the levels of detail the converter made |
| [`blast`](../blast/example.md#the-blast-example) | `Scenes` at `examples/blast/src/lib.rs` line 254 | The yard with its barrels |
| [`bot`](../ecs/the-bot.md#the-bot-example) | `Scenes` at `examples/bot/tests/guide.rs` line 552; `SceneId` at line 543 | Only in the old code its guide test keeps: the hopper's level |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `Scenes` at `examples/bumps/src/lib.rs` line 302 | Loads a hand-written `.gltf` level by its path and reads its triggers' properties |
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | `Scenes` at `examples/cameras/src/lib.rs` line 193; `SceneId` at line 105 | No file: gives triangles made in code to `add_collision`, to get a `SceneId` for the camera |
| [`city`](../city.md#the-city-example) | `Scenes` at `examples/city/src/lib.rs` line 202 | The character of the player and the pedestrians; `Tiles` loads the rest |
| [`climb`](../climbing/climb.md#the-climb-example) | `Scenes` at `examples/climb/src/lib.rs` line 196; `SceneId` at line 104 | Loads the boned figure `CH_Climber` and finds its bones by name |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `Scenes` at `examples/debugs/src/lib.rs` line 131 | No file: `add_collision` with triangles made in code, so that the debug drawing has a level |
| [`doors`](../levels/flow.md#the-doors-example) | `Scenes` at `examples/doors/src/lib.rs` line 273 | The collision of whichever level is in |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Scenes` at `examples/draw-distance/src/lib.rs` line 222 | The plain, its tower and its reed |
| [`dusk`](../lighting/examples.md#the-dusk-example) | `Scenes` at `examples/dusk/src/lib.rs` line 110; `SceneId` at line 64 | Loads and spawns the baked level `Yard` with its suns and its collision |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `Scenes` at `examples/extras/src/lib.rs` line 210; `SceneId` at line 108 | `load_prop`, `spawn_prop` and a character loaded by path |
| [`feet`](../ik.md#the-feet-example) | `Scenes` at `examples/feet/src/lib.rs` line 137; `SceneId` at line 79 | Loads the boned figure `CH_Strider` |
| [`fields`](../tiles/examples.md#the-fields-example) | `Scenes` at `examples/fields/src/lib.rs` line 175 | The collision of the tiles that are in |
| [`gallery`](../examples/gallery.md) | `Scenes` at `examples/gallery/src/lib.rs` line 103; `SceneId` at line 64 | A room with `load_level`, five props by path, one shown at a time with `spawn_under` |
| [`gleamway`](../examples/gleamway.md) | `Scenes` at `examples/gleamway/src/demo.rs` line 335; `SceneId` at `examples/gleamway/src/lib.rs` line 220 | The character by path; the levels come and go through `Levels`, and markers are read from them |
| [`grabs`](../climbing.md#the-grabs-example) | `Scenes` at `examples/grabs/src/lib.rs` line 165; `SceneId` at line 119 | Loads the level `Grabs`, whose collision carries the grab points |
| [`guards`](../sight/guards.md#the-guards-example) | `Scenes` at `examples/guards/src/lib.rs` line 478 | A floor and walls made in code |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `Scenes` at `examples/hitboxes/src/lib.rs` line 157; `SceneId` at line 91 | The fencer; its blade is found by name |
| [`hopper`](../examples/hopper.md) | `Scenes` at `examples/hopper/src/lib.rs` line 184; `SceneId` at line 96 | A level and a character; reads the start and the goal from `scenes.objects` |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `Scenes` at `examples/lantern/src/lib.rs` line 218; `SceneId` at line 113 | No file: floors made in code handed to `add_collision` |
| [`layers`](../animation/layers.md#the-layers-example) | `Scenes` at `examples/layers/src/lib.rs` line 125; `SceneId` at line 83 | Loads the boned figure `CH_Layered` for its animations |
| [`levels`](../levels/example.md#the-levels-example) | `Scenes` at `examples/levels/src/lib.rs` line 207; `SceneId` at line 104 | Two levels switched while the game runs; props copied onto markers with `spawn_prop` |
| [`lod`](../lod/examples.md#the-lod-example) | `Scenes` at `examples/lod/src/lib.rs` line 154 | The hill's collision |
| [`lod-props`](../lod/examples.md#the-lod-props-example) | `Scenes` at `examples/lod-props/src/lib.rs` line 184; `SceneId` at line 184 | `load_prop("Urns", ..)`: one file with several objects and their coarser versions |
| [`motor`](../characters/intent.md#the-motor-example) | `Scenes` at `examples/motor/src/lib.rs` line 292 | No file: a level of boxes made in code, handed to `add_collision` |
| [`moves`](../characters/moves.md#the-moves-example) | `Scenes` at `examples/moves/src/lib.rs` line 324 | A floor and walls made in code |
| [`occluders`](../occluders.md#the-occluders-example) | `Scenes` at `examples/occluders/src/lib.rs` line 334 | The street |
| [`playground`](playground.md#the-playground-example) | `Scenes` at `examples/playground/src/lib.rs` line 168 | Two levels; the props come by `PropSpawn` |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Scenes` at `examples/projectiles/src/lib.rs` line 189 | Walls made in code |
| [`puppet`](../animation/bones.md#the-puppet-example) | `Scenes` at `examples/puppet/src/lib.rs` line 98; `SceneId` at line 55 | A level without collision and the boned fish `CH_Lumen` |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | `Scenes` at `examples/ragdoll/src/lib.rs` line 370; `SceneId` at line 234 | The figure; the steps are made in code |
| [`rally`](../examples/rally.md) | `Scenes` at `examples/rally/src/lib.rs` line 141; `SceneId` at line 134 | The track with its 89 props, and the car; reads the waypoints from `scenes.objects` |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `Scenes` at `examples/reactions/src/lib.rs` line 242 | The walker |
| [`rope`](../rope.md#the-rope-example) | `Scenes` at `examples/rope/src/lib.rs` line 197 | The level with the bell rope |
| [`scene`](../examples/scene.md) | `Scenes` at `examples/scene/src/lib.rs` line 78; `SceneId` at line 53 | The code quoted in this section: a level, its collision, two props and a character |
| [`states`](../animation/states.md#the-states-example) | `Scenes` at `examples/states/src/lib.rs` line 335; `SceneId` at line 186 | The figure |
| [`streaming`](../tiles/examples.md#the-streaming-example) | `Scenes` at `examples/streaming/src/lib.rs` line 142 | The meadow's collision |
| [`surfaces`](../effects.md#the-surfaces-example) | `Scenes` at `examples/surfaces/src/lib.rs` line 131 | Loads the level `Surfaces` and reads the places of its objects with `marker` |
| [`walker`](../characters.md#the-walker-example) | `Scenes` at `examples/walker/src/lib.rs` line 243; `SceneId` at line 147 | No file: boxes made in code, handed to `add_collision` |
| [`workflow`](../workflow/example.md#the-workflow-example) | `Scenes` at `examples/workflow/src/lib.rs` line 211 | The yard, the wrong yard and the guards' figure |

### What it costs

- Console status: **run on a real PlayStation 2** (objects, parents, materials,
  textures, camera, sun, animations). `scene` takes 3.3 ms a frame there
  ([Performance](../performance.md)).
- Loading stops the game until the file is in. For large levels see
  [Levels and loading](../levels.md).
- Spawning costs one entity per object and one more per extra material. Nothing is
  copied: every copy of a scene draws from the same meshes and textures.
- Textures are at most 256x256 by default, with 256 colours; about 0.9 MB of video
  memory is left for all textures of a 3D game.

## Every property and name, in one table

Everything the build and the engine read from a Blender file. Each link leads to the
section that explains it: where to put it, its values and default, what it becomes in
the game, and every example that uses it. The same list with a line of explanation
each is [All properties and names](../properties.md).

**Names.** These are plain names in Blender, not properties. They are spelt exactly,
capitals included.

| What is named | Names |
|---|---|
| A collection | [`LVL_<Name>`](names.md#lvl_name-collections) · [`COL_<Name>`](names.md#col_name-collections) · [`PROP_<Name>`](names.md#prop_name-collections) · [`CH_<Name>`](names.md#ch_name-collections) · [`DEV_<Name>`, or no prefix](names.md#dev_name-collections) |
| An object | [`<name>`, `<name>.001`, ...](names.md#marker-names-name-name001-name002) (markers) · [`<name>_LOD1`, `_LOD2`, `_LOD3`](../lod.md#name_lod1-_lod2-_lod3-object-names) (coarser versions) |
| An animation | [an NLA track's name](../animation.md#animation-names-the-names-of-nla-tracks) |
| A bone | [a bone's name](../animation/bones.md#bone-names) |
| A picture file | [`<picture>.full.png`](../2d/pictures.md#picturefullpng-file-names) |

**Custom properties of an object** (Object tab → Custom Properties → New; the steps
are in [Properties in Blender](../blender-properties.md#adding-a-custom-property-in-blender)).
A property on a collection, a mesh or a material is not carried over.

| For | Properties |
|---|---|
| Placing things | [`SpawnPoint`](../levels/placing.md#the-spawnpoint-property) · [`PropSpawn`](../levels/placing.md#the-propspawn-property) · [`Rotate`](../blender-properties.md#the-rotate-property) |
| Collision and triggers | [`ColliderMarker`](../collision.md#the-collidermarker-property) · [`Trigger`](../collision/colliders-and-triggers.md#the-trigger-property) · [`Collider`](../collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties) · [`ColliderHalf`](../collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties) · [`Layers`](../collision/colliders-and-triggers.md#the-layers-property) · [`Mask`](../collision/colliders-and-triggers.md#the-mask-property) |
| Grab points, in a `COL_` collection | [`NoGrab`](../climbing.md#the-nograb-property) · [`Ledge`](../climbing.md#the-ledge-property) |
| How an object is drawn | [`Blend`](../effects/blend-modes.md#the-blend-property) · [`ScrollU`](../effects/moving-textures.md#the-scrollu-property) · [`ScrollV`](../effects/moving-textures.md#the-scrollv-property) · [`NoFog`](../effects/fog.md#the-nofog-property) |
| Animation | [`Event.<animation>.<name>`](../animation/mixing-and-events.md#the-eventanimationname-property) |
| Levels of detail made by hand | [`LodDistance`](../lod.md#the-loddistance-property) |
| Levels of detail made by the converter | [`LodLevels`](../lod/automatic.md#the-lodlevels-property) · [`LodTopTriangles`](../lod/automatic.md#the-lodtoptriangles-property) · [`LodTopTexture`](../lod/automatic.md#the-lodtoptexture-property) · [`LodTriangles`](../lod/automatic.md#the-lodtriangles-property) · [`LodTextures`](../lod/automatic.md#the-lodtextures-property) · [`LodColours`](../lod/automatic.md#the-lodcolours-property) · [`LodDistances`](../lod/automatic.md#the-loddistances-property) · [`NoAutoLod`](../lod/automatic.md#the-noautolod-property) |
| Aim assist, once the game registers it | [`AimTarget`](../aim/targets-by-property.md#the-aimtarget-property) · [`AimHeight`](../aim/targets-by-property.md#the-aimheight-property) |
| Kinds, copies, doors and spawners | [`Kind`](../workflow/kinds.md#kinds) · [`InstanceOf`](../workflow/copies-and-rules.md#the-instanceof-property) · [`LevelExit` with `SpawnAt`](../levels/flow.md#the-levelexit-property) · [`Model`](../models.md#the-model-property) · [`Spawner`](../workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) · [`SpawnCount`](../workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) · [`SpawnEvery`](../workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) · [`SpawnMaxAlive`](../workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) · [`SpawnScatter`](../workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) · [`SpawnRespawn`](../workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) |
| Large worlds: loaded, spawned, drawn | [`SpawnRadius`](../tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties) · [`LoadRadius`](../tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties) · [`PropLodDistances`](../tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties) · [`LodHide`](../lod.md#the-lodhide-property) · [`DrawDistance`](../draw-distance.md#the-drawdistance-drawradius-and-drawcell-properties) · [`DrawRadius`](../draw-distance.md#the-drawdistance-drawradius-and-drawcell-properties) · [`DrawCell`](../draw-distance.md#the-drawdistance-drawradius-and-drawcell-properties) · [`Occluder`](../occluders.md#the-occluder-occludermargin-and-occluderonly-properties) · [`OccluderMargin`](../occluders.md#the-occluder-occludermargin-and-occluderonly-properties) · [`OccluderOnly`](../occluders.md#the-occluder-occludermargin-and-occluderonly-properties) |
| Characters | [`Character`](../characters/from-blender.md#the-character-radius-height-step-and-jump-properties) · [`Radius`](../characters/from-blender.md#the-character-radius-height-step-and-jump-properties) · [`Height`](../characters/from-blender.md#the-character-radius-height-step-and-jump-properties) · [`Step`](../characters/from-blender.md#the-character-radius-height-step-and-jump-properties) · [`Jump`](../characters/from-blender.md#the-character-radius-height-step-and-jump-properties) · [`MoveIntent`](../characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) · [`WalkSpeed`](../characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) · [`RunSpeed`](../characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) · [`CrouchSpeed`](../characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) · [`FaceMovement`](../characters/from-blender.md#the-facemovement-property) · [`Momentum`](../characters/from-blender.md#the-momentum-acceleration-deceleration-and-aircontrol-properties) · [`Acceleration`](../characters/from-blender.md#the-momentum-acceleration-deceleration-and-aircontrol-properties) · [`Deceleration`](../characters/from-blender.md#the-momentum-acceleration-deceleration-and-aircontrol-properties) · [`AirControl`](../characters/from-blender.md#the-momentum-acceleration-deceleration-and-aircontrol-properties) · [`MoveRelativeTo`](../characters/from-blender.md#the-moverelativeto-property) · [`WalkOn`](../characters/from-blender.md#the-walkon-property) · [`Player`](../input/more.md#the-player-property) |
| Hits | [`Hurtbox`](../hits.md#the-hurtbox-property) · [`Hitbox`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`HitLength`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`HitHalf`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`Damage`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`DamageKind`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`Knock`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`HitOwner`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) · [`HitboxWindow`](../hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties) · [`HitboxWindowOff`](../hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties) · [`HitboxFrom`](../hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties) · [`HitboxTo`](../hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties) |
| Blasts | [`Blast`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastOnHit`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastDamage`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastKind`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastKnock`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastInner`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastEdge`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastFalloff`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastMask`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastWalls`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastEvery`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastLife`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) · [`BlastSpareHit`](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) |
| Reactions to a hit and an event | [`FlashOnHit`](../hits/reactions.md#the-flashonhit-and-flashseconds-properties) · [`FlashSeconds`](../hits/reactions.md#the-flashonhit-and-flashseconds-properties) · [`SoundOnHit`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`HitSoundVolume`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`SoundOnEvent`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`SoundEvent`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`EventSoundVolume`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`SoundOnEnter`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`EnterSoundVolume`](../hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) · [`BurstOnHit`](../hits/reactions.md#the-burstonhit-hitburstcount-burstonevent-burstevent-and-eventburstcount-properties) · [`HitBurstCount`](../hits/reactions.md#the-burstonhit-hitburstcount-burstonevent-burstevent-and-eventburstcount-properties) · [`BurstOnEvent`](../hits/reactions.md#the-burstonhit-hitburstcount-burstonevent-burstevent-and-eventburstcount-properties) · [`BurstEvent`](../hits/reactions.md#the-burstonhit-hitburstcount-burstonevent-burstevent-and-eventburstcount-properties) · [`EventBurstCount`](../hits/reactions.md#the-burstonhit-hitburstcount-burstonevent-burstevent-and-eventburstcount-properties) · [`DespawnWhenFinished`](../hits/reactions.md#the-despawnwhenfinished-property) |
| Rules of the game, from the library `rules`: health, sides, a push, a death ([registered by its functions](#rules-of-the-game-from-the-library)) | [`Health`](../rules/health.md#the-health-and-invulnerable-properties) · [`Invulnerable`](../rules/health.md#the-health-and-invulnerable-properties) · [`Team`](../rules/sides-and-kinds.md#the-team-property) · [`HurtScale`](../rules/sides-and-kinds.md#the-hurtscale-property) · [`Resistance`](../rules/sides-and-kinds.md#the-resistance-and-resistancekind-properties) · [`ResistanceKind`](../rules/sides-and-kinds.md#the-resistance-and-resistancekind-properties) · [`KnockOnHit`](../rules/pushes-and-deaths.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties) · [`KnockDrag`](../rules/pushes-and-deaths.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties) · [`HitKind`](../rules/pushes-and-deaths.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties) · [`MinDamage`](../rules/pushes-and-deaths.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties) · [`SoundOnDeath`](../rules/pushes-and-deaths.md#the-soundondeath-deathsoundvolume-burstondeath-and-deathburstcount-properties) · [`DeathSoundVolume`](../rules/pushes-and-deaths.md#the-soundondeath-deathsoundvolume-burstondeath-and-deathburstcount-properties) · [`BurstOnDeath`](../rules/pushes-and-deaths.md#the-soundondeath-deathsoundvolume-burstondeath-and-deathburstcount-properties) · [`DeathBurstCount`](../rules/pushes-and-deaths.md#the-soundondeath-deathsoundvolume-burstondeath-and-deathburstcount-properties) · [`DespawnOnDeath`](../rules/pushes-and-deaths.md#the-despawnondeath-property) · [`BlastOnDeath`](../rules/pushes-and-deaths.md#the-blastondeath-property) · [`HealOnTouch`](../rules/health.md#the-healontouch-property) · [`ComeBack`](../rules/health.md#the-comeback-and-comebackat-properties) · [`ComeBackAt`](../rules/health.md#the-comeback-and-comebackat-properties) |
| Sight, the ground, following, ropes | [`LineOfSight`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`LookFor`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`Range`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`Cone`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`EyeHeight`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`Memory`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`Every`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`Blockers`](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) · [`GroundProbe`](../sight/ground.md#the-groundprobe-and-lift-properties) · [`Lift`](../sight/ground.md#the-groundprobe-and-lift-properties) · [`Follow`](../sight/following.md#the-follow-stiffness-and-damping-properties) · [`Stiffness`](../sight/following.md#the-follow-stiffness-and-damping-properties) · [`Damping`](../sight/following.md#the-follow-stiffness-and-damping-properties) · [`Follow2d`](../sight/following.md#the-follow2d-and-followspeed-properties) · [`FollowSpeed`](../sight/following.md#the-follow2d-and-followspeed-properties) · [`Rope`](../rope.md#the-rope-ropesegments-roperadius-and-ropecollide-properties) · [`RopeSegments`](../rope.md#the-rope-ropesegments-roperadius-and-ropecollide-properties) · [`RopeRadius`](../rope.md#the-rope-ropesegments-roperadius-and-ropecollide-properties) · [`RopeCollide`](../rope.md#the-rope-ropesegments-roperadius-and-ropecollide-properties) |
| The camera | [`FollowCamera`](../camera.md#the-followcamera-cameradistance-and-cameraheight-properties) · [`CameraDistance`](../camera.md#the-followcamera-cameradistance-and-cameraheight-properties) · [`CameraHeight`](../camera.md#the-followcamera-cameradistance-and-cameraheight-properties) |
| Your game's own meaning | [any other name](../blender-properties.md#your-own-properties) |

The rules that hold for all properties (kinds of value, what "there" means, limits) are
in [Properties in Blender](../blender-properties.md#rules-for-every-property).
## Rules of the game, from the library

Health, teams, the push of a hit, resistance and what a death does are not the engine's:
they are rules, and the examples take theirs from the library beside the engine
([Rules are yours](../rules.md)). Its properties are registered by a function of the
library's for each rule, called on the app beside the rule's plugin. The function also
describes the properties, so the build writes them into the game's
`assets/properties.json` and the [add-on](../workflow/addon.md) lists them with the
engine's, under "Rules". `examples/thicket` does it for its scarecrow:

From `examples/thicket/src/lib.rs`:

```rust
    rules::health::properties(&mut app);
    rules::team::properties(&mut app);
    rules::knock::properties(&mut app);
    rules::resist::properties(&mut app);
    rules::death::despawn_properties(&mut app);
```

| In Blender, on the object | Registered with | The entity gets (all the library's) |
|---|---|---|
| `Health` = 30, `Invulnerable` = 0.5 | `rules::health::properties(&mut app)` | `Health::new(30.0).invulnerable_for(0.5)` |
| `Team` = 1 | `rules::team::properties(&mut app)` | `Team(1)`, which puts the engine's `HitGate` on the entity |
| `HurtScale` = 2, beside a `Hurtbox` | `rules::part::properties(&mut app)` | `HurtScale(2.0)`: a hit on this part counts twice |
| `KnockOnHit` = 1.0, `KnockDrag` = 4 | `rules::knock::properties(&mut app)` | `KnockOnHit::new(1.0).with_drag(4.0)` |
| `Resistance` = 0.5, `ResistanceKind` = 1 | `rules::resist::properties(&mut app)` | `Resistance::NONE.taking(kind::FIRE, 0.5)`: it takes half of fire |
| `DespawnOnDeath` = 0.5 | `rules::death::despawn_properties(&mut app)` | `DespawnOnDeath::after(0.5)` |
| `SoundOnDeath` = `sounds/crash`, `DeathSoundVolume` = 200 | `rules::death::sound_properties(&mut app)` | `SoundOnDeath::new(crash)` |
| `BurstOnDeath` = `Smoke`, `DeathBurstCount` = 12 | `rules::death::burst_properties(&mut app)` | `BurstOnDeath::new(smoke, 12)` |
| `BlastOnDeath` = 2.5 (metres), with the engine's `BlastDamage` = 30, `BlastKind` = 1, `BlastKnock` = 4 beside it | `rules::blast::properties(&mut app)` | `BlastOnDeath::new(Blast::new(2.5, Damage::new(30.0).of_kind(kind::FIRE).with_knock(4.0)))`: it bursts when its `Health` runs out |
| `ComeBack` = 1.5, `ComeBackAt` = `Gate` | `rules::revive::properties(&mut app)` | `ComeBack::after(1.5).at(gate)`: alive again that long after it died, at that object |
| `HealOnTouch` = 2 | `rules::pickup::properties(&mut app)` | `HealOnTouch::new(2.0)`: what touches it is healed |
