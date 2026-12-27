# One frame, from start to end

The whole order on one page: what runs once when the game starts, and what runs in
every frame after that. The other pages of [How a game runs](README.md) take one row of
it each.

![One frame of a game: only in the first frame the first state is entered and the startup schedules run; then every frame First, PreUpdate, the state changes, FixedUpdate, Update, PostUpdate and Last, with what the engine does in each and what a game puts in each](../images/game-frame.svg)

## The smallest game with every moment in it

From `examples/lifecycle/tests/pages.rs`, lines 55-64:

```rust
fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .init_state::<Game>()
        .add_systems(Startup, setup)                    // once, before the first frame
        .add_systems(OnEnter(Game::Playing), start_round) // once, each time play begins
        .add_systems(Update, play.run_if(in_state(Game::Playing))) // every frame of play
        .add_systems(OnExit(Game::Playing), end_round)  // once, each time play ends
        .run();
}
```

`add_systems(WHEN, WHAT)` is the whole idea: the first argument is a schedule (a
moment), the second a function or several. Reading the block from the top: the plugins
come first (the engine, and Bevy's states); `init_state` makes the state and its
schedules; then four systems are put in four moments. `run()` starts the game and
does not come back. What an `App` is, and what a plugin adds to it, is in
[Bevy in brief](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console).

## What runs when

The order below is what `examples/lifecycle` wrote down and its checks compare, on a PC
and in a browser.

| Moment | Runs | What the engine does in it | What a game puts there |
|---|---|---|---|
| `OnEnter(first state)` | once, **before** `Startup` | | What the first screen needs. See [the trap](startup.md#what-is-not-there-yet) |
| `PreStartup`, `Startup`, `PostStartup` | once, in the first frame | | Setting up: [Startup systems](startup.md) |
| `First` | every frame | Moves `Time` on, reads the controller, drops old messages | Nothing, as a rule |
| `PreUpdate` | every frame | Loads a part of a level and runs the level flow (doors, spawn points, `LevelLoaded`), works out the action map | Input that must change a [state](states.md) in this same frame |
| State changes | in the frame after a state was asked for | | `OnExit`, `OnTransition`, `OnEnter`: [States](states.md) |
| `FixedUpdate` | once for each step of the fixed clock: none, one or several times | | Rules that need a fixed step: [Time and the fixed frame](fixed-frame.md) |
| `Update` | every frame | Nothing | **The game: nearly every system.** [Update systems](update.md) |
| `PostUpdate` | every frame | Moves what it moves (animation, tweens, characters, cameras), passes transforms down to children, finds overlaps | Only what must see this frame's places: [The engine's place](engine.md) |
| `Last` | every frame | Draws, plays sound, waits for the TV | Nothing |

The first frame is special only at its beginning: after `PostStartup` it goes on with
`First` and runs a whole ordinary frame. This is the log of frame 0 of
`examples/lifecycle`, as its first check has it:

```text
OnEnter(Game::Title)
  Startup's resource is NOT there yet
OnEnter(Menus)
PreStartup
Startup: load
Startup: build (has what load made)
PostStartup: Startup's entities exist
First
PreUpdate
Update: always
Update: menus (in_state(Menus))
Show: hits
PostUpdate: after transforms
Last
```

And an ordinary frame (frame 2), in which nothing happens:

```text
First
PreUpdate
FixedUpdate
Update: always
Update: menus (in_state(Menus))
Show: hits
PostUpdate: after transforms
Last
```

Run the example and the right-hand list on its screen is this, live.

## How the example writes the order down

Every system of the example begins by adding a line to a resource:

From `examples/lifecycle/src/lib.rs`, lines 703-712:

```rust
/// `Update`, in every state, paused or not.
fn always(
    time: Res<Time>,
    real: Res<Time<Real>>,
    gamepads: Query<&Gamepad>,
    mut whispers: MessageWriter<Whisper>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("Update: always");
```

and the checks compare a frame's lines with a list:

From `examples/lifecycle/src/lib.rs`, lines 1153-1156:

```rust
    t.check(
        "a frame in which nothing happens: the schedules in order, with FixedUpdate before Update",
        frame_is(&log, 2, &list(&[&BEGIN, &["FixedUpdate"], &TITLE, &END])),
    );
```

That is all there is to the method, and it works in your own game too: when you are not
sure when something runs, make it write a line.

## Coming from Godot

The big difference first: **there is no code per object.** A Godot script is attached to
a node and its `_process` runs for that node. Here a system is not attached to anything:
it runs once a frame and its query hands it every entity with the right components.
"The enemy's `_process`" becomes "the system that moves everything with an `Enemy`".

| In Godot | Here | Page |
|---|---|---|
| `_init`, `_ready` of the main scene | A system in `Startup` | [Startup systems](startup.md) |
| `_ready` of one node | A component's `on_add` hook, or a system with `Query<.., Added<T>>` | [One object](objects.md) |
| `_process(delta)` | A system in `Update` with a query; `Res<Time>` gives `delta_secs()` | [Update systems](update.md) |
| `_physics_process(delta)` | The engine's frame is already fixed: 50 or 60 a second. For a step of your own, `FixedUpdate` | [Time and the fixed frame](fixed-frame.md) |
| `_input(event)`, `Input.is_action_just_pressed` | No callback: ask the `Gamepad` in any system, `pad.just_pressed(GamepadButton::South)`. Named actions: the action map | [The engine's place](engine.md#input), [Input](../input.md) |
| `_enter_tree`, `_exit_tree` of a scene | `OnEnter(state)`, `OnExit(state)` | [States](states.md) |
| `_exit_tree` of one node, `queue_free()` | `on_remove` hook, `RemovedComponents<T>`; `commands.entity(e).despawn()` | [One object](objects.md) |
| Signals (`emit_signal`, `connect`) | A message (many readers, read in a schedule) or an observer (runs at once) | [Messages and observers](messages.md) |
| Groups (`get_nodes_in_group("enemies")`) | A marker component and a query: `Query<Entity, With<Enemy>>` | [Bevy in brief](../bevy-in-brief.md#systems-and-queries) |
| `get_tree().change_scene_to_file(..)` | `next.set(Game::Playing)` for the game's own screens; `levels.switch_to("Yard")` for a level | [States](states.md), [Levels in the cycle](levels.md) |
| Autoload (a singleton) | A resource: `Res<Score>`, `ResMut<Score>` | [Bevy in brief](../bevy-in-brief.md#resources) |
| `get_tree().paused = true`, `process_mode` | A paused state, `run_if(in_state(..))` on what must stop, and `Time<Virtual>::pause()` | [Sub-states and pausing](pause.md) |
| `call_deferred`, `await get_tree().process_frame` | `Commands` (applied a moment later); a message read next frame | [Commands](commands.md), [Recipes](recipes.md#do-something-in-the-next-frame) |
| `Timer` node | Bevy's `Timer` ticked by a system, or the engine's `Delay` and `Cooldown` components | [Time and the fixed frame](fixed-frame.md), [Time](../time.md#timers-delays-and-cooldowns) |

## Try changing

Each row was tried on `examples/lifecycle` by making the change and running
`./x pc lifecycle --test`.

| Change | What happens |
|---|---|
| Move a setup system from `Startup` to `Update` (tried with `build`) | It runs every frame and spawns its 59 texts each time: 4,662 texts after 80 frames, all drawn on top of each other. Nothing warns you. `Startup` is what makes it "once" |
| Move a system from `Update` to `OnEnter(Game::Playing)` (tried with `welcome`) | It runs once, in the frame play begins (frame 11), and never again: it no longer sees the stars that come later |
| Take `bevy_state::app::StatesPlugin` out of `add_plugins` | The program stops while the app is built: "The `StateTransition` schedule is missing. Did you forget to add StatesPlugin or DefaultPlugins before calling init_state?" |
| Run with `PS2_REGION=ntsc` | Same order, all 35 checks pass; a frame of `Time` is 16.666666 ms instead of 20 ms, and the half-second timer rings in frame 52 instead of frame 46 |

## Common mistakes

- **Looking for the object's script.** There is none. Find the component, then search
  for the systems whose queries name it.
- **Expecting `Startup` before everything.** The first state's `OnEnter` runs first.
- **Putting game code in `First` or `Last` without an order.** The engine reads input
  and draws there. Say which side of that the system belongs on, with
  `.after(Ps2Systems::ReadInput)` or `.after(Ps2Systems::Draw)`: see
  [The engine's place](engine.md#ordering-against-the-engine).

## See it in

[`examples/lifecycle`](example.md): the checks named "the first frame" and "a frame in
which nothing happens". Every other example has the same frame;
[`examples/quads`](../first-programs.md#the-quads-example) is the shortest one with
`Startup` and `Update`.
