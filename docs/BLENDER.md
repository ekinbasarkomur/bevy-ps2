# From Blender to the PS2

How a game's Blender work is laid out, how to set up the export, what carries over, and
how the game uses it. Every example with 3D art is built exactly this way:
`examples/scene`, `examples/rally`, `examples/gallery`, `examples/hopper` and
`examples/puppet`. Open their `.blend` files next to this page.

![A converted scene on a real PS2](images/scene-ps2.jpg)

*`examples/scene` on a PS2, photographed through a capture card: a repeating texture, a
cut-out fence, a see-through pond, vertex colours, parents and two animations.*

Contents: [layout](#the-layout) · [exporters](#setting-up-the-exporters-step-by-step) ·
[in the game](#in-the-game) · [custom properties](#behaviour-custom-properties) ·
[what carries over](#what-carries-over) · [materials](#materials) ·
[animations](#animations) · [bones](#bones) · [budgets](#budgets-what-a-ps2-can-take) ·
[what the tools print](#what-the-tools-print) · [common mistakes](#common-mistakes)

## The layout

```text
art/      Blender files: the sources, opened and edited by hand
assets/   what Blender exports; the game reads only this
src/      the game's Rust code
```

Edit in Blender, export, build, run. Each collection is exported as one glTF file
(`.glb`) named after the collection, and the prefix of the collection's name says what
it is and where it goes:

| Prefix | What | Export to | Loaded with |
|---|---|---|---|
| `LVL_` | the part of a level you see | `assets/levels/` | `Scenes::load_level("Name", ..)` |
| `COL_` | surfaces to collide with, never drawn | `assets/collision/` | comes with its level |
| `PROP_` | a thing used on its own | `assets/props/` | a `PropSpawn` object, or `Scenes::load("props/PROP_Name.scn", ..)` |
| `CH_` | a character | `assets/characters/` | `Scenes::load("characters/CH_Name.scn", ..)` |
| `DEV_` or none | not exported | | |

A level is the pair with the same name: `LVL_Island` and `COL_Island`. The collision
collection is optional (`examples/gallery` has none).

Collections may be nested for tidiness, with one rule: a collection is exported with
everything in the collections inside it. A plain collection inside `LVL_Island` is
fine (its objects are the level's); a `PROP_`, `COL_` or `DEV_` collection inside it
is not what it looks like, because its objects go into the level's file too. Keep the
collections that have a prefix at the top:
[Collections inside collections](workflow/addon-roles.md#collections-inside-collections).

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

*Blender's Outliner for a small level. `LVL_Yard` is what you see and `COL_Yard` what you
collide with; `PROP_Lantern` and `CH_Walker` are exported on their own (the arrow beside
`PROP_Lantern` says it has an exporter); `DEV_Notes` stays in the `.blend`. `Rock_LOD1`
and `Rock_LOD2` are the coarser versions of `Rock` (see
[Level of detail](#level-of-detail)).*

![Blender's 3D viewport: a flat yard with a wall along one side, a plank, a rock, a pond, a small lantern and three empties](images/blender/scene.png)

*The same level in the 3D viewport. The pictures of Blender on this page are all of this
small scene; a script builds it and takes them (`tools/doc-shots/run.sh`).*

Both the `.blend` files and the exported `.glb` files are committed. People without
Blender can then build the game, and a pull request shows which exports changed.

## Setting up the exporters, step by step

Blender 4.2 and newer can attach an exporter to a collection, so that one command
writes every file. Do this once per collection (the names are Blender 4.3's):

1. Save the `.blend` in the game's `art/` folder first, so that relative paths work.
2. In the **Outliner**, click the collection (say `PROP_Lantern`).
3. In the **Properties** editor open the **Collection** tab and find the **Exporters**
   panel. Press **+** and choose **glTF 2.0**.
4. In the exporter's settings:

   | Setting | Value | Why |
   |---|---|---|
   | **File Path** | `//../assets/props/PROP_Lantern.glb` | `//` means "next to the .blend"; the folder follows the prefix |
   | **Format** | glTF Binary (.glb) | one file, textures inside |
   | **Include → Data → Custom Properties** | on | properties are how objects get behaviour |
   | **Include → Data → Cameras** | on | a level's camera |
   | **Include → Data → Punctual Lights** | on | a level's sun |
   | **Transform → +Y Up** | on (the default) | the engine's up is +y |
   | **Data → Mesh → Vertex Color → Use Vertex Color** | Active | exports the active colour attribute |
   | **Animation → Animation → Animation mode** | NLA Tracks | one animation per track name (see [Animations](#animations)) |

   Leave the rest at its defaults.
5. **File → Export → Export All Collections** writes every collection that has an
   exporter. (The **Export** button in the panel writes just that one.)

![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](images/blender/exporter.png)

*The Exporters panel of the collection `PROP_Lantern`, set up as in the table above.*

In Python the same settings are `export_format='GLB'`, `export_extras=True`,
`export_cameras=True`, `export_lights=True`, `export_animation_mode='NLA_TRACKS'` and
`export_vertex_color='ACTIVE'` on `collection.exporters[0].export_properties`; the
example `.blend` files were built by scripts that set exactly these.

Then build. `./x` converts whatever is in `assets/` before every build; there is no
separate import step.

## Why not load the .glb on the console

A `.glb` is text (JSON) plus PNG or JPEG pictures. Parsing and decoding those on a
294 MHz machine with 32 MB would cost seconds and megabytes at every load. So the build
(`tools/assets.py`, run by `./x`) turns each `.glb` into a `.scn` file the console reads
without parsing, and each texture into a palette picture of at most 256x256: a quarter
of the video memory of a full-colour one. The layout above is untouched: the converted
files live in `target/assets/<game>/` under the same folders and names, and the game
asks for `levels/LVL_Island.scn`.

## In the game

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    // LVL_Island and COL_Island, and the props its objects ask for.
    let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
    scenes.spawn(island, &mut commands);
    // A character, put on an entity of the game's own.
    let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
    let player = commands.spawn(Transform::IDENTITY).id();
    scenes.spawn_under(hero, player, &mut commands);
}
```

Spawning makes one entity per object, with Blender's name (Bevy's `Name` component),
its parent and its transform. `scenes.collision(island)` answers the two questions
walking needs: `ground(point, step)` (how high is the floor here?) and
`push_out(centre, radius)` (where can a ball this wide stand?). A
[`Character`](reference.md#character) asks both for you, with jumping, as in
`examples/hopper`. Rays, colliders and triggers are in
[Collision and movement](collision.md); the types are described in the
[Reference](reference.md#scenes).

**Axes and units.** One Blender unit is one metre is one unit in the game. Blender's up
is Z and the engine's is Y: a point at Blender (x, y, z) is at (x, z, −y) in the game.
The examples' characters are modelled facing Blender's **+Y** (which is −z in the game,
the way a Bevy camera looks), and their code turns them from there.

## Behaviour: custom properties

> **There is a panel for this.** The Blender add-on in `tools/blender/` shows every
> property below with an editor that fits it, the game's own kinds and their fields,
> and what is wrong in a file: [From Godot to Blender + bevy-ps2](workflow/README.md).
> It writes the same custom properties this page describes; typing them by hand works
> as before.

A custom property on an **object** (Object properties tab → Custom Properties → New)
arrives with it. These are understood by the engine and become components:

| Property | Value | What happens |
|---|---|---|
| `SpawnPoint` | a [switch](#switches-on-and-off); text names it | `SpawnPoint` component: where the player starts. A level with several names each (`SpawnPoint` = `north gate`) |
| `Rotate` | speed in radians a second | `Rotate`: the object turns about its own up axis |
| `ColliderMarker` | a [switch](#switches-on-and-off) | `ColliderMarker`: part of the level's collision, not drawn |
| `PropSpawn` | a prop's name (`Lantern`) | `PropSpawn`: `PROP_Lantern` appears there as its child |
| `Trigger` | a [switch](#switches-on-and-off), or the text `sphere` | A `Collider` that is a trigger, as large as the object; not drawn |
| `LevelExit`, `SpawnAt` | a level's name; a spawn point's name (both text) | With `Trigger` on the same object: a door to that level, which puts whoever took it on that spawn point. Read by the game with `LevelExit::from_properties` (one small system); see [Level flow](levels.md#doors-made-in-blender) |
| `Blend` | the text `add` or `subtract` | `Blend` on the object's meshes: a glow, or shade; see [Glows](#glows) |
| `ScrollU`, `ScrollV` | speed in turns of the texture a second | `UvScroll`: the object's texture slides across (`ScrollU`) or down (`ScrollV`); for water, lava, belts. See [Effects](effects.md#water-and-other-moving-textures) |
| `NoFog` | a [switch](#switches-on-and-off) | `NoFog`: the game's `Fog` leaves the object alone. See [Effects](effects.md#fog) |
| `NoGrab` | a [switch](#switches-on-and-off) (in a `COL_` collection) | Its edges are never grab points (ledges). See [Grab points](#grab-points) |
| `Ledge` | a [switch](#switches-on-and-off) (in a `COL_` collection) | The open edges of its floors are grab points too. See [Grab points](#grab-points) |

### Switches: on and off

A property that only switches something on is read the same way wherever it is read,
by the converter and by the game:

| The property's value | Counts as |
|---|---|
| Not there at all | off |
| A tick box that is not ticked; the number `0`; the text `off`, `no`, `false`, `0`, or nothing at all (capitals and spaces around the word do not matter) | **off**: as if the property were not there |
| Anything else: a ticked box, any other number, any other text (`on`, `yes`, `sphere`, `north gate`) | **on** |

So a tick box (a property of type Boolean) is the natural way to make one, and
unticking it switches the thing off without removing the property. The switches are
`SpawnPoint`, `ColliderMarker`, `Trigger`, `NoFog`, `NoGrab`, `Ledge` and `NoAutoLod`,
and, of the properties a game registers, `Character`, `MoveIntent`, `FaceMovement` and
`AimTarget` ([below](#your-own-properties-as-components)). Before 0.13 only `NoGrab`,
`Ledge` and `NoAutoLod` could be switched off at all, and those took the text `off`
for on.

In a game's own code the same rule is `Value::is_on()` and `Properties::on("Name")`:

```rust
fn lamps(new: Query<(Entity, &Properties), Added<Properties>>, mut commands: Commands) {
    for (entity, properties) in &new {
        // There, and not switched off.
        if properties.on("Lit") {
            commands.entity(entity).insert(Lit);
        }
    }
}
```

and in a property of your own that is a marker:

```rust
impl FromProperty for Lit {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        value.is_on().then_some(Lit)
    }
}
```

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)
![The Custom Properties panel of an empty named Start, with SpawnPoint set to the text north gate](images/blender/properties-spawn-point.png)

*Where custom properties are: the Object tab of the Properties editor (the orange
square), panel **Custom Properties**, button **New**. Left, a trigger: `Trigger`,
`Layers` and `Mask` are the engine's, `Opens` is the game's own. Right, a spawn point
with a name.*

Two more are read when the game asks for them: `LodDistance` on an object named
`<name>_LOD1` (see [Level of detail](#level-of-detail)), and `Event.<animation>.<name>`
(see [Animation events](#animation-events)), which becomes an event and is not kept as a
property.

**A character placed in Blender.** Four more become components once the game has
registered them ([Your own properties as components](#your-own-properties-as-components)):

```rust
app.property::<Character>("Character")
    .property::<MoveIntent>("MoveIntent")
    .property::<FaceMovement>("FaceMovement")
    .property::<PlayerInput>("Player");
```

`Character` on an empty makes a [`Character`](reference.md#character) there, with the
numbers `Radius`, `Height`, `Step` and `Jump` beside it for its sizes. `MoveIntent`
makes a [`MoveIntent`](reference.md#moveintent), so the engine walks it, with
`WalkSpeed`, `RunSpeed` and `CrouchSpeed` for its speeds; `FaceMovement` (on, or
radians a second) turns it the way it goes; and `Player` = 1 or 2 puts a
[`PlayerInput`](reference.md#playerinput) for that controller port on it. See
[Moving by intent](collision.md#moving-by-intent-components) and
[Input as a component](input.md#input-as-a-component-actionstate). Not made from a
property yet: [`MoveFromAction`](reference.md#movefromaction) (it names the game's own
actions, which stay in code), `MoveRelativeTo` (it names a camera) and `WalkOn`.

**Seeing and sensing placed in Blender.** Two more, registered the same way
(`app.property::<LineOfSight>("LineOfSight")`, `app.property::<GroundProbe>("GroundProbe")`):

| Property | Value | Becomes | Other properties on the same object |
|---|---|---|---|
| `LineOfSight` | a number: a collider layer mask, what to look for | [`LineOfSight`](reference.md#lineofsight): the object sees anything on those layers ([Seeing and sensing](sight.md)) | `Range` (metres), `Cone` (degrees to each side of straight ahead; 180 is all round), `EyeHeight`, `Memory` (seconds), `Every` (frames), `Blockers` (a layer mask) |
| `GroundProbe` | a number: how far down to look, in metres | [`GroundProbe`](reference.md#groundprobe): the ground under the object is kept in its `Ground` | `Lift` (metres) |

The model's front is its −Y in Blender (−z in the game): that is the way a
`LineOfSight` looks. A property that **names another object** (`LookFor` = `Door`, a
`LineOfSight` that looks for one object; `Follow` = `Hand`, a
[`SpringFollow`](reference.md#springfollow); `FollowCamera` = `Hero`) is registered with
`app.property_in_scene` instead of `app.property`: the name is looked up once every
object of the scene exists. See
[Properties that name other things](workflow/scene-rules.md).

```rust
app.property::<LineOfSight>("LineOfSight")            // LineOfSight = 2: layers
    .property_in_scene::<LineOfSight>("LookFor")      // LookFor = "Door": one object
    .property_in_scene::<SpringFollow>("Follow")
    .property_in_scene::<FollowCamera>("FollowCamera");
```

Every property, these and your own, is also in the entity's `Properties` component
(`properties.number("Health")`, `properties.text("Leads To")`), and
`scenes.objects(level)` lists them without spawning anything. That is how a game gives
its own meaning to objects: `Waypoint` in `examples/rally`, `Stand` in
`examples/gallery`.

### Your own properties as components

Better than reading `Properties` in every system: say once which property becomes
which component, and let the engine put it on every object that has the property.
Systems then find those objects with an ordinary query (`Query<.., With<Points>>`),
and what an object does is decided in Blender (`Pickup` and `Goal` in
`examples/hopper` and `examples/gleamway`, `Opens` and `Finish` in `examples/bumps`):

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .property::<AimTarget>("AimTarget")   // an engine component
    .property::<Points>("Points")         // your own, made with FromProperty
    .property_with("Side", |value, _| Some(Side(value.text()?.into())))
```

A component made from a property implements `FromProperty`: it gets the property's
value and all the object's other properties, and says what the component is (`None`
to give none, for a value of the wrong kind):

```rust
#[derive(Component)]
struct Points(u32);

impl FromProperty for Points {
    fn from_property(value: &Value, _all: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}
```

`Value` has `number()`, `text()` and `is_on()` (the [switch rule](#switches-on-and-off): not 0,
and not `off`, `no` or `false`). A marker with nothing in it returns `Some(Marker)`
whatever the value. `property_with` takes a function instead of the trait: for a
component from another crate, or one made two ways from two properties.

| In Blender, on the object | Registered with | The entity gets |
|---|---|---|
| `AimTarget` = on (or a number, the priority), `AimHeight` = 1.6 | `.property::<AimTarget>("AimTarget")` | `AimTarget { priority: 1.0, offset: (0, 1.6, 0) }`: aim assist helps onto it ([Collision](collision.md#aim-assist-by-property)) |
| `Hitbox` = 0.08, `HitLength` = 1.2, `Damage` = 10, `DamageKind` = 1, `Knock` = 3, `Mask` = 2 | `.property::<Hitbox>("Hitbox")` | a capsule `Hitbox` of that radius, 1.2 m along the object's −z, with that `Damage`, hitting colliders of layer 2; switched off |
| `HitboxWindow` = on (or the on event's name), `HitboxWindowOff` = `cut_end` | `.property::<HitboxWindow>("HitboxWindow")` | `HitboxWindow::events("hit_on", "cut_end")` |
| `BlastOnHit` = 2.5 on an object with `Hitbox`, with `BlastDamage` = 30, `BlastKind` = 1, `BlastKnock` = 4 beside it | `.property::<BlastOnHit>("BlastOnHit")` | `BlastOnHit::new(Blast::new(2.5, ..))`: each hit of the blade sets a blast off at the point of contact |
| `Blast` = 1.6, `BlastEvery` = 0.5, `BlastFalloff` = `none` | `.property::<Blast>("Blast")` | a `Blast` that is applied every half second: a patch that burns |
| `Character` = on, `Height` = 1.2 | `.property::<Character>("Character")` | a `Character` 1.2 m tall ([Collision](collision.md#moving-by-intent-components)) |
| `MoveIntent` = on, `RunSpeed` = 8 | `.property::<MoveIntent>("MoveIntent")` | a `MoveIntent` that runs at 8 m/s |
| `FaceMovement` = 6 | `.property::<FaceMovement>("FaceMovement")` | `FaceMovement { turn_speed: 6.0 }` |
| `Hurtbox` = `Guard` | `.property_in_scene::<Hurtbox>("Hurtbox")` | `Hurtbox::of(guard)`: the name becomes the entity of the object called `Guard` ([Properties that name other things](workflow/scene-rules.md)) |
| `SoundOnHit` = `sounds/clang` | `.property_in_scene::<SoundOnHit>("SoundOnHit")` | `SoundOnHit::new(clang)`, the file `sounds/clang.wav` loaded once for all the objects that name it |
| `BurstOnHit` = `Sparks`, `HitBurstCount` = 12 | `.property_in_scene::<BurstOnHit>("BurstOnHit")` | `BurstOnHit::new(sparks, 12)` |

**Rules of the game, from the example library.** Health, teams, the push of a hit,
resistance and what a death does are not the engine's: they are rules, and the
examples take theirs from the library `rules` beside the engine
([Rules are yours](rules.md)). Their properties are registered by a function of the
library's for each rule, called on the app beside the rule's plugin. The function also
describes the properties, so the build writes them into the game's
`assets/properties.json` and the add-on lists them with the engine's. This is
`examples/thicket`:

```rust
rules::health::properties(&mut app);
rules::team::properties(&mut app);
rules::knock::properties(&mut app);
rules::resist::properties(&mut app);
rules::death::despawn_properties(&mut app);
```

| In Blender, on the object | Registered with | The entity gets (all the library's) |
|---|---|---|
| `Health` = 30, `Invulnerable` = 0.5 | `rules::health::properties(&mut app)` | `Health::new(30.0).invulnerable_for(0.5)` ([Hits](hits.md#11-from-blender)) |
| `Team` = 1 | `rules::team::properties(&mut app)` | `Team(1)`, which puts the engine's `HitGate` on the entity |
| `HurtScale` = 2, beside a `Hurtbox` | `rules::part::properties(&mut app)` | `HurtScale(2.0)`: a hit on this part counts twice |
| `KnockOnHit` = 1.0, `KnockDrag` = 4 | `rules::knock::properties(&mut app)` | `KnockOnHit::new(1.0).with_drag(4.0)` ([Hits](hits.md#from-blender)) |
| `Resistance` = 0.5, `ResistanceKind` = 1 | `rules::resist::properties(&mut app)` | `Resistance::NONE.taking(kind::FIRE, 0.5)`: it takes half of fire |
| `DespawnOnDeath` = 0.5 | `rules::death::despawn_properties(&mut app)` | `DespawnOnDeath::after(0.5)` |
| `SoundOnDeath` = `sounds/crash`, `DeathSoundVolume` = 200 | `rules::death::sound_properties(&mut app)` | `SoundOnDeath::new(crash)` |
| `BurstOnDeath` = `Smoke`, `DeathBurstCount` = 12 | `rules::death::burst_properties(&mut app)` | `BurstOnDeath::new(smoke, 12)` |
| `BlastOnDeath` = 2.5 (metres), with the engine's `BlastDamage` = 30, `BlastKind` = 1, `BlastKnock` = 4 beside it | `rules::blast::properties(&mut app)` | `BlastOnDeath::new(Blast::new(2.5, Damage::new(30.0).of_kind(kind::FIRE).with_knock(4.0)))`: it bursts when its `Health` runs out ([Blasts](blast.md#from-blender)) |
| `ComeBack` = 1.5, `ComeBackAt` = `Gate` | `rules::revive::properties(&mut app)` | `ComeBack::after(1.5).at(gate)`: alive again that long after it died, at that object |
| `HealOnTouch` = 2 | `rules::pickup::properties(&mut app)` | `HealOnTouch::new(2.0)`: what touches it is healed |
| `LookFor` = `Door`, `Range` = 12 | `.property_in_scene::<LineOfSight>("LookFor")` | `LineOfSight::of(door).range(12.0)` |
| `Player` = 1 | `.property::<PlayerInput>("Player")` | `PlayerInput(Port::ONE)` ([Input](input.md#input-as-a-component-actionstate)) |
| `LineOfSight` = 2, `Range` = 12, `Cone` = 90 | `.property::<LineOfSight>("LineOfSight")` | `LineOfSight::of_layers(2).range(12.0)` seeing a quarter turn to each side ([Seeing and sensing](sight.md)) |
| `GroundProbe` = 5, `Lift` = 0.25 | `.property::<GroundProbe>("GroundProbe")` | `GroundProbe::new(5.0).lift(0.25)` |
| `Rope` = 3.5 (metres), with `RopeSegments` = 14, `RopeCollide` = on, `RopeRadius` = 0.05 beside it if wanted | `.property::<Rope>("Rope")` | `Rope { length: 3.5, segments: 14, .. }`: a rope that hangs from the object ([Ropes](rope.md#a-rope-made-in-blender)) |
| `Points` = 500 | `.property::<Points>("Points")` | `Points(500)` |
| `Side` = `red` | `.property_with("Side", ..)` | `Side("red")`, a component of the game's own |

How it works and what it costs:

- The converter keeps **every** custom property of an object in the scene file, known
  or not (names and values: numbers, switches as 1 or 0, text; at most 255 an object).
  Nothing to switch on.
- The rule acts whenever an entity is given its `Properties`: when a scene is spawned
  (each copy of a prop too), or when you insert `Properties` yourself.
- A game that registers nothing has none of this code: the first registration adds the
  one observer that does it. Each object pays a look along the list of rules when it
  is spawned, nothing per frame.
- The engine's own properties (the table above) work without registering, as before.
  Register a name of theirs only to add a component of your own beside theirs.

`examples/aim-targets` makes its level in a script with these properties on its objects
and checks what they became.

**A texture that moves.** For water, give the object a material with a texture that
tiles (Image Texture, extension **Repeat**, which is Blender's default) and add the
custom property `ScrollU` or `ScrollV` (or both) with a speed: `ScrollU` = 0.25 slides
the picture a quarter of its width a second. The two travel as plain numbers, like any
other property, and each drawn part of the object gets a `UvScroll`. Fog is not a
property of anything in Blender: the game switches it on with the `Fog` resource, and
`NoFog` on an object keeps it clear. Neither has been run on a console yet.

### Grab points

The converter finds the edges a character can take hold of (ledges) in a `COL_`
collection by itself: where a floor meets a wall below it, with the ground at least
0.5 m down in front and room for a character above (the rule is in
[Collision](collision.md#2d-grab-points-and-vaulting)). For the edges to be found,
the floor and the wall must share the edge: the same two corners, as they are in one
mesh (boxes, extruded shapes). A floor that only rests against a separate wall object
has no shared edge, and no ledge.

Two custom properties change it for one object of the `COL_` collection:

- `NoGrab`: none of its edges are ledges (a roof's rim the player should not reach,
  a fence that is too thin to stand on). It still blocks the room above others.
- `Ledge`: the open edges of its floors count too, edges with no other face on them:
  a plank or a beam modelled as a single face.

![The Custom Properties panel of an object named Plank, with Ledge ticked](images/blender/properties-ledge.png)
![The Custom Properties panel of an object named Roof, with NoGrab ticked](images/blender/properties-no-grab.png)

*`Ledge` on a plank and `NoGrab` on a roof, as tick boxes (a property of type Boolean).
Both objects are in the `COL_` collection.*

The build prints the count (`ledges: 128 pieces, ...`), and `--report` lists it per file.

### Markers and templates

A **marker** is an object that says "something goes here" and nothing else: an empty
(Add > Empty > Plain Axes) with a name. The game asks for it by that name, so the name
is the contract between the level and the code:

| In Blender | In the game |
|---|---|
| An empty named `Exit` | `scenes.marker(level, "Exit")`: where it is |
| Empties named `Bat`, `Bat.001`, `Bat.002` (Blender numbers copies this way: duplicate with Shift+D) | `scenes.markers(level, "Bat")`: all of them, in the order of their names |
| An empty with a `SpawnPoint` property whose value is the text `north gate` | `scenes.spawn_point(level, "north gate")` |
| An empty with a `SpawnPoint` property of any other value, named `Start` | `scenes.spawn_point(level, "Start")` |

Rules that keep this working:

- Names are compared exactly, capitals included. `markers` matches the **start** of a
  name: `markers(level, "Bat")` also finds an object called `Battery`. End a family's
  name with a dot (`"Bat."`) if that can happen, and name the first one `Bat.000`.
- A name is at most 255 bytes, and unique in its file (Blender sees to that).
- Any object can be a marker, not only an empty: `examples/levels` puts a lantern on
  every `Stone.` of its pond. A marker's rotation and scale arrive too.
- A marker inside another object is given where it ends up in the level, after its
  parents.

A **template** is something made once and used many times from code: an enemy, a
pickup. It is a prop: put it in a collection `PROP_Bat`, at the collection's origin,
and export it like any other prop (`assets/props/PROP_Bat.glb`). The level does not
mention it; the game calls `scenes.spawn_prop("Bat", place, ..)` for each marker.
All copies share the prop's meshes and textures. (When the level itself should say
which prop appears where, with no code, use `PropSpawn` on the empty instead.)
[Levels and loading](levels.md#5-markers-and-templates-from-blender) has the code.

**Triggers.** A trigger is a place that does something when it is walked into. The
rule: one object per trigger, with a `Trigger` property, and the object's size is the
trigger's size.

- An **empty** (Add → Empty → Cube, the display size left at 1 m) is a box reaching
  one metre each way from its middle. Scale the empty to the size you want: what the
  cube-shaped empty shows in the viewport is the trigger.
- A **mesh** object is the box around its mesh, times the object's scale. The mesh is
  not drawn in the game.
- The box does not turn: a rotated object gives the upright box around the turned one.
  Keep triggers square to the world.
- `Trigger` = `sphere` (text) makes a ball instead: its radius is the largest of the
  box's three half sizes.
- `Layers` and `Mask` (whole numbers, 1 if left out) say what it is and what it
  notices; see [Collision and movement](collision.md#3-colliders-and-layers).
- What the trigger *does* is your game's: give it properties of your own (`Opens` =
  `Door`) and read them when the message arrives
  ([Triggers from Blender](collision.md#4-triggers-from-blender)).

Values can be numbers, on/off switches (which arrive as 1 or 0) or text. Names are
spelt exactly, capitals included. A property on a *collection*, *mesh* or *material*
is not carried over: put it on the object.

## Every property and name, in one table

Everything the build and the engine read from a Blender file, in one place. The
sections above and the guides they link to explain each one; this is the list to check
a level against. Names are spelt exactly, capitals included.

**Names.** These are plain names in Blender, not properties.

| Name | Where it goes | What it does | Becomes | Example |
|---|---|---|---|---|
| `LVL_<Name>` | a collection, exported to `assets/levels/` | The part of a level you see | The scene `Scenes::load_level("<Name>", ..)` loads | `LVL_Yard` |
| `COL_<Name>` | a collection, exported to `assets/collision/` | What you collide with in the level of the same name; never drawn. Optional | The level's [`Collision`](reference.md#collision), and its grab points ([`Ledges`](reference.md#ledges)) | `COL_Yard` |
| `PROP_<Name>` | a collection, exported to `assets/props/` | A thing used on its own, any number of times | What `Scenes::load_prop`, `spawn_prop` and a `PropSpawn` property place | `PROP_Lantern` |
| `CH_<Name>` | a collection, exported to `assets/characters/` | A character, with its bones and animations | What `Scenes::load("characters/CH_<Name>.scn", ..)` loads | `CH_Walker` |
| `DEV_<Name>`, or no prefix | a collection | Not exported: notes, references | Nothing | `DEV_Notes` |
| `<name>_LOD1`, `_LOD2` ... `_LOD31` | an object beside the object `<name>`, same parent, same place | A coarser version of `<name>`, shown from further away, with its own material's texture | A level of the [`Lod`](reference.md#lod) on `<name>`, when the game runs `lods_from_names` | `Rock_LOD1` |
| `PROP_<Name>_LOD1`, `_LOD2` ... | a collection, exported to `assets/props/` | A coarser version of the prop `PROP_<Name>`, a file of its own, read only near its distance | A version [`Tiles`](reference.md#tiles) draws by distance | `PROP_Tower_LOD1` |
| a tile's name, by the game's pattern | `LVL_` and `COL_` collections, each tile modelled around its own middle | One square of a world in tiles | A tile [`Tiles`](reference.md#tiles) loads around the player | `LVL_Tile_03x07` |
| `<name>`, `<name>.001`, `<name>.002` | objects, usually empties | A family of markers: places the game asks for by name | `scenes.marker(level, "<name>")`, `scenes.markers(level, "<name>")` | `Bat.001` |
| an NLA track's name | a track in the Nonlinear Animation editor, on every object that takes part | One animation; tracks of the same name on several objects play together | `scenes.animation(scene, "<name>")` | `Walk` |
| a bone's name | a bone of an armature | The bone is an entity with that name | A `Name`, to find for a [`BoneAttachment`](reference.md#boneattachment) or a [`BoneMask`](reference.md#bonemask) | `Hand.R` |
| `<picture>.full.png` | a picture file in `assets/` | The picture keeps all its colours, instead of being reduced to 255 | A `.qoi` file with full colour | `title.full.png` |

**Custom properties of an object** (Object tab → Custom Properties → New). A property
on a collection, a mesh or a material is not carried over.

| Property | Where it goes | Value | Default | What it does | Becomes | Example |
|---|---|---|---|---|---|---|
| `SpawnPoint` | any object of a level, usually an empty | anything; a text names the place | the object's own name is the place's name | Marks where the player starts, or one of several named places | [`SpawnPoint`](reference.md#spawnpoint); found with `scenes.spawn_point(level, "<name>")` | `SpawnPoint` = `north gate` |
| `Rotate` | any object | a number: radians a second | (no turning) | The object turns about its own up axis | [`Rotate`](reference.md#rotate) | `Rotate` = `1.5` |
| `ColliderMarker` | an object of a level | anything | (drawn, not collided with) | The object is part of the level's collision and is not drawn | [`ColliderMarker`](reference.md#collidermarker) | `ColliderMarker` = `1` |
| `PropSpawn` | any object of a level, usually an empty | text: a prop's name without `PROP_` | (nothing appears) | That prop appears there as the object's child | [`PropSpawn`](reference.md#propspawn) | `PropSpawn` = `Lantern` |
| `Trigger` | an empty or a mesh object | anything for a box; the text `sphere` for a ball | (no trigger) | A place that tells the game when something enters or leaves it, as large as the object; not drawn | A [`Collider`](reference.md#collider) with `trigger: true` | `Trigger` = `sphere` |
| `Layers` | an object with `Trigger` | a whole number: bits, 0 to 65535 | 1 | What the trigger is | `Collider::layers` | `Layers` = `2` |
| `Mask` | an object with `Trigger`, or with `Hitbox` | a whole number: bits, 0 to 65535 | 1 (a hit area: every layer) | What the trigger notices; which layers a hit area hits | `Collider::mask`; the `Hitbox`'s filter | `Mask` = `1` |
| `Blend` | a mesh object | the text `add` or `subtract` (capitals do not matter) | (drawn as usual) | The object is added to what is behind it (a glow) or taken away from it (shade) | [`Blend`](reference.md#blend) on its meshes | `Blend` = `add` |
| `ScrollU` | a mesh object with a texture that repeats | a number: widths of the texture a second | 0 | The texture slides across | [`UvScroll`](reference.md#uvscroll) | `ScrollU` = `0.25` |
| `ScrollV` | the same | a number: heights of the texture a second | 0 | The texture slides down | [`UvScroll`](reference.md#uvscroll) | `ScrollV` = `0.1` |
| `NoFog` | a mesh object | anything | (fogged like the rest) | The game's `Fog` leaves the object alone | [`NoFog`](reference.md#nofog) | `NoFog` = on |
| `LodDistance` | an object named `<name>_LOD1` to `_LOD31` | a number: metres | 20, 40, 60, and 20 more for each after | From how far away this version is shown | A distance of the [`Lod`](reference.md#lod) | `LodDistance` = `12.0` |
| `LodHide` | the finest object of a `Lod` (`<name>`), or a `PropSpawn` object in a world of [`Tiles`](tiles.md) | a number: metres | (drawn as far as it is there) | Beyond it, nothing is drawn (and, streamed, no version is in memory) | [`Lod::hide_beyond`](reference.md#lod), or the prop's hiding distance | `LodHide` = `150` |
| `SpawnRadius` | a top-level object of a level streamed by [`Tiles`](tiles.md) | a number: metres | the game's `spawn_radius` (100) | Within it the object is spawned, beyond it despawned | The object's own spawn distance | `SpawnRadius` = `30` |
| `LoadRadius` | a `PropSpawn` object of a level streamed by `Tiles` | a number: metres | the game's `prop_radius`, or `load_radius` | Within it the prop's file is in memory | The prop's own load distance | `LoadRadius` = `200` |
| `PropLodDistances` | a `PropSpawn` object of a level streamed by `Tiles` | text: metres between commas | the game's `prop_lods` or `lod_distances` | Where `PROP_<Name>_LOD1`, `_LOD2` ... take over | The prop's version distances | `PropLodDistances` = `30,70` |
| `Event.<animation>.<name>` | any object of the collection; the armature is the natural place | a number or a Float Array: seconds into the animation | (no events) | The game is told when the animation passes each time | An [`AnimationEvent`](reference.md#animationevent) message; not kept as a property | `Event.Walk.Step` = `[0.25, 0.75]` |
| `NoGrab` | an object of a `COL_` collection | on (any value but 0 or off) | off | None of its edges are grab points | Fewer [`Ledges`](reference.md#ledges) | `NoGrab` = on |
| `Ledge` | an object of a `COL_` collection | on (any value but 0 or off) | off | The open edges of its floors are grab points too | More [`Ledges`](reference.md#ledges) | `Ledge` = on |
| `LodLevels` | a mesh object | a whole number | 0 | How many coarser versions the converter makes | Objects `<name>_LOD1`, ... in the scene file | `LodLevels` = `3` |
| `LodTopTriangles` | a mesh object | a number: a count above 1, a share up to 1.0, 0 for no limit | 2,000 (characters 1,000, levels 4,000) | The triangle budget the object itself is cut to | A simpler mesh | `LodTopTriangles` = `1500` |
| `LodTopTexture` | a mesh object | a whole number: pixels, a power of two; 0 for the converter's largest | 0 | The longest side its texture may keep | A smaller texture | `LodTopTexture` = `128` |
| `LodTriangles` | a mesh object | a number or a Float Array: shares or counts | `[0.25]`, then a quarter of the one before | Each coarser version's triangles | Simpler meshes | `LodTriangles` = `[0.25, 0.08]` |
| `LodTextures` | a mesh object | a number or a Float Array: pixels | half the one before | Each coarser version's texture side | Smaller textures | `LodTextures` = `[128, 64]` |
| `LodColours` | a mesh object | a number or a Float Array: at most 255 | `[255]`, then the same | Each coarser version's number of texture colours | Smaller palettes | `LodColours` = `[255, 64]` |
| `LodDistances` | a mesh object | a number or a Float Array: metres | `[15]`, then twice the one before | From how far each coarser version is shown | The versions' `LodDistance` | `LodDistances` = `[10, 20]` |
| `NoAutoLod` | a mesh object | on or off | off | Nothing automatic for this object | The object as it was exported | `NoAutoLod` = on |
| `Kind` | any object; the root object of a `PROP_` or `CH_` collection for every copy of it | text: the name of a kind the game registered | (a plain object) | The object becomes one of that kind: the game's code for it sets it up, with the object's other properties as its settings. The name `Kind` itself can be changed by the game | What the kind's `setup` inserts, and [`KindOf`](reference.md#kindof); [Kinds](workflow/kinds.md) | `Kind` = `Guard` |
| `Model` | any object, in a game that registers it (`app.property::<Model>("Model")`) | text: a collection's whole name | (nothing appears) | That prop or character is loaded and spawned as the object's child. A kind usually inserts it itself | [`Model`](reference.md#model) | `Model` = `CH_Guard` |
| `Spawner` | any object, usually an empty, in a game that registers it (`app.property::<Spawner>("Spawner")`) | text: the name of a kind | (nothing is made) | Makes objects of that kind there over time; the object's other properties are handed to each one | [`Spawner`](reference.md#spawner); [Spawners and bots](workflow/spawners.md) | `Spawner` = `Guard` |
| `SpawnCount` | an object with `Spawner` | a whole number; 0 for no end | 1 | How many it makes in all | `Spawner::count` | `SpawnCount` = `6` |
| `SpawnEvery` | an object with `Spawner` | a number: seconds | 0 (one a frame) | The pause between two | `Spawner::every` | `SpawnEvery` = `2.0` |
| `SpawnMaxAlive` | an object with `Spawner` | a whole number; 0 for no limit | 0 | How many may be alive at once | `Spawner::max_alive` | `SpawnMaxAlive` = `3` |
| `SpawnScatter` | an object with `Spawner` | a number: metres | 0 (on the spawner) | They appear within this distance | `Spawner::radius` | `SpawnScatter` = `4.0` |
| `SpawnRespawn` | an object with `Spawner` | on or off | off | Whether one that is gone is made again | `Spawner::respawn` | `SpawnRespawn` = on |
| `InstanceOf` | a collection instance | text: the collection's whole name | | Says which collection the instance is a copy of, which the export leaves out. The Blender add-on writes it; the converter then leaves the exported copy of the collection's objects out of the file | Nothing: it is not kept. [Placing copies](workflow/addon-copies.md) | `InstanceOf` = `PROP_Lamp` |
| `DrawCell` | a mesh object | a number: metres; 0 for none | 0 | The converter cuts the mesh into pieces over a grid of this size, so that the draw distance and the edge of the view can leave pieces out one by one. Not for meshes with bones, animated objects or objects with levels of detail | One mesh per piece: the first on the object's entity, the others on children. See [Draw distance](draw-distance.md#4-large-meshes-cut-them-into-pieces) | `DrawCell` = `32` |
| `DrawDistance` | any object, once the game has registered it: `.property::<DrawWithin>("DrawDistance")` | a number: metres; 0 for always | (the game's `DrawDistance`) | How far away the object and what is under it are still drawn | [`DrawWithin`](reference.md#drawwithin) | `DrawDistance` = `400` |
| `DrawRadius` | an object with `DrawDistance` | a number: metres | 0 | The object's size around its origin, taken off the distance measured; for an object without a mesh | `DrawWithin::radius` | `DrawRadius` = `20` |
| `Occluder` | a mesh object that is a box, or nearly (a building's body, a wall), once the game has registered it: `.property::<Occluder>("Occluder")` | on | (hides nothing) | Nothing can be seen through the box of the object's mesh: what stands wholly behind it is not drawn. Not for anything with a hole or see-through parts | [`Occluder`](reference.md#occluder), `Occluder::from_mesh()`. See [Occluders](occluders.md#4-from-blender) | `Occluder` = `1` |
| `OccluderMargin` | an object with `Occluder` | a number: metres | 0 | That much is taken off every side of the box: for a roof, a sign or a balcony that sticks out of the body | `Occluder::margin` | `OccluderMargin` = `2` |
| `OccluderOnly` | an object with `Occluder` | on | off | The object is only there to give the box and is never drawn: a plain box modelled inside a hill, a round tower or a block of houses | `Occluder::only()`: the mesh is taken off the entity | `OccluderOnly` = `1` |
| `Health` | an object with a collider, when the game registers it with `rules::health::properties` (not the engine's: the example library `rules`) | a number: the health when whole | (no health) | Hits wear it down; messages say when it is hurt and when it dies | the library's [`Health`](rules-reference.md#health), with `rules::health::properties(&mut app)` and `HealthPlugin` | `Health` = `30` |
| `Invulnerable` | an object with `Health` (the library's) | a number: seconds | 0 | No hit counts for that long after one that did | `Health::invulnerable` | `Invulnerable` = `0.5` |
| `Team` | an attacker or a target, when the game registers it with `rules::team::properties` (the example library `rules`) | a whole number, 0 to 255 | (no team) | The same team does not hit itself | the library's [`Team`](rules-reference.md#team), with `rules::team::properties(&mut app)` | `Team` = `1` |
| `Hitbox` | an empty under a blade or a bone, when the game registers it | a number: the radius in metres | (no hit area) | A hit area from the empty along its −z (Blender's +Y), switched off until a window or the game switches it on | [`Hitbox`](reference.md#hitbox), with `.property::<Hitbox>("Hitbox")` | `Hitbox` = `0.08` |
| `HitLength` | an object with `Hitbox` | a number: metres | 0 (a ball) | How long the hit area is | The capsule's far end | `HitLength` = `1.2` |
| `Damage` | an object with `Hitbox` | a number | 1 | How much health each hit takes | `Damage::amount` | `Damage` = `10` |
| `DamageKind` | an object with `Hitbox` | a whole number, 0 to 255 | 0 | Which kind of damage: 0 physical, 1 fire, 4 and up the game's own | `Damage::kind` | `DamageKind` = `1` |
| `Knock` | an object with `Hitbox` | a number: metres a second | 0 | How hard a hit pushes: for the game to apply | `Damage::knock` | `Knock` = `3` |
| `HitHalf` | an object with `Hitbox` | three numbers: metres each way | (a capsule) | The hit area is a box round the empty instead; the radius and `HitLength` are then not used | `HitShape::Box` | `HitHalf` = `0.5, 1, 0.25` |
| `HitOwner` | an object with `Hitbox`, when the game registers `Hitbox` with `.property_in_scene::<Hitbox>("Hitbox")` | another object (its name) | (its own entity attacks) | The character the hit area attacks for; it is never hit by it, and its `HitGate` (the library's `Team`) is the one asked | `Hitbox::owner` | `HitOwner` = `Guard` |
| `HitboxWindow` | an object with `Hitbox`, when the game registers it | on, or text: the animation event that switches the hit area on | `hit_on` | The hit area is on only between two animation events | [`HitboxWindow`](reference.md#hitboxwindow), with `.property::<HitboxWindow>("HitboxWindow")` | `HitboxWindow` = on |
| `HitboxWindowOff` | an object with `HitboxWindow` | text: the animation event that switches the hit area off | `hit_off` | Names the other event | `HitboxWindow::off` | `HitboxWindowOff` = `cut_end` |
| `HitboxFrom`, `HitboxTo` | an object with `HitboxWindow` | numbers: seconds after the attack starts | 0, 0 (the events are used) | With `HitboxTo` after `HitboxFrom` the window is timed: on for that stretch after each `HitboxWindow::start`, whatever the animation says | `HitboxWindow::time` | `HitboxTo` = `0.3` |
| `KnockOnHit` | an object with a collider, when the game registers it with `rules::knock::properties` (the example library `rules`) | a number: how much of each hit's knock pushes it | (not pushed) | Hits push the object, and it slows to rest | the library's [`KnockOnHit`](rules-reference.md#knockonhit), with `rules::knock::properties(&mut app)` and `KnockPlugin` | `KnockOnHit` = `1.0` |
| `KnockDrag` | an object with `KnockOnHit` (the library's) | a number: the share of its speed lost a second | 8 | How soon the push dies away | `KnockOnHit::drag` | `KnockDrag` = `4` |
| `HitKind` | an object with `KnockOnHit` (the library's) | a whole number, 0 to 255 | (every kind) | Only hits of that kind of damage count | `HitWhen::kind` | `HitKind` = `1` |
| `MinDamage` | an object with `KnockOnHit` (the library's) | a number | 0 | Only hits of at least that much damage count | `HitWhen::min_damage` | `MinDamage` = `5` |
| `DespawnOnDeath` | an object with `Health`, when the game registers it with `rules::death::despawn_properties` (the example library `rules`) | a number: seconds | (stays) | The object is removed that long after it died | the library's [`DespawnOnDeath`](rules-reference.md#despawnondeath), with `rules::death::despawn_properties(&mut app)` and `DespawnOnDeathPlugin` | `DespawnOnDeath` = `0.5` |
| `BlastOnDeath` | an object with `Health`, when the game registers it with `rules::blast::properties` (the example library `rules`) | a number: the radius in metres | (does not burst) | It bursts when it dies: everything in reach is hurt by its distance | the library's [`BlastOnDeath`](rules-reference.md#blastondeath), with `rules::blast::properties(&mut app)` and `BlastOnDeathPlugin` | `BlastOnDeath` = `2.5` |
| `BlastOnHit` | an object with `Hitbox`, when the game registers it | a number: the radius in metres | (no blast) | Each hit of the hit area sets a blast off at the point of contact | [`BlastOnHit`](reference.md#blastonhit), with `.property::<BlastOnHit>("BlastOnHit")` | `BlastOnHit` = `2.5` |
| `Blast` | an empty, when the game registers it | a number: the radius in metres | (no blast) | A blast at the object from the moment it is spawned: with `BlastEvery`, an area that goes on hurting | [`Blast`](reference.md#blast), with `.property::<Blast>("Blast")` | `Blast` = `1.6` |
| `BlastDamage` | an object with `Blast` or `BlastOnHit`, or the library's `BlastOnDeath` | a number | 1 | The damage at the middle | `Blast::damage.amount` | `BlastDamage` = `30` |
| `BlastKind` | the same | a whole number, 0 to 255 | 0 | Which kind of damage: 0 physical, 1 fire, 4 and up the game's own | `Blast::damage.kind` | `BlastKind` = `1` |
| `BlastKnock` | the same | a number: metres a second | 0 | The push at the middle, away from it | `Blast::damage.knock` | `BlastKnock` = `4` |
| `BlastInner` | the same | a number: metres | 0 | Within this the damage is whole | `Blast::inner` | `BlastInner` = `1` |
| `BlastEdge` | the same | a number, 0 to 1 | 0 | The share of the damage left at the edge | `Blast::edge` | `BlastEdge` = `0.25` |
| `BlastFalloff` | the same | text: `none`, `linear` or `smooth` | `linear` | How the damage goes down from the inner radius to the edge | `Blast::falloff` | `BlastFalloff` = `smooth` |
| `BlastMask` | the same | a whole number: collider layers | (every layer) | Which colliders it hits | `Blast::filter` | `BlastMask` = `6` |
| `BlastWalls` | the same | on or off | off | The level's walls shelter from it | `Blast::walls` | `BlastWalls` = on |
| `BlastSpareHit` | an object with `BlastOnHit` | on or off | off | The one the blade hit is left out of the blast | `BlastOnHit::spare_hit` | `BlastSpareHit` = on |
| `BlastEvery` | an object with `Blast` | a number: seconds | 0 (once) | It is applied again every so often | `Blast::every` | `BlastEvery` = `0.5` |
| `BlastLife` | an object with `Blast` and `BlastEvery` | a number: seconds | (without end) | For how long it goes on | `Blast::life` | `BlastLife` = `2` |
| `Resistance` | an object with `Health`, when the game registers it with `rules::resist::properties` (the example library `rules`) | a number: the share taken, 1 as it comes, 0 none | (takes everything) | It takes that share of one kind of damage | the library's [`Resistance`](rules-reference.md#resistance), with `rules::resist::properties(&mut app)` and `ResistancePlugin` | `Resistance` = `0.5` |
| `ResistanceKind` | an object with `Resistance` (the library's) | a whole number, 0 to 7 | 1 (fire) | Which kind of damage | the kind in `Resistance::taking` | `ResistanceKind` = `1` |
| `ComeBack` | an object with `Health`, when the game registers it with `rules::revive::properties` (the example library `rules`) | a number: seconds | (stays dead) | That long after it died it is whole again | the library's [`ComeBack`](rules-reference.md#comeback), with `rules::revive::properties(&mut app)` and `ComeBackPlugin` | `ComeBack` = `1.5` |
| `ComeBackAt` | an object with `ComeBack` (the library's) | another object (its name) | (where it fell) | The object at whose place it stands up | `ComeBack::at` | `ComeBackAt` = `Gate` |
| `HealOnTouch` | an object with a trigger collider, when the game registers it with `rules::pickup::properties` (the example library `rules`) | a number: the health given | (heals nobody) | The first hurt thing with a `Health` that touches it is healed, and it is gone | the library's [`HealOnTouch`](rules-reference.md#healontouch), with `rules::pickup::properties(&mut app)` and `HealOnTouchPlugin` | `HealOnTouch` = `2` |
| `Hurtbox` | an object with a collider that is a part of something else, when the game registers it | another object (its name): the owner | (the object itself is hit) | A hit on this collider is a hit on the owner: a head, a shield | [`Hurtbox`](reference.md#hurtbox), with `.property_in_scene::<Hurtbox>("Hurtbox")` | `Hurtbox` = `Guard` |
| `HurtScale` | an object with `Hurtbox`, when the game registers it with `rules::part::properties` (the example library `rules`) | a number | 1 | What the damage of a hit on this part is multiplied by | the library's [`HurtScale`](rules-reference.md#hurtscale), with `rules::part::properties(&mut app)` and `HurtScalePlugin` | `HurtScale` = `2` |
| `SoundOnHit`, `SoundOnDeath`, `SoundOnEnter` | an object with a collider (with `Health` for the death), when the game registers each (`SoundOnDeath` is the example library `rules`'s: `rules::death::sound_properties`) | a sound file of the game's assets, without `.wav` | (no sound) | The sound is played at every hit on the object, when it dies, each time something begins to overlap its collider | [`SoundOnHit`](reference.md#soundonhit) and [`SoundOnEnter`](reference.md#soundonenter), with `.property_in_scene::<SoundOnHit>("SoundOnHit")` and so on; the library's [`SoundOnDeath`](rules-reference.md#soundondeath), with `rules::death::sound_properties(&mut app)` and `SoundOnDeathPlugin` | `SoundOnHit` = `sounds/clang` |
| `SoundOnEvent`, `SoundEvent` | an animated object, when the game registers `SoundOnEvent` | a sound file; text: the animation event | (no sound); without `SoundEvent`, none | The sound is played at that animation event: a footstep | [`SoundOnEvent`](reference.md#soundonevent), with `.property_in_scene::<SoundOnEvent>("SoundOnEvent")` | `SoundOnEvent` = `sounds/step`, `SoundEvent` = `step` |
| `HitSoundVolume`, `DeathSoundVolume`, `EventSoundVolume`, `EnterSoundVolume` | an object with the sound of that name | a whole number, 0 to 255 | 255 | How loud that sound is | `Cue::volume` | `HitSoundVolume` = `128` |
| `BurstOnHit`, `BurstOnDeath` | an object with a collider (with `Health` for the death), when the game registers each (`BurstOnDeath` is the example library `rules`'s: `rules::death::burst_properties`) | another object (its name): the one with the particle emitter | (no burst) | The emitter throws a burst where the object was hit, or where it stood when it died | [`BurstOnHit`](reference.md#burstonhit), with `.property_in_scene::<BurstOnHit>("BurstOnHit")`; the library's [`BurstOnDeath`](rules-reference.md#burstondeath), with `rules::death::burst_properties(&mut app)` and `BurstOnDeathPlugin` | `BurstOnHit` = `Sparks` |
| `BurstOnEvent`, `BurstEvent` | an animated object, when the game registers `BurstOnEvent` | the emitter's object; text: the animation event | (no burst); without `BurstEvent`, none | The emitter throws a burst at that animation event: dust at a landing | [`BurstOnEvent`](reference.md#burstonevent), with `.property_in_scene::<BurstOnEvent>("BurstOnEvent")` | `BurstOnEvent` = `Dust`, `BurstEvent` = `land` |
| `HitBurstCount`, `DeathBurstCount`, `EventBurstCount` | an object with the burst of that name | a whole number | 8 | How many particles each burst has | `BurstOnHit::count` and the others | `HitBurstCount` = `12` |
| `FlashOnHit` | an object with a collider, when the game registers it | a colour (three numbers, 0 to 1) | (no flash) | Every mesh of the object and of what is under it turns that colour for a moment at each hit on the object | [`FlashOnHit`](reference.md#flashonhit), with `.property_in_scene::<FlashOnHit>("FlashOnHit")` | `FlashOnHit` = `1, 0, 0` |
| `FlashSeconds` | an object with `FlashOnHit` | a number: seconds | 0.1 | How long a flash lasts | `FlashOnHit::seconds` | `FlashSeconds` = `0.25` |
| `DespawnWhenFinished` | an object with a particle emitter (or a sound, a sprite animation, a delay), when the game registers it | on | (stays) | The object is removed once what it has is over | [`DespawnWhenFinished`](reference.md#despawnwhenfinished), with `.property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished")` | `DespawnWhenFinished` = on |
| `Character` | an empty where a character stands, when the game registers it | anything | (no character) | A character the game or the engine walks on the level | [`Character`](reference.md#character), with `.property::<Character>("Character")` | `Character` = on |
| `Radius`, `Height`, `Step`, `Jump` | an object with `Character` | numbers: metres, and metres a second for `Jump` | 0.35, 1.7, 0.3, 7.5 | The character's half width, its height, the ledge it steps onto, how fast a jump starts | Fields of the `Character` | `Height` = `1.2` |
| `MoveIntent` | the same empty, when the game registers it | anything | (not walked by the engine) | The engine walks the character by what the component says it wants | [`MoveIntent`](reference.md#moveintent), with `.property::<MoveIntent>("MoveIntent")` | `MoveIntent` = on |
| `WalkSpeed`, `RunSpeed`, `CrouchSpeed` | an object with `MoveIntent` | numbers: metres a second | 4, 6.5, 2.5 | How fast it walks, runs and moves crouched | Fields of the `MoveIntent` | `RunSpeed` = `8` |
| `FaceMovement` | an object with `MoveIntent`, when the game registers it | on, or a number: radians a second | (does not turn); on: 10 | The character turns the way it goes | [`FaceMovement`](reference.md#facemovement), with `.property::<FaceMovement>("FaceMovement")` | `FaceMovement` = `6` |
| `Momentum` | an object with `MoveIntent`, when the game registers it | on; with `Acceleration`, `Deceleration` (metres a second each second) and `AirControl` (a share) beside it | (full speed at once); on: 20, 30, 1 | The character gains and loses its speed at a rate | [`Momentum`](reference.md#momentum), with `.property::<Momentum>("Momentum")` | `Momentum` = on, `Acceleration` = `8` |
| `Player` | an object a controller drives, when the game registers it | 1 or 2 | (no controller) | The controller in that port fills the object's `ActionState` | [`PlayerInput`](reference.md#playerinput), with `.property::<PlayerInput>("Player")` | `Player` = `1` |
| `MoveRelativeTo` | an object with `MoveIntent`, when the game registers it | another object (its name): a camera, mostly | (the world's axes) | "Forwards" on the stick is away from that object | [`MoveRelativeTo`](reference.md#moverelativeto), with `.property_in_scene::<MoveRelativeTo>("MoveRelativeTo")` | `MoveRelativeTo` = `Camera` |
| `WalkOn` | an object of a level, when the game registers it | on | (the level in play) | The object walks on, and looks through, the level it is placed in, whatever level is in play | [`WalkOn`](reference.md#walkon), with `.property_in_scene::<WalkOn>("WalkOn")` | `WalkOn` = on |
| `LineOfSight` | an object that looks, when the game registers it | a whole number: the collider layers to look for | (sees nothing) | The object sees anything on those layers in front of it; its `Seen` holds the answer | [`LineOfSight`](reference.md#lineofsight), with `.property::<LineOfSight>("LineOfSight")` | `LineOfSight` = `2` |
| `Range`, `Cone`, `EyeHeight` | an object with `LineOfSight` | numbers: metres, degrees to each side of straight ahead, metres | 20, 60, 1.6 | How far it sees, how wide (180 is all round), how high its eye is | Fields of the `LineOfSight` | `Cone` = `90` |
| `Memory`, `Every`, `Blockers` | an object with `LineOfSight` | numbers: seconds, frames, a layer mask | 0, 1, 0 | How long it remembers, how often it looks, which colliders block the view as walls do | Fields of the `LineOfSight` | `Every` = `4` |
| `LookFor` | an object that looks, when the game registers it | another object (its name) | (sees nothing) | The object looks for that one object, instead of `LineOfSight`'s layers; the same `Range`, `Cone`, `EyeHeight`, `Memory`, `Every`, `Blockers` beside it | [`LineOfSight::of`](reference.md#lineofsight), with `.property_in_scene::<LineOfSight>("LookFor")` | `LookFor` = `Door` |
| `GroundProbe` | any object, when the game registers it | a number: metres | (no probe) | The ground under the object is looked for that far down and kept in its `Ground` | [`GroundProbe`](reference.md#groundprobe), with `.property::<GroundProbe>("GroundProbe")` | `GroundProbe` = `5` |
| `Lift` | an object with `GroundProbe` | a number: metres | 0.5 | How far above the object the line down starts | `GroundProbe::lift` | `Lift` = `0.25` |
| `Follow` | any object, when the game registers it | another object (its name) | (stays) | The object trails that one on a spring, keeping the offset the two have in Blender | [`SpringFollow`](reference.md#springfollow), with `.property_in_scene::<SpringFollow>("Follow")` | `Follow` = `Hand` |
| `Stiffness`, `Damping` | an object with `Follow` | numbers | 8, 1 | How hard the spring pulls; 1 settles without swinging, less swings | Fields of the `SpringFollow` | `Damping` = `0.4` |
| `Follow2d`, `FollowSpeed` | a 2D camera, when the game registers `Follow2d` | another object (its name); a number: pixels a second | (stays); any speed | The camera keeps that object in the middle of the screen | [`Follow2d`](reference.md#follow2d), with `.property_in_scene::<Follow2d>("Follow2d")` | `Follow2d` = `Hero` |
| `FollowCamera` | the level's camera, when the game registers it | another object (its name) | (stays) | The camera follows that object from behind and above | [`FollowCamera`](reference.md#followcamera), with `.property_in_scene::<FollowCamera>("FollowCamera")` | `FollowCamera` = `Hero` |
| `CameraDistance`, `CameraHeight` | an object with `FollowCamera` | numbers: metres | 7, 3.5 | How far from the object along the ground, and how far above its origin | `FollowCamera::at` | `CameraDistance` = `9` |
| `Rope` | any object, when the game registers it | a number: metres; on alone is 3 | (no rope) | A rope hangs from the object | [`Rope`](reference.md#rope), with `.property::<Rope>("Rope")` ([Ropes](rope.md#a-rope-made-in-blender)) | `Rope` = `3.5` |
| `RopeSegments`, `RopeCollide`, `RopeRadius` | an object with `Rope` | a whole number, 1 to 31; on; a number: metres | 12, off, 0.04 | How many pieces it is made of, whether the level stops it, how thick it is for that | Fields of the `Rope` | `RopeCollide` = on |
| `LevelExit` | an object with `Trigger`, when the game registers it | text: a level's name | (no door) | A door to that level for whoever has a `Traveller` | [`LevelExit`](reference.md#levelexit), with `.property::<LevelExit>("LevelExit")` | `LevelExit` = `Cellar` |
| `SpawnAt` | an object with `LevelExit` | text: a spawn point's name | the level's first spawn point | Where whoever took the door is put in the new level | `LevelExit::at` | `SpawnAt` = `stairs` |
| `AimTarget` | anything that may be aimed at, when the game registers it | on, or a number: the priority | (not a target) | Aim assist helps onto the object; a higher priority wins inside the cone | [`AimTarget`](reference.md#aimtarget), with `.property::<AimTarget>("AimTarget")` | `AimTarget` = `2` |
| `AimHeight` | an object with `AimTarget` | a number: metres | 0 | How far above the object's origin the point aimed at is | `AimTarget::offset` | `AimHeight` = `1.6` |
| any other name | any object | a number, an on/off switch or text; a list of numbers (a colour, a vector) arrives as text, the numbers with spaces between; a pointer to another object arrives as that object's name | | Your game's own meaning | An entry of the entity's [`Properties`](reference.md#properties): `properties.number("Health")`, `properties.text("Opens")` | `Opens` = `Door` |

Rules for all of them:

- A value is a number, an on/off switch (which arrives as 1 or 0) or text. A list of
  numbers (Blender's Float Array: a colour, a vector) arrives as text, the numbers
  with spaces between: `1 0.5 0.25`. Three numbers that the game's list knows as a
  vector or a direction are turned from Blender's axes (z up) to the game's (y up) on
  the way ([Vector fields](workflow/field-vector.md)). A property that points at
  another object arrives as that object's name. `Event.…` and the `Lod…` settings are lists read by
  the converter. [Fields and their types](workflow/fields.md) has what each type is
  stored as.
- If the game has a list of its properties (`assets/properties.json`, written by the
  build of a game that registers kinds or properties), every property is checked
  against it: [Checks](workflow/validation.md).
- A switch is off when it is not there, not ticked, 0, or one of the words `off`, `no`,
  `false`; anything else is on. One rule for all of them:
  [Switches: on and off](#switches-on-and-off).
- An object keeps at most 255 properties, and a name is at most 255 bytes.
- The eight `Lod…` settings, `NoAutoLod` and `DrawCell` are for the converter and are
  not in the game's `Properties`. They can also be set for a whole game or a kind of
  model in `assets/lod.toml`: see [Automatic levels of detail](lod.md#where-settings-go)
  and [Draw distance](draw-distance.md#4-large-meshes-cut-them-into-pieces).
- The exporter must have **Include → Custom Properties** on, or none of this arrives.

## What carries over

| In Blender | On the PS2 |
|---|---|
| Objects, names, parenting | One entity per object with a `Name`, a `Transform` and its parent |
| Mesh, smooth and flat shading, sharp edges | A `Mesh3d`; shading follows the exported normals |
| Several materials on one mesh | One `Mesh3d` per material (the extra ones as children) |
| Principled BSDF base colour, image texture | `Mesh3d::color`, `Mesh3d::texture` (repeating as in Blender) |
| Vertex colours (colour attribute) | Multiplied into the colour |
| A material made with an Emission shader | Baked: shown exactly as painted, no light on it (`Mesh3d::unlit`); see [Baked light](#baked-light) |
| Alpha clipped by nodes / render method "Blended" | `AlphaMode::Cutout` / `AlphaMode::Blend` |
| Custom property `Blend` = `add` or `subtract` on the object | `Blend::Add` / `Blend::Subtract` on its meshes; see [Glows](#glows) |
| Backface culling off | `Mesh3d::double_sided` |
| Camera (perspective) | `Camera3d` |
| Sun lights, with colour and strength | A `Sun` each (used once the game has an `Ambient`); the first also sets the white `Light`'s direction. See [Coloured lights](#coloured-lights) |
| Object animation (location, rotation, scale keys) | Animations played by `AnimationPlayer` |
| Armature (bones), with its actions | A `Skin` on the mesh; bones are entities the animation moves |
| Custom properties on objects | `Properties`, and the components above |

Not carried over: shape keys, modifiers other than Armature unless you apply them,
roughness, metal, normal maps, point and spot lights (a point light arrives as
an object, but only a sun lights anything), orthographic cameras, the world background.

## Materials

Colours look as they do in Blender's colour picker: pick a colour by its hex value or by
eye and that is what the TV shows. (Blender stores colours as amounts of light; the
converter encodes them for a screen.)

| For | Set up the material like this | Example |
|---|---|---|
| A plain colour | Principled BSDF, **Base Color** | most things |
| A texture | **Image Texture** → Base Color. Pack the image into the .blend (File → External Data → Pack Resources) | `PROP_Crate` in `gallery` |
| Vertex colours | **Color Attribute** node → Base Color (or multiplied with a colour by a Mix node set to Multiply) | `PROP_Toadstool` in `gallery`, the lawn in `scene` |
| A cut-out (leaves, fences) | The texture's **Alpha** → Math (**Less Than** 0.5) → Math (**Subtract**: 1 − that) → the BSDF's **Alpha**. Switch **Backface Culling** off in the material's Settings if it should be seen from behind | `PROP_Fern` in `gallery`, the fence in `scene` |
| See-through (glass, water) | BSDF **Alpha** below 1, and Settings → **Render Method**: Blended | `Glass` in `gallery`, the pond in `scene` |

A PS2 texture has sides that are powers of two. Other sizes are resized by the
converter (to at most 256 a side unless you pass `--max-size=512` to
`tools/gltf2scene.py` yourself) and reduced to 256 colours. Small textures with few
colours look best; the examples use 32x32 and 64x64.

Roughness, metallic and normal maps have nothing to act on: the console lights each
corner of a triangle once.

## Baked light

The best-looking light on a PS2 is the light that was worked out before the game runs.
Paint it, or bake it, into the level's **vertex colours** in Blender, and the console
shows it as it is: soft shadows, pools of lamp light, dark corners, in any colours, at
no cost per frame. This is how the console's own games lit their worlds.

The rule is one node: **give the material an Emission shader instead of the Principled
BSDF.**

| For | Set up the material like this |
|---|---|
| Painted or baked colours | **Color Attribute** → **Emission** (Color) → Material Output |
| The same over a texture | **Image Texture** and **Color Attribute** into a **Mix** node (Color, Multiply, Factor 1) → **Emission** → Material Output |
| A thing that glows in one colour (a lamp, a sign) | **Emission** with that colour |

An Emission material looks the same in Blender's viewport as it will on the TV, whatever
lights the scene has: what you see is what is exported. (Leave the Emission's Strength
at 1.) Plugging the colour straight into the Material Output's Surface, with no shader
at all, does the same.

To get colours onto the corners: paint them (Vertex Paint mode), or light the scene
with any lights you like and bake: Render Properties → Cycles → Bake, Bake Type
**Diffuse** or **Combined**, Output → Target **Active Color Attribute**. Light is stored
per corner and blended across each triangle, so it is as fine as the mesh: cut a floor
into tiles of a metre or two where a shadow or a pool of light should show.

Without the Emission shader (Color Attribute → Principled BSDF Base Color) the colours
are still used, but the game's lights shine on top of them. That is right for a painted
character or prop, and wrong for a level whose colours already are its light.

`examples/dusk` is a level made this way (`art/Yard.blend`).

## Glows

A flame, a lamp's halo or a beam of light does not cover what is behind it: its light
is added to it. Blender has no material setting that says so and survives the export,
so the rule is one custom property on the **object**:

> **`Blend`** = **`add`** (Object properties → Custom Properties → New; click the gear,
> name it `Blend`, set its type to **String** and its value to `add`).

Every mesh of that object is then added to what is behind it
([`Blend::Add`](reference.md#blend)). `subtract` takes it away instead, for dark smoke
or a patch of shade. Three things go with it:

- Give the object's material an **Emission** shader (see [Baked light](#baked-light)),
  so that it shows its own colour whatever the game's lights do.
- Black adds nothing, so a glow needs no alpha: paint or texture it bright in the
  middle and black at the rim. Its base colour's alpha (or the texture's) still scales
  how much is added.
- The object is see-through to the engine whatever the material's render method says:
  drawn after the solid things, hidden by what is in front of it, and hiding nothing.
  Several materials on the object all glow; split the object if only a part should.

Blender's viewport shows such an object as an ordinary solid one: what it will look
like is seen in the game (`./x pc <game> --run`). This rule is checked by a unit test
of the scene reader, not yet by an exported `.blend`, and blending by adding has not
been run on a console yet (see
[Effects](effects.md#glow-additive-and-subtractive-blending)).

## Coloured lights

What moves through a baked level (the player, a ball, a door) cannot be baked: it is lit
while the game runs. Place up to three **Sun** lights in the level, give each a colour
and a strength (1.0 is full brightness), and switch coloured lighting on in the game
with one line that also says what light comes from all around, from the sky above and
back from the ground below:

```rust
app.insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)));
```

Pick the suns to match the baked light: a strong one where the level's main light comes
from, a weaker one of another colour from the other side, and things will look as if
they belong. Without that line the game keeps its one white light, which takes only its
direction from the first sun. (The exporter's Data → Lighting → Lighting Mode can be
Standard or Unitless: the converter reads either.)

A `BlobShadow` on the moving things (see the [reference](reference.md#blobshadow))
finishes the picture: it lies on the level's `COL_` floor. Blender's world background is
not exported; give the game a [`Sky`](reference.md#sky) in the colours of yours.

## Animations

With **Animation mode: NLA Tracks**, every NLA track name becomes one animation, and
tracks with the same name on several objects are played together as that one animation.
That is how a character made of separate parts walks: each part has its own action, all
pushed onto tracks called `Walk`.

To make one:

1. Animate the object (or the armature) as usual: this creates an action.
2. In the **Dope Sheet → Action Editor** press **Push Down**: the action becomes a strip
   on a new NLA track.
3. In the **Nonlinear Animation** editor, double-click the track's name and give it the
   animation's name (`Walk`). Do the same for every object that takes part.

![Blender's Nonlinear Animation editor: the objects Body, Leg.L and Leg.R each have two tracks, named Walk and Idle, with one strip each](images/blender/nla-tracks.png)

*A character of three parts in the Nonlinear Animation editor. Each part has a track
called `Walk` and one called `Idle`: the game gets two animations, each moving all
three parts.*

In the game the entity a scene was spawned on (or under) has an `AnimationPlayer`:

```rust
fn start(scenes: Res<Scenes>, mut players: Query<&mut AnimationPlayer, With<Player>>) {
    for mut player in &mut players {
        if let Some(walk) = scenes.animation(player.scene(), "Walk") {
            player.play(walk);     // from the start, repeating
        }
    }
}
```

Good to know:

- Time is in seconds: frames divided by the scene's frame rate (24 in the examples).
- Location, rotation and scale keys are carried over, sampled by the exporter; Bézier
  curves arrive as straight pieces between samples.
- Starting an animation returns the objects it does not move to their rest pose.
  Blender leaves channels that never change out of an export, so an "Idle" need not key
  the arms for them to come down after a "Walk".
- One player plays one animation at a time. For two at once on different objects see
  `AnimationPlayer::clone_for_another_animation` in the [Reference](reference.md#animationplayer);
  for two mixed on the same objects (a cross-fade from walk to run) see
  [`AnimationBlend`](reference.md#animationblend).

### Animation events

An event is a named moment in an animation that the game is told about: the frame a
foot lands, for the footstep sound. Write it as a custom property on an object of the
collection; the armature is the natural place:

| Property | Value | Means |
|---|---|---|
| `Event.Walk.Step` | a list of floats: `[0.25, 0.75]` | "Step" 0.25 s and 0.75 s into the animation "Walk" |
| `Event.Attack.Hit` | a float: `0.4` | "Hit" 0.4 s into "Attack" |

![The Custom Properties panel of an object named Body, with Event.Walk.Step holding the two numbers 0.250 and 0.750](images/blender/properties-event.png)

*Two "Step" events in the animation "Walk", as a property of type Float Array.*

The name is `Event.`, the animation's name (the NLA track's), a dot, the event's name.
Times are in seconds: the frame divided by the scene's frame rate. For a list, make the
property a float array (in the property's settings, Type **Float Array**). The build
says how many events a file has, and warns about one that names an animation the file
does not have. In the game: [`AnimationEvents`](reference.md#animationevents).

Why not pose markers, which is what Blender has for this: its glTF exporter does not
write them (tried with Blender 5.1). Custom properties on an *action* are written only
in the exporter's "Actions" mode, not in the "NLA Tracks" mode this page uses; where
they are written (a file from another tool with `extras` on an animation), each
number or list of numbers there is an event of that name.

## Level of detail

A coarser version of an object is another object in the same collection with the same
name and `_LOD1`, `_LOD2`, `_LOD3` and so on (as many as you like) after it:

| Object | Custom property | Shown |
|---|---|---|
| `Rock` | | up close |
| `Rock_LOD1` | `LodDistance` = 12.0 | from 12 m |
| `Rock_LOD2` | `LodDistance` = 24.0 | from 24 m |

![The Custom Properties panel of an object named Rock_LOD1, with LodDistance 12.000](images/blender/properties-lod.png)

*The first coarser version of `Rock`, with the distance it is shown from.*

Without a `LodDistance` the distances are 20, 40, 60 metres and 20 more for each after.
A `LodHide` property on the finest (`Rock`) hides it beyond that many metres. The file format is
unchanged: the `_LOD` objects are ordinary objects, and a game that does not ask for
this draws all of them. A game asks with one line,
`app.add_systems(Update, bevy_ps2::lods_from_names)`; see
[More for models](models.md#2-level-of-detail).

- Put the coarser objects at the same place as the fine one, with the same parent.
- One material per object. A coarser one may use a material with a smaller texture
  of its own; colour and the other settings are the fine object's.
- A Decimate modifier on a copy is a quick way to make one (the exporter applies
  modifiers). Halving the triangles each step is too little to matter: a quarter is a
  good step.
- Not for boned meshes.

You need not make them at all: the converter makes them from a high-detail model, and
cuts that model down to the console's budget first, by settings you choose for the
game, a kind of model or one object (custom properties `LodLevels`, `LodTriangles`,
`LodTextures`, `LodDistances`, `NoAutoLod` and others). Versions made by hand always
win over automatic ones. See [Automatic levels of detail](lod.md).

## A world in tiles

A world streamed in tiles ([Large worlds](tiles.md)) is many levels, one per square:

- **One `.blend` per tile** (or one per row, with a collection per tile), each tile
  exported as `levels/LVL_<name>.glb` and `collision/COL_<name>.glb`, named by the
  game's pattern: with `Tiles::new("Tile_{x:02}x{y:02}", 512.0)`, tile (3, 7) is
  `LVL_Tile_03x07` and `COL_Tile_03x07`.
- **Model each tile around its own middle.** Tile (0, 0)'s middle is the world's
  origin; tile (3, 7)'s is at x = 3 × 512, z = 7 × 512 in the world, but in its file it
  is at the origin. In one big `.blend`, move a tile's collection to the origin before
  exporting it (or export with a parent empty at the tile's middle and its inverse
  applied).
- **Make the edges meet.** The ground of two tiles must have the same heights where
  they meet: build the ground in one piece, then cut it along the tile lines (Knife
  Project or a grid of Bisect), so both sides share the cut's vertices. A gap of a
  centimetre is enough for a character to trip.
- **Top-level objects are what is spawned.** Each top-level object (with its children)
  is spawned and despawned by distance on its own: split a tile's ground into a few
  pieces, and put each house or tree group under one empty.
- **Props in versions** are collections of their own exported to `props/`:
  `PROP_Tower` (finest), `PROP_Tower_LOD1`, `PROP_Tower_LOD2` ... Place them with an
  empty that has `PropSpawn` = `Tower`; on that empty, `PropLodDistances` = `"20,45,90"`,
  `LodHide`, `LoadRadius` and `SpawnRadius` set its own numbers.
- **Missing tiles are the sea**: export only the tiles that have something in them.

## Bones

A mesh with an armature arrives with it: the bones become entities (named as in
Blender) that animations move, and the mesh gets a `Skin`, which bends it once a frame.
Set it up the ordinary way:

1. Add an **Armature** and edit its bones.
2. Parent the mesh to the armature (**Ctrl+P → With Automatic Weights**, or with empty
   groups and paint them yourself): the mesh gets an **Armature** modifier and one
   vertex group per bone.
3. Animate the bones in Pose Mode and push each action down to an NLA track on the
   **armature** object, named as the animation.

What to keep in mind:

- **Two bones per corner.** Blender allows four; the converter keeps the two strongest
  and scales them to add up to one. Paint weights so that no corner needs more. (What
  four would take is in [More for models](models.md#3-mixing-two-animations).)
- **Hanging something on a bone** (a sword in a hand) is done in the game by the bone's
  name: [`BoneAttachment`](reference.md#boneattachment).
- **Bending costs CPU time**, once per position of the mesh per frame, so keep a boned
  mesh to a few hundred triangles. `CH_Lumen` in `examples/puppet` is 200 triangles on
  5 bones; the flag in `examples/scene` 24 triangles on 4.
- A bent mesh is always shaded smoothly.
- A character made of **separate rigid parts**, each animated as an object, costs no
  bending at all: `CH_Walker` in `examples/scene` is built that way.
- At most 256 bones in an armature and 255 armatures in a file.

## Budgets: what a PS2 can take

The PC and web builds enforce the memory limits below, so a scene that loads there
loads on the console. They cannot tell you whether it is fast enough: only a console
can ([Performance](performance.md)).

| What | Budget | Why |
|---|---|---|
| Triangles on screen | Measured so far: Pebble Rally, about 1,060 triangles in 105 meshes, takes 6.4 ms of a 20 ms frame with everything included. Start from there | the frame budget |
| Meshes | Fewer, larger ones are cheaper than many small ones: each mesh has a fixed cost | per-mesh set-up on the main CPU |
| Corners per mesh | 65,535 | 16-bit indices |
| Texture size | 256x256 at most by default | video memory |
| All textures together | about 0.9 MB in a 3D game (1.5 MB in a 2D one) | 4 MB of video memory minus the screen buffers and the depth buffer |
| Camera near and far | keep far / near under about 200 | the depth buffer has 16 bits |
| One triangle on screen | under 2047 pixels wide | larger ones are cut by the engine; cut huge ground planes into tiles |
| A boned mesh | a few hundred triangles | bent on the main CPU every frame |

## What the tools print

For each `.glb` the build prints one line, which is the quickest check that an export
contains what you meant:

```text
gltf2scene: target/assets/hopper/levels/LVL_Pond.scn: 19 objects, 16 meshes, 336 triangles,
            0 textures (0 KB of video memory), 0 animations, 0 armatures, 19078 bytes
```

A `COL_` collection gets two more lines: how many grab points it has (see
[Grab points](#grab-points)), and the lookup cell for its triangles.

Notes follow it when something was left out, and a few problems stop the build:

| Message | Meaning, and what to do |
|---|---|
| `assets: note: props/LVL_X.glb is a LVL_ collection; it belongs in levels/` | The file is in the wrong folder for its prefix. `load_level` looks in `levels/` and `collision/` |
| `note: object 'X': property 'Y' is neither a number nor text, left out` | Nested tables and lists of anything but numbers are not carried over; use a number, a switch, text or a list of numbers |
| `note: material 'X': normalTexture left out` (also `occlusionTexture`, `emissiveTexture`) | Harmless: the console has no use for them |
| `note: material 'X': texture has no plain image, skipped` | The texture uses an image format extension; use PNG or JPEG |
| `note: mesh 'X': a part that is not triangles was left out` | Loose edges or points in the mesh |
| `note: camera 'X': only perspective cameras are carried over` | Switch the camera to Perspective |
| `note: animation 'X': shape keys left out` | Shape keys are not supported |
| `note: animation 'X': curves are played as straight lines` | Cubic spline keys were flattened; usually invisible |
| `gltf2scene: sparse accessors are not supported (in Blender, apply shape keys before exporting)` | Stops the build. Apply or remove shape keys |
| `gltf2scene: mesh 'X' has N corners; 65535 at most. Split it in Blender.` | Stops the build |
| `gltf2scene: object 'X' uses a raw matrix; export from Blender with TRS transforms` | Stops the build. The file did not come from Blender's exporter with default settings |
| `gltf2scene: armature 'X': a bone is outside the exported scene` | Stops the build. The armature is not in the exported collection: move it there |
| `gltf2scene: mesh 'X': more than 256 bones in one armature` | Stops the build |
| `level of detail 'X': ...` and its lines, `warning: X_LOD2: ... over its target` | The automatic levels of detail: see [What the build prints](lod.md#what-the-build-prints) |
| `gltf2scene: Pillow is not installed (pip install -r requirements.txt); it is needed to convert textures` | Stops the build. Install Pillow: see [Getting started](getting-started.md#python-packages) |

In the game, a scene that cannot be loaded is a `SceneError` (see the
[Reference](reference.md#sceneerror)); the examples turn it into a panic, whose message
appears on the TV.

## Common mistakes

- **The camera or the sun is missing in the game.** Include → Data → Cameras and
  Punctual Lights are off by default in the exporter.
- **The suns' colours do nothing.** The game has no `Ambient` resource: see
  [Coloured lights](#coloured-lights).
- **A baked level is lit twice, or too dark.** Its material still has a Principled BSDF:
  see [Baked light](#baked-light).
- **Properties do nothing.** "Custom Properties" is off in the exporter, the property is
  on the mesh or the collection instead of the object, or its name is spelt differently
  (`Propspawn` is not `PropSpawn`).
- **A prop does not appear.** `PropSpawn = "Lantern"` needs `assets/props/PROP_Lantern.glb`;
  the value is the name without the prefix.
- **Nothing to stand on.** The level has no `COL_` collection of the same name, or it was
  exported somewhere other than `assets/collision/`.
- **An animation has the wrong name, or is missing.** With NLA Tracks the name is the
  *track's*, not the action's, and an action that was never pushed down to a track is
  not an animation of its own.
- **Uneven scale gives odd lighting.** Apply transforms (Ctrl+A → All Transforms) on mesh
  objects scaled differently along their axes: lighting assumes even scale.
- **A huge ground plane flickers or shows one flat colour.** Subdivide it into tiles of
  10 to 20 metres: a triangle may not span more than 2047 pixels, and light is worked out
  per corner.
- **Faces are missing from one side.** They face away. Recalculate normals (Shift+N in
  Edit Mode), or switch Backface Culling off for things without thickness.
- **Textures look blurred.** Their sides were not powers of two and were resized. Make
  them 32, 64, 128 or 256 pixels.
- **Distant surfaces flicker through each other.** The camera's far distance is too many
  times its near distance for a 16-bit depth buffer: raise near, lower far.
- **The export has no pictures.** The textures are not packed into the `.blend` and the
  paths broke; pack them.

**Check quickly on the PC or the web** (`./x pc mygame --run`, `./x web mygame --run`):
the picture comes from a software model of the PS2's graphics chip under the same
limits.
