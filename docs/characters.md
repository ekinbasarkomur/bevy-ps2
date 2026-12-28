# A character that walks and jumps

A game on foot needs a body that behaves: it stops at walls and slides along them, goes
up stairs and slopes without a button, falls when the floor ends, lands, and jumps. Code
that does this by hand, without a physics engine, is called a **character controller**
([glossary](glossary.md#collision-and-physics)). The engine has one. It walks on the
level's collision, the triangles that say where the floors and walls are
([Collision and movement](collision.md)).

There are two ways to use it, and this chapter teaches both:

- **you call it**: a [`Character`](reference.md#character) component holds the body's
  sizes, and once a frame your system calls `character.walk(..)` with where it wants to
  go;
- **the engine calls it**: you put a [`MoveIntent`](reference.md#moveintent) on the
  entity and write into it what the character *wants* (a direction, run, jump, crouch).
  The engine walks it, tells you what it is doing, and sends a message when it jumps or
  lands. A dash, a slide or a knock-back is one more component beside it, and all of
  it can be set up on an object in Blender.

![A yellow box figure stands in front of a brown beam; grey stairs lead up to a platform behind it](images/characters/walker-standing.png)
*The `walker` example: the figure has walked into a beam at head height and stopped.
It must crouch to go on to the stairs.*

The engine decides nothing about how your character looks. The body is a few numbers
(how wide, how tall, how high a step it takes); the model, the animation and what a fall
means are yours.

**Read first:** [Collision and movement](collision.md) for what a level's
[`Collision`](reference.md#collision) is and where it comes from, and
[The controller](input.md#the-controller) for sticks and buttons.

## In this chapter

- [The character controller](#the-character-controller): a `Character`, one call a
  frame, and what the body can and cannot feel.
- [A capsule, crouching and a ledge guard](#a-capsule-crouching-and-a-ledge-guard):
  three things a `Character` does only when asked.
- [The `walker` example](#the-walker-example): a capsule that crouches under a beam,
  climbs stairs and is held at a high edge.
- [Characters moved by intent](characters/intent.md#characters-moved-by-intent): `MoveIntent`, the stick
  relative to a camera, turning to face the way it goes, a state to read and messages.
- [The `motor` example](characters/intent.md#the-motor-example): a player, a patrol and a hopper, and no
  call to `walk` anywhere in the game.
- [The `actors` example](characters/intent.md#the-actors-example): two players and a
  robot whose intents are written by the engine too, from their actions.
- [Moves that are not a walk](characters/moves.md): `MoveOverride` (a dash, a slide, a
  plunge, held still), `MovePush` (a knock-back that walls stop) and `Momentum`, with
  [the `moves` example](characters/moves.md#the-moves-example).
- [Characters set up in Blender](characters/from-blender.md): the custom properties
  that make a `Character`, a `MoveIntent` and their settings on an object.
- [Related chapters](#related-chapters).

## The character controller

**Why:** without it every game writes the same hundred lines (push out of walls, find
the floor, fall, land) and gets the edges wrong in its own way. With it the game says
"this way, at this speed" and gets back where the feet are now.

### The smallest working code

A [`Character`](reference.md#character) is a component. The entity's `Transform` is
where its **feet** are, not its middle.

From `examples/cameras/src/lib.rs`, lines 222-226:

```rust
.spawn((
    Player,
    Character::default(),
    Transform::from_translation(START),
))
```

There is no system behind it: nothing moves until the game calls `walk`, once a frame.
This is the call in `examples/scene`, where `at` is the player's `Transform`,
`character` its `Character` and `velocity` comes from the left stick:

From `examples/scene/src/lib.rs`, lines 219-234:

```rust
if let Some(collision) = scenes.collision(game.level) {
    // Walls push a ball at waist height back out, the floor carries the feet, a
    // small step is climbed, and off a ledge the player falls.
    at.translation = character.walk(
        collision,
        at.translation,
        velocity,
        false,
        time.delta_secs(),
    );
    // Past the edge of the level there is no floor: a fall ends where the walk began.
    if at.translation.y < -10.0 {
        at.translation = player.start;
        character.rising = 0.0;
    }
}
```

Line by line:

- `scenes.collision(game.level)` is the level's collision, or `None` while the level is
  not loaded. The character walks on exactly one `Collision`.
- `walk` takes the collision, where the feet **are**, the **velocity** the game wants in
  metres a second (only `x` and `z` count: up and down belong to gravity), whether a
  **jump** starts this frame (`false` here: this player cannot jump), and the frame's
  length in seconds. It returns where the feet end up, and the game writes that back.
- In one call it does four things, in this order: moves sideways and is pushed back out
  of walls (so it slides along them); starts a jump if asked and standing; falls; and
  lands on the floor under its feet.
- It also keeps two things in the component for the game to read:
  `character.grounded` (do the feet stand on a floor?) and `character.rising` (metres a
  second upwards right now; negative while falling).
- Over a hole it falls for ever. What a fall means is the game's business: here the
  player goes back to the start, and `rising = 0.0` stops the fall.

### A bigger use: a jump, and a fall

`examples/bumps` walks a yard with a kerb, a ramp and a gap to jump. Its walk passes the
jump button on, and treats a fall off the yard as "back to the middle":

From `examples/bumps/src/lib.rs`, lines 456-470:

```rust
// The stick's "up" is away from the camera, which looks along −z.
let velocity = Vec3::new(intent.walk.x, 0.0, -intent.walk.y) * SPEED;
let jumps = intent.jump && character.grounded;
at.translation = character.walk(
    &yard.collision,
    at.translation,
    velocity,
    intent.jump,
    time.delta_secs(),
);
// Fallen off the yard: back to the middle of it.
if at.translation.y < -10.0 {
    at.translation = Vec3::new(0.0, 0.5, 3.0);
    character.rising = 0.0;
}
```

`intent` here is the example's own resource, filled from the controller one system
earlier; `intent.jump` is `gamepad.just_pressed(GamepadButton::South)`: true on the one
frame ✕ goes down. A jump asked for in the air is ignored (`jumps`, which the example
keeps for its checks, says when one is really made), so there is no double jump unless
the game sets `rising` itself. Setting `character.rising` is also how a spring pad
throws a character up.

`bumps` walks by hand on purpose: its own camera and its watcher are chained after
`walk` in `Update`, so they see where the player is in the same frame. A character
moved by a `MoveIntent` is walked by the engine after `Update`
([what runs when](characters/intent.md#the-smallest-working-code)).

The velocity is the game's to make. "Up on the stick is away from the camera" is three
lines, explained in
[Walking away from the camera](camera.md#walking-away-from-the-camera); or let
[`MoveIntent`](characters/intent.md#characters-moved-by-intent) do it.

### What the body is

With the default shape the character is not a solid figure. It is three things:

```text
        o  <- a point `height` above the feet: a ceiling here stops a jump
        |
       ( )    a ball of `radius`, its middle `waist` above the feet:
        |     the only part that feels walls
        |
        .  <- a point at the feet: finds the floor, steps up and down by `step`
```

That is cheap, and enough for many games, but build levels around it:

- A wall lower than `waist − radius` (0.3 m by default) is not felt by the ball. Keep
  `step` at least that high, as the defaults do, or the character walks into a ledge it
  cannot climb.
- A beam above `waist + radius` (1.0 m by default) is not felt either: the character
  walks under it whatever its `height`. The
  [capsule](#a-capsule-crouching-and-a-ledge-guard) feels both.
- It does not see [`Collider`](reference.md#collider)s, moving platforms or other
  characters.
- It walks on one `Collision`. A level from a file cannot have triangles added to it,
  so walls a game makes in code beside such a level are a second `Collision`. After
  `walk`, push the character's waist out of that one too, as `examples/gleamway` does
  for its gate:

From `examples/gleamway/src/world.rs`, lines 652-658:

```rust
let mut feet = character.walk(collision, at.translation, velocity, jump, seconds);
// The wall and the gate are a second `Collision`, the game's own: pushed out of it
// the same way a character is pushed out of the level's walls.
if let Some(works) = run.works.and_then(|works| scenes.collision(works)) {
    let waist = works.push_out(feet + Vec3::Y * character.waist, character.radius);
    (feet.x, feet.z) = (waist.x, waist.z);
}
```

  That gives walls, not floors to stand on, and a follow camera's `walls` minds only
  the collision it was given.
- A frame longer than a twentieth of a second counts as a twentieth, so a long frame
  does not drop the character through a floor. A slope must not rise more than `step`
  in one frame's walk: at 4.5 m/s and 50 frames a second that is any slope up to 73°.

### Settings and defaults

Every field is public; set the ones you want and take the rest from
`Character::default()`.

| Field | Default | What it is |
|---|---|---|
| `radius` | 0.35 | Half its width, in metres: the ball that walls feel |
| `waist` | 0.65 | How far above the feet that ball's middle is |
| `height` | 1.7 | A ceiling this far above the feet stops a jump |
| `step` | 0.3 | A ledge this high is stepped onto, and one this far down is walked off without a hop |
| `max_slope` | 60 | Degrees from level. Steeper ground is a wall: it cannot be walked up, and a character that lands on it slides off |
| `gravity` | 20 | Metres a second lost each second |
| `jump` | 7.5 | Metres a second upwards when a jump starts: `jump² / (2 × gravity)` is how high it goes (1.4 m) |
| `rising` | 0 | Read or set: metres a second upwards right now |
| `grounded` | `false` | Read: whether the feet were on a floor after the last `walk` |

Four more fields (`shape`, `max_drop`, `crouching`, `crouch_height`) are in
[the next part](#a-capsule-crouching-and-a-ledge-guard).

### Try changing

These fields are the same for both shapes of body. They were tried in
`examples/walker/src/lib.rs` (its `Character { .. }` in `setup`, and its `walk` system; `./x pc walker --test`, 15
checks), the fifth row in `examples/motor/src/lib.rs` (`./x pc motor --test`, 16 checks).

| Change | What you see | What the checks report |
|---|---|---|
| Add `jump: 12.0,` to the `Character` | A jump goes 3.6 m up instead of 1.4 m (`jump² / (2 × gravity)`). The recording jumps once, off the platform, and lands in time | All 15 checks still pass |
| Add `gravity: 5.0,` | The character floats: the jump off the platform takes over three seconds to come down, and it is still in the air when the checks look | 2 fail: "a jump off the edge is not held back" and, because it is late, "backed into a wall, the camera comes into the head and the character is hidden" |
| In `walk`, pass `false` in place of `intent.jump` | ✕ does nothing. At the platform's edge the character stays up, held by its ledge guard | The same 2 fail |
| Add `max_slope: 20.0,` | Nothing: this level has only level floors and upright walls, and stairs are steps, not slopes | All 15 checks still pass |
| In `motor`, give the patrol a body that takes no slopes: under its `MoveIntent::default().speeds(3.0, 6.0, 1.5),` add `Character { max_slope: 10.0, ..Character::default() },` | The blue patrol walks to the foot of its ramp (17° steep) and stays there, walking on the spot: the ramp is a wall to it | 2 fail: "the patrol, by the same component, climbed its ramp, fell off the end and ran back" and "it hopped once a lap and landed from each hop and each drop" |
| In `walker`, make it a ball with a small step: `shape: CharacterShape::Capsule,` becomes `shape: CharacterShape::Ball, step: 0.2,` | It walks under the beam (a ball does), and at the stairs its feet go a hand's width *into* the first stair and stop. A 0.25 m stair is higher than its step and lower than its ball: the limit described under [What the body is](#what-the-body-is) | 6 fail, among them "up the stairs and held at the platform's far edge by the ledge guard" |

### Common mistakes

- **The character hangs in the air and never moves**: nothing calls `walk`. A
  `Character` alone has no system (the grey statue of the
  [`motor` example](characters/intent.md#the-motor-example) shows it). Call `walk` each frame, or add a
  [`MoveIntent`](characters/intent.md#characters-moved-by-intent).
- **It sinks to its waist in the floor, or floats**: the `Transform` must be where the
  feet are. Put the model under it as a child, lifted by half its height (the examples
  do: body at 0.75 m, head at 1.5 m).
- **It falls for ever and the screen is empty**: it walked off the level, or started
  below the floor. Test `feet.y` against a depth and put it back, as above.
- **It walks into a kerb and stops**: the kerb is higher than `step`. Raise `step`, or
  lower the kerb; and keep `step` at least `waist − radius`.
- **It moves faster on a faster machine**: pass the frame's real length
  (`time.delta_secs()`), not a fixed number.
- **It jumps again on every landing**: the jump was passed from `pressed`. Pass
  `just_pressed`, unless hopping while the button is held is what you want.
- **It walks through a wall the game built in code**: that wall is not in the level's
  `Collision`. See the second collision above.

### Used in

Every example in which `Character` or `CharacterShape` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bot`](ecs/the-bot.md#the-bot-example) | `Character` at `examples/bot/tests/guide.rs` line 554 | Only in the old code its guide test keeps |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Character` at `examples/bumps/src/lib.rs` line 351 | The default ball: walks a yard, climbs a kerb and a ramp, jumps a gap |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Character` at `examples/cameras/src/lib.rs` line 224 | The default ball, never jumping: something for three kinds of camera to follow |
| [`city`](city.md#the-city-example) | `Character` at `examples/city/src/kinds/player.rs` line 44; `CharacterShape` at line 45 | The player's kind: a capsule |
| [`doors`](levels/flow.md#the-doors-example) | `Character` at `examples/doors/src/lib.rs` line 201 | The one who walks through the doors |
| [`fields`](tiles/examples.md#the-fields-example) | `Character` at `examples/fields/src/lib.rs` line 71 | A runner, walked by hand across the seams of the tiles |
| [`gleamway`](examples/gleamway.md) | `Character` at `examples/gleamway/src/world.rs` line 311 | The game's player; after `walk` it is pushed out of a second `Collision`, the gate |
| [`hopper`](examples/hopper.md) | `Character` at `examples/hopper/src/lib.rs` line 135 | A small ball (`height` 1.0, `waist` 0.5) that jumps from stone to stone, walked by the engine through a `MoveIntent` |
| [`lod`](lod/examples.md#the-lod-example) | `Character` at `examples/lod/src/lib.rs` line 55 | A runner, walked by hand |
| [`motor`](characters/intent.md#the-motor-example) | `Character` at `examples/motor/src/lib.rs` line 323; `CharacterShape` at line 324 | A capsule with a ledge guard for the player, walked by the engine; a `Character` alone (the statue) that nothing moves |
| [`moves`](characters/moves.md#the-moves-example) | `Character` at `examples/moves/src/lib.rs` line 351; `CharacterShape` at line 352 | Three characters shaped as capsules |
| [`playground`](blender/playground.md#the-playground-example) | `Character` at `examples/playground/src/lib.rs` line 111 | Registered as a property; the hero's body is typed in Blender |
| [`scene`](examples/scene.md) | `Character` at `examples/scene/src/lib.rs` line 124 | A narrower ball under an animated model from Blender; no jump |
| [`streaming`](tiles/examples.md#the-streaming-example) | `Character` at `examples/streaming/src/lib.rs` line 54 | A runner, walked by hand |
| [`walker`](#the-walker-example) | `Character` at `examples/walker/src/lib.rs` line 266; `CharacterShape` at line 267 | A capsule that crouches and has a ledge guard, walked by the game's own system |

The starter that `./x new` makes moves its player the same way.

Two experiments in other examples, each put back with `git checkout examples/<name>`:

- **Try it in `hopper`:** open `examples/hopper/src/lib.rs`, in `character()` change
  `jump: JUMP,` to `jump: JUMP * 0.5,` and run `./x pc hopper --run`. Half the speed is a
  quarter of the height: the hops reach 0.35 m, and the hopper no longer gets from
  stone to stone. With `--test`, 2 of 12 checks fail: "the script jumps" and "the script
  takes gems, and a taken gem is gone".
- **Try it in `bumps`:** open `examples/bumps/src/lib.rs`, change
  `let character = Character::default();` to
  `let character = Character { step: 0.05, ..Character::default() };` and run
  `./x pc bumps --test`. The 0.25 m kerb is now higher than a step and is not climbed,
  and the walk round the yard is never finished: 6 of 19 checks fail, among them "the
  kerb was climbed and left without a hop" and "the finish trigger was reached".

### What it costs

- Console status: **passed on a console**, in `hopper`, `scene` and `bumps` (27 December 2026).
- Measured on a PC only (Apple M4, release build, `cargo test -p bevy_ps2 --release --
  --ignored --nocapture what_a_walk_costs`; a level of twelve triangles, back and forth
  over a kerb and against a high step): the ball about 0.1 µs a walk. On the console:
  expected, not measured.
- A ball's walk asks the level two or three questions in an ordinary frame: one push
  out of walls (up to four when a frame's stride is longer than the `radius`) and one
  or two floor lookups. Like `ground` and `push_out`, each looks only at the squares of
  the level's lookup grid that the character stands on, not at the whole level
  ([what collision costs](collision/costs.md)).
- Nothing is allocated. A game that has no `Character` has none of this code.

## A capsule, crouching and a ledge guard

**Why:** the ball at the waist walks under a beam it should bump its head on, and off
any edge. A `Character` has four more fields for a body that is felt from feet to head,
can duck, and refuses a deadly step. Each is off unless you set it, so a character made
as above moves exactly as before.

### The smallest working code

From `examples/walker/src/lib.rs`, lines 266-271:

```rust
let character = Character {
    shape: CharacterShape::Capsule,
    max_drop: Some(1.0),
    crouch_height: 1.0,
    ..Character::default()
};
```

| Field | Default | What it is |
|---|---|---|
| `shape` | `CharacterShape::Ball` | `Ball`: the ball at the waist, as above. `Capsule`: an upright capsule (a tube with round ends) `radius` wide from the feet to `height`, moved by sweeps |
| `max_drop` | `None` | The ledge guard: `Some(metres)` refuses a step that would drop the feet more than that, or over nothing |
| `crouching` | `false` | Set by `crouch(..)`: `crouch_height` is then how tall it is |
| `crouch_height` | 1.0 | How tall it is while crouching |
| `held_at_ledge` | `false` | Read: whether the ledge guard held the character back in the last walk |

The per-frame code gains one call, `crouch`, before `walk`:

From `examples/walker/src/lib.rs`, lines 385-396:

```rust
// ○ held: down. Let go: up, if there is room above.
let crouched = character.crouch(collision, at.translation, intent.crouch);
let speed = if crouched {
    CROUCHED
} else if intent.run {
    RUN
} else {
    WALK
};
let velocity = (away * intent.walk.y + right * intent.walk.x) * speed;
let seconds = time.delta_secs();
at.translation = character.walk(collision, at.translation, velocity, intent.jump, seconds);
```

`crouch` returns whether the character is crouching *now*, which is not always what the
button says (see below). The game picks the speed from it: the engine has no idea of
"walk speed" here, only the velocity it is given.

### The capsule

A **sweep** slides a shape along a path and says where it first touches something
([Collision and movement](collision.md) explains sweeps). The capsule moves by sweeps,
in the three stages of the Bullet physics library's character controller:

```text
  1. up by `step`           2. forward, sliding          3. down again, and a
     (a ceiling stops          along what it touches        step more to find
      it sooner)               (up to four sweeps)          the floor
        ^                        ---->                         |
        |                                                      v
```

If the raised move is blocked and the move without the step goes further (a crouched
character under a beam), it takes that one. What is different from the ball:

- it feels a low wall and a beam at head height;
- a sweep cannot pass through a thin wall, however fast the character goes;
- its round bottom rests on the edge of a ledge until its middle is well past it, so on
  an edge its feet are a little below the floor. Without a ledge guard it then slides
  off;
- the same round bottom rides up the edge of a stair or a kerb, so a capsule climbs
  ledges higher than its `step` (the table below has the run). How high exactly is
  not measured here: test the kerbs of your level;
- it costs about five times what the ball costs (below).

### Crouching

`character.crouch(collision, feet, held)` crouches while `held` is true. When it is let
go, the character stands up only if there is room: a capsule a little narrower than the
character must fit from above its steps to its full `height`
(`Collision::overlap_capsule`; `Character::room_to_stand` asks the same question for
you). Under a low roof it stays down, which is what you want: the player lets go of ○
under the beam and does not get stuck inside it.

A jump while crouched stands the character up first if there is room, and is not made
if there is not. Read `character.crouching` to choose the animation;
`current_height()` is how tall it is now. Both shapes crouch: the ball's ceiling test
then stops at `crouch_height`, the capsule is that tall.

![The figure in front of the beam, no word at the top](images/characters/walker-standing.png)
*Standing: stopped by the beam.*

![The same view with the word CROUCHED at the top of the screen](images/characters/walker-beam.png)
*○ held: crouched, and about to go under. The figure's boxes do not shrink (the example
keeps its drawing simple); the word at the top is `character.crouching`.*

### The ledge guard

With `max_drop: Some(1.0)` a walk that would put the feet over a drop deeper than one
metre, or over nothing, is refused. The engine looks at the floor under where the feet
would go, from a step above where they are (so a kerb ahead counts as floor).

A refused move is not simply thrown away. The part of it along the world's x axis, and
then the part along z (the larger first), is tried instead. So a character pushed at an
edge that runs along one of the level's axes **slides along it**. On an edge at an angle
to the axes it stops rather than slides.

A jump is never held back, nor is a character already in the air: the guard is for
walking. `character.held_at_ledge` is true after a walk the guard changed; the example
shows the word LEDGE from it.

### Try changing

All in `examples/walker/src/lib.rs`, each tried with `./x pc walker --test` (15 checks
when nothing is changed).

| Change | What you see | What the checks report |
|---|---|---|
| `shape: CharacterShape::Capsule,` becomes `shape: CharacterShape::Ball,` | The figure walks under the beam standing up: the ball at its waist does not reach it. The stairs and the ledge guard work as before | 2 fail: "standing, the capsule is stopped by the beam at head height" and "crouched under the beam, it stays down when ○ is let go" (it is already past) |
| Add `height: 1.2,` | A capsule shorter than the 1.25 m gap: it too walks under without crouching | The same 2 fail |
| `crouch_height: 1.0,` becomes `crouch_height: 1.4,` | It crouches (the word appears) but is still taller than the gap, and stays in front of the beam for the rest of the recording | 6 fail, the first "crouched under the beam, it stays down when ○ is let go" |
| In `walk`, `character.crouch(collision, at.translation, intent.crouch)` becomes `character.crouch(collision, at.translation, false)` | ○ does nothing; it stays in front of the beam | The same 6 fail |
| `max_drop: Some(1.0),` becomes `max_drop: None,` | No ledge guard: at the platform's far edge it walks on, falls 2 m and carries on along the ground (the pictures below) | 6 fail, the first "up the stairs and held at the platform's far edge by the ledge guard" |
| `max_drop: Some(1.0),` becomes `max_drop: Some(3.0),` | The same fall: a 2 m drop is allowed when the limit is 3 m | 4 fail, the first the same |
| `max_drop: Some(1.0),` becomes `max_drop: Some(0.2),` | It stops on the first stair with the word LEDGE, going *up*. A capsule rides up a stair on its round bottom, so for a moment its feet are more than 0.2 m above the floor under them, and the guard refuses the next step | 4 fail, the first the same |
| Add `step: 0.05,` (or `step: 0.05, max_slope: 20.0,`) | Nothing: it still climbs the 0.25 m stairs. A capsule's round bottom rides up an edge, so for it `step` is not a hard limit as it is for the ball (compare the last row of [the first table](#try-changing)) | All 15 checks still pass, both ways |

![The figure at the platform's edge with the word LEDGE](images/characters/walker-ledge.png)
*`max_drop: Some(1.0)`, as the example is: held at the edge.*

![The figure on the green ground, no platform under it and no word at the top](images/characters/walker-no-guard.png)
*`max_drop: None`, at the same moment: it has walked off and stands on the ground beyond.*

### Common mistakes

- **The character walks under a beam it should hit**: it is the default ball. Set
  `shape: CharacterShape::Capsule`.
- **It crouches but still cannot pass**: `crouch_height` is taller than the gap. The
  gap must be a little more than `crouch_height`.
- **It stays crouched after the button is let go**: there is no room to stand where it
  is. That is the engine keeping it out of the roof; walk it out.
- **It stops on stairs or a kerb with `held_at_ledge` true**: `max_drop` is about as
  small as one stair. Give it clearly more than the highest step of the level (the
  examples use 1.0 for stairs of 0.25 m).
- **It sticks at an edge instead of sliding**: the edge is at an angle to the world's
  x and z axes. Build such edges along the axes, or add a low kerb.
- **It jumps off the edge it was held at**: a jump is never held back. If the game must
  forbid it, do not pass `jump` while `character.held_at_ledge` is true.

### What it costs

- Console status: **passed on a console**, in `walker` (27 December 2026).
- Measured on a PC only (the same test as [above](#what-it-costs)): the capsule about
  0.5 µs a walk against the ball's 0.1 µs; the ledge guard adds one floor lookup (and,
  when it refuses, one or two more moves). On the console: expected, not measured.
- On a console, a knight walked by `MoveIntent` in an action game took 0.20 ms a frame on average
  (28 December 2026; 0.42 before the sweep down to the floor became cheaper).
- A capsule walk is three to six sweeps and up to two floor lookups.
  [`CollisionStats`](reference.md#collisionstats) counts them
  ([Collision and movement](collision.md) has the costs of a sweep).

## The `walker` example

### What it shows

A character and its camera for a game on foot. The character is a capsule that is
stopped by a beam at head height, crouches under it, climbs stairs and is held at a high
edge by its ledge guard. The camera tilts, aims over the shoulder, keeps out of walls
and hides the character when a wall brings it into the character's head; that half is
explained in
[Cameras](camera.md#tilting-aiming-over-the-shoulder-a-ball-and-a-spring).

![Grey stairs up to a platform on green ground, and the word HIDDEN at the top](images/examples/walker.png)
*`walker` a moment after the beam: the camera is still under it, inside the character's
head, so the figure is hidden and only the stairs ahead are drawn. The picture at the
top of this chapter is a second earlier.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc walker --run` |
| In a browser | `./x web walker --run` |
| On a console | `./x ps2 walker --release --run` |
| Its checks | `./x pc walker --test`, `./x web walker --test`, `./x ps2 walker --release --test` |

### Controls

| On the controller | On a PC keyboard and mouse | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or the arrow keys | Walk. Up is away from the camera |
| R1, held | E | Run |
| ✕ (Cross) | Space | Jump |
| ○ (Circle), held | V | Crouch |
| Right stick | Move the mouse | Look round, and up and down |
| L2, held | Right mouse button | Aim: the camera comes over the shoulder |

In a window on a PC and in a browser the character is yours from the start, and no
checks run. F1 (or "Play by itself" on the web page) starts the recording from the
beginning. In a test and on a console a recorded controller plays the first 690 frames,
then the checks run, and after that the character is yours.

### Its assets

None: everything is made in code. The level is the constant `BLOCKS` (the ground, the
beam, the platform) and eight stairs made by `boxes()`; the figure is two boxes.

### A tour of the source

One file, `examples/walker/src/lib.rs`, in reading order.

**The `App`.** `setup` runs once. Six systems run each frame in a fixed order
(`.chain()`): read the controller, walk, then the camera's aim, hiding and the text.
`checks` is in `First`, the earliest schedule of a frame, so it looks at what the frame
before left behind. `Clock::Frame` makes every frame count as one television frame, so
a run is the same on every machine ([Display](display.md)).

From `examples/walker/src/lib.rs`, lines 180-199:

```rust
fn main() {
    println!("walker");
    App::new()
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (start_script, control, walk, aim, hide, hud).chain(),
        )
        .add_systems(First, checks)
        .run();
}
```

**The level.** Each box is drawn as a mesh and also turned into twelve triangles
(`block`). All the triangles together become one `Collision`, handed to `Scenes` so
that the camera can be told about it too.

From `examples/walker/src/lib.rs`, lines 251-261:

```rust
let mut triangles = Vec::new();
for (low, high, color) in boxes() {
    triangles.extend(block(low, high));
    let mesh = meshes.add(Mesh::cuboid(high - low));
    commands.spawn((
        Mesh3d::new(mesh, color),
        Transform::from_translation((low + high) * 0.5),
    ));
}
let level = scenes.add_collision(Collision::from_triangles(triangles));
commands.insert_resource(Level(level));
```

The numbers that matter to the character: the beam's underside is 1.25 m up (lower than
the 1.7 m figure, higher than its 1.0 m crouch); each stair is 0.25 m high (under the
0.3 m `step`); the platform is 2 m up (deeper than the 1 m `max_drop`).

**The character** is the `Character` quoted under
[The smallest working code](#the-smallest-working-code-1). Its body and head are
children of the entity, so they follow its `Transform` and are hidden with it.

**`control`** copies the controller into a resource, `Intent`, each frame. The d-pad
stands in for a stick that rests near the middle.

From `examples/walker/src/lib.rs`, lines 352-359:

```rust
let mut stick = gamepad.left_stick();
if stick.length_squared() < 0.04 {
    stick = gamepad.dpad();
}
intent.walk = stick.clamp_length_max(1.0);
intent.run = gamepad.pressed(GamepadButton::RightTrigger);
intent.jump = gamepad.just_pressed(GamepadButton::South);
intent.crouch = gamepad.pressed(GamepadButton::East);
```

**`walk`** is the heart. It takes "away from the camera" from the camera's `Transform`,
then crouches and walks (the code quoted [above](#the-smallest-working-code-1)), then
turns the figure to face the way it goes:

From `examples/walker/src/lib.rs`, lines 397-401:

```rust
// Face the way it walks.
if velocity.length_squared() > 0.01 {
    let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize());
    at.rotation = at.rotation.slerp(facing, (10.0 * seconds).min(1.0));
}
```

All of `control` and `walk` is what [`MoveIntent`](characters/intent.md#characters-moved-by-intent) does
for you. This example walks by hand on purpose, so that each call and what goes into it
is in sight; the [`motor` example](characters/intent.md#the-motor-example) is the same
kind of level with those two systems taken out, and
[`actors`](characters/intent.md#the-actors-example) takes the reading of the controller
out as well.

**`aim`, `hide` and `hud`** set the camera's `aim` from L2, put
[`Hidden`](reference.md#hidden) on the character while the camera is nearer than 0.8 m
to its head, and write the words CROUCHED, LEDGE, AIM and HIDDEN.

**The part that plays by itself.** `script()` is a
[`Recording`](input/more.md#recorded-input-and-games-that-play-by-themselves): a list of
"hold this for so many frames". The comments give the frame each line starts on.

From `examples/walker/src/lib.rs`, lines 126-133:

```rust
Recording::new()
    .wait(20) // 0: stands
    .stick(0.0, 1.0, 60) // 20: into the beam, standing
    .state(up, Vec2::ZERO, &[East], 25) // 80: crouched, under it
    .wait(10) // 105: ○ let go under the beam
    .stick(0.0, 1.0, 40) // 115: out the other side
    .stick(0.0, 1.0, 200) // 155: up the stairs, to the far edge
    .stick(0.7, 0.7, 40) // 355: at the edge, along it
```

**`checks`** looks at the character at the frame each part ends (the constants of
`mod at`) and notes one result. For example, at frame 355:

From `examples/walker/src/lib.rs`, lines 534-541:

```rust
at::EDGE => note(
    "up the stairs and held at the platform's far edge by the ledge guard",
    character.grounded
        && character.held_at_ledge
        && (feet.y - 2.0).abs() < 0.01
        && feet.z >= -8.0
        && feet.z < -7.5,
),
```

At frame 690 it reports them all, with three more that hold for the whole run.

### What it checks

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

What they prove:

- "Standing, the capsule is stopped ..." proves **the capsule** feels the beam: the feet
  stop a radius short of it. A ball would be past it.
- The two "crouched ..." and "past the beam ..." checks prove **crouching**: it fits
  under at 1.0 m, stays down with the button let go while the beam is overhead, and
  stands up by itself once there is room.
- "Up the stairs and held ..." and "pushed along the edge ..." prove **stepping** (eight
  stairs with no jump) and **the ledge guard** (held at 2 m, then sliding along the
  edge). "A jump off the edge is not held back" proves the guard leaves jumps alone.
- The first check and the five about the camera belong to
  [Cameras](camera.md#tilting-aiming-over-the-shoulder-a-ball-and-a-spring) and to
  [hiding](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it).
- "Every part was checked" proves that all twelve frames above were reached, and
  "something was drawn" that the picture is not empty.

### Ideas to change

The table under [Try changing](#try-changing-1) has the edits to the character. A few
more, in the same file:

| Change | What happens |
|---|---|
| `const CROUCHED: f32 = 2.5;` becomes `0.5` | Crouched, it creeps: the recording lets go of ○ before it is under the beam, but it stays down (it is against the beam) and is still under it when the stairs should be climbed. 6 fail, the first "crouched under the beam, it stays down when ○ is let go" |
| `const STEPS: usize = 8;` becomes `4` | The stairs end 1 m up, with a gap before the platform. The ledge guard holds the character at the top stair (the drop is a hair over `max_drop`); the recording's jump then takes it up onto the platform, 1 m higher. 4 fail, the first "up the stairs and held at the platform's far edge by the ledge guard" |
| `const RUN: f32 = 6.5;` becomes `12.0` | Nothing in a test: the recording never holds R1, and `walk` takes `RUN` only while it is held. With the controller in your hand, E or R1 is a sprint. All 15 pass (from the code of `walk` and `script`, not from a run) |
| `const CHECK_FRAME: u32 = 690;` becomes `600` | The report comes before the last two parts (backing into the wall, walking away). 13 checks are printed and 1 fails: "every part was checked", which wants twelve results and has ten (from the code of `checks`, not from a run) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 318 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 188 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 243; `SceneId` at line 147 |
| [A camera that follows](camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 288 |
| [The character controller](#the-character-controller) | `Character` at `src/lib.rs` line 266; `CharacterShape` at line 267 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 260; `.collision` at line 376 |
| [The nearest surface, and overlaps](collision/sweeps.md#the-nearest-surface-and-overlaps) | `.overlap_ball` at `src/lib.rs` line 485 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 329 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 184 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 185 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 347; `GamepadButton` at line 357 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 290 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 123; `self_play` at line 321 |
| [Commands, and when changes apply](lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 519 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 256; `Camera3d` at line 299 |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` at `src/lib.rs` line 313 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 576 |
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

### Console status

Passed on a console on 27 December 2026: 15 of 15 checks.

### Files

`examples/walker/src/lib.rs` is all of it. [The examples' gallery](gallery.md) runs it
in a web page, with its code beside it.

## Related chapters

- [Collision and movement](collision.md): the level's collision that a character walks
  on, rays, sweeps and overlaps, colliders and triggers.
- [Cameras](camera.md): the follow camera behind the character, and
  [walking away from it](camera.md#walking-away-from-the-camera) by hand.
- [Ledges, grabbing and climbing](climbing.md): what a character can do with a wall
  instead of stopping at it.
- [Moves that are not a walk](characters/moves.md) and
  [Characters set up in Blender](characters/from-blender.md): the two other pages of
  this chapter.
- [The controller](input.md): sticks, buttons, and the fixed keys of a PC.
- [Animation](animation.md): clips to play when the `CharacterState` changes.
- [Levels](levels.md): spawn points, where a character starts.
- [Reference](reference.md#character): every field of `Character`, `MoveIntent` and
  the rest.
