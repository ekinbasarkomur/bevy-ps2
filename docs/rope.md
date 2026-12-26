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

## Contents

- [The smallest rope](#the-smallest-rope)
- [What the engine does each frame](#what-the-engine-does-each-frame)
- [What holds the ends: pins](#what-holds-the-ends-pins)
  - [A cable between two posts](#a-cable-between-two-posts)
  - [A rope on something that moves](#a-rope-on-something-that-moves)
  - [Letting go and pinning again](#letting-go-and-pinning-again)
- [Lying on the level](#lying-on-the-level)
- [A rope made in Blender](#a-rope-made-in-blender)
- [Reading and pushing the points](#reading-and-pushing-the-points)
- [Bigger uses](#bigger-uses)
- [Try changing](#try-changing)
- [Common mistakes](#common-mistakes)
- [What it costs](#what-it-costs)
- [Limits](#limits)

## The smallest rope

Two components on one entity: the `Rope`, and an `Instances` to draw it with.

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
  ([Many copies](models.md#6-many-copies)). When a rope's entity has one, the engine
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

```rust
    // One mesh for every rope: a little longer than a unit, so that the copies
    // overlap where the rope bends.
    let link = meshes.add(Mesh::cuboid(Vec3::new(0.09, 1.1, 0.09)));
    commands.insert_resource(Link(link));
    let drawn = |color: Color, segments: usize| Instances::new(Mesh3d::new(link, color), segments);
```

```rust
        .with_child((
            Which::Hook,
            Rope {
                length: 3.2,
                segments: 16,
                collide: true,
                ..Rope::default()
            },
            drawn(Color(215, 180, 120), 16),
            Transform::from_xyz(0.0, -0.15, 0.0),
        ));
```

`Which` is the example's own label for its four ropes; `Link` keeps the mesh for the
rope that arrives later from the level. The fields are all public with sensible
defaults, so `Rope { length: 3.2, segments: 16, collide: true, ..Rope::default() }`
names only what differs.

## What the engine does each frame

After the game's `Update` systems, and after every other engine job that moves things
(animations, tweens, characters, foot placement), each rope that is awake is moved one
step:

```text
1. pins      where is each held end now? (the entity's place this frame)
2. move      every free point: new = now + (now − before) · keep + gravity · step²
3. level     (collide on) a point that moved into the level stops where it first touched it
4. segments  each pair of neighbours is moved towards or away from each other until
             they are a segment's length apart; all of them, `iterations` times
5. level     (collide on) what the segments pulled into the level slides back out along it
6. draw      (Instances on the entity) one copy laid along each segment
```

A point keeps no speed of its own: its speed is the difference between where it is and
where it was a frame ago (Verlet's method,
[the catalog's page](optimise/physics.md#ragdoll-rope-and-cloth-from-particles-and-sticks)
has the picture). That is why step 4 can simply *move* points: the next frame reads
the move as speed.

The points live in a second component, `RopePoints`, which the engine adds beside the
`Rope` and the game may read. They are places **in the world**, whatever the entity's
own `Transform` is.

Because ropes run after everything else that moves, a rope tied to a trolley, a hand
or a crane is exactly where that thing is in the same frame: in the example the first
point of the trolley's rope is never even a tenth of a millimetre off the trolley
(check 5).

## What holds the ends: pins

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

### A cable between two posts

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

### A rope on something that moves

The rope under the trolley is a **child** of the trolley with the default pin,
`Here`. The system that moves the trolley knows nothing of ropes:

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

### Letting go and pinning again

Every field of a `Rope` may be changed at any time. Letting go is one field:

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

## Lying on the level

With `collide: true` (or `.colliding()`) the level stops the rope's points. Each point
is a small ball of `radius` (4 cm unless you say otherwise) swept through the level's
[`Collision`](collision.md) from where it was to where it is going, the same question
a character's walk asks. Which level? The one a character on the same entity would
walk on: the level in play, or the only one loaded, or the one a
[`WalkOn`](reference.md#walkon) on the rope's entity names.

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
folds over the crate and comes to rest with 15 of its 21 points on the crate and the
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

## A rope made in Blender

The bell rope on the left is not spawned by the example's code at all. The level has
an empty named `Bell rope` at the end of the gallows' arm, with custom properties:

| Property | Value | Becomes |
|---|---|---|
| `Rope` | 3.5 | the component, `length` 3.5 m; it hangs from the object (`start: Here`) |
| `RopeSegments` | 14 | `segments` |
| `RopeRadius` | 0.05 | `radius` |
| `RopeCollide` | (not set here) on | `collide: true` |

In Blender: select the object, Object Properties (the orange square), Custom
Properties, New, and name the property `Rope`
([Your own properties as components](BLENDER.md#your-own-properties-as-components)).
`examples/rope/make-assets.py` writes the same thing without Blender:

```python
    nodes.append(
        {
            "name": "Bell rope",
            "translation": [-5.5, 4.8, 0.0],
            "extras": {"Rope": 3.5, "RopeSegments": 14, "RopeRadius": 0.05},
        }
    )
```

The game says once that the property is the component:

```rust
        // An object of the level with the custom property `Rope` gets a `Rope`.
        .property::<Rope>("Rope")
```

and gives such a rope something to be drawn with, since a property cannot name a
mesh:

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

Room for `Rope::MAX_SEGMENTS` (31) copies means whatever `RopeSegments` the level
asks for is drawn in full. In your own game the query would be
`Query<Entity, (With<Rope>, Without<Instances>)>`.

Change the level, not the code: edit `"Rope": 3.5` to `2.0` in `make-assets.py`, run
`python3 examples/rope/make-assets.py` and `./x pc rope --run`: the bell rope is two
metres long. (The first check then fails, since it expects the 3.5 the script wrote:
that check is how the example proves the number came from the level.)

## Reading and pushing the points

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

## Bigger uses

These are sketches on the same API, not part of the example.

**A lantern on the end of a rope.** The rope does not carry weights; hang the thing on
the rope's end instead:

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

## Try changing

Each row is one change to `examples/rope/src/lib.rs`, tried on a PC with
`./x pc rope --test`; the numbers are from the lines that run prints. A check that
fails after a change is not a bug: it is the example noticing the change.

TRYTABLE

## Common mistakes

| What you see | Why | Do |
|---|---|---|
| The rope falls through the floor | `collide` is off unless you turn it on | `collide: true` or `.colliding()`; and the level needs collision (`ColliderMarker` objects or a `COL_` collection, [Collision](collision.md)) |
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

## What it costs

COSTS

## Limits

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
- **Not run on a console yet.** It links for the console and passes on a PC and the
  web; what remains to be measured there is in `console-todo/rope.md`.

Reference: [`Rope`](reference.md#rope), [`RopePin`](reference.md#ropepin),
[`RopePoints`](reference.md#ropepoints). Back to the [index](README.md).
