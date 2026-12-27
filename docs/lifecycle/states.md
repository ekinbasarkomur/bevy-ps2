# States

A **state** says which part of the game is on: the title screen, the game, the
game-over screen. It gives you three things: code that runs **once when a part begins**
(`OnEnter`), code that runs **once when it ends** (`OnExit`), and systems that run
**only while it is on** (`in_state`). In Godot this is changing the scene, with
`_enter_tree` and `_exit_tree`.

Part of [How a game runs](README.md). Shown by [`examples/lifecycle`](example.md). The
two-paragraph version is in
[Bevy in brief: states](../bevy-in-brief.md#states-one-screen-at-a-time); this page is
the whole of it.

## The smallest one

States are Bevy's own crate `bevy_state`, which a game adds to its `Cargo.toml` (the
engine itself does not use it):

```toml
bevy_state = { version = "0.20", default-features = false, features = ["bevy_app", "critical-section"] }
```

From `examples/lifecycle/tests/pages.rs`, lines 107-131:

```rust
use bevy_state::prelude::*;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Title,
    Playing,
}

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .init_state::<Game>()                              // begins in Game::Title
        .add_systems(OnEnter(Game::Playing), start_round)  // once, when play begins
        .add_systems(Update, start.run_if(in_state(Game::Title)))
        .add_systems(Update, play.run_if(in_state(Game::Playing)))
        .run();
}

/// On the title: START begins the game.
fn start(gamepads: Query<&Gamepad>, mut next: ResMut<NextState<Game>>) {
    if gamepads.iter().any(|pad| pad.just_pressed(GamepadButton::Start)) {
        next.set(Game::Playing);
    }
}
```

The state is an ordinary `enum`. `#[default]` marks the one the game begins in.
`next.set(..)` **asks** for a change; Bevy makes it at one fixed moment of the frame.

## Runs when

| Written as | Runs |
|---|---|
| `OnEnter(Game::Playing)` | Once, each time the state becomes `Playing`. For the first state: in the first frame, before `Startup` |
| `OnExit(Game::Playing)` | Once, each time the state stops being `Playing` |
| `OnTransition { exited: Game::Title, entered: Game::Playing }` | Once, each time the state goes from exactly this one to exactly that one; between the exits and the enters |
| `Update, play.run_if(in_state(Game::Playing))` | Every frame while the state is `Playing` |
| `Update, hud.run_if(not(in_state(Game::Title)))` | Every frame while it is anything else |
| `Res<State<Game>>` in any system | No schedule: `state.get()` reads the state where an `if` is enough |

## When does the change happen?

This is the one thing to learn by heart. **States change at one moment of the frame:
after `PreUpdate`, before `FixedUpdate` and `Update`.** `next.set(..)` only leaves a
note for that moment.

- A state asked for in **`Update`** (or later) is there in the **next** frame.
- A state asked for in **`PreUpdate`** (or `First`) is there in the **same** frame: its
  `OnEnter` runs, and this frame's `Update` already runs in the new state.

`examples/lifecycle` does both. START on the title is read in `Update`:

From `examples/lifecycle/src/lib.rs`, lines 725-740:

```rust
/// `Update`, only while [`Menus`] is there: START goes on. The state asked for here is
/// there in the next frame.
fn menus(
    gamepads: Query<&Gamepad>,
    game: Res<State<Game>>,
    mut next: ResMut<NextState<Game>>,
    mut log: ResMut<Log>,
) {
    log.note("Update: menus (in_state(Menus))");
    if pressed(&gamepads, GamepadButton::Start) {
        log.note("  START: asks for the next state");
        next.set(match game.get() {
            Game::Title => Game::Playing,
            _ => Game::Title,
        });
    }
```

The recording presses START in frame 10. The log of frame 10: the state is asked for,
and the frame goes on as a title frame.

```text
First
PreUpdate
  START went down this frame
FixedUpdate
Update: always
Update: menus (in_state(Menus))
  START: asks for the next state
Show: hits
PostUpdate: after transforms
Last
```

Frame 11: the change, then `Update` in the new state (the `Input:` and `Rules:` systems
have a `run_if` for play).

```text
First
PreUpdate
OnExit(Menus)
OnExit(Game::Title)
OnTransition(Title -> Playing)
OnEnter(Game::Playing)
OnEnter(Play::Running)
FixedUpdate
Update: always
Input: early_reader
Input: press
Rules: count
Rules: welcome
Show: hits
PostUpdate: after transforms
Last
```

The order inside the change is fixed: **every `OnExit`, then `OnTransition`, then every
`OnEnter`**. (`Menus` and `Play` are a computed state and a sub-state of `Game`: see
[Sub-states and pausing](pause.md). States that hang on another exit before it and
enter after it.)

The pause button of the same example is read in `PreUpdate`, and the pause is there in
the very frame START goes down: [Sub-states and pausing](pause.md#the-pause-button).

## `OnEnter` and `OnExit` in the example

From `examples/lifecycle/src/lib.rs`, lines 352-353:

```rust
        .add_systems(OnEnter(Game::Playing), start_round)
        .add_systems(OnExit(Game::Playing), end_round)
```

From `examples/lifecycle/src/lib.rs`, lines 566-575:

```rust
/// `OnEnter(Game::Playing)`: a new round. Everything spawned here goes with the state.
fn start_round(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut half: ResMut<HalfSecond>,
    mut log: ResMut<Log>,
) {
    log.state("OnEnter(Game::Playing)");
    score.0 = 0;
    half.0.reset();
```

A state schedule holds ordinary systems, with the same parameters as any other.
`start_round` puts the score back to zero, starts a timer again and spawns the round's
entities. What it spawns exists in this frame's `Update` already, and is drawn in this
frame (the example checks both).

## Cleaning up what a state made

Give everything a state spawns the component `DespawnOnExit(that state)`, and Bevy
despawns it when the state is left. No list to keep, no clean-up system:

From `examples/lifecycle/src/lib.rs`, lines 616-620:

```rust
    commands.spawn((
        DespawnOnExit(Game::Over),
        Text::new("THREE STARS. START: TITLE", 2, BRIGHT),
        Transform::from_xyz(0.0, -190.0, 1.0),
    ));
```

In the example the stars, the moving square and the catcher carry
`DespawnOnExit(Game::Playing)`. The log of frame 61, when the game is over:

```text
OnExit(Play::Running)
OnExit(Game::Playing)
  hook: on_remove of Star
  hook: on_remove of Star
  hook: on_remove of Star
OnTransition(Playing -> Over)
OnEnter(Game::Over)
OnEnter(Menus)
```

The three stars go during the exits, before anything is entered. In this run they were
still there while `end_round` (the `OnExit` system) ran, and went right after it; Bevy
does not promise which of the two comes first, so an `OnExit` system should not count on
finding them or on not finding them. (There is also `DespawnOnEnter(state)`, for what
should go when a state begins.)

What should outlive the state gets no such component, and is despawned by hand where
that is right: `commands.entity(entity).despawn()`.

## Asking for the state the game is already in

Two ways to ask, and they differ only here:

From `examples/lifecycle/src/lib.rs`, lines 744-751:

```rust
        if pressed(&gamepads, GamepadButton::West) {
            log.note("  set(Game::Title), already there");
            next.set(Game::Title);
        }
        if pressed(&gamepads, GamepadButton::North) {
            log.note("  set_if_different(Game::Title)");
            next.set_if_different(Game::Title);
        }
```

- `next.set(Game::Title)` on the title **leaves the state and enters it again**:
  `OnExit(Game::Title)`, then `OnEnter(Game::Title)`, and what carried
  `DespawnOnExit(Game::Title)` is despawned and made anew. That is how "restart the
  level" is written: `next.set(Game::Playing)` while playing.
- `next.set_if_different(Game::Title)` on the title does nothing.

In the window of `./x pc lifecycle --run`, C (□) and F (△) on the title screen do the
two; watch the left list.

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| In `menus`, call `next.set(Game::Playing)` and then `next.set(Game::Over)` in the same frame | Only the last one counts. Frame 11 ran `OnExit(Game::Title)` and `OnEnter(Game::Over)`; `OnEnter(Game::Playing)` never ran, no round was set up, and the game sat on the last screen |
| Ask for a state inside an `OnEnter` (tried: `next.set(Game::Title)` in `open_over`) | It is made in the **next** frame, not at once: the game is `Over` for the whole of frame 61 (its `Update` runs once in that state), and frame 62 runs `OnExit(Game::Over)`, `OnTransition(Over -> Title)`, `OnEnter(Game::Title)` |
| Read the pause button in `Update` instead of `PreUpdate` | The pause comes a frame late: the frame of the press still runs `press` and `count`, and `OnEnter(Play::Paused)` runs in the next one. The same for the resume |
| Move `welcome` from `Update` into `OnEnter(Game::Playing)` | It runs once, in frame 11, and never sees a star |
| Take `StatesPlugin` out of `add_plugins` | The program stops while the app is built: "The `StateTransition` schedule is missing. Did you forget to add StatesPlugin or DefaultPlugins before calling init_state?" |
| Spawn the round's things without `DespawnOnExit` (tried with the stars) | They stay: the three stars are still drawn on the last screen, no `on_remove` hook runs in frame 61 and `RemovedComponents<Star>` reports nothing. Whatever the next round spawns comes on top of them |

## Common mistakes

- **Leaving out `StatesPlugin`.** States are Bevy's, in the crate `bevy_state`, which
  a game with states adds itself, with its plugin:
  `add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))`. Without the plugin the
  program stops while the app is built and says which plugin is missing. The engine
  does not add it for you, so that a game without states has no code for them.
- **Expecting the new state on the next line.** After `next.set(..)`,
  `state.get()` is still the old state for the rest of the frame.
- **Making resources for `OnEnter` of the first state in `Startup`.** That `OnEnter`
  runs before `Startup`: [what is not there yet](startup.md#what-is-not-there-yet).
- **Using `set` where `set_if_different` was meant.** A menu that calls
  `next.set(Screen::Menu)` every frame rebuilds itself every frame.
- **One state for two questions.** "Which screen" and "is it paused" are two things:
  a pause that is a screen of its own ends the game it pauses. Use a
  [sub-state](pause.md).
- **A state where a component is right.** The state is for the whole game. "This enemy
  is stunned" is a component or an `enum` in a component on that enemy.

## Used in

Every example in which `OnEnter`, `OnExit`, `NextState` or `DespawnOnExit` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bot`](../ecs/the-bot.md#the-bot-example) | `OnEnter` at `examples/bot/src/lib.rs` line 154; `NextState` at line 311; `DespawnOnExit` at line 329 | Playing, caught |
| [`bricks`](../examples/bricks.md) | `OnExit` at `examples/bricks/src/lib.rs` line 151; `NextState` at line 323 | Serve, play, lost |
| [`doors`](../levels/flow.md#the-doors-example) | `OnEnter` at `examples/doors/src/lib.rs` line 170; `NextState` at line 247; `DespawnOnExit` at line 263 | Loading, playing, following the level |
| [`gleamway`](../examples/gleamway.md) | `OnEnter` at `examples/gleamway/src/lib.rs` line 339; `OnExit` at line 343; `NextState` at line 532; `DespawnOnExit` at line 491 | Title, loading, playing and its menus |
| [`levels`](../levels/example.md#the-levels-example) | `OnEnter` at `examples/levels/src/lib.rs` line 191; `NextState` at line 291; `DespawnOnExit` at line 265 | Loading, playing |
| [`lifecycle`](example.md#the-lifecycle-example) | `OnEnter` at `examples/lifecycle/src/lib.rs` line 350; `OnExit` at line 351; `NextState` at line 671; `DespawnOnExit` at line 560 | Title, playing, game over, with a mark at each step |
| [`menu`](../ui.md#the-menu-example) | `OnEnter` at `examples/menu/src/lib.rs` line 122; `NextState` at line 318; `DespawnOnExit` at line 182 | Title, options, game |
| [`screens`](../ui/screens.md#the-screens-example) | `OnEnter` at `examples/screens/src/lib.rs` line 286; `OnExit` at line 290; `NextState` at line 618; `DespawnOnExit` at line 385 | Title, talk, game, paused |

In `examples/lifecycle` the checks to read are "a button is down for one frame", "the
frame after: exits from the leaf up" and "set with the state the game is in".

## What it costs

- Console status: **passed on a console**, in `lifecycle` (27 December 2026).
- `bevy_state` is not free on a console whose program may be 4096 KiB: `examples/menu`
  with it took 2490 KiB where a 2D game of similar size without it took 2228 KiB
  ([Pause: what it costs](../ui/screens.md#pause)); `examples/lifecycle`, with three
  state types, links at 2304 KiB. A game with one screen does not need it: a resource
  and `run_if(|paused: Res<Paused>| !paused.0)` do the little it needs.

## Related

- [Sub-states and pausing](pause.md): a state inside a state.
- [Levels in the cycle](levels.md): a state that follows level loading.
- [Fades between screens](../ui/screens.md#fades-between-screens): changing the state
  when the screen is covered.
- `ecs-and-state-machines.md` in `docs/`: a state machine in a component, for one
  enemy and not the whole game.
