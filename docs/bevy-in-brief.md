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
- [Reference](reference.md): every component and resource of `bevy_ps2`.
- [Bevy on the PS2](bevy-on-ps2.md): how Bevy was made to run on the console.
- Bevy's own [Quick Start](https://bevyengine.org/learn/quick-start/introduction/) and
  [examples](https://github.com/bevyengine/bevy/tree/main/examples): the ECS parts
  apply here unchanged; the rendering, window and asset parts do not.

## The features of this chapter, one by one

### Bevy's App and ECS on the console

#### What it is

A game is an ordinary Bevy `App`: entities, components, systems, resources, messages,
`Time`, parents and `GlobalTransform`. [`Ps2Plugin`](reference.md#ps2plugin) is what
makes that app run on a PlayStation 2, a PC and the web: it opens the screen, reads the
controllers, and runs one `App::update()` for every frame the TV shows.

#### Turn it on

Add `Ps2Plugin` to the app and name the program's start with `ps2_rt::entry!`. The game
is a `no_std` library with no platform-specific code. Each Bevy crate is a dependency of
its own with `default-features = false`, as the examples' `Cargo.toml` files show.

#### Smallest example

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ps2::Ps2Plugin;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Ps2Plugin` | | The runner, the clocks, the controllers, transforms, drawing and sound |
| [`bevy_ps2::small_app()`](reference.md#small_app) | | `App::new()` without Bevy's list of reflected types: about 400 KB less of program when reflection is on |
| cargo feature `reflect` | off | Bevy's reflection; about 430 KiB of a console program |
| [`DisplaySettings`](reference.md#displaysettings) | the console's own | Inserted before the plugin: the TV standard, the clock, the picture's shape |
| Your systems | | In `Startup` and `Update`; a system that looks at the finished previous frame goes in `First` |

#### Blender properties

None: this is set in code.

#### Example program

- [`quads`](getting-started.md#the-quads-example): a Bevy game loop with 500 bouncing rectangles.
- [`ecs-bench`](measuring.md#the-ecs-bench-example): what the `App` and the ECS cost in time and
  memory.
- [`gleamway`](examples/gleamway.md): a whole game, started with `small_app()`.

#### Used in

Every example in which `Ps2Plugin` or `small_app` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Ps2Plugin` at `examples/aim/src/lib.rs` line 171 |  |
| [`aim-targets`](aim.md#the-aim-targets-example) | `Ps2Plugin` at `examples/aim-targets/src/lib.rs` line 151 |  |
| [`assets`](assets.md#the-assets-example) | `Ps2Plugin` at `examples/assets/src/lib.rs` line 37 |  |
| [`auto-lod`](lod.md#the-auto-lod-example) | `Ps2Plugin` at `examples/auto-lod/src/lib.rs` line 90 |  |
| [`beep`](audio.md#the-beep-example) | `Ps2Plugin` at `examples/beep/src/lib.rs` line 32 |  |
| [`bigvram`](measuring.md#the-bigvram-example) | `Ps2Plugin` at `examples/bigvram/src/lib.rs` line 58 |  |
| [`bricks`](examples/bricks.md) | `Ps2Plugin` at `examples/bricks/src/lib.rs` line 128 |  |
| [`bumps`](collision.md#the-bumps-example) | `Ps2Plugin` at `examples/bumps/src/lib.rs` line 167 |  |
| [`cameras`](camera.md#the-cameras-example) | `Ps2Plugin` at `examples/cameras/src/lib.rs` line 149 |  |
| [`climb`](climbing.md#the-climb-example) | `Ps2Plugin` at `examples/climb/src/lib.rs` line 159 |  |
| [`cubes`](models.md#the-cubes-example) | `Ps2Plugin` at `examples/cubes/src/lib.rs` line 36 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Ps2Plugin` at `examples/debugs/src/lib.rs` line 94 |  |
| [`display`](display.md#the-display-example) | `Ps2Plugin` at `examples/display/src/lib.rs` line 85 |  |
| [`dusk`](lighting.md#the-dusk-example) | `Ps2Plugin` at `examples/dusk/src/lib.rs` line 96 |  |
| [`echoes`](audio.md#the-echoes-example) | `Ps2Plugin` at `examples/echoes/src/lib.rs` line 112 |  |
| [`embers`](particles.md#the-embers-example) | `Ps2Plugin` at `examples/embers/src/lib.rs` line 156 |  |
| [`extras`](models.md#the-extras-example) | `Ps2Plugin` at `examples/extras/src/lib.rs` line 186 |  |
| [`feet`](ik.md#the-feet-example) | `Ps2Plugin` at `examples/feet/src/lib.rs` line 102 |  |
| [`fog`](effects.md#the-fog-example) | `Ps2Plugin` at `examples/fog/src/lib.rs` line 78 |  |
| [`forage`](examples/forage.md) | `Ps2Plugin` at `examples/forage/src/lib.rs` line 214 |  |
| `fullcolour` | `Ps2Plugin` at `examples/fullcolour/src/lib.rs` line 109 |  |
| [`gallery`](examples/gallery.md) | `Ps2Plugin` at `examples/gallery/src/lib.rs` line 93 |  |
| [`gleamway`](examples/gleamway.md) | `Ps2Plugin` at `examples/gleamway/src/lib.rs` line 312; `small_app` at line 310 |  |
| `grabs` | `Ps2Plugin` at `examples/grabs/src/lib.rs` line 154 |  |
| [`hopper`](examples/hopper.md) | `Ps2Plugin` at `examples/hopper/src/lib.rs` line 128 |  |
| [`jukebox`](audio.md#the-jukebox-example) | `Ps2Plugin` at `examples/jukebox/src/lib.rs` line 115 |  |
| [`lantern`](lighting.md#the-lantern-example) | `Ps2Plugin` at `examples/lantern/src/lib.rs` line 127 |  |
| [`launches`](assets.md#the-launches-example) | `Ps2Plugin` at `examples/launches/src/lib.rs` line 112 |  |
| [`layers`](animation.md#the-layers-example) | `Ps2Plugin` at `examples/layers/src/lib.rs` line 100 |  |
| [`ledges`](climbing.md#the-ledges-example) | `Ps2Plugin` at `examples/ledges/src/lib.rs` line 168 |  |
| [`levels`](levels.md#the-levels-example) | `Ps2Plugin` at `examples/levels/src/lib.rs` line 167 |  |
| `lod-props` | `Ps2Plugin` at `examples/lod-props/src/lib.rs` line 171 |  |
| [`menu`](ui.md#the-menu-example) | `Ps2Plugin` at `examples/menu/src/lib.rs` line 112 |  |
| [`mist`](effects.md#the-mist-example) | `Ps2Plugin` at `examples/mist/src/lib.rs` line 110 |  |
| [`mixes`](effects.md#the-mixes-example) | `Ps2Plugin` at `examples/mixes/src/lib.rs` line 81 |  |
| [`models`](models.md#the-models-example) | `Ps2Plugin` at `examples/models/src/lib.rs` line 31 |  |
| [`motor`](characters.md#the-motor-example) | `Ps2Plugin` at `examples/motor/src/lib.rs` line 203 |  |
| [`music`](audio.md#the-music-example) | `Ps2Plugin` at `examples/music/src/lib.rs` line 29 |  |
| [`pictures`](2d.md#the-pictures-example) | `Ps2Plugin` at `examples/pictures/src/lib.rs` line 40 |  |
| [`players`](input.md#the-players-example) | `Ps2Plugin` at `examples/players/src/lib.rs` line 99 |  |
| [`puppet`](animation.md#the-puppet-example) | `Ps2Plugin` at `examples/puppet/src/lib.rs` line 88 |  |
| [`quads`](getting-started.md#the-quads-example) | `Ps2Plugin` at `examples/quads/src/lib.rs` line 42 |  |
| [`rally`](examples/rally.md) | `Ps2Plugin` at `examples/rally/src/lib.rs` line 99 |  |
| [`saves`](saves.md#the-saves-example) | `Ps2Plugin` at `examples/saves/src/lib.rs` line 22 |  |
| [`scene`](examples/scene.md) | `Ps2Plugin` at `examples/scene/src/lib.rs` line 68 |  |
| [`screens`](ui.md#the-screens-example) | `Ps2Plugin` at `examples/screens/src/lib.rs` line 267 |  |
| [`slots`](saves.md#the-slots-example) | `Ps2Plugin` at `examples/slots/src/lib.rs` line 182 |  |
| [`sparks`](particles.md#the-sparks-example) | `Ps2Plugin` at `examples/sparks/src/lib.rs` line 95 |  |
| [`sprites`](2d.md#the-sprites-example) | `Ps2Plugin` at `examples/sprites/src/lib.rs` line 35 |  |
| [`stress`](measuring.md#the-stress-example) | `Ps2Plugin` at `examples/stress/src/lib.rs` line 85 |  |
| `surfaces` | `Ps2Plugin` at `examples/surfaces/src/lib.rs` line 120 |  |
| [`sweeps`](collision.md#the-sweeps-example) | `Ps2Plugin` at `examples/sweeps/src/lib.rs` line 156 |  |
| [`targets`](aim.md#the-targets-example) | `Ps2Plugin` at `examples/targets/src/lib.rs` line 187 |  |
| [`tiles`](examples/tiles.md) | `Ps2Plugin` at `examples/tiles/src/lib.rs` line 400 |  |
| [`tweens`](time.md#the-tweens-example) | `Ps2Plugin` at `examples/tweens/src/lib.rs` line 164 |  |
| [`walker`](characters.md#the-walker-example) | `Ps2Plugin` at `examples/walker/src/lib.rs` line 182 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**. Measured there: an empty
  `App::update()` takes 297 µs; 5000 entities with one movement system take 1137 µs a
  frame; an empty `App` uses 43 KB of heap and 5000 entities 693 KB.
- Only Bevy's core runs here: `bevy_ecs`, `bevy_app`, `bevy_time`, the gamepad part of
  `bevy_input`, `bevy_transform`, `bevy_math`. Bevy's own renderer, windows, sound,
  assets and UI do not; the engine has its own in their place.
- There is no `std`: use `core` and `alloc`.
- The work of an engine feature starts when the game first uses it. Until then it takes
  no time in a frame and its code is not in the program.
- On the web only games built on `Ps2Plugin`, or programs that run to completion, work.

#### Guide and reference

- Guide: [Bevy in brief](#where-ps2plugin-fits),
  [Bevy on the console](inside/bevy-on-the-console.md#2-which-parts-of-bevy-can-run-there)
- Reference: [`Ps2Plugin`](reference.md#ps2plugin), [`small_app`](reference.md#small_app)
- Related features: [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame),
  [Frame counters](debugging.md#frame-counters), [The controller](input.md#the-controller)
