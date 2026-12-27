# Aim assist by property

[Aim assist](assist.md#aim-assist) wants a list of points every frame. The usual way needs no
list anywhere: put a component on whatever may be aimed at, another on the camera, and
read the help off the camera. The engine finds the targets itself, and a level made in
Blender can mark them with a custom property.

| Component | On | What it is |
|---|---|---|
| [`AimTarget`](../reference.md#aimtarget) `{ priority, offset }` | anything that may be aimed at | `priority` is added to its score; `offset` is where on it to aim, from its origin in its own space (a figure's chest) |
| [`AimAssist`](../reference.md#aimassist) `{ assist, from, priority, stick, level }` | the camera, or any entity that aims | the [`Assist`](assist.md#settings-and-defaults) settings; where it looks from; what a step of priority is worth; the lead the last target keeps; a level whose walls hide targets |
| [`AimHelp`](../reference.md#aimhelp) `{ turn, slow, target }` | the same entity; the engine adds it | this frame's help: add `turn` to the yaw and pitch, multiply the stick by `slow`; `target` is the entity that helps |

## The smallest working code

`examples/aim-targets` loads a small shooting range whose objects carry the property
`AimTarget`, as Blender would export them. Three things make the assist work. First,
once, the game says that the property becomes the component
([Properties in Blender, components in the game](../blender-properties.md)):

From `examples/aim-targets/src/lib.rs`, lines 150-155:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        // The properties this game gives meaning to: once, here.
        .property::<AimTarget>("AimTarget")
        .property::<Points>("Points")
        .property_with("Team", |value, _| Some(Team(String::from(value.text()?))))
```

Second, the camera carries an `AimAssist`:

From `examples/aim-targets/src/lib.rs`, lines 181-195:

```rust
    // The camera aims from its own transform (set from the look every frame).
    commands.spawn((
        Main,
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_translation(EYE),
        AimAssist {
            assist: ASSIST,
            level: Some(range),
            ..AimAssist::default()
        },
    ));
```

Third, each frame the game adds the camera's `AimHelp` to its own angles:

From `examples/aim-targets/src/lib.rs`, lines 317-323:

```rust
    let help = main.single().copied().unwrap_or(AimHelp::NONE);
    let test = test_at(stats.frame);
    if test.is_none_or(|(_, test, ..)| test != Test::Shake) {
        look.yaw += help.turn.x;
        look.pitch += help.turn.y;
    }
    look.slow = help.slow;
```

(`main` is a `Query<&AimHelp, With<Main>>`. The `if` is the example's own: in one of
its tests it only watches which target helps and does not let the view be turned.)

What runs when:

- The engine's job runs once a frame **after** the game's `Update`, when every
  entity's place is known. For each `AimAssist` it walks every entity that has an
  `AimTarget` and a `GlobalTransform` and writes the `AimHelp`. The game reads it in
  its next `Update`: the help is one frame old, which at a tenth of the angle a frame
  cannot be seen.
- The first `AimAssist` a game makes puts that job on the engine's list. A game
  without one has none of this code.
- The `AimHelp` is added by the engine when the `AimAssist` is (by a command, so it is
  there from the next time commands are applied). That is why the example reads it with
  `unwrap_or(AimHelp::NONE)` rather than expecting it on the first frame.
- Taking `AimTarget` off an entity (it died, it became a friend) stops its help from
  the next frame. Taking `AimAssist` off the camera sets its `AimHelp` back to
  `AimHelp::NONE` at once.

From `examples/aim-targets/src/lib.rs`, lines 277-294:

```rust
        if test == Test::Remove
            && stats.frame == REMOVE
            && let Some((entity, _, _, Some(target))) = left
        {
            story.taken = Some(*target);
            commands.entity(entity).remove::<AimTarget>();
        }
        if test == Test::Remove
            && stats.frame == RESTORE
            && let (Some((entity, ..)), Some(target)) = (left, story.taken)
        {
            commands.entity(entity).insert(target);
        }
        if test == Test::NoAssist && stats.frame == from {
            for camera in &main {
                commands.entity(camera).remove::<AimAssist>();
            }
        }
```

![A view over a green floor: two figures of a post and a block; the nearer one in the middle is grey, the further one just right of it is orange; the text reads TEST PRIORITY, TARGET BOSS, TURN -1.9 +0.0, SLOW 0.60](../images/aim/priority.png)
*`aim-targets` in its priority test: the view began 0.01 radians from `Grunt` (grey, in
front), but `Boss` has `AimTarget` = 3, so `Boss` helps (and is painted orange) and the
view turns towards it.*

## Where it looks from: `AimFrom`

`AimAssist::from` says which eye and which angles the assist works on:

- **`AimFrom::Transform`** (the default): the entity's own place and the way its −z
  axis points, from its `GlobalTransform`. Right for a camera whose `Transform` is set
  from its angles every frame, as in the example. An entity without a `GlobalTransform`
  gets no help.
- **`AimFrom::Angles { eye, yaw, pitch }`**: angles the game writes each frame. A
  camera that eases towards its angles must use this, with the angles it is told to
  have ([why](assist.md#give-it-the-angles-the-camera-is-told-to-have)). The entity then needs
  neither a camera nor a transform.

The example has a second aiming entity of that kind, to compare with the camera:

From `examples/aim-targets/src/lib.rs`, lines 196-208:

```rust
    commands.spawn((
        Plain,
        AimAssist {
            assist: ASSIST,
            stick: 0.0,
            from: AimFrom::Angles {
                eye: EYE,
                yaw: 0.0,
                pitch: 0.0,
            },
            ..AimAssist::default()
        },
    ));
```

From `examples/aim-targets/src/lib.rs`, lines 342-348:

```rust
    for mut aim in &mut plain {
        aim.from = AimFrom::Angles {
            eye: EYE,
            yaw: look.yaw,
            pitch: look.pitch,
        };
    }
```

## Priority and stickiness

Each target in the cone has a score: its closeness as in
[How the target is chosen](assist.md#how-the-target-is-chosen) (0 to 1), plus its `priority`
times the camera's `priority`, plus the camera's `stick` if it is the target that
helped last frame. The highest score helps.

- **Priority.** With the camera's `priority` at 1 (the default), a target one step
  higher beats any target one step lower anywhere in the cone, because closeness is
  never worth more than 1: a boss before its guards, an enemy before a crate. At 0.2,
  priority only settles between targets about equally close. At 0 it does nothing.
- **Stickiness.** Picture two targets side by side with the view between them. Without
  a lead the help goes to whichever is a hair nearer the middle, and a small shake of
  the stick flips it every frame: the turn jerks one way, then the other. With `stick`
  at 0.25 the target that has the help keeps it until another scores a quarter better.
  0 switches it off.

Underneath is [`Assist::help_scored`](../reference.md#assist)`(eye, yaw, pitch, targets,
level, seconds)`, whose targets are pairs of a point and a bonus. It is `Assist::help`
with priorities and leads of your own, for a game that keeps its own list; with every
bonus 0 it chooses exactly as `help` does.

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AimTarget::priority` | 0 in code (`AimTarget::default()`); the property's value from Blender (a ticked box is 1) | Each step adds the camera's `priority` to the target's score. Negative is allowed (a crate) |
| `AimTarget::offset` | zero | Where on the entity to aim, from its origin, in its own space: it turns and scales with the entity |
| `AimAssist::assist` | `Assist::default()` | Cone, pull, slow-down, reach, preference |
| `AimAssist::from` | `AimFrom::Transform` | Where it looks from |
| `AimAssist::priority` | 1.0 | What one step of a target's priority adds to its score |
| `AimAssist::stick` | 0.25 | The lead of the target that helped last frame; 0 switches it off |
| `AimAssist::level` | `None` | A level (the [`SceneId`](../reference.md#sceneid) from loading it) whose collision hides targets |
| `AimHelp` | `AimHelp::NONE` | `turn`, `slow`, `target` (an `Option<Entity>`) |

## Try changing

Edits to `examples/aim-targets/src/lib.rs`; the example has 11 checks. Changes to the
two properties themselves are under [The `AimTarget` property](#try-changing-1) and
[The `AimHeight` property](#try-changing-2).

| Change | What you see | What the checks report |
|---|---|---|
| Do not register the property: remove the line `.property::<AimTarget>("AimTarget")` | Nothing is ever orange and the text reads TARGET NONE: no object has the component | 3 passed, 8 failed: every check but the game's own properties, "an object without AimTarget is never helped" and "something was drawn" |
| No priority: add `priority: 0.0,` to the camera's `AimAssist` | In the priority test `Grunt`, nearer the middle, helps instead of `Boss` (the picture below) | 9 passed, 2 failed: "a higher priority wins over a target nearer the middle", "and draws the view across to itself, never past it" |
| No stickiness: add `stick: 0.0,` to the camera's `AimAssist` | Between the twins the orange jumps from one to the other every frame | 10 passed, 1 failed: "with stickiness the help stays on one of two equal targets while the view shakes" |
| A shake larger than the lead: `const SHAKE: f32 = 0.004;` becomes `0.04` | The same flicker, with the stickiness left at 0.25: each swing of the view now puts the other twin more than a quarter of the cone's score ahead | The same check fails |
| Give the second entity a lead too: in `Plain`'s `AimAssist`, `stick: 0.0` becomes `stick: 0.25` | Nothing on screen (only the camera's target is painted) | "without it the help flips between them every frame" fails: `Plain` then keeps its twin as the camera does. Decided in `aim` (`crates/bevy_ps2/src/aim.rs`), which adds `stick` to last frame's target |

![The same view as above, but now the nearer figure in the middle is orange and the further one is red; the text reads TEST PRIORITY, TARGET GRUNT, TURN +0.4 +0.0](../images/aim/priority-off.png)
*The same frame with `priority: 0.0` on the camera: `Boss` keeps its own red, and
`Grunt`, nearer the middle, helps.*

## Common mistakes

- **Nothing is ever helped**: the property was not registered
  (`.property::<AimTarget>("AimTarget")`), so no object has the component; or the
  camera has no `AimAssist`; or the game never adds `AimHelp::turn` to its angles.
- **Targets made in code lose to targets from Blender**: a ticked `AimTarget` box
  arrives as priority 1, while `AimTarget::default()` is priority 0. Give both the same
  number.
- **A priority of 0 set in Blender makes no target**: 0 is a switch that is off. For an
  ordinary target tick the box (priority 1) or give a small number.
- **The help flips between two targets**: `stick` is 0, or the view moves further each
  frame than the lead covers.
- **The view swings over a target**: an eased camera with `AimFrom::Transform`. Use
  `AimFrom::Angles`.
- **A target behind a wall pulls**: `level` is `None`, or names a scene without
  collision.
- **`help.target` is used after the target has gone**: it is last frame's answer. Ask
  with `Query::get`, as for a hit.

## Used in

Every example in which `AimTarget`, `AimAssist`, `AimFrom` or `AimHelp` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](#the-aim-targets-example) | `AimTarget` at `examples/aim-targets/src/lib.rs` line 145; `AimAssist` at line 190; `AimFrom` at line 201; `AimHelp` at line 143 | Five objects of its level are targets by their property; the camera and a second entity aim among them; components are taken off and put back while it runs |

No other example uses these components yet.

## What it costs

Console status: **passed on a console**, in `aim-targets` (27 December 2026); no time has been
measured (`console-todo/aim-assist.md` says what to measure).

Every frame, for every `AimAssist`: one walk over every entity with an `AimTarget`
(a point turned into the world and the sums of [Aim assist](assist.md#what-it-costs) for
each), and part of a second walk to name the entity chosen. Nothing is allocated.
With two aiming entities and five targets, as in the example, that is ten points a
frame. A scene spawn looks once along the registered properties for each object that
has any.

## The `AimTarget` property

### What it does

Marks the object as something that may be aimed at. A camera with
[aim assist by property](#aim-assist-by-property) is helped onto it: the view is pulled
a little towards it and the stick slows down near it. No list of targets is kept
anywhere in the game's code.

### Where to put it in Blender

On any **object** of a level, prop or character collection: Object tab → Custom
Properties → New, and name it `AimTarget`. Put it on the object whose origin moves with
the thing: an enemy's root. Blender offers several types for a custom property; a
**Float** or an **Integer** is the priority, a **Boolean** (a tick box) that is ticked
is priority 1.

![Blender's Object tab with the Custom Properties panel open on an empty named Start; one property, SpawnPoint, with the text north gate](../images/blender/properties-spawn-point.png)
*The Custom Properties panel, here with another property (`SpawnPoint`). `AimTarget`
and `AimHeight` are added the same way, with the "New" button.*

### Value and default

| | |
|---|---|
| Value | A number is the target's priority; a ticked box is priority 1; text is priority 0. Unticked, 0 or `off`: no target ([switch](../blender-properties.md#switches-on-and-off)) |
| Default | Not there: the object is never helped onto |

A target of priority 0 can only be made in code: in Blender 0 means off.

### What it becomes in the game

The component [`AimTarget { priority, offset }`](../reference.md#aimtarget), **once the
game has registered it**: `.property::<AimTarget>("AimTarget")` on the `App`. `priority`
is the value; `offset` comes from [`AimHeight`](#the-aimheight-property) beside it.
Unlike `SpawnPoint` or `Rotate`, the engine does not read this property by itself.

### Example

`examples/aim-targets/make-assets.py` writes the level `LVL_Range.glb` with the
properties where Blender's exporter puts them (the "extras" of each object). Five of
its six figures have `AimTarget`:

From `examples/aim-targets/make-assets.py`, lines 31-36:

```python
    ("Left", 0.50, 10.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("TwinA", -0.27, 12.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("TwinB", -0.33, 12.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("Grunt", 1.20, 9.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("Boss", 1.14, 14.0, "Boss", {"AimTarget": 3, "AimHeight": 1.6, "Points": 500, "Team": "red"}),
    ("Decoy", -0.90, 10.0, "Decoy", {"Points": 10}),
```

In Blender the same would read, on the object `Boss`:

```text
AimTarget = 3
AimHeight = 1.6
```

### The same from code

The component is an ordinary one: insert it, or take it off. The example takes it off
one target and later puts the same value back
([the code](#the-smallest-working-code) is quoted above), and its checks spell out
what the property on `Boss` became:

From `examples/aim-targets/src/lib.rs`, lines 469-474:

```rust
        boss.is_some_and(|o| {
            o.3 == Some(&AimTarget {
                priority: 3.0,
                offset: Vec3::new(0.0, 1.6, 0.0),
            })
        }) && find("Grunt").is_some_and(|o| o.3.is_some_and(|t| t.priority == 1.0)),
```

To make a target in code, spawn or insert that value:
`AimTarget { priority: 3.0, offset: Vec3::new(0.0, 1.6, 0.0) }`.

### What the converter and the loader do

1. **Build.** `properties_of` in `tools/gltf2scene.py` copies every custom property of
   the object into the scene file, whether the engine knows its name or not: a number
   as a number, a tick box as 1 or 0, text as text. It prints nothing for this one.
2. **Load.** `parse` in `crates/bevy_ps2/src/scene.rs` reads them back as
   [`Value`](../reference.md#value)s (`Value::Number` or `Value::Text`).
3. **Spawn.** `Scenes::spawn_under` (which `spawn` calls) gives every object that has
   properties a [`Properties`](../reference.md#properties) component holding all of them.
   An observer
   the registration added (`on_properties` in `crates/bevy_ps2/src/properties.rs`) sees
   that, finds the name `AimTarget` among the registered ones and calls
   `AimTarget::from_property` (`crates/bevy_ps2/src/aim.rs`), which makes the component
   from the value and from `AimHeight`, and inserts it.

### Try changing

Edits to `examples/aim-targets/make-assets.py`, then `python3
examples/aim-targets/make-assets.py` to write the level again.

| Change | What you see | What the checks report |
|---|---|---|
| Zero, or off: on `Boss`, `"AimTarget": 3` becomes `"AimTarget": 0` | `Boss` is no target at all: 4 of the 7 objects are, and in the priority test `Grunt` helps | 7 passed, 4 failed: "the objects with the AimTarget property, and only they, are targets", "a property's value is the component's: priority 3, a switch 1, aim 1.6 m up", "a higher priority wins over a target nearer the middle", "and draws the view across to itself, never past it" |
| Negative: `"AimTarget": -1` | `Boss` loses to every ordinary target in the cone, and helps only when it is alone there | The same three checks. Decided in `AimTarget::from_property` (the number is taken as it is) and `aim`, both in `crates/bevy_ps2/src/aim.rs` |
| Text instead of a number: `"AimTarget": "boss"` | A target, of priority 0: `Grunt` (1) helps in the priority test. (The texts `off`, `no` and `false` are off.) | 8 passed, 3 failed: "a property's value is the component's: priority 3, a switch 1, aim 1.6 m up", "a higher priority wins over a target nearer the middle", "and draws the view across to itself, never past it" |
| Missing | `Decoy` is the example: it has none, and is never helped | The example as it is: all 11 pass |
| On another kind of object: give the node `Floor` the extras `{"AimTarget": True}` | The floor is a sixth target, aimed at its origin (under the eye, so it never comes into the cone here) | "the objects with the AimTarget property, and only they, are targets" fails |
| Without the registration in the game | Nothing | See [Try changing](#try-changing) under Aim assist by property |
| Together with `AimHeight` | The aim point moves up the object | See [The `AimHeight` property](#try-changing-2) |

### Common mistakes

- **The property is there and nothing happens**: the game did not register it.
- **Typed `Aimtarget` or `aim_target`**: names are compared exactly, capitals and all.
- **On a mesh's child or on a bone**: the aim point follows the object that carries the
  property. Put it on the object that moves with the thing.

### Used in

Every example in which `"AimTarget"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](#the-aim-targets-example) | `"AimTarget"` at `examples/aim-targets/make-assets.py` line 31 | On five objects of its level `LVL_Range` (a tick box on `Left`, `TwinA`, `TwinB` and `Grunt`; 3 on `Boss`) and not on `Decoy`. Its checks: only those five are targets, the value is the priority, and `Boss` wins over `Grunt` nearer the middle |

### Limits and messages

- Console status: **passed on a console**, in `aim-targets` (27 December 2026).
- The entity needs a `GlobalTransform`, which every object of a spawned scene has.
- The property is read when the entity is given its properties (at the spawn). To
  change a target later, change or remove the component.
- The converter prints nothing for it, and neither does the engine: a misspelt name is
  silent.

## The `AimHeight` property

### What it does

Lifts the point that aim assist aims at above the object's origin. A figure's origin is
at its feet; `AimHeight` = 1.2 makes the help aim at its chest.

### Where to put it in Blender

On the **object that has an [`AimTarget`](#the-aimtarget-property) property**, beside it:
Object tab → Custom Properties → New, type **Float**. Without `AimTarget` on the same
object it does nothing.

### Value and default

| | |
|---|---|
| Value | A number: metres above the object's origin, along the object's own up axis |
| Default | 0: aim at the origin |

### What it becomes in the game

The `offset` of the object's [`AimTarget`](../reference.md#aimtarget):
`Vec3::Y * AimHeight`. It is not registered by itself: `AimTarget::from_property` reads
it when it makes the component from the `AimTarget` property.

### Example

Every target of `examples/aim-targets` has `AimHeight` = 1.6, the middle of its head:
each figure is a post with a block for a head and its origin at its feet (the lines of
`make-assets.py` are quoted [above](#example)). In Blender, on the object `Grunt`:

```text
AimTarget = on
AimHeight = 1.6
```

### The same from code

`offset` is a whole `Vec3`, so code can also aim off to a side. The example's script
asks where each target's aim point is in the world, the same sum the engine does:

From `examples/aim-targets/src/lib.rs`, lines 245-249:

```rust
    let (_, _, place, target) = objects.iter().find(|(_, n, ..)| n.as_str() == name)?;
    Some(match target {
        Some(target) => place.transform_point(target.offset),
        None => place.translation() + Vec3::Y * 1.6,
    })
```

### What the converter and the loader do

The same path as [`AimTarget`](#what-the-converter-and-the-loader-do): `properties_of`
in `tools/gltf2scene.py` copies it at build time, `parse` in
`crates/bevy_ps2/src/scene.rs` reads it at load, and at the spawn it is in the object's
`Properties`. Nothing is registered under its name: `AimTarget::from_property`
(`crates/bevy_ps2/src/aim.rs`) asks the `Properties` for the number `AimHeight` and uses
0 if there is none.

### Try changing

Edits to `examples/aim-targets/make-assets.py`, then run it again.

| Change | What you see | What the checks report |
|---|---|---|
| Missing: on `Boss`, remove `"AimHeight": 1.6,` | The help aims at `Boss`'s feet, 1.6 m lower. In the priority test that point is outside the cone, so `Grunt` helps instead | "a property's value is the component's: priority 3, a switch 1, aim 1.6 m up" and the two priority checks fail |
| Zero | The same as missing: aim at the origin | `AimTarget::from_property` (`crates/bevy_ps2/src/aim.rs`) uses 0 when there is no number |
| Negative: `"AimHeight": -0.5` | The aim point is half a metre under the origin | The same function: the number is taken as it is |
| Text: `"AimHeight": "1.6"` | The same as missing: text is not a number | `Properties::number` (`crates/bevy_ps2/src/scene.rs`) answers only for a number |
| On an object without `AimTarget`: on `Decoy`, `{"Points": 10}` becomes `{"Points": 10, "AimHeight": 1.6}` | Nothing: `Decoy` is still not a target | No check changes because of it (tried in one run with the first row and with `AimTarget` on the floor: the run counted six targets, the five figures and the floor) |

### Common mistakes

- **The help aims at the ground under a figure**: no `AimHeight`, or it is text.
- **The aim point is too high on a scaled object**: the offset is in the object's own
  space, so it is scaled with the object. An object scaled by 2 with `AimHeight` = 1.6
  is aimed at 3.2 m up.

### Used in

Every example in which `"AimHeight"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](#the-aim-targets-example) | `"AimHeight"` at `examples/aim-targets/make-assets.py` line 31 | 1.6 on every target of `LVL_Range`: the middle of each figure's head. A check compares the component's `offset` with it |

### Limits and messages

- Console status: **passed on a console**, in `aim-targets` (27 December 2026).
- Only up and down. For a point off to the side, set `AimTarget::offset` in code.
- It is read once, when the entity is given its properties. To change it later, change
  the component.
- The converter prints nothing for it.

## The `aim-targets` example

### What it shows

Aim assist by property: a small range made by a script the way Blender would export
it. Objects with the `AimTarget` property are targets; a decoy without it is never
helped; a higher priority wins over a target nearer the middle; and the camera keeps
its target while the view shakes. Two more properties, `Points` and `Team`, become the
game's own components
([Properties in Blender, components in the game](../blender-properties.md)). The target
that helps turns orange; three lines of text show the test, the target and the turn.
Its picture is [above](#the-smallest-working-code).

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc aim-targets --run` |
| In a browser | `./x web aim-targets --run` |
| On a console | `./x ps2 aim-targets --release --run` |
| Its checks | `./x pc aim-targets --test`, `./x web aim-targets --test`, `./x ps2 aim-targets --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Right stick | mouse movement | Turns the view |

In the PC's window and on the web page the view is yours from the start; F1 (or "Play
by itself" on the page) starts the script. In a test and on a console a script places
the view for the first 180 frames, then it is yours. The keys are the fixed ones of
[Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

One file, `assets/levels/LVL_Range.glb`, written by `make-assets.py`: six figures (a
post with a block for a head, 1.9 m tall, the origin at the feet) and a floor. Each
figure stands at a distance and an angle from the player's eye given in the table
`FIGURES` (quoted under [The `AimTarget` property](#example)), with its custom
properties. The build converts the file to `levels/LVL_Range.scn`
([Assets and file names](../assets.md)). To change the range, edit `FIGURES` and run
`python3 examples/aim-targets/make-assets.py`; the example reads the places back from
the entities, so nothing in the Rust code has to follow.

### A tour of the source

Everything is in `examples/aim-targets/src/lib.rs`.

**1. The `App`** registers the three properties (quoted
[above](#the-smallest-working-code)) and then:

From `examples/aim-targets/src/lib.rs`, lines 162-166:

```rust
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, apply_help, look, paint, hud).chain())
        .add_systems(First, checks)
        .run();
```

Each frame: `control` moves the view (the stick, or the script), `apply_help` adds the
engine's help, `look` turns the camera, `paint` colours the helped target, `hud`
writes the text. The engine's own job runs after all of them.

**2. `setup`** loads and spawns the level, and that is all it does about targets:

From `examples/aim-targets/src/lib.rs`, lines 175-179:

```rust
    let range = scenes
        .load_level("Range", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the range: {error:?}"));
    scenes.spawn(range, &mut commands);
    commands.insert_resource(Range(range));
```

Then it spawns the camera with its `AimAssist` and the second aiming entity `Plain`
(both quoted above), and the text.

**3. The game's own properties** are made the same way as `AimTarget`: a component
that says how it is made from a value, or a function given at the registration.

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

**4. `apply_help`** is quoted above. **`look`** sets the camera's rotation from the
angles (so `AimFrom::Transform` is right for it) and writes the same angles into
`Plain`'s `AimFrom::Angles`.

**5. `paint`** shows how to use `AimHelp::target`: it is an entity, compared with each
object's own.

From `examples/aim-targets/src/lib.rs`, lines 357-367:

```rust
    let helped = main.single().ok().and_then(|help| help.target);
    for (entity, mut mesh, own) in &mut objects {
        let Some(&Own(color)) = own else {
            commands.entity(entity).insert(Own(mesh.color));
            continue;
        };
        mesh.color = if Some(entity) == helped {
            HELPED
        } else {
            color
        };
```

**6. The part that plays by itself** is a table of five tests, as in `aim`: from which
frame to which, beside which object the view is put, and how far to its left.

From `examples/aim-targets/src/lib.rs`, lines 99-108:

```rust
const SCRIPT: [(u32, u32, Test, &str, f32); 5] = [
    (20, 40, Test::Untagged, "Decoy", 0.02),
    (45, 75, Test::Priority, "Grunt", -0.01),
    // The twins stand 0.06 apart: 0.03 right of TwinA is the middle between them.
    (80, 120, Test::Shake, "TwinA", -0.03),
    (125, 160, Test::Remove, "Left", 0.03),
    (165, 178, Test::NoAssist, "Left", 0.03),
];
const REMOVE: u32 = 140;
const RESTORE: u32 = 150;
```

In the `Shake` test `control` puts the view 0.004 radians to one side of the middle
between the twins on even frames and to the other on odd ones. In `Remove` and
`NoAssist` it takes components off and puts them back (quoted above).

**7. `checks`** runs at the start of frame 180. Where a check says "would", it asks
`Assist::help` directly to show what happens without the property or the priority:

From `examples/aim-targets/src/lib.rs`, lines 502-518:

```rust
    let unweighted = match (grunt_at, boss_at) {
        (Some(g), Some(b)) => {
            ASSIST
                .help(EYE, grunt_yaw - 0.01, grunt_pitch, [g, b], None, 1.0 / 60.0)
                .target
        }
        _ => None,
    };
    let priority: Vec<_> = of(Test::Priority, start(Test::Priority) + 2).collect();
    t.check(
        "a higher priority wins over a target nearer the middle",
        unweighted == Some(0)
            && priority.len() > 25
            && priority
                .iter()
                .all(|(_, help, ..)| help.target == entity("Boss")),
    );
```

### What it checks

11 checks (`./x pc aim-targets --test`); the program prints each with `ok` or `FAIL`:

- the objects with the AimTarget property, and only they, are targets
- a property's value is the component's: priority 3, a switch 1, aim 1.6 m up
- the game's own properties became its components: Points from a number, Team from text
- an object without AimTarget is never helped (as a target it would be)
- a higher priority wins over a target nearer the middle
- and draws the view across to itself, never past it
- with stickiness the help stays on one of two equal targets while the view shakes
- without it the help flips between them every frame
- removing AimTarget at run time stops the help, inserting it again restores it
- removing AimAssist sets the camera's help to none; another aiming entity goes on
- something was drawn

What they prove:

- **Properties became components** (the first three): five targets and no more, `Boss`
  with exactly priority 3 and an offset of 1.6 m up, a tick box as priority 1, and the
  game's own `Points` and `Team` made from a number and from text.
- **No property, no help** ("an object without AimTarget is never helped"): the view
  sits 0.02 radians from `Decoy` for 20 frames and neither aiming entity is helped,
  though a plain `Assist::help` with `Decoy` as a point would pull.
- **Priority** (the two that follow): `Boss` helps on every frame although `Grunt` is
  nearer the middle (without priorities `Grunt` wins), and the view moves towards
  `Boss` every frame without passing it.
- **Stickiness** (the two about shaking): over 40 frames of shaking the camera's target
  never changes, while `Plain`, with `stick` 0, changes on every frame.
- **Components can come and go** (the two about removing): help from `Left`, none
  while its `AimTarget` is off, help again once it is back; and without its
  `AimAssist` the camera's help is `AimHelp::NONE` while `Plain` is still helped.

### Ideas to change

Beyond the tables under [Aim assist by property](#try-changing) and the two
properties.

| Change | What happens |
|---|---|
| Make the decoy a target: in `make-assets.py`, `{"Points": 10}` becomes `{"Points": 10, "AimTarget": True}`, and run the script | `Decoy` turns orange in the first test and the view is drawn onto it. "the objects with the AimTarget property, and only they, are targets" and "an object without AimTarget is never helped (as a target it would be)" fail |
| Never put the target back: `const RESTORE: u32 = 150;` becomes `170` | `Left` stays without its `AimTarget` to the end: frame 170 is in another test, and `control` only restores during the `Remove` test. By the code of `checks`, three checks then fail: the first (four targets are left at the end, not five), "removing AimTarget at run time stops the help, inserting it again restores it", and "removing AimAssist sets the camera's help to none; another aiming entity goes on", which expects the second entity to be helped by `Left` |
| Move the boss away from the grunt: in `make-assets.py`, `("Boss", 1.14,` becomes `("Boss", 1.00,`, and run the script | `Boss` is then 0.2 radians from `Grunt`, outside the cone of a view beside `Grunt`: priority cannot help a target that is not in the cone (`Assist::help_scored`), so `Grunt` helps and the two priority checks fail |
| Another colour for the helped target: `const HELPED: Color = Color(250, 150, 40);` | Only the paint changes (`paint`); no check looks at colours |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 213 |
| [Aim assist](assist.md) | `Assist` at `src/lib.rs` line 55; `AssistPrefer` at line 60; `.help` at line 487 |
| [Aim assist by property](targets-by-property.md) | `AimTarget` at `src/lib.rs` line 145; `AimAssist` at line 190; `AimFrom` at line 201; `AimHelp` at line 143 |
| [The `AimTarget` property](#the-aimtarget-property) | `"AimTarget"` at `make-assets.py` line 31 |
| [The `AimHeight` property](#the-aimheight-property) | `"AimHeight"` at `make-assets.py` line 31 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 151 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 70; `Value` at line 70 |
| [Properties that become components](../blender-properties.md#properties-that-become-components) | `FromProperty` at `src/lib.rs` line 69; `Value` at line 70 |
| [Your own properties](../blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 153; `.property_with` at line 155; `Properties` at line 70 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 171; `SceneId` at line 136 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Range.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 258 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 259 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 221 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 355; `Camera3d` at line 184 |
| [Sides](../rules/sides-and-kinds.md#sides) | `Team(` at `src/lib.rs` line 78 |
| [The `Team` property](../rules/sides-and-kinds.md#the-team-property) | `"Team"` at `make-assets.py` line 35 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 427 |
- **Engine types:** [`AimAssist`](../reference.md#aimassist),
  [`AimFrom`](../reference.md#aimfrom), [`AimHelp`](../reference.md#aimhelp),
  [`AimTarget`](../reference.md#aimtarget), [`Assist`](../reference.md#assist),
  [`AssistPrefer`](../reference.md#assistprefer), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`FromProperty`](../reference.md#fromproperty), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Properties`](../reference.md#properties),
  [`PropertyApp`](../reference.md#propertyapp), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text), [`Value`](../reference.md#value). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/aim-targets/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](../assets.md)).

### Console status

Passed on a console on 27 December 2026: 11 of 11 checks. What is still to be looked at and
measured there is in `console-todo/aim-assist.md`.

### Files

`examples/aim-targets/src/lib.rs`, `examples/aim-targets/make-assets.py`.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
