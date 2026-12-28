# Properties in Blender, components in the game

A **custom property** is a name and a value that you type on an object in Blender:
`Rotate` = 0.8, `PropSpawn` = `Lantern`, `Health` = 3. It travels with the object into
the game. There it is a value your systems read, or a component the engine puts on the
object's entity by itself. This is how a level says what its objects *do*, without a
line of code naming them.

![The Custom Properties panel of the object Hub in Hamlet.blend, with one property: Rotate, 0.800](images/blender-properties/properties-rotate.png)
*The windmill's hub in `examples/scene/art/Hamlet.blend`: one property, `Rotate` = 0.8.
In the game the hub turns, 0.8 radians a second. Nothing in the example's code mentions
the hub.*

## In this chapter

- [Adding a custom property in Blender](#adding-a-custom-property-in-blender): the
  steps, with pictures.
- [Behaviour from custom properties](#behaviour-from-custom-properties): the
  properties the engine understands, the `Properties` component every object gets, and
  the rules for all of them.
- [Properties that become components](#properties-that-become-components):
  `app.property::<T>("Name")`, for your own components.
- [The `Rotate` property](#the-rotate-property).
- [Your own properties](#your-own-properties).
- [A playground set up in Blender alone](blender/playground.md), a page of its own: hits, a
  character, a camera, blasts and pick-ups, all typed in Blender.
- [Related chapters](#related-chapters).

How the Blender file is laid out and exported is in
[From Blender to the PS2](BLENDER.md). The list of every property with a link to its
section is [All properties and names](properties.md).

## Adding a custom property in Blender

**Why:** everything else in this chapter starts with these five steps.

1. Select the object (click it in the 3D viewport or in the Outliner).
2. In the **Properties** editor open the **Object** tab (the orange square) and scroll
   down to the panel **Custom Properties**. Open it and press **New**.

   ![The Object tab for the object Mill: the Custom Properties panel is open and holds only the button New](images/blender-properties/property-new-1.png)
   *The Object tab of the windmill's tower, `Mill`. The other panels are closed here.*

3. Blender adds a property called `prop` with the value 1.0. Press the **gear** beside
   it.

   ![The same panel with a new row: prop, 1.000, a gear and a cross](images/blender-properties/property-new-2.png)
   *After **New**: a property named `prop`. The gear edits it, the cross deletes it.*

4. In the pop-up **Edit Property**, set **Type** and **Property Name**, then press
   **OK**. The other fields are for Blender's own sliders and do not travel.

   ![Blender's pop-up Edit Property: Type Float, Property Name prop, Default Value 1.00, Min, Max and more, with the buttons Cancel and OK](images/blender-properties/property-edit.png)
   *The pop-up. **Property Name** is what the game sees; spell it exactly, capitals
   included.*

   | Type in Blender | Use it for | Arrives as |
   |---|---|---|
   | **Float** | a number with decimals: a speed, a distance | a number |
   | **Integer** | a whole number: a count, layer bits | a number |
   | **Boolean** | a tick box: on or off | the number 1 or 0 |
   | **String** | text: a name | text |
   | Float Array, Integer Array, Boolean Array, Python | only for [`Event.…`](animation/mixing-and-events.md#the-eventanimationname-property) and the [`Lod…`](lod/automatic.md#automatic-levels-of-detail) settings | left out, with a note from the build, anywhere else |

5. Type the value in the panel.

   ![The panel with the finished property: Rotate, 1.500](images/blender-properties/property-new-3.png)
   *The finished property: `Rotate` = 1.5.*

A tick box and a text look like this:

![The Custom Properties panel of the empty Start: SpawnPoint with a ticked box](images/blender-properties/properties-start.png)
![The Custom Properties panel of the empty Lantern.Pond: PropSpawn with the text Lantern](images/blender-properties/properties-lantern-pond.png)
![The Custom Properties panel of the mesh object PondEdge: ColliderMarker with a ticked box](images/blender-properties/properties-pond-edge.png)
*Three objects of `Hamlet.blend`. A Boolean: `SpawnPoint` on the empty `Start`. A String:
`PropSpawn` = `Lantern` on the empty `Lantern.Pond`. A Boolean on a mesh:
`ColliderMarker` on `PondEdge`, the unseen rim that keeps the player out of the pond.*

Two things to get right once:

- The property must be on the **object** (the orange square). The Data tab (the green
  triangle), the Material tab and the Collection tab have a Custom Properties panel
  too, and what is typed there is not carried over.
- The collection's exporter must have **Include → Data → Custom Properties** ticked
  ([Setting up the exporters](BLENDER.md#setting-up-the-exporters-step-by-step)), or no
  property arrives at all.

## Behaviour from custom properties

**Why:** a level designer should be able to say "this turns", "the player starts
here", "a lantern goes there" in Blender, and see it in the game after the next build.

Every custom property of an object arrives in the game twice over:

- always, as an entry of the entity's [`Properties`](reference.md#properties)
  component: the name and the value, for the game's own systems to read;
- for the names the engine knows, also as a component that does something.

Nothing has to be switched on in the game for either.

### The engine's properties

These names are understood by the engine itself. Each has a section of its own in the
chapter of its topic, with its values, examples and what happens when you change them:

| Property | In one line | Its section |
|---|---|---|
| `SpawnPoint` | Where the player starts; text names the place | [Spawn points](levels/placing.md#the-spawnpoint-property) |
| `PropSpawn` | That prop appears there, as the object's child | [Templates](levels/placing.md#the-propspawn-property) |
| `Rotate` | The object turns about its own up axis | [below](#the-rotate-property) |
| `ColliderMarker` | Part of the level's collision, not drawn | [Collision](collision.md#the-collidermarker-property) |
| `Trigger`, `Layers`, `Mask` | A place that tells the game when something enters or leaves it | [Trigger zones](collision/colliders-and-triggers.md#the-trigger-property) |
| `NoGrab`, `Ledge` | In a `COL_` collection: fewer or more edges to grab | [Grab points](climbing.md#the-nograb-property) |
| `Blend` | Added to what is behind it (a glow) or taken away from it (shade) | [Blend modes](effects/blend-modes.md#the-blend-property) |
| `ScrollU`, `ScrollV` | The texture slides: `ScrollU` across, `ScrollV` along its height (negative moves an upright picture down) | [Textures that move](effects/moving-textures.md#the-scrollu-property) |
| `NoFog` | The game's fog leaves the object alone | [Fog](effects/fog.md#the-nofog-property) |
| `Event.<animation>.<name>` | A moment of an animation the game is told about; not kept in `Properties` | [Animation events](animation/mixing-and-events.md#the-eventanimationname-property) |
| `LodDistance` | On `<name>_LOD1`: from how far this coarser version is shown | [Level of detail](lod.md#the-loddistance-property) |
| `LodLevels` and the other `Lod…` settings, `NoAutoLod` | For the converter only; not kept in `Properties` | [Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail) |

`AimTarget` and `AimHeight` are read once the game registers them
([Aim assist by property](aim/targets-by-property.md#the-aimtarget-property)); that way of working is
[the next part](#properties-that-become-components) of this chapter.

`examples/scene` uses four of them in one small level. Its checks look for the
components, never for the objects by name:

From `examples/scene/src/lib.rs`, lines 252-254:

```rust
    spawned_props: Query<&PropSpawn>,
    turning: Query<&Rotate>,
    blockers: Query<Has<Mesh3d>, With<ColliderMarker>>,
```

### Reading a property yourself

Any other name is your game's own. The plainest way to use it is to read `Properties`
where you need it. `scenes.objects(level)` lists every object of a loaded level with its
name, transform and properties, before anything is spawned. `examples/rally` builds its
track from 66 empties numbered by a `Waypoint` property:

From `examples/rally/src/lib.rs`, lines 152-159:

```rust
    let mut waypoints: Vec<(f32, Vec2)> = scenes
        .objects(level)
        .filter_map(|(_, at, properties)| {
            let number = properties.number("Waypoint")?;
            Some((number, Vec2::new(at.translation.x, at.translation.z)))
        })
        .collect();
    waypoints.sort_by(|a, b| a.0.total_cmp(&b.0));
```

- `properties.number("Waypoint")` is `Some` only for an object that has a property of that
  name whose value is a number; the `?` skips every other object.
- `properties.text(name)` does the same for text, and `properties.has(name)` only asks
  whether the property is there.
- `filter_map` keeps the objects that gave an answer, and `sort_by` puts them in the order
  of their numbers, whatever order they have in the file.

A spawned object carries the same `Properties` as a component, so a system can ask for
`&Properties` in a query too. But when a property says what an object *is*, let the engine
make a component of it, as `hopper` does with its gems and `bumps` with its plate: that is
[Properties that become components](#properties-that-become-components).

### Rules for every property

- A value is a number, an on/off switch (which arrives as 1 or 0) or text. A list
  of numbers arrives as text with spaces between, a list of names as text with commas
  between; a list that mixes the two is left out with a note in the build's output.
- Names are spelt exactly, capitals included: `Propspawn` is not `PropSpawn`.
- A property that only switches something on follows [one rule](#switches-on-and-off):
  unticked, 0 or the word `off` is the same as not there. `Rotate`, `ScrollU`,
  `ScrollV`, `Layers`, `Mask` and `LodDistance` need a number, `PropSpawn` and `Blend`
  need text.
- An object keeps at most 255 properties, and a name is at most 255 bytes.
- A property on a collection, a mesh or a material is not carried over.
- The exporter must have **Include → Custom Properties** on, or none of this arrives.

### Switches: on and off

A property that only switches something on is read the same way wherever it is read, by
the converter and by the game:

| The property's value | Counts as |
|---|---|
| Not there at all | off |
| A tick box that is not ticked; the number `0`; the text `off`, `no`, `false`, `0`, or nothing at all (capitals and spaces round the word do not matter) | **off**: as if the property were not there |
| Anything else: a ticked box, any other number, any other text (`on`, `yes`, `sphere`, `north gate`) | **on** |

So a tick box (type Boolean) is the natural way to make one, and unticking it switches the
thing off without removing the property. The switches are `SpawnPoint`, `ColliderMarker`,
`Trigger`, `NoFog`, `NoGrab`, `Ledge` and `NoAutoLod`, and, of the properties a game
registers, `Character`, `MoveIntent`, `FaceMovement`, `AimTarget`, `Occluder` and others
whose section says so.

In a game's own code the same rule is `Value::is_on()` and `Properties::on("Name")`:

In outline (not from an example):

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

`properties.has("Lit")` asks only whether the name is there, whatever its value.

### Settings and defaults

| Call | When the property is not there | What it is |
|---|---|---|
| `properties.has(name)` | `false` | Whether the object has the property |
| `properties.number(name)` | `None` | The value as a number; a switch arrives as 1 or 0. `None` for text too |
| `properties.text(name)` | `None` | The value as text. `None` for a number too |
| `properties.get(name)` | `None` | The [`Value`](reference.md#value), whatever its kind |
| `properties.on(name)` | `false` | Whether the [switch](#switches-on-and-off) is there and on |
| `value.is_on()` | | The same question about one value |
| `scenes.objects(scene)` | | Every object's name, transform and properties, without spawning anything |

An object without any custom property gets no `Properties` component at all.

Some names are for components of the engine that a game has to register first: `Character`
with `Radius`, `Height`, `Step` and `Jump`, or `MoveIntent` with its speeds. They are in
[Characters set up in Blender](characters/from-blender.md), and [the table of all
properties](properties.md) says for each name where it is explained.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| The value is of the other kind: `Waypoint` = `first` (text) where `rally` asks `properties.number("Waypoint")` | The object is skipped as if it had no such property | `Way.020` of `rally` given so: all 7 checks pass, and nothing is printed |
| A list as the value: `Points` = `[500]` on `Boss` in `examples/aim-targets` | It arrives as text, `500`, and not as a number: `Points::from_property` asks `value.number()` and gets `None`, so the boss has no `Points` | Run: 10 passed, 1 failed, "the game's own properties became its components: Points from a number, Team from text" (`stored` in `tools/props.py` makes the text) |
| The property is typed in the Data tab (on the mesh) instead of the Object tab | Nothing arrives | With `Rotate` on the mesh of `Hub` in `scene`, 1 of 18 fails: "the windmill's Rotate property turns it" |
| More than 255 properties on one object | The first 255 arrive | With 300 properties in front of `Rotate` on `Hub` in `scene`, no message, and 1 of 18 fails: "the windmill's Rotate property turns it" |
| A tick box unticked instead of removed: `ColliderMarker` = off | An ordinary object again: drawn, and not part of the collision | `scene` with `PondEdge` so: 3 of 18 fail, "a ColliderMarker object is not drawn", "the level's collision came with it" and "the pond's block pushes back" |

### Common mistakes

- **Nothing arrives**: Custom Properties is off in the exporter, or the property is on
  the mesh, the material or the collection.
- **The engine ignores it**: the name is spelt differently. Capitals count.
- **`properties.number("Leads To")` is `None`**: the value is text. Ask with `text`.
- **Your own switch stays on although the box is unticked**: the game asks
  `properties.has(name)`. Ask `properties.on(name)`.

### Used in

Every example in which `Properties`, `Value`, `Rotate`, `ColliderMarker` or `PropSpawn` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `Properties` at `examples/aim-targets/src/lib.rs` line 70; `Value` at line 70 | The arguments of `from_property`, which makes `Points` from a property's value |
| [`bot`](ecs/the-bot.md#the-bot-example) | `Properties` at `examples/bot/tests/guide.rs` line 514; `PropSpawn` at line 514 | Only in a page's snippets: a query for the gems of `hopper` (compiled as a test, not run by the game) |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Properties` at `examples/bumps/src/lib.rs` line 124; `Value` at line 124; `Rotate` at line 374 | Reads a trigger's own `Opens` property; puts `Rotate` on coins made in code |
| [`city`](city.md#the-city-example) | `Properties` at `examples/city/src/lib.rs` line 273 | An empty set, for a player made in code by the kind `Player` |
| [`gallery`](examples/gallery.md) | `Rotate` at `examples/gallery/src/lib.rs` line 156 | `Rotate` from code, on the holder that shows a prop; `Stand` read from `scenes.objects` |
| [`gleamway`](examples/gleamway.md) | `Properties` at `examples/gleamway/src/world.rs` line 85; `Value` at line 85 | Reads the levels' own properties when a level arrives, to furnish it |
| [`hopper`](examples/hopper.md) | `Properties` at `examples/hopper/src/lib.rs` line 119; `Value` at line 119; `Rotate` at line 462 | The engine's properties beside the game's own `Pickup` and `Goal` |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Rotate` at `examples/lifecycle/src/lib.rs` line 841 | Put on two entities by the code in the middle of the game: from then on the engine turns them |
| [`playground`](blender/playground.md#the-playground-example) | `Properties` at `examples/playground/src/lib.rs` line 148; `Value` at line 148; `ColliderMarker` at line 411 | Reads two values of its own, and lists every object's properties on the screen and in the log |
| [`scene`](examples/scene.md) | `Rotate` at `examples/scene/src/lib.rs` line 253; `ColliderMarker` at line 254; `PropSpawn` at line 156 | `SpawnPoint`, `Rotate`, `PropSpawn` and `ColliderMarker` in one small level; the checks query the components |
| [`workflow`](workflow/example.md#the-workflow-example) | `Properties` at `examples/workflow/src/lib.rs` line 82; `Value` at line 82; `PropSpawn` at line 350 | `Points` reads its value; `PropSpawn` tells which entities are copies of a prop |

### What it costs

- Console status: **run on a real PlayStation 2** for `SpawnPoint`, `Rotate`, `PropSpawn`,
  `ColliderMarker` and a game's own properties (`scene`, `hopper`, `rally`), and for `Trigger`
  (`bumps`, `doors`). `Blend`, `ScrollU`, `ScrollV` and `NoFog` passed there in `surfaces`,
  and the properties of hits, characters, cameras, followers and rules in `playground` and
  `thicket` (28 December 2026).
- Memory: each object's names and values, once in the loaded scene and once more in the
  `Properties` of every entity spawned from it.
- Time: reading a property is a walk along the object's short list, comparing names.
  Read it once and keep the result if a system would ask every frame.

## Properties that become components

**Why:** reading `Properties` in every system that cares gets old. Better to say once
which property becomes which component, and let the engine put that component on every
object that has the property. Systems then find those objects with an ordinary query
(`Query<.., With<Points>>`), and what an object does is decided in Blender.

### The smallest working code

`examples/aim-targets` registers three properties where it builds its `App`:

From `examples/aim-targets/src/lib.rs`, lines 148-155:

```rust
fn main() {
    println!("aim-targets");
    App::new()
        .add_plugins(Ps2Plugin)
        // The properties this game gives meaning to: once, here.
        .property::<AimTarget>("AimTarget")
        .property::<Points>("Points")
        .property_with("Team", |value, _| Some(Team(String::from(value.text()?))))
```

- `.property::<T>("Name")` is a rule: every object with a custom property `Name` gets a
  component `T`. The methods come from the trait
  [`PropertyApp`](reference.md#propertyapp), which must be in scope
  (`use bevy_ps2::PropertyApp;`).
- `AimTarget` is a component of the engine's that knows how to be made from a property.
- `Points` is the game's own, and says how it is made by implementing
  [`FromProperty`](reference.md#fromproperty):

From `examples/aim-targets/src/lib.rs`, lines 65-73:

```rust
/// Points for hitting it: the custom property `Points` (a number) on an object.
#[derive(Component, Debug, PartialEq)]
pub struct Points(pub u32);

impl FromProperty for Points {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}
```

`from_property` gets the property's [`Value`](reference.md#value) and all the object's
other properties, and returns the component, or `None` to give none. Here a value that
is not a number ends at the `?`, and the object gets no `Points`.

- `.property_with("Team", function)` takes a function instead of the trait: for a
  component from another crate, or one made in two ways from two properties. `Team` is
  made from text.

`Value` has `number()`, `text()` and `is_on()` (a number other than 0, or text other
than "" and "false"). A marker with nothing in it returns `Some(Marker)` whatever the
value.

### What the level says, and what the entities get

The level of `aim-targets` is written by a script as Blender would export it. These are
the lines that set the properties:

From `examples/aim-targets/make-assets.py`, lines 30-37:

```python
FIGURES = [
    ("Left", 0.50, 10.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("TwinA", -0.27, 12.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("TwinB", -0.33, 12.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("Grunt", 1.20, 9.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("Boss", 1.14, 14.0, "Boss", {"AimTarget": 3, "AimHeight": 1.6, "Points": 500, "Team": "red"}),
    ("Decoy", -0.90, 10.0, "Decoy", {"Points": 10}),
]
```

| In Blender, on the object | Registered with | The entity gets |
|---|---|---|
| `AimTarget` = on, `AimHeight` = 1.6 (`Grunt`) | `.property::<AimTarget>("AimTarget")` | `AimTarget { priority: 1.0, offset: (0, 1.6, 0) }` |
| `AimTarget` = 3, `AimHeight` = 1.6 (`Boss`) | the same | `AimTarget { priority: 3.0, offset: (0, 1.6, 0) }` |
| `Points` = 500 (`Boss`) | `.property::<Points>("Points")` | `Points(500)` |
| `Team` = `red` (`Boss`) | `.property_with("Team", ..)` | `Team("red")` |
| `Points` = 10 and nothing else (`Decoy`) | | `Points(10)`, and no `AimTarget`: it is never aimed at |

`AimTarget` reads a second property, `AimHeight`, through the second argument of
`from_property`. The example's checks then look at the components:

From `examples/aim-targets/src/lib.rs`, lines 476-480:

```rust
    t.check(
        "the game's own properties became its components: Points from a number, Team from text",
        boss.is_some_and(|o| o.4 == Some(&Points(500)) && o.5 == Some(&Team(String::from("red"))))
            && find("Decoy").is_some_and(|o| o.4 == Some(&Points(10)) && o.5.is_none()),
    );
```

### How it works

- The converter keeps **every** custom property of an object in the scene file, known
  or not. Nothing to switch on.
- A rule acts whenever an entity is given its `Properties`: when a scene is spawned
  (each copy of a prop too), or when you insert `Properties` yourself. The component is
  there one command flush later, as with any `commands.insert`.
- A game that registers nothing has none of this code: the first registration adds the
  one observer that does it (`add_rule` in `crates/bevy_ps2/src/properties.rs`).
- The engine's own properties ([the table above](#the-engines-properties)) work
  without registering. Register a name of theirs only to add a component of your own
  beside theirs.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `app.property::<T>(name)` | no rules | Objects with the property `name` get a `T`, made by [`FromProperty`](reference.md#fromproperty) |
| `app.property_with(name, make)` | no rules | The same with a function `fn(&Value, &Properties) -> Option<T>` |
| `from_property(value, all)` | | Returns the component, or `None` to give none (a value of the wrong kind) |
| `value.number()`, `value.text()`, `value.is_on()` | | The property's value as a number, as text, as a switch |
| [`PropertyComponents`](reference.md#propertycomponents) | not there | The resource that holds the rules; `len()` says how many |

### Try changing

Each row is one change to `examples/aim-targets`, in `src/lib.rs` or in
`make-assets.py` (run `python3 examples/aim-targets/make-assets.py` after changing the
script, then `./x pc aim-targets --test`). Put it back with
`git checkout examples/aim-targets`.

All 11 checks pass before any change. In every row but the last, "the one check" is
"the game's own properties became its components: Points from a number, Team from text".

| Change | What you see | What the checks report |
|---|---|---|
| Take the rule away: delete `.property::<Points>("Points")` in `src/lib.rs` | Nothing different on screen. No object has a `Points` any more; the property is still in each object's `Properties` | 10 passed, 1 failed: the one check |
| The wrong kind of value: `"Points": "many"` in `make-assets.py` | `Boss` gets no `Points`: `value.number()?` ends `from_property` with `None`. `Decoy` keeps its `Points(10)` | 10 passed, 1 failed: the one check |
| The other way round: `"Team": 7` | `Boss` gets no `Team`: the function asks `value.text()?` | 10 passed, 1 failed: the one check |
| A list: `"Points": [500]` | The build says `note: object 'Boss': property 'Points' is neither a number nor text, left out`, and `Boss` gets no `Points` | 10 passed, 1 failed: the one check |
| Another spelling in the level: `{"points": 10}` on `Decoy` | `Decoy` gets no `Points`. Names are compared exactly | 10 passed, 1 failed: the one check |
| A negative number: `"Points": -5` | `Boss` gets `Points(0)`: `as u32` in the example's `from_property` stops at 0. The rule decides what a value means, not the engine | 10 passed, 1 failed: the one check (it expects 500) |
| Text where the engine's component wants a number: `"AimTarget": "yes"` | `Boss` is still a target, with priority 0 instead of 3: it no longer wins over `Grunt`, and the view is not drawn to it | 8 passed, 3 failed: "a property's value is the component's: priority 3, a switch 1, aim 1.6 m up", "a higher priority wins over a target nearer the middle", "and draws the view across to itself, never past it" |

### Common mistakes

- **`no method named property found for struct App`**: `PropertyApp` is not imported.
- **The component is missing on some objects**: `from_property` returned `None` for
  their value (text where a number was expected), or the property's name is spelt
  differently in Blender.
- **The component is missing in `Startup`, right after `scenes.spawn`**: commands have
  not been applied yet. Query for it in a later system.
- **A value was changed in code and the component did not follow**: a rule acts when
  `Properties` is inserted, not when it is changed in place. Insert a new `Properties`.

### Used in

Every example in which `PropertyApp`, `FromProperty`, `PropertyComponents` or `Value` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `FromProperty` at `examples/aim-targets/src/lib.rs` line 69; `Value` at line 70 | The code quoted in this section: `AimTarget`, `Points` and `Team` from properties, and checks of what they became |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `FromProperty` at `examples/bumps/src/lib.rs` line 123; `Value` at line 124 | `Opens` = `Door` becomes `OpensDoor`, `Finish` a marker: what each trigger means |
| [`gleamway`](examples/gleamway.md) | `FromProperty` at `examples/gleamway/src/world.rs` line 84; `Value` at line 85 | `Pickup` and `Goal`, two markers: the game makes glints of the first and the way on of the second |
| [`hopper`](examples/hopper.md) | `FromProperty` at `examples/hopper/src/lib.rs` line 118; `Value` at line 119 | `Pickup` keeps its number, the script's order of the gems; `Goal` is a marker |
| [`playground`](blender/playground.md#the-playground-example) | `Value` at `examples/playground/src/lib.rs` line 148 | `Puff` = a colour becomes a particle emitter |
| [`workflow`](workflow/example.md#the-workflow-example) | `FromProperty` at `examples/workflow/src/lib.rs` line 81; `PropertyComponents` at line 356; `Value` at line 82 | `Points` from a number; and it asks `PropertyComponents` which names the game registered |

### What it costs

- Console status: **passed on a console**, in `workflow` and `bumps` (27 December 2026).
- Each object pays a look along the list of rules when it is spawned, nothing per frame.
- There is no derive: `FromProperty` is written by hand, a few lines per component.

## The `Rotate` property

### What it does

The object turns about its own up axis, all the time: a windmill's hub, a sign, a gem
that should catch the eye.

### Where to put it in Blender

On any **object** of a level, prop or character collection: Object tab → Custom
Properties → New ([the steps](#adding-a-custom-property-in-blender)); Type **Float**.
The axis is the object's own Z in Blender, which is up in the game. The picture at the
top of this chapter shows it on the windmill's hub.

### Value and default

| | |
|---|---|
| Value | A number: the speed in radians a second (6.28 is one turn a second). Negative turns the other way |
| Default | Not there: no turning |

### What it becomes in the game

The component [`Rotate { speed }`](reference.md#rotate) on the object's entity. The
engine turns the entity's `Transform` each frame, after animations have posed it. The
object's children turn with it.

### Example

In `examples/scene/art/Hamlet.blend`, on the object `Hub` of `LVL_Hamlet`:

```text
Rotate = 0.8
```

The hub lies on its side (its own up axis is the windmill's axle), and the four sails
are its children.

### The same from code

A game can put the same component on an entity of its own. `examples/gallery` turns
the holder its props hang on:

From `examples/gallery/src/lib.rs`, lines 153-158:

```rust
    let holder = commands
        .spawn((
            Holder,
            Rotate { speed: spin },
            Transform::from_translation(gallery.stand).with_rotation(turned),
        ))
```

### What the converter and the loader do

1. **Export** (Blender): the property is written into the `.glb` as that object's
   `extras`: `"extras": {"Rotate": 0.8}`.
2. **Build**: `tools/gltf2scene.py`, function `properties_of`, writes it into the scene
   file as a name and a number. If the game has a [list file](workflow/checks.md#without-a-list-file), it
   warns about a value that is not a number.
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads it into the object's list.
4. **Spawn**: `Scenes::spawn_under` asks `properties.number("Rotate")` and, if that is a
   number, inserts `Rotate { speed }`. The first `Rotate` that is added enlists the job
   that does the turning (`enlist_rotate`); a game without any has none of that code
   running.
5. **Every frame**: the function `rotate` multiplies each such entity's rotation by a
   small turn about its own y axis: `speed` times the frame's seconds.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| The component from code on something else: add `Rotate { speed: 3.0 },` to the player's components in `examples/scene/src/lib.rs` | The figure turns on the spot whenever it stands still | Run: 17 passed, 1 failed, "the windmill's Rotate property turns it": that check counts the `Rotate` components and expects one |
| A negative number: `"Rotate": -2.0` added to `Boss` in `examples/aim-targets/make-assets.py` | The boss turns the other way round, a third of a turn a second | Run: all 11 checks pass; none looks at which way it faces |
| Text instead of a number: `"Rotate": "fast"` on `Decoy` in the same script | Nothing turns. The build warns: `'Rotate' should be a number, and is the text 'fast'` | Run: all 11 checks pass. `Scenes::spawn_under` asks `properties.number("Rotate")`, which is `None` for text |
| A tick box (Type Boolean), ticked | One radian a second: a switch arrives as the number 1 | All 18 pass: 1 is near enough to 0.8 for the check |
| `Rotate` = 0 | The object stands still, and still has a `Rotate` component with speed 0 that a system of yours can change | 1 of 18 fails: "the windmill's Rotate property turns it" |
| The property on the parent (`Mill`) instead of the child (`Hub`) in `Hamlet.blend` | The whole tower turns about its upright axis, hub and sails with it | 1 of 18 fails: "the windmill's Rotate property turns it", which looks at the hub's own rotation |

### Common mistakes

- **It turns about the wrong axis**: the axis is the object's *own* Z in Blender. Turn
  the object (not its mesh in Edit Mode) until its Z points along the axle.
- **It wobbles around a far point**: the object's origin is not on the axle. Set the
  origin (Object → Set Origin) to the middle of the part that turns.
- **Nothing turns**: the value is text (Type String in the pop-up) instead of a number.

### Used in

Every example in which `"Rotate"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `"Rotate"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` | The same hub, vane and gems as in `scene` and `hopper` |
| [`hopper`](examples/hopper.md) | `"Rotate"` in `examples/hopper/assets/levels/LVL_Pond.glb` | 1.6 on the beacon's `Vane`, and 2.6 on the gem inside `PROP_Gem`, so every copy of the prop turns |
| [`levels`](levels/example.md#the-levels-example) | `"Rotate"` in `examples/levels/assets/levels/LVL_Hamlet.glb` | The same hub, vane and gems, in levels that come and go |
| [`playground`](blender/playground.md#the-playground-example) | `"Rotate"` at `examples/playground/make-assets.py` line 225 | The hub that carries the strip's pin round |
| [`rally`](examples/rally.md) | `"Rotate"` in `examples/rally/assets/levels/LVL_Circuit.glb` | 1.5 on the empty `Sign`, which also has `PropSpawn` = `Sign`: the prop spawned under it turns |
| [`scene`](examples/scene.md) | `"Rotate"` in `examples/scene/assets/levels/LVL_Hamlet.glb` | 0.8 on the windmill's `Hub`; a check sees it turn |

### Limits and messages

- Console status: `examples/scene` and `examples/rally` have passed their checks on a
  real PlayStation 2.
- A property written as a small table with one entry counts as that entry's value:
  `Rotate` = `{"speed": 2}` is the same as `Rotate` = 2 (`properties_of`).
- In a game with a [list file](workflow/checks.md#without-a-list-file) the build warns about a value that is not a
  number: `'Rotate' should be a number, and is the text 'fast'`.

## Your own properties

### What it does

Any custom property the engine does not know is yours: `Health`, `Opens`, `Waypoint`.
It arrives with its object, and the game gives it a meaning.

### Where to put it in Blender

On any **object**: Object tab → Custom Properties → New
([the steps](#adding-a-custom-property-in-blender)). A property on a collection, a mesh
or a material is not carried over.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)
*A trigger with three of the engine's properties (`Trigger`, `Layers`, `Mask`) and one
of the game's own: `Opens` = `Door`.*

### Value and default

| | |
|---|---|
| Name | Any name the engine does not use, spelt exactly, capitals included; at most 255 bytes |
| Value | A number, an on/off switch (which arrives as 1 or 0) or text |
| Default | Not there: `properties.number("Health")` gives `None` |

### What it becomes in the game

Always: an entry of the entity's [`Properties`](reference.md#properties) component,
read with `has`, `number` and `text`, and listed by `scenes.objects(level)` without
spawning anything ([Reading a property yourself](#reading-a-property-yourself)).

If the game registers the name: a component of its own on every object that has the
property ([Properties that become components](#properties-that-become-components)).

### Example

In `examples/aim-targets`, the object `Boss` of `assets/levels/LVL_Range.glb` has:

```text
Points = 500
Team = red
```

set by this line of the script that writes the file:

From `examples/aim-targets/make-assets.py`, line 35:

```python
    ("Boss", 1.14, 14.0, "Boss", {"AimTarget": 3, "AimHeight": 1.6, "Points": 500, "Team": "red"}),
```

### The same from code

`Properties` is an ordinary component: a list of names and values. Code can make one,
and the rules a game registered act on it just as on one from a file. The engine's own
test does exactly that:

From `crates/bevy_ps2/src/properties.rs`, lines 997-1003:

```rust
        let both = world
            .spawn(properties(&[
                ("Points", Value::Number(50.0)),
                ("Team", text("red")),
                ("Other", Value::Number(1.0)),
            ]))
            .id();
```

(`properties` is a small helper of that test which builds `Properties(Vec<(String,
Value)>)`.) No example makes a `Properties` in code; they all get theirs from a file.

### What the converter and the loader do

1. **Export** (Blender): the object's custom properties are written into the `.glb` as
   its `extras`: `"extras": {"Points": 500, "Team": "red"}`.
2. **Build**: `tools/gltf2scene.py`, function `properties_of`, writes each as a name
   and a number or a text. A tick box becomes 1 or 0; a one-entry table becomes its
   entry's value; anything else is left out with a note. `Event.…` names and the
   level-of-detail settings are taken out here: they go elsewhere.
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads the pairs into the
   object's list. `Scenes::objects` answers from it.
4. **Spawn**: `Scenes::spawn_under` inserts the whole list as the entity's `Properties`.
5. **Rules**: if the game registered any, the observer `on_properties` in
   `crates/bevy_ps2/src/properties.rs` runs for that insert and adds the components.

### Try changing

The rows of [Behaviour from custom properties](#try-changing) (the wrong kind of value,
a list, the wrong tab) and of
[Properties that become components](#try-changing-1) hold for every property of your
own. Two more:

| Change | What you see | What the checks report |
|---|---|---|
| A name the engine reads itself, registered again by the game: `.property::<Mine>("Rotate")` | Both happen: the engine's `Rotate` and your `Mine` on the same entity | Run in a copy of `scene`: the hub has the engine's `Rotate` and `Mine(0.8)` |
| The same name registered twice, for two components | The object gets both | Run in the same copy: the hub has both |

### Common mistakes

- **The property is read in one system and ignored in another**: one of them spells it
  differently. Keep the name in one `const`.
- **A number arrives as text**: the Type in the pop-up was String. `"3"` is not 3.

### Used in

Every example in which `.property`, `.property_with` or `Properties` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `.property` at `examples/aim-targets/src/lib.rs` line 153; `.property_with` at line 155; `Properties` at line 70 | `Points` (with `.property::<Points>`) and `Team` (with `.property_with`) become components; its checks see `Points(500)` and `Team("red")` on `Boss` |
| [`bot`](ecs/the-bot.md#the-bot-example) | `Properties` at `examples/bot/tests/guide.rs` line 514 | Only in a page's snippets: a query for the gems of `hopper` (compiled as a test, not run by the game) |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `.property` at `examples/bumps/src/lib.rs` line 200; `Properties` at line 124 | `Opens` = `Door` on a trigger says what it opens |
| [`city`](city.md#the-city-example) | `.property` at `examples/city/src/lib.rs` line 165; `Properties` at line 273 | `DrawDistance` and `Spawner`, set on objects of the city |
| [`doors`](levels/flow.md#the-doors-example) | `.property` at `examples/doors/src/lib.rs` line 165 | `LevelExit`: the door in each level says where it leads |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `.property` at `examples/draw-distance/src/lib.rs` line 211 | `DrawDistance`: single objects with a distance of their own |
| [`gleamway`](examples/gleamway.md) | `.property` at `examples/gleamway/src/lib.rs` line 324; `Properties` at `examples/gleamway/src/world.rs` line 85 | Reads the levels' own properties to furnish a level when it arrives |
| [`hopper`](examples/hopper.md) | `.property` at `examples/hopper/src/lib.rs` line 164; `Properties` at line 119 | `Pickup` on each gem's empty and `Goal` on the end |
| [`occluders`](occluders.md#the-occluders-example) | `.property` at `examples/occluders/src/lib.rs` line 303 | `Occluder` and `DrawDistance` on objects of the level |
| [`playground`](blender/playground.md#the-playground-example) | `.property` at `examples/playground/src/lib.rs` line 98; `.property_with` at line 131; `Properties` at line 148 | 24 names of the engine's and the game's own `Puff`, described for the add-on; the library's come by a call for each rule |
| [`rope`](rope.md#the-rope-example) | `.property` at `examples/rope/src/lib.rs` line 185 | `Rope`: an object of the level with that property becomes a rope |
| [`thicket`](rules/thicket.md#the-thicket-example) | `.property` at `examples/thicket/src/lib.rs` line 120 | `Spawner` for the burrow, beside the rules library's own calls (`rules::health::properties(&mut app)` and so on) |
| [`workflow`](workflow/example.md#the-workflow-example) | `.property` at `examples/workflow/src/lib.rs` line 181; `Properties` at line 82 | `Spawner`, the engine's, and `Points`, its own |

`examples/rally` (`Waypoint` on 66 empties) and `examples/gallery` (`Stand`) read
theirs from `scenes.objects`, without the word `Properties` in their code.

### Limits and messages

- Console status: reading `Properties` runs on a real PlayStation 2 (`examples/rally`);
  properties as components passed there on 27 December 2026 (`workflow`, `bumps`).
- `note: object 'X': property 'Y' is neither a number nor text, left out`: lists and
  nested tables are not carried over. An object keeps at most 255 properties.

## Related chapters

- [From Blender to the PS2](BLENDER.md): the layout of a Blender file, the exporter,
  the converter, and the names that mean something.
- [All properties and names](properties.md): the whole list, each with its link.
- [Spawn points, markers and templates](levels/placing.md): `SpawnPoint`, `PropSpawn`,
  and markers, which need no property at all.
- [Collision](collision.md) and
  [Colliders and triggers](collision/colliders-and-triggers.md): `ColliderMarker`,
  `Trigger`, `Layers`, `Mask`.
- [Ledges, grabbing and climbing](climbing.md): `NoGrab` and `Ledge`.
- [Aim assist](aim.md): `AimTarget` and `AimHeight`, the engine's own component made
  from a property.
- [Reference](reference.md#properties): `Properties`, `Value`, `PropertyApp`,
  `FromProperty`.
