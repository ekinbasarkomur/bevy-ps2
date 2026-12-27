# Properties that name other things

A property rule (`app.property::<T>("Name")`) makes its component the moment an object
gets its properties. That is too early for a component that **names another object**:
the other object may come later in the file and have no entity yet. It is also the
wrong place for a component that needs the game's world to be made (a sound that must
be loaded, the meshes under the object).

`app.property_in_scene::<T>("Name")` is the rule for those. It runs once **every object
of the scene exists**, and it is handed a way to find them by the names they have in
Blender.

Example: [`examples/workflow`](../examples.md#workflow): the first post of the yard
looks for the door.

## The engine's own

In Blender, on the post `Post.A`: `LookFor` = `Door`, `Range` = `12`.

```rust
// examples/workflow/src/lib.rs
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
| `LookFor` = an object | `.property_in_scene::<LineOfSight>("LookFor")` | `LineOfSight::of(that)`; `Range`, `Cone`, `EyeHeight`, `Memory`, `Every`, `Blockers` beside it | [Seeing](../sight.md) |
| `Follow` = an object | `.property_in_scene::<SpringFollow>("Follow")` | `SpringFollow::new(that)` with the offset the two have in Blender; `Stiffness`, `Damping` | [Seeing](../sight.md) |
| `Follow2d` = an object | `.property_in_scene::<Follow2d>("Follow2d")` | `Follow2d::new(that)`; `FollowSpeed` | [2D](../2d.md) |
| `FollowCamera` = an object | `.property_in_scene::<FollowCamera>("FollowCamera")` | `FollowCamera::new(that)`; `CameraDistance`, `CameraHeight` | [Cameras](../camera.md) |
| `MoveRelativeTo` = an object | `.property_in_scene::<MoveRelativeTo>("MoveRelativeTo")` | `MoveRelativeTo(that)` | [Collision](../collision.md) |
| `WalkOn` = on | `.property_in_scene::<WalkOn>("WalkOn")` | `WalkOn(the level the object is in)` | [Levels](../levels.md) |
| `Hurtbox` = an object | `.property_in_scene::<Hurtbox>("Hurtbox")` | `Hurtbox::of(that)` | [Hits](../hits.md) |
| `Hitbox` with `HitOwner` = an object | `.property_in_scene::<Hitbox>("Hitbox")` in place of `.property` | the same `Hitbox`, `.owned_by(that)` | [Hits](../hits.md) |
| `SoundOnHit`, `SoundOnEvent`, `SoundOnEnter` = a sound file | `.property_in_scene::<SoundOnHit>("SoundOnHit")` and so on | the reaction with the sound loaded; a volume beside each, `SoundEvent` for the event | [Hits](../hits.md) |
| `BurstOnHit`, `BurstOnEvent` = the emitter's object | `.property_in_scene::<BurstOnHit>("BurstOnHit")` and so on | the reaction with the emitter's entity; a count beside each, `BurstEvent` for the event | [Hits](../hits.md) |
| `FlashOnHit` = a colour | `.property_in_scene::<FlashOnHit>("FlashOnHit")` | a `FlashOnHit` on every mesh of the object; `FlashSeconds` | [Hits](../hits.md) |

The library of game rules beside the engine has three more, registered by its own
functions and not by a line of this table: `SoundOnDeath` and `BurstOnDeath`
(`rules::death::sound_properties(&mut app)`, `rules::death::burst_properties(&mut app)`)
and `ComeBack` with `ComeBackAt` = an object (`rules::revive::properties(&mut app)`).
[Rules typed in Blender](../rules.md#step-11-rules-typed-in-blender) shows one at work.

Each is in [the one table of properties](../BLENDER.md#every-property-and-name-in-one-table)
with its type and default, and in the add-on's **Add a property** list, where an
object is picked from the scene and a sound from the game's files.

A game that registers none of them has none of their code.

## One of your own

Implement `FromScene` for the component. `scene.named(value)` gives the entity of the
object the property names.

```rust
#[derive(Component)]
struct Guards { whom: Entity, how_near: f32 }

impl FromScene for Guards {
    fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands) {
        // `Guards` = "Gate" in Blender; `HowNear` beside it, or 3 metres.
        if let Some(whom) = scene.named(value) {
            entity.insert(Guards { whom, how_near: all.number("HowNear").unwrap_or(3.0) });
        }
    }
}

app.property_in_scene::<Guards>("Guards")
    .describe(Field::object("Guards").about("What it guards"))
    .describe(Field::number("HowNear", 3.0).unit(Unit::Metres).companion_of("Guards"));
```

`describe` is for the tools: with it the panel shows `Guards` as an object picker and
the converter checks that the name is an object of the file.

| `InScene` gives | |
|---|---|
| `scene.named(value)` | The entity the property's own value names |
| `scene.entity("Gate")` | The entity of any object of the scene, by name (for a companion property that names one) |
| `scene.id()` | The scene the object is in: for an object of a level, the level |

For something the world must give (the engine's sounds do this), queue a command on
the entity and insert the component there:

```rust
entity.queue(move |mut entity: EntityWorldMut| {
    let score = entity.world().resource::<Score>().0;
    entity.insert(StartsWith(score));
});
```

## Or a field of a kind

If the object has a `Kind`, none of this is needed: a kind's `Field::object("Opens")`
arrives in `setup` as an entity already ([A reference to another object](field-object.md)).
Use `property_in_scene` for a component that goes on **any** object, whatever its kind:
the engine's own, or a small one of the game's that many kinds share.

`app.property_object::<T>("Name", make)` is the shortest form of the same thing, for a
component made from the entity alone (`struct Target(Entity)`).

## When it runs

After the property rules and the copies, with the references, before the object's
kind: step 4 of [the order things happen in](order.md). So a kind's `setup` cannot
read these components (nothing can be read in `setup`), and a system that runs in
`Update` of the frame the level arrives sees them, as it sees the kinds' own.

## On a copy of a prop

A name is looked up where it was written. `Follow` = `Hand` on the root of `PROP_Lantern`
finds the prop's own `Hand`. The same property set on **one copy** in the level names
an object of the level. That is the rule of every reference
([Copies](overrides.md), [A reference to another object](field-object.md)).

## Try changing

Each row was tried on `examples/workflow` (`./x pc workflow --release --test`), except the two that say they are from the engine's unit tests.

| Change | What happens |
|---|---|
| `LookFor` = `Dor` on the post | The converter warns while it builds: `LVL_Yard: object 'Post.A': 'LookFor' names 'Dor', and there is no object called that in this file`. The game prints `LookFor: there is no object called 'Dor'`, the post gets no `LineOfSight` (`the post's sight None`), and the check "the post looks for the door" fails: 37 of 38 pass |
| The object that is named comes **after** the one that names it in the file | Nothing: the rule waits for the whole scene. In the yard the door is already after the post; the engine's unit test `a_rule_that_waits_for_the_scene_finds_objects_spawned_after_its_own` does the same with three objects |
| Register with `.property::<LineOfSight>("LookFor")` instead | `the post's sight None`, and that check fails: `Door` is text, and the plain rule wants a number, the layers to look for |
| Delete the line `.property_in_scene::<LineOfSight>("LookFor")` | `the post's sight None`: the post keeps the property and gets no component, and that check fails. The list file no longer marks `LookFor` as registered, which the panel shows under the property as "This game does not read it", with the line to add |
| `Range` = `30` on the post | `the post's sight Some((Entity(62v0), 30.0))`; the check fails only because it expects 12. In Blender the post's ring is 30 m ([Hints](addon-hints.md)) |
| `SoundOnHit` = `sounds/clnag` (a file that is not there) | From the engine's unit test `reactions_that_name_things_from_properties`: one line, `no sound could be loaded from 'sounds/clnag.wav'`, however many objects name it; they get no `SoundOnHit`, and the game runs without the sound |

Next: [The order things happen in](order.md) · [Checks](validation.md)
