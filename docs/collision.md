# Collision and movement

What touches what: a level to walk on, rays, shapes that overlap, trigger volumes made
in Blender, and a character that walks, climbs and jumps. Each part is independent; add
the ones you want. `examples/bumps` uses all of them and is the place to copy from:

```sh
./x pc bumps --test      # or: ./x web bumps --run, ./x ps2 bumps --release --run
```

This is not a physics engine. Nothing is pushed about, stacked or joined: you ask
questions (what is under here? what does this line hit? what overlaps this?) and your
game decides what the answers mean.

**Not run on a console yet.** Everything on this page passes its checks on a PC and in
a browser, and compiles for the console; the times below marked "expected" are worked
out from PC measurements, not measured.

| Want | Use | Cost |
|---|---|---|
| A floor and walls from Blender | a `COL_` collection, [`Collision`](reference.md#collision) | none until asked |
| Line of sight, shots, a camera that stays out of walls | `Collision::ray`, `Collision::segment` | the triangles in the lookup cells the line crosses |
| Something that moves and must not pass through walls: a ball, a body, a camera | `Collision::sweep_ball`, `Collision::sweep_capsule` ([section 2b](#2b-sweeps-things-that-move)) | the triangles under the move |
| How far is the nearest wall? Is there room to stand up? | `closest_point`, `overlap_ball`, `overlap_capsule` | the triangles in the cells round the point |
| Edges to grab, low walls to vault, high ones to hang from | [`Ledges`](reference.md#ledges), [`vault_check`](reference.md#vault_check) ([section 2d](climbing.md#grab-points-and-vaulting)) | the ledges in the squares near the point |
| Hanging from a ledge, along it, up to the next, over the top | [`Climb`](reference.md#climb), with the body on a [`Spring`](reference.md#spring) ([section 2e](climbing.md#climbing-the-body-on-a-spring)) | a sweep a frame; a few tests when the hands move |
| Pick-ups, hits, "what is near me" | [`Collider`](reference.md#collider), [`Overlaps`](reference.md#overlaps) | once a frame, see [Costs](#6-costs-and-limits) |
| A shot or a crosshair that says which entity it hit; a punch or a blade's reach | [`Overlaps::first_hit`](reference.md#hit-queries), [`View::aimed_at`](reference.md#hit-queries), `hits_in_capsule` ([section 3b](aim.md#hit-queries-shots-aiming-and-swings)) | the colliders whose boxes the question crosses |
| A place that does something when walked into | a `Trigger` property in Blender | one more collider |
| A player that walks on the level | [`Character`](reference.md#character) | two or three lookups a frame |
| Characters walked by the engine from what they want (a player, guards, a crowd), with a state and messages to read | [`MoveIntent`](reference.md#moveintent) ([Moving by intent](characters.md#moving-by-intent-components)) | the walks, and nothing in a game without one |

## 1. Level collision from Blender

A level is two collections with the same name: `LVL_Yard` is what you see, `COL_Yard`
what you bump into. Keep `COL_` plain: boxes and ramps, a few hundred triangles (see
[From Blender to the PS2](BLENDER.md#the-layout)). An object of the level
with a `ColliderMarker` custom property counts as collision too and is not drawn.

```rust
#[derive(Resource)]
struct Level(SceneId);

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let level = scenes
        .load_level("Yard", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Level(level));
}

fn somewhere(scenes: Res<Scenes>, level: Res<Level>) {
    let Some(collision) = scenes.collision(level.0) else { return };
    let floor = collision.ground(Vec3::new(2.0, 1.0, -3.0), 0.3); // Option<f32>
}
```

A level made in code has no scene file: build its collision from triangles yourself.
Corners go anticlockwise seen from the front.

```rust
let collision = Collision::from_triangles(vec![
    [Vec3::new(-5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, -5.0)],
    [Vec3::new(-5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, -5.0), Vec3::new(-5.0, 0.0, -5.0)],
]);
```

`Collision` is not edited in place. When a door opens, build it again from the
triangles without the door (`examples/bumps` does, in `Yard::rebuild`). Building
allocates and takes a moment: do it when something changes, not every frame.

## 2. Rays

`segment(from, to)` says what the straight line between two points hits first;
`ray(from, direction, reach)` is the same from a point along a direction. Both return a
[`Hit`](reference.md#hit) (distance, point, and the direction the surface faces) or
`None`. Surfaces count from both sides.

```rust
// Can the guard see the player? Nothing in the way means yes.
let sees = collision.segment(guard_eye, player_head).is_none();

// Where does a shot land?
if let Some(hit) = collision.ray(muzzle, aim, 60.0) {
    spawn_spark(hit.point, hit.normal);
}

// A camera that does not look through walls: come forward to just this side of
// whatever is between the player's head and where the camera wants to be.
let mut camera_at = head + offset;
if let Some(hit) = collision.segment(head, camera_at) {
    camera_at = head + offset * ((hit.distance - 0.3).max(0.5) / offset.length());
}
```

(The engine's [`FollowCamera`](camera.md#2-keeping-it-out-of-walls) does that last one
for you when it is given the level.)

These rays see the level only. For "did the shot hit an enemy, and which one", ask
[`Overlaps::first_hit`](aim.md#hit-queries-shots-aiming-and-swings): the same ray against
the level and the colliders together.

## 2b. Sweeps: things that move

A ray is a point moving along a line. A **sweep** is a shape moving along a line: where
does a ball of this size, going from here to there, first touch the level? Ask before
you move, and go no further than the answer: the shape cannot pass through a wall,
however thin the wall and however fast the shape.

```rust
// A ball of 0.4 m, this frame's move.
let to = at + velocity * seconds;
match collision.sweep_ball(at, to, 0.4) {
    None => at = to, // nothing in the way
    Some(hit) => {
        // Up to the touch, less a hair, so the next sweep starts outside the wall.
        at += (to - at).normalize_or_zero() * (hit.distance - 0.002).max(0.0);
        // A bounce: turn the velocity about the surface's direction.
        velocity -= hit.normal * (2.0 * velocity.dot(hit.normal));
    }
}
```

A [`SweepHit`](reference.md#sweephit) says how far along the move the touch is
(`time`, 0 to 1, and `distance` in metres), where the shape's middle is then
(`centre`), the point it touches (`point`), the direction from the surface towards the
shape (`normal`), and which triangle it was.

`sweep_capsule(from, to, radius, half_height)` is the same for an upright capsule: a
ball of `radius` round every point from `half_height` below its middle to as far
above. That is the usual shape of a body: a capsule 1.8 m tall and 0.7 m wide is
`radius` 0.35, `half_height` 0.55, with its middle 0.9 m above the feet. Its round
bottom rides over a pebble that a box would catch on, and meets a step's edge a little
round from its front.

**Collide and slide.** A body that stops dead at every wall is no fun to steer. At a
touch, keep what is left of the move without the part that goes into the surface, and
sweep that; two or three passes a frame are enough:

```rust
let mut motion = wish * speed * seconds;
for _ in 0..3 {
    let Some(hit) = collision.sweep_capsule(at, at + motion, 0.35, 0.55) else {
        at += motion;
        break;
    };
    at += motion.normalize_or_zero() * (hit.distance - 0.002).max(0.0);
    let rest = motion * (1.0 - hit.time);
    motion = rest - hit.normal * rest.dot(hit.normal).min(0.0);
}
```

Things to know:

- Surfaces count from both sides.
- A shape that already overlaps a surface at `from` (pushed there by something else)
  touches it at time 0 if it moves further in, and passes it by if it moves away or
  along it. So a ball resting on a floor can roll along it, and a body pushed a little
  into a wall can step back out.
- The capsule stands upright and stays so. A lying or turning capsule is not there.
- A sweep looks at every lookup cell under the box round the whole move: a step of a
  body or a camera costs little; one across the whole level costs as much as the level.

`examples/sweeps` bounces a ball round a small level and walks a capsule into a step
and along a beam this way, and checks that neither ever ends a frame inside anything.

## 2c. The nearest surface, and overlaps

```rust
// How far is the nearest surface, looking no further than 2 m?
if let Some(near) = collision.closest_point(head, 2.0) {
    // near.point, near.distance, near.normal (towards `head`)
}

// Crouched under a ledge: is there room to stand up?
let can_stand = !collision.overlap_capsule(standing_middle, 0.35, 0.55);
```

`overlap_ball` is the same for a ball, and `overlap_ball_into(centre, radius, &mut
list)` gives the numbers of the triangles a ball overlaps (`collision.triangle(number)`
has their corners), into a list you keep, so nothing is allocated once it is large
enough. Touching is not overlapping.

## 3. Colliders and layers

A [`Collider`](reference.md#collider) is a ball or a box on an entity with a
`Transform`. Once a frame, after `Update` and after transforms have been passed down to
children, the engine finds every pair that overlaps.

```rust
const PLAYER: u16 = 1; // one bit per kind of thing: you decide which
const COIN: u16 = 2;

// What it is (layers), and what it notices (mask).
commands.spawn((
    Player,
    Collider::sphere(0.35)
        .with_offset(Vec3::Y * 0.65) // the ball is at the waist, the entity at the feet
        .with_layers(PLAYER, COIN),
    Transform::from_xyz(0.0, 0.0, 6.0),
));
commands.spawn((
    Coin,
    Collider::sphere(0.4).with_layers(COIN, 0), // a coin notices nothing itself
    Transform::from_xyz(0.0, 0.7, 4.0),
));
```

Two colliders make a pair when either one's `mask` has a bit of the other's `layers`.
Left alone both are 1: everything notices everything, which is fine for a handful.
Give things layers as soon as there are many of them: twenty coins that all notice each
other are 190 pairs to look at, and none of them matters.

Ask for what touches something now, in any system:

```rust
fn pick_up(
    mut commands: Commands,
    overlaps: Res<Overlaps>,
    players: Query<Entity, With<Player>>,
    coins: Query<(), With<Coin>>,
) {
    let Ok(player) = players.single() else { return };
    for other in overlaps.touching(player) {
        if coins.contains(other) {
            commands.entity(other).despawn();
        }
    }
}
```

Or hear about the moment it begins and ends. These are Bevy messages:

```rust
fn hits(mut started: MessageReader<OverlapStarted>, mut ended: MessageReader<OverlapEnded>) {
    for &OverlapStarted { a, b } in started.read() { /* a and b began to touch */ }
    for &OverlapEnded { a, b } in ended.read() { /* ... and stopped */ }
}
```

Things to know:

- The list is made at the end of a frame. A system in `Update` sees where things were
  when the last frame ended: one frame late, which nobody notices.
- A box stays in line with the world's axes. On a turned entity it is the box around
  the turned one. The entity's scale grows the shape; a ball grows with the largest of
  the three scales.
- `OverlapEnded` also comes when one of the two is despawned or loses its `Collider`,
  so an entity it names may be gone.
- Colliders do not stop anything. To keep the player out of a crate, make the crate
  part of the level's collision; to take a hit, read the message.

## 4. Triggers from Blender

A trigger is a place: walk in and something happens. In Blender:

1. Add an **Empty** (Add → Empty → Cube) where the place is and scale it to size. An
   empty is a box reaching **one metre each way** from its middle before scaling, which
   is exactly what the cube-shaped empty shows. Or use any mesh object: the trigger is
   the box around the mesh, and the mesh is not drawn in the game.
2. Give the object a custom property called **`Trigger`** (Object properties → Custom
   Properties → New). Any value makes a box; the text `sphere` makes a ball instead.
3. Optionally `Layers` and `Mask`, whole numbers, to set what it is and what it
   notices (both 1 if left out). And any properties of your own to say what it does:
   `Opens` = `Door`.
4. Export the level as always.

The object arrives as an entity with a `Collider` whose `trigger` is set. Two triggers
never make a pair, and in the messages about a trigger the trigger is always `a`:

```rust
fn plates(
    mut started: MessageReader<OverlapStarted>,
    triggers: Query<&Properties>,
    players: Query<(), With<Player>>,
) {
    for &OverlapStarted { a: trigger, b: who } in started.read() {
        let Ok(properties) = triggers.get(trigger) else { continue };
        if players.contains(who) && properties.text("Opens") == Some("Door") {
            // open the door
        }
    }
}
```

In code, any collider becomes a trigger with `.as_trigger()`.

## 6. Costs and limits

**Collision** keeps its triangles in a grid of 4 m squares seen from above, at most 64
squares a side and at most 65 535 triangles. A level wider than 64 squares still works:
the squares grow to cover it (a level 1536 m across gets squares of 24 m), so every
question finds its triangles, but tries many more of them. The converter warns when it
happens and stops the build over 65 535 triangles: cut a large world into tiles of
512 m or less, one `COL_` collection each. `ground`, `push_out` and a character look only at the squares
they stand on; a ray looks at the squares it crosses and stops at the first hit; a
sweep, `closest_point` and the overlaps look at the squares under the box round the
shape (and its move). A tall level with many floors above each other has all of them
in the same squares.

**What the questions cost, while the game runs.** [`CollisionStats`](reference.md#collisionstats)
counts every question, the squares it looked into and the triangles it found there,
for all levels together, as running totals. Take the totals at the start of a frame and
subtract (`CollisionStats::total().since(earlier)`) for that frame's share;
`examples/sweeps` shows it on screen. With the `frame-log` feature the frame log prints
the frame's `collision_queries`, `collision_cells` and `collision_triangles` beside the
times. A game that asks no questions pays nothing for this.

**Debug drawing** (the `debug` feature, [Debugging](debugging.md)): besides the `level`
flag, which draws a small level whole and the squares round the camera of a large one,
`DebugDraw::collision_near(&collision, centre, reach, colour)` draws the triangles near
any point, `capsule` draws a capsule, and `sweep_hit(&hit, radius, half_height,
colour)` where a sweep stopped.

### Choosing the cell size

A question looks at every triangle in the squares it touches, so squares much larger
than a level's triangles make each question try many triangles, and squares much
smaller cost memory and gain little: the research behind this (in the plan for the
physics work, section 3.10) found that the right square is about the size of the
level's triangles.

So the asset converter chooses a square for each `COL_` file: the middle (median) of
its triangles' sizes seen from above (for each triangle the larger of how far it
reaches along x and along z), rounded up to half a metre, kept between 1 and 8 m, and
no smaller than the level's width over 64. It writes it at the end of the file (where
an older engine stops reading), prints it while converting, and `./x pc <game>
--report` lists it with how full the squares are with it and with 4 m:

```text
gltf2scene:   collision: lookup cell 1.5 m (triangles 1.15 m across, the middle size);
  5x17 cells of 1.5 m, at most 18 triangles in one, 8.0 in each that has any; at the usual
  4 m, 2x7 cells of 4 m, at most 38 triangles in one, 16.6 in each that has any
```

**The engine still uses 4 m unless the game asks**, with
`scenes.use_converter_cells(true)` before loading its levels (nothing a game does
today changes). A level built in code can ask too:
`Collision::from_triangles_with_cell(triangles, Collision::suggested_cell(&triangles))`.
The answers are the same either way, to the last bit; only the work changes.

Measured on a PC (Apple M-series laptop, the `cell_sizes` test in
`crates/bevy_ps2/src/sweep.rs`, 2,000 questions of each kind spread over the level, on
the ground where there is ground). "Memory" is the grid as the console would hold it
(12 bytes a square, 2 a triangle's place in a square, 36 a triangle; what the allocator
adds is not counted). Cells and triangles are those each question looked at, the mean
and the most. **Console: expected, not measured.**

| Level | Question | Cell | Memory | Cells | Triangles | PC time |
|---|---|---|---|---|---|---|
| The Pond of `hopper` and `levels` (136 triangles about 1.2 m across) | ground | 4 m | 5.4 KiB | 1.0 / 1 | 18.2 / 38 | 0.05 µs |
| | | 1.5 m | 6.8 KiB | 1.0 / 1 | 6.6 / 18 | 0.02 µs |
| | push_out | 4 m | | 2.6 / 8 | 47.0 / 198 | 0.29 µs |
| | | 1.5 m | | 4.2 / 8 | 28.3 / 120 | 0.16 µs |
| | flat ray, 16 m | 4 m | | 2.1 / 6 | 38.9 / 130 | 0.34 µs |
| | | 1.5 m | | 4.1 / 15 | 26.8 / 162 | 0.24 µs |
| | ball sweep, 0.5 m | 4 m | | 1.4 / 4 | 25.5 / 99 | 0.13 µs |
| | | 1.5 m | | 2.6 / 4 | 17.3 / 60 | 0.10 µs |
| FFNano's island (1,812 triangles, middle size 6.2 m, small ones packed in places) | ground | 4 m | 101.3 KiB | 1.0 / 1 | 7.4 / 58 | 0.06 µs |
| | | 6.5 m | 83.0 KiB | 1.0 / 1 | 11.7 / 80 | 0.09 µs |
| | push_out | 4 m | | 2.8 / 8 | 20.4 / 196 | 0.08 µs |
| | | 6.5 m | | 2.5 / 8 | 29.0 / 306 | 0.11 µs |
| | flat ray, 16 m | 4 m | | 5.4 / 8 | 39.6 / 193 | 0.34 µs |
| | | 6.5 m | | 3.7 / 6 | 43.1 / 203 | 0.39 µs |
| | ball sweep, 0.5 m | 4 m | | 1.6 / 4 | 11.6 / 98 | 0.16 µs |
| | | 6.5 m | | 1.3 / 4 | 15.7 / 153 | 0.16 µs |
| | capsule sweep, 0.5 m | 4 m | | 1.6 / 4 | 11.6 / 98 | 0.98 µs |
| | | 6.5 m | | 1.3 / 4 | 15.7 / 153 | 1.02 µs |

What it says: for a level of even, small triangles (the pond) the converter's square
helps everything (30 to 60 % fewer triangles tried, 1.4 KiB more). For a level whose
triangles are of very different sizes (the island: large flat ground, small detail
packed together) the middle size is too large a square: it saves 18 KiB but every
question tries 20 to 60 % more triangles. That is why 4 m stays the default and the
converter's square is asked for, not given: check the report's "at most ... in one"
for your level first. (A better rule for mixed levels, such as a smaller share than
the middle, or squares of different sizes per tile, is not decided yet.) The `scene`
example's Hamlet, with triangles of 3.2 m, gets 3.5 m and changes little.

A capsule sweep costs about six ball sweeps: it tries the triangle stretched up and
down, eight triangles for each one.

**Colliders** are sorted from left to right (along x) each frame and each is compared
only with those that begin before it ends. Measured on a PC (an Apple M-series
laptop, the `what_a_crowd_costs` test), with half balls and half boxes one metre across:

| Colliders | Spread over the ground | All in one line front to back (the worst case) |
|---|---|---|
| 50 | 2 µs | 7 µs |
| 200 | 11 µs | 125 µs |
| 500 | 105 µs | 1.2 ms |

A console is some 20 to 50 times slower than that machine. **Expected, not measured:**
200 colliders spread over a level cost 0.2 to 0.5 ms of the 20 ms frame, 500 cost 2 to
5 ms, and 200 in the worst case 3 to 6 ms. So: up to a couple of hundred colliders is
comfortable, and a game that lines everything up along z (a corridor running straight
away from x) should turn its level a quarter turn or keep the count down.

**Fixed sizes.** [`Overlaps`](reference.md#overlaps) holds 256 pairs and never grows
during play. If more pairs overlap, the rest are left out for that frame (a pair that
is left out and comes back looks like it ended and started again) and
`Overlaps::dropped()` says how many. Layers are the cure; `set_capacity` at startup is
the other. The list of colliders itself grows to the largest number there has been at
once and is kept. Nothing is allocated per frame; a message that is written takes its
place in Bevy's own queue.

A game with no `Collider` pays for one empty query a frame.

### Which structure for level collision: counted in the R5900 interpreter

**Counted in the R5900 interpreter, not measured on a console.** The research behind
the [optimisation catalog](optimise/collision.md) ran the same queries against the same
triangles in six structures, in code built for the console, in an interpreter that
counts instructions and cache misses (`experiments/sim-level` in the research folder).
The times below are those counts turned into time by a model that has come out up to
2.3 times too low on a console; read them as estimates, and their ratios as likely but
not certain. All six structures gave the same hits. 1,000 queries each:

- a **steep ray** from 8 m up (a ground or foot ray),
- a **flat ray** running up to 16 m sideways near the ground (a line of sight, a camera),
- a **box** of half a metre on the ground (a body's box): how many triangles the
  structure hands over for the exact test.

A ground of 10,082 triangles of 1 m:

| Structure | Memory | Steep ray | Flat ray | Triangles for a box |
|---|---|---|---|---|
| Tree of float boxes, 32-byte nodes (the physics trial's kind) | 246 KiB | 36 µs | 52 µs | 9.7 |
| Quantised tree, 16-byte nodes, no stack | 123 KiB | 31 µs | 56 µs | 9.7 |
| Grid, 4 m cells (this engine's size) | 32 KiB | 40 µs | 91 µs | 62.8 |
| Grid, 2 m cells | 49 KiB | 19 µs | 56 µs | 28.2 |
| Grid, 1 m cells | 99 KiB | 12 µs | 47 µs | 17.9 |

A coarse ground of 1,568 triangles of 4 m over 112 m, close to a game island whose
ground was reduced to about 1,500 triangles:

| Structure | Memory | Steep ray | Flat ray | Triangles for a box |
|---|---|---|---|---|
| Tree of float boxes | 32.0 KiB | 27 µs | 37 µs | 6.8 |
| Quantised tree, no stack | 16.0 KiB | 22 µs | 34 µs | 6.8 |
| Grid, 8 m | 7.8 KiB | 14 µs | 24 µs | 20.1 |
| Grid, 4 m | 15.5 KiB | 8.0 µs | 17 µs | 10.1 |
| Grid, 2 m | 40.3 KiB | 6.4 µs | 17 µs | 7.2 |
| Grid, 1 m | 126.4 KiB | 6.3 µs | 22 µs | 6.9 |

The 1 m ground with 49 pillars 20 m tall added (17,922 triangles) did not change the
order: a grid of 1 or 2 m still beat the trees on steep rays.

What the counts say:

- **The cell should be about the size of the level's triangles.** On 1 m triangles the
  4 m grid is the slowest choice for rays; 2 m halves a steep ray for 17 KiB more. On
  4 m triangles 4 m is right: 2 m gains 20 % on a steep ray for 2.6 times the memory,
  and 1 m nothing more.
- **With cells the size of the triangles, the grid beats every tree on steep rays**, by
  1.6 to 3.4 times, and ties on flat ones, in less memory.
- **A grid hands a body 2 to 6 times as many triangles** as a tree. Finding them is
  nearly free (under 1 µs), but each is then tested exactly; for piles of bodies this
  has to be counted again with the exact test.
- **Quantising the tree halves its memory at no cost in time**, and walking it without a
  stack is not slower.
- Not tried: a level that mixes very large and very small triangles.

This engine's cell is fixed at 4 m today, right for a level of 4 m triangles. The ratios
want one console check (a ray example) before they are trusted.

## The features of this chapter, one by one

### Level collision from Blender

#### What it is

A level is two collections with the same name: `LVL_Yard` is what you see, `COL_Yard`
what you bump into. The `COL_` collection's triangles become the level's `Collision`,
which the game asks questions: how high is the floor here, where does this ball end up
when it is pushed out of the walls. A level made in code builds its own from triangles.

#### Turn it on

Make a `COL_<Name>` collection beside `LVL_<Name>` and load the level with
`Scenes::load_level`; `scenes.collision(level)` is then its
[`Collision`](reference.md#collision). It costs nothing until it is asked.

#### Smallest example

```rust
let level = scenes
    .load_level("Yard", &mut display, &mut meshes)
    .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
scenes.spawn(level, &mut commands);

fn somewhere(scenes: Res<Scenes>, level: Res<Level>) {
    let Some(collision) = scenes.collision(level.0) else { return };
    let floor = collision.ground(Vec3::new(2.0, 1.0, -3.0), 0.3); // Option<f32>
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `ground(point, step)` | | The height of the floor under a point; `None` over a hole |
| `push_out(centre, radius)` | | Moves a ball out of any wall it overlaps |
| `Collision::from_triangles(triangles)` | | Collision for a level made in code; corners anticlockwise seen from the front |
| `scenes.add_collision(collision)` | | Gives such a level a `SceneId` like a loaded one |
| `scenes.set_collision(level, collision)` | | Puts new collision in a level's place (a door that opened) |
| Lookup cell | 4 m | The side of the squares the triangles are kept in |
| `scenes.use_converter_cells(on)` | off | Use the cell the converter chose for each `COL_` file instead |
| Floor or wall | 60° | A surface within 60° of level is floor, otherwise wall |

#### Blender properties

- [`COL_<Name>` collections](BLENDER.md#col_name-collections): what to collide with; never drawn.
- [`ColliderMarker`](#the-collidermarker-property): an object of the level that
  counts as collision too and is not drawn.

#### Example program

- [`scene`](examples/scene.md): a walk-around on `COL_Hamlet`, with a
  `ColliderMarker` object.
- [`hopper`](examples/hopper.md): jumping across a pond on `COL_Pond`.
- [`bumps`](#the-bumps-example): a yard made in code, built again when a door opens.

#### Used in

Every example in which `Collision`, `.ground` or `.push_out` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Collision` at `examples/aim/src/lib.rs` line 208 |  |
| [`blends`](measuring.md#the-blends-example) | `.ground` at `examples/blends/src/lib.rs` line 240 |  |
| [`bumps`](#the-bumps-example) | `Collision` at `examples/bumps/src/lib.rs` line 82; `.ground` at line 393 |  |
| [`cameras`](camera.md#the-cameras-example) | `Collision` at `examples/cameras/src/lib.rs` line 200 |  |
| [`climb`](climbing.md#the-climb-example) | `Collision` at `examples/climb/src/lib.rs` line 101; `.ground` at line 504 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Collision` at `examples/debugs/src/lib.rs` line 142 |  |
| [`dusk`](lighting.md#the-dusk-example) | `.ground` at `examples/dusk/src/lib.rs` line 152 |  |
| [`feet`](ik.md#the-feet-example) | `Collision` at `examples/feet/src/lib.rs` line 189; `.ground` at line 194 |  |
| [`gleamway`](examples/gleamway.md) | `Collision` at `examples/gleamway/src/world.rs` line 241; `.push_out` at line 640 |  |
| `grabs` | `.ground` at `examples/grabs/src/lib.rs` line 457 |  |
| [`hopper`](examples/hopper.md) | `Collision` at `examples/hopper/src/lib.rs` line 409; `.ground` at line 236; `.push_out` at line 423 |  |
| [`lantern`](lighting.md#the-lantern-example) | `Collision` at `examples/lantern/src/lib.rs` line 270; `.ground` at line 573 |  |
| [`ledges`](climbing.md#the-ledges-example) | `Collision` at `examples/ledges/src/lib.rs` line 112; `.ground` at line 452 |  |
| [`motor`](characters.md#the-motor-example) | `Collision` at `examples/motor/src/lib.rs` line 314 |  |
| [`scene`](examples/scene.md) | `.ground` at `examples/scene/src/lib.rs` line 332; `.push_out` at line 334 |  |
| [`sweeps`](#the-sweeps-example) | `Collision` at `examples/sweeps/src/lib.rs` line 121 |  |
| [`targets`](aim.md#the-targets-example) | `Collision` at `examples/targets/src/lib.rs` line 207 |  |
| [`walker`](characters.md#the-walker-example) | `Collision` at `examples/walker/src/lib.rs` line 254 |  |

#### Cost and limits

- Console status: loading a `COL_` collection, `ground` and `push_out` have **run on a
  real PlayStation 2**; the other questions are built for the console, not run on one
  yet.
- At most 65,535 triangles and 64 squares a side. A wider level still works, with
  larger squares and more triangles tried: cut a large world into tiles of 512 m or less.
- Keep `COL_` plain: boxes and ramps, a few hundred triangles.
- `Collision` is not edited in place: build it again when something changes, not every
  frame (building allocates).
- A tall level with many floors above each other has all of them in the same squares.

#### Guide and reference

- Guide: [Collision: 1. Level collision from Blender](#1-level-collision-from-blender),
  [Costs and limits](#6-costs-and-limits)
- Reference: [`Collision`](reference.md#collision), [`Scenes`](reference.md#scenes),
  [`CollisionStats`](reference.md#collisionstats)
- Related features: [Rays](#rays), [Sweeps: things that move](#sweeps-things-that-move),
  [The character controller](characters.md#the-character-controller-1), [Grab points and vaulting](climbing.md#grab-points-and-vaulting-1)

### Rays

#### What it is

A ray asks what a straight line hits first in a level: can the guard see the player,
where does a shot land, is a wall between the player and the camera. The answer is a
`Hit` with the distance, the point and the direction the surface faces, or `None`.

#### Turn it on

Call `ray` or `segment` on a level's [`Collision`](reference.md#collision). There is
nothing to add and no system: it costs nothing unless asked.

#### Smallest example

```rust
// Can the guard see the player? Nothing in the way means yes.
let sees = collision.segment(guard_eye, player_head).is_none();

// Where does a shot land?
if let Some(hit) = collision.ray(muzzle, aim, 60.0) {
    spawn_spark(hit.point, hit.normal);
}
```

#### Settings and defaults

There are no defaults: every call takes what it needs.

| Setting | Default | What it is |
|---|---|---|
| `segment(from, to)` | | The first surface the line between two points meets; `None` means they see each other |
| `ray(from, direction, reach)` | | The same from a point along a direction, no further than `reach` metres. The direction can have any length but zero |
| `hit.distance` | | Metres from the start of the line |
| `hit.point` | | Where it meets the surface |
| `hit.normal` | | The direction the surface faces there, length 1, on the side the line came from |

#### Blender properties

None: this is set in code.

What the rays meet is the level's [`COL_<Name>` collection](BLENDER.md#col_name-collections).

#### Example program

- [`bumps`](#the-bumps-example): a watcher's line of sight, and a camera kept out of
  walls.
- [`cameras`](camera.md#the-cameras-example): a ray from the screen onto the ground.

#### Used in

Every example in which `.ray` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `.ray` at `examples/aim/src/lib.rs` line 528 |  |
| [`bumps`](#the-bumps-example) | `.ray` at `examples/bumps/src/lib.rs` line 754 |  |
| [`cameras`](camera.md#the-cameras-example) | `.ray` at `examples/cameras/src/lib.rs` line 589 |  |
| [`debugs`](debugging.md#the-debugs-example) | `.ray` at `examples/debugs/src/script.rs` line 163 |  |
| [`gleamway`](examples/gleamway.md) | `.ray` at `examples/gleamway/src/demo.rs` line 436 |  |
| [`ledges`](climbing.md#the-ledges-example) | `.ray` at `examples/ledges/src/lib.rs` line 524 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A ray looks at the triangles in the lookup squares it crosses and stops at the first
  hit.
- Surfaces count from both sides.
- These rays see the level only. For "which enemy did the shot hit", ask a
  [hit query](aim.md#hit-queries-shots-and-swings): the same ray against the level and the colliders.
- [`CollisionStats`](reference.md#collisionstats) counts the questions, squares and
  triangles.

#### Guide and reference

- Guide: [Collision: 2. Rays](#2-rays)
- Reference: [`Hit`](reference.md#hit), [`Collision`](reference.md#collision)
- Related features: [Level collision from Blender](#level-collision-from-blender),
  [Sweeps: things that move](#sweeps-things-that-move), [Hit queries: shots and swings](aim.md#hit-queries-shots-and-swings),
  [World to screen and screen to world](camera.md#world-to-screen-and-screen-to-world),
  [A camera that follows](camera.md#a-camera-that-follows)

### Sweeps: things that move

#### What it is

A ray is a point moving along a line; a sweep is a shape moving along a line. It says
where a ball or an upright capsule, going from here to there, first touches the level.
Ask before you move and go no further than the answer: the shape cannot pass through a
wall, however thin the wall and however fast the shape.

#### Turn it on

Call `sweep_ball` or `sweep_capsule` on a level's
[`Collision`](reference.md#collision). There is nothing to add and no system: it
costs nothing unless asked.

#### Smallest example

```rust
// A ball of 0.4 m, this frame's move.
let to = at + velocity * seconds;
match collision.sweep_ball(at, to, 0.4) {
    None => at = to, // nothing in the way
    Some(hit) => {
        // Up to the touch, less a hair, so the next sweep starts outside the wall.
        at += (to - at).normalize_or_zero() * (hit.distance - 0.002).max(0.0);
        // A bounce: turn the velocity about the surface's direction.
        velocity -= hit.normal * (2.0 * velocity.dot(hit.normal));
    }
}
```

#### Settings and defaults

There are no defaults: every call takes what it needs.

| Setting | Default | What it is |
|---|---|---|
| `sweep_ball(from, to, radius)` | | Where a moving ball first touches; `None` if it gets there freely |
| `sweep_capsule(from, to, radius, half_height)` | | The same for an upright capsule; `from` and `to` are its middle |
| `hit.time`, `hit.distance` | | How far along the move: 0 to 1, and in metres |
| `hit.centre`, `hit.point` | | The shape's middle at the touch; the point touched |
| `hit.normal`, `hit.triangle` | | From the surface towards the shape; which triangle |
| `closest_point(point, max_distance)` | | The nearest surface, no further than that |
| `overlap_ball`, `overlap_capsule` | | Whether a shape overlaps any surface: "is there room to stand up?" |

#### Blender properties

None: this is set in code.

#### Example program

- [`sweeps`](#the-sweeps-example): a ball bounced round a level and a capsule walked
  into a step and along a beam; neither ever ends a frame inside anything.
- [`walker`](characters.md#the-walker-example): a capsule character moved by sweeps, and a camera
  kept out of walls by a swept ball.

#### Used in

Every example in which `.sweep_ball`, `.sweep_capsule`, `.nearest`, `.overlap_ball` or
`SweepHit` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](camera.md#the-cameras-example) | `.nearest` at `examples/cameras/src/lib.rs` line 530 |  |
| [`climb`](climbing.md#the-climb-example) | `.sweep_capsule` at `examples/climb/src/lib.rs` line 494; `.nearest` at line 460 |  |
| [`ledges`](climbing.md#the-ledges-example) | `.sweep_capsule` at `examples/ledges/src/lib.rs` line 442 |  |
| [`rally`](examples/rally.md) | `.nearest` at `examples/rally/src/car.rs` line 131 |  |
| [`sweeps`](#the-sweeps-example) | `.sweep_ball` at `examples/sweeps/src/lib.rs` line 259; `.sweep_capsule` at line 318; `.overlap_ball` at line 274; `SweepHit` at line 149 |  |
| [`walker`](characters.md#the-walker-example) | `.overlap_ball` at `examples/walker/src/lib.rs` line 479 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A sweep looks at every lookup square under the box round the whole move: a step of a
  body costs little, a move across the whole level as much as the level.
- A capsule sweep costs about six ball sweeps.
- The capsule stands upright and stays so. A lying or turning capsule is not there.
- A shape that already overlaps a surface touches it at time 0 if it moves further in,
  and passes it by if it moves away or along it.
- Touching is not overlapping. Surfaces count from both sides.

#### Guide and reference

- Guide: [Collision: 2b. Sweeps](#2b-sweeps-things-that-move),
  [2c. The nearest surface, and overlaps](#2c-the-nearest-surface-and-overlaps)
- Reference: [`SweepHit`](reference.md#sweephit), [`Nearest`](reference.md#nearest),
  [`Collision`](reference.md#collision), [`CollisionStats`](reference.md#collisionstats)
- Related features: [Rays](#rays), [The character controller](characters.md#the-character-controller-1),
  [Climbing](climbing.md#climbing), [A camera that follows](camera.md#a-camera-that-follows)

### Colliders and layers

#### What it is

A `Collider` is a ball or a box on an entity. Once a frame the engine finds every pair
that overlaps: pick-ups, hits, "what is near me". Layers say what a collider is and a
mask what it notices, so that twenty coins do not all notice each other. Colliders stop
nothing: the game decides what a touch means.

#### Turn it on

Put a [`Collider`](reference.md#collider) on an entity with a `Transform`, and read
the [`Overlaps`](reference.md#overlaps) resource or the messages `OverlapStarted`
and `OverlapEnded`. The overlap pass is a job enlisted when the first `Collider`
appears.

#### Smallest example

```rust
const PLAYER: u16 = 1; // one bit per kind of thing: you decide which
const COIN: u16 = 2;

commands.spawn((
    Player,
    Collider::sphere(0.35).with_offset(Vec3::Y * 0.65).with_layers(PLAYER, COIN),
    Transform::from_xyz(0.0, 0.0, 6.0),
));

fn pick_up(mut commands: Commands, overlaps: Res<Overlaps>,
           players: Query<Entity, With<Player>>, coins: Query<(), With<Coin>>) {
    let Ok(player) = players.single() else { return };
    for other in overlaps.touching(player) {
        if coins.contains(other) {
            commands.entity(other).despawn();
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Collider::sphere(radius)`, `Collider::cuboid(half)` | | A ball; a box reaching `half` each way from its middle |
| `offset` | zero | The shape's middle, from the entity's own place |
| `layers` | 1 | What this is: one bit per kind of thing |
| `mask` | 1 | What this notices: two colliders pair when either one's mask has a bit of the other's layers |
| `trigger` | `false` | A volume to be in, not a thing; `.as_trigger()` sets it |
| `overlaps.set_capacity(pairs)` | 256 | How many pairs the list holds; set at startup |

#### Blender properties

- [`Trigger`](#the-trigger-property): the object arrives with a trigger `Collider`.
- [`Layers`](#the-layers-property), [`Mask`](#the-mask-property): its layers and
  mask.

#### Example program

- [`bumps`](#the-bumps-example): three coins taken by overlap, with layers.
- [`debugs`](debugging.md#the-debugs-example): colliders and triggers drawn over the picture.

#### Used in

Every example in which `Collider`, `Shape`, `Overlaps`, `OverlapStarted` or `OverlapEnded`
is found (looked for by `tools/doc-page.py index` in every example's code, asset scripts
and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bilin`](measuring.md#the-bilin-example) | `Shape` at `examples/bilin/src/lib.rs` line 90 |  |
| [`bumps`](#the-bumps-example) | `Collider` at `examples/bumps/src/lib.rs` line 323; `Shape` at line 683; `Overlaps` at line 457; `OverlapStarted` at line 458; `OverlapEnded` at line 459 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Collider` at `examples/debugs/src/lib.rs` line 148 |  |
| [`gleamway`](examples/gleamway.md) | `Collider` at `examples/gleamway/src/world.rs` line 325; `Overlaps` at line 677; `OverlapStarted` at line 761 |  |
| `grabs` | `Shape` at `examples/grabs/src/lib.rs` line 81 |  |
| [`targets`](aim.md#the-targets-example) | `Collider` at `examples/targets/src/lib.rs` line 254; `Overlaps` at line 460 |  |
| [`trial-bullet`](physics-trial.md#the-trial-bullet-example) | `Shape` at `examples/trial-bullet/src/lib.rs` line 50 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. Expected there, not
  measured: 200 colliders spread over a level cost 0.2 to 0.5 ms a frame.
- The list is made at the end of a frame: a system in `Update` sees last frame's.
- The list holds 256 pairs and never grows during play; the rest are left out for that
  frame and `overlaps.dropped()` says how many.
- A box stays in line with the world's axes, whatever way the entity is turned.

#### Guide and reference

- Guide: [Collision: 3. Colliders and layers](#3-colliders-and-layers)
- Reference: [`Collider`](reference.md#collider), [`Shape`](reference.md#shape),
  [`Overlaps`](reference.md#overlaps), [`OverlapStarted`](reference.md#overlapstarted),
  [`OverlapEnded`](reference.md#overlapended)
- Related features: [Trigger zones](#trigger-zones),
  [Hit queries: shots and swings](aim.md#hit-queries-shots-and-swings), [Debugging tools](debugging.md#debugging-tools)

### Trigger zones

#### What it is

A trigger is a place: walk in and something happens. In Blender it is an empty or a
mesh with a `Trigger` custom property; in the game it is a `Collider` whose `trigger`
is set, and the game hears about it through the overlap messages.

#### Turn it on

Give an object of a level the custom property `Trigger`, or call `.as_trigger()` on a
[`Collider`](reference.md#collider) in code. Then read
[`OverlapStarted`](reference.md#overlapstarted) and
[`OverlapEnded`](reference.md#overlapended). It is one more collider: the overlap
pass is enlisted when the first `Collider` appears.

#### Smallest example

```rust
fn plates(
    mut started: MessageReader<OverlapStarted>,
    triggers: Query<&Properties>,
    players: Query<(), With<Player>>,
) {
    for &OverlapStarted { a: trigger, b: who } in started.read() {
        let Ok(properties) = triggers.get(trigger) else { continue };
        if players.contains(who) && properties.text("Opens") == Some("Door") {
            // open the door
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Trigger` (Blender) | a box | Any value makes a box as large as the object; the text `sphere` makes a ball |
| `Layers` (Blender) | 1 | What the trigger is |
| `Mask` (Blender) | 1 | What the trigger notices |
| `.as_trigger()` | | In code: makes any collider a trigger |
| Size of an empty | one metre each way | Before scaling; exactly what the cube-shaped empty shows |
| Size of a mesh object | the box around the mesh | The mesh is not drawn in the game |

#### Blender properties

- [`Trigger`](#the-trigger-property): makes the object a trigger.
- [`Layers`](#the-layers-property) and [`Mask`](#the-mask-property): what it is
  and what it notices.
- [Your own properties](blender-properties.md#your-own-properties): what it does, such as
  `Opens` = `Door`.

#### Example program

- [`bumps`](#the-bumps-example): a plate and a finish box with `Trigger` in the
  level's file; walking onto the plate opens a door, walking off shuts it.
- [`targets`](aim.md#the-targets-example): a trigger made in code that shots pass through.
- [`debugs`](debugging.md#the-debugs-example): triggers drawn over the picture.

#### Used in

Every example in which `"Trigger"`, `OverlapStarted` or `OverlapEnded` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Trigger"` in `examples/bumps/assets/levels/LVL_Bumps.gltf`; `OverlapStarted` at `examples/bumps/src/lib.rs` line 458; `OverlapEnded` at line 459 |  |
| [`gleamway`](examples/gleamway.md) | `OverlapStarted` at `examples/gleamway/src/world.rs` line 761 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Two triggers never make a pair.
- In a message about a pair with one trigger, the trigger is always `a`.
- Messages are written at the end of a frame; a system in `Update` reads them the
  frame after.
- `OverlapEnded` also comes when one of the two is despawned, so an entity it names
  may be gone.
- A box trigger stays in line with the world's axes.

#### Guide and reference

- Guide: [Collision: 4. Triggers from Blender](#4-triggers-from-blender)
- Reference: [`Collider`](reference.md#collider),
  [`OverlapStarted`](reference.md#overlapstarted),
  [`OverlapEnded`](reference.md#overlapended), [`Properties`](reference.md#properties)
- Related features: [Colliders and layers](#colliders-and-layers),
  [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties)

## The Blender properties and names of this chapter

### The `ColliderMarker` property

#### What it does

Makes an object of a level part of the level's collision, and stops it being drawn.
For blocking something without a shape in the `COL_` collection: an unseen block that
keeps the player out of a pond.

#### Where to put it in Blender

On a **mesh object** of a `LVL_` collection: Object tab → Custom Properties → New.

#### Value and default

| | |
|---|---|
| Value | Anything: the engine only looks at whether the property is there (`ColliderMarker` = 0 is still on) |
| Default | Not there: the object is drawn, and not collided with |

#### What it becomes in the game

Its triangles are added to the level's [`Collision`](reference.md#collision) when
the level is loaded with `Scenes::load_level`, and its entity gets the component
[`ColliderMarker`](reference.md#collidermarker) and no mesh to draw. See
[Level collision from Blender](#level-collision-from-blender).

#### Example

In Blender, on the object `PondEdge`:

```text
ColliderMarker = 1
```

In Rust, the check `examples/scene` makes: the blocker is there, and not drawn.

```rust
blockers: Query<Has<Mesh3d>, With<ColliderMarker>>,
```

#### Shown by

- [`scene`](examples/scene.md): the unseen block `PondEdge` keeps the walker out of
  the pond.
- [`levels`](levels.md#the-levels-example) and [`gleamway`](examples/gleamway.md): the same
  `PondEdge` in their hamlet level.

#### Used in

Every example in which `"ColliderMarker"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `"ColliderMarker"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`levels`](levels.md#the-levels-example) | `"ColliderMarker"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`scene`](examples/scene.md) | `"ColliderMarker"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

#### Limits and messages

- Console status: `examples/scene` has passed its checks on a real PlayStation 2.
- It counts only in a level loaded by `load_level` (a `LVL_` file): a prop or a
  character has no collision of its own.
- Its edges are not grab points: the converter looks for those in the `COL_` file only.
- It is not the component [`Collider`](reference.md#collider), which is a ball or a
  box that notices overlaps; for a place that reports who walks in, use
  [`Trigger`](#the-trigger-property).
- The converter prints nothing for it.
- The guide: [Behaviour: custom properties](blender-properties.md#behaviour-custom-properties)
  and [Level collision from Blender](#1-level-collision-from-blender).

### The `Trigger` property

#### What it does

Makes the object a place that tells the game when something enters or leaves it: a
pressure plate, a door zone, a finish line. The object's size is the trigger's size,
and the object is not drawn.

#### Where to put it in Blender

On an **empty** (Add → Empty → Cube, scaled to size) or a **mesh object** of a level:
Object tab → Custom Properties → New. One object per trigger.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)

#### Value and default

| | |
|---|---|
| Value | Anything for a box; the text `sphere` for a ball, whose radius is the largest of the box's three half sizes |
| Default | Not there: no trigger. Any value switches it on, 0 too |

#### What it becomes in the game

A [`Collider`](reference.md#collider) with `trigger: true` on the object's entity.
An empty is a box reaching one metre each way from its middle; a mesh object is the box
around its mesh; the object's scale stretches either. The game hears of it through the
messages [`OverlapStarted`](reference.md#overlapstarted) and
[`OverlapEnded`](reference.md#overlapended). See
[Trigger zones](#trigger-zones) and
[Colliders and layers](#colliders-and-layers).

#### Example

In Blender, on the empty `DoorZone`:

```text
Trigger = box
Opens = Door
```

In Rust:

```rust
for &OverlapStarted { a: trigger, b: who } in started.read() {
    let Ok(properties) = triggers.get(trigger) else { continue };
    if players.contains(who) && properties.text("Opens") == Some("Door") {
        // open the door
    }
}
```

#### Shown by

- [`bumps`](#the-bumps-example): the empty `Plate` (`Trigger` on, the game's own
  `Opens` = `Door`) opens a door while the player stands on it, and the box `Finish`
  (`Trigger` = `sphere`) ends the walk. Its level file was written by hand as Blender
  would export it.

#### Used in

Every example in which `"Trigger"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Trigger"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- The box does not turn: a rotated object gives the upright box around the turned one.
  Keep triggers square to the world.
- Two triggers never make a pair, and in a message about a trigger the trigger is
  always `a`.
- What it is and what it notices are set with [`Layers`](#the-layers-property) and
  [`Mask`](#the-mask-property), both 1 if left out.
- What the trigger does is the game's: give it properties of your own
  ([your own properties](blender-properties.md#your-own-properties)).
- The converter prints nothing for it.
- The guide: [Triggers from Blender](#4-triggers-from-blender).

### The `Layers` property

#### What it does

Says what a trigger **is**, one bit per kind of thing. Other colliders notice the
trigger only if their mask has one of these bits. The game decides what each bit means.

#### Where to put it in Blender

On the **object that has a [`Trigger`](#the-trigger-property) property**, beside it: Object tab →
Custom Properties → New, type Integer. On an object without `Trigger` it does nothing.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)

#### Value and default

| | |
|---|---|
| Value | A whole number, 0 to 65535, read as sixteen bits: 1, 2, 4, 8, ... are single kinds; 6 is kinds 2 and 4 together |
| Default | 1 |

#### What it becomes in the game

The `layers` field of the trigger's [`Collider`](reference.md#collider). Two
colliders make a pair when either one's `mask` has a bit of the other's `layers`. See
[Colliders and layers](#colliders-and-layers) and
[Trigger zones](#trigger-zones).

#### Example

In Blender, on the empty `Plate`:

```text
Trigger = 1
Layers = 4
Mask = 0
```

In Rust, a player that notices that kind (the constants are `examples/bumps`'s):

```rust
const PLAYER: u16 = 1;
const COIN: u16 = 2;
/// The two triggers in the scene file say `Layers` = 4 themselves.
const ZONE: u16 = 4;

Collider::sphere(0.35).with_layers(PLAYER, COIN | ZONE)
```

#### Shown by

- [`bumps`](#the-bumps-example): both triggers of its level, `Plate` and `Finish`, have
  `Layers` = 4, a kind of their own that only the player's collider notices.

#### Used in

Every example in which `"Layers"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Layers"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- The number is cut to sixteen bits: nothing above 65535, nothing below 0.
- It is a number, not text: `Layers` = `4`, not `"zone"`.
- Left alone, everything is 1 and everything notices everything. That is fine for a
  handful; give things layers as soon as there are many.
- The converter prints nothing for it.
- The guide: [Colliders and layers](#3-colliders-and-layers).

### The `Mask` property

#### What it does

Says what a trigger **notices**: the kinds of thing, one bit each, that it makes pairs
with. It is the other half of [`Layers`](#the-layers-property), which says what the trigger is.

#### Where to put it in Blender

On the **object that has a [`Trigger`](#the-trigger-property) property**, beside it: Object tab →
Custom Properties → New, type Integer. On an object without `Trigger` it does nothing.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](images/blender/properties-trigger.png)

#### Value and default

| | |
|---|---|
| Value | A whole number, 0 to 65535, read as sixteen bits. 0: the trigger notices nothing itself |
| Default | 1 |

#### What it becomes in the game

The `mask` field of the trigger's [`Collider`](reference.md#collider). Two
colliders make a pair when **either** one's `mask` has a bit of the other's `layers`,
so a trigger with `Mask` = 0 still reports a player whose own mask has the trigger's
layer. See [Colliders and layers](#colliders-and-layers) and
[Trigger zones](#trigger-zones).

#### Example

In Blender, on the empty `Plate`:

```text
Trigger = 1
Layers = 4
Mask = 0
```

In Rust, the same collider made in code:

```rust
Collider::cuboid(Vec3::ONE).with_layers(4, 0).as_trigger()
```

#### Shown by

- [`bumps`](#the-bumps-example): `Plate` and `Finish` have `Mask` = 0. They notice
  nothing themselves; the player's collider, whose mask has their layer 4, makes the
  pair.

#### Used in

Every example in which `"Mask"` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Mask"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- The number is cut to sixteen bits: nothing above 65535, nothing below 0.
- Two triggers never make a pair, whatever their masks.
- Fewer bits mean fewer pairs to look at each frame: a zone that only the player
  matters to should not notice coins.
- The converter prints nothing for it.
- The guide: [Colliders and layers](#3-colliders-and-layers).

## The examples of this chapter

### The `bumps` example

#### What it shows

What touches what: a character that walks, climbs a kerb and a ramp and jumps a gap; a
trigger from the scene file that opens a door; coins taken by overlap; a watcher's line of
sight; a camera kept out of walls by rays.

#### Picture

![The example bumps on screen](images/examples/bumps.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bumps --run` |
| In a browser | `./x web bumps --run` |
| On a console | `./x ps2 bumps --release --run` |
| Its checks | `./x pc bumps --test`, `./x web bumps --test`, `./x ps2 bumps --release --test` |

#### Controls

Left stick or d-pad: walk. Cross: jump. In a test and on a console a script plays the
first seconds.

#### What it checks

19 checks (`./x pc bumps --test`); the program prints each with `ok` or `FAIL`:

- the Trigger property on an empty makes a box that is a trigger
- a Trigger with a mesh takes the mesh's size and is not drawn
- Layers and Mask properties set the trigger's layers
- walking onto the plate and off it sends one message each
- a message about a trigger names the trigger first
- the plate opened the door as the player reached it, and it is shut again
- the finish trigger was reached
- the three coins were taken by touching them
- the crowd touches itself but not the player
- the list of pairs holds the player in the finish, trigger first
- the watcher saw the player only once the door was open
- a ray finds the shut door: distance, point and direction
- with the door open the same ray goes through to the post
- a ray that is too short, or over the wall, meets nothing
- the camera came forward for the wall and never looked through one
- the kerb was climbed and left without a hop
- the ramp was walked up and the gap jumped
- a wall stops a walker and lets it slide along
- something was drawn

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 361 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 268 |
| [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections) | the file `assets/levels/LVL_Bumps.gltf` |
| [Aim assist](aim.md#aim-assist-1) | `FollowCamera` at `src/lib.rs` line 116 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/levels/LVL_Bumps.gltf` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 167 |
| [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 464; `Rotate` at line 340 |
| [Your own properties](blender-properties.md#your-own-properties) | `Properties` at `src/lib.rs` line 464 |
| [A camera that follows](camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 116 |
| [The character controller](characters.md#the-character-controller-1) | `Character` at `src/lib.rs` line 317; `.walk` at line 392 |
| [Characters moved by intent](characters.md#characters-moved-by-intent) | `Character` at `src/lib.rs` line 317 |
| [Level collision from Blender](#level-collision-from-blender) | `Collision` at `src/lib.rs` line 82; `.ground` at line 393 |
| [Rays](#rays) | `.ray` at `src/lib.rs` line 754 |
| [Colliders and layers](#colliders-and-layers) | `Collider` at `src/lib.rs` line 323; `Shape` at line 683; `Overlaps` at line 457; `OverlapStarted` at line 458; `OverlapEnded` at line 459 |
| [Trigger zones](#trigger-zones) | `"Trigger"` in `assets/levels/LVL_Bumps.gltf`; `OverlapStarted` at `src/lib.rs` line 458; `OverlapEnded` at line 459 |
| [The `Trigger` property](#the-trigger-property) | `"Trigger"` in `assets/levels/LVL_Bumps.gltf` |
| [The `Layers` property](#the-layers-property) | `"Layers"` in `assets/levels/LVL_Bumps.gltf` |
| [The `Mask` property](#the-mask-property) | `"Mask"` in `assets/levels/LVL_Bumps.gltf` |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 368 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 370; `GamepadButton` at line 407 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 376 |
| [Spawn points](levels.md#spawn-points-1) | `SpawnPoint` at `src/lib.rs` line 311 |
| [The `SpawnPoint` property](levels.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Bumps.gltf` |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 278; `Camera3d` at line 352 |
| [Materials](models.md#materials) | `.double_sided` at `src/lib.rs` line 285 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 646 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`Character`](reference.md#character), [`ClearColor`](reference.md#clearcolor),
  [`Collider`](reference.md#collider), [`Collision`](reference.md#collision),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`OverlapEnded`](reference.md#overlapended),
  [`OverlapStarted`](reference.md#overlapstarted),
  [`Overlaps`](reference.md#overlaps), [`Properties`](reference.md#properties),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Rotate`](reference.md#rotate),
  [`Scenes`](reference.md#scenes), [`Shape`](reference.md#shape),
  [`SpawnPoint`](reference.md#spawnpoint), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/bumps/assets/`. The build converts them ([Assets and
  file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/bumps/src/lib.rs`; `assets/levels/` holds one scene file, written by hand, with
the two triggers.

#### See also

- Guide: [Collision and movement](collision.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `sweeps` example

#### What it shows

Collision for things that move: a ball bounced round a small level and a capsule that
walks into a step and slides along a beam, each swept so that it never passes through. The
work the questions were is on screen.

#### Picture

![The example sweeps on screen](images/examples/sweeps.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sweeps --run` |
| In a browser | `./x web sweeps --run` |
| On a console | `./x ps2 sweeps --release --run` |
| Its checks | `./x pc sweeps --test`, `./x web sweeps --test`, `./x ps2 sweeps --release --test` |

#### Controls

Left stick or d-pad: walk the capsule. In a test and on a console a script plays the first
seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 240 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 156 |
| [Level collision from Blender](#level-collision-from-blender) | `Collision` at `src/lib.rs` line 121 |
| [Sweeps: things that move](#sweeps-things-that-move) | `.sweep_ball` at `src/lib.rs` line 259; `.sweep_capsule` at line 318; `.overlap_ball` at line 274; `SweepHit` at line 149 |
| [Debugging tools](debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 164; `DebugDraw` at line 370 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 281 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 283 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 291 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 206; `Camera3d` at line 231 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 407 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Collision`](reference.md#collision),
  [`CollisionStats`](reference.md#collisionstats), [`Color`](reference.md#color),
  [`DebugDraw`](reference.md#debugdraw), [`DebugPlugin`](reference.md#debugplugin),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`SweepHit`](reference.md#sweephit), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/sweeps/src/lib.rs`.

#### See also

- Guide: [Sweeps: things that move](#2b-sweeps-things-that-move)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
