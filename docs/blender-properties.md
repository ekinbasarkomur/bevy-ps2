# Properties in Blender, components in the game

A custom property typed on an object in Blender reaches the game: as a value a system
reads, or as a component put on the entity by itself. This chapter explains both ways,
the properties the engine understands, and how to add your own.

## Behaviour: custom properties

A custom property on an **object** (Object properties tab → Custom Properties → New)
arrives with it. These are understood by the engine and become components:

| Property | Value | What happens |
|---|---|---|
| `SpawnPoint` | anything; text names it | `SpawnPoint` component: where the player starts. A level with several names each (`SpawnPoint` = `north gate`) |
| `Rotate` | speed in radians a second | `Rotate`: the object turns about its own up axis |
| `ColliderMarker` | anything | `ColliderMarker`: part of the level's collision, not drawn |
| `PropSpawn` | a prop's name (`Lantern`) | `PropSpawn`: `PROP_Lantern` appears there as its child |
| `Trigger` | anything, or the text `sphere` | A `Collider` that is a trigger, as large as the object; not drawn |
| `Blend` | the text `add` or `subtract` | `Blend` on the object's meshes: a glow, or shade; see [Glows](effects/blend-modes.md#the-blend-property) |
| `ScrollU`, `ScrollV` | speed in turns of the texture a second | `UvScroll`: the object's texture slides across (`ScrollU`) or down (`ScrollV`); for water, lava, belts. See [Effects](effects/moving-textures.md#textures-that-move) |
| `NoFog` | anything | `NoFog`: the game's `Fog` leaves the object alone. See [Effects](effects/fog.md#fog-by-distance) |
| `NoGrab` | anything (in a `COL_` collection) | Its edges are never grab points (ledges). See [Grab points](#grab-points) |
| `Ledge` | anything (in a `COL_` collection) | The open edges of its floors are grab points too. See [Grab points](#grab-points) |

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)
![The Custom Properties panel of an empty named Start, with SpawnPoint set to the text north gate](images/blender/properties-spawn-point.png)

*Where custom properties are: the Object tab of the Properties editor (the orange
square), panel **Custom Properties**, button **New**. Left, a trigger: `Trigger`,
`Layers` and `Mask` are the engine's, `Opens` is the game's own. Right, a spawn point
with a name.*

Two more are read when the game asks for them: `LodDistance` on an object named
`<name>_LOD1` (see [Level of detail](lod.md#made-by-hand-in-blender)), and `Event.<animation>.<name>`
(see [Animation events](animation.md#animation-events)), which becomes an event and is not kept as a
property.

**Planned, not read yet: `Character`.** Once properties map onto components by name
(`app.property`, being built), a `Character` property on an empty will make a character
the engine walks: a [`Character`](reference.md#character) and a
[`MoveIntent`](reference.md#moveintent) at that place. The numbers `Radius`, `Height`,
`Step` and `Jump` on the same object will set the character's sizes, `WalkSpeed`,
`RunSpeed` and `CrouchSpeed` the intent's speeds, and `FaceMovement` (radians a second)
its turning. Today the engine does not read these: spawn the components in code
([Moving by intent](characters.md#moving-by-intent-components)); a game can already read
the numbers itself from `Properties`.

Every property, these and your own, is also in the entity's `Properties` component
(`properties.number("Health")`, `properties.text("Leads To")`), and
`scenes.objects(level)` lists them without spawning anything. That is how a game gives
its own meaning to objects: `Waypoint` in `examples/rally`, `Pickup` and `Goal` in
`examples/hopper`, `Stand` in `examples/gallery`.

### Your own properties as components

Better than reading `Properties` in every system: say once which property becomes
which component, and let the engine put it on every object that has the property.
Systems then find those objects with an ordinary query (`Query<.., With<Points>>`),
and what an object does is decided in Blender:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .property::<AimTarget>("AimTarget")   // an engine component
    .property::<Points>("Points")         // your own, made with FromProperty
    .property_with("Team", |value, _| Some(Team(value.text()?.into())))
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

`Value` has `number()`, `text()` and `is_on()` (a switch, a number other than 0, or
text other than "" and "false"). A marker with nothing in it returns `Some(Marker)`
whatever the value. `property_with` takes a function instead of the trait: for a
component from another crate, or one made two ways from two properties.

| In Blender, on the object | Registered with | The entity gets |
|---|---|---|
| `AimTarget` = on (or a number, the priority), `AimHeight` = 1.6 | `.property::<AimTarget>("AimTarget")` | `AimTarget { priority: 1.0, offset: (0, 1.6, 0) }`: aim assist helps onto it ([Collision](aim.md#aim-assist-by-property)) |
| `Points` = 500 | `.property::<Points>("Points")` | `Points(500)` |
| `Team` = `red` | `.property_with("Team", ..)` | `Team("red")` |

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
[Collision](climbing.md#grab-points-and-vaulting)). For the edges to be found,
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
[Levels and loading](levels/placing.md#markers-and-templates) has the code.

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
  notices; see [Collision and movement](collision/colliders-and-triggers.md#colliders-and-layers).
- What the trigger *does* is your game's: give it properties of your own (`Opens` =
  `Door`) and read them when the message arrives
  ([Triggers from Blender](collision/colliders-and-triggers.md#trigger-zones)).

Values can be numbers, on/off switches (which arrive as 1 or 0) or text. Names are
spelt exactly, capitals included. A property on a *collection*, *mesh* or *material*
is not carried over: put it on the object.

## The features of this chapter, one by one

### Behaviour from custom properties

#### What it is

A custom property set on an object in Blender arrives on its entity in the game. The
engine understands some of them and gives the entity a component for each. All of
them, the engine's and your own, are also in the entity's `Properties` component, so a
game gives its own meaning to objects.

#### Turn it on

Nothing in the game: the converter keeps every custom property of an object. In
Blender the exporter's **Include → Custom Properties** must be on. The engine's own
properties need no registering.

#### Smallest example

```rust
fn doors(doors: Query<(&Properties, &GlobalTransform)>) {
    for (properties, at) in &doors {
        if let Some(target) = properties.text("LeadsTo") {
            // a door at `at.translation()` that leads to the level called `target`
        }
    }
}
```

#### Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `properties.has(name)` | `false` | Whether the object has the property |
| `properties.number(name)` | `None` | The value as a number; a switch arrives as 1 or 0 |
| `properties.text(name)` | `None` | The value as text |
| `properties.get(name)` | `None` | The [`Value`](reference.md#value), whatever its kind |
| `scenes.objects(level)` | | Every object's name, place and properties, without spawning anything |

#### Blender properties

- [`SpawnPoint`](levels/placing.md#the-spawnpoint-property): where the player starts.
- [`Rotate`](#the-rotate-property): the object turns about its own up axis.
- [`ColliderMarker`](collision.md#the-collidermarker-property): collision that is not drawn.
- [`PropSpawn`](levels/placing.md#the-propspawn-property): a prop appears there as the object's child.
- [`Trigger`](collision/colliders-and-triggers.md#the-trigger-property), with [`Layers`](collision/colliders-and-triggers.md#the-layers-property) and
  [`Mask`](collision/colliders-and-triggers.md#the-mask-property): a trigger zone as large as the object.
- [`Blend`](effects/blend-modes.md#the-blend-property), [`ScrollU`](effects/moving-textures.md#the-scrollu-property),
  [`ScrollV`](effects/moving-textures.md#the-scrollv-property), [`NoFog`](effects/fog.md#the-nofog-property): how the
  object is drawn.
- [Your own properties](#your-own-properties): any other name.

#### Example program

- [`scene`](examples/scene.md): `SpawnPoint`, `Rotate`, `PropSpawn` and
  `ColliderMarker` in one small level.
- [`hopper`](examples/hopper.md): the engine's properties beside the game's own
  `Pickup` and `Goal`.
- [`rally`](examples/rally.md), [`gallery`](examples/gallery.md): the games' own
  `Waypoint` and `Stand`.

#### Used in

Every example in which `Properties`, `Value`, `Rotate`, `ColliderMarker` or `PropSpawn` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim.md#the-aim-targets-example) | `Properties` at `examples/aim-targets/src/lib.rs` line 70; `Value` at line 70 |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Properties` at `examples/bumps/src/lib.rs` line 464; `Rotate` at line 340 |  |
| [`gallery`](examples/gallery.md) | `Rotate` at `examples/gallery/src/lib.rs` line 156 |  |
| [`gleamway`](examples/gleamway.md) | `Properties` at `examples/gleamway/src/world.rs` line 395 |  |
| [`hopper`](examples/hopper.md) | `Properties` at `examples/hopper/src/lib.rs` line 211; `Rotate` at line 376; `PropSpawn` at line 211 |  |
| [`scene`](examples/scene.md) | `Rotate` at `examples/scene/src/lib.rs` line 253; `ColliderMarker` at line 254; `PropSpawn` at line 156 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2** for `SpawnPoint`, `Rotate`,
  `PropSpawn`, `ColliderMarker` and a game's own properties (`scene`, `hopper`,
  `rally`). `Trigger`, `Blend`, `ScrollU`, `ScrollV` and `NoFog` are built for the
  console, not run on one yet.
- Values are numbers, on/off switches (1 or 0) or text; at most 255 properties an object.
- Names are spelt exactly, capitals included.
- A property on a collection, a mesh or a material is not carried over.

#### Guide and reference

- Guide: [From Blender to the PS2: Behaviour: custom properties](#behaviour-custom-properties),
  [Every property and name, in one table](BLENDER.md#every-property-and-name-in-one-table)
- Reference: [`Properties`](reference.md#properties), [`Value`](reference.md#value),
  [`Rotate`](reference.md#rotate), [`ColliderMarker`](reference.md#collidermarker),
  [`PropSpawn`](reference.md#propspawn)
- Related features: [Properties that become components](#properties-that-become-components),
  [Spawn points](levels/placing.md#spawn-points), [Trigger zones](collision/colliders-and-triggers.md#trigger-zones)

### Properties that become components

#### What it is

Say once which Blender custom property becomes which component, and the engine puts
that component on every object that has the property. Systems then find those objects
with an ordinary query, and what an object does is decided in Blender.

#### Turn it on

Register a rule on the `App` with [`PropertyApp`](reference.md#propertyapp):
`.property::<T>("Name")` or `.property_with("Name", function)`. A game that registers
nothing has none of this code: the first registration adds the one observer that does
it. It costs nothing unless used.

#### Smallest example

```rust
#[derive(Component)]
struct Points(u32);

impl FromProperty for Points {
    fn from_property(value: &Value, _all: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}

App::new()
    .add_plugins(Ps2Plugin)
    .property::<Points>("Points")
    .property_with("Team", |value, _| Some(Team(value.text()?.into())))
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `property::<T>(name)` | no rules | Objects with the property `name` get a `T`, made by [`FromProperty`](reference.md#fromproperty) |
| `property_with(name, make)` | no rules | The same with a function: for a component from another crate |
| `from_property(value, all)` | | Returns the component, or `None` to give none (a value of the wrong kind) |
| `value.number()`, `value.text()`, `value.is_on()` | | The property's value as a number, as text, as a switch |

#### Blender properties

- [Your own properties](#your-own-properties): any name the game registers.
- [`AimTarget`](aim.md#the-aimtarget-property) and
  [`AimHeight`](aim.md#the-aimheight-property): an engine component registered this way.

#### Example program

- [`aim-targets`](aim.md#the-aim-targets-example): a range made by a script as Blender
  would export it; its properties become `AimTarget` and the game's own components,
  and the checks look at what they became.

#### Used in

Every example in which `PropertyApp`, `FromProperty`, `PropertyComponents` or `Value` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim.md#the-aim-targets-example) | `FromProperty` at `examples/aim-targets/src/lib.rs` line 69; `Value` at line 70 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The rule acts when an entity is given its `Properties`: when a scene is spawned (each
  copy of a prop too), or when the game inserts `Properties` itself.
- Each object pays a look along the list of rules when it is spawned, nothing per frame.
- The engine's own properties (`SpawnPoint`, `Rotate` and the others) work without
  registering. Register one of their names only to add a component of your own beside
  theirs.
- There is no derive: `FromProperty` is written by hand, a few lines per component.

#### Guide and reference

- Guide: [From Blender to the PS2: Your own properties as components](#your-own-properties-as-components)
- Reference: [`PropertyApp`](reference.md#propertyapp),
  [`FromProperty`](reference.md#fromproperty),
  [`PropertyComponents`](reference.md#propertycomponents),
  [`Properties`](reference.md#properties), [`Value`](reference.md#value)
- Related features: [Behaviour from custom properties](#behaviour-from-custom-properties),
  [Aim assist by property](aim.md#aim-assist-by-property-1)

## The Blender properties and names of this chapter

### The `Rotate` property

#### What it does

The object turns about its own up axis, all the time: a windmill's hub, a sign, a gem
that should catch the eye.

#### Where to put it in Blender

On any **object** of a level, prop or character collection: Object tab → Custom
Properties → New. The axis is the object's own Z in Blender, which is up in the game.

#### Value and default

| | |
|---|---|
| Value | A number: the speed in radians a second. Negative turns the other way |
| Default | Not there: no turning |

#### What it becomes in the game

The component [`Rotate { speed }`](reference.md#rotate) on the object's entity; the
engine turns it each frame. A game can put the same component on an entity of its own.
See [Behaviour from custom properties](#behaviour-from-custom-properties).

#### Example

In Blender, on the object `Sign`:

```text
Rotate = 1.5
```

In Rust, the same thing in code (from `examples/gallery`):

```rust
Rotate { speed: spin },
```

#### Shown by

- [`scene`](examples/scene.md): `Rotate` = 0.8 on the windmill's `Hub`; a check sees
  it turn.
- [`hopper`](examples/hopper.md): 1.6 on the beacon's `Vane`, and 2.6 on the gem
  inside `PROP_Gem`, so every copy of the prop turns.
- [`rally`](examples/rally.md): 1.5 on the `Sign`.
- [`levels`](levels/example.md#the-levels-example) and [`gleamway`](examples/gleamway.md): the same
  hub, vane and gems.

#### Used in

Every example in which `"Rotate"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `"Rotate"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](examples/hopper.md) | `"Rotate"` in `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](levels/example.md#the-levels-example) | `"Rotate"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`rally`](examples/rally.md) | `"Rotate"` in `examples/rally/assets/levels/LVL_Circuit.glb` |  |
| [`scene`](examples/scene.md) | `"Rotate"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

#### Limits and messages

- Console status: `examples/scene` and `examples/rally` have passed their checks on a
  real PlayStation 2.
- A text value does nothing: the engine wants a number.
- A property written as a small table with one entry counts as that entry's value:
  `Rotate` = `{"speed": 2}` is the same as `Rotate` = 2.
- The object's children turn with it.
- The converter prints nothing for it.
- The guide: [Behaviour: custom properties](#behaviour-custom-properties).

### Your own properties

#### What it does

Any custom property the engine does not know is yours: `Health`, `Opens`, `Waypoint`.
It arrives with its object, and the game gives it a meaning.

#### Where to put it in Blender

On any **object**: Object tab → Custom Properties → New. A property on a collection, a
mesh or a material is not carried over.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)

#### Value and default

| | |
|---|---|
| Name | Any name the engine does not use, spelt exactly, capitals included; at most 255 bytes |
| Value | A number, an on/off switch (which arrives as 1 or 0) or text |
| Default | Not there: `properties.number("Health")` gives `None` |

#### What it becomes in the game

Always: an entry of the entity's [`Properties`](reference.md#properties) component,
read with `has`, `number` and `text`, and listed by `scenes.objects(level)` without
spawning anything ([Behaviour from custom properties](#behaviour-from-custom-properties)).

If the game registers the name: a component of its own on every object that has the
property, made by [`FromProperty`](reference.md#fromproperty) or by a function
([`PropertyApp`](reference.md#propertyapp);
[Properties that become components](#properties-that-become-components)).

#### Example

In Blender, on the object `Boss`:

```text
Points = 500
Team = red
```

In Rust:

```rust
impl FromProperty for Points {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}

app.property::<Points>("Points")
    .property_with("Team", |value, _| Some(Team(value.text()?.into())));
```

#### Shown by

- [`aim-targets`](aim.md#the-aim-targets-example): `Points` (registered with
  `.property::<Points>`) and `Team` (with `.property_with`) become components, and its
  checks see `Points(500)` and `Team("red")` on `Boss`.
- [`rally`](examples/rally.md): `Waypoint` = a number on 66 empties; the track is built
  from them in order with `properties.number("Waypoint")`.
- [`hopper`](examples/hopper.md): `Pickup` on each gem's empty and `Goal` on the end;
  [`gleamway`](examples/gleamway.md) reads the same `Pickup`.
  [`gallery`](examples/gallery.md): `Stand` says where the props are shown.
- [`bumps`](collision/colliders-and-triggers.md#the-bumps-example): `Opens` = `Door` on a trigger says what it opens.

#### Used in

Every example in which `.property`, `.property_with` or `Properties` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim.md#the-aim-targets-example) | `.property` at `examples/aim-targets/src/lib.rs` line 153; `.property_with` at line 155; `Properties` at line 70 |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Properties` at `examples/bumps/src/lib.rs` line 464 |  |
| [`gleamway`](examples/gleamway.md) | `Properties` at `examples/gleamway/src/world.rs` line 395 |  |
| [`hopper`](examples/hopper.md) | `Properties` at `examples/hopper/src/lib.rs` line 211 |  |

#### Limits and messages

- Console status: reading `Properties` runs on a real PlayStation 2 (`examples/rally`);
  properties as components are built for the console, not run on one yet.
- `note: object 'X': property 'Y' is neither a number nor text, left out`: lists and
  nested tables are not carried over. An object keeps at most 255 properties.
- A game that registers nothing has none of the registering code. A rule acts when an
  entity is given its `Properties`: once per object spawned, nothing per frame.
- Register a name the engine reads itself ([`SpawnPoint`](levels/placing.md#the-spawnpoint-property), ...) only to
  add a component of your own beside the engine's.
- The guide:
  [Your own properties as components](#your-own-properties-as-components).
