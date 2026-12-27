# Copies of a prop, and properties that name other things

In Godot you save a scene once, instance it many times, and change a value on one
instance. Here the saved scene is a `PROP_` collection and the instance a collection
instance in Blender. The first two parts of this page are about that: how to place a
copy, and what a copy may change. The third is about properties that name another
object of the scene, on any object.

The example is the yard of [`examples/workflow`](example.md#the-workflow-example): its
lamps `Lamp.A` and `Lamp.B` are copies of `PROP_Lamp`, and its first post looks for the
door.

## Placing copies of a prop

This part says what the export makes of a **collection instance** (**Add → Collection
Instance → PROP_Lamp**), and what the add-on does so that the game gets a copy and not
a duplicate.

### The short version

1. Make the prop: a collection `PROP_Lamp`, its root object carrying the defaults
   ([Copies and what they may change](#copies-and-what-they-may-change)).
2. Place copies in the level's collection: **Add → Collection Instance**, or
   **Add → bevy-ps2 → Lamp** if a kind looks like that prop.
3. Set a field on a copy to change that copy.
4. Export with **Export for bevy-ps2**. In the game each copy is the prop, spawned at
   the copy's place.

### What Blender exports for a collection instance

This was tried with Blender 5.1's glTF exporter:

- The instance becomes **an empty** with the instance's name, its place and its own
  custom properties.
- Under it comes **a full copy of the collection's objects**, meshes and all, once
  for each instance.
- **Nothing in the file says which collection it was.** (With the exporter's option
  "Full Collection Hierarchy" the copy is not expanded, but the collection is still
  not named.)

So by itself an instance would reach the game as loose objects: the meshes stored
again for every copy, no shared prop, and no way to hand the copy's values to it.

### What the add-on and the converter do about it

The add-on writes on each instance what Blender leaves out, as two ordinary custom
properties:

| Property | Value | Read by |
|---|---|---|
| `InstanceOf` | The collection's whole name: `PROP_Lamp` | The converter only. It is not kept in the scene file |
| `PropSpawn` | The prop's name: `Lamp` | The game: the engine's `PropSpawn` spawns that prop there |

It does so when you press **Mark copies** (Scene / Game tab), on every save, and on
**Export for bevy-ps2**. **Add → bevy-ps2** writes them at once. **Check scene** lists
an instance that is not marked yet.

The converter, seeing an empty with `PropSpawn` or `InstanceOf`, **leaves out the
copy under it**: the empty's children named like the top-level objects of that
collection's own file (`props/PROP_Lamp.glb`, which must be exported too), and the
meshes and materials nothing else uses. The level's file then has one small object a
copy, and the game spawns the shared prop.

```
gltf2scene: target/assets/workflow/levels/LVL_Yard.scn: 15 objects, 10 meshes, ...
```

The example checks it at run time: the whole game has two objects called `Lamp.Head`
(one for each spawned copy), not four.

Typing the properties by hand works the same: an empty with `PropSpawn` = `Lamp` is
a copy whether or not it is a collection instance. That is all the add-on writes.

### A kind's figure, shown in Blender

A guard is an empty with `Kind` = `Guard`; its figure is loaded by the game
(`Model::character("Guard")` in `Guard::setup`). An empty is hard to place by eye, so a kind
can say what it looks like, with `.model(..)` in its `info`:

From `examples/workflow/src/kinds/guard.rs`, lines 90-97:

```rust
fn info() -> KindInfo {
    KindInfo::new(Self::NAME)
        .about("A bot that walks from point to point")
        .group("Bots")
        .shape(KindShape::Cone, 0.6)
        .color(Color(220, 70, 60))
        .model("CH_Guard")
}
```

**Add → bevy-ps2 → Guard** then makes a collection instance of `CH_Guard` with
`Kind` = `Guard` and `InstanceOf` = `CH_Guard`, and **no** `PropSpawn`: the copy is
only to look at, the converter leaves it out, and the kind loads the figure. The Role
section says "Shown as CH_Guard, which its kind loads in the game".

The rule the add-on goes by: an instance gets `PropSpawn`, unless its own `Kind` names
that collection as its `model` and the collection's root is not of that kind already.

| What you add | The .blend has the collection | You get |
|---|---|---|
| **Add → bevy-ps2 → Lamp** (`model("PROP_Lamp")`, and the root of `PROP_Lamp` has `Kind` = `Lamp`) | yes | A plain copy: `InstanceOf`, `PropSpawn` = `Lamp`. No `Kind` of its own: the prop's root has it |
| **Add → bevy-ps2 → Guard** (`model("CH_Guard")`, the root of `CH_Guard` has no kind) | yes | A copy to look at: `Kind` = `Guard`, `InstanceOf`. No `PropSpawn` |
| **Add → bevy-ps2 → Crate** (no model) | | An empty in the kind's shape (a cube, 0.4) with `Kind` = `Crate` |
| Any kind with a model | no | An empty in the kind's shape and colour |

New objects go into the active collection, at the 3D cursor.

### Characters

A `CH_` collection instance gets `InstanceOf` and is left out of the level the same
way; `PropSpawn` is for props only. Place characters through a kind that inserts
`Model::character("Name")`, with `.model("CH_Name")` to see them in Blender.

### Try changing

| Do | What happens |
|---|---|
| **Add → Collection Instance → PROP_Lamp**, then **Check scene** | "a copy of PROP_Lamp that does not say so yet: press Mark copies (the export does it too)" |
| Press **Mark copies** | The instance has `InstanceOf` = `PROP_Lamp` and `PropSpawn` = `Lamp`; the check is clean |
| Export the level but not `PROP_Lamp` | The converter notes: "PROP_Lamp was not found beside this file, so the objects under it are kept as they are". **Export for bevy-ps2** exports every collection, so this happens only with a hand-made export |
| Set `Brightness` on one instance | That copy's lamp has it; see [Copies](#copies-and-what-they-may-change) |

## Copies and what they may change

A prop is a saved scene. Its **root** holds the values every copy starts with. A copy
may set some of them again, for itself alone.

### The prop

The collection `PROP_Lamp` has two objects: `Lamp` (the post) and its child
`Lamp.Head`. `Lamp` is the collection's first top-level object: its **root**. The
root says what the prop is:

![The root of PROP_Lamp: Kind = Lamp, Brightness = 2](../images/workflow/panel-lamp-root.png)

`Kind` = `Lamp` and `Brightness` = 2. Every copy of the prop is a lamp of brightness 2.

### A plain copy

`Lamp.A` is a collection instance of `PROP_Lamp` in the level
([how to place one](#placing-copies-of-a-prop)). It sets nothing:

![Lamp.A: every value from elsewhere](../images/workflow/panel-lamp-plain.png)

The panel shows where each value comes from: `Brightness` 2 from the root of
`PROP_Lamp`, `Tint` from the game's setting, `Lit` from the kind's default.

### A copy with values of its own

`Lamp.B` sets `Brightness` = 3.5 and a `Tint`:

![Lamp.B: Brightness and Tint its own](../images/workflow/panel-lamp-copy.png)

What the example prints for the two copies (shortened: without `Some(..)` and `glow`):

```text
lamps A Lamp { brightness: 2.0, tint: Rgb(255, 230, 180), lit: true },
      B Lamp { brightness: 3.5, tint: Rgb(255, 128, 64), lit: true }
```

and what it checks:

From `examples/workflow/src/lib.rs`, lines 451-465:

```rust
t.check(
    "a copy that sets nothing has the prop root's value (2), not the kind's default (1)",
    lamp_of("Lamp.A").is_some_and(|lamp| lamp.brightness == 2.0 && lamp.lit),
);
t.check(
    "the copy that sets Brightness and Tint on its marker has them, and only that copy",
    lamp_of("Lamp.B")
        .is_some_and(|lamp| lamp.brightness == 3.5 && lamp.tint == Color(255, 128, 64))
        && lamp_of("Lamp.A").is_some_and(|lamp| lamp.tint == WARM),
);
let own = find("Lamp.C", level).and_then(|lamp| lamps.get(lamp).ok());
t.check(
    "a lamp of the level itself has the kind's default, and the game-wide tint",
    own.is_some_and(|lamp| lamp.brightness == 1.0 && lamp.tint == WARM),
);
```

No code of the game knows about `Lamp.B`. `Lamp::setup` reads `fields.number("Brightness")` and
gets 3.5 for that copy.

### Where a value comes from

The first of these that has the field:

| | Source | Set where | In the example |
|---|---|---|---|
| 1 | **The copy** | A custom property on the copy's object in the level | `Lamp.B`: `Brightness` = 3.5 |
| 2 | **The prop's root** | A custom property on the root object of the `PROP_` collection | `PROP_Lamp`: `Brightness` = 2 |
| 3 | **The game's setting** | `app.property_default("Tint", "1 0.902 0.706")` | A warm `Tint` for every lamp |
| 4 | **The field's default** | `Field::number("Brightness", 1.0)` | `Lamp.C`: 1.0 |

For an object that is not a copy (like `Lamp.C`), 1 is the object itself and 2 does
not exist.

`app.property_default(name, value)` takes the value as it is stored: a number, or
text (a colour is the text of its three numbers, an angle is in radians).

### Which properties of a copy count

A copy's object is also an object of the level, with properties of its own (it has
`PropSpawn`; it might have `Rotate`). A property on it is **handed to the prop** only
if the prop has it too:

- the prop's root has a property of that name, or
- it is a field of the root's kind (or, when the copy changes the root's `Kind`, of
  the kind it names).

Anything else stays the copy object's own. So `Brightness` on `Lamp.B` reaches the
lamp, and `Rotate` on `Lamp.B` turns the marker (and the lamp with it, being its
child) without the prop knowing.

A copy may even set `Kind`: the prop's objects with another kind's behaviour.

### A copy that switches something off

A property rule may make nothing of a value: `from_property` returns `None`
([Kinds](kinds.md)). If the prop's own value made a component and the copy's value
makes none, that copy has no such component: it is taken off before the copy's values
are applied.

From `crates/bevy_ps2/src/properties.rs`, lines 1316-1325:

```rust
/// A rule that makes nothing of a negative number.
#[derive(Component, Debug, PartialEq)]
struct Worth(u32);

impl FromProperty for Worth {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        let worth = value.number()?;
        (worth >= 0.0).then_some(Worth(worth as u32))
    }
}
```

| Object | `Worth` in Blender | In the game |
|---|---|---|
| The root of `PROP_Coin` | 5 | |
| The copy `Coin.A` | (not set) | `Worth(5)` |
| The copy `Coin.B` | -1 | no `Worth` at all |
| The copy `Coin.C` | 9 | `Worth(9)` |

(The engine's test `a_copy_whose_value_makes_nothing_loses_the_component` is exactly
this table.) Only components made by rules are taken off. What a kind's `setup`
inserted is the kind's business: `setup` runs once, on the merged values.

### Copies made in code, and props that arrive later

The level's own spawning is not the only way a prop gets under something. The same
rule holds in two more cases:

**A `Model` on an entity that has properties.** The entity's values that the prop's
root also has (or that are fields of the root's kind) are that copy's values:

`Properties::default().with("Brightness", 3.5)` and `Model::prop("Lamp")` on one entity
make a lamp brighter than the prop says. The engine's own test holds an entity with
such values, and spawns the prop under it:

From `crates/bevy_ps2/src/properties.rs`, lines 1457-1467:

```rust
// By hand: an entity with the values this copy sets, and the prop under it.
let holder = world
    .spawn((
        Transform::IDENTITY,
        Properties::default()
            .with("Brightness", 7.0)
            .with("Points", 70.0)
            .with("Kind", "Guard")
            .with("Speed", 4.0),
    ))
    .id();
```

The entity's own `Kind` stays its own: a guard with a `Model` does not turn its
figure's root into a guard.

**A prop streamed in a world of tiles** ([Large worlds](../tiles.md)). There the
marker is spawned first and its prop comes under a child of it when the player is near
(and again when a coarser or finer version takes over). Each time, the marker's values
are applied to the new root as above. Two differences from a level loaded whole, both
because the prop is not there when the marker is settled: the marker keeps the rule
components of all its properties too, and a value that names another object is not
looked up for the prop's root.

**Not this way:** putting a `PropSpawn` component on an entity yourself. `PropSpawn`
is what the loader leaves on a marker; by itself it spawns nothing, and its property
rules wait for a level to settle it. In code, use `Properties` with a `Model` as
above, or `scenes.spawn_prop` for a plain copy.

### In the game: who has what

```
Lamp.B            the copy's object: Transform, PropSpawn("Lamp"), Properties (its own)
 └─ Lamp          the prop's root: Lamp { brightness: 3.5, .. }, KindOf("Lamp"), Properties (merged)
     └─ Lamp.Head
```

The `Lamp` component is on the prop's root, not on the marker. The example checks it:
"a marker is only a place: the Lamp is on the prop's root". The root's `Properties`
hold the merged values, so `Query<(&Lamp, &Properties)>` sees `Brightness` = 3.5.

### Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Remove `Brightness` from `Lamp.B` (**Reset** in the panel) | `Lamp.B` has 2.0, the root's value; it keeps its own `Tint`. The check "the copy that sets Brightness and Tint..." fails, as it expects 3.5 |
| Set `Brightness` = 4 on the root of `PROP_Lamp` | `Lamp.A` has 4. `Lamp.B` keeps 3.5. `Lamp.C` (not a copy) keeps 1 |
| Delete `.property_default("Tint", ..)` | `Lamp.A` and `Lamp.C` turn white (the field's default); `Lamp.B` keeps its orange |
| Change `Field::number("Brightness", 1.0)` to `1.5` | Only `Lamp.C` changes: the copies get their value from the root or themselves |
| Put `Weight` = 5 on `Lamp.B` | Nothing: `Weight` is not a property of the prop nor a field of `Lamp`. It stays on the marker, and the panel lists it under "Fields of a kind this object is not" |

## Properties that name other things

A property rule (`app.property::<T>("Name")`) makes its component the moment an object
gets its properties. That is too early for a component that **names another object**:
the other object may come later in the file and have no entity yet. It is also the
wrong place for a component that needs the game's world to be made (a sound that must
be loaded, the meshes under the object).

`app.property_in_scene::<T>("Name")` is the rule for those. It runs once **every object
of the scene exists**, and it is handed a way to find them by the names they have in
Blender. In the example, the first post of the yard looks for the door.

### The engine's own

In Blender, on the post `Post.A`: `LookFor` = `Door`, `Range` = `12`.

From `examples/workflow/src/lib.rs`, lines 183-184:

```rust
// And one that names another object: made once the object's whole scene exists.
.property_in_scene::<LineOfSight>("LookFor")
```

The post's entity gets `LineOfSight::of(door).range(12.0)`, where `door` is the entity
of the object called `Door`. The example prints it and checks it:

```
the post's sight Some((Entity(62v0), 12.0))
  ok    a property naming another object became a component: the post looks for the door
```

Every engine component that can be made this way, with the line a game writes:

| In Blender | In Rust | The entity gets | More |
|---|---|---|---|
| `LookFor` = an object | `.property_in_scene::<LineOfSight>("LookFor")` | `LineOfSight::of(that)`; `Range`, `Cone`, `EyeHeight`, `Memory`, `Every`, `Blockers` beside it | [Seeing](../sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) |
| `Follow` = an object | `.property_in_scene::<SpringFollow>("Follow")` | `SpringFollow::new(that)` with the offset the two have in Blender; `Stiffness`, `Damping` | [Following](../sight/following.md) |
| `Follow2d` = an object | `.property_in_scene::<Follow2d>("Follow2d")` | `Follow2d::new(that)`; `FollowSpeed` | [Following](../sight/following.md#the-follow2d-and-followspeed-properties) |
| `FollowCamera` = an object | `.property_in_scene::<FollowCamera>("FollowCamera")` | `FollowCamera::new(that)`; `CameraDistance`, `CameraHeight` | [Cameras](../camera.md) |
| `MoveRelativeTo` = an object | `.property_in_scene::<MoveRelativeTo>("MoveRelativeTo")` | `MoveRelativeTo(that)` | [Characters from Blender](../characters/from-blender.md#the-moverelativeto-property) |
| `WalkOn` = on | `.property_in_scene::<WalkOn>("WalkOn")` | `WalkOn(the level the object is in)` | [Characters from Blender](../characters/from-blender.md#the-walkon-property) |
| `Hurtbox` = an object | `.property_in_scene::<Hurtbox>("Hurtbox")` | `Hurtbox::of(that)` | [Hits](../hits.md) |
| `Hitbox` with `HitOwner` = an object | `.property_in_scene::<Hitbox>("Hitbox")` in place of `.property` | the same `Hitbox`, `.owned_by(that)` | [Hit areas](../hits/hit-areas.md) |
| `SoundOnHit`, `SoundOnEvent`, `SoundOnEnter` = a sound file | `.property_in_scene::<SoundOnHit>("SoundOnHit")` and so on | the reaction with the sound loaded; a volume beside each, `SoundEvent` for the event | [Reactions](../hits/reactions.md) |
| `BurstOnHit`, `BurstOnEvent` = the emitter's object | `.property_in_scene::<BurstOnHit>("BurstOnHit")` and so on | the reaction with the emitter's entity; a count beside each, `BurstEvent` for the event | [Reactions](../hits/reactions.md) |
| `FlashOnHit` = a colour | `.property_in_scene::<FlashOnHit>("FlashOnHit")` | a `FlashOnHit` on every mesh of the object; `FlashSeconds` | [Reactions](../hits/reactions.md) |

Each is in [the one table of properties](../blender/in-the-game.md)
with its type and default, and in the add-on's **Add a property** list, where an
object is picked from the scene and a sound from the game's files.

[The library of game rules beside the engine](../rules.md) has three more, registered by
its own functions and not by a line of this table: `SoundOnDeath` and `BurstOnDeath`
(`rules::death::sound_properties(&mut app)`, `rules::death::burst_properties(&mut app)`)
and `ComeBack` with `ComeBackAt` = an object (`rules::revive::properties(&mut app)`).
[Pushes and deaths](../rules/pushes-and-deaths.md) and
[Health](../rules/health.md#coming-back) show them at work.

A game that registers none of them has none of their code.

### One of your own

Implement `FromScene` for the component. `scene.named(value)` gives the entity of the
object the property names.

The engine's own test has one, for a dog that guards a gate: `Guards` = `Gate` in
Blender, and `HowNear` beside it, or 3 metres.

From `crates/bevy_ps2/src/properties.rs`, lines 1670-1692:

```rust
#[derive(Component, Debug, PartialEq)]
struct Guards {
    whom: Entity,
    how_near: f32,
    scene: SceneId,
}

impl FromScene for Guards {
    fn from_scene(
        value: &Value,
        all: &Properties,
        scene: &InScene,
        entity: &mut EntityCommands,
    ) {
        if let Some(whom) = scene.named(value) {
            entity.insert(Guards {
                whom,
                how_near: all.number("HowNear").unwrap_or(3.0),
                scene: scene.id(),
            });
        }
    }
}
```

It is registered like the engine's: `app.property_in_scene::<Guards>("Guards")`. Two
`describe` calls beside it say what the tools should show:
`Field::object("Guards").about("What it guards")` and
`Field::number("HowNear", 3.0).unit(Unit::Metres).companion_of("Guards")`.

`describe` is for the tools: with it the panel shows `Guards` as an object picker and
the converter checks that the name is an object of the file.

| `InScene` gives | |
|---|---|
| `scene.named(value)` | The entity the property's own value names |
| `scene.entity("Gate")` | The entity of any object of the scene, by name (for a companion property that names one) |
| `scene.id()` | The scene the object is in: for an object of a level, the level |

For something the world must give (the engine's sounds do this), queue a command on
the entity and insert the component there: `entity.queue(move |mut entity: EntityWorldMut| { .. })`. In there
`entity.world().resource::<T>()` reads a resource, and `entity.insert(..)` puts the
component on.

### Or a field of a kind

If the object has a `Kind`, none of this is needed: a kind's `Field::object("Opens")`
arrives in `setup` as an entity already ([A reference to another object](fields.md#a-reference-to-another-object)).
Use `property_in_scene` for a component that goes on **any** object, whatever its kind:
the engine's own, or a small one of the game's that many kinds share.

`app.property_object::<T>("Name", make)` is the shortest form of the same thing, for a
component made from the entity alone (`struct Target(Entity)`).

### When it runs

After the property rules and the copies, with the references, before the object's
kind: step 4 of [the order things happen in](kinds.md#the-order-things-happen-in). So a kind's `setup` cannot
read these components (nothing can be read in `setup`), and a system that runs in
`Update` of the frame the level arrives sees them, as it sees the kinds' own.

### On a copy of a prop

A name is looked up where it was written. `Follow` = `Hand` on the root of `PROP_Lantern`
finds the prop's own `Hand`. The same property set on **one copy** in the level names
an object of the level. That is the rule of every reference
([Copies](#copies-and-what-they-may-change), [A reference to another object](fields.md#a-reference-to-another-object)).

### Try changing

Each row was tried on `examples/workflow` (`./x pc workflow --release --test`), except the two that say they are from the engine's unit tests.

| Change | What happens |
|---|---|
| `LookFor` = `Dor` on the post | The converter warns while it builds: `LVL_Yard: object 'Post.A': 'LookFor' names 'Dor', and there is no object called that in this file`. The game prints `LookFor: there is no object called 'Dor'`, the post gets no `LineOfSight` (`the post's sight None`), and the check "the post looks for the door" fails: 37 of 38 pass |
| The object that is named comes **after** the one that names it in the file | Nothing: the rule waits for the whole scene. In the yard the door is already after the post; the engine's unit test `a_rule_that_waits_for_the_scene_finds_objects_spawned_after_its_own` does the same with three objects |
| Register with `.property::<LineOfSight>("LookFor")` instead | `the post's sight None`, and that check fails: `Door` is text, and the plain rule wants a number, the layers to look for |
| Delete the line `.property_in_scene::<LineOfSight>("LookFor")` | `the post's sight None`: the post keeps the property and gets no component, and that check fails. The list file no longer marks `LookFor` as registered, which the panel shows under the property as "This game does not read it", with the line to add |
| `Range` = `30` on the post | `the post's sight Some((Entity(62v0), 30.0))`; the check fails only because it expects 12. In Blender the post's ring is 30 m ([Hints](addon.md#hints-in-the-3d-view)) |
| `SoundOnHit` = `sounds/clnag` (a file that is not there) | From the engine's unit test `reactions_that_name_things_from_properties`: one line, `no sound could be loaded from 'sounds/clnag.wav'`, however many objects name it; they get no `SoundOnHit`, and the game runs without the sound |

### Common mistakes

- **The component never comes, and a line says there is no such object**: the name is
  misspelt, or the object is in another file. A name is looked up in the scene it was
  written in.
- **The component never comes, and nothing is said**: the game registered the property
  with `.property` and not `.property_in_scene`, or not at all.
- **`setup` of a kind asks for the component**: `setup` has the object's fields and
  nothing else. Read it in a system.

### Used in

Every example in which `.property_in_scene` or `FromScene` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `.property_in_scene` at `examples/playground/src/lib.rs` line 99 | Every property that names another object or a file |
| [`workflow`](example.md#the-workflow-example) | `.property_in_scene` at `examples/workflow/src/lib.rs` line 184 | Makes the post's `LookFor` = `Door` the engine's `LineOfSight`, looking for the door's entity |

## The `InstanceOf` property

### What it does

Says which collection a collection instance is a copy of. Blender's export leaves that
out ([What Blender exports](#what-blender-exports-for-a-collection-instance)); with the
name, the converter can leave the copied objects out of the level's file.

### Where to put it in Blender

Nowhere by hand, as a rule: the add-on writes it on every collection instance when you
press **Mark copies**, on every save and on every export. Without the add-on, put it on
the instance itself: Object tab → Custom Properties → New, type String.

### Value and default

| | |
|---|---|
| Value | Text: the collection's whole name, with its prefix (`PROP_Lamp`, `CH_Guard`) |
| Default | Not there: the converter goes by `PropSpawn`, if the object has that; else the copied objects stay in the level |

### What it becomes in the game

Nothing. It is for the converter, and is not kept in the scene file. What makes the
prop appear in the game is
[`PropSpawn`](../levels/placing.md#the-propspawn-property), which the add-on writes
beside it on a copy of a prop.

### Example

What the add-on writes on a copy of the lamp, and on a guard that is shown as its
figure:

```text
Lamp.A:  InstanceOf = PROP_Lamp   PropSpawn = Lamp
Guard:   InstanceOf = CH_Guard    Kind = Guard
```

The yard of `examples/workflow` is written by a script, and its two copies carry only
`PropSpawn`, which is enough for a prop:

From `examples/workflow/make-assets.py`, lines 176-180:

```python
def lamp_copy(file, name, at, extras):
    """A collection instance of PROP_Lamp as Blender exports it: an empty with its own
    place and properties, and a whole copy of the collection under it."""
    marker = file.node(name, at, extras=dict({"PropSpawn": "Lamp"}, **extras))
    lamp_parts(file, marker)
```

### The same from code

There is nothing to say from code: `InstanceOf` is about a file. A copy in code is an
entity with a `Model` ([Copies made in code](#copies-made-in-code-and-props-that-arrive-later)),
as the guard gets its figure:

From `examples/workflow/src/kinds/guard.rs`, lines 65-73:

```rust
entity.insert((
    // What it looks like: the character CH_Guard, spawned under it, with
    // its bones and animations.
    Model::character("Guard"),
// ...
));
```

### What the converter and the loader do

1. **The add-on** (`stamp_instances` in `tools/blender/bevy_ps2_props/core.py`) writes
   `InstanceOf` on each collection instance, and `PropSpawn` on a copy of a prop,
   unless the object's own kind loads that prop itself.
2. **Build**: `drop_instance_copies` in `tools/gltf2scene.py` reads `InstanceOf`, or
   makes the name from `PropSpawn` when there is none. It opens that collection's own
   exported file (in `props/` or `characters/`, beside the level's folder), and takes
   out the object's children that are named like the top-level objects there.
3. `properties_of` leaves `InstanceOf` out of the scene file, so **the loader** never
   sees it.

### Try changing

Each was run on `examples/workflow`, on both copies of the lamp in `make-assets.py`.

| Change | What happens |
|---|---|
| Put `InstanceOf` = `PROP_Lamp` beside `PropSpawn` = `Lamp`, as the add-on does | The same 15 objects in the yard's file and all 38 checks pass: for a prop, `PropSpawn` already says enough |
| `InstanceOf` = `PROP_Lamp` and no `PropSpawn` | The copied objects are left out (15 objects), and nothing is spawned in their place: the two lamps are gone from the game, and 6 checks fail |
| Neither of the two | The converter leaves the copied objects in: 21 objects in the yard's file, and no prop is spawned. Both lamps are there as loose objects with the value of the prop's root: `Lamp.B` has lost its own `Brightness` and `Tint`. 3 checks fail |
| `InstanceOf` = `PROP_Lantern` (no such file) beside `PropSpawn` | The build notes `object 'Lamp.A': PROP_Lantern was not found beside this file, so the objects under it are kept as they are`. The file has 21 objects, and each lamp is there twice: loose, and as the spawned prop |
| Rename the collection in Blender | The instances keep the old name until **Mark copies**, a save or an export writes the new one (the add-on's test does this) |

### Common mistakes

- **`PROP_Lamp was not found beside this file`**: the prop has not been exported yet.
  **Export for bevy-ps2** exports every collection.
- **The lamp is drawn twice**: `InstanceOf` names a collection that has no file, so the
  copied objects stayed, and `PropSpawn` spawned the prop as well.
- **Nothing appears at the instance**: it has `InstanceOf` and neither a `PropSpawn`
  nor a `Kind` that loads a figure.

### Used in

Every example in which `"InstanceOf"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `"InstanceOf"` in `examples/city/assets/levels/LVL_City_0x0.glb` | Written by the add-on on every building, lamp, bin and car placed as a copy, so that a tile's file does not hold their meshes again |

### Limits and messages

- `object 'Lamp.A': PROP_Lamp was not found beside this file, so the objects under it
  are kept as they are`: a note of the converter; the build goes on.
- An instance of a collection that is neither `PROP_` nor `CH_` has no file of its own:
  **Check scene** warns.
- The exporter must have **Include → Custom Properties** on, or the name does not
  arrive.

Next: [Spawners and bots](spawners.md).
