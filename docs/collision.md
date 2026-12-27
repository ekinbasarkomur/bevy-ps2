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
| Edges to grab, low walls to vault, high ones to hang from | [`Ledges`](reference.md#ledges), [`vault_check`](reference.md#vault_check) ([section 2d](#2d-grab-points-and-vaulting)) | the ledges in the squares near the point |
| Hanging from a ledge, along it, up to the next, over the top | [`Climb`](reference.md#climb), with the body on a [`Spring`](reference.md#spring) ([section 2e](#2e-climbing-the-body-on-a-spring)) | a sweep a frame; a few tests when the hands move |
| A body that falls limp, is dragged and gets up; a rope or a chain | [`Ragdoll`](reference.md#ragdoll), from your own [`RagdollBody`](reference.md#ragdollbody) ([section 2f](#2f-ragdolls-ropes-and-chains-points-and-sticks)) | 0.8 ms a step for 17 points on a console; nothing while it sleeps |
| Pick-ups, hits, "what is near me" | [`Collider`](reference.md#collider), [`Overlaps`](reference.md#overlaps) | once a frame, see [Costs](#6-costs-and-limits) |
| A shot or a crosshair that says which entity it hit; a punch or a blade's reach | [`Overlaps::first_hit`](reference.md#hit-queries), [`View::aimed_at`](reference.md#hit-queries), `hits_in_capsule` ([section 3b](#3b-hit-queries-shots-aiming-and-swings)) | the colliders whose boxes the question crosses |
| A place that does something when walked into | a `Trigger` property in Blender | one more collider |
| A player that walks on the level | [`Character`](reference.md#character) | two or three lookups a frame |
| Guards, turrets and cameras that see, by a component; the ground under a crate or a shadow | [`LineOfSight`](reference.md#lineofsight), [`GroundProbe`](reference.md#groundprobe) ([Seeing and sensing](sight.md)) | a line a look; nothing in a game without one |
| Characters walked by the engine from what they want (a player, guards, a crowd), with a state and messages to read | [`MoveIntent`](reference.md#moveintent) ([Moving by intent](#moving-by-intent-components)) | the walks, and nothing in a game without one |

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
for you when it is given the level. And the first one, with a range, a cone, a memory
and a message when it changes, is the [`LineOfSight`](sight.md) component: a guard
needs no ray of its own.)

These rays see the level only. For "did the shot hit an enemy, and which one", ask
[`Overlaps::first_hit`](#3b-hit-queries-shots-aiming-and-swings): the same ray against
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

## 2d. Grab points and vaulting

A **ledge** (a grab point) is an edge a character can take hold of: where a floor that
can be stood on meets a wall below it. The asset converter finds them in a level's
`COL_` collection while it converts it, by this rule:

- the floor on top faces up (within about 37° of level) and the wall below is
  upright (within about 20°), and they share the edge;
- the ground in front of the wall is at least 0.5 m below the edge (lower is a step,
  which a character walks up);
- there is 1.8 m of room above the floor, 0.3 m in from the edge (a ledge under a low
  roof is none: there is nowhere to climb to);
- what is left is at least 0.3 m long.

It writes them at the end of the file, square by square of the ground (4 m squares),
after the collision cell, where the scene loader stops reading, and prints how many it
found:

```text
gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)
```

`./x pc <game> --report` lists the count for each `COL_` file. In Blender, `NoGrab` on
an object of the `COL_` collection keeps its edges from ever being ledges, and `Ledge`
makes the open edges of its floors count too (a plank with no sides of its own); see
[From Blender to the PS2](BLENDER.md#grab-points). The converter's options
`--ledge-top`, `--ledge-wall`, `--ledge-length`, `--ledge-drop`, `--ledge-headroom` and
`--ledge-cell` change the rule (numbers as in [`LedgeRules`](reference.md#ledgerules)).

In the game, read them once when the level has loaded, and ask about them as the
character moves:

```rust
#[derive(Resource)]
struct Grabs(Ledges);

// Once, when the level has loaded: its COL_ file is read again for them (a level made
// in code: Ledges::find(&collision, &LedgeRules::default()), by the same rule).
commands.insert_resource(Grabs(Ledges::load("Island")));

// The ✕ button: vault, grab, or an ordinary jump.
if pad.just_pressed(GamepadButton::South) {
    match vault_check(collision, &grabs.0, feet, facing, &Climber::default()) {
        // Waist to chest high, with room to land: a short arc to vault.over_to (on top,
        // or beyond a fence: vault.onto says which).
        Some(LedgeMove::Vault(vault)) => {}
        // Higher, up to 2.3 m above the feet: hang with the feet at grab.hang, the hands
        // at grab.hands; grab.up_to is where to stand after climbing up, if there is room.
        Some(LedgeMove::Grab(grab)) => {}
        None => {}
    }
}

// While hanging or climbing: the ledges within an arm's reach of the hands.
for near in grabs.0.near(hands, 0.6) { /* near.point, near.normal, near.along */ }
```

`vault_check` takes the nearest ledge the character faces (within 60°) and can reach
(its radius plus half a metre along the ground). A [`Climber`](reference.md#climber)
says how big the character is and what it can reach; the default is 1.8 m tall and
vaults ledges 0.5 to 1.3 m above its feet. It is a pure function: it moves nothing,
and the move itself (an arc, hanging, pulling up) is the game's.

`Ledges::near` looks only at the squares within its reach and allocates nothing. A
game that never asks pays nothing: the scene loader does not read them, so they are
not in memory and none of this code is in the program; only its `COL_` files are a
little larger on the disc (under 2 KB in each example's level). With the `debug` feature,
`DebugDraw::ledges(&ledges, centre, reach, colour)` draws the ledges near a point, each
with a tick out of its wall.

`examples/ledges` walks a character along a row of blocks made in code: it vaults a
fence and a low block, grabs a high one, hangs and pulls itself up, and finds no ledge
on a block under a low roof.

```sh
./x pc ledges --test     # or: ./x web ledges --run
```

**Not yet:** ledges on things that move.

## 2e. Climbing: the body on a spring

Once a character hangs from a ledge (a [`Grab`](reference.md#grab) from
`vault_check`), a [`Climb`](reference.md#climb) moves it: along the ledge hand over
hand, up to a ledge above, over the top onto the floor, or off it. The game keeps the
`Climb` in its own component, hands it the controls once a frame, and puts the
character where it says:

```rust
// ✕ pressed while walking, with a ledge to grab in front:
if let Some(LedgeMove::Grab(grab)) = vault_check(collision, &ledges, feet, facing, &rules.body)
    && let Some(climb) = Climb::start(&grab, collision, &ledges, feet, &rules)
{
    player.climb = Some(climb);
}

// Every frame while climbing:
let input = ClimbInput {
    side: stick.x,             // along the ledge: + is the character's right
    up: stick.y,               // with ✕: reach for a ledge above (and to the side)
    jump: pad.just_pressed(GamepadButton::South), // ✕: pull up, or reach
    let_go: pad.just_pressed(GamepadButton::West), // □: let go
};
match climb.update(collision, &ledges, input, &rules, STEP) {
    ClimbState::ClimbedUp => { /* walking again, standing at climb.feet() */ }
    ClimbState::Dropped => { /* falling from climb.feet(), at climb.velocity() */ }
    _ => {} // Hanging, Shuffling, ReachingUp, PullingUp: pick the animation by it
}
transform.translation = climb.feet();
hand_ik.targets = climb.hands().map(Some); // the arms, with HandIk
```

**The body on a spring.** The hands hold a point of the ledge. From it the place the
feet should hang is worked out: `hands_up` below the hands and a radius out from the
wall (pushed further out, up to half a metre, if something sticks out of the wall
below; standing on a floor between, if the ledge is low). The body is pulled there by
a [`Spring`](reference.md#spring), a critically damped one: it gets there as fast as
it can without ever swinging past, and the same however long the frames are (the
spring's exact solution is used, not a step-by-step sum, so a stiff spring or a long
frame cannot make it blow up). So when the hands move, along the ledge or up to the
next one, the body follows smoothly and a little behind. Each move of the body is swept
through the level as a capsule and slides along what it touches. Pulling up is the same
spring in two parts: up beside the wall until the feet are above the edge, then in onto
the floor (`Grab::up_to`).

**Along the ledge.** The converter cuts long ledges into pieces where its 4 m squares
meet; at the end of a piece the hands go on to one that carries on from it (within
`join`, facing the same way, at the same height). At the real end of a ledge, or where
there is no room for the body further on, the hands stop. Each hand holds the ledge
`grip` to its side of the middle, no further than the ledge's end.

**Up to the next ledge.** With the stick up and ✕, the nearest ledge above within
`reach_up` (and to the side within `reach_side`, set back into the wall by up to
`reach_in`) facing the same way, with room to hang from it, is taken: the hands move
to it on their own (faster) spring, the body follows on its spring, and the state is
`ReachingUp` until it has arrived. The stick to one side aims the reach that way. By
the converter's rule a ledge needs 1.8 m of room above it, so two ledges straight above
one another within an arm's reach do not happen; a ledge above is beside the one held,
or set back.

**What it costs.** No allocation. A frame of hanging still is two spring steps and one
capsule sweep; moving along a ledge adds a lookup of ledges and up to seven capsule
tests (room to hang), and reaching up a lookup and a few tests for each ledge near.
On the PC `examples/climb` measured at most 8 µs a frame in a release build; on a
console it is expected to be well under 0.1 ms, not measured. A game without a `Climb`
has none of its code: it is plain data and a method, no system.

`examples/climb` has a figure grab a shelf on a wall, let go, grab it again, move along
it across the cut between two pieces, reach up and across to the top of the wall, and
pull itself up, with its hands held to the ledge by [`HandIk`](reference.md#handik).
Its checks: the body never passes where its spring pulls it (within 1 mm), the hands
are on the ledge while hanging (1 cm), the figure's hands where the climb put them
(3 cm), and it ends standing on top.

```sh
./x pc climb --test     # or: ./x web climb --run
```

**Not yet:** climbing down from a floor onto a ledge below; round corners (the hands
stop where a ledge turns); jumping from ledge to ledge across a gap; freeing one arm to
act. The body hangs straight down from the hold: it does not swing.

## 2f. Ragdolls, ropes and chains: points and sticks

A [`Ragdoll`](reference.md#ragdoll) is a body of points held together by sticks: a
character that goes limp, falls down the stairs and lies where it lands; a rope; a
chain. Each step every point moves on by its own speed and gravity (Verlet's method:
the speed is where the point is now less where it was a step ago), is stopped by the
level, and the sticks pull the points back to their distances. On a character, the
points then turn the bones of its scene.

**The body is your data.** The engine knows no skeleton. You hand it a
[`RagdollBody`](reference.md#ragdollbody): where the points are at rest and how big each
is; the sticks; and, if the body has them, a trunk, hinges and bones. Any number of each,
up to fixed limits (48 points, 96 sticks, 8 hinges, 16 trunk points, 24 bones), so a
step never allocates:

```rust
const BODY: RagdollBody = RagdollBody {
    points: &REST,           // [Vec3; N], the body's own space: feet at the origin
    radii: &RADII,           // [f32; N], metres
    sticks: &STICKS,         // [(usize, usize)]: the bones first, then braces
    rigid: 29,               // the first 29 are held exactly...
    least: &LEAST,           // ...the rest only at least this share of their length
    trunk: &TRUNK,           // points held in their rest shape (empty: none)
    frame: Some(RagdollFrame::new((PELVIS, NECK), (HIP_R, HIP_L))
        .and_across((SHOULDER_R, SHOULDER_L))), // the body's up and across
    hinges: &[RagdollHinge::new(HIP_L, KNEE_L, ANKLE_L, Vec3::Z) /* , ... */],
    bones: &[RagdollBone::new("Hips", PELVIS, NECK, 0.60).side(HIP_R, HIP_L) /* , ... */],
};
```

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

**On a character:**

```rust
// Once: on the entity the scene was spawned under (the one with its AnimationPlayer).
commands.entity(hero).insert(Ragdoll::new(&BODY).in_level(level));

// Hit hard: limp from this frame's pose, moving as the character was.
ragdoll.go_limp(velocity);

// R2 held: take the point nearest the middle of the screen, and drag it.
let (from, direction) = view.screen_to_ray(Vec2::ZERO);
if let Some((point, along)) = ragdoll.nearest_to_line(from, direction, 20.0) {
    ragdoll.drag(point, from + direction * along);
}

// Getting up: pull the points into the first frame of the getting-up animation...
ragdoll.pull_to(&LYING_FRONT, place);
// ...and a moment later give the bones back to it.
ragdoll.stop();
player.play(get_up_front);
```

Going limp stops the character's `AnimationPlayer` (clear an `AnimationBlend` yourself).
The job runs after the animations and blends and before [`FootIk`](reference.md#footik)
and [`HandIk`](reference.md#handik), so feet and hands placed on a limp body work on its
pose (most games turn them off while it is limp). [`settled`](reference.md#ragdoll) says
when it has lain still long enough to sleep; then it is not stepped (costs nothing) until
it is dragged, pulled or a point is moved. `points()`, `point_mut(i)` and `set_point(i,
at)` read and move the points: a game decides from them which way the body lies and
where it gets up.

For a rope that is only a rope there is also the [`Rope`](reference.md#rope) component
([Ropes, chains and cables](rope.md), `examples/rope`): one component with a length and
pins, tied to an entity that moves by `RopePin::Entity`, made in Blender by a property
and drawn by an `Instances` with no code.
[Which of the two](rope.md#rope-or-a-ragdoll-body) is on that page. A `Ragdoll` is the
one for what is not a single line, or needs points of different sizes.

**A rope or a chain** is the same with no bones, trunk or hinges: points along it, a
rigid stick between each two, the top one pinned:

```rust
let points: [Vec3; 13] = core::array::from_fn(|i| top - Vec3::X * (0.25 * i as f32));
let links: [(usize, usize); 12] = core::array::from_fn(|i| (i, i + 1));
let body = RagdollBody { points: &points, radii: &[0.05; 13], sticks: &links, rigid: 12,
                         ..RagdollBody::NONE };
let mut chain = Ragdoll::at_rest(&body, Transform::IDENTITY).in_level(level);
chain.pin(0, true);   // its top stays where it is; move it with set_point
chain.rounds = 24;    // a hanging chain carries its weight on its top link
```

The body is copied into the component, so it can be made in code at run time like this
one. Draw what you like at `points()`: a box a link, a line, a strip of quads.

**The settings** are fields, with defaults for a person of 17 points at 50 steps a
second: `gravity` (20 down), `air_keep` (0.995 of a point's speed kept a step),
`touch_keep` (0.7 after touching the level), `slide_keep` (0.55 along a surface hit),
`grip` (a point touching the level that would move less than 4 mm along it stays put),
`rounds` (6 over the sticks a step), `step_time` (0.02 s), `max_steps` (2 a frame),
`still_speed` (0.1 m/s, smoothed over about ten steps) and `sleep_after` (1 s),
`settle_keep` (0.8 extra kept a step once nearly still), `drag_pull` (0.35 of the way to
the drag a step), `pull_share` (0.25 into a pose), `grab_radius` (0.5 m).

**How each step goes.** Every point moves by its speed and gravity, and is pulled and
dragged where asked; a point whose move enters the level stops where it touched, losing
its speed into the surface and some along it. Where it touched is kept as a plane. Then
six rounds: the sticks, the hinges, the trunk, and every point that touched put back
outside its plane, so the body fits itself round the level as it goes. Whatever the
sticks pushed into the level elsewhere is swept back out, sliding along what it touches
(a hand pulled across the edge of a step goes up its face and over, instead of holding
the forearm stretched round the corner). A body pulled into a pose slides the same way
when its first move meets the level, so feet lying on a step come over its edge. The
grip, and a last round.

**What it costs and how well it holds** (measured on a PC, Apple M-series, release
build; `examples/ragdoll` and the engine's `many_throws` test, which throws a person
down four steps forty ways). A step of the 17-point figure takes 6 µs (mean). Thrown
down the steps, a body came to rest in 250 steps (median; 483 for nine in ten, 908 the
worst), with no point more than 1 cm in the level on all but 56 of 11,000 frames. At rest every rigid stick was within 1 % of its length
(0.71 % the worst). **While it tumbles they are not**: 5 % off in the median throw and up
to 15 % for a moment, where the level and the body's shape disagree (a rigid trunk lying
across the edge of a step on more points than it can rest on); the bones follow the
points, so a limb can look a few centimetres off its joint mid-fall. More `rounds` help
little (12 rounds: 3.6 % median).

**On a console** (`examples/ragdoll`, a 17-point figure falling onto the steps and lying
there, 200 steps timed): 816 µs a step, 1 033 µs the worst; a PAL frame has 20 000. Where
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

`examples/ragdoll` has a figure of boxes go limp at the top of four steps, tumble down,
come to rest, be dragged up by its head, be let go, and be pulled back to its feet where
its animation takes over; beside it a chain swings down from a pin and comes to hang.
It runs on the TV's frames (`Clock::Frame`), so the fall is the same in every run. Its
checks: it settles in time, no point goes into the level, sticks within 1 % and bones
on their points at rest, the pull ends within 5 cm of the pose, and the chain hangs with
its links kept.

```sh
./x pc ragdoll --test     # or: ./x web ragdoll --run
```

**Not yet:** cloth (points and sticks in a sheet work, but nothing draws one); a stick
that collides along its length (only points touch the level, so a thin rail can pass
between two points); colliding with other ragdolls or with colliders; a body that is
only partly limp (an arm hanging from a living character).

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

## 3b. Hit queries: shots, aiming and swings

The overlap pass knows where every collider is. Ask it what a line, a moving ball, a
ball or a capsule meets among them, and whose they are. `examples/targets` aims, shoots
and swings with all of it:

```sh
./x pc targets --test    # or: ./x web targets --run, ./x ps2 targets --release --run
```

| Question | Method on [`Overlaps`](reference.md#overlaps) | Answer |
|---|---|---|
| The first collider along a ray | `ray_colliders(from, direction, reach, filter)` | [`ColliderHit`](reference.md#hit-queries): entity, distance, point, normal |
| The first collider a moving ball meets | `sweep_ball_colliders(from, to, radius, filter)` | `ColliderHit` |
| The first thing at all, the level or a collider | `first_hit(Some(&collision), from, direction, reach, filter)`, `first_ball_hit(...)` | [`FirstHit`](reference.md#hit-queries): `Level(Hit)` or `Collider(ColliderHit)` |
| What is under the crosshair | [`View::aimed_at`](reference.md#hit-queries)`(&overlaps, Some(&collision), reach, filter)` | `FirstHit` |
| Aim assist: a target near the crosshair draws the aim on | [`Assist::help`](reference.md#hit-queries)`(eye, yaw, pitch, targets, Some(&collision), seconds)` (not on `Overlaps`) | [`AssistHelp`](reference.md#hit-queries): a turn, a stick slow-down, which target |
| Every collider in a ball (a punch, a blast) | `hits_in_ball(centre, radius, filter, &mut list)` | the entities, in `list` |
| Every collider along a capsule (a blade, a swing) | `hits_in_capsule(a, b, radius, filter, &mut list)` | the entities, in `list` |

A [`HitFilter`](reference.md#hit-queries) says what the question sees: the layers in its
`mask`, never the entity it `skip`s (the shooter, whose own collider the shot starts
inside), and triggers only if asked (`with_triggers`): a shot passes through a trigger.

```rust
const ENEMY: u16 = 2;
const CRATE: u16 = 4;

/// L2 held and R2: shoot whatever is under the crosshair. (`Health` is the game's own
/// component: `struct Health(i32)`.)
fn shoot(view: Res<View>, overlaps: Res<Overlaps>, level: Res<Level>,
         player: Single<Entity, With<Player>>, mut enemies: Query<&mut Health>) {
    let filter = HitFilter::mask(ENEMY | CRATE).skipping(*player);
    match view.aimed_at(&overlaps, Some(&level.0), 60.0, filter) {
        Some(FirstHit::Collider(hit)) => {
            if let Ok(mut health) = enemies.get_mut(hit.entity) {
                health.0 -= 10;
            }
        }
        Some(FirstHit::Level(hit)) => { /* a spark at hit.point, along hit.normal */ }
        None => {} // the sky
    }
}

/// R2 without aiming: a blade from the hilt to the tip, each frame of the swing.
fn swing(overlaps: Res<Overlaps>, mut blades: Query<(&Blade, &mut HitOnce)>,
         mut found: Local<Vec<Entity>>) {
    for (blade, mut struck) in &mut blades {
        overlaps.hits_in_capsule(blade.hilt, blade.tip, 0.15, HitFilter::mask(ENEMY), &mut found);
        for &enemy in found.iter() {
            if struck.first_time(enemy) {
                // damage it: once this swing, though the blade is in it for several frames
            }
        }
    }
}
```

### A swept blade

A blade in a swing is a line from the hilt to the tip that turns a long way between two
frames: at the tip, often further than the blade is thick. Asking only along the blade
where it is now misses what the tip passed through between the frames. Ask twice each
frame, with one `HitOnce` for the whole swing so that a target met by both questions, or
on several frames, counts once:

1. along the blade now, hilt to tip;
2. along the path of the tip, from where it was last frame to where it is now.

```rust
#[derive(Component)]
struct Sword {
    /// The frame the swing began; `None` when the sword is not swinging.
    swinging: Option<u32>,
    /// The tip last frame, for the second question.
    last_tip: Vec3,
    struck: HitOnce,
}

const EDGE: f32 = 0.1; // half the blade's thickness, metres

fn swing(overlaps: Res<Overlaps>, stats: Res<FrameStats>,
         mut swords: Query<(&mut Sword, &GlobalTransform)>,
         mut enemies: Query<&mut Health>, mut found: Local<Vec<Entity>>) {
    for (mut sword, hand) in &mut swords {
        let Some(began) = sword.swinging else { continue };
        let hilt = hand.translation();
        let tip = hand.transform_point(Vec3::new(0.0, 0.0, -1.2)); // a 1.2 m blade
        if stats.frame == began {
            sword.struck.reset();     // a new swing: nobody struck yet
            sword.last_tip = tip;     // no path on the first frame
        }
        let filter = HitFilter::mask(ENEMY);
        for (a, b) in [(hilt, tip), (sword.last_tip, tip)] {
            overlaps.hits_in_capsule(a, b, EDGE, filter, &mut found);
            for &enemy in found.iter() {
                if sword.struck.first_time(enemy)
                    && let Ok(mut health) = enemies.get_mut(enemy)
                {
                    health.0 -= 25;
                }
            }
        }
        sword.last_tip = tip;
    }
}
```

The path of the tip is a straight line, while the tip really moves round an arc. For a
blade that turns more than about a quarter turn in one frame, ask along two or three
points of the arc instead (the hilt plus the blade's direction turned part of the way).
The swing in `examples/targets` (`swing`) is this, with its checks: the two crates in
front are hit once each, the one behind not at all.

You do not have to write this yourself. A [`Hitbox`](reference.md#hitbox) component on
the blade does it each frame (swept, once a target a swing, switched on by the attack
animation's events), carries the damage and sends a message for each hit; a
[`Projectile`](reference.md#projectile) does the same for a ball in flight. See
[Hits: hit areas, damage and projectiles](hits.md). The queries on this page are what
they use underneath, and stay for questions of your own.

### Aim assist

[`Assist`](reference.md#hit-queries) helps a pad aim: a target near the middle of the
screen draws the aim onto itself, a share of the angle each frame, and the stick turns
more slowly over it. It is not a lock: the target is chosen anew each frame, and turned
further away than its cone, the aim is let go. Every number is a setting:

| Field | Default | What it is |
|---|---|---|
| `cone` | 0.12 | How far from the middle a target pulls: the angle (radians) between the view and the line to it |
| `pull` | 6.0 | How quickly: this many times the frame's length of the angle that is left, each frame. Never past the target |
| `slow` | 0.6 | The stick's speed over a target, as a share of its usual speed |
| `reach` | 50.0 | The furthest a target pulls, metres |
| `prefer` | `AssistPrefer::Centre` | With more than one target in the cone: the one nearest the middle, or `AssistPrefer::Nearest`, the nearest in metres |

`Assist::help` is a plain function: it keeps nothing between frames and allocates
nothing. It works with any camera that keeps the way it is **told** to look as a yaw
(radians about the upright axis, 0 looking along −z, more turning left) and a pitch
(radians above level), with the eye those angles put it at:

```rust
const ASSIST: Assist = Assist { cone: 0.12, pull: 6.0, slow: 0.6, reach: 40.0,
                                prefer: AssistPrefer::Centre };

fn aim(time: Res<Time>, level: Res<Level>, mut look: ResMut<Look>,
       enemies: Query<&GlobalTransform, With<Enemy>>) {
    let points = enemies.iter().map(|enemy| enemy.translation() + Vec3::Y * 1.2); // the chest
    let help = ASSIST.help(look.eye, look.yaw, look.pitch, points, Some(&level.0), time.delta_secs());
    look.yaw += help.turn.x;
    look.pitch += help.turn.y;
    look.stick_speed = TURN_SPEED * help.slow;
    look.on_target = help.target.is_some(); // e.g. a crosshair that changes colour
}
```

Give it the angles the camera is told to have, not the way the drawn view looks. A
camera that eases (or springs) towards its angles lags behind them; a pull measured from
the lagging view keeps pulling after the angles are already on the target, goes past and
swings back. With the commanded angles the gap only ever shrinks.

A [`FollowCamera`](reference.md#followcamera) does that sum itself:
`FollowCamera::assist((target, facing), points, Some(&level), &ASSIST, seconds)` works
out where the camera is told to be (its `yaw`, `pitch` and aiming place round the
target, not where its easing has it yet) and answers in the camera's own terms: add
`turn.x` to its `yaw` and `turn.y` to its `pitch`, and multiply its `turn_speed` and
`tilt_speed` by `slow`. A `Swing::Free` camera keeps its yaw only while it aims, so it
gets no help before that.

With a level, a target behind a wall does not pull (one ray to the best candidate, not
one to every target). `examples/targets` uses it while aiming, with checks: a target
outside the cone leaves the aim where it is, one inside draws it on, closer each frame
and never past.

`examples/aim` shows the assist alone: a view turned with the right stick (the mouse on
a PC), five targets near and far, one of them behind a wall. ✕ switches the assist on and
off, □ switches `prefer` between `Centre` and `Nearest`, and the screen says which
target helps, the turn and the stick's slow-down. Its checks, played by a
[`Recording`](reference.md#recording): outside the cone nothing moves; inside, the view
closes on the target every frame and never passes it; the target behind the wall never
pulls (without the level it would); from one place between two targets `Centre` takes
the far one nearer the middle and `Nearest` the near one; with the assist off nothing
moves. Not run on a console yet.

### Aim assist by property

The usual way, with no list of targets anywhere: put a component on what may be aimed
at, another on the camera, and read the help off the camera.

| Component | On | What it is |
|---|---|---|
| [`AimTarget`](reference.md#aim-assist-by-property) `{ priority, offset }` | anything that may be aimed at | `priority` (0) is added to its score, times the camera's `priority` setting; `offset` (zero) is where on it to aim, in its own space (a figure's chest) |
| [`AimAssist`](reference.md#aim-assist-by-property) `{ assist, from, priority, stick, level }` | the camera, or any entity that aims | the `Assist` settings; where it looks from; what a step of priority adds (1.0); the lead the last target keeps (0.25); a level whose walls hide targets |
| [`AimHelp`](reference.md#aim-assist-by-property) `{ turn, slow, target }` | added with `AimAssist` | this frame's help: add `turn` to the yaw and pitch, multiply the stick by `slow`; `target` is the entity |

```rust
// In Blender: the custom property AimTarget on each enemy, AimHeight = 1.2. Once:
app.property::<AimTarget>("AimTarget");
// Or in code: commands.spawn((enemy, AimTarget { offset: Vec3::Y * 1.2, ..default() }));

commands.spawn((Camera3d::default(), Transform::default(), Look::default(),
                AimAssist { level: Some(level), ..default() }));

fn look(mut cameras: Query<(&AimHelp, &mut Look, &mut Transform)>) {
    for (help, mut look, mut transform) in &mut cameras {
        look.yaw += help.turn.x;
        look.pitch += help.turn.y;
        look.stick_speed = TURN_SPEED * help.slow;
        transform.rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
    }
}
```

Every frame, after `Update`, the engine takes each `AimAssist`, looks at every entity
with an `AimTarget` and a `GlobalTransform`, and writes its `AimHelp`; the game reads
it in the next `Update`. Taking `AimTarget` off an entity (it died, it became a friend)
stops its help at once; taking `AimAssist` off a camera sets its `AimHelp` back to
`AimHelp::NONE`. A game that never makes an `AimAssist` has none of this code.

**Where it looks from** (`from`): `AimFrom::Transform` (the default) is the entity's
own place and the way its −z axis points: right for a camera whose transform is set
from its angles each frame. A camera that eases towards its angles should give the
angles it is told to have instead, each frame: `AimFrom::Angles { eye, yaw, pitch }`
(why: see above).

**How the target is chosen.** Each target in the cone has a score: its closeness, from 0
at the edge of the cone to 1 dead centre (with `prefer: Nearest`, from 0 at `reach` to 1
at the eye), plus its `priority` times the camera's `priority`, plus `stick` if it is
the one that helped last frame. The highest score helps.

- **Priority.** With the camera's `priority` at 1, a target of priority 1 beats one of
  priority 0 anywhere in the cone: a boss before its guards, an enemy before a crate
  (give crates −1). At 0.2, priority only settles targets about equally close.
- **Stickiness.** Two targets side by side, the view between them: without a lead the
  help goes to whichever is a hair nearer the middle, and a small shake of the stick
  flips it every frame (the turn jerks one way, then the other). With `stick` = 0.25 the
  one that has the help keeps it until another is clearly nearer, a quarter of the cone.
  0 switches it off.

Underneath is [`Assist::help_scored`](reference.md#hit-queries)`(eye, yaw, pitch,
targets, level, seconds)`, whose targets are points with a bonus each: `Assist::help`
with priorities and leads of your own, for a game that keeps its own list.

`examples/aim-targets` loads a small range made by a script, as Blender would export
it: five objects with the property `AimTarget`, one higher (`Boss`, `AimTarget` = 3),
one without (`Decoy`). Its checks: only the objects with the property are targets, and
the property's value is the component's; the object without it is never helped,
although it is in the cone; `Boss` wins over `Grunt` nearer the middle; while the view
shakes between two equal targets the camera keeps one, and a second aiming entity
without stickiness flips every frame; taking `AimTarget` off a target stops its help
and putting it back restores it; taking `AimAssist` off the camera sets its help to
none. Not run on a console yet.

Things to know:

- **Where the colliders are.** Where the overlap pass put them at the end of the last
  frame: the same places their `GlobalTransform`s hold during `Update`. An entity
  despawned since is still named: ask with `Query::get`, never unwrap. One spawned this
  frame is not there until the frame ends.
- **Walls.** `ray_colliders`, `hits_in_ball` and `hits_in_capsule` do not look at the
  level: a target behind a wall is still met. `first_hit` and `aimed_at` do. For a
  punch that walls should block, ask `Collision::segment` from the fist to each entity
  found.
- **A shot in a game seen from behind.** `aimed_at` starts at the camera. Fire from the
  gun towards the point it found (or the far end, when it found nothing), so that what
  is between the gun and the target is not missed.
- **A fast blade.** The tip can move further in a frame than the blade is thick. Ask
  twice: once along the blade, once from the tip's place last frame to this frame's
  ([a swept blade](#a-swept-blade)).
- **Counting each target once a swing.** [`HitOnce`](reference.md#hit-queries)
  remembers who was hit; `reset` it when a swing begins.
- **Shapes.** A box is met by the line exactly; a ball met by a box has round edges and
  corners, as it should. Hit points on a box are on its axis-aligned box (as in the
  overlap pass).
- **Cost.** Colliders are kept sorted from left to right: a question tests only those
  whose x range it crosses, then those whose box it crosses, then the shape.
  [`HitStats`](reference.md#hit-queries) counts the questions and the shapes tested
  (`examples/targets` shows them on screen); the level's part counts in `CollisionStats`.
  A game that never asks has none of this code.
- **Not yet: the surface type** (stone, grass, wood) of a level hit. It needs one byte
  per collision triangle from the converter; it waits for a game that needs it.
- **Debug drawing** (`debug` feature): `DebugDraw::first_hit(from, to, hit, colour)`
  draws a shot and where it stopped, `DebugDraw::capsule_between(a, b, radius, colour)`
  a blade.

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

A trigger that leads to another level needs no code like this: give it `LevelExit` and
`SpawnAt` properties and the engine switches the level when a
[`Traveller`](reference.md#traveller) walks in
([Level flow](levels.md#7-level-flow-by-components-and-messages)).

## 5. The character controller

[`Character`](reference.md#character) is a component that walks an entity over a
`Collision`. The entity's `Transform` is where its feet are. Each frame you say where
it wants to go and whether it jumps:

```rust
commands.spawn((Player, Character::default(), Transform::from_translation(start)));

fn walk(
    time: Res<Time>,
    scenes: Res<Scenes>,
    level: Res<Level>,
    gamepads: Query<&Gamepad>,
    mut players: Query<(&mut Transform, &mut Character), With<Player>>,
) {
    let (Ok((mut at, mut character)), Some(collision), Some(gamepad)) =
        (players.single_mut(), scenes.collision(level.0), gamepads.iter().next())
    else {
        return;
    };
    let stick = gamepad.left_stick();
    let velocity = Vec3::new(stick.x, 0.0, -stick.y) * 4.5; // metres a second
    let jump = gamepad.just_pressed(GamepadButton::South);
    at.translation = character.walk(collision, at.translation, velocity, jump, time.delta_secs());
    if at.translation.y < -10.0 {
        // Over a hole it falls for ever: what a fall means is the game's business.
        at.translation = start;
        character.rising = 0.0;
    }
}
```

What it does, in this order: moves sideways and is pushed back out of walls (so it
slides along them); starts a jump if asked and standing; falls; and lands on the floor
under its feet. `character.grounded` says whether it stands, `character.rising` how
fast it is going up.

| Field | Default | |
|---|---|---|
| `radius` | 0.35 | Half its width: a ball at waist height is what walls feel |
| `waist` | 0.65 | How far above the feet that ball's middle is |
| `height` | 1.7 | A ceiling this far above the feet stops a jump |
| `step` | 0.3 | A ledge this high is stepped onto, and one this far down is walked off without a hop |
| `max_slope` | 60 | Degrees from level. Steeper ground is a wall: it cannot be walked up, and a character that lands on it slides off |
| `gravity` | 20 | Metres a second lost each second |
| `jump` | 7.5 | Metres a second upwards when a jump starts: `jump² / (2 × gravity)` is how high it goes |

Its limits, so you can build levels around them:

- Walls are felt by the one ball (with the default shape; a
  [capsule](#a-capsule-crouching-and-a-ledge-guard) feels them from the feet to the
  head). A wall lower than `waist − radius` is not felt (keep
  `step` at least that high, or the character walks into a ledge it cannot climb), and
  neither is a beam above `waist + radius`: it walks under it whatever its `height`.
- It does not see `Collider`s, moving platforms or other characters.
- It walks on one `Collision`. A level from a file cannot have triangles added to it,
  so walls a game makes in code beside such a level are a second `Collision`: after
  `walk`, push the character's waist out of that one too
  (`second.push_out(feet + Vec3::Y * character.waist, character.radius)`, and take its
  `x` and `z`). That gives walls, not floors to stand on, and the follow camera's
  `walls` minds only the collision it was given. `examples/gleamway` does this for
  its gate.
- A frame longer than a twentieth of a second counts as a twentieth, and a slope must
  not rise more than `step` in one frame's walk: at 4.5 m/s and 50 frames a second
  that is any slope up to 73°.

`examples/hopper` (jumping across a pond), `examples/scene` and the starter from
`./x new` all move this way. To have the engine make these calls for you, from a
component that says what the character wants, see
[Moving by intent](#moving-by-intent-components) below.

### A capsule, crouching and a ledge guard

Four more fields, each off unless you set it, so a character made as above moves
exactly as it always did:

```rust
Character {
    shape: CharacterShape::Capsule, // feel the level with a capsule from feet to head
    max_drop: Some(1.0),            // do not walk off a drop of more than a metre
    crouch_height: 1.0,             // how tall it is crouched
    ..Character::default()
}
```

| Field | Default | |
|---|---|---|
| `shape` | `CharacterShape::Ball` | `Ball`: the ball at the waist, as above. `Capsule`: an upright capsule `radius` wide from the feet to `height`, moved by [sweeps](#2b-sweeps-things-that-move) |
| `max_drop` | `None` | The ledge guard: `Some(metres)` refuses a step that would drop the feet more than that, or over nothing |
| `crouching` | `false` | Set by [`crouch`](reference.md#character): `crouch_height` is then how tall it is |
| `crouch_height` | 1.0 | How tall it is while crouching |
| `held_at_ledge` | | Read it: whether the ledge guard held the character back in the last walk |

**The capsule** moves in the three stages of Bullet's character controller: up by
`step` (a ceiling stops it sooner), forward with up to four sweeps that slide along
what they touch (up a slope it can walk on, along a wall), then down by what it went up
plus a step to find the floor. If the raised move is blocked and the move without the
step goes further (a crouched character under a beam), it takes that one. Unlike the
ball it feels a low wall and a beam at head height, and a sweep cannot pass through a
thin wall however fast it goes. Its round bottom rests on the edge of a ledge until its
middle is well past it, so on an edge its feet are a little below the floor; without a
ledge guard it then slides off. It costs about five times what the ball costs (measured
on a PC, below).

**Crouching**: `character.crouch(collision, feet, held)` crouches while `held` is true
and, when it is let go, stands up only if a capsule a little narrower than the
character fits from above its steps to its full `height`
([`overlap_capsule`](#2c-the-nearest-surface-and-overlaps)). Under a low roof it stays
down. A jump while crouched stands it up first if there is room, and is not made if
there is not. Read `character.crouching` to choose the speed and the animation;
`current_height()` is how tall it is now. Both shapes crouch: the ball's ceiling test
then stops at `crouch_height`, the capsule is that tall.

**The ledge guard** looks at the floor under where the feet would go, from a step above
where they are. A walk that would put them over a drop deeper than `max_drop`, or over
nothing, is refused; the part of the move along x, and then along z (the larger first),
is tried instead, so a character pushed at an edge along one of the level's axes
slides along it. On an edge at an angle to the axes it stops rather than slides. A jump
is never held back, nor is a character already in the air.

```rust
let crouched = character.crouch(collision, at.translation, gamepad.pressed(GamepadButton::East));
let speed = if crouched { 2.5 } else { 4.0 };
at.translation = character.walk(collision, at.translation, velocity * speed, jump, seconds);
if character.held_at_ledge { /* a sound, a wobble */ }
```

`examples/walker` uses all three.

**What a walk costs**, measured on a PC (Apple M4, release build, `cargo test -p
bevy_ps2 --release -- --ignored --nocapture what_a_walk_costs`; a level of twelve
triangles, back and forth over a kerb and against a high step): the ball about 0.1 µs a
walk, the capsule about 0.5 µs; the ledge guard adds one floor lookup (and, when it
refuses, one or two more moves). On the console: expected, not measured. A capsule
walk is three to six sweeps and up to two floor lookups; `CollisionStats` counts them
([Costs and limits](#6-costs-and-limits)).

### Moving by intent (components)

The block above (read the stick, turn it by the camera, choose a speed, crouch, walk,
face the way it goes) is the same in every game on foot. With a
[`MoveIntent`](reference.md#moveintent) on the entity the engine does it: the game
only says what the character *wants*, and nothing in the game calls `walk`. (In a 2D
game on a tile map the same idea is [`Move2d`](2d.md#8-a-body-on-a-tile-map).)

```rust
commands.spawn((Player, MoveIntent::default(), Transform::from_translation(start)));

fn control(gamepads: Query<&Gamepad>, mut players: Query<&mut MoveIntent, With<Player>>) {
    let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    intent.wish = pad.left_stick();                         // x right, y forwards
    intent.run = pad.pressed(GamepadButton::RightTrigger);
    intent.jump = pad.just_pressed(GamepadButton::South);
    intent.crouch = pad.pressed(GamepadButton::East);
}
```

(Even this system can go: with an [action map](input.md#an-action-map), a
[`MoveFromAction`](input.md#a-character-that-walks-by-its-actions-movefromaction) on
the entity writes the intent from the player's actions, or from a guard's.)

`MoveIntent` brings a `Character` with the usual sizes, a
[`CharacterState`](reference.md#characterstate) and a `Transform` with it, unless the
entity has them. After the game's `Update` systems, and before the cameras move, each
character with an intent is crouched and walked by it (`Character::crouch` and
`Character::walk`, as above) on the level's collision.

| Field | Default | |
|---|---|---|
| `wish` | zero | Where it wants to go, as a stick says it: `x` to the right, `y` forwards, length 1 is full speed (more counts as 1). Forwards is the world's −z unless the entity has a `MoveRelativeTo` |
| `run` | `false` | At `run_speed` |
| `jump` | `false` | Start a jump if it stands. The engine takes it: it is `false` again after the move |
| `crouch` | `false` | Crouch; let go, it stands up where there is room |
| `walk_speed`, `run_speed`, `crouch_speed` | 4.0, 6.5, 2.5 | Metres a second at full stick; `MoveIntent::default().speeds(3.0, 6.0, 1.5)` sets the three |

**Which level.** With one level there is nothing to say: the level in play
([`Levels`](reference.md#levels)) is used, or else the one loaded scene that has
collision (a level from `Scenes::load_level`, or one made in code and handed over with
`Scenes::add_collision`). With several loaded at once, put a
[`WalkOn(level)`](reference.md#walkon) on the entity. While no level is found (one is
still loading, or there are two and no `WalkOn`) the character stays where it is.

**A character of your own.** Add the `Character` beside the intent to change its sizes,
make it a capsule or give it a ledge guard:

```rust
commands.spawn((
    MoveIntent::default(),
    Character { shape: CharacterShape::Capsule, max_drop: Some(1.0), ..Character::default() },
));
```

**Anyone can write it.** A guard, a companion or a sheep is the same component,
written by the game's own logic rather than from a controller. `go(direction)` wants
a direction in the world, `head_for(from, to)` wants a place and returns how far it
still is, `stop()` wants nothing:

```rust
fn chase(player: Single<&Transform, With<Player>>,
         mut guards: Query<(&Transform, &mut MoveIntent), With<Guard>>) {
    for (at, mut intent) in &mut guards {
        let far = intent.head_for(at.translation, player.translation);
        intent.run = far > 6.0;
        if far < 1.5 {
            intent.stop();
        }
    }
}
```

**Relative to the camera.** [`MoveRelativeTo(camera)`](reference.md#moverelativeto)
makes "forwards" away from the camera, along the ground. It asks where the camera has
been *told* to be, not where its eased `Transform` is ([Cameras](camera.md) says why):
for a `FollowCamera`, from its place to its target (`Swing::Free`), its `yaw`
(`Swing::Fixed`, and a free camera while it aims) or its target's back
(`Swing::Behind`); for a `FirstPerson`, its `yaw`; for any other entity, the way its
`Transform` faces.

```rust
let player = commands.spawn((Player, MoveIntent::default())).id();
let camera = commands.spawn((Camera3d::default(), FollowCamera::new(player).stick(Port::ONE))).id();
commands.entity(player).insert(MoveRelativeTo(camera));
```

**Facing.** [`FaceMovement { turn_speed }`](reference.md#facemovement) turns the
entity about the upright axis until its −z (the front of a model from Blender) points
where it wants to go, at `turn_speed` radians a second (10 unless set). Standing, it
keeps its facing.

**What it is doing: a state to read.** The engine writes a
[`CharacterState`](reference.md#characterstate) on the entity: `Idle`, `Walking`,
`Running`, `Crouching`, `Rising` or `Falling` (and `Driven`, while a
[`MoveOverride`](#moves-that-are-not-a-walk-a-dash-a-slide-a-plunge-a-push-momentum)
moves it on the ground). It is written only when it is
different, so `Changed<CharacterState>` is the moment something began, the place to
start an animation or a sound:

```rust
fn animate(mut moved: Query<(&CharacterState, &mut AnimationPlayer), Changed<CharacterState>>,
           clips: Res<Clips>) {
    for (state, mut player) in &mut moved {
        player.play(match state {
            CharacterState::Idle => clips.idle,
            CharacterState::Walking | CharacterState::Crouching => clips.walk,
            CharacterState::Running => clips.run,
            CharacterState::Rising | CharacterState::Falling => clips.jump,
            // Moved by a `MoveOverride`: the game knows which move it began.
            CharacterState::Driven => clips.roll,
        });
    }
}
```

`Walking` and `Running` are what it wants, not what it manages: pushed against a wall
it is `Walking` still. `state.airborne()` and `state.grounded()` ask for either half.
The numbers are in the `Character`, as before (`grounded`, `rising`, `crouching`,
`held_at_ledge`).

**Moments: messages.** [`Jumped { entity }`](reference.md#jumped),
[`Landed { entity, speed }`](reference.md#landed) (how fast it was falling, in metres a
second: about 7.5 after a jump on level ground, more after a drop) and
[`HeldAtLedge { entity }`](reference.md#heldatledge) (once, when the ledge guard first
holds it). They are written after `Update`; a system in `Update` reads them the frame
after.

```rust
fn dust(mut landed: MessageReader<Landed>, places: Query<&Transform>, mut commands: Commands) {
    for landing in landed.read() {
        if let (true, Ok(at)) = (landing.speed > 9.0, places.get(landing.entity)) {
            commands.spawn((puff(), Transform::from_translation(at.translation)));
        }
    }
}
```

The three messages are made known when the first `MoveIntent` is added (so a game
without one has no code for them). If a system that reads one can run before any
`MoveIntent` exists (the character arrives later, with a level), add the message in
the game too: `app.add_message::<Landed>()`. Bevy will not run a system whose message
is unknown.

**The pure function, or the component?** Both stay, and one game can use both.

| Use `MoveIntent` when | Call `Character::walk` yourself when |
|---|---|
| it walks as characters do: a player, guards, a crowd; and for its dashes, slides, plunges and knock-backs too ([below](#moves-that-are-not-a-walk-a-dash-a-slide-a-plunge-a-push-momentum)) | the move is not on the level's collision at all: on rails, carried by a platform, replayed from a recording of places |
| animations and sounds should hang off a state and messages | you need the result in the same system, this frame (the job runs after `Update`) |
| behaviour should come from data (a property in Blender) | the character walks on something that is not a level known to `Scenes`, or on two collisions in turn |
| | a test wants one walk with nothing else round it |

To give the character a velocity for a while (a dash, a knock-back, standing still for
an attack), leave the `MoveIntent` where it is and add a `MoveOverride` or a
`MovePush`: [the next section](#moves-that-are-not-a-walk-a-dash-a-slide-a-plunge-a-push-momentum).
To take it away from the engine altogether (a cutscene that places it), remove the
`MoveIntent` and move the `Transform` or call `walk` yourself; insert it again to hand
back. Setting `character.rising` (a spring pad) works with either.

It costs what the walks cost ([below](#a-capsule-crouching-and-a-ledge-guard)) and a
few comparisons each; nothing is allocated per frame. A game with no `MoveIntent` has
none of it: `quads`, `rally` and `hello` are the same size as before. The entity must
not have a parent that is moved or turned (its `Transform` is taken as its place in
the world), and characters still do not see each other or `Collider`s.

`examples/motor` is three characters moved this way: a player by the controller, a
patrol and a hopper by a few lines each. **Not run on a console yet.**

**From Blender.** A game that registers them gets these components from custom
properties on an empty, with no code for each character:

```rust
app.property::<Character>("Character")
    .property::<MoveIntent>("MoveIntent")
    .property::<FaceMovement>("FaceMovement");
```

| Property on the object | Becomes |
|---|---|
| `Character` = on (and `Radius = 0.3`, `Height = 1.6`, `Step = 0.25`, `Jump = 8`) | a `Character` of the usual sizes with those four changed |
| `MoveIntent` = on (and `WalkSpeed = 3`, `RunSpeed = 5`, `CrouchSpeed = 1.5`) | `MoveIntent::default().speeds(3.0, 5.0, 1.5)`: the engine walks it |
| `FaceMovement` = on, or a number of radians a second | `FaceMovement` with the usual 10, or that speed |

`MoveIntent` alone brings a usual `Character` with it. `MoveRelativeTo` and `WalkOn`
name other entities and are added in code. The properties are in
[the Blender guide's table](BLENDER.md#every-property-and-name-in-one-table).

### Moves that are not a walk: a dash, a slide, a plunge, a push, momentum

A `MoveIntent` says where the character *wants* to go, and it goes there at its walking
or running speed. A game needs more than that: a roll that covers two metres whatever
the stick says, a slide that runs out, an attack that steps forward and then stands, a
dive at the ground, a blow that throws the character back. For each of these the game
has a velocity in mind, and the engine should walk the character by it, on the same
collision, with the same steps and walls.

Three components do that. Each sits beside the `MoveIntent` (and brings one if the
entity has none):

| Component | What it does to the frame's move | Who ends it |
|---|---|---|
| [`MoveOverride`](reference.md#moveoverride) | **Replaces** the wish with a velocity of the game's | The engine removes it when it is over (a time, a stand-still, a landing), or the game does |
| [`MovePush`](reference.md#movepush) | **Adds** a velocity to whatever moves the character | The game: it writes the number, the engine never changes it |
| [`Momentum`](reference.md#momentum) | Makes the wish **gain and lose speed at a rate** | Nobody: it stays |

#### A velocity in place of the wish: `MoveOverride`

The smallest use is one line where the button is read. This is the player of
`examples/moves`:

```rust
// One move at a time. The way it faces is its −z.
let front = at.rotation * Vec3::NEG_Z;
if *doing == Doing::Free {
    if pad.just_pressed(GamepadButton::East) {
        commands
            .entity(player)
            .insert(MoveOverride::timed(front * DASH_SPEED, DASH_SECONDS));
        *doing = Doing::Dashing;
    } else if pad.just_pressed(GamepadButton::West) && state.grounded() {
        commands
            .entity(player)
            .insert(MoveOverride::slowing(front * SLIDE_SPEED, SLIDE_SLOWING));
        *doing = Doing::Sliding;
    } else if pad.just_pressed(GamepadButton::North) && state.airborne() {
        commands
            .entity(player)
            .insert(MoveOverride::down(PLUNGE_SPEED));
        *doing = Doing::Plunging;
    }
}
// A slide is low: the intent's crouch is obeyed during an override.
intent.crouch = *doing == Doing::Sliding;
```

Line by line:

- **`MoveOverride::timed(velocity, seconds)`** moves the character at `velocity` (metres
  a second, in the world's directions) for `seconds`. At 12 metres a second for a fifth
  of a second it covers 2.4 metres, the stick held or not. Then the engine removes the
  component, and the character is walked by its wish again in the very next frame.
- **`MoveOverride::slowing(velocity, rate)`** starts at `velocity` and loses `rate`
  metres a second each second. It is over when it stands. From 10 with a slowing of 10
  it lasts a second and carries 5 metres (`speed² ÷ (2 × rate)`).
- **`MoveOverride::down(speed)`** takes up and down too: straight down at `speed`,
  whatever gravity says, until the feet are on a floor. The `Landed` message that
  follows carries the plunge's speed, so a hard landing can be told from a soft one.
- **`Doing`** is the game's own enum. The engine does not know a roll from a lunge; it
  only knows that the game is moving the character. The game keeps what the move *is*,
  and sees that it is over when the component is gone:

```rust
// A move is over when the engine has taken its override away.
if !overridden && *doing != Doing::Free {
    *doing = Doing::Free;
}
```

  (`overridden` is `Has<MoveOverride>` in the query.)
- **`intent.crouch`** still counts during an override. That is all a slide under a
  beam needs: the capsule is low while it slides, and stands up afterwards where there
  is room.

The other two ways to make one:

```rust
// The lunge is over: the engine removed it. Now the recovery.
Attack::Lunging if !overridden => {
    commands
        .entity(entity)
        .insert(MoveOverride::hold(RECOVER_SECONDS));
    *attack = Attack::Recovering;
}
```

- **`MoveOverride::hold(seconds)`** is no velocity at all: the character stays where it
  is, though its intent goes on wishing. The lunger of the example never stops
  pressing forwards; it stands for its 0.3 seconds all the same, and walks on in the
  frame after.
- **`MoveOverride::new(velocity)`** lasts until the game removes it: a conveyor that
  owns the character, a scripted walk in a cutscene.

Each can be shaped further: `.for_seconds(s)`, `.vertical()` (up and down are the
override's: `MoveOverride::new(Vec3::Y * 6.0).vertical().for_seconds(0.3)` lifts it,
`MoveOverride::hold(0.5).vertical()` hangs it in the air), `.until_landed()`,
`.keep_facing()`. The fields are public (`velocity`, `seconds`, `slowing`, ...): a
system may steer a dash by writing `velocity` while it runs.

**What the engine does while it is there.**

| | During a `MoveOverride` |
|---|---|
| `intent.wish`, `intent.run` | Not used |
| `intent.jump` | Taken (false again after the frame) and **not made**: a press during a dash does not jump when the dash ends |
| `intent.crouch` | Obeyed |
| Walls, steps, slopes, the ledge guard | As always: it is the same `Character::walk` |
| Gravity | As always, unless the override is `vertical` |
| `FaceMovement` | Turns the character the way the override moves it, unless it says `keep_facing()` (a back-step) |
| `CharacterState` | `Driven` on the ground; `Rising` or `Falling` in the air |

**`Driven` is a state that tells the truth.** Without it, a character dashing with the
stick at rest would be `Idle` at 12 metres a second, and a table of animations keyed on
the state would play the wrong one. `Driven` means: on the ground, and moved by a
`MoveOverride`. It is the state for exactly as long as the component is on the entity,
so `Changed<CharacterState>` sees a move begin and end. Which move it is, the game
knows (its `Doing`). In the frame the engine removes the override the state is already
the wish's again. A game that never adds a `MoveOverride` never sees `Driven`.

#### A velocity on top: `MovePush`, and a hit's knock-back

A push does not replace the walk: the character can lean into it. `MovePush(velocity)`
is added to the frame's move along the ground, whatever the character wishes, and it
changes neither the state nor the facing. The engine never changes the number, so the
game decides how it dies away.

How a blow's push dies away is a rule of the game's, not the engine's. The library of
rules beside the engine has one, [`KnockOnHit`](hits.md#a-push), added with its
`KnockPlugin` ([Rules are yours](rules.md)). On its own it moves the `Transform` itself,
through walls. With `.carried()` it only keeps the push in `knock.velocity`, and three
lines hand that to the engine:

```rust
use rules::{KnockOnHit, KnockPlugin};

commands.spawn((
    Cast::Struck,
    MoveIntent::default(),
    FaceMovement::default(),
    MovePush::default(),
    KnockOnHit::new(1.0).carried(),
    Transform::from_translation(STRUCK_START),
));

/// A hit's push, handed to the engine: the reaction keeps it (and slows it), the
/// `MovePush` is what the character is walked by, so the wall stops it.
fn carry(mut hit: Query<(&KnockOnHit, &mut MovePush)>) {
    for (knock, mut push) in &mut hit {
        if push.0 != knock.velocity {
            push.0 = knock.velocity;
        }
    }
}
```

In the example a trap hits a character and a crate with the same push of 8 metres a
second, which carries a metre. Both stand 0.8 metres from a wall. The crate, moved by
the reaction itself, ends a metre away, inside the wall. The character is stopped by
it after 0.45 metres (0.8 less the radius of its body). `carry` runs in `Update`; the
push of a hit that landed last frame moves the character this frame.

For a knock-back that also takes the stick away (a stagger), insert a
`MoveOverride::hold(seconds)` beside it when the hit lands: the push is still added,
the wish is not.

#### Speed that builds up and runs out: `Momentum`

```rust
// The pair. `Momentum` is the whole difference between them.
let heavy = commands
    .spawn((
        Cast::Heavy,
        MoveIntent::default(),
        Momentum::new(GAIN, LOSS),
        Transform::from_translation(HEAVY_START),
    ))
    .id();
```

Without a `Momentum`, a character is at full speed in the frame the stick is pushed and
stands in the frame it is let go: right for many games, and what a `MoveIntent` always
did. With one, its velocity along the ground goes towards the wished one by
`acceleration` metres a second each second, and towards rest by `deceleration`. The
example's pair walk at 4 metres a second with `Momentum::new(8.0, 16.0)` on the dark
one: it needs half a second to reach its speed and has lost a metre to its twin by then
(`speed² ÷ (2 × acceleration)`); let go, it glides a quarter of a second and half a
metre (`speed² ÷ (2 × deceleration)`), so in the end it trails by half a metre.

- `air` (1 unless set, `Momentum::new(20.0, 30.0).with_air(0.2)`) multiplies both
  rates while the feet are off the ground: at 0 a jump cannot be steered at all.
- Turning round at speed is the same change as speeding up: the character slows,
  passes through rest and gains the other way.
- The state stays what the character *wants*: it is `Idle` while it glides to a stop.
  `momentum.velocity` is the velocity it has, the number to pace a walk animation by.
- After a `MoveOverride` the momentum's velocity is the override's: a character with
  `Momentum` runs out of a dash, one without stops dead.
- If you put the character somewhere else (a respawn), set `momentum.velocity` to
  zero.

From Blender: `app.property::<Momentum>("Momentum")`, and on the object `Momentum` = on
with `Acceleration`, `Deceleration` and `AirControl` beside it.

#### Try changing

Each row was tried in `examples/moves` (`./x pc moves --release --test` prints where
everyone is and which checks no longer hold).

| Change | What the run says |
|---|---|
| `DASH_SECONDS` from 0.2 to 0.4 | The dash lasts 24 frames and covers 4.8 m. The player is 2.4 m further on for the rest of the script: it is past the beam in the frame a check looks for it under it. Four checks fail |
| `DASH_SPEED` from 12 to 24 | 4.8 m in the same 12 frames; the second dash reaches the wall. Two checks fail |
| `SLIDE_SLOWING` from 10 to 20 | The slide lasts half a second and carries 2.5 m: it ends *under* the beam. There is no room to stand, so the player stays `Crouching` with the button let go, and its jump is not made. Seven checks fail |
| `SLIDE_SLOWING` from 10 to 5 | The slide lasts two seconds and carries 10 m. The player is still `Driven` when the script presses jump and plunge: the jump is taken and not made, and there is no landing. Seven checks fail |
| `intent.crouch = false` during the slide | The standing capsule meets the beam and stops at its edge; the slide runs out against it. Five checks fail |
| `PLUNGE_SPEED` from 20 to 5 | The player comes down slowly: it lands in frame 197 at 5.0 m/s, not in frame 185 at 20.0. (Its twin, by gravity alone, lands in frame 204 at 7.2.) Three checks fail |
| `MoveOverride::hold(0.5).vertical()` in place of the plunge | The player hangs in the air where it was, 1.34 m up, for half a second, then falls by gravity and lands in frame 232 at 7.3 m/s. Five checks fail |
| Take the `MovePush` off the struck (its `KnockOnHit` still `carried`) | Nothing moves it: pushed 0.000 m. Two checks fail |
| `KnockOnHit::new(1.0)` without `.carried()` (the `MovePush` still fed by `carry`) | The same 0.450 m, and all 25 checks pass: the reaction moves the `Transform` as well, and the engine's walk still keeps the character out of the wall. The push is applied twice on the way there |
| `GAIN` from 8 to 2 | The dark walker needs two seconds to reach its speed and ends 3.5 m behind its twin, not 0.5. One check fails |
| `LOSS` from 16 to 2 | Let go, it glides for 119 frames and 4 m, and ends 3 m *ahead* of the twin that stopped dead. The checks hold: they are written with `GAIN` and `LOSS` |
| Leave out the lunger's `MoveOverride::hold` | After its lunge it walks on at once: no recovery. Three checks fail |
| Dash along `Vec3::X` instead of `front` | The player goes 2.4 m to its right, whichever way it faces: an override's velocity is in the world's directions. Everything after happens somewhere else; ten checks fail |

#### Common mistakes

- **Reading the state in the frame the override was inserted.** `commands.insert` acts
  when the system ends, and the engine walks after `Update` (in its jobs,
  [`Ps2Systems::Jobs`](reference.md#ps2systems)). The state is `Driven` from
  the next frame's `Update` on. The same holds at the end: the override is gone and
  the state is the wish's when the next `Update` begins.
- **Waiting for `Driven` to end a move in the air.** In the air the state is `Rising`
  or `Falling`, with or without an override. Ask `Has<MoveOverride>` (or
  `Without<MoveOverride>`) whether the move is over; that is true on the ground and in
  the air.
- **A plunge on the ground.** `down` is over when the feet are on a floor, so on the
  ground it ends in the frame it began. Ask `state.airborne()` first, as the example
  does.
- **Expecting a jump after a dash.** A jump pressed during an override is taken and
  not made. To let a dash be cancelled by a jump, remove the `MoveOverride` yourself
  when the button is pressed, and set `intent.jump` in that frame.
- **Writing a `MovePush` once and never clearing it.** The engine does not slow it: a
  push written once pushes for ever. Either copy it every frame from something that
  dies away (`KnockOnHit`, above), or count it down yourself.
- **A `KnockOnHit` that does nothing.** It is the library's: the game needs its
  `KnockPlugin` as well.
- **A `KnockOnHit` without `.carried()` beside a `MovePush` fed from it.** The
  reaction moves the `Transform` and the engine walks the character by the same
  velocity: the push counts twice. And with `.carried()` and no `MovePush`, nothing
  moves at all.
- **Matching on `CharacterState` without `Driven`.** The enum has a seventh value
  since 0.13; a `match` needs an arm for it (or `_`).

#### What it costs

A game that names none of the three has none of their code: its characters are walked
by exactly the job a `MoveIntent` always had. The first of the three
that is added swaps that job for one that also looks for them, once, for the whole
game; from then on every walked character costs one look-up more a frame, and nothing
is allocated.

Measured on `examples/motor`, release builds, against the engine before these
components:

| `motor` | Web | Console (file) | Console (RAM) |
|---|---|---|---|
| before | 1,975,215 | 3,372,620 | 1,866 KiB |
| now, as it is (a `MoveIntent` and none of the three) | 1,972,214 | 3,367,076 | 1,861 KiB |
| now, with one `MovePush::default()` added to its player | 2,009,134 | 3,416,044 | 1,905 KiB |

So a game without them is a little *smaller* than it was (its hook is no longer copied
into the game's own code), and the first of the three costs about 37 KB on the web and
48 KB on the console, most of it the second copy of the walking job. `hello`, `quads`
and `rally`, which have no `MoveIntent`, are the same byte for byte.

`examples/moves` shows all of it with 25 checks: the distances of the dash, the slide
and the lunge, the beam, the plunge's landing speed and the twin that lands later, the
wall that stops the dash and the push, the pair with and without `Momentum`, and on
every frame for everyone that `Driven` is the state exactly while a `MoveOverride` is
there and the feet are down. **Not run on a console yet.**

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
