# Sub-states and pausing

A pause must stop the game without ending it. If "paused" were one more value of the
game's state, leaving `Game::Playing` for it would run `OnExit(Game::Playing)` and
despawn the round. So the pause is a **sub-state**: a second, smaller state that exists
only inside `Game::Playing`. In Godot this is `get_tree().paused = true` with a
`process_mode` on each node; here you say which systems stop.

Part of [How a game runs](README.md). Read [States](states.md) first. Shown by
[`examples/lifecycle`](example.md). The pause *menu* (the engine's menu on the pause
screen, and a pause without states) is in
[Fades, pause and a text box: Pause](../ui/screens.md#pause); this page is about what
stops and when.

## The smallest one

From `examples/lifecycle/tests/pages.rs`, lines 144-161:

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

In `examples/lifecycle` the button is read in `PreUpdate`, so that the pause is there
in the same frame ([why](states.md#when-does-the-change-happen)):

From `examples/lifecycle/src/lib.rs`, line 393:

```rust
        .add_systems(PreUpdate, pause_button)
```

From `examples/lifecycle/src/lib.rs`, lines 668-691:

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

From `examples/lifecycle/src/lib.rs`, lines 397-400:

```rust
        .configure_sets(
            Update,
            (Order::Input, Order::Rules).run_if(in_state(Play::Running)),
        )
```

and stops the clock when the pause begins:

From `examples/lifecycle/src/lib.rs`, lines 623-639:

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
| Characters moved by a `MoveIntent` | `Time<Virtual>::pause()` | Nothing moves, and a jump asked for waits for the resume |
| `FixedUpdate` | `Time<Virtual>::pause()` | The fixed clock gets no time, so it takes no step |
| A `Timer` of the game's own | Either: its system is not called, or `time.delta()` is zero | [A timer of the game's own](fixed-frame.md#a-timer-of-the-games-own) |
| The pause menu, the HUD, anything you leave without a `run_if` | Not stopped | They read the controller (`just_pressed` works) and are drawn as always |
| `Time<Real>` | Not stopped | Use it for what must move on the pause screen |
| The engine's menus, fade and text box (`UiPlugin`) | Not stopped | They run on `Time<Real>` ([Pause](../ui/screens.md#pause)) |
| Messages | Not stopped, and not kept | Still written, and dropped after two frames ([below](#messages-during-a-pause)) |

**Why not stop the engine's jobs with a condition, as the game's own sets are stopped?**
Because they are not the game's to stop. The engine's systems have names,
[`Ps2Systems`](engine.md#ordering-against-the-engine), and a game can put its own
systems before or after them; but they are names to order against, not sets, and
`Ps2Systems::Jobs.run_if(..)` does not compile. The clock is the switch.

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

## Pausing a game

The whole recipe, in the order to write it. Each step is a piece of `examples/lifecycle`
shown above.

1. **A sub-state of the state the game is played in**, so that a pause ends nothing:
   `Play`, with `#[source(Game = Game::Playing)]` ([the smallest one](#the-smallest-one)).
2. **The button, read in `PreUpdate`**, so that the pause is there in the frame of the
   press: `.add_systems(PreUpdate, pause_button)` ([the pause button](#the-pause-button)).
   The engine has read the controller by then: that is done in `First`.
3. **The game's own rules stop with the state.** One condition,
   `run_if(in_state(Play::Running))`, on the sets (or on each system) that must not run
   while paused. What has no condition goes on, which is what a pause menu and a HUD
   want.
4. **The engine's work stops with the clock.** `clock.pause()` in
   `OnEnter(Play::Paused)` and `clock.unpause()` in `OnExit(Play::Paused)`, so that the
   clock runs again whichever way the pause ends
   ([what stops, what goes on](#what-stops-what-goes-on)).
5. **What must survive the pause is in a component or a resource**, not in a message
   ([below](#messages-during-a-pause)).
6. **What moves on the pause screen uses `Time<Real>`**: `Res<Time<Real>>` in your own
   systems. The engine's menu, fade and text box already do
   ([Pause](../ui/screens.md#pause), which also builds the pause menu).

## Messages during a pause

A message lives for the frame it is written in and
the one after, paused or not. The example writes one in frame 33 and one in frame 39 of
a pause that ends in frame 40:

From `examples/lifecycle/src/lib.rs`, lines 713-716:

```rust
    // The game is paused in frames 30 to 39, and its rules run again in frame 40.
    if log.frame == 33 || log.frame == 39 {
        whispers.write(Whisper(log.frame));
    }
```

and a reader among the rules, which do not run while paused, hears only the second:

From `examples/lifecycle/src/lib.rs`, lines 819-823:

```rust
fn ear(mut whispers: MessageReader<Whisper>, log: Res<Log>, mut facts: ResMut<Facts>) {
    for whisper in whispers.read() {
        facts.heard.push((log.frame, whisper.0));
    }
}
```

```text
whispers of frames 33 and 39, heard as (frame, written in): [(40, 39)]
```

So what must survive a pause belongs in a component or a resource, not in a message.
(Before 0.13 a paused clock kept every message until the game went on, and the reader
got both. That was a defect, and nothing to rely on: without `clock.pause()` they were
dropped as always.)

## Computed states

A third kind of state is worked out from another and never set. The example's `Menus`
is there whenever the game is on the title or on the last screen:

From `examples/lifecycle/src/lib.rs`, lines 112-125:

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
| Take `clock.pause()` out of `pause_clock` | Six checks fail. The rules stop, but the square keeps sliding across the pause screen and `FixedUpdate` runs in every frame: the engine's tweens do not know about your state. The catcher's `Rotate` goes on too: 0.82 radians at the end instead of 0.62. The two whispers are heard as before, `[(40, 39)]`: messages do not depend on the clock |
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

## Used in

Every example in which `SubStates`, `ComputedStates` or `Virtual` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `Virtual` at `examples/city/src/tour.rs` line 105 | The same clock, stopped by the tour while it counts, and started again |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `Virtual` at `examples/debugs/src/script.rs` line 245 | Its checks read the game's clock while it stands |
| [`gleamway`](../examples/gleamway.md) | `Virtual` at `examples/gleamway/src/lib.rs` line 463 | Its screens stop the clock and start it again |
| [`lifecycle`](example.md#the-lifecycle-example) | `SubStates` at `examples/lifecycle/src/lib.rs` line 102; `ComputedStates` at line 115; `Virtual` at line 625 | A sub-state for the pause, and a clock that stands |
| [`screens`](../ui/screens.md#the-screens-example) | `Virtual` at `examples/screens/src/lib.rs` line 534 | The clock stands on the pause screen |

In `examples/lifecycle` the checks to read are "a pause asked for in PreUpdate", "while
paused", "resuming", "paused: Time stands still", "paused: a message is still dropped
after two frames" and "from Over to Title the computed state Menus stays".
[`examples/menu`](../ui.md#the-menu-example) pauses with a state of the top level and
no clock: compare.

## What it costs

- Console status: **built for the console, not run on one yet**. `examples/lifecycle`
  passes its 35 checks on a PC and in a browser and links for the console (2304 KiB of
  the 4096 KiB a program may have).
- A sub-state and a computed state are each one more state type of `bevy_state`
  ([what states cost](states.md#what-it-costs)). `Time<Virtual>::pause()` costs
  nothing: the clock is there in every game.

## Related

- [Fades, pause and a text box: Pause](../ui/screens.md#pause): the pause menu itself.
- [Time and the fixed frame](fixed-frame.md): the three clocks.
