# Recipes

Short answers to "how do I make this run then?". Each is code from an example, with the
page that explains it. Part of [How a game runs](README.md).

On this page: [menu → game → pause → game over](#menu--game--pause--game-over) ·
[once when a level starts](#run-once-when-a-level-starts) ·
[every N seconds or frames](#run-every-n-seconds-or-every-n-frames) ·
[only while something exists](#run-only-while-something-exists) ·
[in the next frame](#do-something-in-the-next-frame) ·
[only in some states](#run-only-in-some-states) ·
[once for each new object](#run-once-for-each-new-object) ·
[start the round again](#start-the-round-again).

## Menu → game → pause → game over

Three screens are one state; the pause is a sub-state of the game, so pausing does not
end the round. This is `examples/lifecycle` cut down to its skeleton:

From `examples/lifecycle/src/lib.rs`, lines 92-108:

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Title,
    Playing,
    Over,
}

#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(Game = Game::Playing)]
enum Play {
    #[default]
    Running,
    Paused,
}
```

From `examples/lifecycle/tests/pages.rs`, lines 294-313:

```rust
fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(Score::default())            // what OnEnter needs: made here
        .init_state::<Game>()
        .add_sub_state::<Play>()
        // Each screen builds itself when entered; `DespawnOnExit` removes it.
        .add_systems(OnEnter(Game::Title), open_title)
        .add_systems(OnEnter(Game::Playing), start_round)
        .add_systems(OnEnter(Game::Over), open_over)
        .add_systems(OnEnter(Play::Paused), pause_clock)
        .add_systems(OnExit(Play::Paused), resume_clock)
        // START: read early, so that a pause is there in the same frame.
        .add_systems(PreUpdate, pause_button)
        // The rules run only while the game runs; what is shown, always.
        .add_systems(Update, (press, count).chain().run_if(in_state(Play::Running)))
        .add_systems(Update, menus.run_if(not(in_state(Game::Playing))))
        .add_systems(Update, hud)
        .run();
}
```

| Step | Who asks | Code |
|---|---|---|
| Title → game | `menus`, on START | `next.set(Game::Playing)` with `ResMut<NextState<Game>>` |
| Game → pause → game | `pause_button`, on START | `next.set(Play::Paused)`, `next.set(Play::Running)` with `ResMut<NextState<Play>>` |
| Game → over | `count`, when the score is reached | `next.set(Game::Over)` |
| Over → title | `menus`, on START | `next.set(Game::Title)` |

What each screen spawns carries `DespawnOnExit(Game::Title)`, `DespawnOnExit(Game::Playing)`,
`DespawnOnExit(Play::Paused)` or `DespawnOnExit(Game::Over)`. Explained in
[States](states.md) and [Sub-states and pausing](pause.md);
`examples/menu` is the same idea with the engine's menus on each screen.

## Run once when a level starts

Read the engine's message. It arrives once for each level, when the level is in and
everything is on its spawn point. `examples/doors` gives each level a cart this way:

From `examples/doors/src/lib.rs`, lines 269-302:

```rust
fn arrive(
    mut commands: Commands,
    mut loaded: MessageReader<LevelLoaded>,
    ...
) {
    for level in loaded.read() {
        // Loaded while this level is in play, so it belongs to it and goes with it; as
        // a child of the level's root the cart goes with it too.
        ...
        commands.spawn((
            Cart,
            ...
            ChildOf(level.root),
        ));
        ...
    }
}
```

`ChildOf(level.root)` makes what you spawn go when the level goes. The game needs
`LevelFlowPlugin` for the message. If the game has a state for "playing in a level",
`OnEnter` of that state is the other place: [Levels in the cycle](levels.md).

## Run every N seconds, or every N frames

**Seconds** (the same on PAL and NTSC): a `Timer` in a resource, ticked by the system
([a timer of the game's own](fixed-frame.md#a-timer-of-the-games-own)):

```rust
fn half_seconds(
    time: Res<Time>,
    mut half: ResMut<HalfSecond>,
    log: Res<Log>,
    mut facts: ResMut<Facts>,
) {
    if half.0.tick(time.delta()).just_finished() && log.frame < CHECK_FRAME {
        facts.rang.push(log.frame);
    }
}
```

Or as a run condition, with nothing to keep:

From `examples/lifecycle/tests/pages.rs`, lines 317-324:

```rust
use bevy_time::common_conditions::on_timer;

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_systems(Update, spawn_wave.run_if(on_timer(Duration::from_millis(200))))
        .run();
}
```

Mind one thing about conditions, found by trying this on the example: **Bevy works out
every condition of a system in every frame, also when another condition already said
no.** The timer inside `on_timer` therefore keeps time while the game is paused or on
the title, and a ring that falls in such a frame is lost (tried: 200 ms on a system of
the set `Order::Rules` ran it in frames 20, 50 and 60; the rings of frames 30 and 40
fell into the pause). When that matters, keep the `Timer` yourself, as above.

**Frames** (for things nobody feels: refreshing a HUD, spreading work out).
`examples/doors` writes its HUD every fifth frame:

From `examples/doors/src/lib.rs`, lines 432-434:

```rust
    if stats.frame % 5 != 0 {
        return;
    }
```

`stats` is `Res<FrameStats>`; `stats.frame` counts the frames shown so far.

**On one entity**: a [`Delay` or a `Cooldown`](../time.md#delays) component, which the
engine moves on by itself.

## Run only while something exists

A run condition on the system:

From `examples/lifecycle/src/lib.rs`, line 415:

```rust
                    twinkle.run_if(any_with_component::<Star>),
```

`twinkle` does not run until the first star exists. It ran in frame 20, the very frame
the star was asked for, because `press` is ordered before it and the command was
carried out in between. Others of the kind: `resource_exists::<T>`,
`in_state(..)`, `not(..)`, and any function that returns `bool`:
`run_if(|score: Res<Score>| score.0 > 0)`.

A system whose query finds nothing also "does not run" in effect: its loop is empty.
The condition is worth it when the system does other work besides the loop.

## Do something in the next frame

There is no "wait one frame". Three ways that are:

- **A message, read by a system that runs before the writer.** It gets it next frame
  ([the rule](messages.md#the-rule-same-frame-or-next-frame)). In the example,
  `early_reader` is chained before `press`:

From `examples/lifecycle/src/lib.rs`, line 411:

```rust
                (early_reader, press).chain().in_set(Order::Input),
```

- **A state.** `next.set(..)` in `Update` is carried out at the start of the next
  frame, and `OnEnter` runs then ([States](states.md#when-does-the-change-happen)).
- **A component.** Put a marker on the entity now; a system ordered before the one that
  puts it finds it with `Added<Marker>` next frame, does the work and removes it.

For "in half a second" rather than "next frame": a `Delay` component
([Time](../time.md#delays)).

## Run only in some states

- One state: `.run_if(in_state(Game::Playing))`.
- All but one: `.run_if(not(in_state(Game::Playing)))`.
- A fixed group that you ask for often: a computed state. The example's `Menus` is "on
  the title or on the last screen", and `menus.run_if(in_state(Menus))` uses it
  ([Sub-states and pausing](pause.md#computed-states)).
- A whole step of the frame: put the condition on a set, once
  ([Update systems](update.md#order-nothing-is-promised-unless-you-say-it)).

## Run once for each new object

From `examples/lifecycle/src/lib.rs`, lines 851-857:

```rust
/// `Order::Rules`, after [`press`] and the commands it gave: the star is there now.
fn welcome(new: Query<(), Added<Star>>, mut log: ResMut<Log>) {
    log.note("Rules: welcome");
    if !new.is_empty() {
        log.note("  Added<Star>: this frame's star");
    }
}
```

In a real game the loop goes over `Query<(Entity, &Enemy), Added<Enemy>>` and gives each
new one what it needs. [Setup and teardown of one object](objects.md).

Do **not** reach for `run_if(run_once)` here. Tried on the example: `welcome.run_if(run_once)`,
in a set that only runs during play, **never ran at all**. The condition was worked out
in frame 0, on the title, said "yes, once", and was used up while the set's own
condition held the system back.

## Start the round again

Ask for the state the game is in. `next.set(..)` leaves it and enters it again, so
everything with `DespawnOnExit` goes and `OnEnter` builds it anew:

From `examples/lifecycle/tests/pages.rs`, line 135:

```rust
next.set(Game::Playing);    // while playing: a new round
```

The example shows it on the title (□, or C on the keyboard):
[States](states.md#asking-for-the-state-the-game-is-already-in).

## See it in

[`examples/lifecycle`](example.md),
[`examples/menu`](../../examples/menu/src/lib.rs),
[`examples/doors`](../../examples/doors/src/lib.rs),
[`examples/levels`](../../examples/levels/src/lib.rs).
