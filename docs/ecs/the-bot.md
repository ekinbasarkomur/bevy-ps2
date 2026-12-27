# The bot, in five steps

How a bot is built up from two squares that follow the player to a small game. The ideas
it uses are explained in [ECS and state machines](../ecs-and-state-machines.md), one at a time; here
they come together.

![The example bot on screen: a white square, an orange one and a blue one, and a line of text](../images/examples/bot.png)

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
[`examples/bot/tests/guide.rs`](../../examples/bot/tests/guide.rs); the fifth is the
example. `control`, the same in every step, moves the player's square by the stick.

## Step 1: things that follow

No state yet. Two components, one system over a query. Both squares come after the
player from the first frame, one slower than the other.

From `examples/bot/tests/guide.rs`, lines 62-111:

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

## Step 2: a state for each bot

The bot chases only while it sees the player. What it is doing becomes a component,
and the one system becomes two: `decide` changes the state, `act` does what it says.

From `examples/bot/tests/guide.rs`, lines 119-182:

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

## Step 3: a state that ends by itself, and what happens once

A bot that has seen the player looks for half a second before it moves. That is a
third state with a clock, and a third system, `enter`, for what happens once: the
colour, and the clock put on or taken off.

From `examples/bot/tests/guide.rs`, lines 190-282:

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
  `enter` use `Changed<Bot>` as "entered". (The table under [Try changing](#try-changing) shows
  what happens without the `if`.)
- **`enter` is after `decide` in the chain**, so a state entered in a frame gets its
  colour and its clock in the same frame.

## Step 4: something remembered, and a message

A bot that loses sight of the player does not stop at once: it goes to where it last
saw the player, and searches there for two seconds. That needs a place to go
(`LastSeen`, one more component) and a fourth state. Other parts of the game want to
know when a bot gives chase: a message.

From `examples/bot/tests/guide.rs`, lines 290-422:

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

## Step 5: the state of the whole game

A bot that gives chase and reaches the player ends the game: "CAUGHT", until START
begins a new one. That is not a state of a bot. Everything stops for it, so it is a
Bevy state, and this is [`examples/bot`](../../examples/bot/src/lib.rs).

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

From `examples/bot/src/lib.rs`, lines 147-170:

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

From `examples/bot/src/lib.rs`, lines 307-322:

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

From `examples/bot/src/lib.rs`, lines 324-331:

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

From `examples/bot/src/lib.rs`, lines 333-341:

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

From `examples/bot/src/lib.rs`, lines 205-219:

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

## Try changing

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

## The `bot` example

### What it shows

Step 5 of this page, whole: two bots, each with its own state in a component
(`enum Bot { Idle, Notice, Chase, Search }`), and three systems that are the machine:
`decide` (the only one that changes the state), `enter` (once on entering, found with
`Changed<Bot>`) and `act` (every frame). A `Delay` ends the states that end by
themselves, a `Spotted` message tells when a bot gives chase, and a Bevy state for the
whole game (`Playing`, `Caught`) stops the machine and shows its words with `OnEnter`
and `DespawnOnExit`.

### Picture

![The example bot on screen: the player in white, one bot in orange, one in blue, and a line of text](../images/examples/bot.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bot --run` |
| In a browser | `./x web bot --run` |
| On a console | `./x ps2 bot --release --run` |
| Its checks | `./x pc bot --test`, `./x web bot --test`, `./x ps2 bot --release --test` |

### Controls

Left stick or d-pad: move. START, once caught: play again. (Keyboard, on the web and in
the PC's window: W A S D or arrows, Enter.) In a test and on a console a recording plays
the first 8.6 seconds.

### Its assets

None: everything is made in code.

### A tour of the source

`examples/bot/src/lib.rs` is in two halves. The first is the game, the code of
[step 5](#step-5-the-state-of-the-whole-game): the constants, `Bot`, the components and
the message, `Game`, `main` and the small systems. `decide`, `enter` and `act` are the
ones to read first.

The second half is for the checks. `script` is a recorded controller, written in tenths
of a second so that it is the same at 50 and at 60 frames a second:

From `examples/bot/src/lib.rs`, lines 406-413:

```rust
/// What the recorded controller does, part by part (the moments above).
fn script(hz: u32) -> Recording {
    let frames = |from: u32, to: u32| frame_of(to, hz) - frame_of(from, hz);
    Recording::new()
        .wait(frame_of(at::WALK_IN, hz))
        .stick(1.0, 0.0, frames(at::WALK_IN, at::STAND))
        .wait(frames(at::STAND, at::RUN))
        .stick(-1.0, 0.0, frames(at::RUN, at::HIDE))
```

`witness` runs last in every frame and writes down what it sees (the states with the
frame each began in, the messages, how far things moved). `checks` compares that once,
after 8.6 seconds.

`examples/bot/tests/guide.rs` holds steps 1 to 4 and the other snippets of this chapter,
so that they are compiled.

### What it checks

14 checks (`./x pc bot --test` runs them and prints each with `ok` or `FAIL`). After the
colon is what each proves:

- the first bot went idle, notice, chase, search, idle; then notice and chase again, and
  idle in the new game: four of the six arrows of the table at the top
  of this page
- it noticed in the frame the player came within its sight: `decide` runs after `control`
- it looked for half a second before it gave chase, both times: the clock of `Notice`
- it searched for two seconds after it lost sight of the player, and gave up: a new
  `Delay` replaces the old one
- idle and noticing it stands still: `act` moves it in the other states only
- `Changed<Bot>` found it once for each state it entered: the state is written only when
  it is another one
- the second bot, out of sight, was idle all the time and never entered a state: each bot
  has its own
- a message was written each time it gave chase, and read by another system: `Spotted`
- the game went playing, caught, playing: the state of the whole game
- the game was caught in the frame after the bot reached the player: a state asked for is
  entered next frame
- caught, nothing moves though the stick is pushed: the rules run only while the game is
  played
- the words of the caught state were there while it lasted, and went with it:
  `DespawnOnExit`
- START began a new game the frame after: everything at its start, every bot idle, no
  timer left
- something was drawn: three squares and one text

### Ideas to change

The table under [Try changing](#try-changing) has nine, each with what the run printed.
Three to begin with:

| Change | What happens |
|---|---|
| `SIGHT` from 150 to 250 | The bot sees the player sooner and never loses it: there is no `Search` |
| `CHASE_SPEED` from 120 to 240 | It is faster than the player, and catches it on the first run |
| Take the `if next != *bot` out of `decide` | `enter` runs every frame and starts the clock again each time: the bot never gives chase |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 176 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 197 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 147 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `tests/guide.rs` line 514; `PropSpawn` at line 514 |
| [Your own properties](../blender-properties.md#your-own-properties) | `Properties` at `tests/guide.rs` line 514 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `tests/guide.rs` line 552; `SceneId` at line 543 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `tests/guide.rs` line 554 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.collision` at `tests/guide.rs` line 557 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 459 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 143 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 144 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 224; `GamepadButton` at line 337 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 468 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 407; `self_play` at line 465 |
| [Level flow by components and messages](../levels/flow.md#level-flow-by-components-and-messages) | `LevelLoaded` at `tests/guide.rs` line 692 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `tests/guide.rs` line 520 |
| [Messages and observers](../lifecycle/messages.md) | `add_message` at `src/lib.rs` line 152; `MessageWriter` at line 245 |
| [States](../lifecycle/states.md) | `OnEnter` at `src/lib.rs` line 154; `NextState` at line 311; `DespawnOnExit` at line 329 |
| [Update systems](../lifecycle/update.md) | `run_if` at `src/lib.rs` line 163 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 569 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Delay` at `src/lib.rs` line 244 |
| [The order things happen in](../workflow/kinds.md#the-order-things-happen-in) | `LevelLoaded` at `tests/guide.rs` line 692 |

- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`Delay`](../reference.md#delay),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`Text`](../reference.md#text). Crates:
  `bevy_app`, `bevy_ecs`, `bevy_input`, `bevy_math`, `bevy_ps2`, `bevy_state`,
  `bevy_time`, `bevy_transform`, `ps2-rt`.

### Console status

Passed on a console on 27 December 2026: 14 of 14 checks.

### Files

- `examples/bot/src/lib.rs`: the program
- `examples/bot/tests/guide.rs`: the earlier steps, the code as it was "before", and the
  test that reads this chapter's pages

### See also

- [`guards`](../sight/guards.md): the same three systems with the engine's line of sight
  and a `MoveIntent`, on a level with walls.
- [`workflow`](../workflow/example.md#the-workflow-example): bots placed in Blender, and
  a spawner that makes them.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.

**Next:** [Before and after, and common mistakes](before-and-after.md).
