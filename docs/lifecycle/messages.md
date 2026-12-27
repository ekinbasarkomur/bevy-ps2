# Messages and observers

How does one system tell another that something happened? Not by calling it: systems do
not know each other. One **writes a message**, and whoever cares **reads** it. In Godot
this is a signal, with one difference: a signal calls its listeners at once, a message
waits until the reading system's turn comes. When you do want "at once", there is the
**observer**.

Part of [How a game runs](README.md). Shown by `examples/lifecycle`.

| | Message | Observer |
|---|---|---|
| Sent with | `writer.write(Caught)` | `commands.trigger(Scored)` |
| Received by | Any system with a `MessageReader<Caught>`, when that system runs | A function added with `.add_observer(cheer)`, when the command is carried out |
| How many receivers | Any number; each reads every message once | Any number |
| When | The same frame if the reader runs after the writer, else the next frame | Right away, in the middle of the frame |
| Use it for | Nearly everything: "a coin was caught", "the player died", "a level arrived" | Reactions that must not wait, and reacting to a component being added |

(These are Bevy 0.20's names. Older Bevy texts call a message an *event*, with
`EventReader` and `EventWriter`; in 0.20 "event" means what an observer gets.)

## The smallest one

```rust
#[derive(Message)]
struct Caught;

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(Score::default())
        .add_message::<Caught>()                   // once, for each message type
        .add_systems(Update, (catch, cheer).chain())
        .run();
}

fn catch(mut caught: MessageWriter<Caught>) {
    caught.write(Caught);
}

fn cheer(mut caught: MessageReader<Caught>, mut score: ResMut<Score>) {
    for _ in caught.read() {
        score.0 += 1;
    }
}
```

A message is a plain struct; it can carry fields (`struct Hit { who: Entity, damage: u32 }`).
`caught.read()` gives the messages this system has not seen yet, each exactly once.

## The rule: same frame or next frame

**A reader that runs after the writer gets the message in the same frame. A reader that
runs before the writer gets it in the next frame.** Nothing is lost either way, as long
as the reader runs every frame.

`examples/lifecycle` has one writer and two readers, on purpose on both sides of it:

```rust
                (early_reader, press).chain().in_set(Order::Input),
                (
                    count,
                    welcome,
                    twinkle.run_if(any_with_component::<Star>),
                    half_seconds,
                )
                    .chain()
                    .in_set(Order::Rules),
```

`press` writes `Caught`. `early_reader` is chained before it, `count` is in the set
after it:

```rust
/// `Order::Input`, before [`press`]: it reads what [`press`] wrote, a frame late.
fn early_reader(
    mut caught: MessageReader<Caught>,
    new: Query<(), Added<Star>>,
    mut log: ResMut<Log>,
) {
    log.note("Input: early_reader");
    if caught.read().count() > 0 {
        log.note("  reads the Caught of last frame");
    }
```

✕ is pressed in frame 20. The log of frame 20:

```text
Input: early_reader
Input: press
  writes Caught, asks for a Star
  ...
Rules: count
  reads Caught the frame it was sent
```

and of frame 21:

```text
Input: early_reader
  reads the Caught of last frame
  Added<Star>: last frame's star
Input: press
Rules: count
```

Both got the message, once each. `count` got it in frame 20, `early_reader` in frame 21.
So when a frame of delay matters (a score, a sound, a state change), **order the reader
after the writer**: [Update systems](update.md#order-nothing-is-promised-unless-you-say-it).

## How long a message lives

A message can be read in the frame it was written and in the frame after. Then Bevy
drops it. A reader that runs every frame never notices. One that does not run for a
while (behind a `run_if`) misses what was written meanwhile. The example has such a
reader: `late_reader` reads `Caught` for the first time when the game is over.

```rust
fn late_reader(
    game: Res<State<Game>>,
    mut done: Local<bool>,
    mut caught: MessageReader<Caught>,
    mut facts: ResMut<Facts>,
) {
    if *game.get() != Game::Over || *done {
        return;
    }
    *done = true;
    facts.late_reader = caught.read().count();
}
```

Three `Caught` were written, in frames 20, 50 and 60. It gets **one**: the one from
frame 60, the frame before (a check).

If something must not be missed, do not keep it in a message: change a resource or a
component (the score itself), which stays until someone changes it again.

## The engine's messages come a frame later

The engine writes its own messages (`OverlapStarted`, `Landed`, `AnimationEvent`,
`LevelLoaded`, `MenuChosen`). Most are written by its jobs, which run **after**
`Update`, so a system in `Update` reads them in the **next** frame. In the example the
star appears in frame 20, the engine finds that it overlaps the catcher late in frame
20, and `hits` reads the message in frame 21:

```rust
/// `Order::Show`: the engine looks for overlaps after `Update`, so its message about
/// the star that landed in the catcher is read here a frame after the star appeared.
fn hits(mut started: MessageReader<OverlapStarted>, mut log: ResMut<Log>) {
    log.note("Show: hits");
    if started.read().count() > 0 {
        log.note("  OverlapStarted, sent last frame");
    }
}
```

One consequence, also in the example: the third star is spawned in frame 60 and
despawned by the state change at the start of frame 61, and its `OverlapStarted` is
read later in frame 61. **A message can name an entity that is gone.** Look entities
up with `query.get(entity)` and skip the ones that are not there.

The exceptions are what the engine does **before** `Update`, in `PreUpdate`: its
menus, fade and text box ([Menus](../ui.md)), and the level flow. `LevelLoaded`,
`LevelUnloaded`, `LevelExitTaken` and `LevelPhaseChanged` are read by a system in
`Update` in the same frame; in `examples/doors`, `LevelLoaded` is read in the frame
the level appears ([Levels in the cycle](levels.md#runs-when)).

## Observers: at once

An observer is a function tied to an event. It runs when the event is triggered, not in
a schedule:

```rust
/// An event for an observer: "the score went up". The observer runs when the command
/// that triggers it is carried out, not when a schedule comes round to it.
#[derive(Event)]
struct Scored;
```

```rust
/// An observer of the game's own event.
fn cheer(_: On<Scored>, mut log: ResMut<Log>) {
    log.note("  observer: On<Scored>");
}
```

It is added with `.add_observer(cheer)` and triggered from `count` with
`commands.trigger(Scored)`. In the log it sits between `count` and the next system:

```text
Rules: count
  reads Caught the frame it was sent
  observer: On<Scored>
Rules: welcome
```

Bevy also triggers events itself when components come and go: `On<Add<Star>>` runs for
every `Star` put on an entity ([Setup and teardown of one object](objects.md)). The
engine uses one such observer: when an object from Blender gets its `Properties`, the
components you registered for them are added
([Your own properties as components](../BLENDER.md#your-own-properties-as-components)).

Prefer messages. An observer runs in the middle of someone else's work, so its place in
the frame is wherever the trigger happened to be, which is harder to reason about than
"`count` runs in the set `Rules`".

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Put `count` before `press` (write the message after the reader runs) | `count` reads each `Caught` in the frame after the press. The score and the end of the game come one frame later (the last screen in frame 62 instead of 61) |
| Take `.add_message::<Caught>()` off the app | The program stops in the first frame: "Parameter ...::messages failed validation: Message not initialized" |
| Write a `Caught` in frames 3 and 9, on the title, where `count` does not run | `count` first runs in frame 11 and gets neither: the one from frame 9 was dropped at the start of frame 11. The score stays 0 |
| Write a `Caught` in frame 33, while the game is paused with its clock stopped | `count` runs again in frame 40, seven frames later, and **does** get it. Bevy drops old messages only in frames in which `FixedUpdate` ran, and a paused clock stops `FixedUpdate`. So a pause keeps messages alive; do not rely on either |
| Read `OverlapStarted` in `PostUpdate`, after `TransformSystems::Propagate` | See [The engine's place in the frame](engine.md#try-changing): there is no promised order between that system and the engine's job that writes the message |

## Common mistakes

- **Forgetting `.add_message::<T>()`.** The program stops at the first frame.
- **A reader behind a `run_if`** that misses messages while it does not run.
- **Reading the same message type twice in one system** with two readers and expecting
  each to get half. Every reader gets everything.
- **Expecting the engine's message in the frame of its cause.** It comes in the next
  `Update`.
- **Keeping an `Entity` from a message for later** without checking that it still
  exists.

## See it in

- [`examples/lifecycle`](../../examples/lifecycle/src/lib.rs): `Caught`, `press`,
  `count`, `early_reader`, `late_reader`, `Scored`, `cheer`, `hits`; the checks "a
  star", "the frame after: the system before the writer" and "a reader that first read
  when the game was over".
- [`examples/doors`](../../examples/doors/src/lib.rs): four engine messages read by one
  system.
- [`examples/motor`](../../examples/motor/src/lib.rs): `Jumped` and `Landed` counted.
- [Bevy in brief: messages](../bevy-in-brief.md#messages).
