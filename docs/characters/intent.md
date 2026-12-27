# Characters moved by intent

**Why:** read the stick, turn it by the camera, choose a speed, crouch, walk, face the
way it goes: that block is the same in every game on foot, and the same again for every
guard and sheep. With a [`MoveIntent`](../reference.md#moveintent) on the entity the
engine does it. The game only says what the character *wants*, and nothing in the game
calls `walk`.

## The smallest working code

Spawn a `MoveIntent` and a place to stand:

From `examples/motor/src/lib.rs`, lines 365-371:

```rust
let hopper = commands
    .spawn((
        Cast::Hopper,
        MoveIntent::default(),
        Transform::from_translation(HOPPER_START),
    ))
    .id();
```

(`Cast` is the example's own marker for who is who.) `MoveIntent` brings a `Character`
with the usual sizes, a [`CharacterState`](../reference.md#characterstate) and a
`Transform` with it, unless the entity has them. Then write what it wants. For a player
that is a copy of the controller:

From `examples/motor/src/lib.rs`, lines 444-451:

```rust
let mut stick = pad.left_stick();
if stick.length_squared() < 0.04 {
    stick = pad.dpad();
}
intent.wish = stick;
intent.run = pad.pressed(GamepadButton::RightTrigger);
intent.jump = pad.just_pressed(GamepadButton::South);
intent.crouch = pad.pressed(GamepadButton::East);
```

That is the whole of the player's movement code. What runs when:

1. The game's `Update` systems write the intent.
2. After `Update`, and before the cameras move, the engine goes through every entity
   with a `MoveIntent`: it calls `Character::crouch` and `Character::walk` (the two
   calls of the parts above) on the level's collision and writes the new `Transform`.
   So a camera follows this frame's step, not last frame's. (This is one of the
   engine's *jobs*, in the schedule `PostUpdate`; a system of yours can be put before
   or after them by name, see
   [Before or after the engine's walk](#before-or-after-the-engines-walk).)
3. It writes the `CharacterState` if it is different, sets `jump` back to `false`, and
   sends the messages of the frame.

## Settings and defaults

| Field | Default | What it is |
|---|---|---|
| `wish` | zero | Where it wants to go, as a stick says it: `x` to the right, `y` forwards, length 1 is full speed (more counts as 1, less is slower). Forwards is the world's −z unless the entity has a `MoveRelativeTo` |
| `run` | `false` | At `run_speed` |
| `jump` | `false` | Start a jump if it stands. The engine takes it: it is `false` again after the move, whether a jump was made or not |
| `crouch` | `false` | Crouch; let go, it stands up where there is room |
| `walk_speed`, `run_speed`, `crouch_speed` | 4.0, 6.5, 2.5 | Metres a second at full stick; `MoveIntent::default().speeds(3.0, 6.0, 1.5)` sets the three |

Beside it, each optional:

| Component | Without it | What it does |
|---|---|---|
| [`Character { .. }`](../reference.md#character) | the default ball | The body: its sizes, a capsule, a ledge guard |
| [`MoveRelativeTo(camera)`](../reference.md#moverelativeto) | forwards is −z | "Forwards" is away from that camera |
| [`FaceMovement { turn_speed }`](../reference.md#facemovement) | it never turns | Turns the entity to where it goes; 10 radians a second by default |
| [`WalkOn(level)`](../reference.md#walkon) | the one level there is | Which level, when several are loaded |
| [`MoveOverride`](moves.md#a-velocity-in-place-of-the-wish-moveoverride) | it moves by its wish | A velocity of the game's in place of the wish for a while: a dash, a slide, a plunge |
| [`MovePush`](moves.md#a-velocity-on-top-movepush) | nothing is added | A velocity added to the move: a knock-back, a conveyor |
| [`Momentum`](moves.md#speed-that-builds-up-and-runs-out-momentum) | full speed at once | Speed that builds up and runs out |

All of these, and the `MoveIntent` itself, can also come from custom properties on an
object in Blender: [Characters set up in Blender](from-blender.md).

## A character of your own

Add the `Character` beside the intent to change its sizes, make it a capsule or give it
a ledge guard. The player of `motor`:

From `examples/motor/src/lib.rs`, lines 318-330:

```rust
let player = commands
    .spawn((
        Cast::Player,
        MoveIntent::default(),
        FaceMovement::default(),
        Character {
            shape: CharacterShape::Capsule,
            max_drop: Some(1.0),
            ..Character::default()
        },
        Transform::from_translation(PLAYER_START),
    ))
    .id();
```

## Which level

With one level there is nothing to say: the level in play
([`Levels`](../reference.md#levels)) is used, or else the one loaded scene that has
collision (a level from `Scenes::load_level`, or one made in code and handed over with
`Scenes::add_collision`, as `motor` does). With several loaded at once, put a
[`WalkOn(level)`](../reference.md#walkon) on the entity. While no level is found (one is
still loading, or there are two and no `WalkOn`) the character stays where it is.
[`collision_for`](../reference.md#collision_for) is the same lookup, for a job of your own.

## Anyone can write it

A guard, a companion or a sheep is the same component, written by the game's own logic
instead of from a controller. Three helpers: `go(direction)` wants a direction in the
world, `head_for(from, to)` wants a place and returns how far it still is, `stop()`
wants nothing. The patrol of `motor` walks a list of places with them:

From `examples/motor/src/lib.rs`, lines 457-469:

```rust
fn patrol(mut walkers: Query<(&Transform, &mut MoveIntent, &mut Patrol)>) {
    for (at, mut intent, mut patrol) in &mut walkers {
        let (to, run) = ROUTE[patrol.next];
        intent.run = run;
        if intent.head_for(at.translation, to) < 0.3 {
            patrol.next = (patrol.next + 1) % ROUTE.len();
            if patrol.next == 1 {
                patrol.laps += 1;
                intent.jump = true;
            }
        }
    }
}
```

`head_for` sets `wish` towards `ROUTE[patrol.next]` and says how far that is along the
ground. Nearer than 0.3 m, the patrol takes the next place; at the start of each lap it
also asks for a jump. A guard that chases the player is the same three lines with the
player's place for `to`. (`go` and `head_for` give directions in the world, so they are
for entities without a `MoveRelativeTo`.)

The engine can be the writer too. A
[`MoveFromAction`](../reference.md#movefromaction) on the entity copies its actions
(move, run, jump, crouch, filled from a controller or by the game) into the intent
each frame, so that a player on foot needs no system at all. Actions belong to
[Input](../input.md); [the `actors` example](#the-actors-example) below is three
characters moved that way.

Because the engine takes `jump` back every frame, "keep hopping" is to ask every frame:

From `examples/motor/src/lib.rs`, lines 472-478:

```rust
fn hop(mut hoppers: Query<(&Cast, &mut MoveIntent)>) {
    for (who, mut intent) in &mut hoppers {
        if *who == Cast::Hopper {
            intent.jump = true;
        }
    }
}
```

## Relative to the camera, and facing

[`MoveRelativeTo(camera)`](../reference.md#moverelativeto) makes "forwards" away from the
camera, along the ground. The camera needs the player's entity and the player needs the
camera's, so it is inserted afterwards:

From `examples/motor/src/lib.rs`, lines 334-350:

```rust
let mut follow = FollowCamera::new(player)
    .at(6.0, 3.0)
    .stick(Port::ONE)
    .walls(level);
follow.look_height = 0.9;
let camera = commands
    .spawn((
        // ...
        follow,
        Transform::from_translation(PLAYER_START + Vec3::new(0.0, 3.0, 6.0)),
    ))
    .id();
commands.entity(player).insert(MoveRelativeTo(camera));
```

It asks where the camera has been *told* to be, not where its eased `Transform` is: an
eased camera lags behind, and a direction read from its rotation bends a straight push
into a curve. For a [`FollowCamera`](../camera.md#a-camera-that-follows) that is from its
place to its target (`Swing::Free`), its `yaw` (`Swing::Fixed`, and a free camera while
it aims) or its target's back (`Swing::Behind`); for a `FirstPerson`, its `yaw`; for any
other entity, the way its `Transform` faces. If the entity is gone, forwards is −z again.

[`FaceMovement { turn_speed }`](../reference.md#facemovement) turns the entity about the
upright axis until its −z (the front of a model from Blender) points where it wants to
go, at `turn_speed` radians a second. Standing, it keeps its facing. The patrol turns
more slowly than the player:

From `examples/motor/src/lib.rs`, lines 357-358:

```rust
MoveIntent::default().speeds(3.0, 6.0, 1.5),
FaceMovement { turn_speed: 6.0 },
```

## What it is doing: a state to read

The engine writes a [`CharacterState`](../reference.md#characterstate) on the entity:

| State | When |
|---|---|
| `Idle` | On the ground, wanting to go nowhere |
| `Walking` | On the ground, wanting to go somewhere |
| `Running` | The same with `run` on |
| `Crouching` | Crouched on the ground, moving or not |
| `Rising` | In the air and going up |
| `Falling` | In the air and going down |
| `Driven` | On the ground and moved by a [`MoveOverride`](moves.md#a-velocity-in-place-of-the-wish-moveoverride), not by its own wish: a dash, a slide, held still. Never seen in a game without a `MoveOverride` |

It is written only when it is different, so Bevy's `Changed<CharacterState>` filter is
the moment something *began*: the place to start an animation or a sound.

From `examples/motor/src/lib.rs`, lines 504-519:

```rust
fn watch(
    changed: Query<(&Cast, &CharacterState, &Transform), Changed<CharacterState>>,
    all: Query<(&Cast, &Transform)>,
    mut story: ResMut<Story>,
) {
    for (&who, &state, _) in &changed {
        story.changes[who as usize] += 1;
        match who {
            Cast::Player => story.states.push(state),
            Cast::Patrol => {
                story.patrol_ran |= state == CharacterState::Running;
                story.patrol_fell |= state == CharacterState::Falling;
            }
            Cast::Hopper => {}
        }
    }
```

The example only counts. A game would `match state` in the same loop and play the idle,
walk, run or jump clip of an
[`AnimationPlayer`](../animation.md) on the same entity.

`Walking` and `Running` are what it wants, not what it manages: pushed against a wall
it is `Walking` still. `state.airborne()` (`Rising` or `Falling`) and
`state.grounded()` (the other five) ask for either half. A `match` on the state needs
an arm for each of the seven, or `_`.
The numbers are in the `Character`, as before (`grounded`, `rising`, `crouching`,
`held_at_ledge`).

## Moments: messages

A message is Bevy's way to say "this happened" to any system that cares
([Bevy in brief](../bevy-in-brief.md)). Three are sent:

| Message | When | What it carries |
|---|---|---|
| [`Jumped`](../reference.md#jumped) | It left the ground in a jump | `entity` |
| [`Landed`](../reference.md#landed) | It came down on a floor from a jump or a fall (walking down steps is not a landing) | `entity`, and `speed`: how fast it was falling, in metres a second. About 7.5 after a jump on level ground, more after a drop |
| [`HeldAtLedge`](../reference.md#heldatledge) | The ledge guard first holds it: once, not every frame it stays there | `entity` |

From `examples/motor/src/lib.rs`, lines 481-500:

```rust
fn tally(
    mut jumped: MessageReader<Jumped>,
    mut landed: MessageReader<Landed>,
    mut held: MessageReader<HeldAtLedge>,
    cast: Query<&Cast>,
    mut story: ResMut<Story>,
) {
    for jump in jumped.read() {
        if let Ok(&who) = cast.get(jump.entity) {
            story.jumped[who as usize] += 1;
        }
    }
    for landing in landed.read() {
        if let Ok(&who) = cast.get(landing.entity) {
            story.landed[who as usize] += 1;
            story.hardest[who as usize] = story.hardest[who as usize].max(landing.speed);
        }
    }
    story.held += held.read().count() as u32;
}
```

A game would play a thud or spawn dust where the example adds one; `landing.speed` says
how hard. The messages are written after `Update`, so a system in `Update` reads them
the frame after. To read them in the frame they happen, put the reading system after
the engine's walk ([below](#before-or-after-the-engines-walk)).

The three messages are made known to Bevy when the first `MoveIntent` is added (so a
game without one has no code for them). If a system that reads one can run before any
`MoveIntent` exists (the character arrives later, with a level), add the message in the
game too: `app.add_message::<Landed>()`. Bevy will not run a system whose message is
unknown.

## Before or after the engine's walk

**Why:** the engine walks after `Update`. Most game code does not care. A camera of
your own, or anything that must be exactly where the character is *this* frame, does:
run in `Update`, it sees the place of the frame before.

The engine's work has names a system can be ordered against: the system sets
[`Ps2Systems`](../reference.md#ps2systems). The walk is one of the jobs of
`Ps2Systems::Jobs`, in the schedule `PostUpdate`. No example of this chapter needs it;
`examples/lifecycle` orders a follower against the same jobs (there they move a square
by a tween, not a character):

From `examples/lifecycle/src/lib.rs`, lines 431-443:

```rust
.add_systems(
    PostUpdate,
    (
        before_jobs.before(Ps2Systems::Jobs),
        // Where a camera of the game's own goes: after everything the engine
        // moves, before transforms are passed down to children.
        follow_mover
            .after(Ps2Systems::Jobs)
            .before(TransformSystems::Propagate),
        // After the engine has found this frame's overlaps.
        hits_now.after(Ps2Systems::LateJobs).after(after_transforms),
    ),
)
```

| A system placed | Sees |
|---|---|
| in `Update` | The character where last frame's walk left it; `Jumped`, `Landed` and `HeldAtLedge` of the frame before. It is where intents are written |
| in `PostUpdate`, `.before(Ps2Systems::Jobs)` | The same, after all of `Update`: the last moment to change an intent |
| in `PostUpdate`, `.after(Ps2Systems::Jobs)` | This frame's `Transform`, `CharacterState` and messages. Add `.before(TransformSystems::Propagate)` if it moves something that has children |

Two things the names do not give. A name has a meaning only in its own schedule:
`.after(Ps2Systems::Jobs)` on a system in `Update` orders nothing. And a system cannot
be put *between* two of the engine's jobs (after the walk but before the engine's
cameras, say): the jobs run as one. [The engine's work, in
order](../lifecycle/engine.md) has the whole frame, and `examples/lifecycle` checks
each of these placings.

## The call, or the component?

Both stay, and one game can use both.

| Use `MoveIntent` when | Call `Character::walk` yourself when |
|---|---|
| it walks as characters do: a player, guards, a crowd | the move follows no velocity at all: on rails, carried by a platform, replayed from a recording of places |
| animations and sounds should hang off a state and messages | you need the result in the same system, this frame, among your other `Update` systems (as `bumps` does for its own camera and watcher) |
| behaviour should come from data (a [property in Blender](from-blender.md)) | the character walks on something that is not a level known to `Scenes`, or on two collisions in turn |
| it dashes, slides or is knocked back: add a [`MoveOverride` or a `MovePush`](moves.md) beside the intent | a test wants one walk with nothing else round it |

To give the character a velocity for a while (a dash, a knock-back, standing still for
an attack), leave the `MoveIntent` where it is and add a `MoveOverride` or a
`MovePush`: [Moves that are not a walk](moves.md). To take it away from the engine
altogether (a cutscene that places it), remove the `MoveIntent` and move the
`Transform` or call `walk` yourself; insert it again to hand back. Setting
`character.rising` (a spring pad) works with either.

## Try changing

All in `examples/motor/src/lib.rs`, each tried with `./x pc motor --test` (16 checks
when nothing is changed).

| Change | What you see | What the checks report |
|---|---|---|
| The line `commands.entity(player).insert(MoveRelativeTo(camera));` becomes `let _ = MoveRelativeTo(camera);` | Nothing differs until the camera is swung round. Then "up" on the stick still walks along the world's −z, across the picture | 1 fails: "with the camera swung round, up on the stick is away from the camera" |
| Delete the player's `FaceMovement::default(),` | It walks the same path but never turns: its nose points along −z the whole run | 1 fails: "and it has turned to face the way it goes" |
| The patrol's `FaceMovement { turn_speed: 6.0 }` becomes `turn_speed: 0.5` | The patrol takes seconds to come round at each corner, walking sideways meanwhile. Its path is the same: facing does not steer | All 16 checks still pass |
| In `control`, `intent.wish = stick;` becomes `intent.wish = stick * 0.5;` | The player walks at half speed, and is `Walking` still: the state does not say how fast. It is late for every part of the recording | 7 fail, the first "moved by its MoveIntent alone, the player walks into the beam and is stopped" |
| In `hop`, `intent.jump = true;` becomes `intent.jump = false;` | The green hopper stands still, `Idle` | 1 fails: "the hopper, asking every frame, jumps each time it lands and stays in its place" |
| In `setup`, after the line `let level = scenes.add_collision(..);`, add a second collision: `scenes.add_collision(Collision::from_triangles(vec![[Vec3::new(50.0, 0.0, 50.0), Vec3::new(51.0, 0.0, 50.0), Vec3::new(50.0, 0.0, 51.0)]]));` | Nobody moves. Two scenes have collision and no entity says which it walks on | 13 fail; only "every part was checked", the statue's and "something was drawn" pass |
| The same, and add `bevy_ps2::WalkOn(level),` to the player's spawn | The player walks again; the patrol and the hopper still stand | 3 fail: the patrol's two and the hopper's |
| Add `MoveIntent::default(),` to the statue's spawn | The statue falls to the ground and stands there: now it asked to be walked | 1 fails: "a Character without a MoveIntent is not moved and gets no state" |

## Common mistakes

- **Nobody moves, and nothing is printed**: no level was found. Either none has
  collision yet, or two have and the entity has no `WalkOn`. The character waits where
  it is.
- **Bevy refuses a system that reads `Landed`** (or `Jumped`, `HeldAtLedge`): it can
  run before the first `MoveIntent` exists, when the message is not yet known. Add
  `app.add_message::<Landed>()`.
- **It hops for ever**: something sets `intent.jump` every frame, or from `pressed`.
  The engine takes the jump back after each move; set it from `just_pressed`.
- **The stick steers by the world, not the picture**: there is no `MoveRelativeTo`, or
  it names an entity that is gone.
- **The character slides about without turning**: it has no `FaceMovement`.
- **A character that is the child of a moving entity ends up in the wrong place**: its
  `Transform` is taken as its place in the world. Give it no parent.
- **A sound for landing plays a frame late**: a system in `Update` reads the messages
  the frame after. If it must be the same frame, read them in `PostUpdate`,
  `.after(Ps2Systems::Jobs)` ([above](#before-or-after-the-engines-walk)).
- **A camera of the game's own trails one frame behind the character**: it runs in
  `Update`, before the walk. Use the engine's cameras, or put it after
  `Ps2Systems::Jobs`.

## Used in

Every example in which `MoveIntent`, `CharacterState`, `MoveRelativeTo`, `FaceMovement`,
`WalkOn` or `collision_for` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](#the-actors-example) | `MoveIntent` at `examples/actors/src/lib.rs` line 265; `CharacterState` at line 150; `FaceMovement` at line 242 | Three characters, written by two controllers and by the game |
| [`city`](../city.md#the-city-example) | `MoveIntent` at `examples/city/src/tour.rs` line 115; `MoveRelativeTo` at `examples/city/src/lib.rs` line 283; `FaceMovement` at `examples/city/src/kinds/player.rs` line 43 | The player, relative to the camera; the pedestrians turn the way they go |
| [`guards`](../sight/guards.md#the-guards-example) | `MoveIntent` at `examples/guards/src/lib.rs` line 129; `FaceMovement` at line 608 | Guards that patrol, chase and return |
| [`hopper`](../examples/hopper.md) | `MoveIntent` at `examples/hopper/src/lib.rs` line 223; `FaceMovement` at line 224 | The hopper that crosses the pond: a script writes its intent for the first frames, then the controller does, through a `MoveFromAction` |
| [`motor`](#the-motor-example) | `MoveIntent` at `examples/motor/src/lib.rs` line 321; `CharacterState` at line 182; `MoveRelativeTo` at line 350; `FaceMovement` at line 322 | Three characters moved by it: the controller, a list of places, a jump every frame |
| [`moves`](moves.md#the-moves-example) | `MoveIntent` at `examples/moves/src/lib.rs` line 349; `CharacterState` at line 227; `FaceMovement` at line 350 | The walk under its dashes, pushes and slides |
| [`playground`](../blender/playground.md#the-playground-example) | `MoveIntent` at `examples/playground/src/lib.rs` line 112; `CharacterState` at line 475; `MoveRelativeTo` at line 116; `FaceMovement` at line 113; `WalkOn` at line 117 | All from Blender but the stick's part; the script writes the wish |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `MoveIntent` at `examples/thicket/src/lib.rs` line 184; `FaceMovement` at `examples/thicket/src/kinds/beetle.rs` line 94 | The pad or the script writes the gardener's, a beetle's own system the beetle's; both turn the way they walk |
| [`workflow`](../workflow/example.md#the-workflow-example) | `MoveIntent` at `examples/workflow/src/lib.rs` line 331; `FaceMovement` at `examples/workflow/src/kinds/guard.rs` line 71 | The guards a spawner makes |

## What it costs

- Console status: **passed on a console**, in `motor` and `actors` (27 December 2026).
- It costs what the walks cost ([the ball](../characters.md#what-it-costs),
  [the capsule](../characters.md#what-it-costs-1)) and a few comparisons each; nothing is allocated per
  frame.
- A game with no `MoveIntent` has none of it: the job and the three messages are set up
  when the first one is added, and `quads`, `rally` and `hello` are the same size as
  before.
- The entity must not have a parent that is moved or turned.
- Characters still do not see each other or `Collider`s.

## The `motor` example

### What it shows

Movement by components alone. Four figures stand on the level of `walker`, with a ramp
added:

- **the player** (yellow) is moved by the controller, copied into its `MoveIntent`. It
  stops at the beam, crouches under it, climbs the stairs, is held at the platform's
  edge and jumps off;
- **the patrol** (blue) walks a list of places: up the ramp, off the block at its top,
  round and back at a run, with a hop at the start of each lap;
- **the hopper** (green) asks for a jump every frame;
- **the statue** (grey, in the air) has a `Character` and no `MoveIntent`. Nothing moves
  it.

The line of text shows each one's `CharacterState` and counts.

![A yellow figure on green ground, a beam and stairs ahead of it, a grey figure in the air on the left and a ramp on the right](../images/characters/motor-start.png)
*`motor` after half a second: the player, the statue hanging in the air (left) and the
patrol's ramp (right). The top line reads each one's state.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc motor --run` |
| In a browser | `./x web motor --run` |
| On a console | `./x ps2 motor --release --run` |
| Its checks | `./x pc motor --test`, `./x web motor --test`, `./x ps2 motor --release --test` |

### Controls

| On the controller | On a PC keyboard and mouse | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or the arrow keys | Walk. Up is away from the camera |
| R1, held | E | Run |
| ✕ (Cross) | Space | Jump |
| ○ (Circle), held | V | Crouch |
| Right stick | Move the mouse | Swing the camera round |

The patrol and the hopper always move by themselves. In a window on a PC and in a
browser the player is yours from the start, and no checks run; F1 (or "Play by itself"
on the web page) puts everyone back and starts the recording. In a test and on a
console a recorded controller plays the first 610 frames, then the checks run.

### Its assets

None: everything is made in code. The level is `BLOCKS` (the ground, the beam, the
platform, the block at the top of the ramp), the stairs of `boxes()` and the four
triangles of `ramp()`.

### A tour of the source

One file, `examples/motor/src/lib.rs`, in reading order.

**The `App`.** Look for what is *not* there: no system walks anyone. `control`,
`patrol` and `hop` write intents; `tally` and `watch` read what came back; the engine's
move happens after all of `Update`.

From `examples/motor/src/lib.rs`, lines 203-212:

```rust
.add_plugins(Ps2Plugin)
.insert_resource(ClearColor(SKY))
.init_resource::<Story>()
.add_systems(Startup, setup)
.add_systems(
    Update,
    (start_script, control, patrol, hop, tally, watch, hud).chain(),
)
.add_systems(First, checks)
.run();
```

**`setup`** builds the level as `walker` does and hands its triangles to `Scenes`. It
keeps no resource for the level: it is the one level there is, so every `MoveIntent`
finds it. Then it spawns the cast. The player and the hopper are quoted above
([A character of your own](#a-character-of-your-own),
[The smallest working code](#the-smallest-working-code)). The statue is the
counter-example:

From `examples/motor/src/lib.rs`, lines 375-381:

```rust
let statue = commands
    .spawn((
        Statue,
        Character::default(),
        Transform::from_translation(STATUE),
    ))
    .id();
```

It is 3 m up and stays there.

**The patrol's route** is a constant: places, and whether to run to each.

From `examples/motor/src/lib.rs`, lines 88-94:

```rust
const ROUTE: [(Vec3, bool); 5] = [
    (Vec3::new(8.0, 0.0, 8.0), false),
    (Vec3::new(8.0, 0.0, -0.3), false),
    (Vec3::new(8.0, 0.0, -3.5), false),
    (Vec3::new(10.5, 0.0, -3.5), false),
    (Vec3::new(10.5, 0.0, 8.0), true),
];
```

Every place has height 0, yet the second is on top of the 1.5 m block: `head_for` looks
only along the ground, and the character's own walk takes it up the ramp. Past the
block it has no ledge guard, so it drops off the far end.

**`control`, `patrol` and `hop`** are the three writers, quoted under
[The smallest working code](#the-smallest-working-code) and
[Anyone can write it](#anyone-can-write-it). **`tally` and `watch`** are the two
readers, quoted under [Moments](#moments-messages) and
[A state to read](#what-it-is-doing-a-state-to-read).

**The part that plays by itself** is a `Recording` for the player, as in `walker`: into
the beam, under it, a run, up the stairs to the edge, a jump off, then the right stick
swings the camera round and the left stick is pushed up once more.

**`checks`** notes one result at the end of each part, and at frame 610 adds what held
for the whole run. The order of the player's states is one comparison:

From `examples/motor/src/lib.rs`, lines 677-684:

```rust
t.check(
    "Changed<CharacterState> showed the player's states once each, in order",
    story.states
        == [
            Idle, Walking, Crouching, Walking, Running, Walking, Idle, Rising, Falling, Idle,
            Walking, Idle,
        ],
);
```

### What it checks

16 checks in a run on a PC (`./x pc motor --test`); the program prints each with `ok` or
`FAIL`:

- moved by its MoveIntent alone, the player walks into the beam and is stopped
- crouched under the beam, it stays down when the intent no longer asks
- with run on it is Running, at its run speed
- up the stairs and held at the platform's far edge, which a message told once
- a jump asked for in one frame is made, taken from the intent and told
- it lands below the platform, and the landing says how hard
- with the camera swung round, up on the stick is away from the camera
- and it has turned to face the way it goes
- every part was checked
- Changed<CharacterState> showed the player's states once each, in order
- the patrol, by the same component, climbed its ramp, fell off the end and ran back
- it hopped once a lap and landed from each hop and each drop
- the hopper, asking every frame, jumps each time it lands and stays in its place
- a state changes when something begins, not every frame
- a Character without a MoveIntent is not moved and gets no state
- something was drawn

The source has 9 `.check(` calls: some run more than once, or only on some platforms.

What they prove:

- The first four prove that **the engine's walk is the same walk**: the beam, the
  crouch that stays down, the run speed to within 2 cm over twenty frames, the stairs
  and the ledge guard all behave as in `walker`, with no `walk` call in the game.
  `HeldAtLedge` came exactly once.
- The two about the jump prove **`jump` is taken** (false again afterwards), that
  `Jumped` and `Landed` each came once, and that a 2 m drop lands harder than 9 m/s.
- The two about the camera prove **`MoveRelativeTo`** (the walk went away from where the
  camera stood, and not along −z) and **`FaceMovement`**.
- The states in order, and "a state changes when something begins", prove
  **`CharacterState` is written only on a change**: twelve changes for the player in
  610 frames.
- The patrol's two and the hopper's prove **the same component serves code**: a ramp
  climbed, a fall, a run, one hop a lap, and at least ten hops on the spot.
- The statue's proves **nothing is walked that did not ask**.

### Ideas to change

The table under [Try changing](#try-changing) has the edits to the intents. A few
more, in the same file:

| Change | What happens |
|---|---|
| The patrol's `.speeds(3.0, 6.0, 1.5)` becomes `.speeds(6.0, 6.0, 1.5)` | It walks its route as fast as it runs. Everything it must do still happens: all 16 checks pass |
| Give the player speeds: its `MoveIntent::default(),` becomes `MoveIntent::default().speeds(4.0, 9.0, 2.5),` | It runs faster while R1 is held. The check of the run speed reads the speed from the intent, so all 16 still pass |
| The player's `shape: CharacterShape::Capsule,` becomes `shape: CharacterShape::Ball,` | It walks under the beam without crouching, as in `walker`. 4 fail: "moved by its MoveIntent alone, the player walks into the beam and is stopped", "crouched under the beam, it stays down when the intent no longer asks", and the two that count the states |
| `const RAMP_TOP: f32 = 1.5;` becomes `9.0` | The ramp is now 61° steep, one degree more than `max_slope`. The patrol walks to its foot and stays there, `Walking`. 2 fail: the patrol's two |
| Give the patrol a ledge guard: under its `MoveIntent::default().speeds(3.0, 6.0, 1.5),` add `Character { max_drop: Some(1.0), ..Character::default() },` | It climbs the ramp and stops at the far end of the block, 1.5 m up, for good. 3 fail: the patrol's two, and "up the stairs and held at the platform's far edge, which a message told once" (`tally` counts every `HeldAtLedge`, and now there are two) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 386 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 203 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 292 |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 334 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 323; `CharacterShape` at line 324 |
| [Characters moved by intent](intent.md) | `MoveIntent` at `src/lib.rs` line 321; `CharacterState` at line 182; `MoveRelativeTo` at line 350; `FaceMovement` at line 322 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 314 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 398 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 199 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 200 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 436; `GamepadButton` at line 449 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 336 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 119; `self_play` at line 389 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 276; `Camera3d` at line 341 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 658 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character),
  [`CharacterShape`](../reference.md#charactershape),
  [`CharacterState`](../reference.md#characterstate),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FaceMovement`](../reference.md#facemovement),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats),
  [`HeldAtLedge`](../reference.md#heldatledge), [`Jumped`](../reference.md#jumped),
  [`Landed`](../reference.md#landed), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`MoveIntent`](../reference.md#moveintent),
  [`MoveRelativeTo`](../reference.md#moverelativeto), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 16 of 16 checks. What a person still has to look at
there is written down in `console-todo/motor.md`.

### Files

`examples/motor/src/lib.rs` is all of it. [The examples' gallery](../gallery.md) runs it
in a web page, with its code beside it.

## The `actors` example

### What it shows

The step after `motor`: not even the copying of the controller into the intent is the
game's. Each of three characters has an `ActionState` (what it is being asked to do:
move, jump, run, crouch), something fills that, and a
[`MoveFromAction`](../reference.md#movefromaction) writes the character's `MoveIntent`
from it each frame. No system of the example reads a controller or writes an intent.

![Two characters, each on a controller of its own, and a robot whose actions the game writes](../images/examples/actors.png)

- **Player one** (yellow) is filled from the controller in port 1, and has a *jump
  buffer*: ✕ pressed a moment before it lands still jumps.
- **Player two** (blue) is filled from the controller in port 2, with no jump buffer:
  the same early press is lost.
- **The robot** (green) has no controller. A system of the game writes its actions (a
  direction, a tap on jump), and the same `MoveFromAction` walks it round a square.

Then the recording takes player two from its controller (it stops, though its stick is
still pushed) and hands it to port 1: one controller walks two characters.

Actions, bindings and `PlayerInput` are explained in [Input](../input.md). This
section reads the example for what it says about characters.

ACTORS-PICTURE

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc actors --run` |
| In a browser | `./x web actors --run` |
| On a console | `./x ps2 actors --release --run` |
| Its checks | `./x pc actors --test`, `./x web actors --test`, `./x ps2 actors --release --test` |

### Controls

| On the controller | On a PC keyboard and mouse | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or the arrow keys | Walk. Up is the world's −z, away from the camera, which stands still |
| R1, held | E | Run |
| ✕ (Cross) | Space | Jump |
| ○ (Circle), held | V | Crouch |

The keyboard and mouse are the controller in port 1. Player two needs a second gamepad.
The robot always moves by itself. In a window on a PC and in a browser the players are
yours from the start, and no checks run; F1 (or "Play by itself" on the web page) puts
everyone back and starts the recordings. In a test and on a console two recorded
controllers play the first 390 frames, then the checks run.

### Its assets

None: everything is made in code. The level is one box to see and two triangles to
stand on.

### A tour of the source

One file, `examples/actors/src/lib.rs`, in reading order.

**The `App`.** Compare with [`motor`](#a-tour-of-the-source): `control`, `patrol` and
`hop` are gone. `hand_over` and `robot` are the only systems that change anything, and
neither names a `MoveIntent`.

From `examples/actors/src/lib.rs`, lines 166-175:

```rust
.add_plugins(Ps2Plugin)
.insert_resource(ClearColor(SKY))
.init_resource::<Story>()
.add_systems(Startup, setup)
.add_systems(
    Update,
    (start_scripts, hand_over, robot, tally, watch, hud).chain(),
)
.add_systems(First, checks)
.run();
```

**The actions** are four numbers, and `setup` says once which buttons mean them:

From `examples/actors/src/lib.rs`, lines 209-214:

```rust
// The actions, for both players. From here on nothing names a button.
actions.bind(MOVE, Binding::LeftStick);
actions.bind(MOVE, Binding::Dpad);
actions.bind(JUMP, Binding::Button(GamepadButton::South));
actions.bind(RUN, Binding::Button(GamepadButton::RightTrigger));
actions.bind(CROUCH, Binding::Button(GamepadButton::East));
```

**The cast.** One value says what every character does with its actions, and each
spawn adds who fills them:

From `examples/actors/src/lib.rs`, lines 233-245:

```rust
// What every character does with its actions: the same for all three.
let by_actions = MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH);

// Player one: the controller in port 1, and a jump buffer.
let one = commands
    .spawn((
        Cast::One,
        PlayerInput(Port::ONE),
        by_actions.buffer(BUFFER),
        FaceMovement::default(),
        Transform::from_translation(STARTS[0]),
    ))
    .id();
```

There is no `MoveIntent` in that spawn. `MoveFromAction` brings one (and an
`ActionState`), and the `MoveIntent` brings the `Character` and the `CharacterState`:
four lines make a player on foot. `.buffer(BUFFER)` is the jump buffer: a jump pressed
in the air up to a quarter of a second before landing is made on landing.

The robot shows that the components of this chapter are still there to set. It has a
`MoveIntent` of its own for its speeds, and no `PlayerInput`:

From `examples/actors/src/lib.rs`, lines 261-269:

```rust
let machine = commands
    .spawn((
        Cast::Robot,
        by_actions,
        MoveIntent::default().speeds(2.5, 5.0, 1.5),
        FaceMovement { turn_speed: 6.0 },
        Transform::from_translation(STARTS[2]),
    ))
    .id();
```

`MoveFromAction` writes `wish`, `run`, `crouch` and, when one is due, `jump`; the
speeds are left alone. It writes after the game's `Update` systems and before the
engine walks, so the walk of a frame goes by that frame's actions.

**`robot`** writes actions as a player's hands would:

From `examples/actors/src/lib.rs`, lines 357-361:

```rust
actions.set_axis(MOVE, SIDES[(frame / SIDE) as usize % 4]);
if frame % SIDE == 10 {
    actions.tap(JUMP);
    story.taps += 1;
}
```

Compare [the patrol of `motor`](#anyone-can-write-it), which writes the intent itself
with `head_for`. Both are fine. Writing actions is worth it when the same downstream
code (here `watch`, which counts presses) should not be able to tell a machine from a
player.

**`hand_over`** is the whole of "who controls this character":

From `examples/actors/src/lib.rs`, lines 336-340:

```rust
if frame == at::TAKEN {
    commands.entity(entity).remove::<PlayerInput>();
} else if frame == at::HANDED {
    commands.entity(entity).insert(PlayerInput(Port::ONE));
}
```

The character, its intent and its body are not touched. Without a `PlayerInput` nothing
fills its actions, so its intent wishes nothing and it stands.

**`tally` and `watch`** read `Jumped` and `Changed<CharacterState>` exactly as in
`motor`: what the engine reports does not depend on who wrote the intent.

**The part that plays by itself** is two
[`Recording`](../input/more.md#recorded-input-and-games-that-play-by-themselves)s, one
for each port (`scripts()`), and **`checks`** notes a result at the frame each part
ends, as in `motor`. Player one's states are compared in one go:

From `examples/actors/src/lib.rs`, lines 561-568:

```rust
t.check(
    "player one's states came from its actions, in order",
    story.states
        == [
            Idle, Walking, Running, Crouching, Idle, Rising, Falling, Idle, Rising, Falling,
            Idle, Rising, Falling, Idle, Walking, Idle,
        ],
);
```

### What it checks

16 checks in a run on a PC (`./x pc actors --test`); the program prints each with `ok` or
`FAIL`:

- the controller in port 1 walks player one, and player two has not moved
- run is held for player one alone
- crouch held on port 1 crouches it, with no system of the game's
- jump held for ten frames was just_pressed in one frame and just_released in one
- held says how long it was down: ten frames' time
- both pressed again in the air just before landing: the same presses were seen
- with a jump buffer the early press still jumped; without one it was lost
- the controller in port 2 walks player two, and player one has not moved
- with its PlayerInput removed it stands, though its stick is still pushed
- handed to port 1, it walks with player one by the one controller
- every part was checked
- the robot has no PlayerInput and walked its square by the same component
- each tap the game wrote was one just_pressed, one just_released and one jump
- a tap lasts one frame: held on release is one frame's time
- player one's states came from its actions, in order
- something was drawn

The source has 7 `.check(` calls: most results are noted during the run and reported by
one of them in a loop.

What they prove, for characters:

- The first three, the two about port 2 and port 1 walking, and "player one's states
  ..." prove that **a character walks, runs, crouches and jumps by its actions** with
  no system of the game's between the controller and the `MoveIntent`, and that each
  controller moves only its own character.
- "With a jump buffer ..." proves **the buffer**: of two identical early presses, the
  one with a buffer jumped a third time and the one without did not.
- "With its PlayerInput removed ..." and "handed to port 1 ..." prove that **who fills
  the actions can change while the character stays as it is**.
- The robot's three prove that **the game can be the one who fills them**: each tap was
  one press, one release and one jump.
- The four that speak of `just_pressed`, `just_released` and `held` are about the
  actions themselves: see [Input](../input.md).

### Ideas to change

| Change | What happens |
|---|---|
| `BUFFER` 0.25 → 0.0 | The jump player one presses a moment before landing is lost, as player two's is anyway. 2 checks fail |
| Player two: `by_actions,` → `by_actions.buffer(BUFFER),` | Its early press now jumps too. 1 check fails |
| The robot's `.speeds(2.5, 5.0, 1.5)` → `.speeds(0.5, 5.0, 1.5)` | It is still on the first side of its square when it should turn. 1 check fails |
| `SIDE` 60 → 20 | The robot walks a square a third as wide. 2 checks fail |
| The hand-over: `PlayerInput(Port::ONE)` → `PlayerInput(Port::TWO)` | The second character stays on the second controller. 1 check fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 282 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 166 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 202 |
| [Characters moved by intent](intent.md) | `MoveIntent` at `src/lib.rs` line 265; `CharacterState` at line 150; `FaceMovement` at line 242 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 231 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 297 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 162 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 163 |
| [The controller](../input.md#the-controller) | `GamepadButton` at `src/lib.rs` line 212 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 240 |
| [An action map](../input/more.md#an-action-map) | `Actions` at `src/lib.rs` line 204; `Action` at line 49; `Binding` at line 210 |
| [Input as a component: ActionState](../input/more.md#input-as-a-component-actionstate) | `ActionState` at `src/lib.rs` line 300; `PlayerInput` at line 240; `MoveFromAction` at line 234 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 96; `self_play` at line 285 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 186; `Camera3d` at line 273 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 527 |

- **Engine types:** [`Action`](../reference.md#action),
  [`ActionState`](../reference.md#actionstate), [`Actions`](../reference.md#actions),
  [`Binding`](../reference.md#binding), [`Camera3d`](../reference.md#camera3d),
  [`CharacterState`](../reference.md#characterstate),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FaceMovement`](../reference.md#facemovement),
  [`FrameStats`](../reference.md#framestats), [`Jumped`](../reference.md#jumped),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes),
  [`MoveFromAction`](../reference.md#movefromaction),
  [`MoveIntent`](../reference.md#moveintent),
  [`PlayerInput`](../reference.md#playerinput), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 16 of 16 checks. What a person still has to look at
there is written down in `console-todo/action-state.md`.

### Files

`examples/actors/src/lib.rs` is all of it. [The examples' gallery](../gallery.md) runs it
in a web page, with its code beside it.

## Related pages

- [A character that walks and jumps](../characters.md): the body, the capsule,
  crouching and the ledge guard.
- [Moves that are not a walk](moves.md): a dash, a slide, a push, momentum.
- [Characters set up in Blender](from-blender.md): the same components from custom
  properties.
- [Input](../input.md): the controller, actions and `PlayerInput`.
- [The engine's work, in order](../lifecycle/engine.md): the whole frame, and
  `Ps2Systems`.
