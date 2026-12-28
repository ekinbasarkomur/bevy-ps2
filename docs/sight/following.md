# Following, by property

Part of [Seeing and sensing](../sight.md). Two components make one thing trail another:
[`SpringFollow`](../reference.md#springfollow) moves its own entity after a target on a
spring (a drone overhead, a pet at the heel, a lantern on a string), and
[`Follow2d`](../reference.md#follow2d) scrolls the 2D camera after one. The components
themselves, with all their settings, belong to [Cameras](../camera.md). This page is
their **Blender side**: how an object of a level says "I follow *that* one", by name.

Like `LookFor` in [Seeing and sensing](../sight.md), these properties name another
object, so they are registered with `property_in_scene`: the name can only be looked up
once every object of the scene exists
([Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things)). A game that uses
them writes, where it builds its `App`:

```rust
app.property_in_scene::<SpringFollow>("Follow")
    .property_in_scene::<Follow2d>("Follow2d");
```

(In outline: no example registers these two yet. `examples/workflow` registers `LookFor`
the same way.)

## The `Follow`, `Stiffness` and `Damping` properties

### What it does

The object trails another object of the same file on a spring, and keeps the distance
and direction it has from it in Blender. Put a lantern beside a hand in Blender, give
the lantern `Follow = Hand`, and in the game it stays beside the hand, a little late
and soft.

### Where to put it in Blender

On the object that follows: Object tab → Custom Properties → New
([Adding a custom property in Blender](../blender-properties.md#adding-a-custom-property-in-blender)).
`Follow` is a String, the other object's name; `Stiffness` and `Damping` are Floats.
With the engine's add-on `Follow` is an object picker. Place the object where it should
be relative to the other: that offset is kept.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Follow` | text: the name of an object of the same file | not there: the object does not follow | Whom to follow: `SpringFollow::new(it)`, with the offset the two have in Blender |
| `Stiffness` | a number, per second | 8 | How hard the spring pulls. At a damping of 1 it is 99 % of the way in 6.6 ÷ stiffness seconds: 0.8 s at 8 |
| `Damping` | a number | 1 | 1 arrives as fast as it can without swinging past. Below 1 it swings (0.3 is a wobbly jelly, 0 never comes to rest); above 1 it creeps in |

### What it becomes in the game

A [`SpringFollow`](../reference.md#springfollow) on the object's entity: `target` the
named object's entity, `offset` the difference of the two objects' places in the world
when the rule runs, **along the world's axes** (`relative` stays off: the offset does
not turn with the target), `stiffness` and `damping` from the two numbers.

### Example

The drone of [`examples/playground`](../blender/playground.md). It keeps the place it has
beside the hero in Blender:

From `examples/playground/make-assets.py`, lines 218-220:

```python
level.box("Drone", (-0.2, -0.1, -0.2), (0.2, 0.1, 0.2), (240, 200, 70), at=(-0.8, 1.9, 2.4), extras={
    "Follow": "Hero", "Stiffness": 5.0, "Damping": 0.3, "GroundProbe": 5.0, "WalkOn": True,
})
```

![The add-on's panel for the drone: Follow Hero, Stiffness 5, Damping 0.3, GroundProbe 5, WalkOn](../images/playground/drone.png)

### The same from code

The drone of `examples/guards` follows the player on a spring, 3.5 m over it:

From `examples/guards/src/lib.rs`, lines 678-687:

```rust
    let drone = commands
        .spawn((
            Staged,
            Drone,
            SpringFollow::new(player).offset(DRONE).settling(0.8),
            GroundProbe::new(10.0).lift(0.0),
            Mesh3d::new(kit.drone, Color(60, 60, 70)),
            Transform::from_translation(PLAYER_START + DRONE),
        ))
        .id();
```

In code the offset is written out (`DRONE` is (0, 3.5, 0)); from Blender it is measured
from where the two objects stand. `.settling(0.8)` sets the stiffness that arrives in
0.8 seconds, which is the usual 8.

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes them into the scene file:
   `Follow` as text, the others as numbers. With `assets/properties.json` beside it the
   converter checks that `Follow` names an object of the file.
3. **Spawn**: `Scenes::spawn_under` makes every object's entity and gives each its
   `Properties`.
4. **The rule**: once every object of the scene exists,
   `SpringFollow::from_scene` (`crates/bevy_ps2/src/follow.rs`) looks the name up with
   `scene.named(value)`. If there is such an object it reads `Stiffness` and `Damping`,
   and queues a command that measures the offset (`standing` of the object less
   `standing` of the target: each one's place through its parents) and inserts the
   component.
5. Adding the component puts the spring job on the engine's list (`enlist_spring`).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the drone, which has `Stiffness` 5 and `Damping` 0.3. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"Follow": "Heroo"`, a name no object has | No component: the drone stays where it is. The build warns, and the game prints `Follow: there is no object called 'Heroo'` | 22 passed, 1 failed: "the drone swung past its place on its loose spring, and settled there" |
| `"Follow": 3` | No component. The build warns `LVL_Playground: object 'Drone': 'Follow' should be text, and is 3`. | The same one |
| `Stiffness` and `Damping` taken out | 8 and 1: a soft, sure follow that never swings past | The same one |
| `"Damping": 0` | It never comes to rest: it swings 1.7 metres past its place, and again | 21 passed, 2 failed: the same one and its height over the ground |
| `"Stiffness": 0` | No spring: the drone stays behind | 22 passed, 1 failed: "the drone swung past its place on its loose spring, and settled there" |

Two rules that no row shows:

- An object that is a child of the one it follows, or of anything that moves or turns, ends
  up in the wrong place: the spring writes the follower's own `Transform` as if it were its
  place in the world. Keep it directly in a level that stands at the origin.
- On the root of a prop, naming a part of the same prop, each copy follows its own part.

### Common mistakes

- **The property does nothing**: the game did not write
  `app.property_in_scene::<SpringFollow>("Follow")`.
- **The follower sits on top of its target**: the two objects were at the same place in
  Blender. The offset is what they had there.
- **The offset does not turn with the target**: from Blender it never does. For "behind
  its back, whichever way it faces", insert the component in code with `.relative()`.
- **It should follow the player, who is spawned in code** at a
  [spawn point](../levels/placing.md): the player is not an object of the scene and
  cannot be named. Give such followers their target in code.

### Used in

Every example in which `"Follow"`, `"Stiffness"` or `"Damping"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"Follow"` at `examples/playground/make-assets.py` line 219; `"Stiffness"` at line 219; `"Damping"` at line 219 | The drone beside the hero, on a loose spring |

### Limits and messages

- Only the place is followed, never the rotation or the scale.
- When the target is despawned the follower stays where it is.
- The exporter must have **Include → Custom Properties** on, or nothing arrives.
- Console status: **passed on a console**, in `playground`
  (28 December 2026).

## The `Follow2d` and `FollowSpeed` properties

### What it does

The 2D camera (what [pictures, text and tile maps](../2d.md) are seen through) keeps
the named object in the middle of the screen.

### Where to put it in Blender

On any object: the component does not move the object it is on, only the camera. (The
add-on lists it for "a 2D camera".) `Follow2d` is a String, the name of the object to
keep in view; `FollowSpeed` is a Float. The target's place is read as a place in the 2D
world, in pixels.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Follow2d` | text: the name of an object of the same file | not there: the camera is not moved | Whom to keep in view: `Follow2d::new(it)` |
| `FollowSpeed` | pixels a second | not there: any speed, the target never leaves the middle. (The add-on fills in 600 when it adds the property) | The fastest the camera scrolls: `.speed(value)`. A faster target gets ahead, and the camera catches up when it slows |

There is no property for the dead zone, the offset or the limits: those are set in
code.

### What it becomes in the game

A [`Follow2d`](../reference.md#follow2d) on the object's entity. That entity is not
moved: the [`Camera2d`](../reference.md#camera2d) resource is.

### Example

The strip at the bottom of the screen in [`examples/playground`](../blender/playground.md):
an empty goes round a hub, and a second empty follows it with the 2D camera.

From `examples/playground/make-assets.py`, lines 225-227:

```python
hub = level.node("Hub", (0, 0, 0), extras={"Rotate": 0.8})
level.node("Pin", (60, 0, 0), parent=hub)
level.node("StripCamera", (0, 0, 0), extras={"Follow2d": "Pin", "FollowSpeed": 30.0})
```

### The same from code

The radar of `examples/guards` is a small 2D picture that scrolls after the player's
blip. In code it also has an offset (the blip is kept bottom right) and a dead zone:

From `examples/guards/src/lib.rs`, lines 620-625:

```rust
    commands.spawn((
        Staged,
        Follow2d::new(player_blip)
            .offset(RADAR_AT.x, RADAR_AT.y)
            .dead_zone(RADAR_DEAD_ZONE, RADAR_DEAD_ZONE),
    ));
```

`Follow2d = Hero` with `FollowSpeed = 90` is `Follow2d::new(hero).speed(90.0)`.

### What the converter and the loader do

1. **Export** and **build** as for `Follow` above: `Follow2d` is text in the scene
   file, `FollowSpeed` a number.
2. **The rule**: once every object of the scene exists, `Follow2d::from_scene`
   (`crates/bevy_ps2/src/follow.rs`) looks the name up with `scene.named(value)` and
   inserts `Follow2d::new(it)`, with `.speed(..)` if `FollowSpeed` is a number.
3. Adding the component puts the scroll job on the engine's list (`enlist_2d`).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
`StripCamera`, whose `FollowSpeed` is 30. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"Follow2d": "Pni"`, a name no object has | No component; the strip stands still. The build warns, and the game prints `Follow2d: there is no object called 'Pni'` | 22 passed, 1 failed: "the strip's camera went after its pin at 30 pixels a second, never faster" |
| `FollowSpeed` taken out | Any speed: the target is always in the middle. The strip jumps 60 pixels in its first frame | The same one |
| `"FollowSpeed": 0` | The camera never moves: a move is at most `speed × seconds` | The same one |
| `"FollowSpeed": "fast"` | As if missing. The build warns `LVL_Playground: object 'StripCamera': 'FollowSpeed' should be a number, and is the text 'fast'`. | The same one |

In `examples/guards`, whose radar has the component in code, `RADAR_DEAD_ZONE` 9.0 → 0.0 is
what the property gives: the radar scrolls with every step of the player, and 1 check fails.
Two objects with `Follow2d` each move the one camera, and the later one wins: use one.

### Common mistakes

- **The property does nothing**: the game did not write
  `app.property_in_scene::<Follow2d>("Follow2d")`.
- **The whole screen shakes with every small step**: from Blender there is no dead
  zone. Insert the component in code with `.dead_zone(..)`, as the radar does.

### Used in

Every example in which `"Follow2d"` or `"FollowSpeed"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"Follow2d"` at `examples/playground/make-assets.py` line 227; `"FollowSpeed"` at line 227 | The strip's 2D camera after a pin that goes round, 30 pixels a second at most |

### Limits and messages

- One camera: the engine has one `Camera2d`.
- The exporter must have **Include → Custom Properties** on, or nothing arrives.
- Console status: **passed on a console**, in `playground`
  (28 December 2026).

## Related chapters

- [Cameras](../camera.md): `SpringFollow` and `Follow2d` themselves, and the
  `FollowCamera` property for the 3D camera of a level.
- [Seeing and sensing](../sight.md): `LookFor`, the third property that names an
  object.
- [A guard's state machine, and the `guards` example](guards.md): the drone and the
  radar this page quotes.
- [Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things): `property_in_scene`
  and writing such a rule yourself.
