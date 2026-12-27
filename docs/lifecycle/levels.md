# Levels in the cycle

A level takes several frames to arrive. This page says what a game's systems see in
each of them, and where the code goes that must run **once when a level starts**. In
Godot this is `change_scene_to_file` and the new scene's `_ready`; here it is one call,
a message, and (if you like) a state.

Part of [How a game runs](README.md). Shown by `examples/doors`. Everything about
levels themselves (making them, switching and unloading, spawn points, loading
screens) is in [Levels and loading](../levels.md); this page is only about *when*.

## The smallest one

From `examples/lifecycle/tests/pages.rs`, lines 248-265:

```rust
fn main() {
    App::new()
        .add_plugins((Ps2Plugin, LevelFlowPlugin))
        .add_systems(Startup, setup)
        .add_systems(Update, arrive)
        .run();
}

fn setup(mut levels: ResMut<Levels>) {
    levels.switch_to("Hall");            // ask; nothing is loaded yet
}

/// Runs its loop once for each level that arrives.
fn arrive(mut loaded: MessageReader<LevelLoaded>, mut commands: Commands) {
    for level in loaded.read() {
        commands.spawn((Enemy, ChildOf(level.root)));   // goes when the level goes
    }
}
```

`switch_to` only notes the wish. The engine does the work at the start of the following
frames, before the game's `Update`, a part each frame, so that a loading screen can
move meanwhile. `arrive` runs in the same frame the level appears.

## Runs when

Measured on `examples/doors` (two small levels; the first is asked for in `Startup`).
The columns are what a system in `Update` saw in that frame:

| Frame | `levels.scene()` | `LevelPhase` | The game's state | What happened |
|---|---|---|---|---|
| 0 | `None` | `Loading` | `Loading` | `setup` asked for the level in `Startup`; the level flow saw it in `PreUpdate` |
| 1 to 3 | `None` | `Loading` | `Loading` | The level is read a part a frame, in `PreUpdate` |
| 4 | **the level** | `FadingIn` | `Arriving` | All in `PreUpdate`: the level was spawned, things were put on their spawn points, `LevelLoaded` was written. `levels.just_loaded()` is true in this one frame, and **`arrive` reads `LevelLoaded` in it** |
| 5 | the level | `Idle` | `Playing` | `OnEnter(Game::Playing)` ran before `Update`. (The example's first level comes in without a fade, so `FadingIn` lasted one frame.) A system that runs only in `Game::Playing` reads `LevelLoaded` now |
| 6 | the level | `Idle` | `Playing` | |

Three things to take from it:

- **`LevelLoaded` is read in the very frame the level's entities appear.** The level
  flow is one of the engine's early jobs: it runs in `PreUpdate`, after `Levels` has
  done its part of the frame ([The engine's place in the frame](engine.md)). When the
  message is read, things with a `PlaceAtSpawn` are already on their spawn points:
  there is no frame in which the level is there and nothing is placed.
- **The phase never changes in the middle of `Update`.** It changes in `PreUpdate`.
- **The game's state changes in the frame the phase does** (`FadingIn` and `Arriving`
  in frame 4; `Idle` and `Playing` in frame 5). The state follows by a message, and the
  system that reads it is ordered after the level flow in the same `PreUpdate`: see
  `follow` below. In none of the 418 frames of the example's walk is the state another
  than the one that goes with the phase (a check).
- **`LevelLoaded` waits for its readers.** Other messages are gone after two frames
  ([Messages](messages.md#how-long-a-message-lives)); this one stays until its level
  goes. A system that runs only while the game plays, and so first runs a frame or
  more after the level arrived, still reads it, once.

Leaving through a door runs the same in reverse first: `Idle` → `FadingOut` (the fade)
→ `Loading` → `FadingIn` → `Idle`, with `LevelExitTaken` and `LevelUnloaded` written on
the way ([Reference: the level flow](../reference.md#levelphase)).

## A state that follows the level

`examples/doors` gives the game a state of its own and lets it follow the phase. Then
everything from [States](states.md) works for levels too: `OnEnter`, `in_state`,
`DespawnOnExit`.

From `examples/doors/src/lib.rs`, lines 74-87:

```rust
/// The game's own state machine. The engine knows nothing of it: [`follow`] moves it
/// along with the level flow's phase.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    /// A level is coming in.
    #[default]
    Loading,
    /// The level is in and the screen is clearing.
    Arriving,
    /// The player walks.
    Playing,
    /// A door was taken and the screen is going dark.
    Leaving,
}
```

From `examples/doors/src/lib.rs`, lines 246-256:

```rust
/// The game's state follows the level flow: one arm for each phase.
fn follow(mut changes: MessageReader<LevelPhaseChanged>, mut next: ResMut<NextState<Game>>) {
    for change in changes.read() {
        next.set(match change.to {
            LevelPhase::FadingOut => Game::Leaving,
            LevelPhase::Loading => Game::Loading,
            LevelPhase::FadingIn => Game::Arriving,
            LevelPhase::Idle => Game::Playing,
        });
    }
}
```

From `examples/doors/src/lib.rs`, lines 169-180:

```rust
        .add_systems(PreUpdate, follow.after(Ps2Systems::EarlyJobs))
        .add_systems(OnEnter(Game::Loading), loading_word)
        .add_systems(OnEnter(Game::Playing), begin_play)
        .add_systems(
            Update,
            (
                arrive,
                (walk, roll, greet).run_if(in_state(Game::Playing)),
                note,
                hud,
            ),
        )
```

Line by line:

- `follow` is in `PreUpdate`, where the level flow also runs, and
  `.after(Ps2Systems::EarlyJobs)` puts it after the level flow
  ([Ordering against the engine](engine.md#ordering-against-the-engine)). States
  change between `PreUpdate` and `Update`
  ([States: when does the change happen](states.md#when-does-the-change-happen)), so
  the state changes in the same frame as the phase. Without the order Bevy may run
  `follow` first, and then every change comes a frame late.
- `loading_word` spawns the word LOADING with `DespawnOnExit(Game::Loading)`: the
  loading screen builds and clears itself.
- `walk` and `roll` run only in `Game::Playing`: nobody moves while a level is on its
  way.
- `arrive` has **no** condition: it sets the level up in the frame it appears, behind
  the loading screen.
- `greet` runs only in `Game::Playing`, and still gets every `LevelLoaded`:

From `examples/doors/src/lib.rs`, lines 307-313:

```rust
/// Runs only while the game plays, two frames after the level arrived: its
/// `LevelLoaded` is still there to read, once.
fn greet(mut loaded: MessageReader<LevelLoaded>, mut log: ResMut<Log>) {
    for level in loaded.read() {
        log.greeted.push(level.level.clone());
    }
}
```

## Where does "once per level" go?

| Place | Runs | Good for |
|---|---|---|
| A reader of `LevelLoaded` in `Update` | Once for each level, in the frame the level appears, while the screen is still covered | Spawning what the level needs (as children of `level.root`), counting, starting music |
| A reader of `LevelLoaded` behind `run_if(in_state(Game::Playing))` | Once for each level, in the first frame of play in it | What should happen when the player gets control, and needs the level's `scene` or `root` |
| `OnEnter(Game::Playing)` (a state that follows the phase) | Each time play begins: after every level change, when the screen is clear | Showing the level's name, starting a timer, giving control back |
| `if levels.just_loaded()` in an `Update` system | In the same frame as the message, without a message to register: things are on their spawn points already | A game that calls `switch_to` itself and does not use the level flow (`examples/levels`) |
| `Startup` | Once for the game | What outlives every level: the player, the camera, the HUD |

What a level's own file spawns goes with the level by itself. What the game spawns for
a level goes with it only as a child of the level's root (`ChildOf(level.root)`) or
with a `DespawnOnExit` of a state that ends when the level does.

## Try changing

Each row was tried on `examples/doors` (`./x pc doors --test`).

| Change | What happens |
|---|---|
| Take `.after(Ps2Systems::EarlyJobs)` off `follow` | In the run that was tried Bevy ran `follow` before the level flow: every change of state came a frame after its phase (14 frames out of step in the walk), and the check "the state changed in the very frame the phase did" fails. The others pass |
| Move `follow` from `PreUpdate` to `Update` | The same 14 frames out of step: in `Update` it reads the change in the same frame, but the state is entered at the start of the next |
| Give `arrive` the condition `run_if(in_state(Game::Playing))` | `arrive` still reads every `LevelLoaded`, a frame later than before: in the first frame of play, so each level has its cart from then on. (The example counts arrivals in `OnEnter(Game::Playing)`, which now runs before `arrive`, so its scripted walk goes one door further before the checks run and most of them fail: its bookkeeping, not the level flow.) Before 0.13 the message was gone by then and `arrive` never ran its loop |
| Leave `LevelFlowPlugin` out | Nothing changes in this example (all 16 checks pass): its `PlaceAtSpawn` and `LevelExit` components make the messages when they are first used. A game that reads the messages and uses neither component needs the plugin |

## Common mistakes

- **Using the level in the frame after `switch_to`.** It takes frames. Wait for the
  message.
- **Spawning for a level without tying it to the level.** It stays into the next one.
- **Gating a reader of `LevelUnloaded`, `LevelExitTaken` or `LevelPhaseChanged` by a
  state.** Those live two frames like any message; a reader that does not run in them
  never sees them. Only `LevelLoaded` waits.
- **Reading `LevelLoaded` in a system that first runs long after.** It gets the
  message of the level in play then, however long ago that arrived. That is what the
  message is for; a reader that should only see arrivals from now on reads and ignores
  once.
- **Asking for the first level in `OnEnter` of the first state and expecting resources
  from `Startup`.** The first state is entered before `Startup`
  ([Startup systems](startup.md)).

## See it in

- [`examples/doors`](../../examples/doors/src/lib.rs): `follow`, `arrive`, `greet`,
  `begin_play`, and checks that the player is on its spawn point when `LevelLoaded` is
  read.
- [`examples/levels`](../../examples/levels/src/lib.rs): `switch_to` with a loading
  bar, without the level flow.
- [`examples/gleamway`](../../examples/gleamway/src/lib.rs): a whole game in two levels.
- [Levels](../levels.md): the guide.
