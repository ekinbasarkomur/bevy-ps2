# A character that walks and jumps

The character controller: a capsule that walks on the level's collision, climbs steps,
slides along walls and jumps; moved by a call, or by itself from an intent component.
This chapter has the guide, the features in short and the examples.

## The character controller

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
| `shape` | `CharacterShape::Ball` | `Ball`: the ball at the waist, as above. `Capsule`: an upright capsule `radius` wide from the feet to `height`, moved by [sweeps](collision.md#2b-sweeps-things-that-move) |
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
([`overlap_capsule`](collision.md#2c-the-nearest-surface-and-overlaps)). Under a low roof it stays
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
([Costs and limits](collision.md#6-costs-and-limits)).

### Moving by intent (components)

The block above (read the stick, turn it by the camera, choose a speed, crouch, walk,
face the way it goes) is the same in every game on foot. With a
[`MoveIntent`](reference.md#moveintent) on the entity the engine does it: the game
only says what the character *wants*, and nothing in the game calls `walk`.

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
`Running`, `Crouching`, `Rising` or `Falling`. It is written only when it is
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
| it walks as characters do: a player, guards, a crowd | the move is not a walk on a stick: knocked back, on rails, carried by a platform, replayed from a recording of places |
| animations and sounds should hang off a state and messages | you need the result in the same system, this frame (the job runs after `Update`) |
| behaviour should come from data (a property in Blender) | the character walks on something that is not a level known to `Scenes`, or on two collisions in turn |
| | a test wants one walk with nothing else round it |

To take over for a while (a cutscene, a knock-back), remove the `MoveIntent` and move
the `Transform` or call `walk` yourself; insert it again to hand back. Setting
`character.rising` (a spring pad) works with either.

It costs what the walks cost ([below](#a-capsule-crouching-and-a-ledge-guard)) and a
few comparisons each; nothing is allocated per frame. A game with no `MoveIntent` has
none of it: `quads`, `rally` and `hello` are the same size as before. The entity must
not have a parent that is moved or turned (its `Transform` is taken as its place in
the world), and characters still do not see each other or `Collider`s.

`examples/motor` is three characters moved this way: a player by the controller, a
patrol and a hopper by a few lines each. **Not run on a console yet.**

**From Blender (not yet).** When custom properties map onto components (`app.property`,
on its way), a `Character` property on an empty will make an entity with a `Character`
and a `MoveIntent`; `Radius`, `Height`, `Step` and `Jump` will set the character's
numbers, `WalkSpeed`, `RunSpeed` and `CrouchSpeed` the intent's, and `FaceMovement`
(a number: radians a second) its turning. Until then, spawn them in code at a
[spawn point](levels.md).

## The features of this chapter, one by one

### The character controller

#### What it is

`Character` is a component that walks an entity over a level's collision. Each frame
the game says where it wants to go and whether it jumps; the character slides along
walls, steps onto kerbs, falls and lands. It can be a ball at the waist or a capsule
from feet to head, can crouch, and can refuse to walk off a high edge.

#### Turn it on

Spawn a [`Character`](reference.md#character) on an entity whose `Transform` is
where its feet are, and call `walk` once a frame. There is no system: the game makes
the call. (To have the engine make it, see [Characters moved by intent](#characters-moved-by-intent).)

#### Smallest example

```rust
commands.spawn((Player, Character::default(), Transform::from_translation(start)));

// Each frame, with the level's collision:
let velocity = Vec3::new(stick.x, 0.0, -stick.y) * 4.5; // metres a second
let jump = gamepad.just_pressed(GamepadButton::South);
at.translation = character.walk(collision, at.translation, velocity, jump, time.delta_secs());
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `radius` | 0.35 | Half its width |
| `waist` | 0.65 | How far above the feet the ball's middle is |
| `height` | 1.7 | A ceiling this far above the feet stops a jump |
| `step` | 0.3 | A ledge this high is stepped onto |
| `max_slope` | 60 | Degrees from level; steeper ground is a wall |
| `gravity` | 20 | Metres a second lost each second |
| `jump` | 7.5 | Metres a second upwards when a jump starts |
| `shape` | `CharacterShape::Ball` | `Capsule`: an upright capsule moved by sweeps |
| `max_drop` | `None` | The ledge guard: `Some(metres)` refuses a deeper drop |
| `crouch_height` | 1.0 | How tall it is while crouching; `crouch(collision, feet, held)` crouches |
| `grounded`, `rising`, `crouching`, `held_at_ledge` | | Read them: what the last walk left |

#### Blender properties

None: this is set in code.

A `Character` property is planned and not read yet; spawn the component at a
[spawn point](levels.md#spawn-points-1).

#### Example program

- [`bumps`](collision.md#the-bumps-example): walks, climbs a kerb and a ramp, jumps a gap.
- [`walker`](#the-walker-example): a capsule that crouches under a beam, climbs
  stairs and is held at a high ledge.
- [`hopper`](examples/hopper.md): jumping across a pond.

#### Used in

Every example in which `Character`, `CharacterShape` or `.walk` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](collision.md#the-bumps-example) | `Character` at `examples/bumps/src/lib.rs` line 317; `.walk` at line 392 |  |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Character` at `examples/cameras/src/lib.rs` line 211; `.walk` at line 393 |  |
| [`forage`](examples/forage.md) | `.walk` at `examples/forage/src/lib.rs` line 317 |  |
| [`gleamway`](examples/gleamway.md) | `Character` at `examples/gleamway/src/world.rs` line 290; `.walk` at line 636 |  |
| [`hopper`](examples/hopper.md) | `Character` at `examples/hopper/src/lib.rs` line 93; `.walk` at line 235 |  |
| [`motor`](#the-motor-example) | `Character` at `examples/motor/src/lib.rs` line 323; `CharacterShape` at line 324 |  |
| [`scene`](examples/scene.md) | `Character` at `examples/scene/src/lib.rs` line 124; `.walk` at line 222 |  |
| [`tiles`](examples/tiles.md) | `.walk` at `examples/tiles/src/lib.rs` line 589 |  |
| [`walker`](#the-walker-example) | `Character` at `examples/walker/src/lib.rs` line 260; `CharacterShape` at line 261; `.walk` at line 350 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. (`hopper` and `scene`
  ran on a console before they moved to `Character`, not since.)
- Measured on a PC only: the ball about 0.1 µs a walk, the capsule about 0.5 µs.
- It does not see `Collider`s, moving platforms or other characters.
- It walks on one `Collision`.
- The ball does not feel a wall lower than `waist − radius` or a beam above
  `waist + radius`; the capsule does.
- Over a hole it falls for ever: what a fall means is the game's business.
- A frame longer than a twentieth of a second counts as a twentieth.

#### Guide and reference

- Guide: [Collision: 5. The character controller](#the-character-controller),
  [A capsule, crouching and a ledge guard](#a-capsule-crouching-and-a-ledge-guard)
- Reference: [`Character`](reference.md#character),
  [`CharacterShape`](reference.md#charactershape)
- Related features: [Characters moved by intent](#characters-moved-by-intent),
  [Level collision from Blender](collision.md#level-collision-from-blender), [Sweeps: things that move](collision.md#sweeps-things-that-move),
  [A camera that follows](camera.md#a-camera-that-follows)

### Characters moved by intent

#### What it is

With a `MoveIntent` on an entity the game only says what the character wants: a
direction, run, jump, crouch. The engine crouches and walks it on the level's
collision, writes a `CharacterState` to read, and sends messages for jumps, landings
and a ledge. A player, a guard or a sheep is the same component, written by a
controller or by the game's own logic.

#### Turn it on

Spawn a [`MoveIntent`](reference.md#moveintent). It brings a `Character`, a
`CharacterState` and a `Transform` unless the entity has them. The job is enlisted
when the first one appears: a game without a `MoveIntent` has none of this code.

#### Smallest example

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

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `wish` | zero | Where it wants to go, as a stick says it; length 1 is full speed |
| `run`, `jump`, `crouch` | `false` | `jump` is taken by the engine: `false` again after the move |
| `walk_speed`, `run_speed`, `crouch_speed` | 4.0, 6.5, 2.5 | Metres a second at full stick |
| `go(direction)`, `head_for(from, to)`, `stop()` | | For characters the game's logic moves |
| [`MoveRelativeTo(camera)`](reference.md#moverelativeto) | forwards is −z | "Forwards" is away from that camera |
| [`FaceMovement { turn_speed }`](reference.md#facemovement) | 10 | Turns the entity to where it goes, radians a second |
| [`WalkOn(level)`](reference.md#walkon) | the level in play | Which level, when several are loaded |
| [`CharacterState`](reference.md#characterstate) | `Idle` | `Idle`, `Walking`, `Running`, `Crouching`, `Rising`, `Falling`; read with `Changed` |

#### Blender properties

None: this is set in code.

#### Example program

- [`motor`](#the-motor-example): a player moved from the controller, a patrol and a
  hopper moved by a few lines each; states and messages counted.

#### Used in

Every example in which `MoveIntent`, `CharacterState`, `collision_for` or `Character` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](collision.md#the-bumps-example) | `Character` at `examples/bumps/src/lib.rs` line 317 |  |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Character` at `examples/cameras/src/lib.rs` line 211 |  |
| [`gleamway`](examples/gleamway.md) | `Character` at `examples/gleamway/src/world.rs` line 290 |  |
| [`hopper`](examples/hopper.md) | `Character` at `examples/hopper/src/lib.rs` line 93 |  |
| [`motor`](#the-motor-example) | `MoveIntent` at `examples/motor/src/lib.rs` line 321; `CharacterState` at line 182; `Character` at line 323 |  |
| [`scene`](examples/scene.md) | `Character` at `examples/scene/src/lib.rs` line 124 |  |
| [`walker`](#the-walker-example) | `Character` at `examples/walker/src/lib.rs` line 260 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- It costs what the walks cost and a few comparisons each; nothing is allocated per
  frame.
- The move happens after `Update`: messages ([`Jumped`](reference.md#jumped),
  [`Landed`](reference.md#landed), [`HeldAtLedge`](reference.md#heldatledge)) are
  read the frame after.
- A system that reads a message before any `MoveIntent` exists needs
  `app.add_message::<Landed>()` in the game.
- The entity must not have a parent that is moved or turned.
- Characters do not see each other or `Collider`s.
- Not yet: a `Character` property in Blender. It is planned and not read today.
- With two levels loaded and no `WalkOn`, the character stays where it is.

#### Guide and reference

- Guide: [Collision: Moving by intent](#moving-by-intent-components)
- Reference: [`MoveIntent`](reference.md#moveintent),
  [`CharacterState`](reference.md#characterstate),
  [`collision_for`](reference.md#collision_for), [`Character`](reference.md#character)
- Related features: [The character controller](#the-character-controller-1),
  [A camera that follows](camera.md#a-camera-that-follows), [Animations from Blender](animation.md#animations-from-blender)

## The examples of this chapter

### The `walker` example

#### What it shows

A character and its camera for a game on foot: a capsule that crouches under a beam,
climbs stairs and is held at a high ledge; a camera that tilts, aims over the shoulder,
keeps out of walls and hides the character when a wall brings it into its head.

#### Picture

![The example walker on screen](images/examples/walker.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc walker --run` |
| In a browser | `./x web walker --run` |
| On a console | `./x ps2 walker --release --run` |
| Its checks | `./x pc walker --test`, `./x web walker --test`, `./x ps2 walker --release --test` |

#### Controls

Left stick or d-pad: walk. R1 held: run. Right stick: look round and up and down. Cross:
jump. Circle held: crouch. L2 held: aim. In a test and on a console a recording plays the
first seconds.

#### What it checks

15 checks in a run on a PC (`./x pc walker --test`); the program prints each with `ok` or
`FAIL`:

- a hidden box and what is under it are not drawn; shown, they are
- standing, the capsule is stopped by the beam at head height
- crouched under the beam, it stays down when ○ is let go
- past the beam it stands up
- up the stairs and held at the platform's far edge by the ledge guard
- pushed along the edge, it slides along it and stays up
- the right stick up tilts the camera down
- and down tilts it back
- L2 held brings the camera close, over the shoulder
- a jump off the edge is not held back
- backed into a wall, the camera comes into the head and the character is hidden
- walking away, the camera eases back out and the character is shown
- every part was checked
- the camera's ball was never in a wall
- something was drawn

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 312 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 237; `SceneId` at line 141 |
| [Aim assist](aim.md#aim-assist-1) | `FollowCamera` at `src/lib.rs` line 282 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 182 |
| [A camera that follows](camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 282 |
| [The character controller](#the-character-controller-1) | `Character` at `src/lib.rs` line 260; `CharacterShape` at line 261; `.walk` at line 350 |
| [Characters moved by intent](#characters-moved-by-intent) | `Character` at `src/lib.rs` line 260 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 254 |
| [Sweeps: things that move](collision.md#sweeps-things-that-move) | `.overlap_ball` at `src/lib.rs` line 479 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 323 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 178 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 179 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 341; `GamepadButton` at line 351 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 284 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 117; `self_play` at line 315 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 250; `Camera3d` at line 293 |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` at `src/lib.rs` line 307 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 570 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`Character`](reference.md#character),
  [`CharacterShape`](reference.md#charactershape),
  [`ClearColor`](reference.md#clearcolor), [`Clock`](reference.md#clock),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`Controllers`](reference.md#controllers), [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FollowCamera`](reference.md#followcamera),
  [`FrameStats`](reference.md#framestats), [`Hidden`](reference.md#hidden),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Port`](reference.md#port),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Recording`](reference.md#recording),
  [`SceneId`](reference.md#sceneid), [`Scenes`](reference.md#scenes),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/walker/src/lib.rs`.

#### See also

- Guide: [A capsule, crouching and a ledge
  guard](#a-capsule-crouching-and-a-ledge-guard), [Keeping it out of
  walls](camera.md#the-right-stick-and-keeping-out-of-walls)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `motor` example

#### What it shows

Movement by components: a player and a scripted walker are both moved only by
`MoveIntent`. They walk, run, jump and land (with messages counted), crouch under a beam,
turn to face the way they go, and the stick is read relative to the camera.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc motor --run` |
| In a browser | `./x web motor --run` |
| On a console | `./x ps2 motor --release --run` |
| Its checks | `./x pc motor --test`, `./x web motor --test`, `./x ps2 motor --release --test` |

#### Controls

Left stick or d-pad: walk. R1 held: run. Right stick: swing the camera. Cross: jump.
Circle held: crouch. In a test and on a console a recording plays the first seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 386 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 292 |
| [Aim assist](aim.md#aim-assist-1) | `FollowCamera` at `src/lib.rs` line 334 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 203 |
| [A camera that follows](camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 334 |
| [The character controller](#the-character-controller-1) | `Character` at `src/lib.rs` line 323; `CharacterShape` at line 324 |
| [Characters moved by intent](#characters-moved-by-intent) | `MoveIntent` at `src/lib.rs` line 321; `CharacterState` at line 182; `Character` at line 323 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 314 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 398 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 199 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 200 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 436; `GamepadButton` at line 449 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 336 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 119; `self_play` at line 389 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 276; `Camera3d` at line 341 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 658 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`Character`](reference.md#character),
  [`CharacterShape`](reference.md#charactershape),
  [`CharacterState`](reference.md#characterstate),
  [`ClearColor`](reference.md#clearcolor), [`Clock`](reference.md#clock),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`Controllers`](reference.md#controllers), [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FaceMovement`](reference.md#facemovement),
  [`FollowCamera`](reference.md#followcamera),
  [`FrameStats`](reference.md#framestats),
  [`HeldAtLedge`](reference.md#heldatledge), [`Jumped`](reference.md#jumped),
  [`Landed`](reference.md#landed), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`MoveIntent`](reference.md#moveintent),
  [`MoveRelativeTo`](reference.md#moverelativeto), [`Port`](reference.md#port),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Recording`](reference.md#recording),
  [`Scenes`](reference.md#scenes), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/motor/src/lib.rs`.

#### See also

- Guide: [Moving by intent](#moving-by-intent-components)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
