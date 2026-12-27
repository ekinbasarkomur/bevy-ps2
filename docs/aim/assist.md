# Aim assist

A stick is a poor thing to aim with: it is hard to stop exactly on a small target.
[`Assist`](../reference.md#assist) helps. A target near the middle of the screen draws the
view onto itself, a share of the angle that is left each frame, and the stick turns the
view more slowly while it is over a target. It is not a lock: the target is chosen anew
each frame, and once the player has turned further away than the assist's cone, the
view is let go.

`Assist::help` is a plain function. It keeps nothing between frames and allocates
nothing; a game that never calls it has none of its code. It works with any camera that
keeps the way it is **told** to look as two angles:

- a **yaw**: radians about the upright axis; 0 looks along −z, and more turns the view
  to the left;
- a **pitch**: radians above level; more looks up.

## The smallest working code

`examples/aim` is a view that turns about one point, and five targets. Its settings,
and the one call a frame:

From `examples/aim/src/lib.rs`, lines 76-82:

```rust
const ASSIST: Assist = Assist {
    cone: 0.12,
    pull: 6.0,
    slow: 0.6,
    reach: 40.0,
    prefer: AssistPrefer::Centre,
};
```

From `examples/aim/src/lib.rs`, lines 348-367:

```rust
    let help = if look.on {
        let assist = Assist {
            prefer: look.prefer,
            ..ASSIST
        };
        let points = TARGETS.iter().map(|(at, _)| *at);
        assist.help(
            EYE,
            look.yaw,
            look.pitch,
            points,
            Some(&level.0),
            time.delta_secs(),
        )
    } else {
        AssistHelp::NONE
    };
    look.yaw += help.turn.x;
    look.pitch += help.turn.y;
    look.slow = help.slow;
```

- `EYE` is where the view looks from, `look.yaw` and `look.pitch` the angles the stick
  has commanded.
- `points` is anything that can be walked through once and gives a `Vec3` for each
  target: the point to aim at (a figure's chest, not its feet). The assist knows
  nothing of colliders or shapes, only points.
- `Some(&level.0)` is the level's `Collision`: a target behind a wall does not pull.
  `None` leaves walls out.
- The last argument is the frame's length in seconds.
- The answer is an [`AssistHelp`](../reference.md#assisthelp): `turn` is what to add to the
  yaw (`x`) and the pitch (`y`), `slow` what to multiply the stick's speed by, and
  `target` the index of the target that helps, counted in the order of `points`
  (`None` when nothing helps: then `turn` is zero and `slow` is 1, which is
  `AssistHelp::NONE`).

The slow-down is used a frame later, where the stick is read:

From `examples/aim/src/lib.rs`, lines 330-335:

```rust
    let stick = gamepad.right_stick();
    if stick.length_squared() >= 0.04 {
        let turn = stick * TURN_SPEED * look.slow * time.delta_secs();
        look.yaw -= turn.x;
        look.pitch = (look.pitch + turn.y).clamp(-1.2, 1.2);
    }
```

![A view over a green floor with balls on posts and a brown wall; the ball in the middle is orange, with an orange crosshair on it; the text reads ASSIST ON CENTRE, TARGET NEAR, TURN -1.2 +0.0, SLOW 0.60](../images/aim/pull.png)
*`aim` a third of a second into its pull test. The view began 0.07 radians to the left
of the near target; the assist has drawn it almost onto it (this frame's turn is 1.2
thousandths of a radian), the target and the crosshair are orange, and the stick is at
0.6 of its speed.*

## How the target is chosen

Each frame, for every point (`Assist::help_scored` in `crates/bevy_ps2/src/hits.rs`):

1. a point further than `reach`, or outside the cone (the angle between the view and
   the line to it is more than `cone`), is out;
2. the others get a score: with `AssistPrefer::Centre`, 1 dead centre falling to 0 at
   the edge of the cone; with `AssistPrefer::Nearest`, 1 at the eye falling to 0 at
   `reach`;
3. the highest score helps, unless the level has a wall between the eye and the point:
   then the next best is taken.

The turn is then the whole angle to the point, across and up, times
`pull × seconds` (never more than the whole angle, and a frame longer than a twentieth
of a second counts as a twentieth). With `pull` 6 at 60 frames a second, a tenth of
the angle that is left goes each frame: fast at first, slower as it closes, and never
past the target.

## Give it the angles the camera is told to have

Give `help` the angles the game commands, not the way the drawn view looks. A camera
that eases (or springs) towards its angles lags behind them. A pull measured from the
lagging view keeps pulling after the angles are already on the target, goes past and
swings back. With the commanded angles the gap only ever shrinks (a unit test in
`crates/bevy_ps2/src/hits.rs`, `an_eased_camera_settles_on_the_target_without_swinging`,
runs 300 frames of an eased camera to prove it).

The eye is part of this. In `targets` the camera stands behind the player and swings
round with the yaw, so the example works out where the camera is told to be before it
asks:

From `examples/targets/src/lib.rs`, lines 414-427:

```rust
    let eye = camera_place(aim.yaw, true);
    let points = targets.iter().map(|target| target.translation);
    let help = ASSIST.help(
        eye,
        aim.yaw,
        aim.pitch,
        points,
        Some(&level.0),
        time.delta_secs(),
    );
    aim.yaw += help.turn.x;
    aim.pitch += help.turn.y;
    aim.slow = help.slow;
    story.help = Some(help);
```

A [`FollowCamera`](../camera.md#a-camera-that-follows) does that sum itself.
`FollowCamera::assist((target, facing), points, Some(&level), &ASSIST, seconds)` works
out where the camera is told to be (from its `yaw`, `pitch` and aiming place round the
target, not from where its easing has it yet) and answers in the camera's own terms:
add `turn.x` to its `yaw` and `turn.y` to its `pitch`, and multiply its `turn_speed`
and `tilt_speed` by `slow`. A `Swing::Free` follow camera keeps its yaw only while it
aims, so before that the answer is `AssistHelp::NONE`. No example calls it yet; a unit
test in `hits.rs` (`a_follow_camera_is_pulled_in_its_own_terms`) does.

## Settings and defaults

| Field of `Assist` | Default | What it is |
|---|---|---|
| `cone` | 0.12 | How far from the middle a target pulls: the angle (radians) between the view and the line to it. 0.12 is about 7 degrees |
| `pull` | 6.0 | How quickly: this many times the frame's length of the angle that is left, each frame. Never past the target |
| `slow` | 0.6 | The stick's speed over a target, as a share of its usual speed (1: not slowed) |
| `reach` | 50.0 | The furthest a target pulls, metres |
| `prefer` | `AssistPrefer::Centre` | With more than one target in the cone: the one nearest the middle, or `AssistPrefer::Nearest`, the nearest in metres |

`Assist::default()` has these values; the examples write them out so that each can be
changed.

## Try changing

Edits to `examples/aim/src/lib.rs`; the example has 10 checks.

| Change | What you see | What the checks report |
|---|---|---|
| A narrow cone: in `ASSIST`, `cone: 0.12` becomes `cone: 0.05` | From 0.07 radians away nothing pulls any more (the picture below, against the one above) | 5 passed, 5 failed: "inside the cone the near target pulls and slows the stick", "the pull closes every frame and never passes", "the target behind the wall never pulls" (it is not in the cone even without the wall), and both `Centre` and `Nearest` checks (the target beside is 0.06 away) |
| A hard pull: `pull: 6.0` becomes `pull: 60.0` | The view snaps onto the target in one frame: a lock, not a help | 8 passed, 2 failed: "inside the cone the near target pulls and slows the stick" (after the first frame there is no turn left), "the pull closes every frame and never passes" |
| No slow-down: `slow: 0.6` becomes `slow: 1.0` | The text reads SLOW 1.00 over a target and the stick keeps its speed | All 10 still pass: `checks` compares with `ASSIST.slow`, whatever it is |
| A short reach: `reach: 40.0` becomes `reach: 20.0` | The far target (22 m) never pulls. Between it and the one beside, the one beside helps whatever `prefer` says | "Centre takes the target nearest the middle, Nearest the nearest in metres" and "each keeps its own target, and Nearest draws the view across to the one beside" fail |
| No level: in `assist`, `Some(&level.0)` becomes `None` | The target behind the wall pulls: the view is drawn onto a wall | "the target behind the wall never pulls" fails (tried in one run with the row above: 7 passed, 3 failed) |
| Start with the other preference: in `ASSIST`, `prefer: AssistPrefer::Centre` becomes `AssistPrefer::Nearest` | The first line reads NEAREST from the start, and each press of □ in the recording now switches the other way | 8 passed, 2 failed: the two `Centre` and `Nearest` checks |

![The same view as above, but every ball is white and the white crosshair is beside the near one; the text reads ASSIST ON CENTRE, TARGET NONE, TURN +0.0 +0.0, SLOW 1.00](../images/aim/pull-narrow-cone.png)
*The same frame as the picture above with `cone: 0.05`: the view is still 0.07 radians
from the near target, where the script put it.*

## Common mistakes

- **The view swings to and fro over a target**: the assist was given the eased view's
  angles, or the drawn camera's place, instead of what the game commands
  ([above](#give-it-the-angles-the-camera-is-told-to-have)).
- **The view turns the wrong way**: the yaw counts the other way round. More yaw must
  turn the view to the left, and 0 must look along −z; `atan2(-way.x, -way.z)` gives
  the yaw towards a direction `way` (`angles_to` in `examples/aim`).
- **It pulls at a figure's feet**: the points are the entities' origins. Add the height
  of the chest to each.
- **A target behind a wall pulls**: no level was given (`None`), or the wall is not in
  the level's `Collision`.
- **A target right at the eye never pulls**: a point nearer than a millimetre is left
  out; so is one further than `reach`.
- **The stick feels no slower**: `help.slow` was not multiplied into the stick's turn.
- **`help.target` names the wrong thing**: it is an index into this frame's `points`,
  in the order they were given. A query's order can change when entities come and go:
  collect the entities in the same pass, or use
  [aim assist by property](targets-by-property.md#aim-assist-by-property), which answers with the entity.

## Used in

Every example in which `Assist`, `AssistPrefer`, `AssistHelp` or `.help` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](#the-aim-example) | `Assist` at `examples/aim/src/lib.rs` line 76; `AssistPrefer` at line 81; `AssistHelp` at line 160; `.help` at line 354 | The assist alone: one call a frame among five fixed points, switched on and off and between `Centre` and `Nearest` |
| [`aim-targets`](targets-by-property.md#the-aim-targets-example) | `Assist` at `examples/aim-targets/src/lib.rs` line 55; `AssistPrefer` at line 60; `.help` at line 487 | The settings inside its `AimAssist`, and in its checks `Assist::help` asked directly, to show what would happen without priorities |
| [`targets`](../aim.md#the-targets-example) | `Assist` at `examples/targets/src/lib.rs` line 103; `AssistPrefer` at line 108; `AssistHelp` at line 175; `.help` at line 409 | Helps the aim while L2 is held, from the place the camera is told to be |

## What it costs

Console status: **passed on a console**, in `aim` (27 December 2026); no time has been
measured (`console-todo/aim-assist.md` says what to measure).

Each call walks the points once: for each, a few multiplications and one square root;
for the one chosen, a few calls of `atan2`, `sin` and `cos`. With a level, one ray is
sent to each point that beats the best found so far: usually one or two, at worst one
for every point in the cone. Nothing is allocated and nothing is kept.

## The `aim` example

### What it shows

Aim assist and nothing else: a view turned with the right stick and five targets round
it, near and far, one high up and one behind a wall. The target that helps turns
orange, and so does the crosshair. Three lines of text show the switches, the target
that helps, and this frame's turn (in thousandths of a radian, across and up) and the
stick's speed.

![A view over a green floor with five white balls on posts and a brown wall that hides one of them; the text reads ASSIST OFF CENTRE, TARGET NONE, TURN +0.0 +0.0, SLOW 1.00](../images/examples/aim.png)
*`aim` during its last test, the assist switched off: the near target is as close to
the crosshair as in the picture above, and nothing pulls.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc aim --run` |
| In a browser | `./x web aim --run` |
| On a console | `./x ps2 aim --release --run` |
| Its checks | `./x pc aim --test`, `./x web aim --test`, `./x ps2 aim --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Right stick | mouse movement | Turns the view |
| ✕ | Space | Assist on or off |
| □ | C | `prefer`: the target nearest the middle, or the nearest in metres |

In the PC's window and on the web page the controller is yours from the start; F1 (or
"Play by itself" on the page) starts the script. In a test and on a console a recording
presses the buttons and a script places the view for the first 170 frames, then it is
yours. The keys are the fixed ones of [Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

None: everything is made in code. The five targets are the table `TARGETS` at the top
of the file (a place and a name each); the level is a floor and the wall `WALL`, as
boxes of triangles.

### A tour of the source

Everything is in `examples/aim/src/lib.rs`.

**1. The `App`.**

From `examples/aim/src/lib.rs`, lines 168-179:

```rust
fn main() {
    println!("aim");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Look>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, assist, look, hud).chain())
        .add_systems(First, checks)
        .run();
}
```

Each frame: `control` reads the buttons and the stick into the resource `Look` (the
yaw, the pitch and the two switches), `assist` adds the help, `look` turns the camera
to the angles, `hud` writes the three lines. The order matters: the assist works on the
angles the stick has just commanded, and the camera is set from the result.

**2. `setup`** makes the floor and the wall (a mesh to see and triangles for the line
of sight), a ball on a post for each target, the camera at `EYE`, the crosshair and the
text. The targets carry no collider: the assist needs only their places.

From `examples/aim/src/lib.rs`, lines 56-68:

```rust
const TARGETS: [(Vec3, &str); 5] = [
    // 7 m away, to the right.
    (Vec3::new(1.5, 1.6, -7.0), "NEAR"),
    // 22 m away, a little to the left.
    (Vec3::new(-2.0, 1.6, -22.0), "FAR"),
    // 8 m away, 0.08 radians further left than the far one: the two are in the cone
    // together when the view is between them.
    (Vec3::new(-1.36, 1.6, -7.88), "BESIDE"),
    // High up on the left.
    (Vec3::new(-6.0, 5.0, -14.0), "HIGH"),
    // On the right, behind the wall.
    (Vec3::new(5.0, 1.6, -16.0), "WALLED"),
];
```

**3. `control`** works the two switches and the stick (the stick's lines are quoted
[above](#the-smallest-working-code)):

From `examples/aim/src/lib.rs`, lines 319-329:

```rust
    if gamepad.just_pressed(GamepadButton::South) {
        look.on = !look.on;
        story.presses.push(stats.frame);
    }
    if gamepad.just_pressed(GamepadButton::West) {
        look.prefer = match look.prefer {
            AssistPrefer::Centre => AssistPrefer::Nearest,
            AssistPrefer::Nearest => AssistPrefer::Centre,
        };
        story.presses.push(stats.frame);
    }
```

**4. `assist`** is the call quoted above. After it, the target that helps is painted
orange, and during the script the frame is written down for the checks.

**5. The part that plays by itself** has two halves. A
[`Recording`](../input/more.md#recorded-input-and-games-that-play-by-themselves) holds
the controller and presses □ and ✕ between the tests, so the buttons go through the
same code as a player's:

From `examples/aim/src/lib.rs`, lines 300-309:

```rust
    if stats.frame == 1 && bevy_ps2::self_play() {
        // Nobody holds a controller in a test: a recording does, from frame 2.
        let mut script = Recording::new();
        let mut at = 2;
        for (frame, button) in PRESSES {
            script = script.wait(frame - at).hold(button, 1);
            at = frame + 1;
        }
        controllers.play(Port::ONE, script.wait(CHECK_FRAME - at));
    }
```

And a table of six tests says, for each, from which frame to which, which target, and
how far beside it the view is put on the first frame. After that first frame the
script leaves the view alone: whatever moves it is the assist.

From `examples/aim/src/lib.rs`, lines 105-112:

```rust
const SCRIPT: [(u32, u32, Test, usize, f32); 6] = [
    (20, 38, Test::Outside, NEAR, -0.3),
    (40, 68, Test::Pull, NEAR, 0.07),
    (70, 88, Test::Walled, WALLED, -0.06),
    (90, 98, Test::Centre, FAR, 0.02),
    (105, 120, Test::Nearest, FAR, 0.02),
    (130, 148, Test::Off, NEAR, 0.07),
];
```

**6. `checks`** runs at the start of frame 170 over the frames written down. One of
them asks the assist directly, without the level, to prove that the walled target is
in the cone and that only the wall keeps it from pulling:

From `examples/aim/src/lib.rs`, lines 491-500:

```rust
    let (yaw, pitch) = angles_to(WALLED);
    let points = TARGETS.iter().map(|(at, _)| *at);
    let unwalled = ASSIST.help(EYE, yaw - 0.06, pitch, points, None, 1.0 / 60.0);
    t.check(
        "the target behind the wall never pulls",
        unwalled.target == Some(WALLED)
            && count(Test::Walled) > 15
            && of(Test::Walled)
                .all(|(help, left)| help == AssistHelp::NONE && (left + 0.06).abs() < 1e-5),
    );
```

### What it checks

10 checks (`./x pc aim --test`); the program prints each with `ok` or `FAIL`:

- the recording pressed the four buttons
- outside the cone nothing moves
- inside the cone the near target pulls and slows the stick
- the pull closes every frame and never passes
- the target behind the wall never pulls
- Centre takes the target nearest the middle, Nearest the nearest in metres
- each keeps its own target, and Nearest draws the view across to the one beside
- with the assist off nothing moves
- the wall is between the eye and the walled target
- something was drawn

What they prove:

- **The cone has an edge** ("outside the cone nothing moves"): 0.3 radians from the near
  target the answer is `AssistHelp::NONE` on every frame and the view stays exactly
  where it was put.
- **The pull is a pull, not a jump** (the two "inside the cone" and "the pull closes"
  checks): from 0.07 radians the near target helps on every frame, the stick is at
  0.6, the gap shrinks every frame, never goes below 0, and is under 0.02 radians after
  28 frames.
- **Walls hide** ("the target behind the wall never pulls", "the wall is between the
  eye and the walled target"): without the level the same view would be pulled; with
  it, never; and a ray of the level's own confirms the wall is in the way.
- **`prefer` chooses** (the two `Centre` and `Nearest` checks): from one place between
  the far target and the one beside it, `Centre` takes the far one (0.02 radians off)
  and `Nearest` the one beside (0.06 off but 8 m away instead of 22), and `Nearest`
  then draws the view across.
- **Off is off** ("with the assist off nothing moves"), and the recording really
  pressed its four buttons.

### Ideas to change

Edits to `examples/aim/src/lib.rs`, beyond those under
[Try changing](#try-changing) above.

| Change | What happens |
|---|---|
| Start the pull test just outside the cone: in `SCRIPT`, `(40, 68, Test::Pull, NEAR, 0.07)` becomes `(40, 68, Test::Pull, NEAR, 0.13)` | Nothing pulls: the view stays 0.13 radians away for all 28 frames. "inside the cone the near target pulls and slows the stick" and "the pull closes every frame and never passes" fail |
| Move the hidden target out from behind the wall: in `TARGETS`, `Vec3::new(5.0, 1.6, -16.0)` becomes `Vec3::new(8.0, 1.6, -16.0)` | It pulls like any other. "the target behind the wall never pulls" and "the wall is between the eye and the walled target" fail, and so does "outside the cone nothing moves": the first test parks the view 0.3 radians right of the near target, which is now 0.05 radians from the moved one |
| Bigger balls: `const BALL: f32 = 0.4;` becomes `1.0` | The balls are drawn bigger and nothing else changes: `assist` hands the assist the points of `TARGETS`, not shapes, so a bigger ball does not pull from further off |
| A faster stick: `const TURN_SPEED: f32 = 2.5;` becomes `5.0` | The view turns twice as fast under your hand, and over a target at 0.6 of that. The script never moves the stick (`control`), so the checks do not notice |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 253 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 264 |
| [Aim assist](assist.md) | `Assist` at `src/lib.rs` line 76; `AssistPrefer` at line 81; `AssistHelp` at line 160; `.help` at line 354 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 171 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 208 |
| [Rays](../collision.md#rays) | `.ray` at `src/lib.rs` line 528 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 294 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 295; `GamepadButton` at line 116 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 308 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 302; `self_play` at line 281 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 217; `Camera3d` at line 243 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 438 |
- **Engine types:** [`Assist`](../reference.md#assist),
  [`AssistHelp`](../reference.md#assisthelp),
  [`AssistPrefer`](../reference.md#assistprefer), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 10 of 10 checks.

### Files

`examples/aim/src/lib.rs` (and `src/main.rs`, which only calls it).
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
