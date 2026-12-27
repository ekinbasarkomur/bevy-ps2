# The engine's place in the frame

A game's systems are not alone in the frame. The engine reads the controller before
them, moves things after them, and draws at the end. This page says where each of those
falls, and so **where your system goes for each need**. In Godot the engine's work is
hidden between `_process` calls; here it sits in the same schedules as your code, and
you can see it.

Part of [How a game runs](README.md). Shown by [`examples/lifecycle`](example.md).

## The short answer

| I want to | Put the system in | Why |
|---|---|---|
| Read the controller | `Update` (or `PreUpdate`, to change a [state](states.md) in this frame) | The engine read it in `First` |
| Move the character | `Update`: write a `MoveIntent`, or call `Character::walk` | With a `MoveIntent` the engine walks the character after `Update`, before its cameras |
| Move anything else by hand | `Update`: change its `Transform` | It is drawn where you put it, in this frame |
| Start a tween, an animation, a timer | `Update` or a state's `OnEnter` | The engine moves them on after `Update` |
| React to a hit, an overlap, a trigger | `Update`, reading `OverlapStarted` | The engine writes it after `Update`: you read it in the next frame |
| React to an overlap in the frame it began | `PostUpdate`, `.after(Ps2Systems::LateJobs)` | The engine's late jobs have written it by then ([below](#hits-and-overlaps)) |
| React to "landed", "jumped", an animation's event | `Update`, reading the message (next frame), or `PostUpdate`, `.after(Ps2Systems::Jobs)` (same frame) | The engine's jobs write these after `Update` |
| React to "level loaded", a phase of the level flow, a menu's choice | `Update`, reading the message | The engine writes these **before** `Update` (in `PreUpdate`): you read them in the same frame |
| Place a camera after movement | Use the engine's cameras (`FollowCamera` and the others): they run after the characters have moved | For a camera of your own: `PostUpdate`, `.after(Ps2Systems::Jobs)`, see [below](#a-camera-of-your-own) |
| See where things are **after** the engine moved them this frame | `PostUpdate`, `.after(Ps2Systems::Jobs)` for each thing's own `Transform`; `.after(TransformSystems::Propagate)` for every `GlobalTransform` too | The jobs have moved everything; then transforms are passed down to children |
| Draw something | Nothing to call: spawn an entity with a `Quad`, `Sprite`, `Text`, `Mesh3d` | The engine draws every such entity in `Last` |

## The engine's work, in order

From the engine's code ([`lib.rs`](../../crates/bevy_ps2/src/lib.rs),
[`jobs.rs`](../../crates/bevy_ps2/src/jobs.rs)), with what `examples/lifecycle` checks
marked ✔.

| Schedule | The engine | Its name | Checked |
|---|---|---|---|
| `First` | Moves `Time` on by the frame. Reads both controller ports; makes the `Gamepad` entities the first time. Drops messages older than a frame | `Ps2Systems::ReadInput` (the reading of the controller) | ✔ no `Gamepad` in `Startup`, one in the first `Update`; ✔ a button is "just pressed" for exactly one frame |
| `PreUpdate` | *Early jobs*: `Levels` unloads and loads a part of a level; `Tiles` loads and gives back tiles; the action map is worked out; and after all of those the level flow: doors taken, the phase, things put on spawn points, `LevelLoaded` and its other messages. As a level (or any scene) is spawned: each object's property components are inserted, then each object's [kind](objects.md#kinds-the-_ready-of-an-object-made-in-blender) is set up (`Kind::setup`, and the hooks of what it returns), then `Ready` is written for the scene, all before `LevelLoaded`. With `UiPlugin`: menus, the fade and the text box move on | `Ps2Systems::EarlyJobs` | ✔ in `examples/doors`: `LevelLoaded` is read in `Update` of the frame the level appears, with the traveller on its spawn point; ✔ in `examples/workflow`: a lamp's kind is set up after `First` and before `Update` of that frame, and `Added<Lamp>`, `Ready` and `LevelLoaded` are all read in its `Update` |
| *(state changes, `FixedUpdate`, `Update`: the game's)* | Nothing | | |
| `PostUpdate`, first | *Jobs*, in this order: **1.** animations pose objects (`AnimationPlayer`) · **2.** `Rotate` turns them · **3.** characters with a `MoveIntent` walk · **4.** everything else, in the order the game first used each: tweens, `Delay`, `Cooldown`, sprite animations, animation blends and layers, bone attachments, the cameras · **5.** what corrects a finished pose: `FootIk`, `HandIk`; and `Rope`s, whose pins are then where this frame put what holds them | `Ps2Systems::Jobs` | ✔ a tween moves after `Update`; ✔ `Rotate` runs before a tween although the tween came to the game first |
| `PostUpdate`, then | Transforms are passed down from parents to children: every `GlobalTransform` is set | Bevy's `TransformSystems::Propagate` | ✔ after it, the `GlobalTransform` is this frame's |
| `PostUpdate`, last | *Late jobs*: first, meshes are bent to their bones (`Skin`) and, in a game with a draw distance or occluders, the list of what is not drawn is emptied; then collider overlaps are found and their messages written, sounds in the world are placed, and the lists for drawing are made (billboards, copies, `Lod`, tile maps, text, particles, shadows, lights, fog, sky), the cameras' shake and blends; **then what hits set off:** every `Blast` that is due is applied and each `BlastOnHit` answers this frame's hits with its blast ([Blasts](../blast.md#when-things-happen-in-a-frame)); after all of them a `DrawDistance` or `DrawWithin` takes out of this frame's drawing what is too far away (it stays spawned, and moves and collides as before); and last of all an `Occlusion` takes out what stands wholly behind an `Occluder`, from where the camera is this frame (✔ in `examples/occluders`: an occluder the draw distance has left out hides nothing) | `Ps2Systems::LateJobs` | ✔ `OverlapStarted` is read in `Update` the frame after, and by a system after the late jobs in the same frame |
| `PostUpdate`, after the late jobs | *(the game's rules)* Nothing of the engine's. Every hit of the frame has been sent, so this is where a game says what they mean: a system `.after(Ps2Systems::LateJobs)`. The library `crates/rules` puts its own here (parts, resistance, health: `Hurt` and `Died`), and its answers to a death after `Ps2Systems::Jobs` of the *next* frame, so a chain of barrels goes one frame a link ([Rules: when the rules run](../rules.md#when-the-rules-run)) | | ✔ in `examples/thicket`: each spore pod bursts the frame after it died |
| `Last` | Draws the frame, plays its sound, waits for the TV, shows the picture; drives the controllers' motors | `Ps2Systems::Draw`, then `Ps2Systems::Present` | ✔ what `Update` or `OnEnter` spawned is drawn in the same frame |

A job is on the engine's list only in a game that uses its component: a game with no
tween has no tween job ([Program size](../inside/program-size.md#2-the-fix-features-become-jobs)).
The same table by component is in the
[reference](../reference.md#when-the-engines-work-runs-in-a-frame).

## Input

The controller is read once, at the start of the frame. From then on every system of
the frame sees the same answer:

From `examples/lifecycle/src/lib.rs`, lines 464-467:

```rust
/// True if the button went down in this frame on any controller.
fn pressed(gamepads: &Query<&Gamepad>, button: GamepadButton) -> bool {
    gamepads.iter().any(|pad| pad.just_pressed(button))
}
```

`just_pressed` is true in **one** frame: the example's log has the line "START went down
this frame" in frame 10 and in neither neighbour. There is no `_input` callback and no
event to catch: ask the `Gamepad` wherever you need the answer. More in
[Input](../input.md).

## Things the engine moves

The example's square carries two tweens. The engine moves it; the game only watches,
from two places:

From `examples/lifecycle/src/lib.rs`, lines 588-590:

```rust
        // The engine moves these after `Update`, every frame.
        Tween::translate(left, right, 2.0).repeat(Repeat::PingPong),
        Tween::rotate(Quat::IDENTITY, Quat::from_rotation_y(1.0), 2.0).repeat(Repeat::PingPong),
```

From `examples/lifecycle/src/lib.rs`, lines 426-429:

```rust
        .add_systems(
            PostUpdate,
            after_transforms.after(TransformSystems::Propagate),
        )
```

`watch`, in `Update`, writes down the square's x; `after_transforms` writes it down
again. What they saw, frame by frame (20 ms frames, 250 pixels a second):

| Frame | `watch` in `Update` | `after_transforms` in `PostUpdate` |
|---|---|---|
| 11 (spawned in `OnEnter`) | −250 | −250 |
| 12 | −250 | −245 |
| 13 | −245 | −240 |
| 14 | −240 | −235 |

**`Update` always sees the place of the frame before.** That is right for game logic
("is the square past the line?") and wrong only if you need this frame's place to put
something exactly on it. For that, go after the transforms.

The first row shows one more thing: in the frame a tween is spawned it shows its start
and does not move yet.

### Ranks

Some jobs must run before others whatever a game used first: an animation poses a
character, then the mover walks it, then the camera follows, then the feet are put on
the ground. The engine gives those jobs a rank. The example proves one pair: the square
gets its rotation tween in frame 11 and a `Rotate` only in frame 20, so the tween's job
is on the list first; yet `Rotate` runs first, and the tween, which sets the rotation
outright, has the last word in every one of 41 frames:

From `examples/lifecycle/src/lib.rs`, lines 947-952:

```rust
        if rotates {
            // `Rotate` turns it and the tween sets its rotation. Whichever runs last
            // wins: the tween's job, although `Rotate` came to the game later.
            facts.turned += 1;
            facts.tween_last += (at.rotation == tween.get()) as u32;
        }
```

A game does not set ranks and cannot change them. What follows from them:

- Two things that write the same value (here: a `Rotate` and a rotation tween on one
  entity) do not add up: the later job wins. Use one.
- A `FollowCamera` sees where the character walked **this** frame, because characters
  rank before cameras.
- What you write in `Update` (a `MoveIntent`, a tween's target) is acted on in the same
  frame, because all jobs run after `Update`.

## Hits and overlaps

Overlaps are found by a late job, once every entity's place is known, so their messages
are for the next frame's `Update` ([Messages](messages.md#when-the-engines-messages-arrive)):

```text
frame 20   Input: press            asks for a star inside the catcher
           (after Update)          the engine finds the overlap
frame 21   Show: hits
             OverlapStarted, sent last frame
```

To read the message in the frame of the overlap, put the reader after the engine's late
jobs, by name:

From `examples/lifecycle/src/lib.rs`, lines 440-441:

```rust
                // After the engine has found this frame's overlaps.
                hits_now.after(Ps2Systems::LateJobs).after(after_transforms),
```

From `examples/lifecycle/src/lib.rs`, lines 990-992:

```rust
    if started.read().count() > 0 {
        log.note("PostUpdate: OverlapStarted this frame");
    }
```

The example has both readers, and its log of frame 20 ends with the new one's line:

```text
frame 20   Input: press            asks for a star inside the catcher
           ...
           PostUpdate: after transforms
           PostUpdate: OverlapStarted this frame
           Last
frame 21   Show: hits
             OverlapStarted, sent last frame
```

Each reader gets each message once, so two systems can read the same overlap, one in
each place. What such a late reader changes is drawn in this frame (drawing is in
`Last`), but a `Transform` it moves is not passed down to children until the next
frame, and the engine's lists for drawing (text, particles, lights) are already made.
For game logic, `Update` in the next frame is the simpler place.

When a frame of delay is too much **and** the answer must change what moves (a bullet),
ask the question yourself, in `Update`, with a ray or a sweep against the level
([Collision and movement](../collision.md)).

## A camera of your own

The engine's cameras are jobs and run after the characters. A camera you move in
`Update` sees the character where it was last frame: one frame behind, which shows as a
small lag at speed. Put it after the engine's jobs instead, by name, and before
transforms are passed down:

From `examples/lifecycle/src/lib.rs`, lines 435-439:

```rust
                // Where a camera of the game's own goes: after everything the engine
                // moves, before transforms are passed down to children.
                follow_mover
                    .after(Ps2Systems::Jobs)
                    .before(TransformSystems::Propagate),
```

From `examples/lifecycle/src/lib.rs`, lines 972-979:

```rust
fn follow_mover(
    movers: Query<&Transform, (With<Mover>, Without<Follower>)>,
    mut followers: Query<&mut Transform, With<Follower>>,
) {
    if let (Ok(mover), Ok(mut follower)) = (movers.single(), followers.single_mut()) {
        follower.translation = mover.translation;
    }
}
```

The example's follower stands in for a camera: it takes the place of the square that a
tween moves. In all 50 frames of the round it is exactly on the square when the frame
is drawn (a check), where a follower moved in `Update` would be 5 pixels behind.

## Ordering against the engine

`Ps2Systems` names the engine's own systems, so that a game's system can be put on one
side of them with `.before(..)` and `.after(..)`:

| Name | Schedule | The engine's system |
|---|---|---|
| `Ps2Systems::ReadInput` | `First` | Reads the controllers into the `Gamepad`s |
| `Ps2Systems::EarlyJobs` | `PreUpdate` | The early jobs: levels, tiles, the action map, the level flow; with `UiPlugin`, menus come after it |
| `Ps2Systems::Jobs` | `PostUpdate`, before `TransformSystems::Propagate` | The jobs: animations, `Rotate`, characters, tweens, timers, cameras |
| `Ps2Systems::LateJobs` | `PostUpdate`, after `TransformSystems::Propagate` | The late jobs: bones, overlaps, the lists for drawing |
| `Ps2Systems::Draw` | `Last` | Draws the frame |
| `Ps2Systems::Present` | `Last`, after `Draw` | Waits for the TV and shows the picture |

All of the example's uses, as they are added to the app:

From `examples/lifecycle/src/lib.rs`, lines 385-392:

```rust
        // On either side of the engine's reading of the controller.
        .add_systems(
            First,
            (
                pad_early.before(Ps2Systems::ReadInput),
                pad_read.after(Ps2Systems::ReadInput),
            ),
        )
```

From `examples/lifecycle/src/lib.rs`, lines 430-450:

```rust
        // Ordered against the engine's own work, by name.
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
        .add_systems(
            Last,
            (
                count_drawn.after(Ps2Systems::Draw),
                end_frame.after(Ps2Systems::Present),
            ),
        )
```

What the example measured with them:

| System | Ordered | What it saw |
|---|---|---|
| `pad_read` | `.after(Ps2Systems::ReadInput)` | START "just pressed" in frames 10, 30, 40 and 70: the frames it went down |
| `pad_early` | `.before(Ps2Systems::ReadInput)` | The same presses in frames 11, 31, 41 and 71: the `Gamepad` still held last frame's answer |
| `before_jobs` | `.before(Ps2Systems::Jobs)` | The square where `Update` saw it, in all 50 frames: nothing has moved yet |
| `follow_mover` | `.after(Ps2Systems::Jobs)` | The square where the tween put it in this frame |
| `hits_now` | `.after(Ps2Systems::LateJobs)` | The overlap of frame 20 in frame 20 |
| `count_drawn` | `.after(Ps2Systems::Draw)` | One quad drawn in frame 11, the frame it was spawned (`FrameStats` read in `First` says so a frame later) |
| `end_frame` | `.after(Ps2Systems::Present)` | The frame counted as shown, in every frame |

In `examples/doors` the system that moves the game's state along with the level flow is
ordered after the early jobs, so the state changes in the frame the phase does
([Levels in the cycle](levels.md#a-state-that-follows-the-level)):

From `examples/doors/src/lib.rs`, line 169:

```rust
        .add_systems(PreUpdate, follow.after(Ps2Systems::EarlyJobs))
```

Good to know:

- **A name means something only in its own schedule.** `.after(Ps2Systems::Jobs)` on a
  system in `Update` orders nothing (all of `Update` is before `PostUpdate` anyway).
- **They are names to order against, not sets to join.** `.in_set(Ps2Systems::Jobs)`
  and `configure_sets(.., Ps2Systems::Jobs.run_if(..))` do not compile: the engine's
  systems are not the game's to stop. To stop what the engine moves, stop the clock
  ([Pausing](pause.md)).
- **Inside a name the order is the engine's.** Characters walk before cameras, `Rotate`
  before tweens ([Ranks](#ranks)); a game cannot put a system between two jobs.
- **They cost nothing unused.** A game that names none has no code for them; the names
  stand for systems the engine has anyway.
- **Without an order, nothing is promised**, as everywhere in Bevy: a system in
  `PostUpdate`, `First` or `Last` that names no side may run before or after the
  engine's. So: **`Update` for nearly everything; the other schedules only with a name
  from this table (or `TransformSystems::Propagate`) to stand against.** (The examples
  put their `checks` in `First` without an order. They only read.)

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Take `.after(TransformSystems::Propagate)` off `after_transforms` | Two checks fail: "the tween moved the square after Update" and "after transforms, the GlobalTransform is this frame's". In the run that was tried Bevy put the system before the engine's jobs, so it saw the square where `Update` had left it and last frame's `GlobalTransform`. Without an order there is no promise either way |
| Take `.after(Ps2Systems::Jobs)` off `follow_mover` | The check "a follower placed after Ps2Systems::Jobs is on the square in every frame, not one behind" fails: Bevy ran it before the tween's job, and the follower trailed the square by a frame |
| Take `.after(Ps2Systems::ReadInput)` off `pad_read` | The check "after Ps2Systems::ReadInput a press is seen in its frame" fails: START is seen in frames 11, 31, 41 and 71, a frame after each press, the same as the system placed before the read |
| Take `.after(Ps2Systems::LateJobs)` off `hits_now` | In the run that was tried, nothing changed: all 35 checks pass, and the overlap of frame 20 was still read in frame 20. Bevy chose that order; only the name promises it |
| Take `clock.pause()` out of the pause (`pause_clock`) | Six checks fail. The game's own rules stop (they are tied to the state), but the engine's jobs go on: the square slides on across the pause screen and the catcher keeps turning (0.82 radians at the end instead of 0.62). The engine's jobs follow `Time`, not your states |
| Put a `Rotate` and a rotation tween on one entity (the example does) | The entity turns only as the tween says: the tween's job runs after `Rotate` and overwrites it. The catcher, with only a `Rotate`, turns 0.62 radians in the same time |

## Common mistakes

- **Reading the result of the engine's movement in `Update`.** It is last frame's.
- **Fighting a job.** Setting `transform.translation` in `Update` on an entity that a
  tween or a `MoveIntent` also moves: the job runs later and wins.
- **Waiting for an overlap in `Update` in the frame of the spawn.** It comes a frame
  later there; a reader after `Ps2Systems::LateJobs` gets it in the same frame.
- **Ordering against a name from another schedule.** It compiles and does nothing.
- **Putting drawing code somewhere.** There is none: components are drawn.

## Used in

Every example in which `Ps2Systems`, `TransformSystems` or `PostUpdate` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`doors`](../levels/flow.md#the-doors-example) | `Ps2Systems` at `examples/doors/src/lib.rs` line 169 | Follows the level's phase in the frame it changes |
| [`lifecycle`](example.md#the-lifecycle-example) | `Ps2Systems` at `examples/lifecycle/src/lib.rs` line 389; `TransformSystems` at line 428; `PostUpdate` at line 427 | Marks systems before and after the engine's jobs |
| [`slots`](../saves/slots-settings-autosave.md#the-slots-example) | `PostUpdate` at `examples/slots/src/lib.rs` line 199 | Reads the slots after `Update` |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Ps2Systems` at `examples/thicket/tests/guide.rs` line 59; `PostUpdate` at line 59 | A rule of your own from the guide: `lose_hearts` runs after `Ps2Systems::LateJobs`, when the frame's hits are all there |

In `examples/lifecycle` the checks to read are "the tween moved the square after
Update", "after transforms", "Rotate runs before tweens", "what a state's OnEnter
spawns is drawn in that frame", and the five that begin "after Ps2Systems::" or "before
Ps2Systems::". Every other example lives in `Update` and needs none of these names:
[`examples/motor`](../../examples/motor/src/lib.rs) moves characters by `MoveIntent`
with a camera that follows, without ordering anything.

## What it costs

- Console status: **built for the console, not run on one yet**. `examples/lifecycle`
  passes its 35 checks on a PC and in a browser and links for the console (2304 KiB of
  the 4096 KiB a program may have).
- The names cost nothing unused: a game that orders against none has no code for
  them. When they were added, `hello`, `quads` and `rally` stayed byte for byte the
  size they were, on the web and for the console (`CHANGELOG.md`).

## Related

- [Reference: `Ps2Systems`](../reference.md#ps2systems) and
  [when the engine's work runs in a frame](../reference.md#when-the-engines-work-runs-in-a-frame),
  by component.
- [How Bevy runs on a PS2: 2. Bevy on the console](../inside/bevy-on-the-console.md):
  the same frame from the engine's side.
- [Input](../input.md), [Collision and movement](../collision.md),
  [Time, tweens and random numbers](../time.md): the things the engine does in each
  place.
