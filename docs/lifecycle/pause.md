# Sub-states and pausing

A pause must stop the game without ending it. If "paused" were one more value of the
game's state, leaving `Game::Playing` for it would run `OnExit(Game::Playing)` and
despawn the round. So the pause is a **sub-state**: a second, smaller state that exists
only inside `Game::Playing`. In Godot this is `get_tree().paused = true` with a
`process_mode` on each node; here you say which systems stop.

Part of [How a game runs](README.md). Read [States](states.md) first. Shown by
`examples/lifecycle`.

## The smallest one

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game { #[default] Title, Playing, Over }

/// Exists only while the game is `Game::Playing`, and begins as `Running` each time.
#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(Game = Game::Playing)]
enum Play { #[default] Running, Paused }

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .init_state::<Game>()
        .add_sub_state::<Play>()
        // The rules of the game stop when it is not running. The HUD does not.
        .add_systems(Update, (walk, enemies).run_if(in_state(Play::Running)))
        .add_systems(Update, hud.run_if(in_state(Game::Playing)))
        .run();
}
```

`in_state(Play::Running)` is false while paused **and** on the title, where there is no
`Play` at all. `in_state(Game::Playing)` is true in both, running and paused.

## Runs when

| Written as | Runs |
|---|---|
| `OnEnter(Play::Running)` | When play begins (after `OnEnter(Game::Playing)`), **and** at every resume |
| `OnEnter(Play::Paused)`, `OnExit(Play::Paused)` | At every pause; at every resume (and when the game is left while paused) |
| `OnExit(Play::Running)` | At every pause, and when play ends (before `OnExit(Game::Playing)`) |
| `OnEnter(Game::Playing)`, `OnExit(Game::Playing)` | **Not** at a pause or a resume |
| `run_if(in_state(Play::Running))` | Every frame of play that is not paused |
| `ResMut<NextState<Play>>`, `next.set(Play::Paused)` | Asks for the pause. Only has an effect while the game is `Game::Playing` |

## The pause button

From `examples/lifecycle`. The button is read in `PreUpdate`, so that the pause is there
in the same frame ([why](states.md#when-does-the-change-happen)):

```rust
        .add_systems(PreUpdate, pause_button)
```

```rust
fn pause_button(
    gamepads: Query<&Gamepad>,
    play: Option<Res<State<Play>>>,
    mut next: ResMut<NextState<Play>>,
    mut log: ResMut<Log>,
) {
    log.note("PreUpdate");
    if !pressed(&gamepads, GamepadButton::Start) {
        return;
    }
    log.note("  START went down this frame");
    // (There is a `State<Play>` only while the game is `Game::Playing`.)
    match play.as_deref().map(State::get) {
        Some(Play::Running) => {
            log.note("  asks for Play::Paused");
            next.set(Play::Paused);
        }
        Some(Play::Paused) => {
            log.note("  asks for Play::Running");
            next.set(Play::Running);
        }
        None => {}
    }
}
```

Line by line:

- `play: Option<Res<State<Play>>>`: the resource `State<Play>` is only in the world
  while the game is `Game::Playing`. Asking for plain `Res<State<Play>>` would stop the
  program on the title screen. `Option` makes it `None` there.
- `play.as_deref().map(State::get)` turns that into `Some(Play::Running)`,
  `Some(Play::Paused)` or `None`.
- `next.set(..)` asks; the change is made right after `PreUpdate`.

## What stops, what goes on

The example stops its rules with one line on two [sets](update.md):

```rust
        .configure_sets(
            Update,
            (Order::Input, Order::Rules).run_if(in_state(Play::Running)),
        )
```

and stops the clock when the pause begins:

```rust
/// `OnEnter(Play::Paused)`: the game's clock stops, and with it everything the engine
/// moves by `Time`: tweens, delays, animations, `FixedUpdate`.
fn pause_clock(mut commands: Commands, mut clock: ResMut<Time<Virtual>>, mut log: ResMut<Log>) {
    log.state("OnEnter(Play::Paused)");
    clock.pause();
    commands.spawn((
        DespawnOnExit(Play::Paused),
        Text::new("PAUSED", 3, BRIGHT),
        Transform::from_xyz(0.0, -150.0, 2.0),
    ));
}

/// `OnExit(Play::Paused)`: whichever way the pause ends, the clock runs again.
fn resume_clock(mut clock: ResMut<Time<Virtual>>, mut log: ResMut<Log>) {
    log.state("OnExit(Play::Paused)");
    clock.unpause();
}
```

Both are needed, because they stop different things:

| | Stopped by | Why |
|---|---|---|
| The game's own systems (`press`, `count`) | `run_if(in_state(Play::Running))` | They simply are not called |
| What the engine moves: tweens, `Delay`, `Cooldown`, animations, `Rotate` | `Time<Virtual>::pause()` | The engine's jobs still run, but `Time::delta()` is zero, so nothing moves |
| `FixedUpdate` | `Time<Virtual>::pause()` | The fixed clock gets no time, so it takes no step |
| The pause menu, the HUD, anything you leave without a `run_if` | Not stopped | They read the controller and are drawn as always |
| `Time<Real>` | Not stopped | Use it for what must move on the pause screen |
| The engine's menus, fade and text box (`UiPlugin`) | Not stopped | They run on `Time<Real>` ([Menus](../ui.md#5-pause)) |

The frame of the pause (frame 30), as the example logged it:

```text
First
PreUpdate
  START went down this frame
  asks for Play::Paused
OnExit(Play::Running)
OnEnter(Play::Paused)
FixedUpdate
Update: always
Show: hits
PostUpdate: after transforms
Last
```

No `Input:` or `Rules:` line: the sets did not run in the frame START went down. A
frame while paused (31 to 39):

```text
First
PreUpdate
Update: always
Show: hits
PostUpdate: after transforms
Last
```

and the frame of the resume (frame 40), with the sets back at once:

```text
First
PreUpdate
  START went down this frame
  asks for Play::Running
OnExit(Play::Paused)
OnEnter(Play::Running)
Update: always
Input: early_reader
Input: press
Rules: count
Rules: welcome
Rules: twinkle (a Star exists)
Show: hits
PostUpdate: after transforms
Last
```

Two details the example measures, both of one frame:

- **The frame of the pause still moves.** `Time` was moved on in `First`, before the
  pause was asked for, so in frame 30 `delta` is a whole frame: `FixedUpdate` runs once
  more and the tween takes one more step. From frame 31 on `delta` is zero.
- **The frame of the resume does not.** In frame 40 the clock was still paused in
  `First`: `delta` is zero, there is no `FixedUpdate`, the game's systems run but a
  `Timer` they tick gets nothing. Time moves again in frame 41.

Neither `OnExit(Game::Playing)` nor `OnEnter(Game::Playing)` appears: the star and the
square of the round were still there after the pause (a check counts them).

## Computed states

A third kind of state is worked out from another and never set. The example's `Menus`
is there whenever the game is on the title or on the last screen:

```rust
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Menus;

impl ComputedStates for Menus {
    type SourceStates = Game;
    /// Going from one menu to the other leaves `Menus` as it is. (Bevy's own choice is
    /// `true`: `OnExit(Menus)` and `OnEnter(Menus)` would then run every time `Game` is
    /// set, even to a state that keeps `Menus` the same.)
    const ALLOW_SAME_STATE_TRANSITIONS: bool = false;

    fn compute(game: Game) -> Option<Menus> {
        matches!(game, Game::Title | Game::Over).then_some(Menus)
    }
}
```

with `.add_computed_state::<Menus>()` on the app. Then `run_if(in_state(Menus))` is
"on either menu", and `OnEnter(Menus)` runs when the game comes to a menu from play.

Mind the constant. It is the one place where this version of Bevy (0.20) does something
you would not guess: left at its default, a computed state is left and entered again
**every time its source is set**, whether its own value changes or not (see the table).

## Try changing

Each row was tried on `examples/lifecycle` (`./x pc lifecycle --test`).

| Change | What happens |
|---|---|
| Give the stars `DespawnOnExit(Play::Running)` instead of `DespawnOnExit(Game::Playing)` | The star is despawned in the frame of the pause (its `on_remove` hook runs between `OnExit(Play::Running)` and `OnEnter(Play::Paused)`), and is gone after the resume. This is what happens to a whole round when "paused" is a state of its own beside "playing" |
| Take `clock.pause()` out of `pause_clock` | The rules stop, but the square keeps sliding across the pause screen (5 pixels a frame, from −155 to −110 over the pause) and `FixedUpdate` runs in every frame: the engine's tweens do not know about your state. The catcher's `Rotate` goes on too: 0.82 radians at the end instead of 0.62 |
| Take `const ALLOW_SAME_STATE_TRANSITIONS: bool = false;` out of `Menus` | Going from the last screen to the title (frame 71) also runs `OnExit(Menus)` first and `OnEnter(Menus)` last, although the game is in `Menus` before and after. And `set_if_different(Game::Title)` on the title, which leaves `Game` alone, still runs `OnExit(Menus)` and `OnEnter(Menus)` in the next frame |
| Read the pause button in `Update` instead of `PreUpdate` | The pause and the resume each come a frame late: the frame of the press still runs `press` and `count` |
| In `pause_button`, ask for `Res<State<Play>>` instead of `Option<Res<State<Play>>>` | The program stops in the first frame, on the title: "Parameter ... failed validation: Resource does not exist". The sub-state's resource is only there while its source state is `Game::Playing` |

## Common mistakes

- **Pausing with a state of the top level.** `Game::Paused` beside `Game::Playing` ends
  the round on every pause, unless nothing uses `OnExit(Game::Playing)` or
  `DespawnOnExit(Game::Playing)`. `examples/menu` does it that way and has to remove its
  game's entities by hand for that reason.
- **Stopping only the systems, or only the clock.** One stops your code, the other the
  engine's.
- **Moving the pause menu with `Time`.** It stands still: `delta` is zero. Use
  `Res<Time<Real>>`.
- **Asking for `Res<State<Play>>` outside the game.** It does not exist there. Use
  `Option<Res<State<Play>>>`, or put the system behind `run_if(in_state(..))`.
- **Setting up the round in `OnEnter(Play::Running)`.** It runs again at every resume.
  The round belongs to `OnEnter(Game::Playing)`.

## See it in

- [`examples/lifecycle`](../../examples/lifecycle/src/lib.rs): `Play`, `Menus`,
  `pause_button`, `pause_clock`, `resume_clock`; the checks "a pause asked for in
  PreUpdate", "while paused", "resuming", "paused: Time stands still", "from Over to
  Title the computed state Menus stays".
- [`examples/menu`](../../examples/menu/src/lib.rs): a pause screen with the engine's
  menu on it.
- [Menus, HUDs and screens: Pause](../ui.md#5-pause): the pause menu itself.
