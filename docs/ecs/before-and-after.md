# Before and after, and common mistakes

Some examples of this repository were written before the engine had these components.
Four were moved to them without changing what they show (`bricks`, `hopper`, and parts
of `bumps` and `gleamway`); three were looked at and left, for reasons
[at the end](#what-was-left-alone-and-why). Each pair below is the old code (kept, shortened, in
[`guide.rs`](../../examples/bot/tests/guide.rs)) and what is there now.

## One function with a `match` → a system for each state (`examples/bricks`)

Before, the phase of the game was a field of a resource, and one system did every
phase's work:

From `examples/bot/tests/guide.rs`, lines 473-491:

```rust
match game.phase {
    Phase::Serve => {
        if intent.serve {
            ball.velocity = Vec2::new(0.45, 1.0).normalize() * BALL_SPEED;
            game.phase = Phase::Play;
        }
        return;
    }
    Phase::Lost => {
        if intent.restart {
            hang_the_wall(&mut commands);
            game.score = 0;
            game.phase = Phase::Serve;
        }
        return;
    }
    Phase::Play => {}
}
// Sixty lines of the ball's flight follow, in the same function.
```

After, the phase is a Bevy state, and `main` says what runs in which:

From `examples/bricks/src/lib.rs`, lines 148-160:

```rust
.init_state::<Phase>()
.add_systems(Startup, setup)
// Leaving either end of a game begins a new one.
.add_systems(OnExit(Phase::Lost), new_game)
.add_systems(OnExit(Phase::Cleared), new_game)
.add_systems(
    Update,
    (
        control,
        steer,
        serve.run_if(in_state(Phase::Serve)),
        fly.run_if(in_state(Phase::Play)),
        again.run_if(in_state(Phase::Lost).or_else(in_state(Phase::Cleared))),
```

From `examples/bricks/src/lib.rs`, lines 337-343:

```rust
/// [`Phase::Lost`] and [`Phase::Cleared`]: START leaves the phase, and leaving it sets
/// up a new game ([`new_game`]).
fn again(bats: Query<&Wish, With<Bat>>, mut next: ResMut<NextState<Phase>>) {
    if bats.iter().any(|wish| wish.again) {
        next.set(Phase::Serve);
    }
}
```

**Gained:** each system asks only for what its phase needs (`serve` no longer borrows
the bricks, `fly` no longer reads the buttons); setting up a new game is in one place
that runs however the old game ended; the text is redrawn when the phase changes
(`state_changed::<Phase>`) with nobody remembering to say so. The recorded run prints
the same line as before, to the digit.

**It costs** a frame at each change (START is pressed in one frame and the wall hangs
again in the next), and it costs size. Bevy's states are code that is not in a program
until the first state is: `bricks` went from 1551 to 1807 KiB on the console and from
1,660,010 to 2,046,469 bytes on the web, and 284,729 of those bytes came with the
first `init_state` alone (measured by adding a state that does nothing to the old
program); the rest is the bat's `ActionState`. A second state in a game that has one
is cheaper but not free: in `gleamway` it was tried and measured at 69 KB of heap on a
PC. For a game near the console's limits that is a reason to keep a small machine in
a component or a resource.

## A property asked by name → a component (`examples/hopper`, `examples/bumps`, `examples/gleamway`)

Before, every system that cared about gems asked for all spawned props and their
properties, and looked the name up for each of them, every frame:

From `examples/bot/tests/guide.rs`, line 514:

```rust
gems: Query<(Entity, &GlobalTransform, &Properties), With<PropSpawn>>,
```

From `examples/bot/tests/guide.rs`, line 518:

```rust
if properties.has("Pickup") && at.translation().distance(hopper.translation) < REACH
```

After, the name is written once, in `main` ([section 2](../ecs-and-state-machines.md#2-components-are-data)),
and the query is the gems:

From `examples/hopper/src/lib.rs`, line 303:

```rust
gems: Query<(Entity, &GlobalTransform), With<Pickup>>,
```

**Gained:** the string `"Pickup"` is in one place; a typing mistake in it is one line
to find, not a gem that silently is no gem in one system out of three; the query goes
over five gems and not over every prop of the level; the number of the property is
parsed once, when the level is spawned. **It costs** what the first `app.property`
brings into a program: about 106 KiB on the console (measured by adding one rule to
`scene`; see [Program size](../inside/program-size.md#2-the-fix-features-become-jobs)).

## Walking by hand → an intent (`examples/hopper`)

Before, the game's own system called the capsule controller, and turned the character:

From `examples/bot/tests/guide.rs`, lines 561-567:

```rust
let dt = time.delta_secs().min(0.05);
let velocity = Vec3::new(intent.walk.x, 0.0, -intent.walk.y) * SPEED;
at.translation = hopper.walk(collision, at.translation, velocity, intent.jump, dt);
if velocity.length_squared() > 0.0 {
    let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize());
    at.rotation = at.rotation.slerp(facing, (12.0 * dt).min(1.0));
}
```

After, there is no such system. The hopper has a `MoveIntent` and a `FaceMovement`
(the spawn in
[section 2](../ecs-and-state-machines.md#2-components-are-data)), the script writes the intent while it plays, and then the
hopper is handed to the controller by two components:

From `examples/hopper/src/lib.rs`, lines 382-385:

```rust
for (hopper, mut intent) in &mut hoppers {
    intent.stop();
    commands.entity(hopper).insert(by_controller());
}
```

**Gained:** walking, turning and reading the controller are not the game's code any
more (the file is not shorter for it: what was one system is several small ones, each
with one rule of the game); a second hopper, or one walked by a state machine, needs
no new code; the jump sound comes from the engine's `Jumped` message, so it cannot
play for a jump that did not happen. **What changed for the eye:** the hopper turns towards
its way at a steady 12 radians a second where it used to ease into the turn, and the
water and the gems are judged at the start of the next frame (the engine walks after
`Update`, so the game's rules read where the last frame's walk ended). The twelve
checks pass unchanged. **It costs** 278 KiB on the console (1961 to 2239): the walk
job, the action components and the property rules, none of which the old program
named.

## An entity kept in a resource → a marker and a query (`examples/gleamway`, `examples/levels`)

Before, the character that stays from level to level was an `Option<Entity>` in a
resource, set when it was made and looked up on every arrival:

From `examples/bot/tests/guide.rs`, lines 588-601:

```rust
let player = match run.player {
    Some(player) => {
        if let Ok((mut at, mut character)) = players.get_mut(player) {
            *at = Transform::from_translation(start);
            character.rising = 0.0;
        }
        player
    }
    None => {
        let player = commands.spawn(Transform::from_translation(start)).id();
        run.player = Some(player);
        player
    }
};
```

After, the query is the answer to both questions, "which one is it" and "is there one
yet" (the code is in
[Markers instead of handles](../ecs-and-state-machines.md#markers-instead-of-handles)). The camera went the same way: the game has one
`FollowCamera`, and `cameras.single_mut()` finds it. `examples/levels` lost its
`Kept.player` in the same way, and `examples/hopper` its `Run.level_root`.

**Gained:** two fields less to keep right, and one failure less: a handle that was
set, to an entity that is gone, was silently skipped by the `if let` above. The
recorded run of the game (its screens, choices, places, memory per level and sound
levels, 13 printed lines) is the same to the digit.

## What was left alone, and why

Not everything should be moved. These were kept as they are, on purpose:

| Example | What it still does by hand | Why |
|---|---|---|
| `examples/walker` | Calls `Character::walk` itself | It is the example *of* that call: the capsule, the crouch, the ledge guard, one line each. `examples/motor` is the same level walked by a `MoveIntent` |
| `examples/bumps` | Calls `Character::walk` itself | It is the example *of* the collision calls: the walk, the rays of the watcher and of its own camera, all on a `Collision` it builds in code and builds again when the door moves. The watcher and the camera are chained after the walk, so they see the player's place in the same frame. With a `MoveIntent` they could too, in `PostUpdate`, `.after(Ps2Systems::Jobs)` ([Order against the engine](../lifecycle/engine.md)); it would show less. Its properties are components now |
| `examples/levels` | Calls `Levels::switch_to` and asks `Levels::progress` every frame | It is the example of those calls, which the guide [Levels and loading](../levels.md) teaches first. `examples/doors` is the same by `LevelExit`, `Traveller`, `PlaceAtSpawn` and the level flow's messages. Tried: a `LevelLoaded` reader and `PlaceAtSpawn` gave the same run and 97 KiB more of program |
| `examples/gleamway` | Walks by `Character::walk`, reads its actions from `Actions`, chooses its animation itself, makes its own way from level to level | [A whole small game](../showcase.md#what-it-does-by-hand-and-why) has the four reasons. In short: after the walk the character is pushed out of a second collision, and the `MoveIntent` job walks on one; and its recorded run is kept the same to the frame. The push alone could now be a system `.after(Ps2Systems::Jobs)`; the walk in one function is easier to follow |

The lesson of the last two rows: the component way is the default, and it is not free.
Each engine feature a program names for the first time brings its code along, and a
conversion that shows nothing new is not worth 100 KiB of a console's 4096.

## Common mistakes

### One fact in two places

From `examples/bot/tests/guide.rs`, lines 633-641:

```rust
// Wrong: the same fact twice. Nothing keeps them alike.
fn spawn_wrong(mut commands: Commands) {
    commands.spawn((Bot::Chase, Chasing(false)));
}

// Right: one component is the state, and what follows from it is asked of it.
fn is_chasing(bot: &Bot) -> bool {
    *bot == Bot::Chase
}
```

The same mistake, larger: a Bevy state `Game::Paused` **and** a `paused: bool` in a
resource; a `Bot::Search` **and** a `searching_since` that is set in another system; a
state of the game that mirrors the engine's level phase but is set by guessing when
the level is in, where a message says so (`follow`, in
[Messages between systems](../ecs-and-state-machines.md#7-messages-between-systems)). If a second value can
be worked out from the state, work it out. If it cannot (a clock, a place), make it a
component that `enter` puts on and takes off, so that it is there exactly as long as
the state.

### Changing a Bevy state and reading it in the same frame

From `examples/bot/tests/guide.rs`, lines 648-661:

```rust
// Wrong: `set` asks for the state; `state` is what it was when the frame began.
fn catch_wrong(state: Res<State<Game>>, mut next: ResMut<NextState<Game>>) {
    next.set(Game::Caught);
    if *state.get() == Game::Caught {
        // never in this frame
    }
}

// Right: what belongs to the new state is a system of its own.
fn main() {
    App::new()
        .add_systems(OnEnter(Game::Caught), say_caught)
        .add_systems(Update, comfort.run_if(in_state(Game::Caught)));
}
```

The other half of the same mistake: the systems of the old state **still run for the
rest of the frame** in which the change was asked for. In the bot nothing follows
`catch` in the chain, so nothing can go wrong; if `act` came after it, the bots would
take one more step.

### Systems in no order

From `examples/bot/tests/guide.rs`, lines 675-684:

```rust
// Wrong: three systems, in whatever order Bevy picks, and it may pick another
// one in the next build.
fn main_wrong() {
    App::new().add_systems(Update, (decide, enter, act));
}

// Right: said once, where the systems are added.
fn main() {
    App::new().add_systems(Update, (decide, enter, act).chain());
}
```

Without the order the game still runs, and usually looks right: if `enter` happens to
run before `decide`, a bot gets its colour and its clock one frame late, and a state
of half a second lasts a frame longer on one build than on another. Checks with exact
frames (like the bot's) catch it; eyes do not.

### A message read behind a run condition

From `examples/bot/tests/guide.rs`, lines 694-703:

```rust
// Wrong: the level arrives while the game is not `Playing`; two frames later
// the message is gone, and this reader has never run.
fn main_wrong() {
    App::new().add_systems(Update, level_in.run_if(in_state(Game::Playing)));
}

// Right: the reader runs in every state, and decides inside what to do.
fn main() {
    App::new().add_systems(Update, level_in);
}
```

### Writing a component that did not change

`*bot = next;` every frame makes `Changed<Bot>` true every frame, and `enter` starts
the bot's clock again each time: the bot never leaves `Notice`. Write only when the
value differs ([step 3](the-bot.md#step-3-a-state-that-ends-by-itself-and-what-happens-once)). The same goes for what the engine watches: a `Text` or a
`Transform` written every frame with the same value is drawn or worked out again
every frame.

### An entity kept where a query would do

`struct Level { root: Entity }` in a resource, `player: Option<Entity>` in another.
They work until the entity is despawned by something else (a level change, a
`DespawnOnExit`). Give the thing a marker and ask for it: `Query<Entity, With<Pond>>`.

### A state machine in the wrong kind of state

A Bevy state for what one enemy does works with one enemy and cannot work with two.
A component on a "game" entity for title, playing and over works, but gives up
`OnEnter`, `in_state` and `DespawnOnExit`, and every system begins with the same `if`.
The table in [Two kinds of state](../ecs-and-state-machines.md#4-two-kinds-of-state)
is the test.

Back to [ECS and state machines](../ecs-and-state-machines.md).
