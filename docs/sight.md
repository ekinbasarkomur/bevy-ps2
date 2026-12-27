# Seeing and sensing: line of sight and the ground below

A guard that notices the player, a turret that turns to the nearest enemy, a camera on a
pole, a crate that lies along the slope it was dropped on: each of these needs to *ask
the level a question* every frame. In this engine you do not ask. You put a **sensor**
on the entity, as a component, and the engine asks for you and leaves the answer in a
second component on the same entity:

- [`LineOfSight`](reference.md#lineofsight): *can this one see that one?* A range, a
  cone in front, walls in the way, a memory. The answer is in
  [`Seen`](reference.md#seen), and a [`SightChanged`](reference.md#sightchanged) message
  says when it changes: what a guard's state machine waits for.
- [`GroundProbe`](reference.md#groundprobe): *what ground is under this?* The answer is
  in [`Ground`](reference.md#ground): its height, the way it faces and how far down it
  is. For what is not a walking character: a crate, a shadow, a hovering car.

![The red guard chases the white player along the south edge; the drone and its shadow trail behind the player; eight cameras on poles; the radar bottom right](images/guards.jpg)
*`examples/guards` in a browser, frame 205. The guard in red has seen the player (white)
and chases; the other guard, far left, patrols in blue. The dark square in the air is the
drone, with its shadow on the ground. The sentry is the grey tower by the wall, and the
radar is bottom right.*

No system of that game casts a ray. Underneath are the same questions as in
[Rays](collision.md#rays) (`Collision::segment`, `Collision::ray`), and they are still
there to call yourself. A game that adds neither component has no code for them and
does no work for them.

**Console status: built for the console, not run on one yet.** Everything in this
chapter passes its checks on a PC and in a browser (`examples/guards`, 21 checks) and
links for the console; nothing here has been timed there.

## In this chapter

| Want | Add to the entity | Read | Where |
|---|---|---|---|
| A guard that sees the player | `LineOfSight::of(player)` | `Seen`, `SightChanged` | [A viewer that sees](#a-viewer-that-sees-lineofsight) |
| A turret that sees any enemy | `LineOfSight::of_layers(ENEMY)` | the same | [Looking for a kind of thing](#looking-for-a-kind-of-thing-layers) |
| Crates and doors that block the view | `.blocked_by(CRATE)` | | the same part |
| Forty guards without forty lines a frame | `.every(4)` | | [Many viewers: taking turns](#many-viewers-taking-turns) |
| A guard that does not give up at once | `.memory(2.0)` | `Seen::seconds_since` | [What it found](#what-it-found-seen) |
| The answer in the same system, this frame | nothing: call `sees` | | [Asking yourself](#asking-yourself-sees) |
| A viewer placed in Blender | the `LineOfSight` or `LookFor` property | | [The properties](#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) |
| The ground under a crate, a shadow, a hover car | `GroundProbe::new(reach)` | `Ground` | [The ground under a thing](sight/ground.md) |
| What a guard *does* with what it sees | an enum component and three systems | | [A guard's state machine, and the `guards` example](sight/guards.md) |
| A thing that trails another, set in Blender | the `Follow` or `Follow2d` property | | [Following, by property](sight/following.md) |

## A viewer that sees: `LineOfSight`

**Why:** "does the guard see the player?" is three tests (how far, which way, what is
between), a timer for forgetting and a moment to tell the rest of the game. Written by
hand in every game it is the same thirty lines, and the usual place for mistakes. As a
component it is one line, and its numbers can come from Blender.

### The smallest working code

A guard of `examples/guards` is this bundle. The second component is the whole of its
eyes:

From `examples/guards/src/lib.rs`, lines 629-647:

```rust
        let guard = commands
            .spawn((
                Staged,
                Guard::Patrol,
                Beat {
                    ends: beat,
                    next: 1,
                },
                LineOfSight::of(player)
                    .range(GUARD_RANGE)
                    .cone(GUARD_CONE)
                    .memory(GUARD_MEMORY)
                    .every(2),
                MoveIntent::default().speeds(3.0, 3.8, 1.5),
                FaceMovement { turn_speed: 6.0 },
                Viewer { slot, known: None },
                Transform::from_translation(beat[0]),
            ))
            .id();
```

`LineOfSight::of(player)` says whom to look for: the entity `player`. The four calls
after it change four numbers (they are constants of the example: 8.5 m, 0.9 radians,
1.5 seconds; and "look every second frame"). `Guard`, `Beat`, `Staged` and `Viewer` are
the example's own components; [`MoveIntent`](characters/intent.md) and `FaceMovement`
are how the engine walks the guard.

That is all the setting up there is. From now on, after your `Update` systems and after
the characters have walked, the engine asks three things of the guard and the player:

1. **Range.** Is the player no further than `range` metres from the guard's eye?
2. **Cone.** Is the player within `half_angle` of straight ahead? Straight ahead is the
   entity's −z, the front of a model from Blender.
3. **Walls.** Is the straight line from the eye to the player free of the level's
   collision?

Three times yes, and the guard sees the player. The first two cost almost nothing and
are tried first; only a target in range and in the cone costs a line into the level.

```text
              range
        .  -  ~  -  .
     .   \         /   .         the cone: half_angle to each side
    .     \   ✓   /     .        of straight ahead (−z), up and down too
           \     /
     ✗      \   /       ████     a wall of the level's collision
   (outside  \ /        ████ ✗   (the line from eye to target meets it)
   the cone) eye
```

### Settings and defaults

Every field is public, and each has a builder that returns the changed component, so
they chain as in the bundle above.

| Field | Default | Builder | What it is |
|---|---|---|---|
| `target` | | `LineOfSight::of(entity)`, `LineOfSight::of_layers(mask)` | Whom to look for: one entity, or anything on some collider layers ([below](#looking-for-a-kind-of-thing-layers)) |
| `range` | 20.0 | `.range(metres)` | How far it sees, from the eye to the point looked at |
| `half_angle` | 1.05 (60°) | `.cone(radians)`, `.all_round()` | Half the cone, measured from straight ahead. π sees all round |
| `eye_height` | 1.6 | `.heights(eye, target)` | How high the eye is over the entity's place |
| `target_height` | 1.0 | `.heights(eye, target)` | For one entity: how high over its place the point looked at is (the chest of a character whose place is its feet) |
| `every` | 1 | `.every(frames)` | Looks once in this many frames ([Many viewers](#many-viewers-taking-turns)) |
| `memory` | 0.0 | `.memory(seconds)` | How long a lost target is still remembered |
| `blockers` | 0 | `.blocked_by(mask)` | Collider layers that block the view as walls do |

The eye and the point looked at are a little above the ground on purpose: a line from
feet to feet would be stopped by every kerb. With the usual heights, a wall lower than
a metre hides nobody.

**Which level.** As for a `MoveIntent` ([Which level](characters/intent.md#which-level)):
with one level there is nothing to say. With several loaded at once, put a
[`WalkOn(level)`](reference.md#walkon) on the viewer. With no level at all only range
and cone count.

**What the entity needs.** A `Transform`. A viewer that is a child of something is
found where its own and its parents' `Transform`s put it this frame (`place` in
`crates/bevy_ps2/src/follow.rs`), and so is a target.

### What it found: `Seen`

Adding a `LineOfSight` adds a [`Seen`](reference.md#seen) to the same entity. The engine
writes it, and only when it is different, so `Changed<Seen>` means something happened.

| Field | What it holds |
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

The example's line of text on the screen is those three cases, read from the guard's
`Seen`:

From `examples/guards/src/lib.rs`, lines 910-916:

```rust
    let eyes = if seen.in_sight() {
        format!("SEES YOU AT {:.0} M", seen.distance)
    } else if seen.target.is_some() {
        format!("LOST YOU {:.1} S AGO", seen.seconds_since)
    } else {
        String::from("SEES NOTHING")
    };
```

And the chase is one line, in the system that moves the guards:

From `examples/guards/src/lib.rs`, lines 163-167:

```rust
            // `Seen::point` is where the player is while in sight, and where it was
            // last seen while it is only remembered.
            Guard::Chase => {
                intent.head_for(here, seen.point);
            }
```

That one line chases a player in view and runs to the corner the player vanished round,
with no "if": `point` is the right place in both cases.

### When it changes: `SightChanged`

A [`SightChanged { viewer, target, visible }`](reference.md#sightchanged) message is
sent when `Seen::target` changes, and at no other time:

- `visible: true` when the viewer first sees the target;
- `visible: false` when it has lost the target **and its memory has run out** (at
  once, without a memory).

So a guard with `memory(2.0)` whose player ducks behind a pillar for one second sends
nothing at all: for the guard, nothing changed.

The example reads the message in the one place that changes a guard's state:

From `examples/guards/src/lib.rs`, lines 112-122:

```rust
    // What a guard sees comes last, and so outranks the rest: a guard that catches
    // sight of the player chases, whatever it was doing.
    for sighting in sightings.read() {
        if let Ok((mut guard, ..)) = guards.get_mut(sighting.viewer) {
            *guard = if sighting.visible {
                Guard::Chase
            } else {
                Guard::Search
            };
        }
    }
```

`sightings` is a `MessageReader<SightChanged>`. A sound is the same loop with
`audio.play(..)` in it.

- The message is written after `Update`; a system in `Update` reads it the frame after.
- It is made known when the first `LineOfSight` is added (so a game without one has no
  code for it). If a system that reads it can run before any `LineOfSight` exists (the
  guards arrive later, with a level), add it in the game too:
  `app.add_message::<SightChanged>()`. Bevy will not run a system whose message is
  unknown.
- To know the moment sight is lost, before the memory runs out, read `Seen`:
  `seen.target.is_some() && !seen.in_sight()`.
- The entity named in a `visible: false` may be gone by then (it was despawned).

### Try changing

Each row is one change to `examples/guards/src/lib.rs`, run on a PC
(`./x pc guards --test`). Unchanged, all 21 checks pass: the chaser's states are
Patrol, Chase (frame 117), Search (frame 314), Return (frame 414), Patrol (frame 604).
Put it back with `git checkout examples/guards`.

| Change | What you see | What the checks report |
|---|---|---|
| The guard: `.memory(GUARD_MEMORY)` taken out | It forgets the moment the player is out of its range: it stops on frame 239, 75 frames sooner, and searches where it stands | 20 passed, 1 failed: "outrun past its range, it ran on to where it last saw ..." |
| `GUARD_CONE` 0.9 → 3.2, more than half a turn to each side | It sees behind its back too: it chases from frame 3 and never loses the player (the second picture) | 15 passed, 6 failed: "behind the guard's back, well within its range, the player is not seen", "five states, each entered once: Patrol, Chase, Search, Return, Patrol", "the guard turned round at the end of its beat, saw the ...", "outrun past its range, it ran on to where it last saw ..." and 2 more |
| `GUARD_RANGE` 8.5 → 3.0 | The player is never within 3 metres in front of it: it patrols all the time | 15 passed, 6 failed: "behind the guard's back, well within its range, the player is not seen", "the guard chases what it sees: its MoveIntent takes it after the player", "five states, each entered once: Patrol, Chase, Search, Return, Patrol", "the guard turned round at the end of its beat, saw the ..." and 2 more |
| The guard: `.every(2)` → `.every(50)` | It looks once a second: it sees the player 24 frames later, and runs to where the player was at its last look | 19 passed, 2 failed: "the guard chases what it sees: its MoveIntent takes it after the player", "the guard turned round at the end of its beat, saw the ..." |
| The wall: its height 3.0 → 0.8 (`Vec3::new(6.0, 3.0, 2.0)`) | The sentry sees over it, and never loses the player | 19 passed, 2 failed: "a wall hides the player from the sentry four metres away", "the sentry told of it twice: seen, then lost" |
| The guard: `.cone(GUARD_CONE)` → `.cone(GUARD_CONE).blocked_by(INTRUDER)` | Nothing changes: the player's own collider is on the layer that hides things now, and what is looked at is never in its own way | All 21 pass |
| The guard: `.speeds(3.0, 3.8, 1.5)` → `.speeds(3.0, 9.0, 1.5)` | It catches up with the player and is 0.8 m behind on frame 200; it loses the player 36 frames later than before, on frame 350 | 18 passed, 3 failed: "the guard chases what it sees: its MoveIntent takes it after the player", "five states, each entered once: Patrol, Chase, Search, Return, Patrol", "it walked back to its post and patrols again" |

![The yard from above: the player stands at the bottom left, the guard walks up the left side with its back to the player; the top line reads PATROL: SEES NOTHING](images/sight/guards-behind.png)
*`guards` as it is, frame 100: the player stands behind the guard's back, within its
8.5 m, and is not seen.*

![The same moment: the guard stands beside the player; the top line reads CHASE: SEES YOU AT 1 M](images/sight/guards-all-round.png)
*The same frame with `GUARD_CONE` at 3.2 (more than π: all round). The guard saw the
player at once.*

### Common mistakes

- **The guard never sees anything**: it faces the wrong way. Straight ahead is the
  entity's −z. A model made facing +z in code needs its viewer turned, or `.all_round()`.
- **The guard loses the player the moment it reaches it**: the cone is a real cone, up
  and down as well as left and right. A target right at the viewer's feet is far below
  its eye line and outside a narrow cone. Give a viewer that must see what it touches
  a wider cone, or handle "close enough" in the game (a distance check, or a collider
  overlap).
- **A system that reads `SightChanged` never runs**: no `LineOfSight` exists yet, so
  the message is unknown. `app.add_message::<SightChanged>()`.
- **The guard sees through other guards and through crates**: only the level blocks,
  unless `blocked_by` names the layers of the colliders that should.
- **A low wall does not hide the player**: the line runs from 1.6 m to 1.0 m up. Lower
  the two with `.heights(eye, target)`, or make the wall higher.
- **The guard reacts a frame late**: the answers are a frame old when you read them
  ([What it costs](#what-it-costs)). For the same frame, [call `sees`](#asking-yourself-sees).
- **Nobody is seen or forgotten while the game is paused**: a stopped clock (`Time`
  with a delta of zero) stops the looking too (`watch` in `sight.rs` returns at once).

### Used in

Every example in which `LineOfSight`, `SightChanged` or `SightTarget` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`guards`](sight/guards.md#the-guards-example) | `LineOfSight` at `examples/guards/src/lib.rs` line 637; `SightChanged` at line 100 | Two guards that look for the player, a sentry that looks for a layer, eight cameras that take turns |
| [`workflow`](workflow/example.md#the-workflow-example) | `LineOfSight` at `examples/workflow/src/lib.rs` line 184; `SightTarget` at line 515 | A guard that looks for the door named in Blender |

### What it costs

- Console status: **built for the console, not run on one yet**.
- **A look is one line into the level** (`Collision::segment`): the triangles in the
  lookup cells the line crosses ([What collision costs](collision/costs.md) has the
  numbers). With `blocked_by`, one more question to the colliders whose boxes the line
  crosses. A viewer that looks for layers costs up to four lines a look.
- A target out of range or outside the cone costs no line at all (`in_view` in
  `sight.rs` answers first).
- Nothing is allocated per frame. The job keeps one list that grows to the number of
  viewers and stays.
- **The answers are a frame old when you read them.** The job runs after `Update` and
  after characters have walked, so it sees this frame's places; `Seen` and
  `SightChanged` are read by your systems in the next frame's `Update`.
- A game with no `LineOfSight` has none of this: `hello`, `quads` and `rally` are the
  same size as before the feature existed (to within 5 bytes).

## Looking for a kind of thing: layers

**Why:** a turret should shoot whichever enemy comes, not one entity it was told about
when it was spawned.

`LineOfSight::of_layers(mask)` looks for anything with a
[`Collider`](collision/colliders-and-triggers.md#colliders-and-layers) that has one of
those bits in its `layers`. The point looked at is the middle of the collider's shape.
The sentry of `examples/guards` is the smallest one there is:

From `examples/guards/src/lib.rs`, lines 658-669:

```rust
    commands.spawn((
        Staged,
        Sentry,
        LineOfSight::of_layers(INTRUDER)
            .all_round()
            .range(SENTRY_RANGE),
        Viewer {
            slot: 2,
            known: None,
        },
        Transform::from_translation(SENTRY),
    ));
```

and what it looks for is the player, because the player's collider is on that layer
(`INTRUDER` is the bit 2):

From `examples/guards/src/lib.rs`, lines 609-611:

```rust
            Collider::sphere(0.4)
                .with_offset(Vec3::Y)
                .with_layers(INTRUDER, 0),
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
  [hit queries](aim.md#hit-queries-shots-and-swings) see). Triggers count too.

`.blocked_by(mask)` works with either kind of target: colliders on those layers stop
the line as the level's walls do. The viewer's own collider and the target's never
block. Without it only the level blocks: a guard sees through other guards. No example
has a blocking collider yet; in outline, a turret that crates hide things from is
`LineOfSight::of_layers(ENEMY).range(30.0).all_round().blocked_by(CRATE)`.

### Try changing

Run on `examples/guards` like the rows above.

| Change | What you see | What the checks report |
|---|---|---|
| The player: `.with_layers(INTRUDER, 0)` → `.with_layers(1, 0)` | The sentry looks for a layer nobody is on now, and sees nobody. The guard, which looks for the player itself, chases as before | 19 passed, 2 failed: "the sentry, looking for a layer, sees the player's collider in the open", "the sentry told of it twice: seen, then lost" |
| The sentry: `.range(SENTRY_RANGE)` → `.range(SENTRY_RANGE).cone(1.05)` | It no longer looks all round: the player walks by outside its cone | 19 passed, 2 failed: "the sentry, looking for a layer, sees the player's collider in the open", "the sentry told of it twice: seen, then lost" |

## Many viewers: taking turns

**Why:** a look is a line into the level, and a line costs the triangles in the lookup
cells it crosses. One guard looking every frame is nothing. Forty are forty lines a
frame, and no player can tell whether a guard noticed them two frames late.

The eight cameras of `examples/guards` share one look a frame between them:

From `examples/guards/src/lib.rs`, lines 698-712:

```rust
        commands.spawn((
            Staged,
            Watcher,
            LineOfSight::of(drone)
                .all_round()
                .range(60.0)
                .heights(0.0, 0.0)
                .every(CAMERAS as u8),
            Viewer {
                slot: 3 + n,
                known: None,
            },
            Mesh3d::new(kit.lens, Color(50, 50, 60)),
            Transform::from_translation(place),
        ));
```

With `every(8)` each viewer looks every eighth frame, and they take turns: eight
cameras cast one line in each frame, not eight in every eighth. (`.heights(0.0, 0.0)`
puts the eye at the lens and the point looked at on the drone itself: neither is a
figure standing on its feet.) Forty guards with `every(4)` cast ten lines a frame.

Between looks nothing is written, except that `seconds_since` goes on counting for a
target that is lost. A memory therefore runs out on time, whatever `every` is; a
sighting can be up to `every − 1` frames late (at 50 frames a second, `every(5)` is a
tenth of a second: a human reaction is twice that).

**Turns are by order.** `every` deals the turns by the order the viewers are stored in
(`watch` in `sight.rs`). When viewers are spawned or despawned the turns are dealt
again, and one viewer may wait a few frames longer, once.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| The cameras: `.every(CAMERAS as u8)` → `.every(1)` | Each looks in every frame: 160 looks each instead of 20, eight a frame instead of one | 20 passed, 1 failed: "eight cameras that look every eighth frame: one look a frame, each in its turn" |
| The cameras: `.heights(0.0, 0.0)` taken out | They look from 1.6 m above their lenses, at a point a metre above the drone, and see it all the same: nothing is in between | All 21 pass |

## Asking yourself: `sees`

**Why:** sometimes the eye is not an entity (the camera, a point on a path), or the
answer is needed in the same system, once, on a button press.

[`sees(level, eye, facing, point, range, half_angle)`](reference.md#sees) is the
question without the component. It gives the distance when `point` is in range, in the
cone about `facing` (a direction of length 1) and not behind anything of `level`;
`None` otherwise. Pass `None` for the level to ask about range and cone only. What the
line meets in its last 5 cm does not count, so the point may lie on a floor.

No example calls it yet. In outline, "can the camera see the pickup?", for a hint
arrow:

```rust
let seen = sees(Some(collision), eye, forwards, pickup, 40.0, 0.6).is_some();
```

It is the same function the component uses for each look (`look` in
`crates/bevy_ps2/src/sight.rs`), so the two always agree.

| Use `LineOfSight` when | Call `sees` (or `Collision::segment`) yourself when |
|---|---|
| something should react to seeing: guards, turrets, cameras, shy animals | you need the answer in the same system, this frame |
| you want a memory, a message on change, turns between many viewers | you ask once, at a moment: on a button press, when a door opens |
| behaviour should come from data (a property in Blender) | the eye is not an entity: the camera, a point on a path |

`examples/bumps` has a watcher written the second way, with `Collision::segment`
([Rays](collision.md#rays)).

## The `LineOfSight`, `LookFor`, `Range`, `Cone`, `EyeHeight`, `Memory`, `Every` and `Blockers` properties

### What it does

Makes an object of a level a viewer, with no code for that object. `LineOfSight` looks
for a kind of thing (collider layers); `LookFor` looks for one object, by its name. The
other six are the numbers of either.

### Where to put it in Blender

On the object that looks: an empty where the eye's owner stands, or the root of a
figure. Object tab → Custom Properties → New
([Adding a custom property in Blender](blender-properties.md#adding-a-custom-property-in-blender)).
The object's front is its −Y in Blender (the game's −z): that is straight ahead.

- `LineOfSight`: an Integer, the layer bits to look for.
- `LookFor`: a String, the name of another object **of the same file**.
- The six beside it: Float or Integer.

With the engine's Blender add-on the property is picked from a list, `LookFor` is an
object picker, and the view shows the range as a ring and the cone as a wedge
([Hints in the 3D view](workflow/addon.md#hints-in-the-3d-view)).

The game must register the ones it uses, once, where it builds its `App` (see
[What the converter and the loader do](#what-the-converter-and-the-loader-do)).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `LineOfSight` | a number: collider layer bits (1, 2, 4, …, added up) | not there: no viewer | The object looks for any collider on those layers: `LineOfSight::of_layers(bits)` |
| `LookFor` | text: an object's name | not there: no viewer | The object looks for that one object: `LineOfSight::of(it)` |
| `Range` | metres | 20 | How far it sees |
| `Cone` | **degrees** to each side of straight ahead; 180 is all round | 60 | The cone. (In code the same number is in radians) |
| `EyeHeight` | metres | 1.6 | How high the eye is over the object's origin |
| `Memory` | seconds | 0 | How long a lost target is remembered |
| `Every` | a whole number of frames, 1 or more | 1 | It looks once in this many frames |
| `Blockers` | a number: collider layer bits | 0 | Colliders on these layers block the view |

There is no property for `target_height`: it stays 1.0.

### What it becomes in the game

A [`LineOfSight`](reference.md#lineofsight) on the object's entity, and with it a
[`Seen`](reference.md#seen). From then on it is the component of
[this chapter](#a-viewer-that-sees-lineofsight): the game reads `Seen` and
`SightChanged`.

### Example

`examples/workflow/make-assets.py` writes the yard's level as Blender would export it.
Its first post watches the door:

```text
Post.A:   LookFor = Door    Range = 12
```

From `examples/workflow/make-assets.py`, lines 248-252:

```python
for label, x, z in (("A", -6.0, -4.0), ("B", 0.0, -5.0), ("C", -3.0, 2.0)):
    # (The first post watches the door: a property that names another object, made a
    # component by a rule of the engine's that waits for the whole scene.)
    watch = {"LookFor": "Door", "Range": 12.0} if label == "A" else None
    yard.box(f"Post.{label}", (-0.1, 0.0, -0.1), (0.1, 0.6, 0.1), (230, 200, 80), at=(x, 0.0, z), extras=watch)
```

The game registers the rule:

From `examples/workflow/src/lib.rs`, lines 184-184:

```rust
        .property_in_scene::<LineOfSight>("LookFor")
```

and checks what arrived:

From `examples/workflow/src/lib.rs`, lines 514-517:

```rust
        watch.is_some_and(|sight| {
            find("Door", level).map(SightTarget::Entity) == Some(sight.target)
                && sight.range == 12.0
        }) && sights.iter().count() == 1,
```

No example has the `LineOfSight` property (the layers) in a level yet; a game writes
`app.property::<LineOfSight>("LineOfSight")` for it.

### The same from code

`LookFor = Door` with `Range = 12` is `LineOfSight::of(door).range(12.0)`. The guards of
`examples/guards` are made that way, with a cone, a memory and turns as well:

From `examples/guards/src/lib.rs`, lines 637-641:

```rust
                LineOfSight::of(player)
                    .range(GUARD_RANGE)
                    .cone(GUARD_CONE)
                    .memory(GUARD_MEMORY)
                    .every(2),
```

and `LineOfSight = 2` with `Cone = 180` and `Range = 13` is the sentry:

From `examples/guards/src/lib.rs`, lines 661-663:

```rust
        LineOfSight::of_layers(INTRUDER)
            .all_round()
            .range(SENTRY_RANGE),
```

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes every one into the scene
   file as a number or as text. With `assets/properties.json` beside it (written by the
   game's build from the rules it registered) the converter also checks that `LookFor`
   names an object of the file.
3. **Spawn**: `Scenes::spawn_under` gives the object's entity its `Properties`.
4. **The rule**, in `crates/bevy_ps2/src/sight.rs`:
   - `app.property::<LineOfSight>("LineOfSight")` runs `LineOfSight::from_property` as
     soon as the entity has its `Properties`: `LineOfSight::of_layers(number)`. Text
     gives no component.
   - `app.property_in_scene::<LineOfSight>("LookFor")` runs `LineOfSight::from_scene`
     once every object of the scene exists
     ([Properties that name other things](workflow/copies-and-rules.md#properties-that-name-other-things)): `scene.named(value)`
     finds the entity of the named object, and the entity gets `LineOfSight::of(it)`.
   - Both then call `with_properties`, which reads the six numbers beside it.
5. Adding the component adds `Seen` and puts the sight job on the engine's list
   (`enlist_sight`).

### Try changing

The first row was run on `examples/workflow`; the others follow from
`LineOfSight::from_property`, `from_scene` and `with_properties` in `sight.rs`.

| Change | What happens |
|---|---|
| `examples/workflow/make-assets.py`: `"LookFor": "Door"` → `"Dor"` | The game prints "LookFor: there is no object called 'Dor'", the post gets no component, and the check "a property naming another object became a component" fails |
| `LineOfSight = Door` (text where the layers' number is expected) | No component: `value.number()?` ends `from_property`. The name goes in `LookFor` |
| `LineOfSight = 0` | A viewer that looks for no layer: it never sees anything, and still costs its turn |
| Both `LineOfSight` and `LookFor` on one object, both registered | One component: the `LookFor` rule runs later and its `LineOfSight` replaces the other |
| `Cone = 1.05` (radians, as in code) | A cone of one degree to each side: it sees almost nothing. The property is in degrees |
| `Cone = 180` or more | All round: `in_view` skips the cone test from π up |
| `Every = 0`, or negative | 1: `with_properties` takes at least 1. Over 255 it is 255 |
| `Range`, `Memory` or `EyeHeight` as text | The default stays: `all.number(..)` gives nothing for text |
| `Blockers = 4` | Colliders on layer 4 hide targets, as `.blocked_by(4)` |
| A viewer that should look for the player, who is spawned in code at a spawn point | Not possible by name: the player is not an object of the scene. Give those viewers their target in code |

### Common mistakes

- **The property does nothing**: the game did not register it. Each of the two needs
  its own line, and they are different calls: `property` for `LineOfSight`,
  `property_in_scene` for `LookFor`.
- **`LookFor` names an object of another file** (a prop's part from the level, the
  level's door from a prop): a name is looked up in the file it was written in
  ([On a copy of a prop](workflow/copies-and-rules.md#on-a-copy-of-a-prop)).
- **The viewer looks sideways**: its front is the object's −Y in Blender. Turn the
  object, not its mesh.

### Used in

Every example in which `"LineOfSight"`, `"LookFor"`, `"Cone"`, `"EyeHeight"`, `"Memory"`,
`"Every"` or `"Blockers"` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`workflow`](workflow/example.md#the-workflow-example) | `"LookFor"` at `examples/workflow/make-assets.py` line 251 | Guard A looks for the door, 12 m far |

### Limits and messages

- One viewer per object: an object has one `LineOfSight`.
- `Cone` is in degrees here and `half_angle` in radians in code.
- The exporter must have **Include → Custom Properties** on, or nothing arrives.
- Console status: built for the console, not run on one yet.

## Related chapters

- [The ground under a thing](sight/ground.md): `GroundProbe`, the other sensor.
- [A guard's state machine, and the `guards` example](sight/guards.md): what to do with
  `Seen` and `SightChanged`.
- [Following, by property](sight/following.md): the `Follow` and `Follow2d` properties.
- [Collision](collision.md): the level's collision that blocks the view, and rays to
  cast yourself.
- [Colliders, layers and trigger zones](collision/colliders-and-triggers.md): the
  layers a viewer looks for.
- [Characters moved by intent](characters/intent.md): how a guard walks to what it saw.
- [ECS and state machines](ecs-and-state-machines.md): a state machine built up from
  nothing.
- [Properties that name other things](workflow/copies-and-rules.md#properties-that-name-other-things): `property_in_scene`.
- Reference: [`LineOfSight`](reference.md#lineofsight), [`Seen`](reference.md#seen),
  [`SightChanged`](reference.md#sightchanged), [`sees`](reference.md#sees).
