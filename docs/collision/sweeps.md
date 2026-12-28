# Sweeps, the nearest surface and overlaps

A ray asks about a line. Things that move are not lines: a ball, a capsule the size of a
character. This page covers the questions for them: a sweep (move this shape and tell me
where it stops), the nearest surface, and whether a shape overlaps the level. The
`sweeps` example shows them together.

## Sweeps: things that move

A ray is a point moving along a line. A **sweep** is a shape moving along a line:
where does a ball of this size, going from here to there, first touch the level? Ask
before you move and go no further than the answer. Then the shape cannot pass through
a wall, however thin the wall and however fast the shape. Like a ray it is a call on a
level's [`Collision`](../reference.md#collision), with no system behind it.

### The smallest working code

`examples/sweeps` bounces a ball round a small level:

From `examples/sweeps/src/lib.rs`, lines 256-274:

```rust
    let mut left = STEP;
    for _ in 0..3 {
        let (from, to) = (at.translation, at.translation + ball.velocity * left);
        let Some(hit) = level.0.sweep_ball(from, to, BALL_RADIUS) else {
            at.translation = to;
            break;
        };
        // Up to the touch, less a hair.
        let travelled = (hit.distance - SKIN).max(0.0);
        at.translation = from + (to - from).normalize_or_zero() * travelled;
        // Flat bounces only: it flies at one height.
        let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        let into = ball.velocity.dot(normal);
        ball.velocity -= normal * (2.0 * into);
        left *= 1.0 - hit.time;
        story.bounces += 1;
        story.ball_hit = Some(hit);
    }
    story.ball_inside += level.0.overlap_ball(at.translation, BALL_RADIUS - SKIN) as u32;
```

- `to` is where the ball wants to be after what is `left` of this frame (`STEP` is
  0.02 seconds).
- `sweep_ball(from, to, radius)` answers `None` when nothing is in the way: the ball
  goes to `to` and the frame is done.
- Otherwise it stops at the touch, **less a hair** (`SKIN`, 2 mm), so that the next
  sweep starts outside the wall and not on it.
- A bounce turns the velocity about `hit.normal`, the direction from the surface
  towards the ball.
- `hit.time` is how much of the move was used, from 0 to 1. What is left of the frame
  is swept again, up to three times: a ball in a corner can bounce twice in one frame.

| Field of [`SweepHit`](../reference.md#sweephit) | What it is |
|---|---|
| `time` | How far along the move the touch is: 0 at `from`, 1 at `to` |
| `distance` | The same in metres |
| `centre` | Where the shape's middle is at the touch: as far as it can go |
| `point` | The point of the level that is touched |
| `normal` | From the surface towards the shape, of length 1 |
| `triangle` | Which triangle (`collision.triangle(number)` has its corners) |

### A capsule, and collide and slide

`sweep_capsule(from, to, radius, half_height)` is the same for an upright capsule: a
ball of `radius` round every point from `half_height` below its middle to as far
above. That is the usual shape of a body. One 1.8 m tall and 0.7 m wide is `radius`
0.35 and `half_height` 0.55, with its middle 0.9 m above the feet:

```text
        ___
       /   \     <- a half ball of 0.35 m
      |     |
      |  +  |    <- the middle (from, to, hit.centre); 0.55 m of straight side
      |     |       above it and 0.55 m below
       \___/     <- a half ball: it rides over a pebble a box would catch on
```

A body that stops dead at every wall is no fun to steer. At a touch, keep what is left
of the move without the part that goes into the surface, and sweep that. `sweeps`
walks its capsule this way:

From `examples/sweeps/src/lib.rs`, lines 310-337:

```rust
    let mut motion = Vec3::new(wish.x, 0.0, wish.y) * WALK_SPEED * STEP;
    for _ in 0..3 {
        if motion.length_squared() < 1e-10 {
            break;
        }
        let from = at.translation;
        let Some(hit) = level
            .0
            .sweep_capsule(from, from + motion, CAPSULE_RADIUS, CAPSULE_HALF)
        else {
            at.translation = from + motion;
            break;
        };
        at.translation = from + motion.normalize_or_zero() * (hit.distance - SKIN).max(0.0);
        // ...
        // Slide: what is left of the move, less its part into the surface (along the
        // ground only: the capsule neither climbs nor sinks).
        let rest = motion * (1.0 - hit.time);
        let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        motion = rest - normal * rest.dot(normal).min(0.0);
    }
```

`rest.dot(normal)` is how much of the rest goes into the wall (negative: against the
normal). Taking that part away leaves the part along the wall. Two or three passes a
frame are enough: the second catches the other wall of a corner.

This is what a character controller is made of. The engine's own, with steps, slopes,
gravity and jumping, is in [A character that walks and jumps](../characters.md).

Things to know:

- Surfaces count from both sides.
- A shape that already overlaps a surface at `from` (pushed there by something else)
  touches it at time 0 if it moves further in, and passes it by if it moves away or
  along it. So a ball resting on a floor can roll along it, and a body pushed a little
  into a wall can step back out.
- The capsule stands upright and stays so. A lying or turning capsule is not there.
  With `half_height` 0 it is a ball.
- A sweep is exact, not stepped: it does not test places along the way, it works out
  the touch.

**For a blade or a ball in flight you do not write this yourself.** A
[`Hitbox`](../reference.md#hitbox) on the blade sweeps it each frame, once a target a
swing, and carries the damage; a [`Projectile`](../reference.md#projectile) does the same
for a ball. See [Hits](../hits.md). The calls on this page are what they use underneath,
and stay for questions of your own.

### Try changing

Edits to `examples/sweeps/src/lib.rs`; `./x pc sweeps --run` to look,
`./x pc sweeps --test` for the checks, `git checkout examples/sweeps` to put it back.

| Change | What you see | What the checks report |
|---|---|---|
| The ball moves without asking: `sweep_ball(from, to, BALL_RADIUS)` becomes `sweep_ball(from, from, BALL_RADIUS)` in `bounce` (a sweep that goes nowhere) | The ball flies straight through the wall and off the level, and is gone within a second (pictures below). The capsule walks as before | 11 passed, 1 failed: "the ball bounced round the level and never went into it" |
| Ten times as fast: `BALL_VELOCITY` becomes `Vec3::new(90.0, 0.0, -65.0)`, more than 2 m a frame against walls 0.3 m thick | The ball crosses the level in a few frames and still turns back at every wall | All 12 checks still pass: a sweep is exact, however far the move goes |
| No hair: `const SKIN: f32 = 0.002;` becomes `0.0` | The capsule reaches the beam and sticks to it instead of sliding along: standing on the surface itself, its next sweeps touch at once. The program prints that the beam held it on 176 frames instead of 60, and it ends at x = −0.2 instead of 1. The ball bounces as before | 10 passed, 2 failed: "the walker was held by the step and by the beam, and never went into anything", "the walker slid along the beam and ended against it, its feet where they were" |
| Stop instead of slide: `motion = rest - normal * rest.dot(normal).min(0.0);` becomes `motion = Vec3::ZERO;` | The capsule walks into the step and stays there. Sent aslant along it, it stops instead of sliding, and never reaches the beam | 10 passed, 2 failed: "the walker was held by the step and by the beam, and never went into anything", "the walker slid along the beam and ended against it, its feet where they were" |
| The beam raised over the capsule's head: its two corners become `Vec3::new(-1.0, 2.0, 2.0)` and `Vec3::new(3.0, 2.3, 3.0)` | The capsule walks in under the beam, to the last corner of its path: nothing stops its head | 8 passed, 4 failed: the two above, "a crouched capsule standing up under the beam meets its underside" and "under the beam there is room to crouch but not to stand" (they know where the beam was) |

![The sweeps level from above: the red ball inside the walls, the yellow capsule at the step, blue lines on the triangles near them](../images/examples/sweeps.png)
![The same level with no ball in it: the top line counts three questions instead of five](../images/collision/sweeps-no-sweep.png)
*Frame 150 of `sweeps` as it is (above), and with the ball moved without a sweep
(below): it left through the wall.*

### Common mistakes

- **The shape sticks to a wall it has touched**: it was moved the whole `hit.distance`.
  Stop a hair short, as `SKIN` does.
- **The body stops dead in a corner or shakes there**: one pass only. Sweep what is
  left again, two or three times.
- **The capsule will not go up a step**: a sweep only says where the move ends. Going
  up steps is the work of a character controller
  ([A character that walks and jumps](../characters.md)).
- **A capsule hits the ground at once**: its middle is too low. The middle is
  `half_height + radius` above the feet, plus a hair (`sweeps` starts at 0.91, not 0.9).
- **A sweep across the whole level is slow**: it looks at every square under the box
  round the whole move. Sweep a frame's move, not a journey.

### Used in

Every example in which `.sweep_ball`, `.sweep_capsule` or `SweepHit` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../climbing/climb.md#the-climb-example) | `.sweep_capsule` at `examples/climb/src/lib.rs` line 494 | The walker between climbs: a capsule moved by collide and slide |
| [`ledges`](../climbing.md#the-ledges-example) | `.sweep_capsule` at `examples/ledges/src/lib.rs` line 442 | The same walker: a capsule moved by collide and slide |
| [`sweeps`](#the-sweeps-example) | `.sweep_ball` at `examples/sweeps/src/lib.rs` line 259; `.sweep_capsule` at line 318; `SweepHit` at line 149 | The ball's bounce and the capsule's walk, and the last hit of each kept for drawing |

### What it costs

Console status: **passed on a console**, in `sweeps` and `ledges` (27 December 2026).

A sweep looks at every lookup square under the box round the whole move: a step of a
body or a camera costs little; one across the whole level costs as much as the level.
A capsule sweep costs about six ball sweeps (it tries each triangle stretched up and
down). The sweep that puts a capsule down on a floor is cheaper: the floor it comes
down on is found first, with a short sum, and most other triangles are then out of reach. The answer
is the same to the last bit. The measured times are in [Choosing the cell size](costs.md#choosing-the-cell-size).

## The nearest surface, and overlaps

Two questions about a shape that stands still: how far is the nearest wall, and does
this shape fit here? They are calls on a level's
[`Collision`](../reference.md#collision) too.

`examples/sweeps` asks whether there is room under its beam (1.4 m above the ground)
for a capsule standing and for one crouched, and how far a point is from its pillar:

From `examples/sweeps/src/lib.rs`, lines 497-510:

```rust
    t.check(
        "under the beam there is room to crouch but not to stand",
        level.overlap_capsule(Vec3::new(1.0, 0.91, 2.5), CAPSULE_RADIUS, CAPSULE_HALF)
            && !level.overlap_capsule(Vec3::new(1.0, 0.66, 2.5), CAPSULE_RADIUS, 0.3),
    );
    let near = level.closest_point(Vec3::new(4.0, 1.2, 0.3), 2.0);
    t.check(
        "the nearest surface to a point beside the pillar is the pillar's face",
        near.is_some_and(|near| {
            (near.point - Vec3::new(4.0, 1.2, -0.5)).length() < 1e-4
                && (near.distance - 0.8).abs() < 1e-4
                && (near.normal - Vec3::Z).length() < 1e-4
        }) && level.closest_point(Vec3::new(0.0, 5.0, 0.0), 2.0).is_none(),
    );
```

| Question | Answer |
|---|---|
| `overlap_ball(centre, radius)` | `true` when the ball overlaps any surface |
| `overlap_capsule(centre, radius, half_height)` | The same for an upright capsule: "is there room to stand up here?" |
| `overlap_ball_into(centre, radius, &mut list)` | The numbers of the triangles a ball overlaps, into a list you keep (nothing is allocated once it is large enough) |
| `closest_point(point, max_distance)` | A [`Nearest`](../reference.md#nearest): the `point` on a surface, its `distance`, the `normal` from the surface towards your point, and the `triangle`; `None` when nothing is that near |

Touching is not overlapping. That is why `sweeps` can test, after every move, that the
ball is not inside anything, with a ball a hair smaller than itself (the last line of
[the ball's code](#the-smallest-working-code)).

### Try changing

Edits to `examples/sweeps/src/lib.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| Test with a ball larger than the ball: `overlap_ball(at.translation, BALL_RADIUS - SKIN)` becomes `overlap_ball(at.translation, BALL_RADIUS + 0.01)` | Nothing changes on screen. The test is now too strict: a ball that has stopped a hair from a wall is counted as inside it | 11 passed, 1 failed: "the ball bounced round the level and never went into it" |
| Look less far: the `2.0` in `level.closest_point(Vec3::new(4.0, 1.2, 0.3), 2.0)` becomes `0.5` | Nothing on screen. The pillar is 0.8 m away, so the answer is `None` | "the nearest surface to a point beside the pillar is the pillar's face" fails. Decided in `Collision::closest_point` (`crates/bevy_ps2/src/sweep.rs`) |
| The crouched capsule as tall as the standing one: the `0.3` in the second `overlap_capsule` becomes `CAPSULE_HALF` | Nothing on screen. Its top is then at 1.56 m, in the beam | "under the beam there is room to crouch but not to stand" fails |
| Ask about a point off the level: `closest_point(Vec3::new(40.0, 1.0, 0.0), 2.0)` | `None`; `overlap_ball` there is `false` | Decided in `Collision::rect` (the same file): a box wholly off the grid finds no squares |
| Ask about a point exactly on a surface | `distance` is 0 and `normal` is the triangle's own direction | `Collision::closest_point` |

### Common mistakes

- **`closest_point` is slow**: `max_distance` is large. It looks at every square within
  that distance: keep it to a metre or two.
- **`overlap_capsule` is true for a body standing on the floor**: its bottom is in the
  floor. Lift the middle a hair, or test with a radius a hair smaller.
- **Expecting how deep the overlap is**: the overlaps answer yes or no. For a depth, ask
  `closest_point` from the shape's middle and compare with the radius.

### Used in

Every example in which `.closest_point`, `.overlap_ball`, `.overlap_capsule` or
`.overlap_ball_into` is found (looked for by `tools/doc-page.py index` in every example's
code, asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../climbing/climb.md#the-climb-example) | `.overlap_capsule` at `examples/climb/src/lib.rs` line 385 | After every move: the capsule, a hair smaller, must overlap nothing |
| [`ledges`](../climbing.md#the-ledges-example) | `.overlap_capsule` at `examples/ledges/src/lib.rs` line 368 | The same test after every move of its walker |
| [`ragdoll`](ragdolls.md#the-ragdoll-example) | `.overlap_ball` at `examples/ragdoll/src/lib.rs` line 647 | A check: no point of the figure is inside the steps |
| [`sweeps`](#the-sweeps-example) | `.closest_point` at `examples/sweeps/src/lib.rs` line 502; `.overlap_ball` at line 274; `.overlap_capsule` at line 341 | The same test for the ball and the capsule; room to stand under the beam; the nearest point of the pillar |
| [`walker`](../characters.md#the-walker-example) | `.overlap_ball` at `examples/walker/src/lib.rs` line 485 | Counts the frames on which the camera's ball was inside a wall (none) |

### What it costs

Console status: **passed on a console**, in `sweeps` and `walker` (27 December 2026). Each
looks at the squares under the box round the shape (for `closest_point`, round the point out
to `max_distance`).

## The `sweeps` example

### What it shows

Collision for things that move, on a small level made in code: a ball that bounces
round it and a capsule that walks into a step and slides along a beam, each swept so
that it never passes through. The top line shows how much work this frame's questions
were.

![The sweeps level from above: a red ball, a yellow capsule drawn as a box, walls, a pillar, a step and a beam; blue lines on the triangles near the two shapes](../images/examples/sweeps.png)
*`sweeps` after three seconds. The blue lines are the collision triangles within 1.5 m
of each shape, drawn by the debug tools.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sweeps --run` |
| In a browser | `./x web sweeps --run` |
| On a console | `./x ps2 sweeps --release --run` |
| Its checks | `./x pc sweeps --test`, `./x web sweeps --test`, `./x ps2 sweeps --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Walks the capsule |
| D-pad | arrow keys | The same, when the stick is at rest |

The ball flies by itself. In the PC's window and on the web page the capsule is yours
from the start; F1 (or "Play by itself" on the page) lets a script walk it. In a test
and on a console the script walks it for the first 300 frames, then it is yours. The
keys are the fixed ones of [Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

None: everything is made in code. The level is the eight boxes of `BLOCKS` at the top
of the file (the ground, a wall, a pillar, a step, a beam and three low walls), each a
`Mesh::cuboid` to see and twelve triangles to collide with. To change the level, change
`BLOCKS`.

### A tour of the source

Everything is in `examples/sweeps/src/lib.rs`; `src/main.rs` only calls it.

**1. The `App`.**

From `examples/sweeps/src/lib.rs`, lines 153-168:

```rust
fn main() {
    println!("sweeps");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (bounce, walk, count, hud).chain())
        .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, draw.after(count));
    }
    app.run();
}
```

`setup` runs once. Each frame, in this order: `bounce` moves the ball, `walk` the
capsule, `count` works out what their questions cost, `hud` writes it on screen.
`checks` runs at the start of a frame and does nothing until frame 300. With the
`debug` feature (on by default in this example's `Cargo.toml`) `draw` adds the lines.

**2. `setup`** spawns a mesh for each box and builds the collision from the same
boxes:

From `examples/sweeps/src/lib.rs`, line 210:

```rust
    commands.insert_resource(Level(Collision::from_triangles(triangles())));
```

The capsule is drawn as a box as tall and wide as it is. Neither shape has a
`Collider`: sweeps ask the level, and need no component.

**3. `bounce`** is [the ball's code above](#the-smallest-working-code), and
**4. `walk`** is [collide and slide](#a-capsule-and-collide-and-slide). Before it
sweeps, `walk` decides where the capsule wants to go: the script's next corner, or the
stick.

From `examples/sweeps/src/lib.rs`, lines 291-301:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: towards each corner of the path until its frame.
        while story.corner < PATH.len() && stats.frame >= PATH[story.corner].1 {
            story.corner += 1;
        }
        if let Some(&(corner, _)) = PATH.get(story.corner) {
            let way = corner - Vec2::new(at.translation.x, at.translation.z);
            if way.length() > 0.05 {
                wish = way.normalize();
            }
        }
```

The script walks the capsule into the step (which it has no legs to climb), then
aslant into the beam (too low for its head), so that it slides along both. The moves
use `STEP`, a fixed 0.02 seconds, and not the clock: every machine then moves the same
and the checks can compare places exactly.

**5. `count`** takes this frame's share of the collision work from the running totals:

From `examples/sweeps/src/lib.rs`, lines 345-350:

```rust
fn count(mut story: ResMut<Story>, mut last: Local<CollisionStats>) {
    let now = CollisionStats::total();
    story.work = now.since(*last);
    story.most_triangles = story.most_triangles.max(story.work.triangles);
    *last = now;
}
```

`Local<CollisionStats>` is a value this system keeps for itself between frames: the
totals as they were a frame ago. More in
[What the questions cost](costs.md#what-the-questions-cost-while-the-game-runs).

**6. `draw`** (debug feature only) draws the triangles near each shape, the capsule,
and where each sweep last stopped:

From `examples/sweeps/src/lib.rs`, lines 378-392:

```rust
    for at in &walkers {
        debug.collision_near(&level.0, at.translation, 1.5, near);
        debug.capsule(
            at.translation,
            CAPSULE_RADIUS,
            CAPSULE_HALF,
            Color(255, 255, 255),
        );
    }
    if let Some(hit) = &story.ball_hit {
        debug.sweep_hit(hit, BALL_RADIUS, 0.0, Color(255, 120, 100));
    }
    if let Some(hit) = &story.walker_hit {
        debug.sweep_hit(hit, CAPSULE_RADIUS, CAPSULE_HALF, Color(255, 230, 90));
    }
```

![The sweeps level without any lines: ball, capsule, walls, step and beam only](../images/collision/sweeps-no-debug.png)
*`sweeps` built without its `debug` feature: frame 150, the same moment as the
picture at the top of this part.*

**7. `checks`** looks at what happened, then asks single questions whose answers can
be worked out by hand, such as:

From `examples/sweeps/src/lib.rs`, lines 455-459:

```rust
    let fast = level.sweep_ball(Vec3::new(0.0, 1.0, 40.0), Vec3::new(0.0, 1.0, -60.0), 0.1);
    t.check(
        "a ball 100 m in one move does not pass through the walls",
        fast.is_some_and(|hit| (hit.centre.z - 6.4).abs() < 1e-3),
    );
```

The front wall's outer face is at z = 6.3; a ball of 0.1 m stops with its middle at 6.4.

### What it checks

12 checks (`./x pc sweeps --test`); the program prints each with `ok` or `FAIL`:

- the ball bounced round the level and never went into it
- the walker was held by the step and by the beam, and never went into anything
- the walker slid along the beam and ended against it, its feet where they were
- the questions were counted
- a ball sent at the wall stops a radius short of it, facing back
- a ball 100 m in one move does not pass through the walls
- a capsule meets the step with its bottom; a ball at its middle passes over
- a crouched capsule standing up under the beam meets its underside
- under the beam there is room to crouch but not to stand
- the nearest surface to a point beside the pillar is the pillar's face
- with another cell size the answers are the same
- something was drawn

What they prove:

- The first three: over 300 frames of real moves, sweeping and stopping a hair short
  never leaves a shape inside the level (an overlap test after every move counts the
  frames on which it did), and sliding takes the capsule along a wall to a known place
  without lifting or sinking it.
- "the questions were counted": `CollisionStats` rises with the questions asked.
- The next four: the fields of a `SweepHit` are what geometry says, for a ball and for
  a capsule; a sweep is exact however long the move; and the capsule's round bottom
  meets a step's edge that a ball at its middle flies over.
- The two after: the overlaps and `closest_point` answer known places.
- "with another cell size the answers are the same": the lookup cell changes the
  work, never the answer (the two `SweepHit`s are compared with `==`).

### Ideas to change

Sweeps and overlaps have tables of their own above
([one](#try-changing), [two](#try-changing-1)); these are others.

| Change | What happens |
|---|---|
| Build without the lines: in `examples/sweeps/Cargo.toml`, `default = ["debug"]` becomes `default = []` | The same level without the blue lines and the marks (picture under [`draw`](#a-tour-of-the-source)). All 12 checks still pass, and the top line shows the same numbers: drawing is not counted |
| Cells of 1 m: `from_triangles(triangles())` becomes `from_triangles_with_cell(triangles(), 1.0)` in `setup` | The same moves with other work: see [the table for the level's collision](../collision.md#try-changing). This level's triangles are large (whole faces of boxes), so small cells gain little |
| Half the walking speed: `const WALK_SPEED: f32 = 3.0;` becomes `1.5` | The capsule does the same things later: it is held by the step, reaches the beam and slides along it, but the script's time is up when it is at x = 0.02 instead of 1. 10 passed, 2 failed: "the walker was held by the step and by the beam, and never went into anything" (it counts 16 frames at the beam and wants 20) and "the walker slid along the beam and ended against it, its feet where they were". The script's corners are timed in frames, not in metres |
| Lines further round each shape: the two `1.5` in `draw` (the reach of `collision_near`) become `6.0` | More of the level's triangles are outlined in blue round the ball and the capsule. All 12 checks still pass, and the numbers in the top line do not change: drawing is not counted (`Collision::each_near` in `crates/bevy_ps2/src/sweep.rs`) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 240 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 156 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 121 |
| [Sweeps: things that move](#sweeps-things-that-move) | `.sweep_ball` at `src/lib.rs` line 259; `.sweep_capsule` at line 318; `SweepHit` at line 149 |
| [The nearest surface, and overlaps](#the-nearest-surface-and-overlaps) | `.closest_point` at `src/lib.rs` line 502; `.overlap_ball` at line 274; `.overlap_capsule` at line 341 |
| [Debugging tools](../debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 164; `DebugDraw` at line 370 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 281 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 283 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 291 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 206; `Camera3d` at line 231 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 407 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`CollisionStats`](../reference.md#collisionstats), [`Color`](../reference.md#color),
  [`DebugDraw`](../reference.md#debugdraw), [`DebugPlugin`](../reference.md#debugplugin),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SweepHit`](../reference.md#sweephit), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 12 of 12 checks.

### Files

`examples/sweeps/src/lib.rs` (529 lines) and `Cargo.toml`, whose `debug` feature draws
the lines. [The examples' gallery](../gallery.md) runs it in a web page, with its code
beside it.
