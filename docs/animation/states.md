# States that play animations

A guard walks, runs, jumps, aims. Somewhere the game decides which; somewhere else the
right animation must start, once, and fade in over the one before. This page keeps the
two apart: the game writes *what the character is doing* into a component of its own, and
a table on the same entity says which animation goes with it. No system ever calls
`play`. The same works for the frames of a 2D sprite, and for a move whose time the game
sets itself.

![Four figures of boxes on a green plate, one with its arm out aiming, and two small sprites below them](../images/examples/states.png)
*`examples/states`: the two in the middle walk by one state machine; the left of them aims
by a second. The outer two are at the same moment of a jump: one by its table, one set by
hand.*

```sh
./x pc states --run     # W A S D walks, C runs, Space jumps, E aims
```

## In this chapter

- [Animation from a state machine](#animation-from-a-state-machine): `AnimateByState`
  - [The smallest working code](#the-smallest-working-code)
  - [More on an entry](#more-on-an-entry), [States that carry data](#states-that-carry-data)
  - [Two state machines on one character](#two-state-machines-on-one-character)
- [A clip whose time the game sets: `driven()`](#a-clip-whose-time-the-game-sets-driven)
- [Frames from a state machine](#frames-from-a-state-machine): `SpriteAnimByState`, for
  sprites
- [The `states` example](#the-states-example)

## Animation from a state machine

What a character is doing is best kept in one place: a component of your own, an enum,
on the character's entity. That is its *state machine*: systems decide the state
(from the controller, from the ground under it, from being hit), and everything else
reads it.

From `examples/states/src/lib.rs`:

```rust
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Move {
    Idle,
    Walk,
    Run,
    Jump { left: f32 },
}
```

### The smallest working code

[`AnimateByState<S>`](../reference.md#animatebystate) is the part that reads it for the
animation. It is a table, one line a state, on the same entity as the state and the
`AnimationPlayer`. A table looks a state up by a number, which the state gives:

From `examples/states/src/lib.rs`:

```rust
impl StateKey for Upper {
    fn key(&self) -> u32 {
        *self as u32
    }
}
```

That is enough for a plain enum: the variant's own number. The table:

From `examples/states/src/lib.rs`:

```rust
        AnimateByState::<Move>::new()
            .with_blend(BLEND)
            .with(Move::Idle, "Idle")
            .with(Move::Walk, StateClip::named("Walk").paced())
            .with(Move::Run, StateClip::named("Run").with_blend(RUN_BLEND))
            .with(
                Move::Jump { left: 0.0 },
                StateClip::named("Jump").once().with_blend(JUMP_BLEND),
            )
```

and the character that carries it:

From `examples/states/src/lib.rs`:

```rust
    let twin = commands
        .spawn((
            Twin,
            Move::Idle,
            AnimationBlend::new(),
            moves(),
            Transform::from_xyz(0.9, 0.0, 0.0),
        ))
        .id();
    scenes.spawn_under(figure, twin, &mut commands);
```

- **`.with(Move::Idle, "Idle")`** is one line of the table: the state, and the
  [animation's name in Blender](../animation.md#animation-names-the-names-of-nla-tracks).
- **`AnimationBlend::new()`** is what the cross-fades are made with
  ([mixing](mixing-and-events.md#mixing-and-cross-fading-animations)).
- **`moves()`** is the table above; two characters of the example have the same one.

From then on the game only writes the state:

From `examples/states/src/lib.rs`:

```rust
fn drive(
    time: Res<Time>,
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut controllers: ResMut<Controllers>,
    mut movers: Query<(&mut Move, Option<&mut AnimateByState<Move>>)>,
    mut uppers: Query<&mut Upper>,
) {
    if stats.frame == 1 && bevy_ps2::self_play() {
        // Nobody holds a controller in a test: a recording does, from frame 2.
        controllers.play(Port::ONE, script());
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let moving = gamepad.left_stick().length() > 0.3;
    let on_the_ground = match (moving, gamepad.pressed(GamepadButton::West)) {
        (false, _) => Move::Idle,
        (true, false) => Move::Walk,
        (true, true) => Move::Run,
    };
    for (mut state, by_state) in &mut movers {
        *state = match *state {
            Move::Jump { left } if left > time.delta_secs() => Move::Jump {
                left: left - time.delta_secs(),
            },
            _ if gamepad.just_pressed(GamepadButton::South) => Move::Jump { left: JUMP_SECONDS },
            _ => on_the_ground,
        };
        // How fast the walk steps. (A game would write its speed over the ground
        // divided by the speed the walk was animated for.)
        if let Some(mut by_state) = by_state
            && by_state.pace != WALK_PACE
        {
            by_state.pace = WALK_PACE;
        }
    }
    for mut state in &mut uppers {
        *state = if gamepad.pressed(GamepadButton::RightTrigger) {
            Upper::Aim
        } else {
            Upper::Relaxed
        };
    }
}
```

Each frame, after your `Update` systems, the plugin compares the state's number with
the one it last set an animation for. Only when they differ does it start anything, so
writing the same state every frame (as above) restarts nothing. The change is a
cross-fade of 0.2 seconds; with no `AnimationBlend` on the entity the player switches
at once.

### More on an entry

A name is the short form of a `StateClip`, which says more. In the table above the walk is
`paced()`, the run has a fade time of its own, and the jump plays once.

| On a `StateClip` | |
|---|---|
| `StateClip::named("Walk")`, `StateClip::number(n)` | The animation, by its name in Blender or its number from `scenes.animation` |
| `.with_speed(1.2)` | Its speed (1 unless set) |
| `.once()` | Played once, stopping on its last pose (it repeats unless set) |
| `.with_blend(0.15)` | Seconds the change to this state takes; 0 switches at once. Without it: the table's `with_blend`, 0.2 s unless set |
| `.paced()` | Its speed is multiplied by the table's `pace` every frame |
| `.driven()` | Never played: it shows the pose at the table's `time`, which the game writes. See [below](#a-clip-whose-time-the-game-sets-driven) |
| `.on_layer(slot, mask)`, `.with_weight(w)` | Played on a layer: see below |
| `StateClip::off()` | The state plays nothing: the player stops (on a layer: the layer fades out) |

**Feet that keep up with the ground.** `pace` is a field of the table that the game
writes; the speed of every `paced()` entry is multiplied by it each frame:

In outline (not from an example):

```rust
fn pace(mut heroes: Query<(&Velocity, &mut AnimateByState<Move>)>) {
    for (velocity, mut by_state) in &mut heroes {
        // The walk was animated for 1.4 metres a second.
        by_state.pace = velocity.0.length() / 1.4;
    }
}
```

### States that carry data

`key` decides what counts as another state. Here a jump is one state however much of it is
left, so counting `left` down every frame does not start the animation again:

From `examples/states/src/lib.rs`:

```rust
impl StateKey for Move {
    fn key(&self) -> u32 {
        match self {
            Move::Idle => 0,
            Move::Walk => 1,
            Move::Run => 2,
            Move::Jump { .. } => 3,
        }
    }
}
```

Any value of the state names its entry: `.with(Move::Jump { left: 0.0 }, ..)`. To play a
state's animation again while the state stays (a second jump straight after the first),
call `by_state.restart()`.

### Two state machines on one character

A table can drive a [layer](layers.md#animation-layers) instead of the whole body. The
left figure has a second state, `Upper`, and a second table that names a layer slot and a
mask:

From `examples/states/src/lib.rs`:

```rust
    let upper = AnimateByState::<Upper>::new()
        .on_layer(UPPER_SLOT, UPPER_BODY)
        .with_blend(AIM_BLEND)
        .with(Upper::Aim, "Aim")
        .with(Upper::Relaxed, StateClip::off());
```

From `examples/states/src/lib.rs`:

```rust
            Move::Idle,
            Upper::Relaxed,
            AnimationBlend::new(),
            AnimationLayers::new(),
            moves(),
            upper,
```

`Upper::Aim` eases the layer in over a quarter of a second, on the masked bones only;
`Upper::Relaxed` eases it out again. The legs go on with whatever `Move` says: walk and
aim, run and aim, jump and aim, with no animation made for any pair. An entry can also
name a layer of its own (`StateClip::named("Wave").on_layer(1, ARM)`), and an entity
can have a table for each state type it has.

### Good to know

- The table acts in the frame the state changes: your `Update` system writes the
  state, and the first mixed pose is on screen that frame. (On an entity with neither
  an `AnimationBlend` nor `AnimationLayers`, the switch shows a frame later.)
- A state that is not in the table changes nothing: what plays goes on.
- A blend mixes two animations. If the state changes while a cross-fade is under way,
  the new fade starts from whichever of the two is nearer to the pose on screen (the
  one with more than half the weight), with a small jump. Short fades (0.1 to 0.3 s)
  keep that rare.
- On a layer, going from one animation to another while the layer shows (aim to
  reload) switches at once; only the layer's weight is eased.
- A name the scene does not have plays nothing. `by_state.animation(&state)` gives the
  number a state's name was matched to (after the first frame), `None` if it was not.
- Nothing is allocated after the table is made. The work each frame is one comparison
  for each character, unless its entry is `paced()` (then its speed is set too).
- A game without `AnimateByState` has none of its code. A game with it has the code of
  `AnimationBlend` and `AnimationLayers` too, used or not. Passed on a console, in `states`
  (27 December 2026).
- For a 2D sprite, `SpriteAnimByState<S>` does the same with frames of a sheet:
  [2D](#frames-from-a-state-machine).

### Try changing

Edits of `examples/states/src/lib.rs`, each run with `./x pc states --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `BLEND` 0.2 → 0.0 | The changes to idle and to walk jump from one pose to the next: 4 cross-fades instead of 9, the ones with a length of their own | 18 passed, 2 failed: "nine changes of state began nine cross-fades, though the state is written every frame", "it is cross-faded to like any other clip, at the game's time ..." |
| `StateClip::named("Walk").paced()` → without `.paced()` | The walk plays at its own speed whatever the figure's: its feet slide | 19 passed, 1 failed: "the paced walk plays at the table's pace" |
| The entry for `Move::Run` taken out | A state without an entry changes nothing: the walk plays on for the 89 frames of the run | 18 passed, 2 failed: "every state plays its own animation, or is cross-fading to it", "nine changes of state began nine cross-fades, though the state is written every frame" |
| `BoneMask::from_bone("Torso")` → `"UpperArm.R"` | Only that arm and what hangs from it aims (2 bones, not 6) | 19 passed, 1 failed: "the upper-body state never moves a bone outside its mask (1e-5)" |

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| Nothing plays | The name is not one of the scene's animations, or the state is not in the table | `by_state.animation(&state)` is `None` for a name that was not found |
| The jump starts again every frame | `key` gives another number for each value the state carries | One number a state, whatever it carries |
| The change jumps instead of fading | There is no `AnimationBlend` on the entity | Add one: without it the player switches at once |
| The aim moves the legs too, or nothing | The mask names another bone | `BoneMask::from_bone("Torso")`: the bone's name in Blender, and all under it |

### Used in

Every example in which `AnimateByState` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`states`](#the-states-example) | `AnimateByState` at `examples/states/src/lib.rs` line 350 | Two tables on one figure: the legs, and the upper body as a layer |

### What it costs

One comparison for each character each frame, unless its entry is `paced()` (then its
speed is set too); the work of a cross-fade only while one runs. Nothing is allocated
after the table is made. Passed on a console, in `states` (27 December 2026).

## A clip whose time the game sets: `driven()`

Some animations are not played, they are *followed*. A vault over a wall must be
half-way through when the body is half-way over, however long the wall took. A
pull-up, a lever pulled by a held button, a door the character pushes open, a charge
that fills: in each the game has a number that says how far the move has got, and the
animation should show exactly that moment. A player that runs the animation at a speed
can only come close.

Mark the entry `driven()`, and write the time into the table:

From `examples/states/src/lib.rs`:

```rust
AnimateByState::<Feat>::new()
    .with_blend(BLEND)
    .with(Feat::Waiting, "Idle")
    .with(Feat::PullUp, StateClip::named("Jump").driven().once()),
```

From `examples/states/src/lib.rs`:

```rust
if let Some(mut by_state) = by_state {
    by_state.time = time;
}
```

That is `examples/states`: `Feat` is a third state machine of the example, and `time`
comes from the game's own clock (`feat_time`), which runs up to the animation's end and
back down again, something no player plays.

- **`driven()`** on the entry: the table still does everything else. It switches to
  the animation when the state becomes `Feat::PullUp` and cross-fades to it over the
  entry's blend time. It only never *plays* it: the animation's speed is 0.
- **`by_state.time`** is seconds into the animation, a public field of the table like
  `pace`. Every frame the state has a driven entry, the pose shown is the animation's
  pose at that time: during the cross-fade (the animation coming in stands at the
  game's time while the one going out plays on) and after it.
- **`once()`** decides what a time past the end shows: the last pose with it, round
  again from the start without it. Keep the time at 0 or above.
- A progress from 0 to 1 becomes a time by multiplying with the animation's length:
  `by_state.time = progress * scenes.animation_length(character, clip)`, or with a
  constant you know from Blender.
- On a layer (`.on_layer(slot, mask)` with `.driven()`) the layer's animation stands at
  the time: a hand on a lever while the legs walk.

**When the time is read.** Write it in `Update`. The table reads it in the engine's
jobs ([`Ps2Systems::Jobs`](../reference.md#ps2systems), in `PostUpdate`), before the
frame's pose is mixed, so the pose on screen in a frame is the pose at the time written
in that frame. A system of your own in `PostUpdate` that writes it must say
`.before(Ps2Systems::Jobs)`. (As for a change of state: on an entity with neither an
`AnimationBlend` nor `AnimationLayers` it shows a frame later.) The example checks it
bone for bone: beside the driven figure stands one with a bare `AnimationPlayer` whose
time is set by hand to the same number, and on every one of 222 frames compared the two
skeletons are the same to 0.00001.

**Events are not sent.** A driven clip is set, not played through, so its
[animation events](mixing-and-events.md#animation-events) do not fire. Send your own from the progress.

For a sprite the same word does the same: `StateFrames::range(8, 11).driven()` and
`sprite_by_state.time` ([2D](#frames-from-a-state-machine)).

### Try changing

Each row was tried in `examples/states`:

| Change | What the run says |
|---|---|
| Take `.driven()` off the entry | The jump plays by itself, once, at its own speed. The player's time is not the game's on any of the 240 frames, and the bones are up to 0.97 away from the figure set by hand. Two checks fail |
| Do not write `by_state.time` | The time stays 0: the figure fades to the jump's first pose and stands in it. Off the game's time on 238 of 240 frames, bones up to 1.22 away. Two checks fail |
| `FEAT_SECONDS` from 0.4 to 0.8, so that the time runs past the animation's end (0.4 s) | With `once()` the last pose is held: the bones still match the figure set by hand on every frame (0.000000). The player's own time stops at the end, so it is not the number written on 118 of the 240 frames, and the check that compares the two numbers fails; the pose check holds |
| The same, and `.once()` taken off | Past the end the animation goes round again from its start: the bones are up to 0.94 away from the figure that holds its last pose. Two checks fail |

### Common mistakes

- *Writing the time and forgetting `driven()`.* The entry plays by itself and `time`
  is not read.
- *Writing a progress from 0 to 1 as the time.* It is seconds: the animation would
  stand in its first second.
- *Writing the time in a system that runs after the engine's jobs* (in `PostUpdate`
  without `.before(Ps2Systems::Jobs)`, or in `Last`). It is read for the next frame's
  pose: one frame late.
- *Leaving the time where the last move ended.* `time` belongs to the table, not to
  an entry: when the state comes back to a driven entry, the first pose shown is at
  whatever `time` still holds. Write it in the frame you write the state.

### Used in

Every example in which `.driven` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`states`](#the-states-example) | `.driven` at `examples/states/src/lib.rs` line 402 | A pull-up at the pace of the stick |

## Frames from a state machine

A sprite has frames in place of animations. A `SpriteAnimByState<S>` beside the
[`SpriteAnimation`](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) picks them by
the same state, and no system has to call `animation.play`:

From `examples/states/src/lib.rs`:

```rust
        Move::Idle,
        sheet.sprite(0, Vec2::splat(64.0)),
        SpriteAnimation::new(sheet, 0, 3, 0.2),
        SpriteAnimByState::<Move>::new()
            .with(Move::Idle, StateFrames::range(0, 3).with_seconds(0.2))
            .with(Move::Walk, StateFrames::range(4, 7).with_seconds(0.12))
            .with(
                Move::Run,
                StateFrames::range(4, 7).with_seconds(0.12).with_speed(2.0),
            )
            .with(
                Move::Jump { left: 0.0 },
                StateFrames::range(8, 11).with_seconds(0.08).once(),
            ),
```

`StateFrames::range(4, 7)` is frames 4 to 7 of the sheet. The short form of an entry is
the pair alone: `(4, 7)`.

Writing the same state again restarts nothing, so a system can write it every frame. A
`StateFrames` can also be a list (`StateFrames::list(&[3, 0, 3, 0])`), have a speed
(`.with_speed(2.0)`) or follow the table's `pace` field (`.paced()`: its speed is
multiplied by `by_state.pace`, which the game writes).

**Frames the game sets.** Mark an entry `.driven()` and nothing plays by itself: every
frame the sprite shows the frame that is due at `by_state.time`, seconds the game writes.
A bar that fills, a door that opens as far as it is pushed, a move that must be half-way
when the body is:

From `examples/states/src/lib.rs`:

```rust
        SpriteAnimByState::<Feat>::new()
            .with(Feat::Waiting, StateFrames::range(0, 3).with_seconds(0.2))
            .with(
                Feat::PullUp,
                StateFrames::range(FEAT_FRAMES.0, FEAT_FRAMES.1)
                    .with_seconds(FEAT_FRAME_SECONDS)
                    .driven()
                    .once(),
            ),
```

With four frames of 0.1 seconds each, a time of 0.25 shows the third. `once()` holds
the last frame past the end; without it the frames go round. The time may go backwards.
Written in `Update` (or in `PostUpdate`, `.before(Ps2Systems::Jobs)`), it is on screen
in the same frame. Without a table,
`animation.seek(seconds)` on a [`SpriteAnimation`](../reference.md#spriteanimation) does
the same once (and the animation then plays on from there unless its speed is 0).
`examples/states` checks its driven sprite on all 240 frames of two rounds.

### Try changing

| Change in `examples/states/src/lib.rs` | What you see | What the checks report |
|---|---|---|
| The jump of the sprite: `.once()` taken off `StateFrames::range(8, 11)` | The jump starts again while the state stays, instead of standing on its last frame | 19 passed, 1 failed: "the sprite's jump plays once and stands on its last frame" |

### Used in

Every example in which `SpriteAnimByState` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`states`](#the-states-example) | `SpriteAnimByState` at `examples/states/src/lib.rs` line 419 | The orange sprite under the figures |

## The `states` example

### What it shows

Four figures and two sprites, moved by three state machines. The left of the two middle
figures walks, runs and jumps by one state and aims by another; the right one has only the
first, and shows what the left one's legs must match. The outer two show one moment of a
jump: the left by a [driven](#a-clip-whose-time-the-game-sets-driven) entry, the right by
an animation player set by hand. One sprite follows the middle figures, one the driven
move. **Nothing in the program plays an animation.**

![Figures in the pose of their state, and below them two sprites that follow the same state](../images/examples/states.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc states --run` |
| In a browser | `./x web states --run` |
| On a console | `./x ps2 states --release --run` |
| Its checks | `./x pc states --test`, `./x web states --test`, `./x ps2 states --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Walk |
| □ held | C | Run |
| ✕ | Space | Jump |
| R1 held | E | Aim |

In a test a [recording](../input/more.md#recorded-input-and-games-that-play-by-themselves)
holds the controller.

### Its assets

One character, `CH_States.glb`, written by `make-assets.py`: boxes on fourteen bones, with
the animations "Idle", "Walk", "Run", "Jump" and "Aim". The sprite sheet is drawn in code
(`sheet_pixels`).

### A tour of the source

**The states** come first: `Move`, `Upper` and `Feat`, each with its `StateKey`. Then
**`setup`**, which holds [the tables](#the-smallest-working-code).

**`drive`** is the only system that knows the controller. It writes two components and
nothing else ([above](#the-smallest-working-code)).

**`pull`** writes the third state and its time. The time is the game's own, from the
frame's number: up to the jump's end in a second and back down in another, which no
animation player plays:

From `examples/states/src/lib.rs`:

```rust
fn feat_time(frame: u32) -> Option<f32> {
    let into = (frame % FEAT_ROUND).checked_sub(FEAT_FROM)?;
    let half = (FEAT_ROUND - FEAT_FROM) / 2;
    let steps = if into <= half { into } else { 2 * half - into };
    Some(FEAT_SECONDS * steps as f32 / half as f32)
}
```

The rest is for the checks: **`watch`** follows which animation plays and how long each
fade takes, **`watch_upper`** compares the left figure's bones with its twin's,
**`watch_sprite`** the sprite's frames with its state, and **`watch_feat`** the driven
figure with the one set by hand.

### What it checks

20 checks in its source (`./x pc states --test` runs them and prints each with `ok` or
`FAIL`):

- the script went through idle, walk, run and jump
- every state plays its own animation, or is cross-fading to it
- nine changes of state began nine cross-fades, though the state is written every frame
- each cross-fade lasts the time its entry sets (within a frame)
- the paced walk plays at the table's pace
- the jump plays once and holds its last pose while the state stays
- the table knows the state it last set
- the upper-body state never moves a bone outside its mask (1e-5)
- aiming moves the masked bones, over idle and over the walk
- relaxed, the upper body is the body's animation again (1e-5)
- the aim eases in and out over its time (within a frame)
- the sprite only shows frames of its state
- a new state's first frame shows in the frame the state changed
- the sprite's jump plays once and stands on its last frame
- a driven clip stands at the time the game wrote, on every frame, and is never played
- it is cross-faded to like any other clip, at the game's time while it fades in
- the game's time ran backwards as well as forwards, and the clip followed
- its pose is the animation's pose at the game's time, bone for bone (1e-5)
- a driven sprite shows the frame due at the game's time
- something was drawn

In groups: the first seven are the body's table (each state its own animation, one fade a
change, of the length the entry sets); the next four the upper body, bone by bone; then
the sprites; then the driven move, whose pose must be the pose at the game's time.

### Ideas to change

| Change | What happens |
|---|---|
| The jump of the figure: `StateClip::named("Jump").once()` → without `.once()` | It jumps on the spot again and again until it lands. 1 check fails |
| `key`: `Move::Jump { .. } => 3` → a number made from how long is `left` | The example stops with "index out of bounds": it uses the key as a place in a list of four. For `AnimateByState` each new number would be a new state, and the jump would start again every frame |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 414; `SpriteAnimation` at line 418 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 460 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 531; `.animation` at line 554 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 554 |
| [Bone names](bones.md#bone-names) | `BoneMask` at `src/lib.rs` line 67; `.entity_named` at line 663 |
| [Animation layers](layers.md) | `AnimationLayers` at `src/lib.rs` line 373; `BoneMask` at line 67 |
| [Mixing and cross-fading animations](mixing-and-events.md#mixing-and-cross-fading-animations) | `AnimationBlend` at `src/lib.rs` line 372 |
| [Animation from a state machine](#animation-from-a-state-machine) | `AnimateByState` at `src/lib.rs` line 350 |
| [A clip whose time the game sets: `driven()`](#a-clip-whose-time-the-game-sets-driven) | `.driven` at `src/lib.rs` line 402 |
| [Frames from a state machine](#frames-from-a-state-machine) | `SpriteAnimByState` at `src/lib.rs` line 419 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_States.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 260 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 335; `SceneId` at line 186 |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_States.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 475 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 256 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 257 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 476; `GamepadButton` at line 489 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 483 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 274; `self_play` at line 481 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 341; `Camera3d` at line 450 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 851 |

- **Engine types:** [`AnimateByState`](../reference.md#animatebystate),
  [`AnimationBlend`](../reference.md#animationblend),
  [`AnimationLayers`](../reference.md#animationlayers),
  [`AnimationPlayer`](../reference.md#animationplayer), [`BoneMask`](../reference.md#bonemask),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Recording`](../reference.md#recording),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`SpriteAnimByState`](../reference.md#spriteanimbystate),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteSheet`](../reference.md#spritesheet), [`StateClip`](../reference.md#stateclip),
  [`StateFrames`](../reference.md#stateframes), [`StateKey`](../reference.md#statekey),
  [`Text`](../reference.md#text). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 20 of 20 checks. What is still to be looked at and
measured there is in [console-todo/anim-states.md](../../console-todo/anim-states.md).

### Files

- `examples/states/src/lib.rs`: the program
- `examples/states/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/states/assets/`: what the game reads by name; `characters/`: `CH_States.glb`

### See also

- [`layers`](layers.md#the-layers-example): layers played by hand.
- [`mixes`](mixing-and-events.md): cross-fades and events by hand.
- [`bot`](../ecs-and-state-machines.md): an enemy whose state machine decides for itself.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [Animation](../animation.md), [mixing and events](mixing-and-events.md) and
  [layers](layers.md).
- [Characters moved by intent](../characters/intent.md): the engine writes a
  `CharacterState`; a table can be keyed on it.
- [Entities, components and state machines](../ecs-and-state-machines.md): how to write the
  state in the first place.
- Reference: [`AnimateByState`](../reference.md#animatebystate),
  [`StateClip`](../reference.md#stateclip), [`StateKey`](../reference.md#statekey),
  [`SpriteAnimByState`](../reference.md#spriteanimbystate),
  [`StateFrames`](../reference.md#stateframes).
