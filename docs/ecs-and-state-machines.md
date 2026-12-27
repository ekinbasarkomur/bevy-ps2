# ECS and state machines

How to build a game's behaviour here when you come from Godot, or from a game that was
one big `update()` function. The short answer: what a thing **is** and what it is
**doing** are components on it; small functions (systems) go over every thing that has
the components they ask for; and a state machine is one enum, in a component for each
object or in a Bevy state for the whole game.

The chapter is three pages:

| Page | What is in it |
|---|---|
| This page | The ideas, one at a time, each with a piece of a real example |
| [The bot, in five steps](ecs/the-bot.md) | One program built up from two squares to a whole game, a table of things to change in it, and the example [`bot`](ecs/the-bot.md#the-bot-example) |
| [Before and after, and common mistakes](ecs/before-and-after.md) | Code of this repository's examples before and after it was moved to this way, what that gained and cost, and the mistakes everyone makes once |

```sh
./x pc bot --run     # a window: W A S D move, Enter is START
./x web bot --run    # the same in a browser
./x pc bot --test    # its 14 checks
```

![The example bot on screen: a white square, an orange one and a blue one, and a line of text](images/examples/bot.png)

*`examples/bot` three seconds into its script: the player (white) has run away, the
nearer bot (orange) searches where it last saw it, the farther one (blue) has seen
nothing and is idle.*

**You need** [Rust in brief](rust-in-brief.md) and [Bevy in brief](bevy-in-brief.md).
The chapter [How a game runs](lifecycle/README.md) says *when* each kind of system
runs; this page says *how to cut a game into them*.

`examples/bot` passes its 14 checks on a PC (at 50 and at 60 frames a second), in a browser,
and on a console (27 December 2026, at 50; 1834 KiB of the 4096 KiB a program may have, 2.3 ms
of work a frame). Nobody has watched it on a TV.

Every Rust snippet of this chapter is compiled: it is a piece of an example, or of
[`examples/bot/tests/guide.rs`](../examples/bot/tests/guide.rs), and
`cargo test -p bot --test guide` fails if one is not. The line above a snippet says where
it is from. A line of three dots stands for lines left out.

## Contents

1. [From nodes and scripts to components and systems](#1-from-nodes-and-scripts-to-components-and-systems)
2. [Components are data](#2-components-are-data)
3. [Systems go over queries](#3-systems-go-over-queries)
4. [Two kinds of state](#4-two-kinds-of-state)
5. [Who changes a state, and when it takes effect](#5-who-changes-a-state-and-when-it-takes-effect)
6. [Movement and animation from state](#6-movement-and-animation-from-state)
7. [Messages between systems](#7-messages-between-systems)
8. [Timers](#8-timers)

## 1. From nodes and scripts to components and systems

| In Godot, or in one big update function | Here |
|---|---|
| A node with a script | An entity: a number, with components on it |
| The script's variables (`var speed = 120`) | A component with fields: `Chaser { speed: 120.0 }` |
| A group (`add_to_group("enemies")`) | A marker component: `struct Enemy;`, found with `With<Enemy>` |
| `_process(delta)` on every node | One system that goes over every entity of its query |
| `enum State { IDLE, CHASE }` and `match state:` in the script | An enum that is a component, and a system that matches on it |
| The scene that is on (`change_scene_to_file`), or a global `game_state` | A Bevy state: `enum Game { Playing, Caught }` |
| `_ready` of the new scene, `_exit_tree` of the old | Systems in `OnEnter(Game::Caught)` and `OnExit(Game::Caught)` |
| A signal | A message: one system writes it, others read it |
| A `Timer` node | A `Delay` or `Cooldown` component |
| An exported variable set in the editor | A custom property in Blender, turned into a component by `app.property::<T>("Name")` |
| An array of the enemies kept by the game | Nothing: a query finds them |

The last row is the one that changes how a game is written. Nothing keeps a list of
the bots. A bot is whatever has a `Bot` component: spawn one, and every system that
asks for `Bot` finds it; despawn it, and there is no list it would have to be taken
out of.

## 2. Components are data

A component is a struct or an enum with `#[derive(Component)]`. It has no functions
that the engine calls. There are three kinds worth telling apart:

From `examples/bot/tests/guide.rs`, lines 62-70:

```rust
/// A marker: no data, it only says "this entity is the player".
#[derive(Component)]
pub struct Player;

/// Data: how fast this entity goes after the player, in pixels a second.
#[derive(Component)]
struct Chaser {
    speed: f32,
}
```

- **A marker** has no fields. It is there to be asked for: `With<Player>`.
- **Data** is what differs from one entity to the next: a speed, a health, a beat to
  walk.
- **A state** is an enum that says what the entity is doing now ([section 4](#4-two-kinds-of-state)).

An entity is what its components say it is. This is all there is to "a slow blue
chaser at x = 250":

From `examples/bot/tests/guide.rs`, lines 88-94:

```rust
for (x, speed) in [(150.0, 120.0), (250.0, 60.0)] {
    commands.spawn((
        Chaser { speed },
        square(28.0, BLUE),
        Transform::from_xyz(x, 0.0, 1.0),
    ));
}
```

The engine's features are components of the same kind. The character of
`examples/hopper` walks, turns the way it goes and jumps because of what it is spawned
with, and no system of the game moves it:

From `examples/hopper/src/lib.rs`, lines 220-228:

```rust
let player = commands
    .spawn((
        Hopper,
        MoveIntent::default().speeds(SPEED, SPEED, SPEED),
        FaceMovement { turn_speed: TURN },
        character(),
        Transform::from_translation(start),
    ))
    .id();
```

What a level's file says about an object becomes a component too. The pond's gems
carry a custom property `Pickup` with a number, set in Blender. One line in `main`
says what it means:

From `examples/hopper/src/lib.rs`, lines 164-165:

```rust
.property::<Pickup>("Pickup")
.property::<Goal>("Goal")
```

From `examples/hopper/src/lib.rs`, lines 113-122:

```rust
/// Something to take, from the level's `Pickup` property. Its number is the place in
/// the order the script takes them in.
#[derive(Component)]
struct Pickup(f32);

impl FromProperty for Pickup {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Pickup(value.number()?))
    }
}
```

From then on a gem is `With<Pickup>`, like anything made in code.

### Markers instead of handles

A game that is one big function keeps what it made in variables: `player`, `camera`,
`level_root`. Here the same thing is a marker and a query. `examples/gleamway` keeps
its character and its camera from level to level; this is how it finds them, and how
it knows whether they have been made yet:

From `examples/gleamway/src/world.rs`, lines 327-335:

```rust
// The character and its camera stay from level to level: they are found by what
// they are (a `Player`, a `FollowCamera`), and made if there is none yet.
let player = match players.single_mut() {
    Ok((player, mut at, mut character)) => {
        *at = Transform::from_translation(start);
        character.rising = 0.0;
        player
    }
    Err(_) => {
```

A handle in a resource can go stale (the entity was despawned, the resource still has
its number). A query cannot.

## 3. Systems go over queries

A system is a function. Its parameters say what it reads and what it changes, and Bevy
calls it once a frame (if it is in `Update`):

From `examples/bot/tests/guide.rs`, lines 97-111:

```rust
/// Runs once a frame, for every entity with a `Chaser` and a `Transform`.
fn chase(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Chaser>)>,
    mut chasers: Query<(&Chaser, &mut Transform)>,
) {
    let Ok(player) = players.single() else { return };
    for (chaser, mut at) in &mut chasers {
        let way = (player.translation - at.translation).truncate();
        let step = chaser.speed * time.delta_secs();
        if way.length() > step {
            at.translation += (way.normalize() * step).extend(0.0);
        }
    }
}
```

Three things to see in it:

- **There is no `Chaser::update`.** The function runs once and the `for` goes over
  both chasers. With two hundred of them it is the same function.
- **`players.single()`** is how "the player" is found: the one entity the query
  matches. If there is none (or two), the system does nothing this frame.
- **`Without<Chaser>`** is there because both queries touch `Transform` and one of
  them changes it. Bevy must know that no entity is in both; the filter says so.

Keep systems small and give each one job. The order between them is said once, where
they are added ([Update systems](lifecycle/update.md) has every way to say it):

From `examples/bot/tests/guide.rs`, line 76:

```rust
.add_systems(Update, (control, chase).chain())
```

## 4. Two kinds of state

**A state of one object** is a component. Each bot has its own, and two bots can be in
two states:

From `examples/bot/src/lib.rs`, lines 74-86:

```rust
/// What a bot is doing. A component: each bot has its own.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bot {
    /// Stands where it is.
    #[default]
    Idle,
    /// Has seen the player, and looks for [`NOTICE_SECONDS`] before it moves.
    Notice,
    /// Goes after the player.
    Chase,
    /// Goes to where it last saw the player, for [`SEARCH_SECONDS`].
    Search,
}
```

**A state of the whole game** is a Bevy state. There is one value of it, and Bevy has
schedules that run when it changes:

From `examples/bot/src/lib.rs`, lines 126-133:

```rust
/// The state of the whole game.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Playing,
    /// A bot has reached the player. START plays again.
    Caught,
}
```

| | A component (`enum Bot`) | A Bevy state (`enum Game`) |
|---|---|---|
| How many | One for each entity that has it | One for the whole game |
| Changed by | Writing the component: `*bot = Bot::Chase` | Asking: `next.set(Game::Caught)` |
| Takes effect | At once: the next system in the chain reads the new value | At the start of the next frame, before `Update` |
| Run once on entering | A system with `Changed<Bot>` that you write (`enter`, below) | `OnEnter(Game::Caught)` |
| Run only in it | `match` in the system, or `continue` | `.run_if(in_state(Game::Caught))` |
| Clean up on leaving | By hand, in the entering system | `DespawnOnExit(Game::Caught)` on what belongs to it |
| Can carry data | Yes: `Jump { left: f32 }` | Better not: every value is a different state |
| Costs | The component, and the systems you write | Bevy's state code, once the first state is there: about 285 KB of a web program, measured in `examples/bricks` ([Before and after](ecs/before-and-after.md#one-function-with-a-match--a-system-for-each-state-examplesbricks)) |

Which one to use:

- **Something every object of a kind has for itself** (what an enemy does, whether a
  door is open, what the body of a character is doing): a component.
- **Something the whole program is in** (title, loading, playing, paused, over; the
  serve and the flight of a ball game): a Bevy state. The test is whether whole
  systems should stop running in it.
- **Something of the one player** is a judgement. If systems of the game should stop
  with it (the player is in a dialogue: nothing walks), it is a state of the game.
  If only the player's own systems care (it is crouching), it is a component.

A game usually has both, and they meet in one place: the object machines run only
in some game states. This is `examples/bot`:

From `examples/bot/src/lib.rs`, lines 160-166:

```rust
// The game's rules, in this order, and only while it is played.
(control, decide, enter, act, catch)
    .chain()
    .run_if(in_state(Game::Playing)),
again.run_if(in_state(Game::Caught)),
// In every state: a message is read whatever the game is doing.
tell,
```

## 5. Who changes a state, and when it takes effect

### One system changes it

Give every state machine **one system that changes the state, and nothing else that
does**. In `examples/guards` and in the bot it is called `decide`: what the object
senses comes in, a state goes out. When a guard does something odd there is one
function to read.

From `examples/bot/src/lib.rs`, lines 255-265:

```rust
let next = match *bot {
    Bot::Idle | Bot::Search if sees => Bot::Notice,
    Bot::Notice if !sees => Bot::Search,
    Bot::Notice if time_up => Bot::Chase,
    Bot::Chase if !sees => Bot::Search,
    Bot::Search if time_up => Bot::Idle,
    same => same,
};
// Written only when it is another state: `Changed<Bot>` then means "entered".
if next != *bot {
    *bot = next;
```

The `match` is the whole diagram: each line is one arrow, `from if why => to`. The
last line is "otherwise stay".

Two more systems make the pattern, each with one job:

**`enter`** does what happens **once** on entering a state. `Changed<Bot>` finds only the
entities whose state was written since the system last ran:

From `examples/bot/src/lib.rs`, lines 275-284:

```rust
fn enter(mut entered: Query<(Entity, &Bot, &mut Quad), Changed<Bot>>, mut commands: Commands) {
    for (entity, &bot, mut quad) in &mut entered {
        quad.color = bot.color();
        // The engine counts a `Delay` down by itself; `decide` asks it.
        match bot.seconds() {
            Some(seconds) => commands.entity(entity).insert(Delay::new(seconds)),
            None => commands.entity(entity).remove::<Delay>(),
        };
    }
}
```

**`act`** does what happens **every frame** in a state. It reads the state and never
writes it.

They run in that order, chained: `(decide, enter, act).chain()`.

### When a change takes effect

| What was changed | Who sees the new value, and when |
|---|---|
| A component, by writing it (`*bot = Bot::Chase`) | Every system that runs later in the same frame. A system that ran earlier sees it next frame |
| A component, by a command (`commands.entity(e).insert(Delay::new(0.5))`) | After the system that asked: the next system of a chain finds it. See [Commands](lifecycle/commands.md) |
| A Bevy state (`next.set(Game::Caught)`) | Nobody in this frame. At the start of the next frame, before `Update`, Bevy runs `OnExit` of the old state and `OnEnter` of the new one; `in_state` is true from then on |
| A message written | Readers that run later in this frame; readers that ran earlier, next frame. After two frames it is gone |

The bot's checks hold the third row to the frame: `catch` asks for `Game::Caught` in
the frame the bot touches the player, and the game *is* caught in the next one.

From `examples/bot/src/lib.rs`, lines 318-321:

```rust
if caught {
    // Asked for here; the state changes at the start of the next frame.
    next.set(Game::Caught);
}
```

So in a frame in which a Bevy state was asked for, **the rest of that frame still
runs in the old state**. Do not read `State<Game>` after `set` and expect the new
value; put what belongs to the new state in `OnEnter`, or in a system with `in_state`.
[States](lifecycle/states.md) has the exact order.

## 6. Movement and animation from state

A state machine should say **what the object wants**, and leave the doing to
components of the engine. Then the machine is short, and the same engine code moves
the player, a guard and a robot.

**Movement.** A character with a `MoveIntent` is walked by the engine: walls, steps,
gravity, jumping. The machine writes where it wants to go. This is the whole of what
a guard does in each of its states (`examples/guards`):

From `examples/guards/src/lib.rs`, lines 157-175:

```rust
match guard {
    Guard::Patrol => {
        if intent.head_for(here, beat.ends[beat.next]) < ARRIVED {
            beat.next = 1 - beat.next;
        }
    }
    // `Seen::point` is where the player is while in sight, and where it was
    // last seen while it is only remembered.
    Guard::Chase => {
        intent.head_for(here, seen.point);
    }
    Guard::Search => {
        intent.stop();
        at.rotate_y(LOOK_ROUND * time.delta_secs());
    }
    Guard::Return => {
        intent.head_for(here, beat.ends[0]);
    }
}
```

**Input** is the same idea one step earlier. A character has an `ActionState`
(what is pressed, for this character); `PlayerInput(Port::ONE)` makes the engine fill
it from a controller, and `MoveFromAction` writes it into the `MoveIntent`. That is
the hopper's whole connection to the controller:

From `examples/hopper/src/lib.rs`, lines 264-266:

```rust
fn by_controller() -> (PlayerInput, MoveFromAction) {
    (PlayerInput(Port::ONE), MoveFromAction::new(MOVE).jump(HOP))
}
```

A character that is not a player gets its `ActionState` written by a system, and
nothing later can tell the difference (`examples/actors`):

From `examples/actors/src/lib.rs`, lines 357-361:

```rust
actions.set_axis(MOVE, SIDES[(frame / SIDE) as usize % 4]);
if frame % SIDE == 10 {
    actions.tap(JUMP);
    story.taps += 1;
}
```

**Animation.** The game does not call an animation player when the state changes. It
gives the entity a table, state by state, and the engine plays what the table says
whenever the state component is another one
([Animation from a state machine](animation/states.md#animation-from-a-state-machine)
has all of it):

From `examples/states/src/lib.rs`, lines 350-354:

```rust
AnimateByState::<Move>::new()
    .with_blend(BLEND)
    .with(Move::Idle, "Idle")
    .with(Move::Walk, StateClip::named("Walk").paced())
    .with(Move::Run, StateClip::named("Run").with_blend(RUN_BLEND))
```

The state enum needs one thing for that, a number for each state:

From `examples/states/src/lib.rs`, lines 139-143:

```rust
impl StateKey for Upper {
    fn key(&self) -> u32 {
        *self as u32
    }
}
```

Both happen in the engine's jobs, which run **after** the game's `Update`
([The engine's place in the frame](lifecycle/engine.md)): an intent written in
`Update` is walked in the same frame, and what `Update` reads of the character's place
is where the last frame left it.

## 7. Messages between systems

A message says that something **happened**, to whoever cares. The writer does not
know its readers. The bot's `decide` tells that a bot gives chase:

From `examples/bot/src/lib.rs`, lines 120-124:

```rust
/// A bot gives chase. Written by `decide`, read by whoever cares.
#[derive(Message)]
struct Spotted {
    bot: Entity,
}
```

From `examples/bot/src/lib.rs`, lines 266-268:

```rust
if next == Bot::Chase {
    spotted.write(Spotted { bot: entity });
}
```

and another system counts them:

From `examples/bot/src/lib.rs`, line 350:

```rust
chases.0 += spotted.read().count() as u32;
```

Use a message when the thing is a moment (was hit, gave chase, a level arrived, a jump
began), and a component or a state when it lasts (is chasing, is loading). The engine
tells its own moments the same way, and what they mean is the game's to say: the engine
reports that something was hit, and a system of the game's takes the health
([Rules are yours](rules.md)). `examples/hopper` plays its jump sound from one:

From `examples/hopper/src/lib.rs`, lines 425-429:

```rust
fn jump_sound(mut jumped: MessageReader<Jumped>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    for _ in jumped.read() {
        audio.play(sounds.jump, 200);
    }
}
```

A message often becomes a state. The engine's level flow tells its phases, and one
system of `examples/doors` makes them the game's state:

From `examples/doors/src/lib.rs`, lines 247-256:

```rust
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

One rule: **a system that reads messages must run every frame.** A message lives two
frames. A reader behind `run_if(in_state(..))` that is not running in those two frames
never sees it ([Messages](lifecycle/messages.md), and [the mistake](ecs/before-and-after.md#a-message-read-behind-a-run-condition)).

## 8. Timers

A state that ends by itself needs a clock. `Delay` is a component that the engine
counts down; the machine puts it on when the state is entered and asks it in `decide`:

From `examples/bot/src/lib.rs`, line 254:

```rust
let time_up = timer.is_some_and(Delay::finished);
```

where `timer` is `Option<&Delay>` in the query: a bot in a state without a clock has
none.

| You want | Use |
|---|---|
| A state that lasts N seconds | `Delay::new(n)` inserted in `enter`, `finished()` asked in `decide`, removed on entering a state without one |
| Something at most once every N seconds (a shot) | `Cooldown::new(n)` on the entity, `cooldown.trigger()` |
| A state that carries its own time | A field: `Jump { left: f32 }`, counted down by the system that owns the state (`examples/states`) |
| A system that runs every N seconds | `.run_if(on_timer(..))`, see [Recipes](lifecycle/recipes.md) |

What a `Delay` says in `Update` is how it stood at the end of the frame before: the
engine counts after the game's systems, and counts a new `Delay` from the frame it was
put on in. At 50 frames a second a state of half a second is entered in one frame and
left exactly 25 frames later. At 60 it is 31 frames, not 30: thirty steps of that
clock are a hair under half a second. The bot's checks ask for "the first frame in
which the time is up" and pass at both rates. [Time, tweens and random
numbers](time.md) has the rest.

## See it in

- [`bot`](ecs/the-bot.md#the-bot-example): this chapter's worked example.
- [`examples/guards`](../examples/guards/src/lib.rs): the same three systems with the
  engine's line of sight and a `MoveIntent`, on a level with walls
  ([Seeing and sensing](sight.md)).
- [`states`](animation/states.md#the-states-example): two state components on one
  character, and tables that choose the animation.
- [`examples/actors`](../examples/actors/src/lib.rs): input as a component, for
  players and for a robot.
- [`examples/doors`](../examples/doors/src/lib.rs): a game state that follows the
  engine's level flow.
- [`examples/lifecycle`](../examples/lifecycle/src/lib.rs): Bevy states, a sub-state
  for the pause, and the order of everything ([How a game runs](lifecycle/README.md)).
- [`examples/bricks`](../examples/bricks/src/lib.rs) and
  [`examples/hopper`](../examples/hopper/src/lib.rs): the converted examples of
  [Before and after](ecs/before-and-after.md), whole.

**Next:** [The bot, in five steps](ecs/the-bot.md).
