# The engine's place in the frame

A game's systems are not alone in the frame. The engine reads the controller before
them, moves things after them, and draws at the end. This page says where each of those
falls, and so **where your system goes for each need**. In Godot the engine's work is
hidden between `_process` calls; here it sits in the same schedules as your code, and
you can see it.

Part of [How a game runs](README.md). Shown by `examples/lifecycle`.

## The short answer

| I want to | Put the system in | Why |
|---|---|---|
| Read the controller | `Update` (or `PreUpdate`, to change a [state](states.md) in this frame) | The engine read it in `First` |
| Move the character | `Update`: write a `MoveIntent`, or call `Character::walk` | With a `MoveIntent` the engine walks the character after `Update`, before its cameras |
| Move anything else by hand | `Update`: change its `Transform` | It is drawn where you put it, in this frame |
| Start a tween, an animation, a timer | `Update` or a state's `OnEnter` | The engine moves them on after `Update` |
| React to a hit, an overlap, a trigger | `Update`, reading `OverlapStarted` | The engine writes it after `Update`: you read it in the next frame |
| React to "landed", "jumped", an animation's event | `Update`, reading the message | The same: next frame |
| React to "level loaded", a phase of the level flow, a menu's choice | `Update`, reading the message | The engine writes these **before** `Update` (in `PreUpdate`): you read them in the same frame |
| Place a camera after movement | Use the engine's cameras (`FollowCamera` and the others): they run after the characters have moved | For a camera of your own, see [below](#a-camera-of-your-own) |
| See where things are **after** the engine moved them this frame | `PostUpdate`, `.after(TransformSystems::Propagate)` | Every `Transform` and `GlobalTransform` is this frame's there |
| Draw something | Nothing to call: spawn an entity with a `Quad`, `Sprite`, `Text`, `Mesh3d` | The engine draws every such entity in `Last` |

## The engine's work, in order

From the engine's code ([`lib.rs`](../../crates/bevy_ps2/src/lib.rs),
[`jobs.rs`](../../crates/bevy_ps2/src/jobs.rs)), with what `examples/lifecycle` checks
marked ✔.

| Schedule | The engine | Checked |
|---|---|---|
| `First` | Moves `Time` on by the frame. Reads both controller ports; makes the `Gamepad` entities the first time. Drops messages older than a frame | ✔ no `Gamepad` in `Startup`, one in the first `Update`; ✔ a button is "just pressed" for exactly one frame |
| `PreUpdate` | *Early jobs*: `Levels` unloads and loads a part of a level; `Tiles` loads and gives back tiles; the action map is worked out; and after all of those the level flow: doors taken, the phase, things put on spawn points, `LevelLoaded` and its other messages. As a level (or any scene) is spawned: each object's property components are inserted, then each object's [kind](objects.md#kinds-the-_ready-of-an-object-made-in-blender) is set up (`Kind::setup`, and the hooks of what it returns), then `Ready` is written for the scene, all before `LevelLoaded`. With `UiPlugin`: menus, the fade and the text box move on | ✔ in `examples/doors`: `LevelLoaded` is read in `Update` of the frame the level appears, with the traveller on its spawn point; ✔ in `examples/workflow`: a lamp's kind is set up after `First` and before `Update` of that frame, and `Added<Lamp>`, `Ready` and `LevelLoaded` are all read in its `Update` |
| *(state changes, `FixedUpdate`, `Update`: the game's)* | Nothing | |
| `PostUpdate`, first | *Jobs*, in this order: **1.** animations pose objects (`AnimationPlayer`) · **2.** `Rotate` turns them · **3.** characters with a `MoveIntent` walk · **4.** everything else, in the order the game first used each: tweens, `Delay`, `Cooldown`, sprite animations, animation blends and layers, bone attachments, the cameras · **5.** what corrects a finished pose: `FootIk`, `HandIk`; and `Rope`s, whose pins are then where this frame put what holds them | ✔ a tween moves after `Update`; ✔ `Rotate` runs before a tween although the tween came to the game first |
| `PostUpdate`, then | Transforms are passed down from parents to children: every `GlobalTransform` is set | ✔ after it, the `GlobalTransform` is this frame's |
| `PostUpdate`, last | *Late jobs*: first, meshes are bent to their bones (`Skin`) and, in a game with a draw distance, the list of what is not drawn is emptied; then collider overlaps are found and their messages written, sounds in the world are placed, and the lists for drawing are made (billboards, copies, `Lod`, tile maps, text, particles, shadows, lights, fog, sky), the cameras' shake and blends; after all of them a `DrawDistance` or `DrawWithin` takes out of this frame's drawing what is too far away (it stays spawned, and moves and collides as before) | ✔ `OverlapStarted` is read in `Update` the frame after |
| `Last` | Draws the frame, plays its sound, waits for the TV, shows the picture; drives the controllers' motors | ✔ what `Update` or `OnEnter` spawned is drawn in the same frame |

A job is on the engine's list only in a game that uses its component: a game with no
tween has no tween job ([Program size](../inside/program-size.md#2-the-fix-features-become-jobs)).
The same table by component is in the
[reference](../reference.md#when-the-engines-work-runs-in-a-frame).

## Input

The controller is read once, at the start of the frame. From then on every system of
the frame sees the same answer:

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

```rust
        // The engine moves these after `Update`, every frame.
        Tween::translate(left, right, 2.0).repeat(Repeat::PingPong),
        Tween::rotate(Quat::IDENTITY, Quat::from_rotation_y(1.0), 2.0).repeat(Repeat::PingPong),
```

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
are for the next frame's `Update` ([Messages](messages.md#the-engines-messages-come-a-frame-later)):

```text
frame 20   Input: press            asks for a star inside the catcher
           (after Update)          the engine finds the overlap
frame 21   Show: hits
             OverlapStarted, sent last frame
```

When a frame of delay is too much (a bullet), ask the question yourself, in `Update`,
with a ray or a sweep against the level ([Collision and movement](../collision.md)).

## A camera of your own

The engine's cameras are jobs and run after the characters. A camera you move in
`Update` sees the character where it was last frame: one frame behind, which shows as a
small lag at speed. Putting your system in `PostUpdate` does not fix that by itself (see
the next section). The reliable ways today: use `FollowCamera` (and `CameraPriority`,
`CameraBlend` for the rest, [Cameras](../camera.md)); or move the character yourself in
`Update` with `Character::walk` instead of a `MoveIntent`, and place the camera in a
system chained after that one.

## What a game cannot order against

The engine's own systems and job lists have no public names, so a game cannot write
`.before(..)` or `.after(..)` against them. What you can name is Bevy's
`TransformSystems::Propagate`. That leaves four places where the order is **open**:

| Where | What is not promised |
|---|---|
| A game system in `PostUpdate` with no order, or `.before(TransformSystems::Propagate)` | Whether it runs before or after the engine's jobs (tweens, movers, cameras) |
| A game system in `PostUpdate`, `.after(TransformSystems::Propagate)` | Whether it runs before or after the late jobs (overlaps, lists for drawing). Places are this frame's either way |
| A game system in `PreUpdate` | Whether it runs before or after the engine's early jobs. A reader of the level flow's messages there gets them in the same frame or the next (measured in `examples/doors`: the next) |
| A game system in `First` or `Last` | Whether it runs before or after the controller is read, or the frame is drawn |

So: **`Update` for nearly everything; `PostUpdate` after `Propagate` only to read this
frame's places; nothing in `First` and `Last` that changes what is drawn or reads
"just pressed".** (The examples put their `checks` in `First`. They only read.)

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Take `.after(TransformSystems::Propagate)` off `after_transforms` | In the run that was tried, nothing changed: all 29 checks pass, the system still ran after the transforms. Bevy chose that order; nothing promises it for the next build |
| Move `hits` from `Update` to `PostUpdate`, chained after `after_transforms` | The overlap of frame 20 is still read in frame 21. The system ran before the engine's late jobs, which find the overlaps. A game has no place in the frame that is promised to come after them: read the engine's messages in `Update`, next frame |
| Take `clock.pause()` out of the pause (`pause_clock`) | The game's own rules stop (they are tied to the state), but the engine's jobs go on: the square slides on across the pause screen and the catcher keeps turning (0.82 radians at the end instead of 0.62). The engine's jobs follow `Time`, not your states |
| Put a `Rotate` and a rotation tween on one entity (the example does) | The entity turns only as the tween says: the tween's job runs after `Rotate` and overwrites it. The catcher, with only a `Rotate`, turns 0.62 radians in the same time |

## Common mistakes

- **Reading the result of the engine's movement in `Update`.** It is last frame's.
- **Fighting a job.** Setting `transform.translation` in `Update` on an entity that a
  tween or a `MoveIntent` also moves: the job runs later and wins.
- **Waiting for an overlap in the frame of the spawn.** It comes a frame later.
- **Putting drawing code somewhere.** There is none: components are drawn.

## See it in

- [`examples/lifecycle`](../../examples/lifecycle/src/lib.rs): `watch`,
  `after_transforms`, `hits`; the checks "the tween moved the square after Update",
  "after transforms", "Rotate runs before tweens", "what a state's OnEnter spawns is
  drawn in that frame".
- [`examples/motor`](../../examples/motor/src/lib.rs): characters moved by `MoveIntent`
  with a camera that follows.
- [`examples/tweens`](../../examples/tweens/src/lib.rs),
  [`examples/bumps`](../../examples/bumps/src/lib.rs): tweens and timers; overlaps and
  triggers.
- [How Bevy runs on a PS2: 2. Bevy on the console](../inside/bevy-on-the-console.md):
  the same frame from the engine's side.
