# Feet on the ground, hands on points

An animation is made once, for flat ground and empty hands. A game then puts the
character on stairs, on a slope, on a ledge: one foot hangs in the air, the other sinks
into a step, the hands grasp at nothing. This chapter is about mending that every
frame, after the animation has posed the bones: a leg is bent so that its foot stands
on the floor under it, an arm so that its hand reaches a point the game names.

The method is called [**inverse kinematics**](glossary.md#animation) ("IK"): instead
of saying how far each bone turns and seeing where the foot ends up, you say where the
foot must be and the engine works out the turns. With two bones (thigh and shin, upper
arm and forearm) that is a small sum with one answer, once you say which way the knee
or elbow bends.

![A figure of brown boxes stands on brown stairs, seen from the front and a little to one side; its knees are bent and one foot is a step lower than the other; the text reads FEET ON THE GROUND: ON, LEFT +0.00 M, RIGHT -0.15 M](images/ik/feet-on.png)
*`feet` at the end of its script, on the stairs: the right foot is on the first step,
the left on the second, and the hips have come down by the height of a step.*

**Console status.** `feet` and `climb` passed on a console on 27 December 2026, as on a PC and
in a browser. No time has been measured there.

## In this chapter

| You want | Use | Part |
|---|---|---|
| Feet that stand on steps and slopes | [`FootIk`](reference.md#footik), [`Leg`](reference.md#leg) | [Feet on the ground](#feet-on-the-ground) |
| A hand that holds a ledge, a handle, the top of a wall | [`HandIk`](reference.md#handik) | [Hands on points](#hands-on-points) |
| The sum on its own, for any two bones | [`two_bone_ik`](reference.md#two_bone_ik), [`turn_in_parent`](reference.md#turn_in_parent) | [Two bones, any bones](#two-bones-any-bones) |

The example [`feet`](#the-feet-example) is read through from its first line here. The
hands are shown by [`climb`](climbing/climb.md#the-climb-example), which belongs to
the chapter on climbing.

## Feet on the ground

A [`FootIk`](reference.md#footik) is a component. Put it on the entity the character
was spawned under, the one whose `Transform` is where its feet would be on flat ground,
and name the leg bones as they are called in Blender. From then on the engine places
the feet every frame. A game without a `FootIk` has none of its code.

### The smallest working code

`examples/feet` spawns its character, `Strider`, under an entity of its own and gives
that entity the `FootIk`:

From `examples/feet/src/lib.rs`, lines 199-217:

```rust
    // The character: spawned under an entity of our own, whose `Transform` is where its
    // feet are. `FootIk` goes on that entity, with the names of the bones in Blender.
    let strider = scenes
        .load("characters/CH_Strider.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the character: {error:?}"));
    let hero = commands
        .spawn((
            Transform::from_translation(start),
            FootIk::new(
                "Hips",
                [
                    Leg::new("Thigh.L", "Shin.L", "Foot.L"),
                    Leg::new("Thigh.R", "Shin.R", "Foot.R"),
                ],
            )
            .reach(STEP, STEP),
        ))
        .id();
    scenes.spawn_under(strider, hero, &mut commands);
```

- `"Hips"` is the bone that carries both legs. It is moved down when a foot has to
  reach lower than the character stands.
- Each [`Leg`](reference.md#leg) names three bones: the thigh (it turns at the hip),
  the shin (it turns at the knee) and the foot (its head is the ankle). The left leg
  comes first.
- `.reach(STEP, STEP)` says how far a foot may be moved up and down, in metres: 0.35
  here, the highest step the example's character walks up. Without it, 0.5 each way.
- `scenes.spawn_under` puts the character's bones and meshes under `hero`
  ([Animations from Blender](animation.md)). The `FootIk` looks the bones up by name
  the first frame after that.

There must also be a floor to find. `FootIk` asks every loaded level's collision: a
level loaded from Blender has one, and a level made in code is handed over once, as
the example does:

From `examples/feet/src/lib.rs`, lines 189-197:

```rust
    let collision = Collision::from_triangles(triangles);
    // The character starts on the slope: on the floor under where it stands.
    let start = Vec3::new(ON_SLOPE.x, 5.0, ON_SLOPE.z);
    let start = Vec3::new(
        start.x,
        collision.ground(start, 0.0).unwrap_or(0.0),
        start.z,
    );
    let level = scenes.add_collision(collision);
```

### What happens each frame

The engine does this after the animation (and any blend of animations) has posed the
bones, and before the mesh is bent to them. For each leg:

1. the floor under the ankle is looked up, in every loaded level: the highest floor no
   more than `max_lift` above the character's own floor (the height of its
   `Transform`);
2. the foot is to go up or down by how far that floor is above or below the
   character's own, at most `max_lift` up and `max_drop` down; where there is no floor
   under the ankle, it stays where the animation has it;
3. if a foot has to go down, the hips go down by as much, so that leg can reach;
4. the thigh and the shin are turned so that the ankle comes to its new place. The
   knee bends the way the animation bends it; where the animation holds the leg
   straight, towards `pole` (forwards, +z, by default). The foot bone keeps the turn
   the animation gave it in the world, so a flat foot stays flat.

The animation's own steps are kept: a marching foot rises from the step it is on, not
from the floor the character stands on. A change of the floor under a foot is followed
smoothly, not in one frame (`follow`). And nothing piles up from frame to frame: before
it starts, the engine puts back what it changed last frame, unless the animation has
posed that bone again.

### Fading it in and out

`weight` mixes the placed feet with the animation's own pose: 1 is all of it, 0 none.
Set it towards 0 in a jump, when there is no floor to stand on, and back to 1 on
landing. `feet` fades it over a fifth of a second when △ switches the feet on or off:

From `examples/feet/src/lib.rs`, lines 309-314:

```rust
    // The feet fade in and out rather than jump.
    let target = if stage.feet { 1.0 } else { 0.0 };
    let weight = ik.weight + (target - ik.weight).clamp(-5.0 * seconds, 5.0 * seconds);
    if ik.weight != weight {
        ik.weight = weight;
    }
```

![The same figure on the same stairs, standing taller with straighter legs and both feet at one height, so that the foot over the lower step is in the air](images/ik/feet-off.png)
*The frame of the picture at the top of this chapter, with `weight` held at 0: the
animation alone. The character stands at the height of the second step, so the foot
over the first step hangs a step's height above it. (The text still reads RIGHT -0.15:
`rise()` is what the foot would be moved by, before `weight`.)*

### What it did

Two methods say what the last frame did: `solved()` is how many feet were placed (0, 1
or 2), and `rise()` how far each is raised, left then right, in metres (negative:
lowered; before `weight` is applied). `feet` writes them on screen:

From `examples/feet/src/lib.rs`, lines 326-332:

```rust
    let [left, right] = ik.rise();
    let line = format!(
        "FEET ON THE GROUND: {}   LEFT {:+.2} M   RIGHT {:+.2} M",
        if stage.feet { "ON" } else { "OFF" },
        left,
        right
    );
```

`bones_found()` is `None` until the character has been spawned, then `Some(true)`, or
`Some(false)` if a bone named is not in it. A missing bone is also printed once:
`FootIk: no bone called "Hip"`.

### The Blender side

Nothing is set in Blender but names: the legs are found by the names of their bones in
the armature ([Animations from Blender](animation.md) has the rules for armatures).
`Strider` is laid out as Blender lays out a person:

```text
Root ─ Hips ─ Torso ─ Head
            ├ Thigh.L ─ Shin.L ─ Foot.L
            └ Thigh.R ─ Shin.R ─ Foot.R
```

Three things in the armature matter:

- **A bone for the hips that carries both thighs.** Give `FootIk` its name.
- **Knees a little bent in the rest pose and in standing animations.** A bent knee
  tells the engine which way to bend it further. A leg held dead straight bends towards
  `pole`.
- **A foot bone whose head is at the ankle**, or none. An armature that ends at the
  shins names the end of the leg as a point along the shin instead:
  `Leg::without_foot("UpperLeg.L", "LowerLeg.L", 0.38)` is a leg that ends 0.38 m along
  its shin bone from the knee (in the bone's own units, so metres unless the armature
  is scaled). `examples/climb` uses the same call for
  [arms without hand bones](#hands-on-points).

### Two bones, any bones

`FootIk` is built on a function you can call yourself for any limb of two bones:
`two_bone_ik(root, mid, end, target, pole)`. It takes three joints where they are now
in the world (hip, knee, ankle; or shoulder, elbow, wrist), the point the end should
reach, and a direction for the middle joint to bend towards. It gives back two turns
in the world's axes: the first turns the whole limb about `root`, the second then
turns the lower bone about the middle joint's new place.

- Out of reach, the limb points straight at the target. Too close, it folds as far as
  the two bones allow. The bones' lengths never change.
- Only the part of `pole` that lies across the line from `root` to `target` counts. If
  it lies along that line, the limb keeps the side it bends to now.
- `turn_in_parent(turn, parent_rotation)` makes a turn in the world into what to put
  before a bone's own `Transform::rotation`: `bone.rotation =
  turn_in_parent(turn, parent_rotation) * bone.rotation`.

No example calls it directly. The engine's own use is `place_one` in
`crates/bevy_ps2/src/ik.rs` (the legs) and `place_hands` in
`crates/bevy_ps2/src/hands.rs` (the arms): both read the joints' places from the
bones' `Transform`s and their parents', call `two_bone_ik`, and write the two turns
back with `turn_in_parent`.

It uses no `acos` or `asin`, each of which would be a long call to a software routine
on the console: the middle joint's place comes from the law of cosines on squared
lengths, and the turns are built from directions, which needs only square roots. A
unit test of 20,000 random limbs matches the textbook `acos` answer, worked out in
double precision, to within a tenth of a millimetre.

### Settings and defaults

| Setting of `FootIk` | Default | What it is |
|---|---|---|
| `max_lift`, `max_drop` | 0.5 each | Metres a foot may be moved up and down; `.reach(lift, drop)` sets both |
| `pole` | +z (forwards) | Which way the knees bend where the animation holds a leg straight, in the character's own axes; `.pole(direction)` sets it |
| `weight` | 1 | 0 is the animation alone, 1 the feet fully placed |
| `follow` | 15 | How quickly the feet follow a change of floor, as a rate a second (15: nearly there in a fifth of a second); 0 is at once |
| `pelvis` | the bone given to `new` | `None`: the hips stay where the animation has them, and a foot that cannot reach stays short |
| `legs` | the two given to `new` | Left, then right |
| `Leg::new(thigh, shin, foot)` | | A leg with a foot bone |
| `Leg::without_foot(thigh, shin, length)` | | A leg without one: it ends that far along the shin |
| `solved()`, `rise()`, `bones_found()` | 0, zeros, `None` | What the last frame did |

### Try changing

Edits to `examples/feet/src/lib.rs`; the example has 11 checks.

| Change | What you see | What the checks report |
|---|---|---|
| A short reach: `.reach(STEP, STEP)` becomes `.reach(0.1, 0.1)` | On the stairs the right foot goes down 10 cm and stops 5 cm above its step (the steps are 15 cm) | 8 passed, 3 failed: "one foot on each of two steps: the right one lowered a step", "on the stairs, both soles on the floor (within 3 cm)", "the hips come down by a step" |
| A wrong name: the `"Hips"` given to `FootIk::new` becomes `"Hip"` | The program prints `FootIk: no bone called "Hip"` and no foot is ever placed: on the stairs the right foot hangs 15 cm up | 5 passed, 6 failed: "every bone named was found", "both feet are placed", "marching on the way, both feet were placed" and the three of the row above. The slope check still passes: the slope is gentle enough that the animation alone is within 3 cm there |
| Never fade in: `let target = if stage.feet { 1.0 } else { 0.0 };` becomes `let target = 0.0;` | The animation alone (the picture under [Fading it in and out](#fading-it-in-and-out)) | 7 passed, 4 failed: "both feet are placed", "on the stairs, both soles on the floor (within 3 cm)", "the hips come down by a step", "marching on the way, both feet were placed" |
| Hips that stay: set `pelvis` to `None` on the `FootIk` before it is spawned | On the stairs the right leg stretches straight and its sole still ends 14 cm above the step | 8 passed, 3 failed: "on the stairs, both soles on the floor (within 3 cm)", "the hips come down by a step", "both knees bend forwards" |
| Knees told to bend backwards: add `.pole(Vec3::NEG_Z)` after `.reach(STEP, STEP)` | Nothing changes: `Strider`'s knees are a little bent in every pose, and a bent knee keeps its side. `pole` only decides for a straight leg | All 11 still pass |
| A leg without its foot bone: `Leg::new("Thigh.R", "Shin.R", "Foot.R")` becomes `Leg::without_foot("Thigh.R", "Shin.R", 0.40)` | The ankle is placed as before (the shin is 0.40 m long), but the foot bone is no longer held level: it turns with the shin (`place_one` in `crates/bevy_ps2/src/ik.rs`) | All 11 still pass (tried in one run with the row above) |

### Common mistakes

- **Nothing happens, and the console prints `FootIk: no bone called "..."`**: a name is
  not the bone's name in Blender. Names are compared exactly. `bones_found()` is then
  `Some(false)`, and no foot is placed until the component is made again.
- **Nothing happens and nothing is printed**: there is no floor to find. A level made
  in code must be handed over with `Scenes::add_collision`; or the `FootIk` is not on
  the entity the character was spawned under (the one that gets its `AnimationPlayer`).
- **A foot stays in the air on a high step**: the step is further than `max_lift` or
  `max_drop`. Raise them with `.reach`.
- **The legs stretch straight and a foot still does not reach**: `pelvis` is `None`, or
  names a bone that does not carry the thighs.
- **The feet paddle in the air in a jump**: the floor is still within reach under
  them. Set `weight` towards 0 while the character is off the ground.
- **The character sinks into the ground**: its own `Transform` is not at floor height.
  `FootIk` measures from there; put the entity on the floor first (the example uses
  `Collision::ground`, a game with a walking character has it from
  [the character controller](characters.md)).
- **With `HandIk` on the same character, the hands drift off their points**: `FootIk`
  may move the hips after the hands were placed. Set its `weight` to 0 while the hands
  hold something.

### Used in

Every example in which `FootIk` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`feet`](#the-feet-example) | `FootIk` at `examples/feet/src/lib.rs` line 207 | A `FootIk` with two legs of three bones on its one character, faded with `weight` |

### What it costs

Console status: **passed on a console**, in `feet` (27 December 2026). Measured there on 28
December 2026 on a knight of 16 bones: 0.31 ms a frame. It was 0.57 while the way from a
joint up to the root was climbed again for each joint; now it is climbed once for a leg, from the foot,
and the shin and the thigh are found on the way.

For each character, each frame: two floor lookups
([what a lookup costs](collision/costs.md#what-collision-costs-and-its-limits)), about
a dozen places worked out from the bones' parents, two solves (each a few square roots
and two frames of three axes made into rotations), and up to seven bones' `Transform`s
changed, which also makes Bevy pass their transforms down again. Nothing is allocated.
Limits: two legs for each `FootIk`; one hips bone.

## The `feet` example

### What it shows

Feet on the ground: a character of boxes on a slope and on stairs, each foot put on
the floor under it, the hips lowered and the knees bending forwards. A line of text
shows whether the feet are on, and how far each foot is raised or lowered.

![A figure of brown boxes walks down a green slope towards brown stairs, one leg bent more than the other so that both feet are on the ground](images/examples/feet.png)
*`feet` after two and a half seconds: the character on its way from the slope to the
stairs.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc feet --run` |
| In a browser | `./x web feet --run` |
| On a console | `./x ps2 feet --release --run` |
| Its checks | `./x pc feet --test`, `./x web feet --test`, `./x ps2 feet --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Walks the character |
| ✕ | Space | Marches on the spot, or stands |
| △ | F | Feet on the ground on and off (they fade over a fifth of a second) |

In the PC's window and on the web page the character waits for you; F1 (or "Play by
itself" on the page) starts the script. In a test and on a console the script plays the
first 320 frames: it stands the character across the slope, then walks it to the
stairs. The keys are the fixed ones of [Keyboard and mouse](input.md#keyboard-and-mouse).

### Its assets

One file, `assets/characters/CH_Strider.glb`, written by `make-assets.py`: a figure of
nine boxes, each hanging on one of nine bones (the armature is drawn under
[The Blender side](#the-blender-side)), with two animations, "Stand" (still) and
"March" (each knee lifted in turn, on the spot). The thigh is 0.42 m and the shin
0.40 m, the ankle 0.08 m above the sole, and the knees are a little bent at rest,
forwards. The build converts the file to `characters/CH_Strider.scn`
([Assets and file names](assets.md)). To change the figure, edit the lengths at the top
of the script and run `python3 examples/feet/make-assets.py`.

The level (a floor, four steps of 0.15 m and a slope) is made in code.

### A tour of the source

Everything is in `examples/feet/src/lib.rs`.

**1. The `App`.**

From `examples/feet/src/lib.rs`, lines 99-108:

```rust
fn main() {
    println!("feet");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .add_systems(Startup, setup)
        .add_systems(Update, (walk, hud).chain())
        .add_systems(First, checks)
        .run();
}
```

There is no system for the feet: the `FootIk` component is all it takes. `walk` moves
the character and picks its animation, `hud` writes the line of text, and `checks`, in
`First`, measures the frame that was just drawn.

**2. `setup`: a level to stand on.** The floor, the top of the slope and the four steps
are boxes, each a mesh to see and twelve triangles to stand on; the slope is four
triangles more.

From `examples/feet/src/lib.rs`, lines 155-163:

```rust
    for step in 0..4 {
        let from = STAIRS_AT + TREAD * step as f32;
        let shade = 150 + 20 * step as u8;
        boxes.push((
            Vec3::new(from, 0.0, -1.5),
            Vec3::new(5.0, RISE * (step + 1) as f32, 1.5),
            Color(shade, shade - 30, 100),
        ));
    }
```

The triangles become a `Collision`, handed to the engine with `Scenes::add_collision`,
and the character is spawned with its `FootIk` (both quoted under
[The smallest working code](#the-smallest-working-code)).

**3. `walk`: the character itself is moved as simply as can be.** Its `Transform` is
put on the floor under its middle, at most one step up, with the level's own `ground`
question ([Collision](collision.md#the-two-questions-for-walking-ground-and-push_out)).
That is the "character's own floor" the feet are measured from.

From `examples/feet/src/lib.rs`, lines 290-308:

```rust
    at.translation += step;
    // On the floor under its middle: the highest it can step up to, or anything below.
    if let Some(floor) = scenes
        .collision(stage.level)
        .and_then(|level| level.ground(at.translation, STEP))
    {
        at.translation.y = floor;
    }
    // Its animation, looked up by name.
    let name = if stage.marching || step.length_squared() > 1e-8 {
        "March"
    } else {
        "Stand"
    };
    if let Some(number) = scenes.animation(stage.strider, name)
        && player.playing() != Some(number)
    {
        player.play(number);
    }
```

The same function fades `weight` (quoted under [Fading it in and out](#fading-it-in-and-out))
and keeps the camera beside the character.

**4. The part that plays by itself** is the top of `walk`: until frame 80 the goal is a
place on the slope, after that a place on the stairs chosen so that the character's
middle is just on the second step, its left foot over that step and its right foot
over the first.

From `examples/feet/src/lib.rs`, lines 259-268:

```rust
    if scripted {
        let goal = if stats.frame <= SLOPE_FRAME {
            ON_SLOPE
        } else {
            ON_STAIRS
        };
        let to = Vec3::new(goal.x - at.translation.x, 0.0, goal.z - at.translation.z);
        stage.marching = to.length() > 0.01;
        stage.feet = true;
        wanted = Some(to.clamp_length_max(1.0) / (SPEED * seconds).max(1e-6));
```

**5. `checks`** measures where the soles really are. `soles` finds each foot bone by
name, takes its place in the world, and compares the sole (the ankle less 0.08 m) with
the floor under it:

From `examples/feet/src/lib.rs`, lines 347-354:

```rust
    for (gap, name) in out.iter_mut().zip(["Foot.L", "Foot.R"]) {
        let foot = places
            .get(scenes.entity_named(player, name)?)
            .ok()?
            .translation();
        let floor = level.ground(foot, STEP)?;
        *gap = foot.y - ANKLE - floor;
    }
```

It measures once on the slope (frame 80) and once on the stairs (frame 320), and
reports at frame 320.

### What it checks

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

What they prove:

- **The bones were found and both legs are solved** (the first two, and "marching on
  the way, both feet were placed", which shows it also runs under a moving animation).
- **The feet are where the floor is** (the two "soles on the floor" checks): measured
  from the bones as drawn, on a slope where the two floors differ a little and on
  stairs where they differ by a whole step.
- **The amounts are right** ("the right one lowered a step": the left foot is moved by
  less than 1 cm and the right by 0.15 m down; "the hips come down by a step": the
  hips bone is 0.15 m lower than its 0.928 m at rest).
- **The knees bend the right way** ("both knees bend forwards": each knee is in front
  of the line from its hip to its ankle).
- **It is on screen** (the last two).

### Ideas to change

Edits to `examples/feet/src/lib.rs`, beyond those under [Try changing](#try-changing)
above.

| Change | What happens |
|---|---|
| Steps too high to climb: `const RISE: f32 = 0.15;` becomes `0.4` | Each step is now higher than `STEP` (0.35 m), so `walk` never lifts the character onto one: it walks on at floor height, inside the stairs, and no floor within reach is found under the feet. 7 passed, 4 failed: "the character stands on the second step", "one foot on each of two steps: the right one lowered a step", "on the stairs, both soles on the floor (within 3 cm)", "the hips come down by a step" |
| Both feet on one step: in `ON_STAIRS`, `STAIRS_AT + TREAD + 0.03` becomes `STAIRS_AT + TREAD * 1.5` | The character stops in the middle of the second step. Neither foot is moved and the hips stay up; the soles are on the floor all the same. 9 passed, 2 failed: "one foot on each of two steps: the right one lowered a step", "the hips come down by a step" |
| March all the time: in `walk`, `stage.marching = to.length() > 0.01;` becomes `stage.marching = true;` | The character marches on the spot on the stairs, each foot rising from its own step and coming back to it. All 11 still pass |
| Feet that follow slowly: in `walk`, set `ik.follow = 1.0;` every frame | The feet take seconds, not a fifth of a second, to settle after the floor under them changes: arriving on the stairs, the right foot sinks slowly to its step. All 11 still pass, narrowly: at the check the right foot is 9 mm short of its step |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 235 |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 249; `.animation` at line 304 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 304 |
| [Bone names](animation/bones.md#bone-names) | `.entity_named` at `src/lib.rs` line 349 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Strider.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 102 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 137; `SceneId` at line 79 |
| [`CH_<Name>` collections](blender/names.md#ch_name-collections) | the file `assets/characters/CH_Strider.glb` |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 189; `.collision` at line 293 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 244 |
| [Feet on the ground](#feet-on-the-ground) | `FootIk` at `src/lib.rs` line 207 |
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

### Console status

Passed on a console on 27 December 2026: 11 of 11 checks.

### Files

`examples/feet/src/lib.rs`; `examples/feet/make-assets.py` makes the figure in
`assets/characters/`. [The examples' gallery](gallery.md) runs it in a web page, with
its code beside it.

## Hands on points

[`HandIk`](reference.md#handik) does for the arms what `FootIk` does for the legs, but
the points come from the game, not from the floor: a ledge held while climbing, the top
of a wall vaulted over, a door handle. Each arm with a target is turned at the shoulder
and the elbow so that its hand comes there, or as near as the arm reaches. A game
without a `HandIk` has none of its code.

![A blue figure of boxes hangs by both hands from a brown ledge on a dark wall; the text reads ALONG THE LEDGE, GRABS 2](images/examples/climb.png)
*`climb`: the figure has no climbing animation. Its arms are up because a `HandIk`
holds both hands to the points on the ledge that the climb gives.*

### The smallest working code

`examples/climb` puts the component on the entity its figure is spawned under. The
figure has no hand bones, so each arm is named as an upper arm, a forearm and a length:

From `examples/climb/src/lib.rs`, lines 230-233:

```rust
            HandIk::new([
                Leg::without_foot("UpperArm.L", "LowerArm.L", HAND),
                Leg::without_foot("UpperArm.R", "LowerArm.R", HAND),
            ]),
```

`HAND` is 0.36: each hand is 0.36 m along its forearm from the elbow. An arm is
described with the same [`Leg`](reference.md#leg) as a leg; with a hand bone it would
be `Leg::new("UpperArm.L", "LowerArm.L", "Hand.L")`.

Then, every frame, the game says where the hands should be:

From `examples/climb/src/lib.rs`, lines 446-453:

```rust
    // The hands: on the ledge while climbing, as animated otherwise.
    let targets = match runner.doing {
        Doing::Climbing(climb) => climb.hands().map(Some),
        _ => [None; 2],
    };
    if hand_ik.targets != targets {
        hand_ik.targets = targets;
    }
```

- `targets` is two `Option<Vec3>`, left then right, in the world. `None` leaves that
  arm as the animation has it.
- `climb.hands()` is where a [`Climb`](climbing/climb.md#climbing) holds the ledge.
  Any two points will do.
- Comparing before writing keeps Bevy's change detection quiet on frames where nothing
  changed; it is not needed for the hands to work.

The engine places the hands after the animations, the blends and `FootIk`. Each elbow
bends towards `pole` (backwards by default) and out to its own side, away from the
other shoulder. A hand bone, if there is one, keeps the turn the animation gave it.

### Settings and defaults

| Setting of `HandIk` | Default | What it is |
|---|---|---|
| `targets` | `[None, None]` | Where each hand is to be, in the world, left then right; `None` leaves the arm as animated |
| `pole` | −z (backwards) | Which way the elbows bend, in the character's own axes; each also bends out to its own side |
| `weight` | 1 | 0 is the animation alone; 1 puts the hands on their targets; between, the hand goes that share of the way |
| `arms` | the two given to `new` | Left, then right |
| `solved()` | 0 | Hands placed last frame |
| `bones_found()` | `None` before the spawn | Whether every bone named was found; a missing one is printed once: `HandIk: no bone called "..."` |

### Try changing

Edits to `examples/climb/src/lib.rs` (its tour is in
[the chapter on climbing](climbing/climb.md#the-climb-example)); the example has
9 checks.

| Change | What you see | What the checks report |
|---|---|---|
| A wrong name: `"LowerArm.L"` in the first `Leg::without_foot` becomes `"Forearm.L"` | The program prints `HandIk: no bone called "Forearm.L"` and neither arm is placed: the figure hangs with its arms as the animation has them, up to 1.3 m from the ledge | 8 passed, 1 failed: "and the figure's hands were where the climb put them (3 cm)" |
| Points out of reach: `climb.hands().map(Some)` becomes `climb.hands().map(\|hand\| Some(hand + Vec3::Y * 1.0))` | The arms point straight up at points a metre above the ledge and end 0.92 m short of them | The same check fails |
| Half the way: after `hand_ik.targets = targets;` add `hand_ik.weight = 0.5;` | Each hand goes half the way from where the animation has it to the ledge (0.65 m short) | The same check fails |
| One hand only: `hand_ik.targets = targets;` becomes `hand_ik.targets = [targets[0], None];` | The left hand holds the ledge; the right arm stays as the animation has it | All 9 still pass: `watch` measures only the hands that have a target |
| A shorter right hand: in the second `Leg::without_foot`, `HAND` becomes `0.2` | The point put on the ledge is now 0.2 m along the right forearm instead of 0.36 m, so the forearm reaches past the ledge | All 9 still pass, narrowly: the check still measures the point 0.36 m along, and finds it 2.6 cm from the ledge |

### Common mistakes

- **The arms do not move**: `targets` are `None`, or `weight` is 0, or a bone's name is
  wrong (look for `HandIk: no bone called` in the output).
- **A hand stops short of its point**: the point is further from the shoulder than the
  arm is long. The arm then points straight at it. Move the body nearer (in `climb`
  the body hangs on a spring below the hands).
- **The elbows bend forwards, into the wall**: `pole` is in the character's own axes.
  If the character faces +z, backwards is −z, the default; for one that faces the
  other way, set `pole` to `Vec3::Z`.
- **The hands slide off their points with a `FootIk` on the same character**: hanging,
  there is no floor under the feet. Set the `FootIk`'s `weight` to 0 while the hands
  hold something.

### Used in

Every example in which `HandIk` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `HandIk` at `examples/climb/src/lib.rs` line 230 | Holds the hands of a figure without a climbing animation to the ledge it hangs from; a check measures that they are within 3 cm of it |

### What it costs

Console status: **passed on a console**, in `climb` (27 December 2026). Measured there on 28
December 2026 in an action game with a knight of 16 bones: 0.5 ms a frame with both hands
held to points, 0.1 ms on average over a run in which they mostly are not. (`FootIk` on the
same knight: 0.3 ms.)

For each arm with a target: about half a dozen places worked out from the bones'
parents, one solve, and two or three bones' `Transform`s changed. An arm without a
target costs nothing but the test. Limits: two arms for each `HandIk`.

## Related chapters

- [Animations from Blender](animation.md): armatures, bone names, and the animations
  whose poses this chapter corrects.
- [Collision](collision.md): the floor `FootIk` looks up, and levels made in code.
- [A character that walks and jumps](characters.md): what puts the character's own
  `Transform` on the floor.
- [Ledges, grabbing and climbing](climbing.md) and [Climbing](climbing/climb.md): where
  the hands' points come from.
