# Ragdolls, chains and nets

A character that goes limp, falls down the stairs and lies where it lands; a chain; a rope
ladder. They are one thing in this engine: points held together by sticks. This page is
about [`Ragdoll`](../reference.md#ragdoll), the component that moves them, and its
example, in which a figure tumbles down four steps, is dragged up by its head and gets
back on its feet.

![A figure of boxes tumbles down a flight of steps; beside the steps a chain hangs from a pin, its end on the ground](../images/examples/ragdoll.png)

```sh
./x pc ragdoll --run     # F: go limp, and get up; right mouse button: drag
```

## In this chapter

- [Points and sticks: `Ragdoll`](#points-and-sticks-ragdoll)
  - [The body is your data](#the-body-is-your-data)
  - [On a character: limp, dragged, up again](#on-a-character-limp-dragged-up-again)
  - [A chain](#a-chain)
  - [The settings](#the-settings), [how each step goes](#how-each-step-goes)
  - [Try changing](#try-changing), [Common mistakes](#common-mistakes),
    [What it costs](#what-it-costs), [Not yet](#not-yet)
- [The `ragdoll` example](#the-ragdoll-example)

## Points and sticks: `Ragdoll`

A [`Ragdoll`](../reference.md#ragdoll) is a body of points held together by sticks: a
character that goes limp, falls down the stairs and lies where it lands; a rope; a
chain. Each step every point moves on by its own speed and gravity (Verlet's method:
the speed is where the point is now less where it was a step ago), is stopped by the
level, and the sticks pull the points back to their distances. On a character, the
points then turn the bones of its scene.

### The body is your data

The engine knows no skeleton. You hand it a
[`RagdollBody`](../reference.md#ragdollbody): where the points are at rest and how big each
is; the sticks; and, if the body has them, a trunk, hinges and bones. Any number of each,
up to fixed limits (48 points, 96 sticks, 8 hinges, 16 trunk points, 24 bones), so a
step never allocates:

From `examples/ragdoll/src/lib.rs`:

```rust
const BODY: RagdollBody = RagdollBody {
    points: &REST,
    radii: &RADII,
    sticks: &STICKS,
    rigid: RIGID,
    least: &LEAST,
    trunk: &TRUNK,
    frame: Some(
        RagdollFrame::new((PELVIS, NECK), (HIP_R, HIP_L)).and_across((SHOULDER_R, SHOULDER_L)),
    ),
    hinges: &HINGES,
    bones: &BONES,
};
```

| Field | What it is |
|---|---|
| `points` | Where each point is at rest, in the body's own space: feet at the origin |
| `radii` | How big each point is against the level, metres |
| `sticks` | Pairs of points, by number: the bones first, then braces |
| `rigid` | How many of them, from the first, are held at exactly their length (29 of 39 here) |
| `least` | For each of the others, the share of its length it may not fall below |
| `trunk` | Points that keep their rest shape (empty: none) |
| `frame` | The body's up and across, each from two points |
| `hinges` | Joints that bend one way |
| `bones` | The scene's bones the points turn, by name |

The points have names, so that the tables read like a body. They stand in `rest.rs`, which
`make-assets.py` writes from the figure it makes:

From `examples/ragdoll/src/rest.rs`:

```rust
pub const REST: [Vec3; POINTS] = [
    Vec3::new(0.0000, 0.9275, 0.0000),  // PELVIS
    Vec3::new(0.0000, 1.5275, 0.0000),  // NECK
    // ...
    Vec3::new(0.2100, 1.4475, 0.0000),  // SHOULDER_L
    Vec3::new(0.2100, 1.1175, 0.0000),  // ELBOW_L
```

The parts, one by one:

- **Sticks** are pairs of points. The first `rigid` keep their rest length exactly:
  the bones, and braces across the trunk that make it stiff. The others only keep their
  points at least a share of their rest distance apart (`least`): a stick from the hip to
  the ankle at 35 % stops the knee folding flat; one from the right shoulder to the left
  elbow keeps the arm off the far side of the body.
- **The trunk** is a set of points put back in their rest shape every round, turned to
  the body's frame and moved to where they are: the chest and hips of an armoured knight,
  which do not bend. A trunk point pushed out of the level moves the whole trunk with
  it.
- **Hinges** bend one way: the middle of three points is kept on the side `bend` says
  (in the body's rest space) of the line through the other two, carried into the world by
  the body's frame or by points of its own. Knees forwards, elbows backwards; as many as
  you like, or none.
- **Bones** are turned to lie between their two points: the bone's own y axis along
  them (bones from Blender run along y), its turn about them from a line across (`side`)
  or kept from the frame before. A bone whose parent is not in the table is also moved to
  its first point. Going limp, each point is taken from the head of the first bone that
  starts at it, or the far end of the last that ends at it.

From `examples/ragdoll/src/lib.rs`:

```rust
/// Knees bend forwards (+z: the doll faces +z at rest), elbows backwards.
const HINGES: [RagdollHinge; 4] = [
    RagdollHinge::new(HIP_L, KNEE_L, ANKLE_L, Vec3::Z),
    RagdollHinge::new(HIP_R, KNEE_R, ANKLE_R, Vec3::Z),
```

From `examples/ragdoll/src/lib.rs`:

```rust
const BONES: [RagdollBone; 13] = [
    RagdollBone::new("Hips", PELVIS, NECK, 0.60).side(HIP_R, HIP_L),
    RagdollBone::new("Torso", PELVIS, NECK, 0.55)
        .child_of(0)
        .side(SHOULDER_R, SHOULDER_L),
```

### On a character: limp, dragged, up again

**Once**, where the figure is spawned: a `Ragdoll` on the entity the scene is spawned
under, the one that gets its `AnimationPlayer`. It costs nothing until it is asked to go
limp:

From `examples/ragdoll/src/lib.rs`:

```rust
    let doll = commands
        .spawn((
            Transform::from_translation(START).with_rotation(facing_steps()),
            Ragdoll::new(&BODY).in_level(level),
        ))
        .id();
    scenes.spawn_under(figure, doll, &mut commands);
```

**Hit hard**: limp from this frame's pose, moving as the character was.

From `examples/ragdoll/src/lib.rs`:

```rust
                // From the pose the animation has this frame, moving as it was thrown.
                ragdoll.go_limp(THROWN);
```

**Dragged**: the point nearest a line from the camera is taken, then pulled where the
game says, a little further each frame.

From `examples/ragdoll/src/lib.rs`:

```rust
                        ragdoll
                            .nearest_to_line(from, direction, 30.0)
```

From `examples/ragdoll/src/lib.rs`:

```rust
                    let moved = (right * ask.stick.x + Vec3::Y * ask.stick.y) * 0.02;
                    ragdoll.drag(point, to + moved);
```

**Getting up**: the points are pulled into a pose on the floor under the pelvis for some
frames, then the bones go back to the animation, which stands where the pose was.

From `examples/ragdoll/src/lib.rs`:

```rust
                ragdoll.let_go();
                ragdoll.pull_to(&REST, place);
```

From `examples/ragdoll/src/lib.rs`:

```rust
                // The bones go back to the animation, which stands where the pose was.
                ragdoll.stop();
                *at = place;
```

Going limp stops the character's `AnimationPlayer` (clear an `AnimationBlend` yourself).
The job runs after the animations and blends and before [`FootIk`](../reference.md#footik)
and [`HandIk`](../reference.md#handik), so feet and hands placed on a limp body work on its
pose (most games turn them off while it is limp). [`settled`](../reference.md#ragdoll) says
when it has lain still long enough to sleep; then it is not stepped (costs nothing) until
it is dragged, pulled or a point is moved. `points()`, `point_mut(i)` and `set_point(i,
at)` read and move the points: a game decides from them which way the body lies and
where it gets up.

### A chain

A chain has no bones, trunk or hinges: points along it, a rigid stick between each two,
the top one pinned.

From `examples/ragdoll/src/lib.rs`:

```rust
    let points: [Vec3; LINKS + 1] = core::array::from_fn(|i| PIN - Vec3::X * (LINK * i as f32));
    let links: [(usize, usize); LINKS] = core::array::from_fn(|i| (i, i + 1));
    let chain_body = RagdollBody {
        points: &points,
        radii: &[LINK_RADIUS; LINKS + 1],
        sticks: &links,
        rigid: LINKS,
        ..RagdollBody::NONE
    };
    let mut chain = Ragdoll::at_rest(&chain_body, Transform::IDENTITY).in_level(level);
    chain.pin(0, true);
    // A hanging chain carries its whole weight on its top link: more rounds than a body.
    chain.rounds = 24;
    let chain = commands.spawn(chain).id();
```

The body is copied into the component, so it can be made in code at run time like this
one. Draw what you like at `points()`: a box a link, a line, a strip of quads. The example
puts a small box at each:

From `examples/ragdoll/src/lib.rs`:

```rust
    for (link, mut at) in &mut links {
        at.translation = chain.point(link.0);
    }
```

For a rope that is only a rope there is also the [`Rope`](../reference.md#rope) component
([Ropes, chains and cables](../rope.md), `examples/rope`): one component with a length and
pins, tied to an entity that moves by `RopePin::Entity`, made in Blender by a property
and drawn by an `Instances` with no code.
[Which of the two](../rope.md#rope-or-a-ragdoll-body) is on that page. A `Ragdoll` is the
one for what is not a single line, or needs points of different sizes.

### The settings

They are fields, with defaults for a person of 17 points at 50 steps a
second: `gravity` (20 down), `air_keep` (0.995 of a point's speed kept a step),
`touch_keep` (0.7 after touching the level), `slide_keep` (0.55 along a surface hit),
`grip` (a point touching the level that would move less than 4 mm along it stays put),
`rounds` (6 over the sticks a step), `step_time` (0.02 s), `max_steps` (2 a frame),
`still_speed` (0.1 m/s, smoothed over about ten steps) and `sleep_after` (1 s),
`settle_keep` (0.8 extra kept a step once nearly still), `drag_pull` (0.35 of the way to
the drag a step), `pull_share` (0.25 into a pose), `grab_radius` (0.5 m).

### How each step goes

Every point moves by its speed and gravity, and is pulled and
dragged where asked; a point whose move enters the level stops where it touched, losing
its speed into the surface and some along it. Where it touched is kept as a plane. Then
six rounds: the sticks, the hinges, the trunk, and every point that touched put back
outside its plane, so the body fits itself round the level as it goes. Whatever the
sticks pushed into the level elsewhere is swept back out, sliding along what it touches
(a hand pulled across the edge of a step goes up its face and over, instead of holding
the forearm stretched round the corner). A body pulled into a pose slides the same way
when its first move meets the level, so feet lying on a step come over its edge. The
grip, and a last round.

### Try changing

Edits of `examples/ragdoll/src/lib.rs`, each run with `./x pc ragdoll --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `hinges: &HINGES` → `hinges: &[]` | Knees and elbows bend either way, and in one frame a point is inside the level | 9 passed, 1 failed: "no point went into the level (1 cm)" |
| `trunk: &TRUNK` → `trunk: &[]` | Nothing keeps the body's box a box: it folds, takes 256 frames to settle in place of 156, and its sticks are 2.22 % off at rest | 7 passed, 3 failed: "no point went into the level (1 cm)", "lying at rest, the rigid sticks kept their lengths (1 %)", "lying at rest, the bones were on the points (2 cm)" |
| `Ragdoll::new(&BODY).in_level(level)` → `Ragdoll::new(&BODY)` | It falls through the ground: its pelvis is 1,072 m down at the end | 4 passed, 6 failed: "it went limp, fell down the steps and settled in time", "no point went into the level (1 cm)", "lying at rest, the bones were on the points (2 cm)", "dragged by the head, it came up at least half a metre" and 2 more |
| `chain.rounds = 24` → `6` | The chain stretches: its links are 3.56 % too long instead of 0.75 % | 9 passed, 1 failed: "the chain hung from its pin, its links kept (1 %), its ..." |
| `chain.pin(0, true);` taken out | Nothing holds its upper end: the chain falls down | 9 passed, 1 failed: "the chain hung from its pin, its links kept (1 %), its ..." |

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| The body falls through the floor | It has no level | `.in_level(level)`; a level made in code is handed over with `Scenes::add_collision` first |
| The figure goes limp and its mesh does not | The bones' names in the table are not the scene's, or the `Ragdoll` is not on the entity with the `AnimationPlayer` | The names as Blender has them; the component on the entity the scene was spawned under |
| An animation goes on mixing over the limp body | An `AnimationBlend` is not stopped by going limp | Clear it when you call `go_limp` |
| The chain stretches | Too few rounds for its weight | `chain.rounds = 24` |
| Knees bend backwards | No hinges, or `bend` on the wrong side | `RagdollHinge::new(hip, knee, ankle, Vec3::Z)`: the way the knee points at rest |
| It is limp for ever | Nobody asks | Read `settled()`, then `pull_to` and `stop` |

### Used in

Every example in which `Ragdoll` or `RagdollBody` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`ragdoll`](#the-ragdoll-example) | `Ragdoll` at `examples/ragdoll/src/lib.rs` line 395; `RagdollBody` at line 175 | A figure of two arms, two legs and a trunk, and a chain |

### What it costs

And how well it holds (measured on a PC, Apple M-series, release
build; `examples/ragdoll` and the engine's `many_throws` test, which throws a person
down four steps forty ways). A step of the 17-point figure takes 6 µs
(mean). Thrown down the steps, a body came to rest in 250 steps (median; 483 for nine in
ten, 908 the worst), with no point more than 1 cm in the level on
all but 56 of 11,000 frames. At rest every rigid stick was within 1 % of its length
(0.71 % the worst). **While it tumbles they are not**: 5 % off in the median throw and up
to 15 % for a moment, where the level and the body's shape disagree (a rigid trunk lying
across the edge of a step on more points than it can rest on); the bones follow the
points, so a limb can look a few centimetres off its joint mid-fall. More `rounds` help
little (12 rounds: 3.6 % median).

**On a console** (`examples/ragdoll`, a 17-point figure falling onto the steps and lying
there, 200 steps timed): 816 µs a step, 1 033 µs the worst; a PAL frame has 20 000. **Asleep** it is not stepped, and its bones are left alone, so
nothing under them is worked out again either (writing the same values every frame would count as a
change). In an action game with one body, mostly asleep, leaving them alone took the ragdoll from 0.34
to 0.27 ms a frame. Where
a step goes, in thousands of the CPU's 295 million cycles a second:

| | First run | Now, falling | Now, lying |
|---|---|---|---|
| Points moved by their speed | 5 | 4 | 4 |
| The level's triangles gathered, every point's move swept | 210 | 89 | 117 |
| Six rounds: sticks, hinges, trunk, planes | 115 | 75 | 83 |
| The sticks' moves swept, pushed out of walls | 1 202 | 32 | 30 |
| Grip, the last round, speed and stretch | 30 | 21 | 24 |
| **A step** | **1 563 (5.3 ms)** | **222 (0.75 ms)** | **260 (0.88 ms)** |

The first run asked the level 68 questions a step, and each went through every triangle in
the lookup cells it reached: 3 600 a step, of which almost none were near the point. Now
the triangles near the whole body are gathered once a step (`near.rs`; one question in
`CollisionStats`, 64 triangles looked at there) and the points are swept through those. A
body near more than 64 triangles at once is dearer: then every point asks the level itself
again, as in the first run, so give bodies a level with simple collision to fall on.
About 400 instruction and 1 000 data cache misses a step are left.

### Not yet

Cloth (points and sticks in a sheet work, but nothing draws one); a stick
that collides along its length (only points touch the level, so a thin rail can pass
between two points); colliding with other ragdolls or with colliders; a body that is
only partly limp (an arm hanging from a living character).

## The `ragdoll` example

### What it shows

A figure of boxes goes limp at the top of four steps, tumbles down them, comes to rest, is
dragged up by its head, is let go, and is pulled back to its feet, where its animation
takes over. Beside the steps a chain swings down from a pin and comes to hang.

![The example on screen: the figure lies on the steps, limp; a chain of dark links hangs at the right; the text says LIMP, R2: DRAG, TRIANGLE: GET UP, STRETCH 0.0 %](../images/examples/ragdoll.png)
*Frame 110: 80 frames after it went limp.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ragdoll --run` |
| In a browser | `./x web ragdoll --run` |
| On a console | `./x ps2 ragdoll --release --run` |
| Its checks | `./x pc ragdoll --test`, `./x web ragdoll --test`, `./x ps2 ragdoll --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| △ | F | Go limp; limp, get up |
| R2 held | Right mouse button | Take the point nearest the middle of the screen |
| Right stick | Mouse | Move the point taken |
| | F1 | The script, from the start |

### Its assets

One character, `CH_Doll.glb`: boxes on thirteen bones with the animations "Stand" and
"March". `make-assets.py` writes it, and with it `src/rest.rs`: where the ragdoll's points
are when the figure stands, so the two cannot disagree. The level is made in code: a
landing 2 m high and four steps.

### A tour of the source

**The tables** at the top are the body: [points, sticks, trunk, hinges and
bones](#the-body-is-your-data). They are most of what a game writes to have a ragdoll.

**The program** takes the TV's frames as its clock, so that the fall is the same in every
run:

From `examples/ragdoll/src/lib.rs`:

```rust
        .add_systems(Update, (run, draw_chain, hud).chain())
        .add_systems(First, (watch, checks).chain())
```

**`setup`** makes the level's boxes and hands their triangles to the scenes, so that the
ragdoll can name them:

From `examples/ragdoll/src/lib.rs`:

```rust
    let level = scenes.add_collision(Collision::from_triangles(triangles));
```

**`ask`** is what the player or the script wants this frame: △, R2 and the right stick.

**`run`** is a small state machine: `Standing`, `Limp`, `GettingUp`. Each state calls the
ragdoll [as above](#on-a-character-limp-dragged-up-again). It gets up on the floor that is
under the pelvis, wherever the body came to lie:

From `examples/ragdoll/src/lib.rs`:

```rust
                let floor = scenes
                    .collision(level.level)
                    .and_then(|c| c.ground(pelvis + Vec3::Y * 0.3, 0.0))
                    .unwrap_or(pelvis.y - REST[PELVIS].y);
```

**`draw_chain`** puts the links at the points. **`watch`** measures, every frame, whether a
point is in the level and how far the sticks are off their lengths: for the checks only.
**`step_cost`** times 200 steps of a second body, for the line the run prints.

### What it checks

10 checks in its source (`./x pc ragdoll --test` runs them and prints each with `ok` or
`FAIL`):

- it went limp, fell down the steps and settled in time
- no point went into the level (1 cm)
- lying at rest, the rigid sticks kept their lengths (1 %)
- lying at rest, the bones were on the points (2 cm)
- dragged by the head, it came up at least half a metre
- let go, it settled again in time
- pulled into the standing pose, every point came within 5 cm of it
- and the animation stood it there (1 mm)
- the chain hung from its pin, its links kept (1 %), its end on the ground, none in the
  level
- something was drawn

In groups: it settles, and never goes into the level; at rest the sticks keep their length
and the bones lie on their points; the drag lifts it, and the pull ends in the pose; the
chain hangs with its links kept.

### Ideas to change

| Change | What happens |
|---|---|
| `THROWN` `(2.5, 1.0, 0.0)` → `(8.0, 2.0, 0.0)` | Thrown harder, it flies over the steps and lies on the ground: its pelvis comes down to 0.14 m, not 0.54. All checks pass |
| `PULL_FRAMES` 20 → 3 | Pulled up in three frames it has no time to get there: 0.41 m from the pose when the animation takes over. 1 check fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 440 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 506; `.animation` at line 515 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 515 |
| [Bone names](../animation/bones.md#bone-names) | `.entity_named` at `src/lib.rs` line 639 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Doll.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 329 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 370; `SceneId` at line 234 |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Doll.glb` |
| [World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 614; `.screen_to_ray` at line 545; `View` at line 503 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 386; `.collision` at line 574 |
| [Points and sticks: `Ragdoll`](#points-and-sticks-ragdoll) | `Ragdoll` at `src/lib.rs` line 395; `RagdollBody` at line 175 |
| [The nearest surface, and overlaps](sweeps.md#the-nearest-surface-and-overlaps) | `.overlap_ball` at `src/lib.rs` line 647 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 500 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 325 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 326 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 458; `GamepadButton` at line 492 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 459 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 377; `Camera3d` at line 430 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 763 |

- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Ragdoll`](../reference.md#ragdoll),
  [`RagdollBody`](../reference.md#ragdollbody), [`RagdollBone`](../reference.md#ragdollbone),
  [`RagdollFrame`](../reference.md#ragdollframe),
  [`RagdollHinge`](../reference.md#ragdollhinge), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text),
  [`View`](../reference.md#view). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Its 10 checks passed on a real PlayStation 2 on 27 December 2026; what a step costs there
is under [What it costs](#what-it-costs).

### Files

- `examples/ragdoll/src/lib.rs`, with `rest.rs` beside it: the program
- `examples/ragdoll/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/ragdoll/assets/`: what the game reads by name; `characters/`: `CH_Doll.glb`

### See also

- [`rope`](../rope.md#the-rope-example): a rope as one component.
- [`climb`](../climbing/climb.md): a figure whose hands and feet are placed on a level.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [Collision](../collision.md): the level a body falls on.
- [Ropes, chains and cables](../rope.md): one line of points, with no code.
- [Bones and skins](../animation/bones.md): what the points turn.
- Reference: [`Ragdoll`](../reference.md#ragdoll),
  [`RagdollBody`](../reference.md#ragdollbody).
