# Climbing

**Why:** a grab that can only end in "pull up" or "let go" is a ladder with one rung.
Once the character hangs, the player wants to move: along the ledge, up to the next
one, round to where there is room to climb over. A [`Climb`](../reference.md#climb) does
that, and keeps the body from looking glued to the hands.

Once a character hangs from a ledge (a [`Grab`](../reference.md#grab) from `vault_check`),
a `Climb` moves it: along the ledge hand over hand, up to a ledge above, over the top
onto the floor, or off it. It is plain data and one method, no system. The game keeps
the `Climb` in a component of its own, hands it the controls once a frame, and puts the
character where it says.

## The smallest working code

All of it is from the per-frame system of `examples/climb`. **Starting:** ✕ was pressed
while walking and `vault_check` offered a grab.

From `examples/climb/src/lib.rs`, lines 375-380:

```rust
if let (Some(LedgeMove::Grab(grab)), true) = (story.offer, input.jump)
    && let Some(climb) = Climb::start(&grab, collision, ledges, feet, rules)
{
    story.grabs += 1;
    runner.facing = climb.facing();
    runner.doing = Doing::Climbing(climb);
```

`Climb::start` takes the grab, the level's collision and ledges, where the feet are now
and the [`ClimbRules`](../reference.md#climbrules). It gives `None` if the grab's point is
on none of the ledges or there is no room to hang. The example stores the `Climb` inside
its own state (`Doing::Climbing(climb)`); `Climb` is `Copy`, so that is cheap.

**Every frame while climbing:** hand it the controls and read where the feet are.

From `examples/climb/src/lib.rs`, lines 392-399:

```rust
Doing::Climbing(mut climb) => {
    let ledge = climb.ledge();
    let mut state = climb.state();
    let micros = ps2_rt::time::micros(ps2_rt::time::measure(|| {
        state = climb.update(collision, ledges, input, rules, STEP);
    }));
    story.worst_micros = story.worst_micros.max(micros);
    feet = climb.feet();
```

The one line that matters is `climb.update(collision, ledges, input, rules, STEP)`; the
`measure` around it only times it for the checks. `STEP` is the seconds of a frame.
`update` returns a [`ClimbState`](../reference.md#climbstate), and `climb.feet()` is where
the character's `Transform` goes.

**The controls** are a [`ClimbInput`](../reference.md#climbinput). The game decides what
the stick means.

From `examples/climb/src/lib.rs`, lines 327-334:

```rust
let input = ClimbInput {
    // The camera looks at the wall from its left: the stick's right is the
    // climber's right, and up is up.
    side: stick.x,
    up: stick.y,
    jump: gamepad.just_pressed(GamepadButton::South),
    let_go: gamepad.just_pressed(GamepadButton::West),
};
```

| Field | What it is |
|---|---|
| `side` | −1 to 1 along the ledge: the character's left (−) or right (+). More than 0.2 moves |
| `up` | −1 to 1. Above 0.5 together with `jump`: reach for a ledge above |
| `jump` | ✕ pressed this frame: reach up (with `up`), else pull up onto the top if there is room |
| `let_go` | □ pressed this frame: let go |

**When the climb is over**, the state says how, and the game goes back to walking or
falling.

From `examples/climb/src/lib.rs`, lines 420-434:

```rust
runner.doing = match state {
    ClimbState::ClimbedUp => {
        story.climbed_up = true;
        Doing::Walking { fall: 0.0 }
    }
    // Letting go: falling from where it hung.
    ClimbState::Dropped => {
        story.drops += 1;
        Doing::Walking {
            // (Never 0: it is not on the ground yet.)
            fall: (-climb.velocity().y).max(0.001),
        }
    }
    _ => Doing::Climbing(climb),
};
```

| `ClimbState` | What the character is doing | What the game does |
|---|---|---|
| `Hanging` | Hanging still | Play a hanging animation |
| `Shuffling` | Moving along the ledge this frame | A hand-over-hand animation |
| `ReachingUp` | The hands have a ledge above; the body is on its way up | A reaching animation |
| `PullingUp` | Climbing over the top | A pull-up animation |
| `ClimbedUp` | Over: standing on the floor above, at `climb.feet()` | Walk again |
| `Dropped` | Over: let go | Fall from `climb.feet()` at `climb.velocity()` |

**The hands.** `climb.hands()` gives where the left and the right hand hold. The engine
has no climbing animation; the example turns the figure's arms so that its hands are
there, with [`HandIk`](../ik.md#hands-on-points).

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

## The body on a spring

The hands hold a point of the ledge. From it the place the feet should hang is worked
out: `hands_up` below the hands and a radius out from the wall (pushed further out, up
to half a metre, if something sticks out of the wall below; standing on a floor between,
if the ledge is low). The body is pulled there by a [`Spring`](../reference.md#spring), a
**critically damped** one: it gets there as fast as it can without ever swinging past.

```text
   hands ──o════════o──   on the ledge, `grip` each side of the point held
            \      /
             \    /       the arms: the game's, by HandIk
              body        pulled towards "hang" by the spring,
               |          a little behind when the hands move
               |
              feet  ->  hang: `hands_up` below the hands, a radius out from the wall
```

It moves the same however long the frames are: the spring's exact solution is used, not
a step-by-step sum, so a stiff spring or a long frame cannot make it blow up. So when
the hands move, along the ledge or up to the next one, the body follows smoothly and a
little behind. Each move of the body is swept through the level as a capsule and slides
along what it touches, so it cannot pass through a wall. Pulling up is the same spring
in two parts: up beside the wall until the feet are above the edge, then in onto the
floor (`Grab::up_to`).

**Along the ledge.** The converter cuts long ledges into pieces where its 4 m squares
meet; at the end of a piece the hands go on to one that carries on from it (within
`join`, facing the same way, at the same height). At the real end of a ledge, or where
there is no room for the body further on, the hands stop. Each hand holds the ledge
`grip` to its side of the middle, no further than the ledge's end.

**Up to the next ledge.** With the stick up and ✕, the nearest ledge above within
`reach_up` (and to the side within `reach_side`, set back into the wall by up to
`reach_in`) facing the same way, with room to hang from it, is taken: the hands move
to it on their own (faster) spring, the body follows on its spring, and the state is
`ReachingUp` until it has arrived. The stick to one side aims the reach that way. A
ledge less than 0.25 m above the hands does not count: it is the one held.

**The spring is yours to use too.** [`Spring`](../reference.md#spring) is plain arithmetic
that works on a number or a vector: `Spring::settling(0.45)` is a spring that takes a
value at rest 99% of the way to its target in 0.45 seconds, and `step` moves a value
and its velocity towards a target for one frame. `ClimbRules` holds three of them.

## Settings and defaults

[`ClimbRules`](../reference.md#climbrules). The example uses the defaults.

From `examples/climb/src/lib.rs`, lines 237-243:

```rust
commands.insert_resource(Level {
    collision,
    ledges,
    rules: ClimbRules::default(),
    figure,
    hero,
});
```

| Setting | Default | What it is |
|---|---|---|
| `body` | `Climber::default()` | Size and reach, the same as for `vault_check`. `hands_up` (2.0) is how far below the hands the feet hang |
| `shuffle_speed` | 0.9 | Metres a second along a ledge |
| `reach_up` | 1.1 | The highest a ledge above may be over the hands |
| `reach_side` | 0.6 | How far to the side it may be |
| `reach_in` | 0.6 | How far set back into the wall it may be |
| `join` | 0.3 | Ledge pieces whose ends are closer are one ledge |
| `grip` | 0.2 | Half the width between the hands |
| `hang`, `hands`, `pull` | settling in 0.45, 0.15, 0.35 s | The springs: body hanging, hands to a new hold, body over the top |

There is nothing to set in Blender for climbing itself. Which edges can be climbed is
the business of [grab points](../climbing.md#grab-points-and-vaulting) and the two properties.

## Try changing

Each row is one change to `examples/climb/src/lib.rs`, tried as written; put the file
back with `git checkout examples/climb`. To change a rule, replace
`rules: ClimbRules::default(),` (line 240) with the text of the row.

As it stands all 9 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| Do not hold the hands: `Doing::Climbing(climb) => climb.hands().map(Some),` becomes `Doing::Climbing(climb) => climb.hands().map(\|_\| None),` | The body still hangs and moves exactly as before, but the arms stay down as the "Stand" animation has them (the pictures below). `Climb` moves the body; the arms are the game's | All 9 still pass: the check of the figure's hands only measures a hand that has a target, so it has nothing to measure. Do not read that pass as "the hands are right" |
| A shorter reach upwards: `rules: ClimbRules { reach_up: 0.8, ..ClimbRules::default() },` | The figure moves along the shelf to its end and hangs there for good: the top of the wall is 1 m above the shelf, more than 0.8 | 2 fail: "it reached up to the top of the wall and pulled itself up" and "it ended standing on top of the wall" |
| A shorter reach into the wall: `rules: ClimbRules { reach_in: 0.2, ..ClimbRules::default() },` | The same: the top of the wall is set back 0.4 m behind the shelf's edge, more than 0.2 | The same 2 fail |
| A slow spring for the body: `rules: ClimbRules { hang: bevy_ps2::Spring::settling(1.5), ..ClimbRules::default() },` | After a grab the body rises to its hanging place over a second and a half instead of half a second, and trails further behind the hands. The climb still ends on top | 1 fails: "and the figure's hands were where the climb put them (3 cm)", by 10 cm: half a second after a grab the body is still too low for the arms to reach the ledge |
| Frames twice as long: `const STEP: f32 = 0.02;` becomes `0.04` | Everything goes twice as fast, and nothing else changes: no shaking, no swinging past. The spring is worked out exactly for any length of frame | All 9 still pass, "the body never went past where its spring pulled it (1 mm)" among them |

![The figure hangs from the shelf with both arms up, hands on its edge](../images/climbing/climb-hands-held.png)
*As it stands, at frame 200: `HandIk` holds the hands where `climb.hands()` says.*

![The same figure at the same place under the shelf, arms hanging by its sides](../images/climbing/climb-hands-free.png)
*The first row, at the same frame: the body is in the same place, the hands are not on
the ledge.*

## Common mistakes

- **`Climb::start` gives `None` though `vault_check` gave a `Grab`:** the two were
  given different ledges or a different body; or there is no room to hang with this
  body's `hands_up`.
- **The character hangs but ✕ does nothing:** `climb.up_to()` is `None`: there is no
  room to stand on top here (a shelf too narrow, a roof). Move along, or reach up with
  the stick up. The example's text shows which of the two ✕ offers.
- **`ClimbedUp` or `Dropped` comes back every frame:** the climb is over; the game must
  drop the `Climb` and walk or fall. `update` does nothing more after either.
- **After letting go the character stands in the air:** the game's walking code thinks
  it is on the ground. Start the fall with a speed that is not zero, as the example
  does with `.max(0.001)`.
- **The arms do not follow:** `Climb` moves no bones. Give `climb.hands()` to
  [`HandIk`](../ik.md#hands-on-points) every frame, and clear the targets when the climb
  ends.
- **The hands stop at a corner:** that is the limit today. A ledge that turns is two
  ledges facing different ways, and the hands go on only to a piece facing the same way.

## Used in

Every example in which `Climb`, `ClimbInput`, `ClimbRules`, `ClimbState` or `Spring` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](#the-climb-example) | `Climb` at `examples/climb/src/lib.rs` line 114; `ClimbInput` at line 279; `ClimbRules` at line 103; `ClimbState` at line 296 | A figure grabs a shelf, moves along it, reaches up to the top of the wall and pulls itself up; the checks watch the spring |

## What it costs

- Console status: **passed on a console**, in `climb` (27 December 2026).
- No allocation. A frame of hanging still is two spring steps and one capsule sweep;
  moving along a ledge adds a lookup of ledges and up to seven capsule tests (room to
  hang), and reaching up a lookup and a few tests for each ledge near.
- On a PC `examples/climb` measured at most 8 µs a frame in a release build (Apple M-series).
  On a console it measured at most **1.57 ms** (27 December 2026): plan for about 1.5 ms while
  somebody climbs, and nothing while nobody does.
- A game without a `Climb` has none of its code: it is plain data and a method, no
  system.
- **Not yet:** climbing down from a floor onto a ledge below; round corners (the hands
  stop where a ledge turns); jumping from ledge to ledge across a gap; freeing one arm
  to act. The body hangs straight down from the hold: it does not swing.
- The engine has no climbing animation: pick one by `ClimbState`, and hold the hands to
  the ledge with `HandIk`.

## The `climb` example

### What it shows

Climbing: a figure grabs a shelf, lets go, grabs it again, moves along it hand over
hand, reaches up to the top of the wall and pulls itself up. The body hangs on a spring
and the hands are held to the ledge.

![A blue figure of boxes hangs from a wooden shelf on a wall, both arms up to its edge](../images/examples/climb.png)
*`climb` while it moves along the shelf: "ALONG THE LEDGE", after its second grab.*

The level is a wall 3.1 m high with a shelf on part of it, 2.1 m up. The shelf is too
high to vault and low enough to grab. It is too narrow to stand on (0.4 m), so ✕ alone
does nothing there: the way on is up, to the top of the wall.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc climb --run` |
| In a browser | `./x web climb --run` |
| On a console | `./x ps2 climb --release --run` |
| Its checks | `./x pc climb --test`, `./x web climb --test`, `./x ps2 climb --release --test` |

### Controls

| On the controller | On a PC keyboard | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or the arrow keys | Walk; while hanging, left and right move along the ledge |
| ✕ (Cross) | Space | Grab; while hanging, pull up; with the stick up, reach for the ledge above |
| □ (Square) | C | Let go |

In a window on a PC and in a browser the figure is yours from the start, and no checks
run. F1 (or "Play by itself" on the web page) starts the game again with its script; F1
once more gives it back to you. In a test and on a console the script plays the first
520 frames: walk to the wall, grab, let go, grab again, along the shelf to the right, up
to the top, over it. Then the checks run, and after that the figure is yours.

### Its assets

One file, `assets/characters/CH_Climber.glb`, written by `examples/climb/make-assets.py`
(run `python3 examples/climb/make-assets.py` again to change it): a figure of boxes on
thirteen bones with two animations, "Stand" and "March". Its arms have an upper and a
lower bone and no hand bone; the hand is a box 0.36 m along the forearm. There is no
climbing animation. The wall, the shelf and the ground are made in code (`BLOCKS`).

### A tour of the source

One file, `examples/climb/src/lib.rs`.

**The `App`.** As in the other two examples, with one more system in `First`: `watch`
measures the figure's hands before anything moves.

From `examples/climb/src/lib.rs`, lines 156-166:

```rust
fn main() {
    println!("climb");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, hud).chain())
        .add_systems(First, (watch, checks).chain())
        .run();
}
```

**The game's own state.** Walking (with a falling speed) or climbing, with the `Climb`
inside.

From `examples/climb/src/lib.rs`, lines 108-115:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// On its feet (or falling: `fall` is its speed down).
    Walking {
        fall: f32,
    },
    Climbing(Climb),
}
```

**`setup`.** The level is built and its ledges found exactly as in
[`ledges`](../climbing.md#a-level-made-in-code). Then the figure is loaded and spawned under an entity
of the game's own, whose `Transform` is where the feet are. `HandIk` goes on that entity
with the names of the arm bones.

From `examples/climb/src/lib.rs`, lines 219-236:

```rust
let figure = scenes
    .load("characters/CH_Climber.scn", &mut display, &mut meshes)
    .unwrap_or_else(|error| panic!("could not load the figure: {error:?}"));
let hero = commands
    .spawn((
        Runner {
            doing: Doing::Walking { fall: 0.0 },
            facing: Vec3::X,
            frames: 0,
        },
        Transform::from_translation(START),
        HandIk::new([
            Leg::without_foot("UpperArm.L", "LowerArm.L", HAND),
            Leg::without_foot("UpperArm.R", "LowerArm.R", HAND),
        ]),
    ))
    .id();
scenes.spawn_under(figure, hero, &mut commands);
```

**`controls`.** From the pad it makes the `ClimbInput` quoted
[above](#the-smallest-working-code). The script makes the same struct by looking at
the climb's state: let go the first time, then to the right until the shelf's end, then
up and to the right with ✕, then ✕ alone to pull up.

From `examples/climb/src/lib.rs`, lines 294-313:

```rust
match climb.state() {
    // The first time: hang a moment and let go.
    ClimbState::Hanging if story.grabs == 1 => input.let_go = settled,
    // Along the shelf to the right until its end, then up and to the
    // right (to the top of the wall beyond the shelf), then over.
    ClimbState::Shuffling => input.side = 1.0,
    ClimbState::Hanging if story.reaches == 0 && settled => {
        if climb.held().z < SHELF_END - 0.001 {
            input.side = 1.0;
        } else {
            input = ClimbInput {
                side: 1.0,
                up: 1.0,
                jump: true,
                let_go: false,
            };
        }
    }
    ClimbState::Hanging => input.jump = settled,
    _ => {}
```

**`run`.** The start of a climb, the update, the end and the hands are the four quotes
of [The smallest working code](#the-smallest-working-code). Around them it keeps count
for the checks. The most important count is how far the body ever got past the place
its spring pulls it to.

From `examples/climb/src/lib.rs`, lines 410-418:

```rust
// The spring never takes the body past where it pulls it.
let past = match state {
    ClimbState::Hanging | ClimbState::Shuffling | ClimbState::ReachingUp => {
        feet.y - climb.hang().y
    }
    ClimbState::PullingUp => climb.up_to().map_or(0.0, |to| feet.y - to.y - 0.03),
    _ => 0.0,
};
story.overshoot = story.overshoot.max(past);
```

It also picks the animation ("March" while walking with the stick pushed, "Stand"
otherwise) and turns the figure to face the wall (`climb.facing()`).

**`watch`.** Each frame, before the game moves anything, it compares where the figure's
hand bones ended up last frame (after `HandIk`) with where the climb put the hands.

From `examples/climb/src/lib.rs`, lines 540-551:

```rust
for (name, target) in ["LowerArm.L", "LowerArm.R"]
    .into_iter()
    .zip(hand_ik.targets)
{
    let (Some(bone), Some(target)) = (scenes.entity_named(player, name), target) else {
        continue;
    };
    let Ok(place) = bones.get(bone) else { continue };
    let hand = place.transform_point(Vec3::new(0.0, HAND, 0.0));
    story.ik_gap = story.ik_gap.max((hand - target).length());
}
story.ik_frames += 1;
```

**`checks`** runs once at frame 520 and reads the counts.

### What it checks

9 checks (`./x pc climb --test`); the program prints each with `ok` or `FAIL`:

- it grabbed the shelf, let go, landed, and grabbed it again
- along the shelf it crossed from one ledge piece to the next
- it reached up to the top of the wall and pulled itself up
- the body never went past where its spring pulled it (1 mm)
- hanging still, the hands were on the ledge (1 cm)
- and the figure's hands were where the climb put them (3 cm)
- it ended standing on top of the wall
- walking, it never went into the level
- something was drawn

What they prove:

- The first proves **start and let go**: `Climb::start` works twice, `Dropped` leads to
  a fall that lands on the ground.
- "Crossed from one ledge piece to the next" proves that **a cut is not an end**: the
  shelf's ledge is cut in two at z = 0 where two lookup squares meet, and the hands went
  across.
- "Reached up ... and pulled itself up" and "ended standing on top" prove **the way
  up**: `ReachingUp` to a ledge 1 m higher and set back, then `PullingUp`, then
  `ClimbedUp` with the feet on the wall's top at 3.1 m.
- "Never went past where its spring pulled it (1 mm)" proves **critical damping**: the
  body never swung above the place it hangs, nor above the top while pulling up.
- "The hands were on the ledge (1 cm)" proves that `climb.hands()` are points of the
  ledge; "the figure's hands were where the climb put them (3 cm)" proves that `HandIk`
  brought the bones there.
- "Never went into the level" and "something was drawn" are the usual guards.

### Ideas to change

The table under [Try changing](#try-changing) has five edits to this example. Four
more, in `examples/climb/src/lib.rs`, each tried with `./x pc climb --test`. For a rule,
replace `rules: ClimbRules::default(),` with the text of the row.

| Change | What happens |
|---|---|
| `rules: ClimbRules { shuffle_speed: 0.3, ..ClimbRules::default() },` | The figure moves along the shelf at a third of the speed and is still on its way at frame 520. 2 checks fail: "it reached up to the top of the wall and pulled itself up" and "it ended standing on top of the wall" |
| `rules: ClimbRules { grip: 0.4, ..ClimbRules::default() },` | The hands hold the ledge 0.8 m apart instead of 0.4 m. All 9 checks pass |
| `rules: ClimbRules { hands: bevy_ps2::Spring::settling(1.0), ..ClimbRules::default() },` | The hands take a second, not 0.15 s, to get to a new hold: they trail along the ledge and float up slowly on the reach. All 9 checks pass (the hands were 0.8 mm off the ledge at most when measured) |
| A shorter shelf: `const SHELF_END: f32 = 0.5;` becomes `-1.0` | It prints `32 ledge pieces` instead of 34. The shelf now ends before the line where two lookup squares meet (z = 0), so its ledge is one piece. The figure reaches up from the new end and still gets on top. 1 check fails: "along the shelf it crossed from one ledge piece to the next" |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 255 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 350; `.animation` at line 469 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 469 |
| [Bone names](../animation/bones.md#bone-names) | `.entity_named` at `src/lib.rs` line 544 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Climber.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 159 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 196; `SceneId` at line 104 |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Climber.glb` |
| [Grab points and vaulting](../climbing.md#grab-points-and-vaulting) | `Ledges` at `src/lib.rs` line 102; `vault_check` at line 361; `Grab` at line 285; `LedgeRules` at line 213 |
| [Climbing](climb.md) | `Climb` at `src/lib.rs` line 114; `ClimbInput` at line 279; `ClimbRules` at line 103; `ClimbState` at line 296 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 101; `.collision` at line 356 |
| [Sweeps: things that move](../collision/sweeps.md#sweeps-things-that-move) | `.sweep_capsule` at `src/lib.rs` line 494 |
| [The nearest surface, and overlaps](../collision/sweeps.md#the-nearest-surface-and-overlaps) | `.overlap_capsule` at `src/lib.rs` line 385 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 341 |
| [Hands on points](../ik.md#hands-on-points) | `HandIk` at `src/lib.rs` line 230 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 278; `GamepadButton` at line 332 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 280 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 203; `Camera3d` at line 245 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 596 |
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Climb`](../reference.md#climb), [`ClimbInput`](../reference.md#climbinput),
  [`ClimbRules`](../reference.md#climbrules), [`ClimbState`](../reference.md#climbstate),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`HandIk`](../reference.md#handik), [`LedgeMove`](../reference.md#ledgemove),
  [`LedgeRules`](../reference.md#ledgerules), [`Ledges`](../reference.md#ledges),
  [`Leg`](../reference.md#leg), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.

### Console status

Passed on a console on 27 December 2026: 9 of 9 checks.

### Files

`examples/climb/src/lib.rs` is the program; `examples/climb/make-assets.py` makes the
figure in `assets/characters/`.

### See also

- [Hands on points](../ik.md#hands-on-points): the `HandIk` that holds the hands to the
  ledge.
- [The `ledges` example](../climbing.md#the-ledges-example): the grab without the climb.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
