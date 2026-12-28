# The ground under a thing

Part of [Seeing and sensing](../sight.md). A walking
[`Character`](../characters.md#the-character-controller) finds its own floor. Everything
else that needs to know what is under it gets a second sensor: a crate that should lie
along a slope, a shadow or a marker put on the ground, a car that hovers.

![The yard from above: a red guard runs after the white player, the drone's dark square and its shadow near them, a grey wall, poles along the far edge and the radar bottom right](../images/examples/guards.png)
*`guards`: of the two dark squares one is the drone, the other its shadow, put on the
ground by a `GroundProbe`; the crate on the ramp, top right, lies along the slope by
another.*

## The ground under a thing: `GroundProbe`

**Why:** "what is under me?" is a ray straight down and four numbers read from what it
hits. As a component the ray is the engine's, the numbers are kept for you, and they
are written only when they change.

### The smallest working code

The crate of `examples/guards` is dropped three metres over a ramp. Its probe is one
component:

From `examples/guards/src/lib.rs`, lines 722-729:

```rust
    let crate_ = commands
        .spawn((
            Staged,
            Crate,
            GroundProbe::new(5.0),
            Transform::from_translation(CRATE_START),
        ))
        .id();
```

Each frame, after `Update`, a line goes straight down from the entity into the level:
from `lift` above its place (0.5 m unless set, so that something standing on the ground
or a little way in it still finds it) to `reach` below it (here 5 m). What it meets is
in the entity's [`Ground`](../reference.md#ground), which the engine adds beside the
probe:

| Field of `Ground` | What it holds |
|---|---|
| `found: bool` | Whether there is ground within reach. When there is not, the other three keep what they last were |
| `height: f32` | The ground's height there: its y in the world |
| `normal: Vec3` | The way the ground faces, length 1: (0, 1, 0) on the flat, leaning on a slope |
| `distance: f32` | How far the entity's place is above the ground (below zero: in it by that much) |

`Ground` is written only when it is different, so `Changed<Ground>` finds what has
moved over other ground.

### A crate that lies along a slope

From `examples/guards/src/lib.rs`, lines 786-795:

```rust
/// The crate comes to lie on the ground its probe found, along the slope.
#[allow(clippy::type_complexity)]
fn settle(mut crates: Query<(&Ground, &mut Transform), (With<Crate>, Changed<Ground>)>) {
    for (ground, mut at) in &mut crates {
        if ground.found {
            at.translation.y = ground.height;
            at.rotation = Quat::from_rotation_arc(Vec3::Y, ground.normal);
        }
    }
}
```

The first line of the body puts the crate on the ground; the second turns its own "up"
to the way the ground faces. The crate's `Transform` is the middle of its underside
here; its mesh is a child half its height up. Had the system moved the entity *along
the normal* instead of straight down, the next probe would find other ground and the
crate would creep.

The probe finds the ramp under the falling crate in the first frame, and `settle` puts
the crate on it. The next look differs once more (`distance` is now 0), and after that
`Ground` no longer changes: `settle` finds nothing to do.

### A shadow under something that flies

The drone of the example hovers 3.5 m over the player. Its probe starts at the drone
itself (`lift(0.0)`: nothing is above it that could count as its ground):

From `examples/guards/src/lib.rs`, lines 678-693:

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
    commands.spawn((
        Staged,
        Shadow(drone),
        Mesh3d::new(kit.shadow, Color(40, 60, 40)),
        Transform::from_translation(PLAYER_START),
    ));
```

and a system lays the shadow on whatever the probe found, two centimetres above it so
that the two do not flicker through each other:

From `examples/guards/src/lib.rs`, lines 797-809:

```rust
/// The drone's shadow lies on whatever is under the drone: the ground, or a wall's top.
fn shade(
    drones: Query<(&Transform, &Ground), Without<Shadow>>,
    mut shadows: Query<(&Shadow, &mut Transform)>,
) {
    for (shadow, mut at) in &mut shadows {
        if let Ok((drone, ground)) = drones.get(shadow.0)
            && ground.found
        {
            at.translation = drone.translation.with_y(ground.height + 0.02);
        }
    }
}
```

When the drone passes over a wall its shadow is on the wall's top: the wall is part of
the level's collision, so it is ground. (For a round shadow under a character,
`BlobShadow` in [Lighting](../lighting.md) does this by itself. The probe is for the
things it does not cover, and for knowing the height.)

**Something that hovers** is the same reading used the other way. No example has one;
in outline, with `ground.height + 1.0` as the height wanted:

```rust
at.translation.y += (wanted - at.translation.y) * (8.0 * time.delta_secs()).min(1.0);
```

A metre over the ground, eased so that kerbs do not jolt it.

### Settings and defaults

| Field of `GroundProbe` | Default | Builder | What it is |
|---|---|---|---|
| `reach` | 10.0 (`GroundProbe::default()`) | `GroundProbe::new(reach)` | How far below the entity's place ground is looked for, metres |
| `lift` | 0.5 | `.lift(metres)` | The line starts this far above the entity's place. Below zero counts as zero |

Only the level's collision is ground:
[colliders](../collision/colliders-and-triggers.md) are not. The level is found as for
a `LineOfSight` (by itself when there is one; a [`WalkOn`](../reference.md#walkon) on
the entity when several are loaded). The entity needs a `Transform`; a child is found
where its parents put it.

### Try changing

Each row is one change to `examples/guards/src/lib.rs`, run on a PC
(`./x pc guards --test`; 21 checks pass unchanged).

| Change | What you see | What the checks report |
|---|---|---|
| The crate: `GroundProbe::new(5.0)` → `new(1.0)` | The ramp is more than a metre below: nothing is found, and the crate stays where it was | 19 passed, 2 failed: "GroundProbe found the ramp under the crate: its height there and the slope's normal", "the crate lies on the slope, along it" |
| `at.rotation = Quat::from_rotation_arc(Vec3::Y, ground.normal);` → `Quat::IDENTITY` | The crate stands on the ramp upright, one edge in it | 20 passed, 1 failed: "the crate lies on the slope, along it" |
| The drone: `GroundProbe::new(10.0)` → `new(2.0)` | The ground is 3.5 m below: the probe finds none | 20 passed, 1 failed: "the drone's probe has the flat ground 3.5 m under it" |
| The crate: `GroundProbe::new(5.0)` → `new(5.0).lift(3.0)` | Nothing changes: the line starts 3 m above the crate, and there is no ceiling for it to find | All 21 pass |

### Common mistakes

- **`found` is never true**: the ground is further down than `reach`; or the thing is
  over a [`Collider`](../collision/colliders-and-triggers.md) (a crate, a platform made
  of one), which is not ground; or no level with collision is loaded.
- **A thing just under a ceiling finds the ceiling**: the line starts `lift` above the
  entity, and whatever of the level is in that half metre is met first. For a thing
  that flies, set `.lift(0.0)`, as the drone does.
- **The thing creeps sideways on a slope**: it is moved along the normal. Set only its
  `y`, as `settle` does.
- **The height is a frame old**: the probe runs after `Update`, like every sensor of
  this chapter.

### Used in

Every example in which `GroundProbe` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`guards`](guards.md#the-guards-example) | `GroundProbe` at `examples/guards/src/lib.rs` line 683 | The crate that settles on the ramp, and the drone's shadow |
| [`playground`](../blender/playground.md#the-playground-example) | `GroundProbe` at `examples/playground/src/lib.rs` line 122 | Registered as a property, for the drone and the boulder |

### What it costs

- Console status: **passed on a console**, in `guards` (27 December 2026).
- One line down a frame for each probe (`Collision::ray`), and a short one: the
  triangles in the lookup cells under the entity
  ([What collision costs](../collision/costs.md)).
- Nothing is allocated per frame; `Ground` is written only when it differs.
- Unlike a `LineOfSight`, a probe has no `every`: it looks each frame, also while the
  clock is stopped. Remove the component from things that have come to rest for good.
- A game with no `GroundProbe` has none of the code.

## The `GroundProbe` and `Lift` properties

### What it does

Gives an object of a level a ground probe, with no code for that object: the ground
under it is kept in its `Ground`.

### Where to put it in Blender

On any object: Object tab → Custom Properties → New
([Adding a custom property in Blender](../blender-properties.md#adding-a-custom-property-in-blender)).
Both are numbers (Float). With the engine's add-on the view shows the probe as a line
down from `Lift` above the object, with a small cross at its end
([Hints in the 3D view](../workflow/addon.md#hints-in-the-3d-view)).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `GroundProbe` | metres: how far down it looks | not there: no probe. (The add-on fills in 2 when it adds the property) | The reach: `GroundProbe::new(value)` |
| `Lift` | metres | 0.5 | How far above the object the line starts: `.lift(value)` |

### What it becomes in the game

A [`GroundProbe`](../reference.md#groundprobe) on the object's entity, and with it a
[`Ground`](../reference.md#ground) that the engine keeps up to date.

### Example

The boulder of [`examples/playground`](../blender/playground.md), whose foot is under the
ground:

From `examples/playground/make-assets.py`, lines 221-222:

```python
# Sunk 0.7 metres into the ground: found only because its look down begins higher up.
level.box("Boulder", (-0.6, -0.6, -0.6), (0.6, 1.0, 0.6), STONE, at=(-1.5, -0.7, -2), extras={"GroundProbe": 0.5, "Lift": 0.9, "WalkOn": True})
```

and the game registers it once: `app.property::<GroundProbe>("GroundProbe")`.

### The same from code

`GroundProbe = 5` is the crate of `examples/guards`:

From `examples/guards/src/lib.rs`, lines 726-726:

```rust
            GroundProbe::new(5.0),
```

and `GroundProbe = 10` with `Lift = 0` is its drone:

From `examples/guards/src/lib.rs`, lines 683-683:

```rust
            GroundProbe::new(10.0).lift(0.0),
```

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes them into the scene file as
   numbers.
3. **Spawn**: `Scenes::spawn_under` gives the object's entity its `Properties`.
4. **The rule**: `app.property::<GroundProbe>("GroundProbe")` runs
   `GroundProbe::from_property` (`crates/bevy_ps2/src/sight.rs`) as soon as the entity
   has its `Properties`: `GroundProbe::new(number)`, then `Lift` if it is there.
5. Adding the component adds `Ground` and puts the ground job on the engine's list
   (`enlist_ground`).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the drone, whose probe reaches 5 metres, or the boulder, sunk 0.7 metres into the ground with `Lift` 0.9. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| Drone: `"GroundProbe": True`, a tick box | It arrives as 1, a probe that reaches one metre: the drone at 1.9 finds no ground. The build warns `LVL_Playground: object 'Drone': 'GroundProbe' should be a number, and is on`. | 22 passed, 1 failed: "it knows how high it is, and the boulder that it is 0.7 metres in the ground" |
| Drone: `"GroundProbe": "deep"` | No component | The same one |
| Drone: `WalkOn` taken out | No ground at all: two levels are loaded, and the probe does not know which one is meant | The same one |
| Boulder: `"GroundProbe": 0` | It still finds its ground: between the object's place and `Lift` above it the line looks as before | All 23 pass |
| Boulder: `Lift` taken out | 0.5, and the ground is 0.7 above the boulder's place: not found | 22 passed, 1 failed: "it knows how high it is, and the boulder that it is 0.7 metres in the ground" |
| Boulder: `"Lift": -1` | Counts as 0: not found | The same one |
| Boulder: `GroundProbe` taken out, `Lift` left | Nothing: `Lift` is only read beside it | The same one |
| `src/lib.rs`: the line `.property::<GroundProbe>("GroundProbe")` taken out | Nothing: the values stay in the objects' `Properties` | The same one |

### Common mistakes

- **Two levels are loaded and nothing is found**: the probe looks in the one level there is.
  With two, put [`WalkOn`](../characters/from-blender.md#the-walkon-property) beside it.
- **The property does nothing**: the game did not register it.
- **`found` stays false in the game**: the level has no collision under the object
  (`ColliderMarker` objects or a `COL_` collection:
  [Level collision from Blender](../collision.md#level-collision-from-blender)).

### Used in

Every example in which `"GroundProbe"` or `"Lift"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"GroundProbe"` at `examples/playground/make-assets.py` line 219; `"Lift"` at line 222 | The drone's height over the ground; the boulder, whose foot is under it |

### Limits and messages

- One probe an object, straight down in the world, whatever way the object is turned.
- The exporter must have **Include → Custom Properties** on, or nothing arrives.
- Console status: **passed on a console**, in `playground`
  (28 December 2026).

## Related chapters

- [Seeing and sensing](../sight.md): the other sensor, `LineOfSight`.
- [A guard's state machine, and the `guards` example](guards.md): the example the code
  on this page is from.
- [Rays](../collision.md#rays): the ray underneath, to cast yourself.
- [A character that walks and jumps](../characters.md): what finds its own floor.
- Reference: [`GroundProbe`](../reference.md#groundprobe),
  [`Ground`](../reference.md#ground).
