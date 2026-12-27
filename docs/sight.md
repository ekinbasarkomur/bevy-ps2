# Seeing and sensing: line of sight and the ground below

Two sensors you add to an entity as components. The engine asks the question every
frame (or every few frames) and leaves the answer in another component on the same
entity, for your systems to read:

- [`LineOfSight`](reference.md#lineofsight): *can this one see that one?* A range, a
  cone in front, walls in the way. The answer is in [`Seen`](reference.md#seen), and a
  [`SightChanged`](reference.md#sightchanged) message says when it changes: what a
  guard's state machine waits for.
- [`GroundProbe`](reference.md#groundprobe): *what ground is under this?* The answer is
  in [`Ground`](reference.md#ground): its height, the way it faces and how far down it
  is. For what is not a walking character: a crate, a shadow, a hovering car.

`examples/guards` uses both and is the place to copy from:

```sh
./x pc guards --run      # or: ./x web guards --run, ./x ps2 guards --release --run
```

![examples/guards: the red guard chases the white player along the south edge; the drone and its shadow trail behind the player; eight cameras on poles; the radar bottom right](images/guards.jpg)

*`examples/guards` (the browser build, frame 205). The guard in red has seen the player
(white) and chases; the other guard, far left, patrols in blue. The dark square in the
air is the drone, with its shadow on the ground. The sentry is the grey tower by the
wall, and the radar is bottom right.*

No system of the game casts a ray for any of this. Underneath are the same questions
as in [Collision and movement](collision.md#2-rays) (`Collision::segment`,
`Collision::ray`), and they are still there to call yourself.

**Not run on a console yet.** Everything on this page passes its checks on a PC and in
a browser (`examples/guards`, 21 checks) and compiles for the console; nothing here
has been timed there.

| Want | Add to the entity | Read | Cost |
|---|---|---|---|
| A guard that sees the player | `LineOfSight::of(player)` | `Seen`, `SightChanged` | one line into the level per look |
| A turret that sees any enemy | `LineOfSight::of_layers(ENEMY)` | the same | up to four lines per look |
| Crates and doors that block the view | `.blocked_by(CRATE)` | | one more question to the colliders per line |
| Forty guards without forty lines a frame | `.every(4)` | | a quarter of the lines each frame |
| A guard that does not give up at once | `.memory(2.0)` | `Seen::seconds_since` | nothing |
| The ground under a crate, a shadow, a hover car | `GroundProbe::new(reach)` | `Ground` | one line down per frame |

A game that adds neither component has no code for them and does no work for them.

## 1. A guard that sees

```rust
use bevy_ps2::LineOfSight;

commands.spawn((
    Guard::Patrol,
    LineOfSight::of(player).range(12.0).cone(1.0).memory(2.0),
    Transform::from_xyz(4.0, 0.0, -6.0),
));
```

That is all the setting up there is. From now on, after your `Update` systems, the
engine asks three things of the guard and the player:

1. **Range.** Is the player no further than `range` metres from the guard's eye?
2. **Cone.** Is the player within `half_angle` of straight ahead? Straight ahead is the
   entity's −z, the front of a model from Blender.
3. **Walls.** Is the straight line from the eye to the player free of the level's
   collision?

Three times yes, and the guard sees the player.

| Field | Default | Builder | |
|---|---|---|---|
| `target` | | `LineOfSight::of(entity)`, `LineOfSight::of_layers(mask)` | Whom to look for: one entity, or anything on some collider layers ([section 5](#5-looking-for-a-kind-of-thing-layers)) |
| `range` | 20.0 | `.range(metres)` | How far it sees, from the eye to the point looked at |
| `half_angle` | 1.05 (60°) | `.cone(radians)`, `.all_round()` | Half the cone, measured from straight ahead. π sees all round |
| `eye_height` | 1.6 | `.heights(eye, target)` | How high the eye is over the entity's place |
| `target_height` | 1.0 | `.heights(eye, target)` | For one entity: how high over its place the point looked at is (the chest of a character whose place is its feet) |
| `every` | 1 | `.every(frames)` | Looks once in this many frames ([section 6](#6-many-viewers-taking-turns)) |
| `memory` | 0.0 | `.memory(seconds)` | How long a lost target is still remembered |
| `blockers` | 0 | `.blocked_by(mask)` | Collider layers that block the view as walls do |

The eye and the point looked at are a little above the ground on purpose: a line from
feet to feet would be stopped by every kerb. With the usual heights, a wall lower than
a metre hides nobody.

**Which level.** As for a [`MoveIntent`](collision.md#moving-by-intent-components):
with one level there is nothing to say. With several loaded at once, put a
[`WalkOn(level)`](reference.md#walkon) on the viewer. With no level at all only range
and cone count.

**What the entity needs.** A `Transform`, and no parent that is moved or turned (its
`Transform` is taken as its place in the world). The target needs a `Transform` too;
a target that is a child of something is looked for where it was at the end of the
last frame.

## 2. What it found: `Seen`

Adding a `LineOfSight` adds a [`Seen`](reference.md#seen) to the same entity. The
engine writes it, and only when it is different, so `Changed<Seen>` means something
happened.

| Field | |
|---|---|
| `target: Option<Entity>` | Who is seen, or still remembered |
| `point: Vec3` | The point last seen, in the world |
| `distance: f32` | Metres from the eye to `point`, at that look |
| `seconds_since: f32` | Seconds since the target was last seen: 0 while it is in sight |

There are three cases, and `point` is useful in all of them:

| Case | `target` | `seconds_since` | `point` is |
|---|---|---|---|
| **In sight** (`seen.in_sight()` is true) | `Some` | 0 | where the target is |
| **Remembered** (lost, for no longer than `memory`) | `Some` | counting up | where it was last seen: where to run to |
| **Nothing** | `None` | stays | where it was last seen: where to go and search |

```rust
fn chase(mut guards: Query<(&Guard, &Seen, &Transform, &mut MoveIntent)>) {
    for (guard, seen, at, mut intent) in &mut guards {
        if *guard == Guard::Chase {
            intent.head_for(at.translation, seen.point);
        }
    }
}
```

This one system chases a player in view and runs to the corner the player vanished
round, with no "if": `point` is the right place in both cases.

## 3. When it changes: `SightChanged`

A [`SightChanged { viewer, target, visible }`](reference.md#sightchanged) message is
sent when `Seen::target` changes, and at no other time:

- `visible: true` when the viewer first sees the target;
- `visible: false` when it has lost the target **and its memory has run out** (at
  once, without a memory).

So a guard with `memory(2.0)` whose player ducks behind a pillar for one second sends
nothing at all: for the guard, nothing changed.

```rust
fn alarm(mut changes: MessageReader<SightChanged>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    for change in changes.read() {
        if change.visible {
            audio.play(sounds.alarm);
        }
    }
}
```

The message is written after `Update`; a system in `Update` reads it the frame after.
It is made known when the first `LineOfSight` is added (so a game without one has no
code for it). If a system that reads it can run before any `LineOfSight` exists (the
guards arrive later, with a level), add it in the game too:
`app.add_message::<SightChanged>()`. Bevy will not run a system whose message is
unknown.

To know the moment sight is lost, before the memory runs out, read `Seen`:
`seen.target.is_some() && !seen.in_sight()`.

## 4. A state machine on top

A guard's behaviour is a *state machine*: at any moment it is doing one of a few
things, and something makes it change from one to another. In this engine a state
machine for an entity is a component that is an enum, and three small systems
([ECS and state machines](ecs-and-state-machines.md) builds one up from nothing, step
by step). This is the whole of `examples/guards`:

```rust
/// What a guard is doing. A component: each guard has its own.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Guard {
    /// Walks to and fro between the two ends of its beat.
    #[default]
    Patrol,
    /// Runs to where it sees the player, or last saw it.
    Chase,
    /// Stands and looks round, for SEARCH_SECONDS.
    Search,
    /// Walks back to the start of its beat.
    Return,
}
```

**One place changes the state.** Something comes in (a timer has run out, a place is
reached, a message has arrived) and a new state goes out:

```rust
fn decide(
    mut sightings: MessageReader<SightChanged>,
    mut guards: Query<(&mut Guard, &Transform, &Beat, Option<&Delay>)>,
) {
    for (mut guard, at, beat, timer) in &mut guards {
        match *guard {
            Guard::Search if timer.is_some_and(Delay::finished) => *guard = Guard::Return,
            Guard::Return if at.translation.distance(beat.ends[0]) < ARRIVED => {
                *guard = Guard::Patrol;
            }
            _ => {}
        }
    }
    // What a guard sees comes last, and so outranks the rest: a guard that catches
    // sight of the player chases, whatever it was doing.
    for sighting in sightings.read() {
        if let Ok((mut guard, ..)) = guards.get_mut(sighting.viewer) {
            *guard = if sighting.visible { Guard::Chase } else { Guard::Search };
        }
    }
}
```

**One place does what happens once, on entering a state.** `Changed<Guard>` finds only
the guards whose state is new:

```rust
fn enter(
    entered: Query<(Entity, &Guard, &Coat), Changed<Guard>>,
    mut intents: Query<&mut MoveIntent>,
    mut coats: Query<&mut Mesh3d>,
    mut commands: Commands,
) {
    for (entity, &guard, coat) in &entered {
        if let Ok(mut intent) = intents.get_mut(entity) {
            intent.run = guard == Guard::Chase;
        }
        if let Ok(mut mesh) = coats.get_mut(coat.0) {
            mesh.color = guard.color();
        }
        // The engine counts a `Delay` down by itself; `decide` asks it.
        if guard == Guard::Search {
            commands.entity(entity).insert(Delay::new(SEARCH_SECONDS));
        } else {
            commands.entity(entity).remove::<Delay>();
        }
    }
}
```

**One place does what happens every frame in a state.** The guard says where it wants
to go, in its [`MoveIntent`](collision.md#moving-by-intent-components), and the engine
walks it there:

```rust
fn act(
    time: Res<Time>,
    mut guards: Query<(&Guard, &Seen, &mut Beat, &mut Transform, &mut MoveIntent)>,
) {
    for (guard, seen, mut beat, mut at, mut intent) in &mut guards {
        let here = at.translation;
        match guard {
            Guard::Patrol => {
                if intent.head_for(here, beat.ends[beat.next]) < ARRIVED {
                    beat.next = 1 - beat.next;
                }
            }
            Guard::Chase => {
                intent.head_for(here, seen.point);
            }
            Guard::Search => {
                intent.stop();
                at.rotate_y(LOOK_ROUND * time.delta_secs());
            }
            Guard::Return => {
                intent.head_for(here, beat.ends[0]);
            }
        }
    }
}
```

They run in that order, every frame:

```rust
app.add_systems(Update, (decide, enter, act).chain());
```

And a guard is its bundle. Nothing else in the game knows about guards:

```rust
commands.spawn((
    Guard::Patrol,
    Beat { ends: [post, far_end], next: 1 },
    LineOfSight::of(player).range(8.5).cone(0.9).memory(1.5).every(2),
    MoveIntent::default().speeds(3.0, 3.8, 1.5),
    FaceMovement { turn_speed: 6.0 },
    Transform::from_translation(post),
));
```

What makes this easy to change later:

- The state is data on the entity. Ten guards are ten components; a save file stores
  the enum; a debugger can print it.
- The inputs are a message and a timer, not a tangle of `if`s about distances and
  angles. To make guards deaf, blind or forgetful you change the numbers of the
  `LineOfSight`; to add a state you add a variant and one arm in each of the three
  systems.
- Nothing calls the engine. The guard *says* what it wants (a `MoveIntent`), and what
  it knows was *told* to it (`Seen`, `SightChanged`, `Delay`).

A guard that reaches the player stops on the spot; what happens then (a fight, a game
over) is the game's to add: one more arm in `decide`.

## 5. Looking for a kind of thing: layers

`LineOfSight::of_layers(mask)` looks for anything with a
[`Collider`](collision.md#3-colliders-and-layers) that has one of those bits in its
`layers`. The point looked at is the middle of the collider's shape.

```rust
const ENEMY: u16 = 2;
const CRATE: u16 = 4;

// What can be seen: its collider puts it on a layer.
commands.spawn((Enemy, Collider::sphere(0.4).with_offset(Vec3::Y).with_layers(ENEMY, 0)));

// The turret: all round, any enemy within 30 m, and crates block its view.
commands.spawn((
    Turret,
    LineOfSight::of_layers(ENEMY).range(30.0).all_round().blocked_by(CRATE),
));
```

- It takes the **nearest** one it can see, and then **keeps to that one** for as long
  as it sees it, though another comes nearer: a turret that flicks between two targets
  hits neither. When it loses its target it takes the nearest again.
- Going from one target straight to another sends two messages: `visible: false` for
  the old one, then `visible: true` for the new one.
- One look tries at most the four nearest candidates in range and in the cone (a line
  each). With more than four hidden ones nearer than a visible one, the visible one is
  missed until they move; use layers so that fewer things are candidates.
- The colliders are where they were at the end of the last frame (the same places the
  [hit queries](collision.md#3b-hit-queries-shots-aiming-and-swings) see).

`blocked_by(mask)` works with either kind of target: colliders on those layers stop
the line as the level's walls do. The viewer's own collider and the target's never
block. Without it only the level blocks: a guard sees through other guards.

## 6. Many viewers: taking turns

A look is a line into the level, and a line costs the triangles in the lookup cells it
crosses. One guard looking every frame is nothing. Forty are forty lines a frame, and
no player can tell whether a guard noticed them two frames late.

```rust
LineOfSight::of(player).every(4)
```

With `every(4)` each viewer looks every fourth frame, and they take turns: forty
guards cast ten lines in each frame, not forty in every fourth. `examples/guards` has
eight cameras with `every(8)`, and its checks count exactly one look a frame.

Between looks nothing is written, except that `seconds_since` goes on counting for a
target that is lost. A memory therefore runs out on time, whatever `every` is; a
sighting can be up to `every − 1` frames late (at 50 frames a second, `every(5)` is a
tenth of a second: a human reaction is twice that).

## 7. Asking yourself: `sees`

The question without the component, for a game that asks in its own time:

```rust
use bevy_ps2::sees;

// Can the camera see the pickup? (For a hint arrow.)
let seen = sees(Some(collision), eye, forwards, pickup, 40.0, 0.6).is_some();
```

`sees(level, eye, facing, point, range, half_angle)` gives the distance when `point`
is in range, in the cone about `facing` (of length 1) and not behind anything of
`level`; `None` otherwise. Pass `None` for the level to ask about range and cone only.

| Use `LineOfSight` when | Call `sees` (or `Collision::segment`) yourself when |
|---|---|
| something should react to seeing: guards, turrets, cameras, shy animals | you need the answer in the same system, this frame |
| you want a memory, a message on change, turns between many viewers | you ask once, at a moment: on a button press, when a door opens |
| behaviour should come from data (a property in Blender, later) | the eye is not an entity: the camera, a point on a path |

## 8. The ground under a thing: `GroundProbe`

A [`Character`](collision.md#5-the-character-controller) finds its own floor. For
everything else:

```rust
use bevy_ps2::{Ground, GroundProbe};

commands.spawn((Crate, GroundProbe::new(5.0), Transform::from_xyz(3.0, 4.0, 0.0)));
```

Each frame, after `Update`, a line goes straight down from the entity into the level:
from `lift` above its place (0.5 m unless set, so that something standing on the
ground or a little way in it still finds it) to `reach` below it. What it meets is in
the entity's [`Ground`](reference.md#ground):

| Field | |
|---|---|
| `found: bool` | Whether there is ground within reach. When there is not, the other three keep what they last were |
| `height: f32` | The ground's height there: its y in the world |
| `normal: Vec3` | The way the ground faces, length 1: (0, 1, 0) on the flat, leaning on a slope |
| `distance: f32` | How far the entity's place is above the ground (below zero: in it by that much) |

`Ground` is written only when it is different, so `Changed<Ground>` finds what has
moved over other ground. Three things to do with it:

**A crate that lies along a slope.**

```rust
fn settle(mut crates: Query<(&Ground, &mut Transform), (With<Crate>, Changed<Ground>)>) {
    for (ground, mut at) in &mut crates {
        if ground.found {
            at.translation.y = ground.height;
            at.rotation = Quat::from_rotation_arc(Vec3::Y, ground.normal);
        }
    }
}
```

(The crate's `Transform` is the middle of its underside here; its mesh is a child half
its height up. Had the system moved the entity along the normal instead, the next
probe would find other ground and the crate would creep.)

**A shadow, or a marker on the ground, under something that flies.**

```rust
fn shade(drones: Query<(&Transform, &Ground), With<Drone>>,
         mut shadows: Query<(&Shadow, &mut Transform), Without<Drone>>) {
    for (shadow, mut at) in &mut shadows {
        if let Ok((drone, ground)) = drones.get(shadow.0) {
            at.translation = drone.translation.with_y(ground.height + 0.02);
        }
    }
}
```

(For a round shadow under a character, [`BlobShadow`](lighting.md) does this by
itself. The probe is for the things it does not cover, and for knowing the height.)

**Something that hovers.**

```rust
fn hover(time: Res<Time>, mut cars: Query<(&Ground, &mut Transform), With<HoverCar>>) {
    for (ground, mut at) in &mut cars {
        if ground.found {
            // A metre over the ground, eased so that kerbs do not jolt it.
            let wanted = ground.height + 1.0;
            at.translation.y += (wanted - at.translation.y) * (8.0 * time.delta_secs()).min(1.0);
        }
    }
}
```

Only the level's collision is ground: colliders are not. The level is found as for a
`LineOfSight` (a [`WalkOn`](reference.md#walkon) when several are loaded).

## 9. Costs and limits

- **A look is one line into the level** (`Collision::segment`): the triangles in the
  lookup cells the line crosses ([Costs and limits](collision.md#6-costs-and-limits)
  of collision has the numbers). With `blocked_by`, one more question to the colliders whose boxes the line
  crosses. A layer target costs up to four lines a look. A probe is one line a frame,
  and a short one.
- Nothing is allocated per frame. Each job keeps one list that grows to the number of
  its entities and stays.
- **The answers are a frame old when you read them.** The jobs run after `Update`
  (after characters have walked, so they see this frame's places); `Seen`, `Ground`
  and `SightChanged` are read by your systems in the next frame's `Update`.
- **The cone is a real cone**, up and down as well as left and right. A target right
  at the viewer's feet is far below its eye line and outside a narrow cone: a guard
  that walks into the player loses sight of it. Give a viewer that must see what it
  touches a wider cone, or handle "close enough" in the game (a distance check, or a
  collider overlap).
- **Characters do not block.** Walls do, and colliders on the `blockers` layers.
- **Turns are by order.** `every` deals the turns by the order the viewers are stored
  in. When viewers are spawned or despawned the turns are dealt again, and one viewer
  may wait a few frames longer, once.
- A stopped clock (`Time` with a delta of zero) stops the looking too: nobody is
  seen or forgotten while the game is paused that way.
- A game with no `LineOfSight` and no `GroundProbe` has none of this: `hello`, `quads`
  and `rally` are the same size as before (to within 5 bytes).

**From Blender.** A game that says `app.property::<LineOfSight>("LineOfSight")` and
`app.property::<GroundProbe>("GroundProbe")` gets the components from custom
properties ([Your own properties as components](BLENDER.md#your-own-properties-as-components)).
`LineOfSight = 2` on an object makes it a viewer of every collider on layer 2
(`LineOfSight::of_layers(2)`), and the numbers `Range`, `Cone` (degrees, the half
angle), `EyeHeight`, `Memory`, `Every` and `Blockers` on the same object set the rest.
`GroundProbe = 5` adds a probe with that reach, and `Lift` its lift.

Looking for **one object by its name**, and following one, are registered with
`property_in_scene`, because the name can only be looked up once every object of the
scene exists ([Properties that name other things](workflow/scene-rules.md)):

```rust
app.property_in_scene::<LineOfSight>("LookFor")
    .property_in_scene::<SpringFollow>("Follow")
    .property_in_scene::<Follow2d>("Follow2d")
    .property_in_scene::<FollowCamera>("FollowCamera");
```

| Property on the object | Becomes |
|---|---|
| `LookFor = Door` (with `Range`, `Cone` and the others, as for the layers) | `LineOfSight::of(door)`. [`examples/workflow`](examples.md#workflow) has it on a post |
| `Follow = Hand` (and `Stiffness = 12`, `Damping = 0.4`) | `SpringFollow::new(hand)` with those numbers and with the offset the two objects have in Blender, along the world's axes: the object stays where you put it relative to the other |
| `Follow2d = Hero` (and `FollowSpeed = 90`) on a 2D camera | `Follow2d::new(hero).speed(90.0)` |
| `FollowCamera = Hero` (and `CameraDistance = 9`, `CameraHeight = 4`) on the level's camera | `FollowCamera::new(hero).at(9.0, 4.0)` |

`LineOfSight = Door` (text where the layers' number is expected) still gives no
component: the name goes in `LookFor`. A player made in code at a
[spawn point](levels.md) is not an object of the scene and cannot be named this way:
give those viewers their target in code.
