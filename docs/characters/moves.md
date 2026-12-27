# Moves that are not a walk

A [`MoveIntent`](intent.md#characters-moved-by-intent) says where a character *wants* to
go, and the engine walks it there at its walking or running speed. A game needs more
than that: a roll that covers two metres whatever the stick says, a slide that runs out,
an attack that steps forward and then stands, a dive at the ground, a blow that throws
the character back. For each of these the game has a **velocity** in mind (so many
metres a second, in some direction), and the engine should walk the character by it on
the same collision, with the same walls and steps.

Three components do that. Each sits beside the `MoveIntent`, and brings one with it if
the entity has none:

| Component | What it does to the frame's move | Who ends it |
|---|---|---|
| [`MoveOverride`](#a-velocity-in-place-of-the-wish-moveoverride) | **Replaces** the wish with a velocity of the game's | The engine removes it when it is over (a time, a standstill, a landing), or the game does |
| [`MovePush`](#a-velocity-on-top-movepush) | **Adds** a velocity to whatever moves the character | The game: it writes the number, the engine never changes it |
| [`Momentum`](#speed-that-builds-up-and-runs-out-momentum) | Makes the wish **gain and lose speed at a rate** | Nobody: it stays |

![Six box figures on a green field seen from above: a yellow one crouched under a brown beam, a grey one, two blue ones, a red one, and a green one against a wall with a crate sunk into that wall](../images/examples/moves.png)
*The `moves` example, a little under two seconds in. The yellow player slides under the
beam, crouched. On the left the green figure was pushed against its wall and stopped;
the crate beside it, pushed the same way, went into the wall.*

**Read first:** [Characters moved by intent](intent.md#characters-moved-by-intent). No
system on this page calls `Character::walk`.

On this page:

- [A velocity in place of the wish: `MoveOverride`](#a-velocity-in-place-of-the-wish-moveoverride):
  a dash, a slide, a plunge, a moment held still.
- [A velocity on top: `MovePush`](#a-velocity-on-top-movepush): a knock-back that walls
  stop, a conveyor belt, wind.
- [Speed that builds up and runs out: `Momentum`](#speed-that-builds-up-and-runs-out-momentum).
- [The `moves` example](#the-moves-example): all three, with 25 checks.

## A velocity in place of the wish: `MoveOverride`

**Why:** during a dash the stick must not count, yet the walls must. Taking the
character away from the engine for a fifth of a second (remove the `MoveIntent`, call
`walk` yourself, put it back) is a lot of code for one move. A `MoveOverride` leaves
everything where it is and only changes what the character is walked *by*.

### The smallest working code

One `insert` where the button is read. This is the player of `examples/moves`:

From `examples/moves/src/lib.rs`, lines 550-571:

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

- **`front`** is the way the figure faces. An override's velocity is in the world's
  directions (x, y, z), not "forwards": the game turns it.
- **`MoveOverride::timed(velocity, seconds)`** moves the character at `velocity` for
  `seconds`. At 12 metres a second for a fifth of a second it covers 2.4 metres, the
  stick held or not. Then the engine removes the component, and the character is walked
  by its wish again in the very next frame.
- **`MoveOverride::slowing(velocity, rate)`** starts at `velocity` and loses `rate`
  metres a second each second. It is over when it stands. From 10 with a slowing of 10
  it lasts a second and carries 5 metres (`speed² ÷ (2 × rate)`).
- **`MoveOverride::down(speed)`** takes up and down too: straight down at `speed`,
  whatever gravity says, until the feet are on a floor. The
  [`Landed`](intent.md#moments-messages) message that follows carries the plunge's
  speed, so a hard landing can be told from a soft one.
- **`Doing`** is the game's own enum. The engine does not know a roll from a lunge; it
  only knows that the game is moving the character. The game keeps what the move *is*,
  and sees that it is over when the component is gone:

From `examples/moves/src/lib.rs`, lines 546-549:

```rust
// A move is over when the engine has taken its override away.
if !overridden && *doing != Doing::Free {
    *doing = Doing::Free;
}
```

  (`overridden` is `Has<MoveOverride>` in the system's query.)
- **`intent.crouch`** still counts during an override. That is all a slide under a beam
  needs: the capsule is low while it slides, and stands up afterwards where there is
  room.

What runs when: `commands.insert` acts when the system ends. After `Update` the engine
walks the character by the override (the same job that walks every `MoveIntent`, see
[what runs when](intent.md#the-smallest-working-code)), counts its time down, and
removes it when it is over. So the game sees the move begin and end one `Update` later.

### Two moves in a row, and holding still

The lunger of the example attacks in two parts: a short dash, then a recovery in which
it stands. Its system gives the second override when the engine has removed the first:

From `examples/moves/src/lib.rs`, lines 634-651:

```rust
match *attack {
    Attack::Ready if attack_now => {
        let front = at.rotation * Vec3::NEG_Z;
        commands
            .entity(entity)
            .insert(MoveOverride::timed(front * LUNGE_SPEED, LUNGE_SECONDS));
        *attack = Attack::Lunging;
    }
    // The lunge is over: the engine removed it. Now the recovery.
    Attack::Lunging if !overridden => {
        commands
            .entity(entity)
            .insert(MoveOverride::hold(RECOVER_SECONDS));
        *attack = Attack::Recovering;
    }
    Attack::Recovering if !overridden => *attack = Attack::Ready,
    _ => {}
}
```

- **`MoveOverride::hold(seconds)`** is no velocity at all: the character stays where it
  is, though its intent goes on wishing. The lunger never stops pressing forwards; it
  stands for its 0.3 seconds all the same, and walks on in the frame after.
- **`MoveOverride::new(velocity)`** (not in the example) lasts until the game removes
  it: a conveyor that owns the character, a scripted walk in a cutscene.
- Inserting an override while one is there replaces it.

### Settings and defaults

How to make one:

| Call | What it is | When it is over |
|---|---|---|
| `MoveOverride::timed(velocity, seconds)` | A dash, a roll, a lunge: `speed × seconds` metres if nothing is in the way | After `seconds` |
| `MoveOverride::slowing(velocity, rate)` | A slide: about `speed² ÷ (2 × rate)` metres | When its speed has come to nothing |
| `MoveOverride::down(speed)` | A plunge | When the feet are on a floor (on the ground already: at once) |
| `MoveOverride::hold(seconds)` | Held still; gravity still pulls | After `seconds` |
| `MoveOverride::new(velocity)` | This velocity | Never: the game removes it |

Each can be shaped further: `.for_seconds(s)`, `.vertical()`, `.until_landed()` and
`.keep_facing()` set the fields below. The fields are public, so a system may also steer
a dash by writing `velocity` while it runs.

| Field | From `new` | What it is |
|---|---|---|
| `velocity` | as given | Metres a second, in the world's directions. `x` and `z` move it along the ground; `y` counts only with `vertical` on |
| `vertical` | `false` | On: up and down are the override's. The character rises at `velocity.y` (falls if that is negative; neither at 0) and gravity does not pull. Off: gravity as always |
| `seconds` | `f32::INFINITY` | The seconds it still lasts, counted down by the engine |
| `slowing` | 0 | Metres a second its speed along the ground loses each second; 0 keeps the speed |
| `until_landed` | `false` | Over when the feet are on a floor |
| `turn` | `true` | Whether a [`FaceMovement`](intent.md#relative-to-the-camera-and-facing) turns the character the way the override moves it. Off: it keeps its facing, as something thrown back does |

What the engine does with the rest while an override is there:

| | During a `MoveOverride` |
|---|---|
| `intent.wish`, `intent.run` | Not used for the move |
| `intent.jump` | Taken (false again after the frame) and **not made**: a press during a dash does not jump when the dash ends |
| `intent.crouch` | Obeyed |
| Walls, steps, slopes, the ledge guard | As always: it is the same `Character::walk` |
| Gravity | As always, unless the override is `vertical` |
| `FaceMovement` | Turns the character the way the override moves it, unless `turn` is off |
| [`CharacterState`](intent.md#what-it-is-doing-a-state-to-read) | `Driven` on the ground; `Rising` or `Falling` in the air |

**`Driven` is a state that tells the truth.** Without it, a character dashing with the
stick at rest would be `Idle` at 12 metres a second, and a table of animations keyed on
the state would play the wrong one. `Driven` means: on the ground, and moved by a
`MoveOverride`. It is the state for exactly as long as the component is on the entity,
so `Changed<CharacterState>` sees a move begin and end. In the frame the engine removes
the override the state is already the wish's again. A game that never adds a
`MoveOverride` never sees `Driven`.

### Try changing

All in `examples/moves/src/lib.rs`, each run with `./x pc moves --release --test` (25
checks when nothing is changed). A failing run also prints where everyone was.

| Change | What you see | What the checks report |
|---|---|---|
| `DASH_SECONDS` 0.2 → 0.4 | The dash lasts 24 frames and covers 4.8 m; the player is 2.4 m further on for the rest of the script | 21 passed, 4 failed: "a dash covers speed × seconds ..." and three that expect it where it was |
| `DASH_SPEED` 12 → 24 | 4.8 m in the same 12 frames; the second dash reaches the wall | 23 passed, 2 failed: "a slide with the intent's crouch passes under the beam ...", "a jump asked for in a dash is taken and not made" |
| `SLIDE_SLOWING` 10 → 20 | The slide lasts half a second and carries 2.5 m: it ends **under** the beam. There is no room to stand, so the player stays `Crouching` with the button let go, and its jump is not made | 18 passed, 7 failed, the first "out from under the beam the player stands up again, its move over" |
| `intent.crouch = *doing == Doing::Sliding;` → `= false;` | The standing capsule meets the beam and stops at its edge; the slide runs out against it | 20 passed, 5 failed, the first "a slide with the intent's crouch passes under the beam that stops a standing capsule" |
| `PLUNGE_SPEED` 20 → 5 | The player comes down slowly: it lands in frame 197 at 5.0 m/s, not in frame 185 at 20.0. (Its twin, by gravity alone, lands in frame 204 at 7.2) | 22 passed, 3 failed |
| `MoveOverride::down(PLUNGE_SPEED)` → `MoveOverride::hold(0.5).vertical()` | The player hangs in the air where it was, 1.34 m up, for half a second, then falls by gravity and lands in frame 232 at 7.3 m/s | 20 passed, 5 failed |
| The dash along `Vec3::X` instead of `front` | The player goes 2.4 m to its right, whichever way it faces: an override's velocity is in the world's directions. Everything after happens somewhere else | 15 passed, 10 failed |

![The same field: the yellow player stands on the ground in front of its wall while the grey twin is still in the air](../images/characters/moves-plunge.png)
*Half a second after both jumped in the same frame: the player plunged and is down, its
twin (grey, left) is still falling by gravity alone.*

### Common mistakes

- **Reading the state in the frame the override was inserted**: `commands.insert` acts
  when the system ends, and the engine walks after `Update`. The state is `Driven` from
  the next frame's `Update` on. The same holds at the end: the override is gone and the
  state is the wish's when the next `Update` begins.
- **Waiting for `Driven` to end a move in the air**: in the air the state is `Rising`
  or `Falling`, with or without an override. Ask `Has<MoveOverride>` (or
  `Without<MoveOverride>`) whether the move is over; that is true on the ground and in
  the air. `RemovedComponents<MoveOverride>` is the moment it ended.
- **A plunge on the ground**: `down` is over when the feet are on a floor, so on the
  ground it ends in the frame it began. Ask `state.airborne()` first, as the example
  does.
- **Expecting a jump after a dash**: a jump pressed during an override is taken and not
  made. To let a jump cancel a dash, remove the `MoveOverride` yourself when the button
  is pressed, and set `intent.jump` in that frame.
- **The dash goes sideways**: the velocity is in the world's directions. Turn it by the
  character's rotation (`at.rotation * Vec3::NEG_Z` is its front).
- **A `match` on `CharacterState` no longer compiles**: the enum has a seventh value,
  `Driven`. Give it an arm, or `_`.

### Used in

Every example in which `MoveOverride` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`moves`](#the-moves-example) | `MoveOverride` at `examples/moves/src/lib.rs` line 502 | The player's dash, slide and plunge, and the lunger's lunge and recovery |

### What it costs

- Console status: **passed on a console**, in `moves` (27 December 2026).
- A game that names none of the three components of this page has none of their code:
  its characters are walked by exactly the job a `MoveIntent` always had. The first of
  the three that is added swaps that job for one that also looks for them, once, for
  the whole game. From then on every walked character costs one look-up more a frame,
  and nothing is allocated.
- Sizes, measured on `examples/motor` (release builds) when these components were
  added; a PC measurement of the files, nothing run on a console:

  | `motor` | Web | Console (file) | Console (memory) |
  |---|---|---|---|
  | before the three components existed | 1,975,215 | 3,372,620 | 1,866 KiB |
  | with them in the engine, `motor` as it is (it names none) | 1,972,214 | 3,367,076 | 1,861 KiB |
  | with one `MovePush::default()` added to its player | 2,009,134 | 3,416,044 | 1,905 KiB |

  So the first of the three costs about 37 KB on the web and 48 KB on the console,
  most of it the second copy of the walking job. `hello`, `quads` and `rally`, which
  have no `MoveIntent`, stayed the same byte for byte.

## A velocity on top: `MovePush`

**Why:** a push does not replace the walk: the character can lean into it. A conveyor
belt, wind, the speed of the floor it stands on and a knock-back are all "so many
metres a second *as well*", and walls should stop them as they stop a walk.

`MovePush(velocity)` is added to the frame's move along the ground (`x` and `z`; `y` is
not used), whatever the character wishes and whether or not a `MoveOverride` is there.
It changes neither the `CharacterState` nor the way the character faces: it is done to
the character, not by it. The engine never changes the number, so the game decides how
it dies away: write it every frame, or count it down.

### The smallest working code: a hit's knock-back that walls stop

How a blow's push dies away is a rule of the game's, not the engine's. The library of
rules beside the engine has one,
[`KnockOnHit`](../rules/pushes-and-deaths.md#a-push-knockonhit), added with its
`KnockPlugin`. On its own it moves the
`Transform` itself, through walls. With `.carried()` it only keeps the push in its
`velocity` field and moves nothing. The struck figure of `examples/moves` has both
components:

From `examples/moves/src/lib.rs`, lines 403-412:

```rust
let struck = commands
    .spawn((
        Cast::Struck,
        MoveIntent::default(),
        FaceMovement::default(),
        MovePush::default(),
        KnockOnHit::new(1.0).carried(),
        Transform::from_translation(STRUCK_START),
    ))
    .id();
```

and three lines hand the push to the engine each frame:

From `examples/moves/src/lib.rs`, lines 690-698:

```rust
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

- `MovePush::default()` is a push of nothing: the component is there for `carry` to
  write into.
- `carry` copies only when the number differs, so that `Changed<MovePush>` stays true
  to its name.
- `carry` runs in `Update`, and the engine walks after `Update`: the push of a hit that
  landed last frame moves the character this frame.

In the example a trap hits this character and a crate with the same push of 8 metres a
second, which carries a metre. Both stand 0.8 metres from a wall. The crate, moved by
the reaction itself, ends a metre away, inside the wall. The character is stopped by
the wall after 0.45 metres (0.8 less the radius of its body).

For a knock-back that also takes the stick away (a stagger), insert a
`MoveOverride::hold(seconds)` beside it when the hit lands: the push is still added,
the wish is not.

### Try changing

All in `examples/moves/src/lib.rs`, each run with `./x pc moves --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `KNOCK` 8 → 2 | A quarter of the push: the struck stops before the wall | 23 passed, 2 failed: "a hit's push carried in a MovePush is stopped by the wall ...", "pushed, the struck stayed Idle and kept its facing ..." (both ask for the longer way) |
| `MovePush::default(),` taken off the struck, its `KnockOnHit` still `carried` | Nothing moves it: pushed 0 m | The same two fail |
| `KnockOnHit::new(1.0).carried(),` → `KnockOnHit::new(1.0),`, the `MovePush` still fed by `carry` | The same 0.45 m: the reaction moves the `Transform` as well, and the engine's walk still keeps the character out of the wall. The push is applied twice on the way there | All 25 pass |

### Common mistakes

- **It is pushed for ever**: a `MovePush` was written once and never cleared. The
  engine does not slow it. Copy it every frame from something that dies away, or count
  it down yourself.
- **A `KnockOnHit` that does nothing**: it is the library's, and the game needs its
  `KnockPlugin` as well.
- **The push counts twice**: a `KnockOnHit` without `.carried()` beside a `MovePush` fed
  from it. The reaction moves the `Transform` and the engine walks the character by the
  same velocity.
- **Nothing moves it**: `.carried()` and no `MovePush` (or no system that copies the
  push across).
- **It does not rise**: a push is along the ground only. To throw a character up, set
  `character.rising`, or use a `MoveOverride` with `.vertical()`.

### Used in

Every example in which `MovePush` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`moves`](#the-moves-example) | `MovePush` at `examples/moves/src/lib.rs` line 408 | Carries the push of a trap's hit, so that the wall behind the struck figure stops it |

### What it costs

Console status: **passed on a console**, in `moves` (27 December 2026). One addition a frame for
a character that has it; the rest is under
[What it costs](#what-it-costs) above, which holds for all three components.

## Speed that builds up and runs out: `Momentum`

**Why:** without it a character is at full speed in the frame the stick is pushed and
stands in the frame it is let go. That is right for many games, and it is how a
`MoveIntent` has always moved. A heavier character, ice, or a run that needs a few
steps to get going want the speed to change at a rate.

### The smallest working code

From `examples/moves/src/lib.rs`, lines 370-378:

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

With a `Momentum`, the character's velocity along the ground goes towards the wished
one by `acceleration` metres a second each second (`GAIN`, 8 here) and towards rest by
`deceleration` (`LOSS`, 16). The example's pair walk at 4 metres a second in the same
frames. The dark one, with the `Momentum`, needs half a second to reach its speed and
has lost a metre to its twin by then (`speed² ÷ (2 × acceleration)`). Let go, it glides
a quarter of a second and half a metre (`speed² ÷ (2 × deceleration)`), so in the end
it trails by half a metre.

- Turning round at speed is the same change as speeding up: the character slows,
  passes through rest and gains the other way, at `acceleration`.
- The `CharacterState` stays what the character *wants*: it is `Idle` while it glides
  to a stop. `momentum.velocity` is the velocity it has, the number to pace a walk
  animation by.
- While a `MoveOverride` is there, `velocity` is the override's. So a character with
  `Momentum` runs out of a dash; one without stops dead.
- A `MovePush` is added after the momentum, at once: a push is not eased in.
- If you put the character somewhere else (a respawn), set `momentum.velocity` to zero,
  as the example's `start_script` does.

### Settings and defaults

| Field | Default | What it is |
|---|---|---|
| `acceleration` | 20 | Metres a second gained each second while it wishes to go somewhere: a walk of 4 metres a second is reached in a fifth of a second |
| `deceleration` | 30 | Metres a second lost each second while it wishes to stand |
| `air` | 1 | What both are multiplied by while the feet are off the ground: 1 steers in the air as on the ground, 0.2 hardly, 0 not at all |
| `velocity` | zero | Read: the velocity it has now along the ground. The engine writes it |

`Momentum::new(acceleration, deceleration)` sets the two rates;
`.with_air(share)` sets `air`; `Momentum::default()` is `new(20.0, 30.0)`.

From Blender the same component comes from a property:
[the `Momentum` family](from-blender.md#the-momentum-acceleration-deceleration-and-aircontrol-properties).

### Try changing

All in `examples/moves/src/lib.rs`, each run with `./x pc moves --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `GAIN` 8 → 2 | The dark walker needs two seconds to reach its speed and ends 3.5 m behind its twin, not 0.5 | 24 passed, 1 failed: "Momentum reaches the walk's speed after speed ÷ acceleration seconds, having covered half the way" |
| `LOSS` 16 → 2 | Let go, it glides for 119 frames and 4 m, and ends 3 m **ahead** of the twin that stopped dead | All 25 pass: the checks are written with `GAIN` and `LOSS` |

### Common mistakes

- **The character is `Idle` and still moving**: that is momentum. The state is what it
  wants; read `momentum.velocity` for what it does.
- **After a respawn it slides off again**: the old velocity is still in the component.
  Set `momentum.velocity = Vec3::ZERO` when you move the `Transform`.
- **It cannot be steered in a jump**: `air` is 0 (or small). At 1 the air is like the
  ground.
- **It takes for ever to turn round**: turning is paid for with `acceleration`. Raise
  it, or leave `Momentum` off characters that must turn on the spot.

### Used in

Every example in which `Momentum` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`moves`](#the-moves-example) | `Momentum` at `examples/moves/src/lib.rs` line 375 | On the dark one of a pair that wish the same in the same frames: it trails by half a metre |
| [`playground`](../blender/playground.md#the-playground-example) | `Momentum` at `examples/playground/src/lib.rs` line 114 | Registered as a property; the checks read its speed |

### What it costs

Console status: **passed on a console**, in `moves` (27 December 2026). A few multiplications a
frame for a character that has it; the rest is under [What it costs](#what-it-costs)
above.

## The `moves` example

### What it shows

Six figures and a crate on one field, every figure walked by the engine through a
`MoveIntent`. No system calls `Character::walk`.

- **The player** (yellow): ○ is a dash (12 metres a second the way it faces, for a
  fifth of a second), □ a slide (10 metres a second that lose 10 each second, crouched,
  so it passes under the beam), △ in the air a plunge (straight down at 20 metres a
  second).
- **The twin** (grey) jumps when the player does and never plunges: it lands later.
- **The lunger** (red) walks, lunges once and is then held still for its recovery,
  though its intent wishes to walk on all the while.
- **The pair** (blue): the same wish in the same frames. The dark one has a `Momentum`.
- **The struck** (green) and **the crate**: a trap hits both. The character's push is
  carried in a `MovePush`, so its wall stops it; the crate goes through.

Two lines of text show the player's `CharacterState` and its own `Doing`, the lunger's
state and attack, and the dark walker's speed.

![Six box figures on a green field seen from above: a yellow one crouched under a brown beam, a grey one, two blue ones, a red one, and a green one against a wall with a crate sunk into that wall](../images/examples/moves.png)
*`moves` at frame 112 of its recording: the slide under the beam.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc moves --run` |
| In a browser | `./x web moves --run` |
| On a console | `./x ps2 moves --release --run` |
| Its checks | `./x pc moves --test`, `./x web moves --test`, `./x ps2 moves --release --test` |

### Controls

| On the controller | On a PC keyboard and mouse | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or the arrow keys | Walk (the pair walk with you) |
| ✕ (Cross) | Space | Jump (the twin jumps too) |
| ○ (Circle) | V | Dash (the lunger attacks) |
| □ (Square) | C | Slide, on the ground |
| △ (Triangle) | F | Plunge, in the air (the trap goes off) |

In a window on a PC and in a browser the player is yours from the start, and no checks
run. F1 (or "Play by itself" on the web page) puts everyone back and starts the
recording. In a test and on a console a recorded controller plays the first 330 frames,
then the checks run, and after that the player is yours.

### Its assets

None: everything is made in code. The level is the constant `BLOCKS`: the ground, the
beam and two walls.

### A tour of the source

One file, `examples/moves/src/lib.rs`, in reading order.

**The `App`.** As in [`motor`](intent.md#the-motor-example), look for what is not
there: no system walks anyone. `control`, `twin`, `pair` and `lunger` write intents and
insert overrides; `trap` writes a hit and `carry` hands its push on; `tally` and
`watch` read what the engine reports. The clock steps one television frame at 60 a
second (`Region::Ntsc`, `Clock::Frame`), so the same moves happen on every machine.

From `examples/moves/src/lib.rs`:

```rust
        // (The plugin also makes the message of a hit known: the trap writes hits itself,
        // perhaps before anything that sends one exists.)
        .add_plugins((Ps2Plugin, KnockPlugin))
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                start_script,
                control,
                twin,
                pair,
                lunger,
                trap,
                carry,
                tally,
                watch,
                hud,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
```

`trap` writes a `HitLanded` whether or not anything that sends one exists yet. The
library's `KnockPlugin` makes that message known; without it the game would call
`bevy_ps2::expect_hits` (the same rule as for [`Landed`](intent.md#moments-messages)).

**The numbers** are constants at the top: each move's speed and time.

From `examples/moves/src/lib.rs`, lines 56-72:

```rust
/// The player's moves. A dash: metres a second, and for how many seconds.
const DASH_SPEED: f32 = 12.0;
const DASH_SECONDS: f32 = 0.2;
/// A slide: metres a second at its start, and how many of them it loses each second.
const SLIDE_SPEED: f32 = 10.0;
const SLIDE_SLOWING: f32 = 10.0;
/// A plunge: metres a second, straight down.
const PLUNGE_SPEED: f32 = 20.0;
/// The lunger's attack: a lunge, then a recovery in which it stands.
const LUNGE_SPEED: f32 = 10.0;
const LUNGE_SECONDS: f32 = 0.1;
const RECOVER_SECONDS: f32 = 0.3;
/// The dark walker's momentum: metres a second gained, and lost, each second.
const GAIN: f32 = 8.0;
const LOSS: f32 = 16.0;
/// The trap's push, in metres a second: with the usual drag of 8 it carries a metre.
const KNOCK: f32 = 8.0;
```

**`setup`** builds the level from boxes and hands its triangles to `Scenes`, as
`motor` does, then spawns the cast. The player is a capsule so that the beam stops it
standing; nothing in its spawn says how it dashes. The pair and the struck are quoted
above ([`Momentum`](#speed-that-builds-up-and-runs-out-momentum),
[`MovePush`](#the-smallest-working-code-a-hits-knock-back-that-walls-stop)). The crate
has the same reaction without `.carried()` and no `MoveIntent`:

From `examples/moves/src/lib.rs`, lines 416-421:

```rust
commands.spawn((
    Crate,
    KnockOnHit::new(1.0),
    Mesh3d::new(crate_mesh, Color(190, 150, 90)),
    Transform::from_translation(CRATE_START),
));
```

**`control`** copies the stick and ✕ into the player's intent, then gives the moves
(quoted under [The smallest working code](#the-smallest-working-code)). **`lunger`** is
quoted under [Two moves in a row](#two-moves-in-a-row-and-holding-still). **`pair`**
writes the same wish into both blue walkers:

From `examples/moves/src/lib.rs`, lines 601-605:

```rust
for (who, mut intent) in &mut walkers {
    if matches!(who, Cast::Heavy | Cast::Light) {
        intent.wish = if go { Vec2::Y } else { Vec2::ZERO };
    }
}
```

**`trap`** writes a [`HitLanded`](../hits.md) message by hand for the struck figure and
for the crate, with a push of `KNOCK` away from their +x side. Their `KnockOnHit`s
answer it; **`carry`** is quoted [above](#the-smallest-working-code-a-hits-knock-back-that-walls-stop).

**`tally` and `watch`** read `Jumped`, `Landed` and `Changed<CharacterState>` as in
`motor`. `watch` also counts the frames the dark walker was `Idle` and still moving:

From `examples/moves/src/lib.rs`, lines 736-741:

```rust
if let Some(momentum) = momentum
    && state == CharacterState::Idle
    && momentum.velocity != Vec3::ZERO
{
    story.glided += 1;
}
```

**The part that plays by itself** is `script()`, a
[`Recording`](../input/more.md#recorded-input-and-games-that-play-by-themselves) for the
player; the frames of each part are the constants of `mod at`. The pair, the lunger and
the trap go by the same frame numbers.

**`checks`** runs in `First`, so it sees the world as the frame before left it. On
every frame it compares the state with the component, for everyone:

From `examples/moves/src/lib.rs`, lines 846-852:

```rust
// As the engine left the last frame: `Driven` exactly while an override is there
// and the feet are down.
for (_, _, _, &state, _, overridden) in &cast {
    if (state == CharacterState::Driven) != (overridden && state.grounded()) {
        story.state_lies += 1;
    }
}
```

and at the frame each part ends it notes one result, for example the dash's distance:

From `examples/moves/src/lib.rs`, lines 898-905:

```rust
at::DASH_OVER => {
    note(
        "a dash covers speed × seconds and then the engine removes it: the state is the wish's again",
        near(story.kept[0].z - feet.z, DASH_SPEED * DASH_SECONDS, 0.01)
            && !overridden
            && state == CharacterState::Walking,
    );
}
```

### What it checks

25 checks in a run on a PC (`./x pc moves --test`); the program prints each with `ok` or
`FAIL`:

CHECKS-MOVES

The source has 9 `.check(` calls: most results are noted during the run and reported by
one of them in a loop.

What they prove:

- The two about the dash, "a jump asked for in a dash ..." with the line after it, and
  "a dash into a wall ..." prove **`timed`**: the speed, the distance (`speed ×
  seconds`, to a centimetre), that the engine removes it, that a jump in it is taken
  and not made, and that a wall stops it without making it last longer.
- The two about the slide and "out from under the beam ..." prove **`slowing`** and
  that **the intent's crouch is obeyed** in an override.
- The four about the lunger prove **`hold`**: `Driven` and standing with a wish to
  walk, for exactly its time, and two overrides in a row.
- The two about the plunge and "the plunging player landed long before its twin" prove
  **`down`**: the exact speed of fall, the end at the floor, and the speed in `Landed`.
- The three that name `Momentum` and "let go, the walker without Momentum stands ..."
  prove **`Momentum`**, by the distances the formulas give.
- The two about the push prove **`MovePush`**: the wall stops the character and not
  the crate, and the pushed character stayed `Idle` and kept its facing.
- "Changed<CharacterState> showed ..." and "on every frame, for everyone ..." prove
  **`Driven`** is the state exactly while an override is there and the feet are down.

### Ideas to change

The three "Try changing" tables above have the edits to each component. A few more, in
the same file:

| Change | What happens |
|---|---|
| `RECOVER_SECONDS` 0.3 → 0.6 | After its lunge the lunger stands twice as long. 2 checks fail: "the hold lasted its 0.3 seconds ..." and "after its recovery the lunger walks on ..." |
| `LUNGE_SECONDS` 0.1 → 0.3 | The lunge carries it 3 m, not 1. 4 checks fail, all of the lunger |
| The lunger's `MoveOverride::hold` left out | After its lunge it walks on at once: no recovery. 3 checks fail |
| `SLIDE_SLOWING` 10 → 5 | The slide lasts two seconds and carries 10 m. The player is still `Driven` when the script asks for a jump and a plunge: the jump is taken and not made, and there is no landing. 7 checks fail |
| The player's `CharacterShape::Capsule` → `Ball` | The script goes the same way: its slide crouches for the beam either way. All checks pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 434 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 251 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 324 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 351; `CharacterShape` at line 352 |
| [Characters moved by intent](intent.md) | `MoveIntent` at `src/lib.rs` line 349; `CharacterState` at line 227; `FaceMovement` at line 350 |
| [A velocity in place of the wish: `MoveOverride`](#a-velocity-in-place-of-the-wish-moveoverride) | `MoveOverride` at `src/lib.rs` line 502 |
| [A velocity on top: `MovePush`](#a-velocity-on-top-movepush) | `MovePush` at `src/lib.rs` line 408 |
| [Speed that builds up and runs out: `Momentum`](#speed-that-builds-up-and-runs-out-momentum) | `Momentum` at `src/lib.rs` line 375 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 341 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 464 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 244; `Region` at line 245 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 246 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 521; `GamepadButton` at line 545 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 443 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 155; `self_play` at line 442 |
| [Messages and observers](../lifecycle/messages.md) | `MessageWriter` at `src/lib.rs` line 662 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 308; `Camera3d` at line 424; `Light` at line 184 |
| [Health and damage](../rules/health.md#health-and-damage) | `Damage` at `src/lib.rs` line 682; `HitLanded` at line 662 |
| [A push: `KnockOnHit`](../rules/pushes-and-deaths.md#a-push-knockonhit) | `KnockOnHit` at `src/lib.rs` line 409; `.with_knock` at line 682 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 1005 |

- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character),
  [`CharacterShape`](../reference.md#charactershape),
  [`CharacterState`](../reference.md#characterstate),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Damage`](../reference.md#damage),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FaceMovement`](../reference.md#facemovement),
  [`FrameStats`](../reference.md#framestats),
  [`HitLanded`](../reference.md#hitlanded), [`Jumped`](../reference.md#jumped),
  [`KnockOnHit`](../rules-reference.md#knockonhit), [`Landed`](../reference.md#landed),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Momentum`](../reference.md#momentum),
  [`MoveIntent`](../reference.md#moveintent),
  [`MoveOverride`](../reference.md#moveoverride),
  [`MovePush`](../reference.md#movepush), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`Region`](../reference.md#region), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 25 of 25 checks. What a person still has to look at
there is written down in `console-todo/motor.md` ("The moves beside it").

### Files

`examples/moves/src/lib.rs` is all of it. [The examples' gallery](../gallery.md) runs it
in a web page, with its code beside it.

## Related chapters

- [Characters moved by intent](intent.md#characters-moved-by-intent): the component all
  of this sits beside, its state and its messages.
- [A character that walks and jumps](../characters.md): the walk underneath, the
  capsule, crouching and the ledge guard.
- [Hits](../hits.md): where a knock-back comes from.
- [Characters set up in Blender](from-blender.md): `Momentum` as a property.
- [Reference](../reference.md#moveoverride): every field of the three components.
