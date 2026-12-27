# Feet on the ground, hands on points

Two-bone inverse kinematics: a leg bent so the foot stands on the ground under it, an
arm bent so the hand reaches a point. This chapter has the guide, the two features in
short and the example.

## Feet on the ground

An animation is made on flat ground. On a step, one foot of a standing character hangs
in the air and the other sinks into the stair. A `FootIk` mends that every frame, after
the animation (and any `AnimationBlend`) has posed the bones and before the mesh is bent
to them. Put it on the entity the character was spawned under, the one whose
`Transform` is where its feet are:

```rust
let hero = commands.spawn(Transform::from_translation(start)).id();
scenes.spawn_under(strider, hero, &mut commands);
commands.entity(hero).insert(
    FootIk::new(
        "Hips",                                      // the bone that carries both legs
        [
            Leg::new("Thigh.L", "Shin.L", "Foot.L"), // thigh, shin, foot: Blender names
            Leg::new("Thigh.R", "Shin.R", "Foot.R"),
        ],
    )
    .reach(0.35, 0.35),                              // a foot moves at most 35 cm up or down
);
```

Each frame, for each leg:

1. the floor under the ankle is looked up in every loaded level's collision (a level
   from Blender, or one handed over with `Scenes::add_collision`);
2. the foot is to go up or down by how far that floor is above or below the character's
   own (its `Transform`), within the reach; where there is no floor it stays as the
   animation has it;
3. if a foot has to go down, the hips go down by as much, so that leg can reach;
4. the thigh and shin are turned (`two_bone_ik`, below) so the ankle comes to its new
   place. The knee bends the way the animation bends it; where the animation holds the
   leg straight, towards `pole` (forwards, +z, by default). The foot keeps the turn the
   animation gives it, so it stays level.

The animation's own steps are kept: a marching foot rises from the step it is on, not
from the floor the character stands on. Changes of the floor under a foot are followed
smoothly (`follow`, 15 a second by default), and `weight` mixes the whole with the
animation's own pose: set it towards 0 in a jump and back to 1 on landing. Nothing is
piled up from frame to frame: what the animation does not pose again is put back first.

An armature without foot bones (FFNano's skeleton ends at the shins) names the end of
the leg as a point along the shin: `Leg::without_foot("UpperLeg.L", "LowerLeg.L", 0.38)`.

`solved()` says how many feet were placed last frame, `rise()` how far each was moved.

**Two bones, any bones.** `two_bone_ik(root, mid, end, target, pole)` is the arithmetic
on its own: three joints in the world (shoulder, elbow, wrist), the point to reach, and a
direction for the elbow. It gives two turns in the world's axes: the first turns the
whole limb about `root`, the second the lower bone about the middle joint's new place.
`turn_in_parent(turn, parent_rotation)` makes a turn in the world into what to put
before a bone's own `Transform::rotation`. Out of reach the limb points straight at the
target; too close, it folds as far as it can. It uses no `acos` or `asin` (on the
console each would be a long call to a software routine): the law of cosines on squared
lengths, and the turns built from directions. It matches the textbook `acos` answer to
within a tenth of a millimetre (a unit test of 20 000 random limbs against it, worked out
in double precision).

**Cost.** For a character: two floor lookups, about a dozen places worked out from the
bones' parents, two solves (each a few square roots and two 3×3 frames made into
rotations), and the bones' rotations changed, which also makes Bevy pass their
transforms down again. A few hundred float operations a character; **not measured on a
console yet**. A game without a `FootIk` has none of its code.

## Hands on points

[`HandIk`](reference.md#handik) does for the arms what `FootIk` does for the legs, with
the points given by the game: a ledge held while climbing, the top of a wall vaulted
over, a door handle. Put it on the same entity, naming the arms' bones; set its
`targets` every frame (`None` for an arm the animation alone should pose):

```rust
commands.entity(hero).insert(HandIk::new([
    // No hand bones: each hand is 0.25 m along its forearm.
    Leg::without_foot("UpperArm.L", "LowerArm.L", 0.25),
    Leg::without_foot("UpperArm.R", "LowerArm.R", 0.25),
]));

// Each frame, climbing ([`Climb`](collision.md#2e-climbing-the-body-on-a-spring)):
hand_ik.targets = climb.hands().map(Some);
foot_ik.weight = 0.0; // no floor under the feet while hanging
```

Each elbow bends towards `pole` (backwards, by default) and out to its own side. A hand
out of reach is put as near as the arm goes. It runs after the animations, the blends
and `FootIk`; `examples/climb` holds a figure's hands (it has no climbing animation) to
a ledge it hangs from, and checks they are within 3 cm of it.

## The features of this chapter, one by one

### Feet on the ground

#### What it is

An animation is made on flat ground. On a step, one foot of a standing character hangs
in the air and the other sinks into the stair. A `FootIk` mends that every frame: it
finds the floor under each ankle, lowers the hips when a foot must reach lower, and
turns each thigh and shin so the foot comes to its place.

#### Turn it on

Put a [`FootIk`](reference.md#footik) on the entity the character was spawned
under, the one whose `Transform` is where its feet are, and name the leg bones as they
are in Blender. A game without a `FootIk` has none of its code: it costs nothing unless
used.

#### Smallest example

```rust
let hero = commands.spawn(Transform::from_translation(start)).id();
scenes.spawn_under(strider, hero, &mut commands);
commands.entity(hero).insert(
    FootIk::new(
        "Hips",                                      // the bone that carries both legs
        [
            Leg::new("Thigh.L", "Shin.L", "Foot.L"), // thigh, shin, foot: Blender names
            Leg::new("Thigh.R", "Shin.R", "Foot.R"),
        ],
    )
    .reach(0.35, 0.35),                              // a foot moves at most 35 cm up or down
);
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `max_lift`, `max_drop` | 0.5 each | Metres a foot may be moved up and down; `.reach(lift, drop)` sets both |
| `pole` | +z (forwards) | Which way the knees bend where the animation holds a leg straight |
| `weight` | 1 | 0 is the animation alone; set it towards 0 in a jump |
| `follow` | 15 | How quickly the feet follow a change of floor, a rate a second; 0 is at once |
| `pelvis` | the bone given | `None`: the hips stay where the animation has them |
| `Leg::without_foot(hip, knee, length)` | | For an armature without foot bones: the leg ends that far along the shin |
| `solved()`, `rise()` | | Feet placed last frame; how far each was moved |
| `bones_found()` | `None` before the spawn | Whether every bone named was found |

#### Blender properties

- [A bone's name](animation.md#bone-names): the legs are named by their bones.

The component itself is set in code.

#### Example program

- [`feet`](#the-feet-example): a character on stairs and a slope, each foot on the
  floor under it, the hips lowered, the knees bending forwards.

#### Used in

Every example in which `FootIk`, `Leg`, `Ankle`, `two_bone_ik` or `turn_in_parent` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `Leg` at `examples/climb/src/lib.rs` line 231 |  |
| [`feet`](#the-feet-example) | `FootIk` at `examples/feet/src/lib.rs` line 207; `Leg` at line 210 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- For a character: two floor lookups, two solves and the bones' rotations changed; a
  few hundred float operations, not measured on a console.
- The floor is looked up in every loaded level's collision (from Blender, or handed
  over with `Scenes::add_collision`). Where there is no floor the foot stays as animated.
- Two legs. `two_bone_ik` is there on its own for any other two-bone limb.
- A bone that is not found is printed once (`FootIk: no bone called "..."`).

#### Guide and reference

- Guide: [More for models: 7. Feet on the ground](#feet-on-the-ground)
- Reference: [`FootIk`](reference.md#footik), [`Leg`](reference.md#leg),
  [`Ankle`](reference.md#ankle), [`two_bone_ik`](reference.md#two_bone_ik),
  [`turn_in_parent`](reference.md#turn_in_parent)
- Related features: [Hands on points](#hands-on-points-1), [Bones and skins](animation.md#bones-and-skins),
  [Level collision from Blender](collision.md#level-collision-from-blender)

### Hands on points

#### What it is

`HandIk` does for the arms what `FootIk` does for the legs, with the points given by
the game: a ledge held while climbing, the top of a wall vaulted over, a door handle.
Each arm with a target is turned at the shoulder and the elbow so its hand comes
there, or as near as the arm reaches.

#### Turn it on

Put a [`HandIk`](reference.md#handik) on the entity the character was spawned under
and name the arms' bones. Set its `targets` every frame. A game without one has none of
its code: it costs nothing unless used.

#### Smallest example

```rust
commands.entity(hero).insert(HandIk::new([
    // No hand bones: each hand is 0.25 m along its forearm.
    Leg::without_foot("UpperArm.L", "LowerArm.L", 0.25),
    Leg::without_foot("UpperArm.R", "LowerArm.R", 0.25),
]));

// Each frame, while climbing:
hand_ik.targets = climb.hands().map(Some);
foot_ik.weight = 0.0; // no floor under the feet while hanging
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `targets` | `[None, None]` | Where each hand is to be, in the world; `None` leaves the arm as animated |
| `pole` | −z (backwards) | Which way the elbows bend, in the character's axes; each also bends out to its own side |
| `weight` | 1 | 0 is the animation alone; 1 puts the hands on their targets |
| `Leg::new(upper, fore, hand)` | | An arm with a hand bone |
| `Leg::without_foot(upper, fore, length)` | | An arm without one: the hand is that far along the forearm |
| `solved()` | | Hands placed last frame |
| `bones_found()` | `None` before the spawn | Whether every bone named was found |

#### Blender properties

- [A bone's name](animation.md#bone-names): the arms are named by their bones.

The component and its targets are set in code.

#### Example program

- [`climb`](climbing/climb.md#the-climb-example): a figure without a climbing animation, its hands
  held to the ledge it hangs from; a check that they are within 3 cm of it.

#### Used in

Every example in which `HandIk`, `Leg` or `two_bone_ik` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `HandIk` at `examples/climb/src/lib.rs` line 230; `Leg` at line 231 |  |
| [`feet`](#the-feet-example) | `Leg` at `examples/feet/src/lib.rs` line 210 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- It runs after the animations, the blends and `FootIk`.
- A hand out of reach is put as near as the arm goes.
- With a `FootIk` on the same character, set that one's `weight` to 0 while the hands
  hold something: hanging, there is no floor under the feet.
- Two arms. `two_bone_ik` is there on its own for any other two-bone limb.

#### Guide and reference

- Guide: [More for models: 8. Hands on points](#hands-on-points)
- Reference: [`HandIk`](reference.md#handik), [`Leg`](reference.md#leg),
  [`two_bone_ik`](reference.md#two_bone_ik)
- Related features: [Feet on the ground](#feet-on-the-ground-1), [Climbing](climbing/climb.md#climbing),
  [Grab points and vaulting](climbing.md#grab-points-and-vaulting), [Bones and skins](animation.md#bones-and-skins)

## The examples of this chapter

### The `feet` example

#### What it shows

Feet on the ground: a character on stairs and a slope, each foot put on the floor under
it, the hips lowered and the knees bending forwards.

#### Picture

![The example feet on screen](images/examples/feet.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc feet --run` |
| In a browser | `./x web feet --run` |
| On a console | `./x ps2 feet --release --run` |
| Its checks | `./x pc feet --test`, `./x web feet --test`, `./x ps2 feet --release --test` |

#### Controls

Left stick: walk. Cross: march on the spot, or stand. Triangle: feet on the ground on and
off. In a test and on a console a script plays the first seconds.

#### What it checks

11 checks (`./x pc feet --test`); the program prints each with `ok` or `FAIL`:

- every bone named was found
- both feet are placed
- across the slope, both soles on the floor (within 3 cm)
- the character stands on the second step
- one foot on each of two steps: the right one lowered a step
- on the stairs, both soles on the floor (within 3 cm)
- the hips come down by a step
- both knees bend forwards
- marching on the way, both feet were placed
- the character is drawn
- the sky is in the top corner

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 235 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 137; `SceneId` at line 79 |
| [`CH_<Name>` collections](BLENDER.md#ch_name-collections) | the file `assets/characters/CH_Strider.glb` |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 249; `.animation` at line 304 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 304 |
| [Bone names](animation.md#bone-names) | `.entity_named` at `src/lib.rs` line 349 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Strider.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 102 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 189; `.ground` at line 194 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 244 |
| [Feet on the ground](#feet-on-the-ground-1) | `FootIk` at `src/lib.rs` line 207; `Leg` at line 210 |
| [Hands on points](#hands-on-points-1) | `Leg` at `src/lib.rs` line 210 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 247; `GamepadButton` at line 272 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 258 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 169; `Camera3d` at line 226 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 385 |
- **Engine types:** [`AnimationPlayer`](reference.md#animationplayer),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FootIk`](reference.md#footik),
  [`FrameStats`](reference.md#framestats), [`Leg`](reference.md#leg),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`SceneId`](reference.md#sceneid), [`Scenes`](reference.md#scenes),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/feet/assets/`, made by `make-assets.py` (run it again to
  change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/feet/src/lib.rs`; `assets/characters/` holds the figure, made by `make-assets.py`.

#### See also

- Guide: [Feet on the ground](#feet-on-the-ground)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
