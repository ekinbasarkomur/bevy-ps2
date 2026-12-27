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
   So a camera follows this frame's step, not last frame's.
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
it is `Walking` still. `state.airborne()` and `state.grounded()` ask for either half.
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
the frame after.

The three messages are made known to Bevy when the first `MoveIntent` is added (so a
game without one has no code for them). If a system that reads one can run before any
`MoveIntent` exists (the character arrives later, with a level), add the message in the
game too: `app.add_message::<Landed>()`. Bevy will not run a system whose message is
unknown.

## The call, or the component?

Both stay, and one game can use both.

| Use `MoveIntent` when | Call `Character::walk` yourself when |
|---|---|
| it walks as characters do: a player, guards, a crowd | the move is not a walk on a stick: knocked back, on rails, carried by a platform, replayed from a recording of places |
| animations and sounds should hang off a state and messages | you need the result in the same system, this frame (the engine's move is after `Update`) |
| behaviour should come from data (a property in Blender) | the character walks on something that is not a level known to `Scenes`, or on two collisions in turn |
| | a test wants one walk with nothing else round it |

To take over for a while (a cutscene, a knock-back), remove the `MoveIntent` and move
the `Transform` or call `walk` yourself; insert it again to hand back. Setting
`character.rising` (a spring pad) works with either.

**From Blender: not yet.** When custom properties map onto components, a `Character`
property on an empty is planned to make an entity with a `Character` and a
`MoveIntent`, with `Radius`, `Height`, `Step`, `Jump`, `WalkSpeed`, `RunSpeed`,
`CrouchSpeed` and `FaceMovement` for the numbers. None of that is read today. Until
then, spawn them in code at a [spawn point](../levels.md).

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
- **A sound for landing plays a frame late**: messages are read the frame after. If it
  must be the same frame, call `walk` yourself and compare `grounded` before and after.

## Used in

Every example in which `MoveIntent`, `CharacterState`, `MoveRelativeTo`, `FaceMovement`,
`WalkOn` or `collision_for` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`motor`](#the-motor-example) | `MoveIntent` at `examples/motor/src/lib.rs` line 321; `CharacterState` at line 182; `MoveRelativeTo` at line 350; `FaceMovement` at line 322 | Three characters moved by it: the controller, a list of places, a jump every frame |

## What it costs

- Console status: **built for the console, not run on one yet**.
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

Built for the console, not run on one yet. What to look at when it is run is written
down in `console-todo/motor.md`.

### Files

`examples/motor/src/lib.rs` is all of it. [The examples' gallery](../gallery.md) runs it
in a web page, with its code beside it.
