# Characters set up in Blender

**Why:** a level designer places a guard in Blender and wants it to be a guard in the
game: this tall, this fast, turning this quickly. Without this page the game's code
would spawn each character at a [spawn point](../levels.md) and repeat those numbers.
With it, a few **custom properties** on an object become the components of
[the character controller](../characters.md#the-character-controller) and of
[moving by intent](intent.md#characters-moved-by-intent), and the game's code holds no
numbers at all.

A custom property is a named value on a Blender object (Object tab → Custom
Properties). [Properties in Blender, components in the game](../blender-properties.md)
explains them from zero; read
[Properties that become components](../blender-properties.md#properties-that-become-components)
first.

On this page:

- [How a property becomes a character](#how-a-property-becomes-a-character): the lines
  a game writes once.
- One section for each property, or family of properties that are set together:
  [`Character`](#the-character-radius-height-step-and-jump-properties) and its sizes,
  [`MoveIntent`](#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) and its
  speeds, [`FaceMovement`](#the-facemovement-property),
  [`Momentum`](#the-momentum-acceleration-deceleration-and-aircontrol-properties) and
  its rates, [`MoveRelativeTo`](#the-moverelativeto-property) and
  [`WalkOn`](#the-walkon-property).
- [Properties that belong elsewhere](#properties-that-belong-elsewhere): `Player`,
  `GroundProbe` and `Lift`.

The example is the hero of [`examples/playground`](../blender/playground.md), whose code
never names him. Some code on this page is quoted from the engine itself and from its unit
tests (which are compiled and run with `cargo test -p bevy_ps2`).

## How a property becomes a character

The engine does not read these properties by itself. A game says once, where it builds
its `App`, which of them it wants. `examples/aim-targets` does this for another
component of the engine's:

From `examples/aim-targets/src/lib.rs`, lines 150-153:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // The properties this game gives meaning to: once, here.
    .property::<AimTarget>("AimTarget")
```

For characters the lines are the same with other names. Each is one rule: "an object
with this property gets this component".

| The line a game writes | An object with the property gets |
|---|---|
| `.property::<Character>("Character")` | a [`Character`](../reference.md#character): the body |
| `.property::<MoveIntent>("MoveIntent")` | a [`MoveIntent`](../reference.md#moveintent): the engine walks it |
| `.property::<FaceMovement>("FaceMovement")` | a [`FaceMovement`](../reference.md#facemovement): it turns the way it goes |
| `.property::<Momentum>("Momentum")` | a [`Momentum`](../reference.md#momentum): its speed builds up and runs out |
| `.property_in_scene::<MoveRelativeTo>("MoveRelativeTo")` | a [`MoveRelativeTo`](../reference.md#moverelativeto): the stick's "up" is away from the object it names |
| `.property_in_scene::<WalkOn>("WalkOn")` | a [`WalkOn`](../reference.md#walkon): it walks on the level it was placed in |

The methods come from the trait [`PropertyApp`](../reference.md#propertyapp)
(`use bevy_ps2::PropertyApp;`). `property_in_scene` is the rule for a component that
needs the rest of the scene (another object, or the scene itself): it runs once every
object of the scene exists ([Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things)).

In Blender, a guard that walks at 3 metres a second and turns slowly is an empty with:

```text
MoveIntent   = on (a ticked box)
WalkSpeed    = 3.0
RunSpeed     = 6.0
CrouchSpeed  = 1.5
FaceMovement = 6.0
```

Three things to know before the sections:

- **The object's origin is where the feet are.** The entity's `Transform` is the
  character's place, as everywhere in this chapter. Put the empty on the floor, not at
  waist height.
- **The object must have no parent that is moved.** The engine takes the entity's
  `Transform` as its place in the world. An object of a level is a child of the entity
  the level was spawned under; that is fine as long as that entity stands at the origin
  unturned (which `Scenes::spawn` gives). Do not parent the object to another object in
  Blender, and do not put it in a prop that is spawned somewhere else.
- **The property makes the body, not the behaviour.** A `MoveIntent` from Blender wants
  nothing: the character stands (and falls to the floor if it was placed above it).
  What it wants is still written by the game
  ([Anyone can write it](intent.md#anyone-can-write-it)). To find "the guards" the game
  gives them a property of its own as well and registers it
  ([Your own properties](../blender-properties.md#your-own-properties)).

With the Blender add-on installed, all of these are offered in its panel under the
group **Characters**, each with its type and default
([The panel](../workflow/addon.md#the-panel)). Without it, add them by hand with "New".

## The `Character`, `Radius`, `Height`, `Step` and `Jump` properties

### What it does

`Character` makes the object a body the character controller can walk: it stops at
walls, climbs steps, falls and lands. The four numbers beside it change the four sizes
a level designer most often wants to change.

### Where to put it in Blender

On an **empty** where the character stands (any object works; a mesh object is also
drawn). Object tab → Custom Properties → New, once for `Character` and once for each
number you want to change. `Character` is best a **Boolean** (a tick box); the four
numbers are **Float**s.

![Blender's Object tab with the Custom Properties panel open on an empty named Start; one property, SpawnPoint, with the text north gate](../images/blender/properties-spawn-point.png)
*The Custom Properties panel, here with another property (`SpawnPoint`). The properties
of this page are added the same way, with the "New" button.*

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Character` | A switch: a ticked box, a number other than 0, or text other than `off`, `no`, `false`, `0` | Not there: no `Character` from this rule | Makes the component |
| `Radius` | Metres, 0 or more | 0.35 | Half the body's width: the ball that walls feel |
| `Height` | Metres, 0 or more | 1.7 | How tall it is: a ceiling this far above the feet stops a jump |
| `Step` | Metres, 0 or more | 0.3 | A ledge this high is stepped onto, and one this far down is walked off without a hop |
| `Jump` | Metres a second, 0 or more | 7.5 | How fast a jump starts: `Jump² ÷ 40` is how high it goes with the usual gravity (1.4 m) |

A number that is left out, or is text, is the default.

### What it becomes in the game

A [`Character`](../reference.md#character) on the object's entity, once the game has
written `.property::<Character>("Character")`. Its `radius`, `height`, `step` and `jump`
are the four numbers; **every other field is the usual one**: the ball shape, `waist`
0.65, `max_slope` 60, `gravity` 20, no ledge guard, `crouch_height` 1.0. A capsule, a
ledge guard or another gravity cannot be asked for from Blender today: for those, the
game changes the component in code after the level is spawned (a system with
`Query<&mut Character, Added<Character>>`).

A `Character` alone is not walked by anything
([the statue of `motor`](intent.md#the-motor-example)). Put
[`MoveIntent`](#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) beside
it, or call `walk` on it yourself.

### Example

The hero of [`examples/playground`](../blender/playground.md), an empty at its feet with
every property of this page:

From `examples/playground/make-assets.py`, lines 205-211:

```python
hero = level.node("Hero", (0, 0, 2), extras={
    "Character": True, "Radius": 0.25, "Height": 1.6, "Step": 0.45, "Jump": 6.0,
    "MoveIntent": True, "WalkSpeed": 3.0, "RunSpeed": 5.0, "FaceMovement": 6.0,
    "Momentum": True, "Acceleration": 12.0, "Deceleration": 18.0, "AirControl": 0.3,
    "Player": 1, "MoveRelativeTo": "Camera", "WalkOn": True,
    "Collider": 0.3, "Layers": HERO, "Mask": 0, "Health": 5, "Invulnerable": 0.4,
})
```

![The add-on's panel for the hero, with the group Characters](../images/playground/hero.png)

The engine's own test hands five others to the rule (`Radius` 0.25, `Height` 1.2, `Step` 0.2,
`Jump` 9) and compares what comes out:

From `crates/bevy_ps2/src/collide.rs`, lines 1839-1855:

```rust
let all = Properties(alloc::vec![
    (String::from("Character"), Value::Number(1.0)),
    (String::from("Radius"), Value::Number(0.25)),
    (String::from("Height"), Value::Number(1.2)),
    (String::from("Step"), Value::Number(0.2)),
    (String::from("Jump"), Value::Number(9.0)),
]);
let small = Character::from_property(&Value::Number(1.0), &all).unwrap();
let usual = Character::default();
let expected = Character {
    radius: 0.25,
    height: 1.2,
    step: 0.2,
    jump: 9.0,
    ..usual
};
assert_eq!(small, expected);
```

(`Properties` is the list of an object's custom properties as the game gets it; a
ticked box arrives as the number 1.)

### The same from code

`examples/hopper` sets the same fields, and two more that have no property, in code:

From `examples/hopper/src/lib.rs`, lines 135-145:

```rust
fn character() -> Character {
    Character {
        radius: RADIUS,
        waist: WAIST,
        height: 1.0,
        step: STEP,
        gravity: GRAVITY,
        jump: JUMP,
        ..Character::default()
    }
}
```

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras` in the glTF
   file.
2. **Build**: `properties_of` in `tools/gltf2scene.py` copies every custom property of
   the object into the scene file: a number as a number, a tick box as 1 or 0, text as
   text. In a game that has a list of its properties
   ([The list file](../workflow/checks.md#the-list-file)), `check_properties` first compares each
   with the engine's table (`tools/engine-properties.json`) and prints a warning for a
   misspelt name or text where a number belongs ([Checks](../workflow/checks.md#checks)).
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads them back as
   [`Value`](../reference.md#value)s.
4. **Spawn**: `Scenes::spawn_under` gives the object's entity a
   [`Properties`](../reference.md#properties) component with all of them. The observer
   that the first registration added (`on_properties` in
   `crates/bevy_ps2/src/properties.rs`) finds the name `Character` among the rules and
   calls this function, which is all there is to it:

From `crates/bevy_ps2/src/collide.rs`, lines 1027-1038:

```rust
impl crate::FromProperty for Character {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let usual = Character::default();
        value.is_on().then_some(Character {
            radius: all.number("Radius").unwrap_or(usual.radius),
            height: all.number("Height").unwrap_or(usual.height),
            step: all.number("Step").unwrap_or(usual.step),
            jump: all.number("Jump").unwrap_or(usual.jump),
            ..usual
        })
    }
}
```

   `value` is the `Character` property itself, `all` the object's other properties.
   The component is on the entity one command flush later, as with any
   `commands.insert`.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the hero. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"Character": False` | The usual body, which `MoveIntent` brings: the kerb is a wall to it, it is wider and taller, and it jumps 1.3 metres high. The four numbers are not read | 19 passed, 4 failed: "the hero stepped up on the kerb of 0.4 metres (its Step is 0.45)", "the wall stopped it a quarter of a metre off, its Radius", "under the roof its head stopped the jump: 2.2 metres less its Height of 1.6", "in the open a Jump of 6 carried it 0.9 metres up" |
| `"Radius": -1` | No width at all: the wall does not stop it. The build warns `LVL_Playground: object 'Hero': 'Radius' is -1, below 0`. | 21 passed, 2 failed: "the wall stopped it a quarter of a metre off, its Radius", and one of the guard, because the script ends on another frame |
| `"Height": "tall"` | The usual height, 1.7: `all.number` gives nothing for text. The build warns `'Height' should be a number, and is the text 'tall'`. | 22 passed, 1 failed: "under the roof its head stopped the jump: 2.2 metres less its Height of 1.6" |
| `Step` taken out | The usual step: the kerb of 0.4 metres is a wall to it | 22 passed, 1 failed: "the hero stepped up on the kerb of 0.4 metres (its Step is 0.45)" |
| `"Jump": 0` | It never leaves the ground | 20 passed, 3 failed: the two hops, and the pace in the air |

### Common mistakes

- **The property is there and nothing happens**: the game did not register it, or the
  name is spelt differently (`character`, `Charactor`): names are compared exactly.
- **The character hangs in the air and never moves**: `Character` alone is only a body.
  Add `MoveIntent`.
- **It sinks to its waist in the floor**: the object's origin is at its middle. The
  origin is where the feet are.
- **The numbers do nothing**: `Character` is off or missing. A `MoveIntent` on the same
  object still brings a `Character`, but the usual one: the four numbers are read only
  by the `Character` rule.
- **It should be a capsule**: not from Blender. Change `shape` in code.

### Used in

Every example in which `"Character"`, `"Radius"`, `"Height"` or `"Step"` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"Character"` at `examples/playground/make-assets.py` line 206; `"Radius"` at line 206; `"Height"` at line 206; `"Step"` at line 206 | The hero: a quarter of a metre wide each way, 1.6 tall, up a step of 0.45 |

### Limits and messages

- Console status: **passed on a console**, in `playground`
  (28 December 2026).
- Neither the converter nor the engine prints anything for a `Character` that nobody
  registered: the property stays in the entity's `Properties` and nothing reads it.
- The rule acts when the entity is given its properties (at the spawn). To change a
  character later, change the component.
- In a game with a [list file](../workflow/checks.md#the-list-file) the build warns about a
  number below 0 (`'Radius' is -1, below 0`).

## The `MoveIntent`, `WalkSpeed`, `RunSpeed` and `CrouchSpeed` properties

### What it does

`MoveIntent` hands the object to the engine's walk: from then on it moves by what its
[`MoveIntent`](intent.md#characters-moved-by-intent) component says it wants. The three
numbers are its speeds.

### Where to put it in Blender

On the object that is the character: an empty with its origin on the floor. Object tab
→ Custom Properties → New. `MoveIntent` is a **Boolean**; the speeds are **Float**s.
`Character` beside it is only needed to change the body's sizes.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `MoveIntent` | A switch: a ticked box, a number other than 0, or text other than `off`, `no`, `false`, `0` | Not there: no `MoveIntent` from this rule | Makes the component, and with it a `Character` of the usual sizes and a `CharacterState` unless the entity has them |
| `WalkSpeed` | Metres a second, 0 or more | 4.0 | The speed at full stick |
| `RunSpeed` | Metres a second, 0 or more | 6.5 | The speed while the intent's `run` is on |
| `CrouchSpeed` | Metres a second, 0 or more | 2.5 | The speed while crouched |

A number that is left out, or is text, is the default.

### What it becomes in the game

A [`MoveIntent`](../reference.md#moveintent) that wants nothing yet (`wish` zero, no
run, jump or crouch), with the three speeds, once the game has written
`.property::<MoveIntent>("MoveIntent")`. The engine starts walking the entity at once:
it finds the floor and stands. Which level it walks on is found as for any `MoveIntent`
([Which level](intent.md#which-level)).

### Example

The hero of `examples/playground` is quoted [above](#example): `"MoveIntent": True`,
`"WalkSpeed": 3.0`, `"RunSpeed": 5.0`. The guard at the top of this page reads, in Blender:

```text
MoveIntent  = on
WalkSpeed   = 3.0
RunSpeed    = 5.0
CrouchSpeed = 1.5
```

and the engine's test of the rule says what that becomes:

From `crates/bevy_ps2/src/motor.rs`, lines 1791-1800:

```rust
let all = Properties(vec![
    (String::from("WalkSpeed"), Value::Number(3.0)),
    (String::from("RunSpeed"), Value::Number(5.0)),
    (String::from("CrouchSpeed"), Value::Number(1.5)),
]);
let on = Value::Number(1.0);
let intent = MoveIntent::from_property(&on, &all).unwrap();
assert_eq!(intent, MoveIntent::default().speeds(3.0, 5.0, 1.5));
let plain = MoveIntent::from_property(&on, &Properties::default());
assert_eq!(plain, Some(MoveIntent::default()));
```

### The same from code

The patrol of `examples/motor`:

From `examples/motor/src/lib.rs`, lines 353-361:

```rust
let walker = commands
    .spawn((
        Cast::Patrol,
        Patrol::default(),
        MoveIntent::default().speeds(3.0, 6.0, 1.5),
        FaceMovement { turn_speed: 6.0 },
        Transform::from_translation(ROUTE[0].0),
    ))
    .id();
```

### What the converter and the loader do

The path is the one of [`Character`](#what-the-converter-and-the-loader-do): export,
`properties_of`, `parse`, `Scenes::spawn_under`, `on_properties`. The function at its
end is `MoveIntent::from_property` in `crates/bevy_ps2/src/motor.rs`:

From `crates/bevy_ps2/src/motor.rs`, lines 994-1004:

```rust
impl crate::FromProperty for MoveIntent {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let usual = MoveIntent::default();
        value.is_on().then_some(MoveIntent {
            walk_speed: all.number("WalkSpeed").unwrap_or(usual.walk_speed),
            run_speed: all.number("RunSpeed").unwrap_or(usual.run_speed),
            crouch_speed: all.number("CrouchSpeed").unwrap_or(usual.crouch_speed),
            ..usual
        })
    }
}
```

Inserting the component is what puts the engine's walking job to work (its `on_add`
hook), so a game whose levels have no `MoveIntent` object pays nothing for the rule.

### Try changing

Run on `examples/motor` (`./x pc motor --release --test`, 16 checks). The edit, once:
add `use bevy_ps2::PropertyApp;`; after `.add_plugins(Ps2Plugin)` add
`.property::<MoveIntent>("MoveIntent").property::<FaceMovement>("FaceMovement")`; and in
the patrol's spawn replace the two lines `MoveIntent::default().speeds(3.0, 6.0, 1.5),`
and `FaceMovement { turn_speed: 6.0 },` by a list of properties as a level would bring
them: `bevy_ps2::Properties(vec![(String::from("MoveIntent"), Value::Number(1.0)),
(String::from("WalkSpeed"), Value::Number(3.0)), (String::from("RunSpeed"),
Value::Number(6.0)), (String::from("CrouchSpeed"), Value::Number(1.5)),
(String::from("FaceMovement"), Value::Number(6.0))]),`. Each row changes that list.

| Change | What you see | What the checks report |
|---|---|---|
| The list as it is | The patrol walks its round as before: the property is the component | All 16 pass |
| `WalkSpeed` as text (`"fast"`) | The usual 4 metres a second instead of 3: `all.number` gives nothing for text, and nothing is printed | All 16 pass |
| `WalkSpeed` taken out | The same 4 metres a second | All 16 pass |
| `MoveIntent` = 0 | The switch is off: no `MoveIntent`, the patrol stands where it was spawned | No verdict: the checking system waits for a patrol with a `MoveIntent`, and the time limit ends the run |
| The two `.property::<..>(..)` calls taken out | The same: the names mean nothing to the game, the values wait in `Properties` | No verdict: the checking system waits for a patrol with a `MoveIntent`, and the time limit ends the run |

On the hero of `examples/playground` (23 checks):

| Change | What you see | What the checks report |
|---|---|---|
| `"WalkSpeed": "fast"` | The usual 4 metres a second instead of 3. The build warns `LVL_Playground: object 'Hero': 'WalkSpeed' should be a number, and is the text 'fast'`. | 20 passed, 3 failed: the camera and the drone are left behind a little farther |
| `"MoveIntent": False` | It still walks, at the usual 4: `FaceMovement` and `Momentum` beside it bring a `MoveIntent` of their own. To make a statue, take those out as well | The same three |

### Common mistakes

- **Nobody moves**: the rule was not registered; or two loaded levels have collision
  and the object has no [`WalkOn`](#the-walkon-property).
- **It stands and does nothing**: that is a `MoveIntent` nobody writes. The game's
  system (or a `MoveFromAction`, see [Input](../input.md)) says what it wants.
- **It runs at walking speed**: `RunSpeed` counts only while the intent's `run` is on.
- **`Walkspeed` or `walk_speed`**: names are compared exactly, and a number the rule
  does not find is the default without a word.

### Used in

Every example in which `"MoveIntent"`, `"WalkSpeed"`, `"RunSpeed"` or `"CrouchSpeed"` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `"RunSpeed"` at `examples/city/src/kinds/player.rs` line 31 | Not from Blender: a field of the player's kind has the same name |
| [`playground`](../blender/playground.md#the-playground-example) | `"MoveIntent"` at `examples/playground/make-assets.py` line 207; `"WalkSpeed"` at line 207; `"RunSpeed"` at line 207 | The hero: 3 metres a second, 5 when he runs |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"WalkSpeed"` at `examples/workflow/make-assets.py` line 285 | A wrong object: a field of the guard on a crate, which the build reports |

### Limits and messages

- Console status: **passed on a console**, in `playground`
  (28 December 2026).
- Nothing is printed for a property nobody registered.
- The entity's `Transform` is taken as its place in the world: see the three things to
  know [at the top](#how-a-property-becomes-a-character).

## The `FaceMovement` property

### What it does

The character turns about the upright axis until its front (its −z, the front of a
model from Blender) points the way it goes, instead of sliding about facing one way.

### Where to put it in Blender

On an object that has `MoveIntent`. Object tab → Custom Properties → New. A **Boolean**
for the usual turning speed, or a **Float** for a speed of your own.

### Value and default

| | |
|---|---|
| Value | A ticked box (it arrives as 1): the usual 10 radians a second, half a turn in a third of a second. Any other number above 0: that many radians a second. Text other than `off`, `no`, `false`, `0`: the usual 10 |
| Default | Not there: the character never turns. 0, an unticked box or `off` is the same |

Because a ticked box and the number 1 are the same thing in the scene file, exactly
1 radian a second cannot be asked for: write 1.01.

### What it becomes in the game

A [`FaceMovement { turn_speed }`](../reference.md#facemovement), once the game has
written `.property::<FaceMovement>("FaceMovement")`. What it does is under
[Relative to the camera, and facing](intent.md#relative-to-the-camera-and-facing).

### Example

The hero of `examples/playground` has `"FaceMovement": 6.0` ([quoted above](#example)). The engine's test:

From `crates/bevy_ps2/src/motor.rs`, lines 1801-1807:

```rust
// A switch is the usual turning; another number is radians a second.
assert_eq!(
    FaceMovement::from_property(&on, &all),
    Some(FaceMovement::default())
);
let slow = FaceMovement::from_property(&Value::Number(6.0), &all);
assert_eq!(slow, Some(FaceMovement { turn_speed: 6.0 }));
```

### The same from code

From `examples/motor/src/lib.rs`, lines 357-358:

```rust
MoveIntent::default().speeds(3.0, 6.0, 1.5),
FaceMovement { turn_speed: 6.0 },
```

### What the converter and the loader do

The same path as [`Character`](#what-the-converter-and-the-loader-do), ending in
`FaceMovement::from_property`:

From `crates/bevy_ps2/src/motor.rs`, lines 1009-1016:

```rust
impl crate::FromProperty for FaceMovement {
    fn from_property(value: &crate::Value, _: &crate::Properties) -> Option<Self> {
        value.is_on().then_some(match value.number() {
            Some(speed) if speed > 0.0 && speed != 1.0 => FaceMovement { turn_speed: speed },
            _ => FaceMovement::default(),
        })
    }
}
```

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the hero, who has 6. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"FaceMovement": True`, a ticked box, or `-4` | The usual 10 radians a second: only a number above 0 that is not 1 is taken as a speed | 22 passed, 1 failed: "it turned the way it went, 6 radians a second at most" |
| `"FaceMovement": 0` | No `FaceMovement`: it slides about facing one way | The same one |

On `examples/motor`, with the edit described under
[the `MoveIntent` family](#try-changing-1), `FaceMovement` = 6.0 is the same as the component
in its code: all 16 pass.

### Common mistakes

- **It does not turn**: the object has no `MoveIntent` (a `FaceMovement` alone is read
  by nothing), or the rule was not registered.
- **It turns at 10 though the property says 1**: 1 is "on". See above.
- **The model walks backwards**: its front in Blender is not −Y (which becomes the
  game's −z). Turn the model under the object, not the object.

### Used in

Every example in which `"FaceMovement"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"FaceMovement"` at `examples/playground/make-assets.py` line 207 | The hero: 6 radians a second |

## The `Momentum`, `Acceleration`, `Deceleration` and `AirControl` properties

### What it does

The character's speed changes at a rate instead of at once: it needs a moment to get
going and glides to a stop
([Speed that builds up and runs out](moves.md#speed-that-builds-up-and-runs-out-momentum)).

### Where to put it in Blender

On an object that has `MoveIntent` (alone, `Momentum` brings a `MoveIntent` with the
usual speeds). Object tab → Custom Properties → New. `Momentum` is a **Boolean**; the
three numbers are **Float**s.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Momentum` | A switch: a ticked box, a number other than 0, or text other than `off`, `no`, `false`, `0` | Not there: speed changes at once | Makes the component |
| `Acceleration` | Metres a second gained each second, 0 or more | 20 | How fast it reaches its speed while it wishes to go somewhere |
| `Deceleration` | Metres a second lost each second, 0 or more | 30 | How fast it stops while it wishes to stand |
| `AirControl` | A share, 0 or more | 1 | What both rates are multiplied by while the feet are off the ground: 0 does not steer in the air |

### What it becomes in the game

A [`Momentum`](../reference.md#momentum) with those rates, standing (`velocity` zero),
once the game has written `.property::<Momentum>("Momentum")`.

### Example

The hero of `examples/playground` has all four ([quoted above](#example)). A character with
two of them:

```text
Momentum     = on
Acceleration = 12.0
AirControl   = 0.25
```

The engine's test hands these to the rule; `Deceleration`, left out, is the usual 30:

From `crates/bevy_ps2/src/motor.rs`, lines 1808-1817:

```rust
// Momentum, with its rates beside it.
let rates = Properties(vec![
    (String::from("Acceleration"), Value::Number(12.0)),
    (String::from("AirControl"), Value::Number(0.25)),
]);
let momentum = Momentum::from_property(&on, &rates).unwrap();
assert_eq!(
    momentum,
    Momentum::new(12.0, Momentum::default().deceleration).with_air(0.25)
);
```

### The same from code

From `examples/moves/src/lib.rs`, lines 371-378:

```rust
let heavy = commands
    .spawn((
        Cast::Heavy,
        MoveIntent::default(),
        Momentum::new(GAIN, LOSS),
        Transform::from_translation(HEAVY_START),
    ))
    .id();
```

### What the converter and the loader do

The same path as [`Character`](#what-the-converter-and-the-loader-do), ending in
`Momentum::from_property`:

From `crates/bevy_ps2/src/motor.rs`, lines 1022-1032:

```rust
impl crate::FromProperty for Momentum {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let usual = Momentum::default();
        value.is_on().then_some(Momentum {
            acceleration: all.number("Acceleration").unwrap_or(usual.acceleration),
            deceleration: all.number("Deceleration").unwrap_or(usual.deceleration),
            air: all.number("AirControl").unwrap_or(usual.air),
            ..usual
        })
    }
}
```

The first `Momentum` (or `MoveOverride`, or `MovePush`) of a game swaps the walking job
for the one that reads them ([what that costs](moves.md#what-it-costs)).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the hero, who has 12, 18 and 0.3. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"AirControl": 0` | It cannot change its way in the air: both rates are multiplied by 0 there, so it lands farther on | 19 passed, 4 failed: "its pace built up by 12 and fell by 18 metres a second each second, in the air by 0.3 of it", and the camera and the drone, which come later |
| `"Acceleration": 0` | It never gets going: no speed is gained. It turns on the spot | 15 passed, 8 failed: everything it should have walked to |
| `"Momentum": 0` | No `Momentum`: it is at its speed at once | 22 passed, 1 failed: the pace |

On `examples/motor`, with the edit described under
[the `MoveIntent` family](#try-changing-1) and `.property::<bevy_ps2::Momentum>("Momentum")`
registered, `Momentum` = 1 lets the patrol start and stop over a moment: all 16 pass.

### Common mistakes

- **The rates do nothing**: `Momentum` itself is off or missing; the three numbers are
  read only by its rule.
- **It slides past where it should stop**: `Deceleration` is low. A patrol that heads
  for places needs a high one, or none.

### Used in

Every example in which `"Momentum"`, `"Acceleration"`, `"Deceleration"` or `"AirControl"`
is found (looked for by `tools/doc-page.py index` in every example's code, asset scripts
and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"Momentum"` at `examples/playground/make-assets.py` line 208; `"Acceleration"` at line 208; `"Deceleration"` at line 208; `"AirControl"` at line 208 | The hero: 12 up, 18 down, 0.3 of it in the air |

## The `MoveRelativeTo` property

### What it does

Makes "up" on the stick mean "away from that object", a camera mostly, instead of
along the world's −z
([Relative to the camera, and facing](intent.md#relative-to-the-camera-and-facing)).

### Where to put it in Blender

On an object that has `MoveIntent`. Object tab → Custom Properties → New, of type
**String**: the name of another object of the same scene, exactly as the outliner shows
it. With the add-on the object is picked from a list
([an object field](../workflow/fields.md#a-reference-to-another-object)).

### Value and default

| | |
|---|---|
| Value | Text: the name of an object in the same scene |
| Default | Not there: forwards is the world's −z. A number, a tick box or empty text gives nothing either |

### What it becomes in the game

A [`MoveRelativeTo(entity)`](../reference.md#moverelativeto) holding the entity of the
named object, once the game has written
`.property_in_scene::<MoveRelativeTo>("MoveRelativeTo")`. For a camera object that
carries a `FollowCamera` (see [Cameras](../camera.md)) the direction is taken from
where that camera has been told to be; for any other object it is the way the object
faces.

### Example

The hero of `examples/playground` has it ([quoted above](#example)). In Blender, on the
player's empty, with a camera object called `Camera` in the same collection:

```text
MoveRelativeTo = Camera
```

The engine's test places the rule on a walker in a scene whose only named object is
`Camera`. A name that is not there gives no component; the right one gives the
camera's entity:

From `crates/bevy_ps2/src/motor.rs`, lines 1843-1861:

```rust
place_for_test::<MoveRelativeTo>(
    &mut world,
    walker,
    "MoveRelativeTo",
    &name("Eye"),
    &[("Camera", camera)],
);
assert!(world.get::<MoveRelativeTo>(walker).is_none());
place_for_test::<MoveRelativeTo>(
    &mut world,
    walker,
    "MoveRelativeTo",
    &name("Camera"),
    &[("Camera", camera)],
);
assert_eq!(
    world.get::<MoveRelativeTo>(walker).map(|to| to.0),
    Some(camera)
);
```

### The same from code

From `examples/motor/src/lib.rs`, line 350:

```rust
commands.entity(player).insert(MoveRelativeTo(camera));
```

### What the converter and the loader do

1. **Export** and **build** as for [`Character`](#what-the-converter-and-the-loader-do):
   the name travels as text. In a game with a list file the build warns when no object
   of the file has that name.
2. **Spawn**: `Scenes::spawn_under` first makes an entity for every object of the
   scene. Then the rules that need the scene run (`refer` in
   `crates/bevy_ps2/src/properties.rs`), and call:

From `crates/bevy_ps2/src/motor.rs`, lines 1036-1047:

```rust
impl crate::FromScene for MoveRelativeTo {
    fn from_scene(
        value: &crate::Value,
        _: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(target) = scene.named(value) {
            entity.insert(MoveRelativeTo(target));
        }
    }
}
```

   `scene.named` looks the text up among the scene's objects.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the hero, who has `Camera`. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"MoveRelativeTo": "Eye"`, a name no object has | No component: forwards is −z, whatever the camera does. The build warns, and the game prints `MoveRelativeTo: there is no object called 'Eye'` | 22 passed, 1 failed: "the stick of controller 1, pushed up, moved it away from the camera" |
| `"MoveRelativeTo": "Swinger"`, an object of the prop's file | Not found, with the same two lines: the rule looks only among the objects of the hero's own file | The same one |
| `"MoveRelativeTo": 3` | No component: only text names an object. The build warns `LVL_Playground: object 'Hero': 'MoveRelativeTo' should be text, and is 3`. | 22 passed, 1 failed: "the stick of controller 1, pushed up, moved it away from the camera" |
| `"MoveRelativeTo": "Wall"`, an ordinary object | Forwards is the way that object faces (its −z), wherever it stands | The same one |

When the object named is despawned later, forwards is the world's −z again (`axes` in
`crates/bevy_ps2/src/motor.rs`).

### Common mistakes

- **The stick steers by the world**: the rule was registered with `.property`, not
  `.property_in_scene` (that does not compile), the name is misspelt (look for the
  printed line), or the game's camera is made in code and has no object in the scene.
- **Up on the stick is not away from the picture**: the property names the camera
  *object* of the level, but the game looks through another camera.

### Used in

Every example in which `"MoveRelativeTo"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"MoveRelativeTo"` at `examples/playground/make-assets.py` line 209 | The hero: `Camera` |

## The `WalkOn` property

### What it does

Says which level the character walks on when several are loaded at once: the one the
object was placed in. Without it a character looks for "the one level there is", and
with two it would stand still ([Which level](intent.md#which-level)).

### Where to put it in Blender

On an object of a **level** that has `MoveIntent`. Object tab → Custom Properties →
New, a **Boolean**.

### Value and default

| | |
|---|---|
| Value | A switch: a ticked box, a number other than 0, or text other than `off`, `no`, `false`, `0` |
| Default | Not there: the level is found by itself (the level in play, or else the one loaded scene with collision) |

### What it becomes in the game

A [`WalkOn(scene)`](../reference.md#walkon) holding the scene the object is in, once
the game has written `.property_in_scene::<WalkOn>("WalkOn")`. The same component also
tells the engine's line of sight which level's walls to look through
([Seeing](../sight.md)).

### Example

In Blender: `WalkOn = on`. The hero, the drone and the boulder of `examples/playground` have
it, because the example keeps two levels in memory. The engine's test places the
rule on two entities of a scene (number 7 in the test) with the property on and off:

From `crates/bevy_ps2/src/level_ref.rs`, lines 169-177:

```rust
let set =
    |value: f32| Properties(alloc::vec![(String::from("WalkOn"), Value::Number(value))]);
place_for_test::<WalkOn>(&mut world, walker, "WalkOn", &set(1.0), &[]);
assert_eq!(
    world.get::<WalkOn>(walker).map(|on| on.0),
    Some(SceneId::for_test(7))
);
place_for_test::<WalkOn>(&mut world, other, "WalkOn", &set(0.0), &[]);
assert!(world.get::<WalkOn>(other).is_none());
```

### The same from code

No example names `WalkOn` in its code: each has one level. In code it is one more
component in the spawn, `WalkOn(level)`, where `level` is the `SceneId` that
`Scenes::load_level` or `Scenes::add_collision` returned. The nearest real code is the
line that makes such an id in `examples/walker`:

From `examples/walker/src/lib.rs`, lines 260-261:

```rust
let level = scenes.add_collision(Collision::from_triangles(triangles));
commands.insert_resource(Level(level));
```

### What the converter and the loader do

The path of [`MoveRelativeTo`](#what-the-converter-and-the-loader-do-4): the rules that
need the scene run once every object exists, and call:

From `crates/bevy_ps2/src/level_ref.rs`, lines 88-99:

```rust
impl crate::FromScene for WalkOn {
    fn from_scene(
        value: &crate::Value,
        _: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if value.is_on() {
            entity.insert(WalkOn(scene.id()));
        }
    }
}
```

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the hero. The example loads two levels, `Playground` and a far-off `Annexe`. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"WalkOn": False` on the hero | No level is found for it: it hangs where it is and never moves | 13 passed, 10 failed: everything the hero should have done |
| `WalkOn` taken out of the drone | The same for a [`GroundProbe`](../sight/ground.md#the-groundprobe-and-lift-properties): it finds no ground | 22 passed, 1 failed: "it knows how high it is, and the boulder that it is 0.7 metres in the ground" |
| `src/lib.rs`: only the level `Playground` loaded | No difference: `WalkOn` names the level that would be found anyway | All 23 pass |
| The same, and `WalkOn` taken out of the hero | Still no difference: there is one level | All 23 pass |

On an object of a prop or a character file the component names that file, which has no
collision: the character stands still. Use it on objects of levels.

### Common mistakes

- **With `WalkOn` it stopped walking**: the object is not in a level's file (see the
  fourth row), or that level has no `COL_` collection
  ([Level collision from Blender](../collision.md#level-collision-from-blender)).
- **Registered with `.property`**: it does not compile; `WalkOn` needs the scene, so
  the rule is `.property_in_scene`.

### Used in

Every example in which `"WalkOn"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"WalkOn"` at `examples/playground/make-assets.py` line 209 | The hero, the drone and the boulder: the example keeps two levels in memory |

## Properties that belong elsewhere

Three properties are often put on the same object as the ones above, and are explained
with the component that reads them:

| Property | Its component | Where it is explained |
|---|---|---|
| `Player` (1 or 2) | `PlayerInput`: the controller in that port fills the object's actions | [Input](../input.md) |
| `GroundProbe` (metres to look down) and `Lift` beside it | `GroundProbe`: the ground under the object is kept in a component | [Seeing](../sight.md) |

A player on foot from Blender is `MoveIntent` and `Player` on the object, and one more
component in code, `MoveFromAction`, which writes the intent from the actions
([the `actors` example](intent.md#the-actors-example)).

## Related chapters

- [Properties in Blender, components in the game](../blender-properties.md): custom
  properties from zero, and rules of your own.
- [Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things): every rule of the
  `property_in_scene` kind.
- [Characters moved by intent](intent.md#characters-moved-by-intent) and
  [Moves that are not a walk](moves.md): what the components made here do.
- [Levels](../levels.md): spawn points, the other way to say where a character starts.
