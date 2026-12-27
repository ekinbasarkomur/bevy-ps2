# Ropes, chains and cables

A rope in this engine is one component. Put a `Rope` on an entity, say how long it is
and what holds its ends, and the engine moves it every frame: it hangs, swings after
whatever it is tied to, sags between two posts, and lies on the floor. The same
component is a chain, a cable, a washing line, a vine or the rope of a bridge: only
the numbers differ.

Everything on this page can be run and changed in **`examples/rope`**:

```sh
./x pc rope --run       # a window: A and D move the trolley, Space lets its rope go, V is wind
./x pc rope --test      # the same scene played by a recording, then 18 checks
```

![The example rope on screen](images/examples/rope.png)

*`examples/rope`: from the left, the bell rope (made by a property in the level), the
cable between two posts, the loose rope over the crate, and the rope under the
trolley.*

## In this chapter

- [Ropes by component](#ropes-by-component)
  - [`Rope` or a `Ragdoll` body?](#rope-or-a-ragdoll-body)
  - [The smallest rope](#the-smallest-rope)
  - [What the engine does each frame](#what-the-engine-does-each-frame)
  - [What holds the ends: pins](#what-holds-the-ends-pins)
  - [Lying on the level](#lying-on-the-level)
  - [Reading and pushing the points](#reading-and-pushing-the-points)
  - [Bigger uses](#bigger-uses)
  - [Try changing](#try-changing), [Common mistakes](#common-mistakes),
    [What it costs](#what-it-costs), [Limits](#limits)
- [The `Rope`, `RopeSegments`, `RopeRadius` and `RopeCollide` properties](#the-rope-ropesegments-roperadius-and-ropecollide-properties)
- [The `rope` example](#the-rope-example)

## Ropes by component

### `Rope` or a `Ragdoll` body?

The engine has two things made of points held at their distances, and both can be a
rope or a chain. [`Ragdoll`](reference.md#ragdoll) is the general one
([Ragdolls, chains and nets](collision/ragdolls.md),
`examples/ragdoll`); `Rope` is this page.

| You want | Use | Why |
|---|---|---|
| A rope, chain, cable or vine: one line of points | `Rope` | One component with numbers; nothing to write but its length and pins. From Blender by a property. Drawn by an `Instances` with no code |
| An end tied to an entity that moves (a hook, a hand) | `Rope` | `RopePin::Entity` follows it each frame. A `Ragdoll`'s pinned point stays where it is until the game moves it with `set_point` |
| A rope that hangs and never touches anything | `Rope` | Without `RopeCollide::LEVEL` the code that asks the level is not in the game ([What it costs](#what-it-costs)) |
| A character that goes limp, with bones, a trunk and hinges | `Ragdoll` | A `Rope` has no bones and no joints with limits |
| A shape that is not a line: a net, a rope ladder, a chain with a weight that has size, sticks across | `Ragdoll` | Its body is your data: any points and any sticks, up to 48 points and 96 sticks. A `Rope` is 2 to 32 points in a row, each joined to the next |
| Points of different sizes | `Ragdoll` | Each point of a `RagdollBody` has its own size; a `Rope` has one `radius` |
| A chain already in a game that has ragdolls | either | The ragdoll's code is in the game already; a `Rope` adds 34 KiB or more of its own |

### The smallest rope

Two components on one entity: the `Rope`, and an `Instances` to draw it with.

In outline (not from an example):

```rust
use bevy_ps2::{Color, Instances, Mesh, Mesh3d, Meshes, Rope};

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    // What one segment looks like: a thin box, one unit tall along y.
    let link = meshes.add(Mesh::cuboid(Vec3::new(0.06, 1.0, 0.06)));
    commands.spawn((
        Rope::default(),                                          // 3 m, 12 segments, hangs from here
        Instances::new(Mesh3d::new(link, Color(200, 170, 110)), 12), // room for 12 copies
        Transform::from_xyz(0.0, 4.0, 0.0),                       // "here"
    ));
}
```

Line by line:

- **`Rope::default()`** is three metres of rope in twelve segments, held at its first
  point by the entity it is on and free at the other end. So it hangs from
  (0, 4, 0), the entity's `Transform`.
- **`Instances::new(mesh, 12)`** is the engine's "one mesh at many places"
  ([Many copies](models/billboards-and-copies.md#many-copies-of-one-mesh)). When a rope's entity has one, the engine
  puts one copy along each segment every frame the rope moves: its middle at the
  segment's middle, its y axis along the segment, stretched along y to the segment's
  length. That is why the mesh is **one unit tall**: stretched by a segment's 0.25 m
  it reaches exactly from point to point. The `12` is how many copies there is room
  for; a rope with more segments than that is drawn only so far.
- **No system.** There is nothing to call each frame. The first `Rope` a game makes
  puts the rope's job on the engine's list
  ([jobs](inside/program-size.md#2-the-fix-features-become-jobs)); a game that never
  makes one has none of the code.

The example's version of this is the rope under the trolley
(`examples/rope/src/lib.rs`, in `setup`):

From `examples/rope/src/lib.rs`:

```rust
    // One mesh for every rope: a little longer than a unit, so that the copies
    // overlap where the rope bends.
    let link = meshes.add(Mesh::cuboid(Vec3::new(0.09, 1.1, 0.09)));
    commands.insert_resource(Link(link));
    let drawn = |color: Color, segments: usize| Instances::new(Mesh3d::new(link, color), segments);
```

From `examples/rope/src/lib.rs`:

```rust
        .with_child((
            Which::Hook,
            Rope {
                length: 3.2,
                segments: 16,
                collide: RopeCollide::LEVEL,
                ..Rope::default()
            },
            drawn(Color(215, 180, 120), 16),
            Transform::from_xyz(0.0, -0.15, 0.0),
        ));
```

`Which` is the example's own label for its four ropes; `Link` keeps the mesh for the
rope that arrives later from the level. The fields are all public with sensible
defaults, so `Rope { length: 3.2, segments: 16, collide: RopeCollide::LEVEL, ..Rope::default() }`
names only what differs.

### What the engine does each frame

After the game's `Update` systems, and after every other engine job that moves things
(animations, tweens, characters, foot placement), each rope that is awake is moved one
step:

```text
1. pins      where is each held end now? (the entity's place this frame)
2. move      every free point: new = now + (now − before) · keep + gravity · step²
3. level     (collide: LEVEL) a point that moved into the level stops where it first touched it
4. segments  each pair of neighbours is moved towards or away from each other until
             they are a segment's length apart; all of them, `iterations` times
5. level     (collide: LEVEL) what the segments pulled into the level slides back out along it
6. draw      (Instances on the entity) one copy laid along each segment
```

A rope never comes to rest standing on its own points. The segments keep their length, so
two of them could hold a point up between its neighbours like two poles (`/\`), and a
rope that fell in one upright plane would sleep so. A point that stands like that and
hardly moves is given 0.4 m/s to the side, and falls over.

A point keeps no speed of its own: its speed is the difference between where it is and
where it was a frame ago (Verlet's method,
[the catalog's page](optimise/physics.md#ragdoll-rope-and-cloth-from-particles-and-sticks)
has the picture). That is why step 4 can simply *move* points: the next frame reads
the move as speed.

The points live in a second component, `RopePoints`, which the engine adds beside the
`Rope` and the game may read. They are places **in the world**, whatever the entity's
own `Transform` is.

A system in `Update` reads the points of the frame before. To read this frame's (to
hang something of the game's own on a rope, say), put the system in `PostUpdate` after
the engine's jobs, by their public name ([`Ps2Systems`](reference.md#ps2systems)); the
rope's is the last of them:

In outline (not from an example):

```rust
app.add_systems(
    PostUpdate,
    hang_lamp.after(Ps2Systems::Jobs).before(TransformSystems::Propagate),
);

fn hang_lamp(ropes: Query<&RopePoints>, mut lamp: Single<&mut Transform, With<Lamp>>) {
    if let Some(end) = ropes.iter().next().and_then(|rope| rope.points().last()) {
        lamp.translation = Vec3::from(*end);
    }
}
```

Because ropes run after everything else that moves, a rope tied to a trolley, a hand
or a crane is exactly where that thing is in the same frame: in the example the first
point of the trolley's rope is never even a tenth of a millimetre off the trolley
(check 5).

### What holds the ends: pins

`Rope::start` holds the first point and `Rope::end` the last. Each is a `RopePin`:

| Pin | The end is held |
|---|---|
| `RopePin::Free` | by nothing: it hangs or falls |
| `RopePin::Here` | at the rope's own entity, wherever that (and its parents) is this frame |
| `RopePin::Point(Vec3)` | at a point of the world |
| `RopePin::Entity(entity, offset)` | at another entity: the point `offset` in that entity's own space |

Three constructors cover the usual cases, and `..Rope::default()` the rest:

| | `start` | `end` |
|---|---|---|
| `Rope::hanging(length)` (and `Rope::default()`, 3 m) | `Here` | `Free` |
| `Rope::between(start, end, length)` | as given | as given |
| `Rope::loose(length, lay)` | `Free` | `Free` |

#### A cable between two posts

From `examples/rope/src/lib.rs`:

```rust
    // The cable: from a point of the world to a place on an entity (the second
    // post's top: three metres above its origin).
    let post = commands
        .spawn(Transform::from_xyz(POST_B.x, 0.0, POST_B.z))
        .id();
    commands.spawn((
        Which::Cable,
        Rope::between(
            RopePin::Point(POST_A),
            RopePin::Entity(post, Vec3::Y * POST_B.y),
            CABLE,
        )
        .with_segments(16),
        drawn(Color(70, 70, 80), 16),
        Transform::IDENTITY,
    ));
```

The posts' tops are 4 m apart and `CABLE` is 4.6 m, so the cable sags: its lowest
point comes to rest 1.05 m below the tops. A rope between two pins is first laid out
in a straight line from one to the other and then falls into its curve.

The two pins are of two kinds only to show both. `Point` is right for something that
never moves; `Entity` follows the entity, so the same line of code ties a rope to a
door, a boat or a character's hand bone (a bone is an entity:
[`Scenes::entity_named`](reference.md#scenes)).

#### A rope on something that moves

The rope under the trolley is a **child** of the trolley with the default pin,
`Here`. The system that moves the trolley knows nothing of ropes:

From `examples/rope/src/lib.rs`:

```rust
/// Moves the trolley along its rail. Nothing here knows of the rope: it is a child of
/// the trolley, pinned to itself.
fn drive(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut trolleys: Query<&mut Transform, With<Trolley>>,
) {
    let push = stick(&gamepads).clamp(-1.0, 1.0);
    for mut at in &mut trolleys {
        if push != 0.0 {
            let x = at.translation.x + push * SPEED * time.delta_secs();
            at.translation.x = x.clamp(RAIL.0, RAIL.1);
        }
    }
}
```

The trolley starts and stops at once at 3 m/s and the rope's end swings 2.9 m out
behind it. `RopePin::Entity(trolley, Vec3::new(0.0, -0.15, 0.0))` on a rope that is
*not* a child does the same; a child is less to write and is despawned with its
parent.

#### Letting go and pinning again

Every field of a `Rope` may be changed at any time. Letting go is one field:

From `examples/rope/src/lib.rs`:

```rust
/// ✕ lets the hook rope go, or pins it again. Letting go is one field; pinning again
/// also forgets where the points lie, so that the rope is laid out afresh under the
/// trolley rather than pulled there across the floor.
fn let_go(gamepads: Query<&Gamepad>, mut ropes: Query<(&Which, &mut Rope, &mut RopePoints)>) {
    if !gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::South))
    {
        return;
    }
    for (which, mut rope, mut points) in &mut ropes {
        if *which != Which::Hook {
            continue;
        }
        if rope.start == RopePin::Free {
            rope.start = RopePin::Here;
            points.reset();
        } else {
            rope.start = RopePin::Free;
        }
    }
}
```

- A point that is let go leaves with the speed its pin had: let the rope go while the
  trolley runs and it flies on.
- Pinning again puts the first point on the pin *at once*, however far away the rope
  lies. Without `points.reset()` the rest of the rope is then dragged there over the
  next frames, stretched; with it, the rope is laid out afresh from its pins, at
  rest. Use `reset` for "a new rope appears here" and leave it out for "the rope is
  caught where it is" (pin an end that is already near the pin).

In the example's run the rope is let go at frame 330, lies on the floor with all 17
points by frame 560 (check 10), is pinned again there and hangs straight down again
(check 11).

A note on check 10, "let go, the hook rope fell, came to rest and lies flat on the
floor". While the example was being written this check counted points: it passed
when exactly 17 points touched the level and the rope's *first* point was under
20 cm. It now asks for more, and nothing less: the rope is asleep, **no** point is
off the level, and its *highest* point is under 20 cm.

- **Every point on the level**, as before. "Exactly 17" and "none of them off" are
  the same statement for the trolley's rope of 17 points; the new form is no longer
  tied to that count.
- **The highest point of the whole rope under 20 cm**, where the old form looked only
  at the first point. A rope with a loop standing up in its middle passed the old
  form and fails this one. The kinks that the [Try changing](#try-changing) rows
  report (40 cm with 8 segments, 21 cm with 16 iterations) fail it.

So every run that passes the check now would have passed it then, and not the other
way round. The run prints "0 points off the floor, the highest 0.041 up".

### Lying on the level

With `collide: RopeCollide::LEVEL` (or `.colliding()`, which sets it) the level stops
the rope's points. (It is a value of its own and not `true`, so that the code which
asks the level is in a game only if the game names it: see
[What it costs](#what-it-costs).) Each point
is a small ball of `radius` (4 cm unless you say otherwise) swept through the level's
[`Collision`](collision.md) from where it was to where it is going, the same question
a character's walk asks. Which level? The one a character on the same entity would
walk on: the level in play, or the only one loaded, or the one a
[`WalkOn`](reference.md#walkon) on the rope's entity names.

From `examples/rope/src/lib.rs`:

```rust
    // The loose rope, and its twin: the same rope at the same place, not drawn.
    let loose = Rope::loose(4.0, Vec3::X).with_segments(20).colliding();
    commands.spawn((
        Which::Loose,
        loose,
        drawn(Color(200, 90, 70), 20),
        Transform::from_translation(LOOSE_FROM),
    ));
    commands.spawn((Which::Twin, loose, Transform::from_translation(LOOSE_FROM)));
```

`Rope::loose(4.0, Vec3::X)` is held by nothing and is first laid out from its
entity's place along +x: four metres of rope in the air above the crate. It falls,
folds over the crate and comes to rest with 16 of its 21 points on the crate and the
floor. The checks watch every point every frame: none goes below the floor (check 12)
and none is ever inside the crate (check 13).

Collision is **off by default** because it is the dear part (see
[What it costs](#what-it-costs)): a bell rope or a cable that can reach nothing should
not pay for it.

A rope at rest **sleeps**. When no point has moved more than 12 mm for a second and a
half, the engine stops stepping it: no square roots, no questions to the level (check
16: ten frames with every rope asleep ask the level nothing). It wakes by itself when
a pin moves, when any field of its `Rope` changes, or when the game pushes it;
`RopePoints::resting()` says whether it sleeps. A rope whose level changed under it
(a door opened, the level was swapped) does not notice: call `points.wake()`.

The twin is there for the checks: two ropes with the same parameters at the same
place are the same bit for bit in every frame (check 15), which is what "the same
every run" means for a recorded demo or a replay.

### Reading and pushing the points

`RopePoints` is the rope as it is now.

| Read | |
|---|---|
| `points()`, `point(i)`, `start()`, `end()`, `len()` | The points, from the first to the last |
| `segment(i)` | The `Transform` that lays a unit-tall mesh along segment `i` (what the engine gives `Instances`) |
| `length()`, `stretch()` | How long it is now; how much too long its longest segment is |
| `nearest(place)` | The point nearest to a place, and how far: for a hand that takes hold |
| `touching(i)`, `touches()` | Which points lie on the level |
| `resting()`, `speed()` | Asleep or not; the fastest point, metres a second |

| Change | |
|---|---|
| `push(i, velocity)`, `push_all(velocity)` | Adds speed to a point, or to all of them |
| `set_point(i, place)` | Puts a point somewhere, with no speed |
| `wake()`, `reset()` | Wakes it; forgets the points so that it is laid out afresh |

The example pushes in two places. The bell rope would hang still, so it is pushed
once, as soon as it has points (a rope has none until its first frame):

From `examples/rope/src/lib.rs`:

```rust
fn breeze(mut pushed: Local<bool>, mut ropes: Query<(&Which, &mut RopePoints)>) {
    for (which, mut points) in &mut ropes {
        if *which == Which::Bell && !*pushed && !points.is_empty() {
            *pushed = true;
            let end = points.len() - 1;
            points.push(end, Vec3::new(3.0, 0.0, 1.0));
        }
    }
}
```

Its end goes off at 3 m/s, the rope sways for some seconds and sleeps (check 2).
And ○ is a gust on three ropes at once:

From `examples/rope/src/lib.rs`:

```rust
        if matches!(which, Which::Bell | Which::Cable | Which::Hook) {
            log.woken += points.resting() as u32;
            points.push_all(Vec3::new(1.5, 0.0, -0.8));
            log.woken -= points.resting() as u32;
        }
```

A push wakes a sleeping rope (check 17). A pinned point takes no push: it stays on
its pin.

A system in `Update` reads the points as the **last** frame left them, since ropes
move after `Update`. For the HUD and for game logic that is what you want. For a
thing that must sit exactly on the rope while it swings fast, see the lantern below.

### Bigger uses

These are sketches on the same API. They are not part of the example and were not run.

**A lantern on the end of a rope.** The rope does not carry weights; hang the thing on
the rope's end instead:

In outline (not from an example):

```rust
fn lantern(ropes: Query<&RopePoints, With<LanternRope>>, mut lanterns: Query<&mut Transform, With<Lantern>>) {
    if let (Ok(points), Ok(mut at)) = (ropes.single(), lanterns.single_mut()) {
        at.translation = points.end();
    }
}
```

In `Update` this is one frame behind the rope: at a swing of 3 m/s, 6 cm at 50 frames
a second. Make the lantern's mesh overlap the rope's end by that much.

**A crane that reels in.** `length` may change while the rope hangs. Change it a
little each frame:

In outline (not from an example):

```rust
fn reel(time: Res<Time>, pads: Query<&Gamepad>, mut ropes: Query<&mut Rope, With<CraneRope>>) {
    let Some(pad) = pads.iter().next() else { return };
    for mut rope in &mut ropes {
        let pull = pad.right_stick().y;                       // up: shorter
        rope.length = (rope.length - pull * 1.5 * time.delta_secs()).clamp(0.5, 8.0);
    }
}
```

(Write to it only when it changes: a `Rope` that is written every frame with a new
value never sleeps.) All at once is a mistake: see [Common mistakes](#common-mistakes).

**Swinging on a rope** is the game's own mechanic, made of three calls: find the point
the hand is nearest to (`points.nearest(hand)`), put the character there each frame
(`transform.translation = points.point(i)`), and let the stick push that point
(`points.push(i, direction * 6.0 * seconds)`). Letting go is the character's own
jump, started with the point's speed. The engine has no opinion on any of it.

**A chain** is a rope drawn with a link mesh and a larger `radius`; **a bridge** is two
ropes between the same two pairs of posts, with planks placed by the game at
`points.segment(i)`.

### Try changing

Each row is one change to `examples/rope/src/lib.rs`, tried on a PC with
`./x pc rope --test`; the numbers are from the lines that run prints. A check that
fails after a change is not a bug: it is the example noticing the change.

Unchanged, the run prints this, and it is what the rows are compared with: the
trolley's rope asleep at 3.257 m of 3.2 (1.8 per cent long), at its worst moment 6.0
per cent long, its end swung 2.89 m out, still moving at 1.20 m/s when let go at frame
330; the cable sagging 1.052 m; the bell rope asleep at frame 409; the loose rope
asleep with 16 points on the level; every rope asleep at frame 677; 18 checks passed.

**The rope under the trolley** (`Which::Hook`, in `setup`):

| Change | What you see | What the run prints |
|---|---|---|
| `segments: 16` → `4` | Four stiff rods with three joints: it swings like a folding ruler | Exact length (0.2 per cent at worst); all 18 pass. It is also the cheapest: 4 × 8 square roots a frame instead of 16 × 8 |
| `segments: 16` → `8` | Still smooth enough from this far; let go, it comes to rest with one kink standing 40 cm off the floor | 0.4 per cent long asleep; "1 points off the floor, the highest 0.402 up"; check 10 fails |
| `segments: 16` → `24` | A smoother curve, and a little springy | 4.2 per cent long asleep (3.336 m), 12.9 at worst; checks 7, 8 and 11 fail |
| `segments: 16` → `31`, and the `16` in `drawn(.., 16)` → `31` | Rubber: it hangs 22 cm lower than it should and stretches visibly behind the trolley. Let go, it lies with one point 13 cm off the floor | 7.0 per cent long asleep (3.424 m), 21.2 at worst; "1 points off the floor, the highest 0.135 up"; checks 7, 8, 10, 11 and 16 fail |
| `segments: 16` → `31` only | The same rope, of which only the upper half is drawn: the `Instances` has room for 16 copies and the rope has 31 segments | The same numbers and the same five checks fail; none sees what is not drawn (they read the points, not the picture) |
| `segments: 31` and `iterations: 16` | The long rope behaves better. Let go, it lies with one point 11 cm off the floor | 3.5 per cent long asleep, 11.1 at worst: twice the iterations, half the stretch; "1 points off the floor, the highest 0.113 up". Checks 7, 8, 10 and 11 fail (the limits of 7, 8 and 11 are for 16 segments) |
| add `iterations: 1,` | A rubber band; it never stops bouncing | 32.7 per cent long at worst; still awake at the gust; 5 checks fail |
| add `iterations: 2,` | Springy | 7.2 per cent long asleep, 21.7 at worst; 4 checks fail |
| add `iterations: 4,` | Slightly springy | 3.6 per cent asleep, 11.4 at worst; checks 7, 8 and 11 fail |
| add `iterations: 6,` | Hard to tell from 8 by eye. Let go, it lies with one point 15 cm off the floor | 2.4 per cent asleep, 7.9 at worst; "1 points off the floor, the highest 0.148 up"; check 10 fails |
| add `iterations: 12,` | Tauter; lies flat when let go | 1.2 per cent asleep, 3.9 at worst; all 18 pass |
| add `iterations: 16,` | Tauter still. Let go, it happens to rest with a kink 21 cm off the floor | 0.9 per cent asleep, 2.9 at worst; "1 points off the floor, the highest 0.206 up"; check 10 fails |
| add `iterations: 32,` | No visible difference from 16 | 0.4 per cent asleep, 1.3 at worst; all 18 pass. Four times the square roots of the default |
| add `damping: 0.0,` | It goes on swinging as hard as the trolley set it: wider, and it does not calm down | Swung 3.23 m; still at 3.25 m/s when let go (1.20 unchanged); 10 per cent long at worst, so check 7 fails |
| add `damping: 5.0,` | It moves as if under water: a short swing that dies at once; let go, it sinks slowly | Swung 2.62 m; 0.17 m/s when let go; not at rest on the floor by frame 560, so check 10 fails |
| add `gravity: Vec3::new(0.0, -1.6, 0.0),` | The Moon: slow, wide swings; let go, it drifts down | 0.3 per cent long asleep (less pull, less stretch); not at rest by frame 560, check 10 fails |
| add `gravity: Vec3::new(4.0, -9.8, 0.0),` | A steady wind from the left: it hangs at an angle, its end 1.3 m to the right of the trolley | Its end at x 6.22 (the trolley is at 4.90); still swinging at the gust; checks 11, 16 and 17 fail |
| add `start: RopePin::Free,` | Nothing holds it from the first frame: it drops, falls over and lies on the floor under the trolley. ✕ then pins it | "17 points on the level" before the gust (the recording's second ✕ let it go again); checks 6 and 11 fail |
| add `stiffness: 0.2,` | A bungee cord: it stretches to nearly half as long again and keeps bobbing | 39 per cent long at worst (one segment 63); let go, it rests with one point 22 cm off the floor; awake at the gust; checks 7, 9, 10, 11, 16 and 17 fail |
| `collide: RopeCollide::LEVEL` → `RopeCollide::OFF` | No difference until ✕: then it falls through the floor and is gone | "dropped: never came to rest"; check 10 fails |
| `length: 3.2` → `6.0` | Longer than the trolley is high (5.15 m): its tail lies on the floor and is dragged along when the trolley moves | "3 points on the level" before the gust, and still awake then; checks 11, 16 and 17 fail |
| `length: 3.2` → `1.5` | A short rope that is oddly springy | 3.8 per cent long asleep, 14.6 at worst: its 16 segments are only 9 cm each, and gravity moves a point 4 mm a frame whatever the segment's length. Short ropes want fewer segments. Checks 7 and 8 fail |
| add `lay: Vec3::X,` | No difference at first (it was laid out before you could see). Let go, it rests with one point 24 cm off the floor. After the second ✕ it is laid out sideways from the trolley and swings down | "1 points off the floor, the highest 0.236 up"; still awake at the gust; checks 10, 11, 16 and 17 fail |

**The cable** (`CABLE`, and `Rope::between` in `setup`):

| Change | What you see | What the run prints |
|---|---|---|
| `CABLE` `4.6` → `6.0` | A deep curve, 2 m down: it nearly reaches the floor | sag 2.037; check 4 fails (it expects about a metre) |
| `CABLE` `4.6` → `4.0` (exactly the gap) | Nearly straight, but not quite: its own weight stretches it | sag 0.451; 4.131 m long, 3.3 per cent too long; checks 4 and 8 fail |
| `CABLE` `4.6` → `3.6` (shorter than the gap) | A taut line. Both ends stay on their pins, so the rope is stretched over the gap | 4.013 m long, 11.5 per cent too long (`stretch()` is how a game sees a rope pulled too far); checks 4, 7 and 8 fail |
| `.with_segments(16)` → `.with_segments(3)` | Three straight pieces in a V with a flat bottom | sag 0.913; exact length; all 18 pass |
| `RopePin::Entity(post, ..)` → `RopePin::Free` | The cable drops from the left post and hangs down it, through the floor (`collide` is off for the cable) | Its end at y −1.66; checks 3 and 4 fail |

**The loose rope** (`let loose = ...`):

| Change | What you see | What the run prints |
|---|---|---|
| remove `.colliding()` | It falls through the crate and the floor and never stops | Its end at y −144 at the gust; never asleep; checks 13, 14, 16 and 18 fail |
| `.with_segments(20)` → `.with_segments(6)` | Six rods of 67 cm propped over a crate 1.2 m wide: they cut through its corners, because the level is asked about the points only | "5 points on the level"; check 14 fails |
| add `let loose = Rope { friction: 0.0, ..loose };` | It slips as it lands and comes to rest a little askew | Its end at (−0.70, 0.04, 2.70) instead of (−0.50, 0.04, 2.60); 1.1 per cent long asleep instead of 2.7 (it slips over the edges instead of being held stretched across them); all 18 pass |
| add `let loose = Rope { radius: 0.2, ..loose };` | It lies 20 cm off the crate and the floor, as a thick hawser would if its mesh were that thick | Its end at y 0.20; its worst segment was 9 per cent long instead of 33; all 18 pass |
| `Vec3::X` → `Vec3::Z` in `Rope::loose` | Laid out towards the camera instead of across the crate: it hangs over the crate's near side and over the front edge of the floor | Its end at y −1.76 (below the floor's level, past its edge at z 5); checks 12 and 14 fail |

The rows for **the bell rope** are edits to its Blender properties:
[under the properties](#try-changing-1).

**The point that rests off the floor.** In eight of the rows above the let-go rope
comes to rest with exactly one point in the air, between 11 and 40 cm up, and check 10
fails: it wants every point on the level. The rope has come down folded, and where two
points that lie on the floor are closer together than the rope between them is long,
the segments hold the point between them up like the ridge of a tent. Nothing presses
it down but gravity, 4 mm a frame, and the segments are put right several times a
frame. Points collide, segments do not, and a rope does not collide with itself, so
nothing else flattens it. Which settings end this way is chance of the fall (8 and 12
iterations lie flat, 6 and 16 do not), not a rule. A game that needs a dropped rope
flat can push the point (`points.push(i, ..)`) or lay the rope out (`points.reset()`).

What the rows add up to:

- **Stretch is set by segments × iterations.** Gravity moves every point about 4 mm a
  frame; each iteration hands the error on by one segment. With 16 segments, 8
  iterations keep it under 2 per cent at rest; 24 or more want 16.
- **Short segments stretch more**, as a share of their length. A rope of 1.5 m is
  better with 6 segments than with 16.
- **`damping` is how soon it calms down**, not how it hangs.
- **`collide` only matters when the rope can reach something.**

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| The rope falls through the floor | `collide` is off unless you turn it on | `.colliding()` or `collide: RopeCollide::LEVEL`; and the level needs collision (`ColliderMarker` objects or a `COL_` collection, [Collision](collision.md)) |
| Nothing is drawn | The rope's entity has no `Instances` | Add one, with a mesh one unit tall along y |
| Only the first part of the rope is drawn | The `Instances` has room for fewer copies than the rope has segments | `Instances::new(mesh, segments)`, or `Rope::MAX_SEGMENTS` |
| Each piece is far too long or too short | The mesh is not one unit tall along y: the engine stretches it by the segment's length | `Mesh::cuboid(Vec3::new(thickness, 1.0, thickness))` |
| The rope is as stretchy as rubber | Too many segments for the iterations: 31 segments at 8 iterations rest 7 per cent too long | More `iterations`, or fewer `segments` |
| The rope leaps when I change its `length` | Where the segments put a point is also its speed next frame: a metre at once is 50 m/s | Change `length` a little each frame |
| The rope is dragged across the level when I pin it again | The pin took the first point at once and the rest follows | `points.reset()` when pinning far from where it lies |
| The rope cuts through the corner of a crate, or hangs through a thin rail | The level is asked about the points, not the segments between them | Shorter segments than the thing is wide; a larger `radius` |
| A thing I put on `points.end()` trails behind | `Update` reads last frame's points | See the lantern in [Bigger uses](#bigger-uses) |
| The `Rope` property in Blender does nothing | The game did not register it | `app.property::<Rope>("Rope")` |
| The rope stands on end above its pin and stays there | It was laid out (or thrown) straight up with nothing to tip it | `lay` any other way, or push a point |
| The rope lies on the wrong level, or on none | Several levels with collision are loaded | `WalkOn(level)` on the rope's entity |
| The rope never sleeps | Something changes it every frame: a pin that moves, a field written with a new value, a push | Nothing, if that is meant; else stop writing |

### Used in

Every example in which `Rope`, `RopePin` or `RopePoints` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`rope`](#the-rope-example) | `Rope` at `examples/rope/src/lib.rs` line 185; `RopePin` at line 224; `RopePoints` at line 324 | A cable, a rope under a trolley, a loose rope, and a breeze |

### What it costs

Measured with `examples/rope` and with the two programs the size guard watches.

**A game without a rope pays nothing.** `hello`, `quads` and `rally` are byte for
byte the size they were before ropes existed, on the console and on the web. The job
that moves ropes is enlisted when the first `Rope` is added, so without one it is not
in the program.

**The first rope adds 34 to 37 KiB to a console program; the first rope that the
level stops, 46 to 60.** One line added to another example,
`commands.spawn(Rope::default());` or the same with `.colliding()`, built for release
and compared with the unchanged program by `python3 tools/size-by-crate.py`
([how](inside/program-size.md#8-looking-at-a-programs-size-yourself)):

| Program, and what it already has | A rope | A rope with `.colliding()` |
|---|---|---|
| `quads`: 2D, no level, no other job | +37.3 KiB | +60.2 KiB |
| `rally`: a 3D level, drives on it by rays | +34.4 KiB | +59.9 KiB |
| `extras`: uses `Instances` | +34.5 KiB | +57.7 KiB |
| `walker`: a character that walks on a level (asks it with `sweep_capsule`) | +34.4 KiB | +46.2 KiB |

(Measured before the level's triangles were gathered once a frame for the whole rope,
which made `examples/ragdoll`, with the same code, 11 KiB larger: add about that to the
right-hand column.)

On the web the plain rope adds 35,018 bytes to `quads` and 31,963 to `rally`. A second
rope adds no code anywhere.

Where the 37.3 KiB in `quads` are, by function:

| Bytes | What | Whose |
|---|---|---|
| 5,976 | `RopePoints::step`: the points moved, the segments pulled to length, sleep | The rope's own |
| about 3,400 | `draw`: one copy laid along each segment | The rope's own (it is there even without an `Instances`: the job cannot know before it runs) |
| 2,720 | `place_of`: where an entity is from its `Transform` and its parents' | The rope's own |
| about 7,300 | The rest of the job: the list of ropes, each rope's pins, components looked up by entity | The rope's own, mostly Bevy's lookups compiled for the rope's types |
| 5,904 | Adding a `RopePoints` beside each `Rope` (Bevy's code to insert a component, compiled once per component type) | Bevy's price per component type |
| 4,160 | `commands.spawn(Rope::default())` itself: Bevy's code to spawn that bundle | The game's line; every bundle a game spawns costs this |
| 3,108 | The query "every entity with a `Rope`" | Bevy's price per query |
| about 2,400 | Copying and describing `Rope` and `RopePoints` as components | Bevy's price per component type |
| about 3,700 | Putting the job on the list (the first job in `quads`) | Shared: a game with any other job-driven feature has most of it already, which is why the other three programs grow 3 KiB less |
| about 2,000 | Constants and tables | |

What the level adds (`.colliding()`), in `quads`, 22.9 KiB:

| Bytes | What | Whose |
|---|---|---|
| 11,284 | `Collision::sweep`: a ball moved through the level's triangles | Shared with every character controller, camera and `sweep_ball` of the game's own: `walker` has it already and pays 11.8 KiB in all |
| 3,728 | The parts of `step` that stop points at the level and let them slide and grip | The rope's own |
| 3,024 | `reach`: slide along up to three surfaces | The rope's own |
| 2,844 | Finding the level for a rope and stepping it there | The rope's own |
| 1,576 | Laying a new rope out along the floor instead of into it | The rope's own |
| about 1,300 | Lookups by entity for that | Bevy's |

**It was 62 to 80 KiB before it was measured this way**, with the level's code in
every game that had a rope. What was changed, and what each change gave in `quads`:

| Change | `quads` with one rope |
|---|---|
| As first written: one job with a `SystemState` of two queries and two resources; `collide: bool`; `Option<&mut Instances>` in the query | +79.5 KiB |
| The `Instances` no longer named in a query (a query makes its components known to the world, with their hooks, and the hook of `Instances` brought all the code that draws copies into a game that has none); the level reached only through `RopeCollide::LEVEL` | +52.6 KiB |
| No `SystemState` and no query but one: everything else looked up by entity (`world.get`) | +37.3 KiB |

The same four programs before: `quads` +79.5, `rally` +74.6, `extras` +65.0, `walker`
+61.7 KiB, colliding or not. The example runs to the same number
(`points 0x22dffc5a`) before and after: nothing a rope does changed.

What was looked at and left:

- **The 5,904 bytes that add `RopePoints`.** Keeping the points inside `Rope` would
  save them and make `Rope` 1.8 KB that a game copies about when it writes
  `Rope { .. }`; and `Changed<RopePoints>` would stop meaning "it moved".
- **`draw` in a game that draws no rope.** The job finds out at run time whether a
  rope has an `Instances`; nothing a game writes says so when the program is linked.

**Memory: 1,824 bytes a rope**, whatever its `segments`: 96 for `Rope` and 1,728 for
`RopePoints` (32 points now, 32 before, 32 anchors for the sleep test, and a few
counters). Nothing is allocated when a rope is added or while it moves (the job keeps
one list of the ropes' entities, which grows to their number once). A rope the level
stops is stepped in a copy of its points while it is awake, because the world hands
out the level and the points one at a time: 1.7 KB copied out and back a frame. The
triangles near it are kept on the stack for that step (9 KB of room). The rope's
`Instances` is the game's: 16 copies are 16 transforms. The whole example links to
2,039 KiB of the console's RAM.

**Time: one step a rope a frame.** On a console, a frame's work in `examples/rope` with
some ropes awake, less the work with every rope asleep (4 050 µs; a PAL frame has
20 000). Drawing the copies of a rope that moves is in it:

| Awake | A frame |
|---|---|
| The trolley's rope (16 segments, `collide` on), hanging in the air | 0.6 ms |
| The same, let go and lying on the floor before it sleeps | 0.9 ms |
| All five: the bell's, the cable, the trolley's, and the loose one and its twin (20 segments each) falling over the crate | 3.4 ms at the most |

Before the level's triangles were gathered once a frame for the whole rope (below), those
were 0.7, 1.4 and 4.8 ms.

On a PC (one step, release build; the two with `collide` were measured before that change
and take less now):

| Rope | A step | The level is asked |
|---|---|---|
| Asleep | Nothing but reading its pins | Never (check 16) |
| 12 segments, 8 iterations, swinging | 2.1 µs | Never |
| 16 segments, 8 iterations, swinging | 2.2 µs | Never |
| 31 segments, 16 iterations, swinging | 12.0 µs | Never |
| 16 segments, `collide` on, swinging in the air | 5.2 µs | Once |
| 16 segments, `collide` on, falling and lying on a floor | 8.1 µs | Once |

What the work is made of:

- **`segments × iterations` square roots**: 96 for the default rope, 128 for the
  trolley's, 496 for the longest at 16 iterations. This is the knob that matters.
- **With `collide`, the level round the rope, every frame it is awake**: the triangles
  in the lookup cells under the whole rope are gone through once (one question in
  `CollisionStats`), those that reach into the box round it are kept, and every point's
  move is swept through them, about twice. With more than 64 of them near the rope, each
  sweep asks the level itself, which is far dearer. Turn `collide` on only for ropes
  that can touch something.
- **Drawing**: one transform a segment written into the `Instances`, then what
  [`Instances`](reference.md#instances) cost to draw. The link mesh in the example is a box of
  12 triangles, so the trolley's rope is 192 triangles.

**Sleep is what makes many ropes affordable.** A rope whose points have not moved
12 mm for a second and a half stops stepping. In the example every rope is asleep by
frame 677 and stays so until the gust. A rope on something that never stops (a
trolley that always moves) never sleeps.

### Limits

- **31 segments** a rope (32 points): the points are in the component itself, so
  nothing is allocated, ever. A longer rope has longer segments, or is two ropes: the
  second's `start` written each frame as `RopePin::Point(first.end())`.
- **Points collide, segments do not**, and only with the level: not with
  [`Collider`](reference.md#collider)s, characters or other ropes, and not with
  itself. A rope lying in a heap passes through itself.
- **Pins are one-way.** The rope follows what holds it and never pulls back: a
  crate on a rope is moved by the game, not by the rope.
- **No weights.** Every point weighs the same; a heavy hook on the end does not pull
  the rope straighter.
- **It stretches a little.** At rest, one or two per cent with the defaults; more
  with many segments and few iterations (the table above has the numbers).
- **The same on every run of one build**, bit for bit. Not promised between
  platforms: the console's floats differ from a PC's in the last bits, and a rope is
  sensitive to them. The example prints a number made of every point
  (`points 0x…`) to compare two runs.
- **Frame rate.** A rope is moved one step a frame, so at 60 frames a second (NTSC) it
  gets more iterations a second than at 50 (PAL) and is a little stiffer. Scripts
  that count frames (as the example's does) see slightly different ropes on the two.
- **Run on a PAL console** (18 of 18 checks); not on an NTSC one, and nobody has yet
  steered the trolley there by hand: `console-todo/rope.md`.

## The `Rope`, `RopeSegments`, `RopeRadius` and `RopeCollide` properties

### What it does

`Rope` on an object of a level makes it a rope that hangs from there. The other three
say how fine it is, how thick, and whether the level stops it. The bell rope on the left
of the example is made this way: none of its code spawns it.

### Where to put it in Blender

On an **empty** where the rope is to hang (Shift A → Empty → Plain Axes): Object
Properties (the orange square) → Custom Properties → New. The rope is made in the world
from the object's place; its turn and scale do not count, since a rope's points are
places in the world.

### Value and default

| Property | Value | Default | What it sets |
|---|---|---|---|
| `Rope` | a number: metres | 3 when it is on without a number, zero or less | `length`. The object holds the first point (`start: RopePin::Here`), the other end is free |
| `RopeSegments` | a whole number | 12 | `segments`, held between 1 and 31 |
| `RopeRadius` | a number: metres | 0.04 | `radius`: how far its points stay off the level. Below 0 counts as 0 |
| `RopeCollide` | on or off | off | On is `collide: RopeCollide::LEVEL` |

### What it becomes in the game

A [`Rope`](reference.md#rope) on the object's entity, once the game has registered it:

From `examples/rope/src/lib.rs`:

```rust
        // An object of the level with the custom property `Rope` gets a `Rope`.
        .property::<Rope>("Rope")
```

It has nothing to be drawn with, since a property cannot name a mesh. The game gives it
that:

From `examples/rope/src/lib.rs`:

```rust
fn dress(
    mut commands: Commands,
    link: Res<Link>,
    mut log: ResMut<Log>,
    made: Query<(Entity, &Rope), Without<Which>>,
) {
    for (entity, rope) in &made {
        // ...
        commands.entity(entity).insert((
            Which::Bell,
            Instances::new(
                Mesh3d::new(link.0, Color(225, 215, 190)),
                Rope::MAX_SEGMENTS,
            ),
        ));
    }
}
```

`Without<Which>` finds it: every rope the code made has the example's label, and the one
from the level has none yet. Room for `Rope::MAX_SEGMENTS` (31) copies means whatever
`RopeSegments` the level asks for is drawn in full. In your own game the query would be
`Query<Entity, (With<Rope>, Without<Instances>)>`.

### Example

`examples/rope/make-assets.py` writes the empty as Blender's export would, without
Blender:

From `examples/rope/make-assets.py`:

```python
    nodes.append(
        {
            "name": "Bell rope",
            "translation": [-5.5, 4.8, 0.0],
            "extras": {"Rope": 3.5, "RopeSegments": 14, "RopeRadius": 0.05},
        }
    )
```

### The same from code

The fields have the properties' names without `Rope`. This is the rope under the trolley:

From `examples/rope/src/lib.rs`:

```rust
            Rope {
                length: 3.2,
                segments: 16,
                collide: RopeCollide::LEVEL,
                ..Rope::default()
            },
```

### What the converter and the loader do

`properties_of` in `tools/gltf2scene.py` writes the four into the scene file as they
are. When the object is spawned, `Rope::from_property` in `crates/bevy_ps2/src/rope.rs`
reads them:

From `crates/bevy_ps2/src/rope.rs`:

```rust
        let mut rope = Rope::default();
        if let Some(length) = value.number().filter(|&length| length > 0.0) {
            rope.length = length;
        }
        if let Some(segments) = all.number("RopeSegments") {
            rope.segments = segments.clamp(1.0, MAX_SEGMENTS as f32) as u8;
        }
```

### Try changing

Change the level, not the code: edit `"Rope": 3.5` to `2.0` in `make-assets.py`, run
`python3 examples/rope/make-assets.py` and `./x pc rope --run`: the bell rope is two
metres long. (The first check then fails, since it expects the 3.5 the script wrote:
that check is how the example proves the number came from the level.)

More edits of the same line; run the script again after each:

| Change | What you see | What the run prints |
|---|---|---|
| `"Rope": 3.5` → `2.0` | A shorter bell rope | 2.043 m long, its end at y 2.76 instead of 1.26; check 1 fails (it expects 3.5) |
| `"Rope": 6.0, "RopeCollide": 1, "RopeSegments": 24` | Longer than the gallows is high: the rope's last metre lies on the floor | "6 points on the level"; check 1 fails |
| `"Rope"` misspelt (`"Ropee"`) | No bell rope at all: the property is not the one the game registered | Checks 1, 2 and 17 fail |

### Common mistakes

- **No rope**: the game did not register the property (`.property::<Rope>("Rope")`), or
  the name is misspelt. Nothing is printed for a property nobody asked for.
- **The rope is there and is not seen**: it has no `Instances`. Give it one, as `dress`
  does.
- **It hangs through the floor**: `RopeCollide` is off unless it is set.

### Used in

Every example in which `"Rope"`, `"RopeSegments"`, `"RopeRadius"` or `"RopeCollide"` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`rope`](#the-rope-example) | `"Rope"` at `examples/rope/make-assets.py` line 14; `"RopeSegments"` at line 103; `"RopeRadius"` at line 103 | The bell rope: 3.5 m in 14 pieces |

### Limits and messages

- A property makes only the hanging kind. A cable between two objects, or a rope held by
  nothing, is made in code ([pins](#what-holds-the-ends-pins)).
- Console status: the examples that use it have run on a real PlayStation 2.

## The `rope` example

### What it shows

Four ropes side by side, each a `Rope` component with other numbers: the bell rope made
by a property of the level, the cable pinned at both ends, the rope under the trolley
that the stick drives, and the loose rope over the crate.

![A bell rope, a cable between two posts, a rope under a trolley, a loose rope over a crate](images/examples/rope.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc rope --run` |
| In a browser | `./x web rope --run` |
| On a console | `./x ps2 rope --release --run` |
| Its checks | `./x pc rope --test`, `./x web rope --test`, `./x ps2 rope --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick, d-pad | A and D | Moves the trolley |
| ✕ | Space | Lets the trolley's rope go, or pins it again |
| ○ | V | A gust of wind |
| | F1 | Starts the game again with the recording |

### Its assets

One level, `assets/levels/LVL_Rig.glb`, written by `make-assets.py`: the floor, the
crate, the gallows, two posts and the rail to see; the floor and the crate once more with
a [`ColliderMarker`](collision.md#the-collidermarker-property) for the ropes to lie on;
and the empty `Bell rope`. The link mesh and the trolley are made in code.

### A tour of the source

**The program** steps one TV frame an update, so that a run is the same on every
machine, registers one property and runs one chain of systems:

From `examples/rope/src/lib.rs`:

```rust
        .add_systems(
            Update,
            (watch, dress, breeze, drive, let_go, gust, hud).chain(),
        )
        .add_systems(First, checks)
```

**`setup`** loads the level and spawns the other ropes:
[the cable](#a-cable-between-two-posts),
[the trolley with its rope](#a-rope-on-something-that-moves) and
[the loose rope with its twin](#lying-on-the-level). When nobody plays, it also records
what the controller does:

From `examples/rope/src/lib.rs`:

```rust
        let script = Recording::new()
            .wait(20)
            .stick(1.0, 0.0, 60) // 20: the trolley runs right
            .stick(-1.0, 0.0, 90) // 80: left
            .stick(1.0, 0.0, 40) // 170: right, and stops
            .wait(LET_GO - 210)
            .hold(South, 1) // lets the hook rope go
            .wait(PIN_AGAIN - LET_GO - 1)
            .hold(South, 1) // pins it again
            .wait(GUST - PIN_AGAIN - 1)
            .hold(East, 1); // a gust of wind
```

**`dress`** gives the level's rope a mesh
([above](#what-it-becomes-in-the-game)). **`breeze`** pushes it once and **`gust`** pushes
three ropes on ○ ([pushing the points](#reading-and-pushing-the-points)). **`drive`**
moves the trolley and knows of no rope; **`let_go`** changes one field
([letting go](#letting-go-and-pinning-again)).

**`watch`** runs first, so it sees where the last frame left every rope, and writes down
the worst it has seen: how far a pin was missed, how long a rope got, how low a point
went. A game does not need it. **`hud`** prints each rope's length and state.

**`checks`** runs once, at frame 830 of the recording.

### What it checks

18 checks in its source (`./x pc rope --test` runs them and prints each with `ok` or
`FAIL`).

The property, and the pins:

- the Rope property in the level made a rope with its length, segments and radius
- the bell rope stayed on its object, swayed and came to rest
- both ends of the cable stayed on their pins, every frame
- the cable sags about a metre between its posts
- the hook rope's first point stayed on the moving trolley, every frame
- and its end swung out behind the trolley

That the segments keep their length:

- no rope was ever more than 8 per cent longer than its length
- asleep, the three that hang are within 2.5 per cent of their length
- no segment was ever more than 40 per cent too long (the worst: across the crate's edge)

Letting go and pinning again:

- let go, the hook rope fell, came to rest and lies flat on the floor
- pinned again, it hangs straight down from the trolley at its length

The level:

- no point of a colliding rope ever went below the floor
- no point of the loose rope was ever inside the crate
- the loose rope lies over the crate and on the floor, asleep

That it repeats, sleeps and wakes:

- the loose rope and its twin were the same bit for bit, every frame
- with every rope asleep the level was asked nothing for ten frames
- the gust woke the three ropes it blew on
- the ropes were drawn

### Ideas to change

The table under [Try changing](#try-changing) has over thirty edits, rope by rope. Five
to begin with:

| Change | What happens |
|---|---|
| The trolley's rope: `segments: 16` → `4` | A folding ruler: four stiff rods. All 18 checks pass |
| The trolley's rope: add `iterations: 1,` | A rubber band, 33 per cent too long at worst. 5 checks fail |
| `const CABLE: f32 = 4.6;` → `6.0` | The cable hangs 2 m deep. 1 check fails |
| The loose rope: remove `.colliding()` | It falls through the crate and the floor for ever. 4 checks fail |
| `"Rope": 3.5` → `2.0` in `make-assets.py`, and run it | A shorter bell rope, with no change to the code. 1 check fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 274 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 154 |
| [Your own properties](blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 185 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 197 |
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Rig.glb` |
| [The `ColliderMarker` property](collision.md#the-collidermarker-property) | `"ColliderMarker"` at `make-assets.py` line 92 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 410 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 150 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 151 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 334; `GamepadButton` at line 368 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 292 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 281; `self_play` at line 279 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 214; `Camera3d` at line 264 |
| [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh) | `Instances` at `src/lib.rs` line 214 |
| [Ropes by component](#ropes-by-component) | `Rope` at `src/lib.rs` line 185; `RopePin` at line 224; `RopePoints` at line 324 |
| [The `Rope`, `RopeSegments`, `RopeRadius` and `RopeCollide` properties](#the-rope-ropesegments-roperadius-and-ropecollide-properties) | `"Rope"` at `make-assets.py` line 14; `"RopeSegments"` at line 103; `"RopeRadius"` at line 103 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 602 |

- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Clock`](reference.md#clock),
  [`CollisionStats`](reference.md#collisionstats), [`Color`](reference.md#color),
  [`Controllers`](reference.md#controllers), [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FrameStats`](reference.md#framestats), [`Instances`](reference.md#instances),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`MeshId`](reference.md#meshid), [`Meshes`](reference.md#meshes),
  [`Port`](reference.md#port), [`PropertyApp`](reference.md#propertyapp),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Recording`](reference.md#recording),
  [`Rope`](reference.md#rope), [`RopeCollide`](reference.md#ropecollide),
  [`RopePin`](reference.md#ropepin), [`RopePoints`](reference.md#ropepoints),
  [`Scenes`](reference.md#scenes), [`Text`](reference.md#text). Crates: `ps2-rt`,
  `bevy_ps2`.

### Console status

Its 18 checks passed on a real PlayStation 2 on 27 December 2026; the times are under
[What it costs](#what-it-costs). What is still to be looked at there is in
[console-todo/rope.md](../console-todo/rope.md).

### Files

- `examples/rope/src/lib.rs`: the program
- `examples/rope/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/rope/assets/`: what the game reads by name; `properties.json`; `levels/`:
  `LVL_Rig.glb`

### See also

- [`ragdoll`](collision/ragdolls.md#the-ragdoll-example): points and sticks of your own
  shape, a chain among them.
- [`extras`](models/billboards-and-copies.md#the-extras-example): `Instances`, what draws
  a rope.
- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [Collision](collision.md): what a rope lies on.
- [Ragdolls, chains and nets](collision/ragdolls.md): the general body of points and
  sticks.
- [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh).
- [Properties that become components](workflow/fields.md).
- Reference: [`Rope`](reference.md#rope), [`RopePin`](reference.md#ropepin),
  [`RopeCollide`](reference.md#ropecollide), [`RopePoints`](reference.md#ropepoints).
