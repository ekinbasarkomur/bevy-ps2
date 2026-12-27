# Bevy in brief

[Bevy](https://bevyengine.org) is a game engine written in Rust. This project runs the
heart of Bevy on a PlayStation 2, so a game here is an ordinary Bevy game. This page
explains how a Bevy game is put together, with one tiny game, **Coin Catch**, that you
can build and play.

**At the end of this page you will know** what entities, components, systems,
resources, queries, `Commands`, schedules, messages and plugins are; how an `App` is
put together; where `bevy_ps2::Ps2Plugin` fits; and which parts of Bevy run on the
console and which are replaced. You need the Rust of [Rust in brief](rust-in-brief.md).

On this page: [the idea](#the-idea-entities-components-systems) ·
[the tiny game](#the-tiny-game-coin-catch) · [components](#components) ·
[entities and commands](#entities-and-commands) · [systems and queries](#systems-and-queries) ·
[resources](#resources) · [schedules](#schedules-when-a-system-runs) ·
[messages](#messages) · [plugins](#plugins) · [the app](#the-app) ·
[`Ps2Plugin`](#where-ps2plugin-fits) · [what runs on the console](#what-of-bevy-runs-on-the-console) ·
[the whole game](#the-whole-game).

## The idea: entities, components, systems

Bevy is built on an **ECS**: *Entity, Component, System*. Think of a spreadsheet:

| Entity | `Player` | `Coin` | `Quad` (a coloured rectangle) | `Transform` (a place) |
|---|---|---|---|---|
| 0 | yes | | 40×40, yellow | x 0, y −200 |
| 1 | | speed 120 | 16×16, gold | x −90, y 250 |
| 2 | | speed 75 | 16×16, gold | x 140, y 250 |

- An **entity** is a row: one thing in the game. It is only a number; it has no
  behaviour of its own.
- A **component** is a column: one piece of data that some entities have. An entity is
  whatever its components make it: the row with `Player`, `Quad` and `Transform` is the
  player's square, and the rows with `Coin`, `Quad` and `Transform` are coins.
- A **system** is a function that runs every frame on the rows that have certain
  columns. "For every row with `Coin` and `Transform`, move the `Transform` down by the
  coin's speed."

Data in components, behaviour in systems. The advantage: to make the player able to fall
like a coin, you give it a `Coin` component, and the falling system does the rest.

Two more pieces:

- A **resource** is one value for the whole game, not per entity: the score, the
  settings, the random number generator.
- A **message** is a note one system leaves for others: "a coin was caught".

## The tiny game: Coin Catch

Coins fall from the top of the screen. You move a square left and right with the d-pad
(the arrow keys on a PC or in a browser). Each coin you touch adds one to the score and
a new coin falls. Everything below is taken from this one file; [the whole
game](#the-whole-game) is at the end of the page, and it builds and runs on PS2, PC and
web.

## Components

A component is a struct with `#[derive(Component)]`:

```rust
/// Marks the one square the player moves.
#[derive(Component)]
struct Player;

/// A coin, and how fast it falls, in pixels a second.
#[derive(Component)]
struct Coin {
    speed: f32,
}
```

`Player` has no fields at all. It is a *marker*: its only use is that some entities
have it and others do not, so a system can find "the player".

The engine provides many ready components. Two are in this game:

- `Quad` (from `bevy_ps2`): a filled rectangle of a size and a colour.
- `Transform` (from Bevy): where a thing is, how it is turned, how large it is. In 2D the
  centre of the screen is `(0, 0)`, x grows to the right and y upwards, in pixels: a PAL
  screen goes from −320 to 320 across and from −256 to 256 up. A larger z is drawn on top.

## Entities and commands

An entity is made (*spawned*) with **`Commands`**, by giving it its components:

```rust
fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Quad { size: Vec2::splat(40.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, -200.0, 1.0),
    ));
}
```

`(Player, Quad {..}, Transform::..)` in brackets is a *tuple*: several values passed as
one. A function can return such a set, which keeps spawning code short:

```rust
/// The components of one new coin, somewhere along the top of the screen.
fn coin(rng: &mut Rng) -> (Coin, Quad, Transform) {
    (
        Coin { speed: rng.range(60.0, 180.0) },
        Quad { size: Vec2::splat(16.0), color: Color(250, 230, 90) },
        Transform::from_xyz(rng.range(-280.0, 280.0), 250.0, 0.0),
    )
}

fn spawn_coins(mut commands: Commands, mut rng: ResMut<Rng>) {
    for _ in 0..5 {
        commands.spawn(coin(&mut rng));
    }
}
```

`commands.entity(id).despawn()` removes an entity, and
`commands.entity(id).insert(component)` gives it one more component. Commands are
carried out after the system ends, not on the spot, so a system never pulls the floor
from under another one.

## Systems and queries

A **system** is a plain function. What it asks for in its parameters, Bevy hands it.
A **`Query`** asks for the entities that have certain components:

```rust
fn fall(time: Res<Time>, mut rng: ResMut<Rng>, mut coins: Query<(&mut Transform, &Coin)>) {
    for (mut transform, coin) in &mut coins {
        transform.translation.y -= coin.speed * time.delta_secs();
        if transform.translation.y < -260.0 {
            // Missed: back to the top.
            transform.translation.x = rng.range(-280.0, 280.0);
            transform.translation.y = 250.0;
        }
    }
}
```

Read the parameter `Query<(&mut Transform, &Coin)>` as: "every entity that has a
`Transform` and a `Coin`; I will change the `Transform` and only read the `Coin`". The
`&` and `&mut` are the same as in [Rust](rust-in-brief.md#references-and-borrowing).

`time.delta_secs()` is the time since the last frame: 0.02 s at 50 Hz, 0.0167 at 60 Hz.
Multiplying speeds by it makes the game run at the same speed on both kinds of TV.

A query can also filter. `With<Player>` means "only entities that have a `Player`, but I
do not need to read it". When exactly one entity should match, `single()` or
`single_mut()` gives it, or an error if there are none or several:

```rust
fn move_player(
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    let Some(gamepad) = gamepads.iter().next() else { return };
    let Ok(mut transform) = player.single_mut() else { return };
    transform.translation.x += gamepad.dpad().x * 300.0 * time.delta_secs();
}
```

The controller is itself an entity with a `Gamepad` component, which `Ps2Plugin` keeps
up to date. `gamepad.dpad()` is the d-pad as a `Vec2`: x is −1 for left, 1 for right
([Input](input.md)).

## Resources

A **resource** is a struct with `#[derive(Resource)]`, one for the whole game:

```rust
/// How many coins the player has caught. One for the whole game.
#[derive(Resource, Default)]
struct Score(u32);
```

A system asks for it with `Res<Score>` to read it or `ResMut<Score>` to change it.
`Res<Time>` and `ResMut<Rng>` above are resources too, put in by Bevy and by the engine.
`Default` lets Bevy create the first value (`Score(0)`) with
`app.init_resource::<Score>()`; `app.insert_resource(Score(10))` gives it one you
choose.

## Schedules: when a system runs

A **schedule** is a list of systems that Bevy runs together at one moment. The ones you
use most:

| Schedule | Runs | Use it for |
|---|---|---|
| `Startup` | once, before the first frame | spawning the first entities, loading files |
| `First` | at the start of every frame | (the engine reads the controller here) |
| `PreUpdate` | every frame, before `Update` | |
| `Update` | every frame | **your game's systems, nearly always** |
| `PostUpdate` | every frame, after `Update` | (animations, children following their parents) |
| `Last` | at the end of every frame | (the engine draws the frame and plays the sound here) |

Systems in one schedule run in an order Bevy picks, unless you say. `.chain()` says
"in this order":

```rust
.add_systems(Update, (fall, catch, cheer).chain());
```

so that coins first fall, then are caught, then cheered. Without it, `catch` could
look at coins before or after they moved this frame.

The whole order of a frame, what runs once and what runs when the game goes from one
screen to another, has a chapter of its own: [How a game runs](lifecycle/README.md).

## Messages

A **message** is a struct with `#[derive(Message)]`:

```rust
/// Sent by one system when a coin is caught, read by another.
#[derive(Message)]
struct Caught;
```

One system writes it with a `MessageWriter`, another reads it with a `MessageReader`.
The writer does not need to know who listens:

```rust
fn catch(
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut score: ResMut<Score>,
    mut caught: MessageWriter<Caught>,
    player: Query<&Transform, With<Player>>,
    coins: Query<(Entity, &Transform), With<Coin>>,
) {
    let Ok(player) = player.single() else { return };
    for (entity, transform) in &coins {
        if transform.translation.distance(player.translation) < 28.0 {
            score.0 += 1;
            caught.write(Caught);
            commands.entity(entity).despawn();
            commands.spawn(coin(&mut rng));
        }
    }
}

fn cheer(mut caught: MessageReader<Caught>, score: Res<Score>) {
    for _ in caught.read() {
        println!("caught one! {} so far", score.0);
    }
}
```

`Entity` in a query gives each entity's id, which is what `commands.entity(...)` needs.
Later, a sound or a flash could listen to `Caught` too, without a change to `catch`.
The engine sends messages of its own: a menu's choice (`MenuChosen`), two things that
start to overlap (`OverlapStarted`), an animation reaching a mark (`AnimationEvent`).

## Plugins

A **plugin** packs a part of a game (its resources, messages and systems) under one
name. It is a struct with a `build` function that adds them to the app:

```rust
/// Everything about coins, packed as one plugin.
struct CoinsPlugin;

impl Plugin for CoinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .add_message::<Caught>()
            .add_systems(Startup, spawn_coins)
            .add_systems(Update, (fall, catch, cheer).chain());
    }
}
```

`impl Plugin for CoinsPlugin` means "`CoinsPlugin` has the abilities of a plugin": the
trait idea of [Rust in brief](rust-in-brief.md#traits-and-derive). Small games do not
need plugins of their own; larger ones use them to keep the menu, the level and the HUD
apart.

## The app

The **`App`** is the game: the world of entities and resources, the schedules, and the
loop that runs them. `main` builds it and runs it:

```rust
fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_plugins(CoinsPlugin)
        .add_systems(Startup, spawn_player)
        .add_systems(Update, move_player)
        .run();
}
```

and `ps2_rt::entry!(main);` at the top of the file says that this `main` is where the
game starts, on the console, on a PC and in a browser.

`run()` never returns while the game is running: it updates the app once per TV frame.
(A game that comes near the console's limit for program size can write
`bevy_ps2::small_app()` instead of `App::new()`: the same app, 400 KB of program
smaller. See [Performance](performance.md#what-a-game-pays-for-what-it-does-not-use).)

## Where `Ps2Plugin` fits

`Ps2Plugin` is the one plugin that makes a Bevy app a PS2 game. Added first, it:

- **runs the app once per TV frame**, 50 or 60 times a second, and waits for the TV
  between frames;
- **sets up Bevy's time and input**, so `Res<Time>` counts real time and the controllers
  in ports 1 and 2 are `Gamepad` entities (on a PC and in a browser: the keyboard and
  gamepads, through the same API);
- **draws** every entity with a `Quad`, a `Sprite`, a `Text`, a `Mesh3d` and so on, at
  the end of every frame;
- **plays** the sounds asked of its `Audio` resource;
- **adds resources** the game can ask for: `Display`, `FrameStats`, `Scenes`, `Audio`,
  `Rng` and others ([Reference](reference.md)).

Everything else in the game is plain Bevy. The same file builds for all three platforms
because nothing in it names one.

## What of Bevy runs on the console

Bevy is made of many crates. The ones at its heart run on the PS2 **as they come from
crates.io, unchanged**, built without the parts that need an operating system:

| Bevy crate | What it gives a game |
|---|---|
| `bevy_ecs` | Entities, components, systems, queries, resources, commands, messages |
| `bevy_app` | `App`, plugins, schedules |
| `bevy_time` | `Time`, timers |
| `bevy_input` | `Gamepad`, buttons, sticks |
| `bevy_transform` | `Transform`, parents and children |
| `bevy_math` | `Vec2`, `Vec3`, `Quat`, `Mat4` |

What a full Bevy game on a PC gets from the rest of Bevy (a window, rendering with the
graphics card, sound, loading files, UI) needs an operating system and a modern
graphics card, so it is **replaced** by `bevy_ps2` with types of its own: `Quad`,
`Sprite`, `Mesh3d`, `Camera3d`, `Text`, `Audio`, `Scenes`, menus. Some have the same
names as Bevy's types but are the engine's, and simpler. Systems run one after another
rather than on several threads at once, since the console has one main core.

How that was done, what was tried and what had to be changed is the subject of
[Bevy on the PS2](bevy-on-ps2.md).

## The whole game

This is all of Coin Catch, one file:

```rust
//! Coin Catch: the tiny game of docs/bevy-in-brief.md.
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::Vec2;
use bevy_ps2::{Color, Ps2Plugin, Quad, Rng};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::println;

ps2_rt::entry!(main);

/// Marks the one square the player moves.
#[derive(Component)]
struct Player;

/// A coin, and how fast it falls, in pixels a second.
#[derive(Component)]
struct Coin {
    speed: f32,
}

/// How many coins the player has caught. One for the whole game.
#[derive(Resource, Default)]
struct Score(u32);

/// Sent by one system when a coin is caught, read by another.
#[derive(Message)]
struct Caught;

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_plugins(CoinsPlugin)
        .add_systems(Startup, spawn_player)
        .add_systems(Update, move_player)
        .run();
}

/// Everything about coins, packed as one plugin.
struct CoinsPlugin;

impl Plugin for CoinsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .add_message::<Caught>()
            .add_systems(Startup, spawn_coins)
            .add_systems(Update, (fall, catch, cheer).chain());
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Quad { size: Vec2::splat(40.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, -200.0, 1.0),
    ));
}

/// The components of one new coin, somewhere along the top of the screen.
fn coin(rng: &mut Rng) -> (Coin, Quad, Transform) {
    (
        Coin { speed: rng.range(60.0, 180.0) },
        Quad { size: Vec2::splat(16.0), color: Color(250, 230, 90) },
        Transform::from_xyz(rng.range(-280.0, 280.0), 250.0, 0.0),
    )
}

fn spawn_coins(mut commands: Commands, mut rng: ResMut<Rng>) {
    for _ in 0..5 {
        commands.spawn(coin(&mut rng));
    }
}

fn move_player(
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    let Some(gamepad) = gamepads.iter().next() else { return };
    let Ok(mut transform) = player.single_mut() else { return };
    transform.translation.x += gamepad.dpad().x * 300.0 * time.delta_secs();
}

fn fall(time: Res<Time>, mut rng: ResMut<Rng>, mut coins: Query<(&mut Transform, &Coin)>) {
    for (mut transform, coin) in &mut coins {
        transform.translation.y -= coin.speed * time.delta_secs();
        if transform.translation.y < -260.0 {
            // Missed: back to the top.
            transform.translation.x = rng.range(-280.0, 280.0);
            transform.translation.y = 250.0;
        }
    }
}

fn catch(
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut score: ResMut<Score>,
    mut caught: MessageWriter<Caught>,
    player: Query<&Transform, With<Player>>,
    coins: Query<(Entity, &Transform), With<Coin>>,
) {
    let Ok(player) = player.single() else { return };
    for (entity, transform) in &coins {
        if transform.translation.distance(player.translation) < 28.0 {
            score.0 += 1;
            caught.write(Caught);
            commands.entity(entity).despawn();
            commands.spawn(coin(&mut rng));
        }
    }
}

fn cheer(mut caught: MessageReader<Caught>, score: Res<Score>) {
    for _ in caught.read() {
        println!("caught one! {} so far", score.0);
    }
}
```

To play it, make a game from the starter and put this file in place of its `lib.rs`
(the game's name, here `catch`, must match the folder):

```sh
./x new catch
# replace games/catch/src/lib.rs with the code above
./x web catch --run        # then open http://localhost:8000/?game=catch
```

The terminal (or the panel beside the picture) prints a line for every coin caught.
Things to try, each a line or two: count misses in a second resource; make coins fall
faster as the score grows; end the game at ten with a `Text` that says so
([2D games](2d.md)).

## Where to go next

- [Getting started](getting-started.md): install the tools and run the examples.
- [Your first game](first-game.md): a 3D game made from the starter, step by step.
- [ECS and state machines](ecs-and-state-machines.md): how to cut a game into
  components, systems and states, coming from Godot or from one big update function.
- [Reference](reference.md): every component and resource of `bevy_ps2`.
- [Bevy on the PS2](bevy-on-ps2.md): how Bevy was made to run on the console.
- Bevy's own [Quick Start](https://bevyengine.org/learn/quick-start/introduction/) and
  [examples](https://github.com/bevyengine/bevy/tree/main/examples): the ECS parts
  apply here unchanged; the rendering, window and asset parts do not.
