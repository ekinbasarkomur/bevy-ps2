# A yard set up from Blender

This page is about one program, `examples/workflow`: what it shows, how to run it, and
how to read its source. The other pages of this chapter quote it.

## The `workflow` example

### What it shows

A yard laid out as Blender would export it and set up by [kinds](kinds.md), the way a
scene of nodes with scripts is in Godot.

- `Guard`, `Crate`, `Lamp` and `Door` are one Rust type and one file each. An object
  says which it is with the property `Kind`, and its fields are custom properties with
  defaults in the code. Between them the kinds use every type of
  [field](fields.md).
- A prop's root holds its copies' defaults, and one copy changes two of them
  ([Copies](copies-and-rules.md#copies-and-what-they-may-change)).
- A door names another object and gets its entity. One post looks for the door by its
  name (`LookFor`, a property made a component by a rule that waits for the whole
  scene: [Properties that name other things](copies-and-rules.md#properties-that-name-other-things)).
- `Ready` comes for the copies before the level, and the example measures when a kind is
  set up in the frame its level arrives in ([The order](kinds.md#the-order-things-happen-in);
  [Setup and teardown of one object](../lifecycle/objects.md#when-setup-runs)).
- A spawner makes three guards, two at a time ([Spawners and bots](spawners.md)). A
  guard's figure is a character with bones and two animations, and every guard, placed
  or spawned, walks or looks about in its own time.
- A second level has a mistake in every object, which the build reports and the game
  shows the effect of ([Checks](checks.md#checks)).

### Picture

![The example workflow on screen: a green yard with a red guard at the back, two more at the right, lamps, crates and an open door](../images/examples/workflow.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc workflow --run` |
| In a browser | `./x web workflow --run` |
| On a console | `./x ps2 workflow --release --run` |
| Its checks | `./x pc workflow --test`, `./x web workflow --test`, `./x ps2 workflow --release --test` |

Two more tests go with it: `python3 tools/props.py --self-test` checks the converter on
its two levels, and `tools/blender/test-addon.sh` builds a scene like it in Blender.

### Controls

None: the guard walks its round by itself.

### Its assets

`make-assets.py` writes every file as Blender would export it (it needs only Python):

| File | What is in it |
|---|---|
| `levels/LVL_Yard.glb` | The yard: `Guard`, two crates, `Lamp.C`, the copies `Lamp.A` and `Lamp.B`, `Door`, three posts, the spawner `Nest` and the player's start |
| `levels/LVL_Wrong.glb` | One mistake in each object, for the checks |
| `props/PROP_Lamp.glb` | The lamp: its root with `Kind` and `Brightness`, and its head |
| `characters/CH_Guard.glb` | The guards' figure: a mesh on three bones, with the animations `Walk` and `Idle` |
| `properties.json` | [The list file](checks.md#the-list-file), written by every build |

### A tour of the source

**1. `main` lists the kinds and the rules.** It knows no object of the level:

From `examples/workflow/src/lib.rs`, lines 172-189:

```rust
// The kinds: each brings its fields, its setup and its systems.
.add_kind::<Guard>()
.add_kind::<Crate>()
.add_kind::<Lamp>()
.add_kind::<Door>()
// A lamp that says nothing shines warm, not white.
.property_default("Tint", "1 0.902 0.706")
// Properties that become components by a rule: the engine's spawner, and one
// of the game's own, described for the tools.
.property::<Spawner>("Spawner")
.property::<Points>("Points")
// And one that names another object: made once the object's whole scene exists.
.property_in_scene::<LineOfSight>("LookFor")
.describe(
    Field::whole("Points", 10)
        .range(0.0, 1000.0)
        .about("What the object is worth when collected"),
)
```

**2. Each kind is a file** in `src/kinds/`. `crate_.rs` is the shortest one, `lamp.rs`
has a system, `door.rs` names other objects, and `guard.rs` is a bot. The crate's
`setup` turns its fields into its component:

From `examples/workflow/src/kinds/crate_.rs`, lines 37-44:

```rust
fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
    Crate {
        weight: fields.number("Weight"),
        contents: fields.list("Contents").map(String::from).collect(),
        spill: fields.vector3("Spill"),
        lid: fields.entity("Lid"),
    }
}
```

**3. `setup`** (in `lib.rs`) makes the camera, reads the guards' figure ahead, and asks
for the level by name:

From `examples/workflow/src/lib.rs`, lines 222-228:

```rust
    ));
    // The guards' figure is read now, not when the first guard appears.
    if let Err(error) = scenes.load("characters/CH_Guard.scn", &mut display, &mut meshes) {
        println!("CH_Guard: {error:?}");
    }
    levels.switch_to("Yard");
}
```

**4. The systems `note`, `arrive` and `remove_one`** play the part of the game's own
rules. They read what the engine tells (`Ready`, `Spawned`, `SpawnedGone`,
`LevelLoaded`), and one guard is removed at frame 150:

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

**5. `frame_begins`, `lamp_inserted` and `update_begins`** write down when a lamp is set
up and who can read it first ([The order things happen in](kinds.md#the-order-things-happen-in)).

**6. `checks`** runs once, after six seconds, and compares all of it with what the
objects say in Blender.

### What it checks

38 checks (`./x pc workflow --test` runs them and prints each with `ok` or `FAIL`).
After the colon is what each proves:

- the guard is a Guard with the values its object set and a MoveIntent: `Speed`, `Mood`,
  `Team` and `Facing` were read by type; the walk comes from the engine.
- fields it did not set are the defaults declared in Rust: an unset field costs nothing
  in the file and still has a value.
- its round names other objects, and they arrived as their entities, in order: objects
  can be named in Blender, and the order of the list is kept.
- it walked: at least two points of its round reached: the kind's system and the
  engine's motor work together.
- a crate with only its Kind has every default: a kind is usable with no field set.
- a crate with values of its own has them, and a property rule applied beside the kind:
  `Points` became a component beside the kind's.
- a vector field arrived in the game's axes, and a mesh field as the mesh object's
  entity: Blender's Z is up, the game's Y is: the converter turned the vector; a mesh
  can be named too.
- every object of a kind carries KindOf: any kind can be counted without knowing its
  type.
- a copy that sets nothing has the prop root's value (2), not the kind's default (1): a
  prop's root holds the values of its copies.
- the copy that sets Brightness and Tint on its marker has them, and only that copy: a
  copy's own values win, and reach no other copy.
- a lamp of the level itself has the kind's default, and the game-wide tint:
  `property_default` comes before the field's default.
- a colour with alpha arrived as four parts where it is set, and is the default
  elsewhere: a list of four numbers reaches the game as a colour and an alpha.
- a marker is only a place: the Lamp is on the prop's root: where to look for the
  component of a copy.
- the converter left out the copies Blender exports under collection instances: two
  `Lamp.Head`, not four: the meshes are stored once.
- the door's Opens is the entity of the object it names, and its angle is in radians: a
  reference resolves to a copy's marker, and degrees are for people only.
- an asset field arrived as the name it was given: the level behind the door: `Leads` =
  `Wrong`, by name.
- a property naming another object became a component: the post looks for the door:
  `property_in_scene` runs when the whole scene exists.
- a kind is set up before Update of the frame its level arrives in, where Added, Ready
  and LevelLoaded are all read: the order of [The order things happen in](kinds.md#the-order-things-happen-in),
  measured.
- Ready came for both copies before the level they stand in: the same order, by
  messages.
- the level's Ready came before its LevelLoaded, and its root has SceneReady:
  `LevelLoaded` is the last of them.
- a model a kind asked for (the guards' figure) has a Ready of its own: the figure of a
  guard arrives by itself, later.
- the spawner read its settings from Blender: `Properties` reached the `Spawner`
  component.
- it never had more alive than its limit, and made its count in all: the limit of two
  and the count of three hold over the whole run.
- one was removed: SpawnedGone told of it, and the dead stayed dead: `SpawnRespawn` is
  off.
- what it made are guards, with the Speed set on the spawner's object: a spawner hands
  its other properties on.
- every guard, placed or spawned, has the boned figure: a mesh with a Skin under it: a
  figure with bones can be spawned many times.
- each has a player of its own: the one on its round plays Walk, the spawned ones Idle:
  one file of animations, a player for each guard.
- each animates in its own time: no two players are at the same moment: the players do
  not share a clock.
- the bones moved: the walker's legs swung, the standing ones' hips turned and their
  legs did not: the skeleton is posed, and by the right animation.
- a direction field: the spawned guards look the way the spawner's Facing says, the
  other its default: handing on works for a direction too.
- a Kind that is not registered is reported: an UnknownKind with the name asked for: the
  mistake is visible in the game, by a component.
- a misspelt property changes nothing: the default is used: a misspelt name does no
  harm, and no good: the build is what tells you.
- a value out of its range is still the value (the range is for the tools): the game
  does not clamp.
- text where a number belongs counts as not set: a wrong type does not crash the game.
- assets/properties.json lists every kind and field registered, and the game's own
  property: the list file is up to date with the code.
- it lists the engine's properties too, and says which this game registers: the same
  file serves the engine's own properties.
- no level failed to load: both levels, the prop and the figure were found.
- something was drawn: the picture is not empty.

### Ideas to change

Each was tried. The pages of this chapter have many more, under "Try changing".

| Change | What happens |
|---|---|
| `Brightness` = 4 on the root in `PROP_Lamp` | `Lamp.A` has 4, `Lamp.B` keeps its own 3.5, and `Lamp.C`, which is no copy, keeps 1 |
| `"SpawnMaxAlive": 2` → `3` on `Nest` | All three spawned guards are alive at once before the game removes one, and the check of the limit fails |
| Delete the `.property_default("Tint", ..)` line | `Lamp.A` and `Lamp.C` turn white; `Lamp.B` keeps its orange |

Run `python3 examples/workflow/make-assets.py` after a change to the script, and expect
the checks that count on the old value to fail.

### Uses

| Feature or property | Where in this example |
|---|---|
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 339; `.animation` at line 608 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 608 |
| [Bones and skins](../animation/bones.md#bones-and-skins) | `Skin` at `src/lib.rs` line 343 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 168 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 82; `Value` at line 82; `PropSpawn` at line 350 |
| [Properties that become components](../blender-properties.md#properties-that-become-components) | `FromProperty` at `src/lib.rs` line 81; `PropertyComponents` at line 356; `Value` at line 82 |
| [Your own properties](../blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 181; `Properties` at line 82 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 211 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Wrong.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Lamp.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Guard.glb` |
| [Set up in Blender alone](../blender/playground.md#set-up-in-blender-alone) | `property_in_scene` at `src/lib.rs` line 184 |
| [The `MoveIntent`, `WalkSpeed`, `RunSpeed` and `CrouchSpeed` properties](../characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) | `"WalkSpeed"` at `make-assets.py` line 285 |
| [Characters moved by intent](../characters/intent.md) | `MoveIntent` at `src/lib.rs` line 331; `FaceMovement` at `src/kinds/guard.rs` line 71 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` at `make-assets.py` line 247 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `"Trigger"` at `src/lib.rs` line 707 |
| [The `Trigger` property](../collision/colliders-and-triggers.md#the-trigger-property) | `"Trigger"` at `src/lib.rs` line 707 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 278 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 164 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 165 |
| [Switching and unloading levels](../levels.md#switching-and-unloading-levels) | `Levels` at `src/lib.rs` line 210 |
| [Level flow by components and messages](../levels/flow.md#level-flow-by-components-and-messages) | `LevelLoaded` at `src/lib.rs` line 147; `LevelFlowPlugin` at line 168 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 707 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` at `make-assets.py` line 276 |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` at `make-assets.py` line 179 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 286 |
| [Messages and observers](../lifecycle/messages.md) | `add_message` at `src/lib.rs` line 190 |
| [Setup and teardown of one object](../lifecycle/objects.md) | `on_add` at `src/lib.rs` line 139; `add_observer` at line 204; `Added` at line 145 |
| [Automatic levels of detail](../lod/automatic.md) | `"LodLevels"` at `src/lib.rs` line 707 |
| [The `LodLevels` property](../lod/automatic.md#the-lodlevels-property) | `"LodLevels"` at `src/lib.rs` line 707 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 343; `Camera3d` at line 216 |
| [The `Model` property](../models.md#the-model-property) | `Model` at `src/kinds/guard.rs` line 68 |
| [The `Team` property](../rules/sides-and-kinds.md#the-team-property) | `"Team"` at `src/kinds/guard.rs` line 57 |
| [A viewer that sees: `LineOfSight`](../sight.md#a-viewer-that-sees-lineofsight) | `LineOfSight` at `src/lib.rs` line 184; `SightTarget` at line 515 |
| [The `LineOfSight`, `LookFor`, `Range`, `Cone`, `EyeHeight`, `Memory`, `Every` and `Blockers` properties](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) | `"LookFor"` at `make-assets.py` line 251 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 381 |
| [Properties that name other things](copies-and-rules.md#properties-that-name-other-things) | `.property_in_scene` at `src/lib.rs` line 184 |
| [Fields](fields.md#fields) | `Field` at `src/lib.rs` line 186; `Fields` at `src/kinds/crate_.rs` line 37 |
| [Kinds](kinds.md#kinds) | `.add_kind` at `src/lib.rs` line 173; `KindOf` at line 328; `"Kind"` at `make-assets.py` line 167 |
| [The order things happen in](kinds.md#the-order-things-happen-in) | `MessageReader<Ready>` at `src/lib.rs` line 146; `SceneReady` at line 350; `LevelLoaded` at line 147 |
| [The `Spawner`, `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive`, `SpawnScatter` and `SpawnRespawn` properties](spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) | `"Spawner"` at `make-assets.py` line 274; `Spawner` at `src/lib.rs` line 181 |

- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Asset`](../reference.md#asset), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FaceMovement`](../reference.md#facemovement), [`Field`](../reference.md#field),
  [`Fields`](../reference.md#fields), [`FrameStats`](../reference.md#framestats),
  [`FromProperty`](../reference.md#fromproperty), [`Kind`](../reference.md#kind),
  [`KindInfo`](../reference.md#kindinfo), [`KindOf`](../reference.md#kindof),
  [`KindShape`](../reference.md#kindshape),
  [`LevelFlowPlugin`](../reference.md#levelflowplugin),
  [`LevelLoaded`](../reference.md#levelloaded), [`Levels`](../reference.md#levels),
  [`LineOfSight`](../reference.md#lineofsight), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Model`](../reference.md#model),
  [`MoveIntent`](../reference.md#moveintent), [`PropSpawn`](../reference.md#propspawn),
  [`Properties`](../reference.md#properties),
  [`PropertyApp`](../reference.md#propertyapp),
  [`PropertyComponents`](../reference.md#propertycomponents),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Ready`](../reference.md#ready),
  [`SceneReady`](../reference.md#sceneready), [`Scenes`](../reference.md#scenes),
  [`SightTarget`](../reference.md#sighttarget), [`Skin`](../reference.md#skin),
  [`Spawned`](../reference.md#spawned), [`SpawnedBy`](../reference.md#spawnedby),
  [`SpawnedGone`](../reference.md#spawnedgone), [`Spawner`](../reference.md#spawner),
  [`Unit`](../reference.md#unit), [`UnknownKind`](../reference.md#unknownkind),
  [`Value`](../reference.md#value). Crates: `bevy_app`, `bevy_ecs`, `bevy_math`,
  `bevy_ps2`, `bevy_time`, `bevy_transform`, `ps2-rt`.

### Console status

Passed on a console on 27 December 2026: 38 of 38 checks.

### Files

- `examples/workflow/src/lib.rs`: the program and its checks
- `examples/workflow/src/kinds/`: one file a kind (`guard.rs`, `crate_.rs`, `lamp.rs`,
  `door.rs`)
- `examples/workflow/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/workflow/assets/`: `levels/`, `props/`, `characters/`, and
  `properties.json` (written by the build)

### See also

- [`bot`](../ecs/the-bot.md#the-bot-example): what goes on inside a bot, step by step.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.
