# ECS and state machines

How to build a game's behaviour here when you come from Godot, or from a game that was
one big `update()` function. The short answer: what a thing **is** and what it is
**doing** are components on it; small functions (systems) go over every thing that has
the components they ask for; and a state machine is one enum, in a component for each
object or in a Bevy state for the whole game.

The page has one worked example, a bot that is built up in five steps
([`examples/bot`](../examples/bot/src/lib.rs) is the last step), and pairs of code from
this repository's examples as they were before and after they were moved to this way.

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

**Not run on a console yet.** `examples/bot` passes its checks on a PC (at 50 and at
60 frames a second) and in a browser, and links for the console (1836 KiB of the
4096 KiB a program may have); nobody has watched it on a TV.

Every Rust snippet on this page is compiled: it is a piece of an example, or of
[`examples/bot/tests/guide.rs`](../examples/bot/tests/guide.rs), and
`cargo test -p bot --test guide` fails if one is not. A line of three dots stands for
lines left out.

## Contents

1. [From nodes and scripts to components and systems](#1-from-nodes-and-scripts-to-components-and-systems)
2. [Components are data](#2-components-are-data)
3. [Systems go over queries](#3-systems-go-over-queries)
4. [Two kinds of state](#4-two-kinds-of-state)
5. [Who changes a state, and when it takes effect](#5-who-changes-a-state-and-when-it-takes-effect)
6. [Movement and animation from state](#6-movement-and-animation-from-state)
7. [Messages between systems](#7-messages-between-systems)
8. [Timers](#8-timers)
9. [The bot, in five steps](#9-the-bot-in-five-steps)
10. [Try changing](#10-try-changing)
11. [Before and after](#11-before-and-after)
12. [Common mistakes](#12-common-mistakes)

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
- **A state** is an enum that says what the entity is doing now (section 4).

An entity is what its components say it is. This is all there is to "a slow blue
chaser at x = 250":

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

```rust
.property::<Pickup>("Pickup")
.property::<Goal>("Goal")
```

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

```rust
.add_systems(Update, (control, chase).chain())
```

## 4. Two kinds of state

**A state of one object** is a component. Each bot has its own, and two bots can be in
two states:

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
| Costs | The component, and the systems you write | Bevy's state code, once the first state is there: about 285 KB of a web program, measured in `examples/bricks` ([section 11](#11-before-and-after)) |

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

- **`enter`** does what happens **once** on entering a state. `Changed<Bot>` finds
  only the entities whose state was written since the system last ran:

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

- **`act`** does what happens **every frame** in a state. It reads the state and never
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

```rust
fn by_controller() -> (PlayerInput, MoveFromAction) {
    (PlayerInput(Port::ONE), MoveFromAction::new(MOVE).jump(HOP))
}
```

A character that is not a player gets its `ActionState` written by a system, and
nothing later can tell the difference (`examples/actors`):

```rust
actions.set_axis(MOVE, SIDES[(frame / SIDE) as usize % 4]);
if frame % SIDE == 10 {
    actions.tap(JUMP);
    story.taps += 1;
}
```

**Animation.** The game does not call an animation player when the state changes. It
gives the entity a table, state by state, and the engine plays what the table says
whenever the state component is another one (`examples/states`):

```rust
AnimateByState::<Move>::new()
    .with_blend(BLEND)
    .with(Move::Idle, "Idle")
    .with(Move::Walk, StateClip::named("Walk").paced())
    .with(Move::Run, StateClip::named("Run").with_blend(RUN_BLEND))
```

The state enum needs one thing for that, a number for each state:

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

```rust
/// A bot gives chase. Written by `decide`, read by whoever cares.
#[derive(Message)]
struct Spotted {
    bot: Entity,
}
```

```rust
if next == Bot::Chase {
    spotted.write(Spotted { bot: entity });
}
```

and another system counts them:

```rust
chases.0 += spotted.read().count() as u32;
```

Use a message when the thing is a moment (was hit, gave chase, a level arrived, a jump
began), and a component or a state when it lasts (is chasing, is loading). The engine
tells its own moments the same way, and what they mean is the game's to say: the engine
reports that something was hit, and a system of the game's takes the health
([Rules are yours](rules.md)). `examples/hopper` plays its jump sound from one:

```rust
fn jump_sound(mut jumped: MessageReader<Jumped>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    for _ in jumped.read() {
        audio.play(sounds.jump, 200);
    }
}
```

A message often becomes a state. The engine's level flow tells its phases, and one
system of `examples/doors` makes them the game's state:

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
never sees it ([Messages](lifecycle/messages.md), and the last mistake in section 12).

## 8. Timers

A state that ends by itself needs a clock. `Delay` is a component that the engine
counts down; the machine puts it on when the state is entered and asks it in `decide`:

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

## 9. The bot, in five steps

A bot stands in a field. It is idle until it sees the player; it takes notice for half
a second; it gives chase; when it loses sight of the player it goes to where it last
saw it and searches there for two seconds; then it is idle again.

| From | When | To |
|---|---|---|
| `Idle` | it sees the player | `Notice` |
| `Notice` | half a second has passed | `Chase` |
| `Notice` | it loses sight of the player | `Search` |
| `Chase` | it loses sight of the player | `Search` |
| `Search` | it sees the player again | `Notice` |
| `Search` | two seconds have passed | `Idle` |

Each step is a program that runs. The first four are in
[`examples/bot/tests/guide.rs`](../examples/bot/tests/guide.rs); the fifth is the
example. `control`, the same in every step, moves the player's square by the stick.

### Step 1: things that follow

No state yet. Two components, one system over a query. Both squares come after the
player from the first frame, one slower than the other.

```rust
/// A marker: no data, it only says "this entity is the player".
#[derive(Component)]
pub struct Player;

/// Data: how fast this entity goes after the player, in pixels a second.
#[derive(Component)]
struct Chaser {
    speed: f32,
}

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_systems(Startup, setup)
        .add_systems(Update, (control, chase).chain())
        .run();
}

fn setup(mut commands: Commands) {
    // An entity is what its components say it is: a white square the stick moves...
    commands.spawn((
        Player,
        square(20.0, WHITE),
        Transform::from_xyz(-150.0, 0.0, 2.0),
    ));
    // ...and two blue ones that come after it, one slower than the other.
    for (x, speed) in [(150.0, 120.0), (250.0, 60.0)] {
        commands.spawn((
            Chaser { speed },
            square(28.0, BLUE),
            Transform::from_xyz(x, 0.0, 1.0),
        ));
    }
}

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

### Step 2: a state for each bot

The bot chases only while it sees the player. What it is doing becomes a component,
and the one system becomes two: `decide` changes the state, `act` does what it says.

```rust
/// What a bot is doing. A component: each bot has its own.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bot {
    #[default]
    Idle,
    Chase,
}

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_systems(Startup, setup)
        .add_systems(Update, (control, decide, act).chain())
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Player,
        square(20.0, WHITE),
        Transform::from_xyz(-150.0, 0.0, 2.0),
    ));
    for x in [150.0, 250.0] {
        commands.spawn((
            Bot::Idle,
            square(28.0, BLUE),
            Transform::from_xyz(x, 0.0, 1.0),
        ));
    }
}

/// Changes the state: the only system that does.
fn decide(players: Query<&Transform, With<Player>>, mut bots: Query<(&mut Bot, &Transform)>) {
    let Ok(player) = players.single() else { return };
    for (mut bot, at) in &mut bots {
        let sees = at.translation.distance(player.translation) < SIGHT;
        let next = if sees { Bot::Chase } else { Bot::Idle };
        if next != *bot {
            *bot = next;
        }
    }
}

/// Does what the state says, every frame.
fn act(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Bot>)>,
    mut bots: Query<(&Bot, &mut Transform, &mut Quad)>,
) {
    let Ok(player) = players.single() else { return };
    for (bot, mut at, mut quad) in &mut bots {
        match bot {
            Bot::Idle => quad.color = BLUE,
            Bot::Chase => {
                quad.color = RED;
                let way = (player.translation - at.translation).truncate();
                let step = CHASE_SPEED * time.delta_secs();
                if way.length() > step {
                    at.translation += (way.normalize() * step).extend(0.0);
                }
            }
        }
    }
}
```

The nearer bot turns red and comes when the player is within 150 pixels; the farther
one stays blue until the player is near it too. Each has its own `Bot`.

`act` sets the colour every frame here, which is a waste: the colour changes only
when the state does. The next step moves it.

### Step 3: a state that ends by itself, and what happens once

A bot that has seen the player looks for half a second before it moves. That is a
third state with a clock, and a third system, `enter`, for what happens once: the
colour, and the clock put on or taken off.

```rust
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bot {
    #[default]
    Idle,
    /// Has seen the player, and looks for half a second before it moves.
    Notice,
    Chase,
}

impl Bot {
    fn color(self) -> Color {
        match self {
            Bot::Idle => BLUE,
            Bot::Notice => YELLOW,
            Bot::Chase => RED,
        }
    }
}

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_systems(Startup, setup)
        .add_systems(Update, (control, decide, enter, act).chain())
        .run();
}
...
fn decide(
    players: Query<&Transform, With<Player>>,
    mut bots: Query<(&mut Bot, &Transform, Option<&Delay>)>,
) {
    let Ok(player) = players.single() else { return };
    for (mut bot, at, timer) in &mut bots {
        let sees = at.translation.distance(player.translation) < SIGHT;
        let time_up = timer.is_some_and(Delay::finished);
        let next = match *bot {
            Bot::Idle if sees => Bot::Notice,
            Bot::Notice if time_up => Bot::Chase,
            Bot::Notice | Bot::Chase if !sees => Bot::Idle,
            same => same,
        };
        // Written only when it is another state: `Changed<Bot>` then means "entered".
        if next != *bot {
            *bot = next;
        }
    }
}

/// What happens once, on entering a state.
fn enter(mut entered: Query<(Entity, &Bot, &mut Quad), Changed<Bot>>, mut commands: Commands) {
    for (entity, &bot, mut quad) in &mut entered {
        quad.color = bot.color();
        // The engine counts a `Delay` down by itself; `decide` asks it.
        if bot == Bot::Notice {
            commands.entity(entity).insert(Delay::new(NOTICE_SECONDS));
        } else {
            commands.entity(entity).remove::<Delay>();
        }
    }
}

fn act(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Bot>)>,
    mut bots: Query<(&Bot, &mut Transform)>,
) {
    let Ok(player) = players.single() else { return };
    for (bot, mut at) in &mut bots {
        if *bot != Bot::Chase {
            continue;
        }
        let way = (player.translation - at.translation).truncate();
        let step = CHASE_SPEED * time.delta_secs();
        if way.length() > step {
            at.translation += (way.normalize() * step).extend(0.0);
        }
    }
}
```

(`setup` is the one of step 2.) Two things carry the step:

- **`if next != *bot`.** Writing a component marks it changed even when the value is
  the same. `decide` writes only when the state is another one, and that is what lets
  `enter` use `Changed<Bot>` as "entered". (The table in section 10 shows what happens
  without the `if`.)
- **`enter` is after `decide` in the chain**, so a state entered in a frame gets its
  colour and its clock in the same frame.

### Step 4: something remembered, and a message

A bot that loses sight of the player does not stop at once: it goes to where it last
saw the player, and searches there for two seconds. That needs a place to go
(`LastSeen`, one more component) and a fourth state. Other parts of the game want to
know when a bot gives chase: a message.

```rust
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bot {
    #[default]
    Idle,
    Notice,
    Chase,
    /// Goes to where it last saw the player, for two seconds.
    Search,
}

impl Bot {
    /// How long the state lasts by itself, if it ends by itself.
    fn seconds(self) -> Option<f32> {
        match self {
            Bot::Notice => Some(NOTICE_SECONDS),
            Bot::Search => Some(SEARCH_SECONDS),
            Bot::Idle | Bot::Chase => None,
        }
    }
...
}

/// Where a bot last saw the player.
#[derive(Component, Default)]
struct LastSeen(Vec2);

/// A bot gives chase. Written by `decide`, read by whoever cares.
#[derive(Message)]
struct Spotted {
    bot: Entity,
}

#[derive(Resource, Default)]
struct Chases(u32);

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .init_resource::<Chases>()
        .add_message::<Spotted>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, decide, enter, act, tell).chain())
        .run();
}
...
fn decide(
    players: Query<&Transform, With<Player>>,
    mut bots: Query<(Entity, &mut Bot, &Transform, &mut LastSeen, Option<&Delay>)>,
    mut spotted: MessageWriter<Spotted>,
) {
    let Ok(player) = players.single() else { return };
    let player = player.translation.truncate();
    for (entity, mut bot, at, mut last, timer) in &mut bots {
        let sees = at.translation.truncate().distance(player) < SIGHT;
        if sees {
            last.0 = player;
        }
        let time_up = timer.is_some_and(Delay::finished);
        let next = match *bot {
            Bot::Idle | Bot::Search if sees => Bot::Notice,
            Bot::Notice if !sees => Bot::Search,
            Bot::Notice if time_up => Bot::Chase,
            Bot::Chase if !sees => Bot::Search,
            Bot::Search if time_up => Bot::Idle,
            same => same,
        };
        if next != *bot {
            *bot = next;
            if next == Bot::Chase {
                spotted.write(Spotted { bot: entity });
            }
        }
    }
}

fn enter(mut entered: Query<(Entity, &Bot, &mut Quad), Changed<Bot>>, mut commands: Commands) {
    for (entity, &bot, mut quad) in &mut entered {
        quad.color = bot.color();
        match bot.seconds() {
            Some(seconds) => commands.entity(entity).insert(Delay::new(seconds)),
            None => commands.entity(entity).remove::<Delay>(),
        };
    }
}

fn act(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Bot>)>,
    mut bots: Query<(&Bot, &LastSeen, &mut Transform)>,
) {
    let Ok(player) = players.single() else { return };
    for (bot, last, mut at) in &mut bots {
        let (to, speed) = match bot {
            Bot::Idle | Bot::Notice => continue,
            Bot::Chase => (player.translation.truncate(), CHASE_SPEED),
            Bot::Search => (last.0, SEARCH_SPEED),
        };
        let way = to - at.translation.truncate();
        let step = speed * time.delta_secs();
        if way.length() > step {
            at.translation += (way.normalize() * step).extend(0.0);
        }
    }
}

/// Another system hears of it, the same frame (it runs after `decide`).
fn tell(mut spotted: MessageReader<Spotted>, mut chases: ResMut<Chases>) {
    chases.0 += spotted.read().count() as u32;
}
```

Adding a state was: one value in the enum, its lines in `decide`'s `match`, its
length in `seconds`, its colour, its arm in `act`. The compiler asks for the last
three: a `match` that does not cover the new value does not build.

`enter` no longer names any state. The table of which state has a clock is
`Bot::seconds`, and inserting a `Delay` over an old one replaces it: on going from
`Notice` to `Search`, the clock starts again with the new length.

### Step 5: the state of the whole game

A bot that gives chase and reaches the player ends the game: "CAUGHT", until START
begins a new one. That is not a state of a bot. Everything stops for it, so it is a
Bevy state, and this is [`examples/bot`](../examples/bot/src/lib.rs).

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

```rust
.add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
...
.init_state::<Game>()
.add_message::<Spotted>()
.add_systems(Startup, setup)
.add_systems(OnEnter(Game::Playing), begin)
.add_systems(OnEnter(Game::Caught), say_caught)
.add_systems(
    Update,
    (
        start_script,
        // The game's rules, in this order, and only while it is played.
        (control, decide, enter, act, catch)
            .chain()
            .run_if(in_state(Game::Playing)),
        again.run_if(in_state(Game::Caught)),
        // In every state: a message is read whatever the game is doing.
        tell,
        witness,
    )
        .chain(),
)
```

Four small systems are new. One asks for the state:

```rust
/// A bot that gives chase has reached the player: the whole game changes state.
fn catch(
    players: Query<&Transform, With<Player>>,
    bots: Query<(&Bot, &Transform)>,
    mut next: ResMut<NextState<Game>>,
) {
    let Ok(player) = players.single() else { return };
    let player = player.translation.truncate();
    let caught = bots
        .iter()
        .any(|(bot, at)| *bot == Bot::Chase && at.translation.truncate().distance(player) < TOUCH);
    if caught {
        // Asked for here; the state changes at the start of the next frame.
        next.set(Game::Caught);
    }
}
```

one runs when it is entered, and what it makes is taken away when the state is left:

```rust
/// On entering `Game::Caught`: the words. They go when the state is left.
fn say_caught(mut commands: Commands) {
    commands.spawn((
        Text::new("CAUGHT - START: AGAIN", 3, Color(255, 232, 150)),
        Transform::from_xyz(0.0, 0.0, 6.0),
        DespawnOnExit(Game::Caught),
    ));
}
```

one runs only in it:

```rust
/// In `Game::Caught`: START plays again. (`begin` runs when `Playing` is entered.)
fn again(gamepads: Query<&Gamepad>, mut next: ResMut<NextState<Game>>) {
    if gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::Start))
    {
        next.set(Game::Playing);
    }
}
```

and one puts everything back when a game begins:

```rust
fn begin(
    mut all: Query<(&Start, &mut Transform)>,
    mut bots: Query<&mut Bot>,
    mut chases: ResMut<Chases>,
) {
    for (start, mut at) in &mut all {
        at.translation = start.0.extend(at.translation.z);
    }
    for mut bot in &mut bots {
        if *bot != Bot::Idle {
            *bot = Bot::Idle;
        }
    }
    chases.0 = 0;
}
```

The three systems of the machine did not change from step 4. They do not know that
the game can be caught: the run condition stops them. And the two kinds of state meet
in `begin`: entering the game's state sets each bot's state, and `enter` (which finds
them changed) takes their clocks away and makes them blue.

What the example checks, at a fixed frame of a recorded run: the order of the first
bot's states; the frame it noticed in; that it looked for half a second and searched
for two; that it does not move while idle; that `Changed<Bot>` found it once for each
state entered; that the second bot was idle all along; the messages; that the game was
caught the frame after the touch, that nothing moved while it was caught though the
stick was pushed, that the words were there exactly as long as the state, and that
START put everything back. The script counts in seconds, so the same checks pass at
50 and at 60 frames a second.

## 10. Try changing

Each row was done in `examples/bot/src/lib.rs` and run with `./x pc bot --release
--test`, which plays the recorded script and prints the first bot's states with the
frame each began in. The last column is what that run printed. Unchanged, at 50
frames a second, it prints:

```text
first bot [(Idle, 0), (Notice, 47), (Chase, 72), (Search, 121), (Idle, 221),
           (Notice, 288), (Chase, 313), (Idle, 401)], entered [7, 0], spotted 2,
game [(Playing, 0), (Caught, 356), (Playing, 401)]        14 passed, 0 failed
```

| Change | What the run printed | Why |
|---|---|---|
| `SIGHT` from 150 to 250 | `Notice` at 22 (was 47), `Chase` at 47, no `Search` at all, caught at 225. 4 checks fail | The bot sees the player sooner, and the player's run to the left never gets it out of sight: the chase goes on to the end of the field |
| `NOTICE_SECONDS` from 0.5 to 0 | `(Notice, 47), (Chase, 48)`: one frame of `Notice`, not none. Caught at 235. 3 checks fail | The `Delay` is put on by `enter` in frame 47 and has run out at the end of it; `decide` sees that in frame 48. A state always lasts one frame at least. For no pause, leave the state out of the `match` |
| `SEARCH_SECONDS` from 2 to 5 | `(Search, 121), (Notice, 288)`: the bot never goes back to `Idle`. 2 checks fail | It is still searching when the player comes back, and the arrow from `Search` to `Notice` is taken |
| `CHASE_SPEED` from 120 to 240 (faster than the player's 200) | Caught at 129, while the player runs away. One chase, not two. 4 checks fail | Nothing else changed: the machine is the same, only `act` goes further in a frame |
| In `decide`, write `*bot = next;` without the `if next != *bot` | `[(Idle, 0), (Notice, 47), (Search, 92)]` and nothing after; `entered [430, 430]`; never caught. 11 checks fail | Every write marks the component changed, so `enter` runs for both bots in all 430 frames and starts the clock again each time: no state with a clock ever ends. The bot leaves `Notice` only when the player goes out of sight |
| `(control, enter, decide, act, catch)`: `enter` before `decide` | `Chase` at 73 (was 72), `Idle` at 220 after `Search` at 119, caught at 363. 2 checks fail: both waits are one frame too long | `enter` finds a state in the frame after `decide` wrote it, so each clock starts a frame late. Everything still happens; it is only late, which nobody sees and a check with frames does |
| Take `.run_if(in_state(Game::Playing))` off the five systems | The same states and frames. 1 check fails: "caught, nothing moves though the stick is pushed" | The game is caught, the words are up, and the stick still moves the player's square under them |
| The second bot started at (120, 30) instead of (250, 160) | `entered [4, 6]`, `spotted 3`, caught at 274, and not by the first bot. 5 checks fail | Both see the player now, each at its own moment: the second notices first, loses the player later and catches it when it comes back, while the first has gone back to `Idle`. Two entities, two states, the same three systems |
| `region: Some(Region::Ntsc)` in the `DisplaySettings` | `(Notice, 57), (Chase, 88), (Search, 143), (Idle, 264)`, caught at 434 of 516 frames. 14 passed | 60 frames a second. Everything in the game is in seconds and in pixels a second, so the same thing happens at the same moments; `Notice` lasts 31 frames, the first number of frames that is not under half a second |

## 11. Before and after

Some examples of this repository were written before the engine had these components.
Four were moved to them without changing what they show (`bricks`, `hopper`, and parts
of `bumps` and `gleamway`); three were looked at and left, for reasons at the end of
this section. Each pair below is the old code (kept, shortened, in
[`guide.rs`](../examples/bot/tests/guide.rs)) and what is there now.

### One function with a `match` → a system for each state (`examples/bricks`)

Before, the phase of the game was a field of a resource, and one system did every
phase's work:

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

### A property asked by name → a component (`examples/hopper`, `examples/bumps`, `examples/gleamway`)

Before, every system that cared about gems asked for all spawned props and their
properties, and looked the name up for each of them, every frame:

```rust
gems: Query<(Entity, &GlobalTransform, &Properties), With<PropSpawn>>,
```

```rust
if properties.has("Pickup") && at.translation().distance(hopper.translation) < REACH
```

After, the name is written once, in `main` (section 2), and the query is the gems:

```rust
gems: Query<(Entity, &GlobalTransform), With<Pickup>>,
```

**Gained:** the string `"Pickup"` is in one place; a typing mistake in it is one line
to find, not a gem that silently is no gem in one system out of three; the query goes
over five gems and not over every prop of the level; the number of the property is
parsed once, when the level is spawned. **It costs** what the first `app.property`
brings into a program: about 106 KiB on the console (measured by adding one rule to
`scene`; see [Program size](inside/program-size.md#2-the-fix-features-become-jobs)).

### Walking by hand → an intent (`examples/hopper`)

Before, the game's own system called the capsule controller, and turned the character:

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
(the spawn in section 2), the script writes the intent while it plays, and then the
hopper is handed to the controller by two components:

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

### An entity kept in a resource → a marker and a query (`examples/gleamway`, `examples/levels`)

Before, the character that stays from level to level was an `Option<Entity>` in a
resource, set when it was made and looked up on every arrival:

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
yet" (the code is in section 2). The camera went the same way: the game has one
`FollowCamera`, and `cameras.single_mut()` finds it. `examples/levels` lost its
`Kept.player` in the same way, and `examples/hopper` its `Run.level_root`.

**Gained:** two fields less to keep right, and one failure less: a handle that was
set, to an entity that is gone, was silently skipped by the `if let` above. The
recorded run of the game (its screens, choices, places, memory per level and sound
levels, 13 printed lines) is the same to the digit.

### What was left alone, and why

Not everything should be moved. These were kept as they are, on purpose:

| Example | What it still does by hand | Why |
|---|---|---|
| `examples/walker` | Calls `Character::walk` itself | It is the example *of* that call: the capsule, the crouch, the ledge guard, one line each. `examples/motor` is the same level walked by a `MoveIntent` |
| `examples/bumps` | Calls `Character::walk` itself | Its own camera and its watcher must run after the walk in the same frame, and a game's system cannot be put after the engine's walk job. Its properties are components now |
| `examples/levels` | Calls `Levels::switch_to` and asks `Levels::progress` every frame | It is the example of those calls, which the guide [Levels and loading](levels.md) teaches first. `examples/doors` is the same by `LevelExit`, `Traveller`, `PlaceAtSpawn` and the level flow's messages. Tried: a `LevelLoaded` reader and `PlaceAtSpawn` gave the same run and 97 KiB more of program |
| `examples/gleamway` | Walks by `Character::walk`, reads its actions from `Actions`, chooses its animation itself, makes its own way from level to level | [A whole small game](showcase.md#what-it-does-by-hand-and-why) has the four reasons. In short: a second collision after the walk, and a recorded run that is kept the same to the frame |

The lesson of the last two rows: the component way is the default, and it is not free.
Each engine feature a program names for the first time brings its code along, and a
conversion that shows nothing new is not worth 100 KiB of a console's 4096.

## 12. Common mistakes

### One fact in two places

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
the level is in, where a message says so (`follow`, section 7). If a second value can
be worked out from the state, work it out. If it cannot (a clock, a place), make it a
component that `enter` puts on and takes off, so that it is there exactly as long as
the state.

### Changing a Bevy state and reading it in the same frame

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
value differs (step 3). The same goes for what the engine watches: a `Text` or a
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
The table in section 4 is the test.

## See it in

- [`examples/bot`](../examples/bot/src/lib.rs): this page's worked example.
- [`examples/guards`](../examples/guards/src/lib.rs): the same three systems with the
  engine's line of sight and a `MoveIntent`, on a level with walls
  ([Seeing and sensing](sight.md)).
- [`examples/states`](../examples/states/src/lib.rs): two state components on one
  character, and tables that choose the animation.
- [`examples/actors`](../examples/actors/src/lib.rs): input as a component, for
  players and for a robot.
- [`examples/doors`](../examples/doors/src/lib.rs): a game state that follows the
  engine's level flow.
- [`examples/lifecycle`](../examples/lifecycle/src/lib.rs): Bevy states, a sub-state
  for the pause, and the order of everything ([How a game runs](lifecycle/README.md)).
- [`examples/bricks`](../examples/bricks/src/lib.rs) and
  [`examples/hopper`](../examples/hopper/src/lib.rs): the converted examples of
  section 11, whole.
