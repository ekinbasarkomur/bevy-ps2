# Bevy in brief

[Bevy](https://bevyengine.org) is a game engine written in Rust. This project runs the
heart of Bevy on a PlayStation 2, so a game here is an ordinary Bevy game. This chapter
explains how a Bevy game is put together, with the code of real examples: mostly
[`quads`](first-programs.md#the-quads-example), the first program with a picture, which
you ran in [Getting started](getting-started.md).

![About 500 small coloured squares on a dark blue screen, a larger yellow square in the middle](images/examples/quads.png)
*`quads`: 502 entities, four kinds of component, one resource of its own, four systems.
Most ideas of this chapter are in its 223 lines.*

**At the end of this chapter you will know** what entities, components, systems,
resources, queries, `Commands`, schedules, states, messages and plugins are; how an
`App` is put together; where `bevy_ps2::Ps2Plugin` fits; and which parts of Bevy run on
the console and which are replaced. You need the Rust of
[Rust in brief](rust-in-brief.md).

In this chapter:

- [The idea](#the-idea-entities-components-systems): a game as a table.
- [Components](#components), [entities and commands](#entities-and-commands),
  [systems and queries](#systems-and-queries), [resources](#resources): the four things
  you write every day.
- [Schedules](#schedules-when-a-system-runs), [states](#states-one-screen-at-a-time),
  [messages](#messages) and [plugins](#plugins): how a game is kept in order as it grows.
- [Bevy's App and ECS on the console](#bevys-app-and-ecs-on-the-console): the app,
  what `Ps2Plugin` does, what of Bevy runs here, experiments, mistakes, costs, and every
  example that uses it.
- [A game to type in yourself: Coin Catch](#a-game-to-type-in-yourself-coin-catch).

## The idea: entities, components, systems

Bevy is built on an **ECS**: *Entity, Component, System*. Think of a spreadsheet. This
one is `quads` just after it has started:

| Entity | `Quad` (a coloured rectangle) | `Transform` (a place) | `Velocity` | `Player` |
|---|---|---|---|---|
| 0 | 14×14, some colour | x −113, y 87 | 2, −3 a frame | |
| … 499 more like it | | | | |
| 500 | 32×16, white | x −304, y 248 | | |
| 501 | 40×40, yellow | x 0, y 0 | | yes |

(The numbers of row 0 are made up for the table; the others are the example's.)

- An **entity** is a row: one thing in the game. It is only a number; it has no
  behaviour of its own.
- A **component** is a column: one piece of data that some entities have. An entity is
  whatever its components make it: the row with `Player`, `Quad` and `Transform` is the
  player's square, and the rows with `Velocity`, `Quad` and `Transform` are the
  rectangles that bounce.
- A **system** is a function that runs every frame on the rows that have certain
  columns. "For every row with `Velocity` and `Transform`, move the `Transform` by the
  velocity."

Data in components, behaviour in systems. The advantage: to make the player's square
bounce like the others, you give it a `Velocity` component, and the bouncing system does
the rest ([it is one of the experiments below](#try-changing)).

Three more pieces:

- A **resource** is one value for the whole game, not per entity: the score, the
  settings, the size of the screen.
- A **state** says which part of the game is on: the title screen, the game, the pause.
- A **message** is a note one system leaves for others: "this menu line was chosen".

## Components

A component is a struct (or an enum) with `#[derive(Component)]`. These are the two
that `quads` defines:

From `examples/quads/src/lib.rs`, lines 28-33:

```rust
/// Pixels moved per frame. Fixed per frame (not per second) so the test picture is the same every run.
#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct Player;
```

`Velocity` holds one value, a `Vec2` (a pair of numbers, x and y). `Player` has no
fields at all. It is a *marker*: its only use is that some entities have it and others do
not, so a system can find "the player".

A component with named fields looks like this, in the small game `bricks`:

From `examples/bricks/src/lib.rs`, lines 93-103:

```rust
#[derive(Component)]
struct Ball {
    /// Pixels a second; zero while the ball rides on the bat.
    velocity: Vec2,
}

/// A lantern, worth 10 points; `row` picks its colour and its sound.
#[derive(Component)]
struct Brick {
    row: usize,
}
```

The engine provides many ready components. Two are in `quads`:

- `Quad` (from `bevy_ps2`): a filled rectangle of a size and a colour.
- `Transform` (from Bevy): where a thing is, how it is turned, how large it is. In 2D the
  centre of the screen is `(0, 0)`, x grows to the right and y upwards, in pixels: a PAL
  screen goes from −320 to 320 across and from −256 to 256 up. A larger z is drawn on top.

## Entities and commands

An entity is made (*spawned*) with **`Commands`**, by giving it its components. This is
how `quads` makes the square you steer:

From `examples/quads/src/lib.rs`, lines 95-102:

```rust
    commands.spawn((
        Player,
        Quad {
            size: Vec2::splat(40.0),
            color: PLAYER,
        },
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
```

`(Player, Quad {..}, Transform::..)` in brackets is a *tuple*: several values passed as
one. `commands` is a parameter of the system this stands in,
`fn setup(mut commands: Commands, display: Res<Display>)`: a system that wants to spawn
asks for `Commands`.

`commands.spawn(..)` gives back a handle to the new entity, and `insert` on it adds one
more component. `mist` gives only its last post a shadow that way:

From `examples/mist/src/lib.rs`, lines 150-155:

```rust
        let mut entity = commands.spawn((
            Mesh3d::new(post, POST_COLOUR),
            Transform::from_xyz(POST_X, POST.y / 2.0, -distance),
        ));
        if i == POSTS.len() - 1 {
            entity.insert(BlobShadow {
```

For an entity that already exists, `commands.entity(id)` gives the same handle:
`commands.entity(id).insert(component)` adds a component and
`commands.entity(id).despawn()` removes the entity. The `id` comes from a query that
asks for `Entity`, as in `menu`, which removes the game's entities when the title screen
opens:

From `examples/menu/src/lib.rs`, lines 299-308:

```rust
fn end_game(
    mut commands: Commands,
    mut drift: ResMut<Drift>,
    drifters: Query<Entity, With<Drifter>>,
) {
    for entity in &drifters {
        commands.entity(entity).despawn();
    }
    drift.seconds = 0.0;
}
```

Commands are carried out after the system ends, not on the spot, so a system never pulls
the floor from under another one. The other side of that: an entity spawned in a system
cannot be found by a query in the same system.

## Systems and queries

A **system** is a plain function. What it asks for in its parameters, Bevy hands it.
A **`Query`** asks for the entities that have certain components:

From `examples/quads/src/lib.rs`, lines 105-120:

```rust
fn bounce(arena: Res<Arena>, mut quads: Query<(&mut Transform, &mut Velocity, &Quad)>) {
    for (mut transform, mut velocity, quad) in &mut quads {
        let limit = arena.0 - quad.size / 2.0;
        let p = &mut transform.translation;
        p.x += velocity.0.x;
        p.y += velocity.0.y;
        if p.x.abs() > limit.x {
            p.x = p.x.clamp(-limit.x, limit.x);
            velocity.0.x = -velocity.0.x;
        }
        if p.y.abs() > limit.y {
            p.y = p.y.clamp(-limit.y, limit.y);
            velocity.0.y = -velocity.0.y;
        }
    }
}
```

Read the parameter `Query<(&mut Transform, &mut Velocity, &Quad)>` as: "every entity
that has a `Transform`, a `Velocity` and a `Quad`; I will change the first two and only
read the `Quad`". The `&` and `&mut` are the same as in
[Rust](rust-in-brief.md#references-and-borrowing). The `for` loop then visits each such
entity: the 500 bouncers, and not the marker or the player, which have no `Velocity`.

A query can also filter. `With<Player>` means "only entities that have a `Player`, but I
do not need to read it". When exactly one entity should match, `single()` or
`single_mut()` gives it, or an error if there are none or several:

From `examples/quads/src/lib.rs`, lines 122-136:

```rust
fn steer(
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    stats: Res<FrameStats>,
    arena: Res<Arena>,
    mut player: Query<(&mut Transform, &mut Quad), With<Player>>,
) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    let (Some(gamepad), Ok((mut transform, mut quad))) =
        (gamepads.iter().next(), player.single_mut())
    else {
        return;
    };
```

The controller is itself an entity with a `Gamepad` component, which `Ps2Plugin` keeps
up to date; `gamepads.iter().next()` is the first one, if any is plugged in. The system
goes on to move the square:

From `examples/quads/src/lib.rs`, lines 145-146:

```rust
    // Speed in pixels per second: the same on 50 Hz and 60 Hz consoles.
    let step = direction * 240.0 * time.delta_secs();
```

`time.delta_secs()` is the time since the last frame: 0.02 s at 50 Hz, 0.0167 at 60 Hz.
Multiplying speeds by it makes the game run at the same speed on both kinds of TV.
`gamepad.left_stick()` and `gamepad.dpad()` give a stick or the d-pad as a `Vec2`: x is
−1 for left, 1 for right ([Input](input.md)).

One system may have several queries, but no two of them may be able to reach the same
component of the same entity when one of them asks for it as `&mut`. Where two queries
could overlap, Bevy stops the program when the system first runs. `Without<..>` tells
it that they do not overlap, as in `bricks`, where the bat, the ball and the bricks all
have a `Transform`:

From `examples/bricks/src/lib.rs`, lines 363-365:

```rust
    bats: Query<&Transform, With<Bat>>,
    mut balls: Query<(&mut Transform, &mut Ball), Without<Bat>>,
    bricks: Query<(Entity, &Transform, &Brick), (Without<Bat>, Without<Ball>)>,
```

## Resources

A **resource** is a struct with `#[derive(Resource)]`, one for the whole game. `quads`
has one:

From `examples/quads/src/lib.rs`, lines 35-37:

```rust
/// Half the size of the area quads bounce in, in pixels.
#[derive(Resource)]
struct Arena(Vec2);
```

It is put into the game with `insert_resource`, on the app or, as here, by a system
through `Commands`:

From `examples/quads/src/lib.rs`, lines 50-55:

```rust
fn setup(mut commands: Commands, display: Res<Display>) {
    let half = Vec2::new(
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    commands.insert_resource(Arena(half));
```

A system asks for a resource with `Res<Arena>` to read it or `ResMut<Arena>` to change
it. `Res<Display>` here, and `Res<Time>` and `Res<FrameStats>` above, are resources too,
put in by Bevy and by the engine. A system that asks for a resource that is not there
stops the program with the message `Resource does not exist`; `Option<Res<Arena>>` asks
politely and gets `None`.

When a resource has an obvious first value, derive `Default` as well and let Bevy make
it with `init_resource`. `forage`, a small game about a beetle, keeps what the player asks
for each frame in one:

From `examples/forage/src/lib.rs`, lines 198-203:

```rust
/// Where the beetle is asked to go this frame: a direction no longer than 1.
#[derive(Resource, Default)]
struct Intent {
    walk: Vec2,
    restart: bool,
}
```

From `examples/forage/src/lib.rs`, lines 213-221:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(LAWN))
        .insert_resource(Rng::new(0x9E37_79B9))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, walk, gather, glisten, labels).chain())
        .add_systems(First, checks)
        .run();
```

`.init_resource::<Intent>()` starts it as `Intent::default()` (no direction, and
`false`); `.insert_resource(ClearColor(LAWN))` gives a resource a value you choose.

What belongs to one thing in the game is better a component on it. `bricks` and `hopper`
keep the player's wish on the bat and on the hopper, where a second player would bring a
second one ([Input as a component](input/more.md#input-as-a-component-actionstate)).

## Schedules: when a system runs

A **schedule** is a list of systems that Bevy runs together at one moment. `add_systems`
puts a system on one. This is all of `quads`'s `main`:

From `examples/quads/src/lib.rs`, lines 39-48:

```rust
fn main() {
    println!("quads");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, (bounce, steer))
        .add_systems(First, checks)
        .run();
}
```

The schedules you use most:

| Schedule | Runs | Use it for |
|---|---|---|
| `Startup` | once, before the first frame | spawning the first entities, loading files (`setup` above) |
| `First` | at the start of every frame | (the engine reads the controller here); a system that looks at the frame just shown, as `checks` above |
| `PreUpdate` | every frame, before `Update` | |
| `Update` | every frame | **your game's systems, nearly always** (`bounce` and `steer` above) |
| `PostUpdate` | every frame, after `Update` | (animations, children following their parents) |
| `Last` | at the end of every frame | (the engine draws the frame and plays the sound here) |

One frame, from top to bottom:

```text
First       the engine reads the controller        your checks look at the last picture
PreUpdate
Update      bounce, steer                          your game
PostUpdate  the engine: characters, animations, parents and children
Last        the engine draws, plays sound and shows the picture
```

Systems in one schedule run in an order Bevy picks, unless you say. `(bounce, steer)`
leaves it open, which is fine: the two touch different entities. `.chain()` says "in
this order", as in the `main` of `forage`:

From `examples/forage/src/lib.rs`, line 219:

```rust
        .add_systems(Update, (control, walk, gather, glisten, labels).chain())
```

so that the controller is first turned into an `Intent`, then the beetle walks by it, then
the drops it reached are gathered, and the score on screen is brought up to date last.
Without it, `walk` could read the `Intent` of this frame or of the one before.

Your systems can also be ordered against the engine's own work. The engine's systems have
names, `Ps2Systems::Jobs` and others, for `.before(..)` and `.after(..)`. Few games need
it: [`Ps2Systems`](reference.md#ps2systems).

## States: one screen at a time

A game is rarely one thing from start to end: it has a title screen, the game itself, a
pause. A **state** is an enum that says which is on, and systems can be tied to it. The
`menu` example has four:

From `examples/menu/src/lib.rs`, lines 59-67:

```rust
/// Which screen is open.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    #[default]
    Title,
    Options,
    Game,
    Paused,
}
```

From `examples/menu/src/lib.rs`, lines 111-136:

```rust
    App::new()
        .add_plugins((Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin))
        // ...
        .init_state::<Screen>()
        .add_systems(Startup, script)
        .add_systems(OnEnter(Screen::Title), open_title)
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Game), open_game)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        // Leaving the game for the title screen (not for the pause screen) ends it.
        .add_systems(OnEnter(Screen::Title), end_game)
        .add_systems(
            Update,
            (
                choose.run_if(not(in_state(Screen::Game))),
                play.run_if(in_state(Screen::Game)),
            ),
        )
        .add_systems(First, checks)
        .run();
```

- States come from one more Bevy crate, `bevy_state`, and its `StatesPlugin`.
- `.init_state::<Screen>()` starts the game in the variant marked `#[default]`: `Title`.
- `OnEnter(Screen::Game)` is a schedule of its own: it runs once, at the moment the
  state becomes `Game`. `OnExit(..)` is its partner for leaving. They are where a
  screen's entities are spawned and removed.
- `.run_if(in_state(Screen::Game))` lets an `Update` system run only in that state.
- A system changes the state by asking for `ResMut<NextState<Screen>>` and calling
  `next.set(Screen::Game)`; the change happens before the next frame's `Update`. You
  see it in the next section.

[Menus, HUDs and screens](ui.md) uses states for whole games.

## Messages

A **message** is a note that one system writes and others read, each in its own time.
The writer does not need to know who listens. The engine sends several: when the player
presses ✕ on a line of a menu, it writes a `MenuChosen`. `menu` reads it, with a
`MessageReader`:

From `examples/menu/src/lib.rs`, lines 312-335:

```rust
fn choose(
    mut chosen: MessageReader<MenuChosen>,
    mut changed: MessageReader<MenuChanged>,
    mut back: MessageReader<MenuBack>,
    items: Query<&Item>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut settings: ResMut<Settings>,
) {
    // ...
    for message in chosen.read() {
        match items.get(message.item) {
            Ok(Item::Play | Item::Resume) => next.set(Screen::Game),
            Ok(Item::Options) => next.set(Screen::Options),
            Ok(Item::Back | Item::Quit) => next.set(Screen::Title),
            _ => {}
        }
    }
```

`chosen.read()` gives every `MenuChosen` written since this system last looked; most
frames that is none, and the loop does nothing. `message.item` is the entity of the
chosen line, and `items.get(entity)` is a query for one known entity.

A system writes a message with a `MessageWriter`. `players` asks the engine to shake a
controller that way:

From `examples/players/src/lib.rs`, lines 254-261:

```rust
            rumbles.write(GamepadRumbleRequest::Add {
                gamepad,
                duration: RUMBLE,
                intensity: GamepadRumbleIntensity {
                    strong_motor: STRONG,
                    weak_motor: 1.0,
                },
            });
```

where `rumbles` is the system's parameter `mut rumbles: MessageWriter<GamepadRumbleRequest>`.

Other messages of the engine: two things that start to overlap (`OverlapStarted`), an
animation reaching a mark (`AnimationEvent`), a controller plugged in or pulled out
(`GamepadConnectionEvent`).

A message of your own is a struct with `#[derive(Message)]`, made known to the app with
`app.add_message::<Caught>()`. No example needs one yet;
[Coin Catch](#a-game-to-type-in-yourself-coin-catch) at the end of this chapter has
one, `Caught`, written when a coin is caught and read by a system that cheers. Later, a
sound or a flash could listen to `Caught` too, without a change to the system that
writes it.

## Plugins

A **plugin** packs a part of a game (its resources, messages and systems) under one
name. It is a struct with a `build` function that adds them to the app. The plugin you
always use is the engine's own, and it is made exactly so:

From `crates/bevy_ps2/src/lib.rs`, lines 353-420:

```rust
pub struct Ps2Plugin;

impl Plugin for Ps2Plugin {
    fn build(&self, app: &mut App) {
        // ...
        app.insert_resource(display)
            .insert_resource(ClearColor::default())
            .insert_resource(FrameStats::default())
            // ...
            .insert_resource(input::Controllers::open())
            .add_systems(First, input::read_controller)
            // ...
            .add_systems(Last, (render::draw, audio::play, render::present).chain())
            .add_systems(Last, input::rumble);
```

`impl Plugin for Ps2Plugin` means "`Ps2Plugin` has the abilities of a plugin": the
trait idea of [Rust in brief](rust-in-brief.md#traits-and-derive). You can read the
table of schedules above straight out of it: the controller is read in `First`; drawing,
sound and showing the picture are chained in `Last`.

`.add_plugins(..)` takes one plugin or a tuple of several, as `menu` does above:
`(Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin)`.

Small games do not need plugins of their own, and none of the examples has one; larger
games use them to keep the menu, the level and the HUD apart.
[Coin Catch](#a-game-to-type-in-yourself-coin-catch) shows one, `CoinsPlugin`.

## Bevy's App and ECS on the console

A game is an ordinary Bevy `App`: entities, components, systems, resources, messages,
`Time`, parents and `GlobalTransform`. [`Ps2Plugin`](reference.md#ps2plugin) is what
makes that app run on a PlayStation 2, a PC and the web: it opens the screen, reads the
controllers, and runs one `App::update()` for every frame the TV shows. This part is
about that one plugin: what it does, what it needs from you, and what goes wrong.

### The app

The **`App`** is the game: the world of entities and resources, the schedules, and the
loop that runs them. `main` builds it and runs it. You have seen the one of `quads`
[above](#schedules-when-a-system-runs); the smallest that makes sense has the plugin,
one system and `run()`. Around it stand three things that every game here has:

From `examples/quads/src/lib.rs`, lines 5-16:

```rust
#![no_std]
use bevy_app::prelude::*;
// ...
use bevy_ps2::{ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad};
// ...
ps2_rt::entry!(main);
```

- `#![no_std]`: the game is a library without Rust's standard library, and without any
  code for one platform. There is no `std`: use `core` and `alloc`.
- `ps2_rt::entry!(main);` says that this `main` is where the game starts, on the
  console, on a PC and in a browser
  ([the `hello` example](first-programs.md#the-hello-example) explains how).
- Each Bevy crate is a dependency of its own with `default-features = false`, as the
  examples' `Cargo.toml` files show:

```toml
bevy_ps2.workspace = true
bevy_app = { version = "0.20", default-features = false }
bevy_ecs = { version = "0.20", default-features = false }
```

`run()` never returns while the game is running: it updates the app once per TV frame.

### Where `Ps2Plugin` fits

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

"Added first" matters for one reason you can see: the plugin puts its own resources in,
and among them a `ClearColor` (the colour the screen is wiped with) of its own. A
`.insert_resource(ClearColor(..))` *before* `.add_plugins(Ps2Plugin)` is overwritten by
it; the same line *after* the plugin wins. The one thing that must come before the
plugin is [`DisplaySettings`](reference.md#displaysettings), which the plugin reads as
it opens the screen ([Display options](display.md)). The `display` example has both in
the right order:

From `examples/display/src/lib.rs`, lines 79-86:

```rust
    App::new()
        // Before the plugin: it opens the screen.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
```

The work of an engine feature starts when the game first uses it. Until then it takes
no time in a frame and its code is not in the program.

### What of Bevy runs on the console

Bevy is made of many crates. The ones at its heart run on the PS2 **as they come from
crates.io, unchanged**, built without the parts that need an operating system:

| Bevy crate | What it gives a game |
|---|---|
| `bevy_ecs` | Entities, components, systems, queries, resources, commands, messages |
| `bevy_app` | `App`, plugins, schedules |
| `bevy_time` | `Time`, timers |
| `bevy_input` | `Gamepad`, buttons, sticks (only its gamepad part) |
| `bevy_transform` | `Transform`, parents and children |
| `bevy_math` | `Vec2`, `Vec3`, `Quat`, `Mat4` |

What a full Bevy game on a PC gets from the rest of Bevy (a window, rendering with the
graphics card, sound, loading files, UI) needs an operating system and a modern
graphics card, so it is **replaced** by `bevy_ps2` with types of its own: `Quad`,
`Sprite`, `Mesh3d`, `Camera3d`, `Text`, `Audio`, `Scenes`, menus. Some have the same
names as Bevy's types but are the engine's, and simpler. Systems run one after another
rather than on several threads at once, since the console has one main core.

On the web only games built on `Ps2Plugin`, or programs that run to completion (such as
`hello`), work.

How that was done, what was tried and what had to be changed is the subject of
[Bevy on the PS2](bevy-on-ps2.md) and
[Bevy on the console](inside/bevy-on-the-console.md#2-which-parts-of-bevy-can-run-there).

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Ps2Plugin` | | The runner, the clocks, the controllers, transforms, drawing and sound |
| [`bevy_ps2::small_app()`](reference.md#small_app) | | In place of `App::new()`: the same app without Bevy's list of reflected types. About 400 KB less of program when reflection is on; with reflection off (the default) it is the same as `App::new()` |
| cargo feature `reflect` | off | Bevy's reflection (looking into types while the program runs); about 430 KiB of a console program |
| [`DisplaySettings`](reference.md#displaysettings) | the console's own | Inserted before the plugin: the TV standard, the clock, the picture's shape |
| Your systems | | In `Startup` and `Update`; a system that looks at the finished previous frame goes in `First` |

A game that comes near the console's limit for program size and uses reflection writes
`bevy_ps2::small_app()` instead of `App::new()`. The game `gleamway` starts so; built as
it is today, with reflection off, the call does the same as `App::new()` there. See
[Performance](performance.md#what-a-game-pays-for-what-it-does-not-use).

There are no Blender properties for any of this: it is set in code.

### Try changing

All of these are changes to the `main` of `quads` (`examples/quads/src/lib.rs`, lines
39-48, quoted [above](#schedules-when-a-system-runs)). Make one, run
`./x pc quads --test`, and put the file back with `git checkout examples/quads`. Each
row was tried exactly so. Unchanged, the example passes its 7 checks and prints
`framebuffer crc32 = 0x3d83e41d`.

| Change | What you see | What the checks report |
|---|---|---|
| Delete the line `.add_plugins(Ps2Plugin)` | No picture at all. The program prints `quads` and stops with a panic: `Encountered an error in system …: Parameter … failed validation: Resource does not exist` | No check runs; the runner says `pc-test: TIMEOUT or crash before a result`. Without the plugin its resources are missing (`setup` asks for `Display`), and nothing would draw |
| Move `.add_plugins(Ps2Plugin)` to the end, after `.add_systems(First, checks)` | The game runs, on a black background instead of dark blue | 6 passed, 1 failed: "picture is identical to the reference" (crc `0x4860e040`). The plugin put its own `ClearColor` (black) over the game's |
| Delete `.insert_resource(ClearColor(BACKGROUND))` | The same black background | The same result and the same checksum, `0x4860e040`: this is what the row above did without saying so |
| `.add_systems(First, checks)` to `.add_systems(Update, checks)` | Nothing different | All 7 checks still pass, with the reference checksum. The engine draws in `Last`, so in `Update` the screen still holds the frame before, just as in `First` |
| `.add_systems(Startup, setup)` to `.add_systems(Update, setup)` | No picture: a panic in the first frame, `Resource does not exist` | No check runs; `TIMEOUT or crash before a result`. `bounce` and `steer` ask for the `Arena` in the same schedule in which `setup` only *asks* for it to be inserted (commands are carried out later) |
| Write `.add_plugins(Ps2Plugin)` twice | A panic before the first frame: `Error adding plugin bevy_ps2::Ps2Plugin: : plugin was already added in application` | No check runs; `TIMEOUT or crash before a result` |
| In `setup`, give the player one more component: a line `Velocity(Vec2::new(2.0, 1.0)),` under `Player,` | The yellow square drifts up and to the right and bounces off the edges like the others: `bounce` now finds it, without a change to `bounce` | 5 passed, 2 failed: "player square is at the centre" and the picture check |
| `App::new()` to `bevy_ps2::small_app()` | Nothing different | The same program: with the `reflect` feature off, `small_app` returns `App::new()` (read from `small_app` in `crates/bevy_ps2/src/small_app.rs`, not run) |

![The yellow square is at the right edge of the screen, no longer in the middle](images/bevy-in-brief/quads-player-bounces.png)
*`quads` with a `Velocity` on the player's square, at frame 150: it has left the middle
and bounces with the rest.*

### Common mistakes

- **A panic at the start, `Resource does not exist`**: a system asked for a resource
  that is not there. Either `Ps2Plugin` is missing (it adds `Display`, `FrameStats`,
  `Time` and the rest), or the game's own resource is inserted later than the first
  system that wants it. Insert it on the app (`.insert_resource(..)` or
  `.init_resource::<..>()`) or in a `Startup` system. The message does not say which
  resource or which system unless Bevy is built with its `debug` feature, so look at
  what you changed last.
- **The background is black although the game sets a `ClearColor`**: it was inserted
  before `.add_plugins(Ps2Plugin)`, and the plugin put its own over it. Insert it after
  the plugin.
- **`DisplaySettings` has no effect**: it was inserted after the plugin. `Ps2Plugin`
  reads it once, as it is added (`build` in `crates/bevy_ps2/src/lib.rs`), and opens the
  screen then. This is the one resource that goes before the plugin.
- **A panic at the start, `plugin was already added in application`**: `Ps2Plugin` is
  added twice, perhaps once directly and once inside a plugin of your own.
- **A panic at the start, `error[B0001]: … accesses component(s) … in a way that
  conflicts with a previous system parameter`**: two queries of one system could give
  out the same component of the same entity, one of them as `&mut`. Add `Without<..>`
  to one of them (see [Systems and queries](#systems-and-queries)).
- **A query does not find the entity that was just spawned**: commands are carried out
  after the system, so the entity exists from the next system on, not in the one that
  spawned it.
- **The compiler cannot find `std`, `println!`, `Vec` or `String`**: the game is
  `#![no_std]`. Use `ps2_rt::println`, and `alloc::vec::Vec` and `alloc::string::String`
  after a line `extern crate alloc;`.

### Used in

Every example in which `Ps2Plugin` or `small_app` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `Ps2Plugin` at `examples/actors/src/lib.rs` line 166 | Added after a `DisplaySettings` with the frame clock; characters that are walked by their actions |
| [`aim`](aim/assist.md#the-aim-example) | `Ps2Plugin` at `examples/aim/src/lib.rs` line 171 | Runs the aim-assist test range: `Startup`, `Update`, and checks in `First` |
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `Ps2Plugin` at `examples/aim-targets/src/lib.rs` line 151 | Runs a range loaded from Blender; the targets come from the level's properties |
| [`assets`](assets.md#the-assets-example) | `Ps2Plugin` at `examples/assets/src/lib.rs` line 37 | Runs a program that loads a model, a picture and a sound by name in `Startup` |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Ps2Plugin` at `examples/auto-lod/src/lib.rs` line 92 | Added after a `DisplaySettings` with the frame clock, so the slide past the model repeats exactly |
| [`beep`](audio.md#the-beep-example) | `Ps2Plugin` at `examples/beep/src/lib.rs` line 32 | Runs a sound test with only `Startup` and `Update` systems |
| [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) | `Ps2Plugin` at `examples/bigvram/src/lib.rs` line 58 | Runs a picture-only test: everything is made in `Startup`, checked in `First` |
| [`blast`](blast/example.md#the-blast-example) | `Ps2Plugin` at `examples/blast/src/lib.rs` line 222 | Added after a `DisplaySettings` with the frame clock, in an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature |
| [`bot`](ecs/the-bot.md#the-bot-example) | `Ps2Plugin` at `examples/bot/src/lib.rs` line 147 | In a tuple with Bevy's `StatesPlugin`: the game has a state, and each bot has one of its own |
| [`bricks`](examples/bricks.md) | `Ps2Plugin` at `examples/bricks/src/lib.rs` line 146 | Runs a whole small 2D game; `Update` is six chained systems, three of them tied to a state |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Ps2Plugin` at `examples/bumps/src/lib.rs` line 198 | Runs a small level with triggers, overlaps and a scripted character |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Ps2Plugin` at `examples/cameras/src/lib.rs` line 157 | Runs a level seen through four kinds of camera in turn |
| [`city`](city.md#the-city-example) | `Ps2Plugin` at `examples/city/src/lib.rs` line 154 | After a `DisplaySettings`; the game's own systems come with it and the tour is a plugin of its own (`tour::plugin`) |
| [`climb`](climbing/climb.md#the-climb-example) | `Ps2Plugin` at `examples/climb/src/lib.rs` line 159 | Runs a climbing figure on a scripted path |
| [`cubes`](models.md#the-cubes-example) | `Ps2Plugin` at `examples/cubes/src/lib.rs` line 36 | Runs the first 3D program: lit cubes and a camera |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `Ps2Plugin` at `examples/debugs/src/lib.rs` line 94 | Added to an `App` kept in a variable (`let mut app`), so that the debugging script is added only with the `debug` feature |
| [`display`](display.md#the-display-example) | `Ps2Plugin` at `examples/display/src/lib.rs` line 85 | Added after a `DisplaySettings`: the example of what must come before the plugin |
| [`doors`](levels/flow.md#the-doors-example) | `Ps2Plugin` at `examples/doors/src/lib.rs` line 149 | In a tuple with `UiPlugin`, `LevelFlowPlugin` and Bevy's `StatesPlugin`: levels joined by doors, a fade and a loading state |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `Ps2Plugin` at `examples/draw-distance/src/lib.rs` line 203 | Added after a `DisplaySettings` with the frame clock; a street seen with and without a draw distance |
| [`dusk`](lighting/examples.md#the-dusk-example) | `Ps2Plugin` at `examples/dusk/src/lib.rs` line 96 | Runs a yard with baked light, coloured lights and blob shadows |
| [`echoes`](audio/volumes-and-places.md#the-echoes-example) | `Ps2Plugin` at `examples/echoes/src/lib.rs` line 112 | Runs a sound mixer worked from a menu |
| [`embers`](particles/examples.md#the-embers-example) | `Ps2Plugin` at `examples/embers/src/lib.rs` line 156 | Runs 2D and 3D particle emitters and counts what they cost |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Ps2Plugin` at `examples/extras/src/lib.rs` line 186 | Added after a `DisplaySettings` with the frame clock, so billboards are seen from the same places each run |
| [`feet`](ik.md#the-feet-example) | `Ps2Plugin` at `examples/feet/src/lib.rs` line 102 | Runs a character whose feet are placed on stairs each frame |
| [`fields`](tiles/examples.md#the-fields-example) | `Ps2Plugin` at `examples/fields/src/lib.rs` line 121 | Runs a runner through a world of tiles that are loaded and unloaded round it |
| [`fog`](effects/fog.md#the-fog-example) | `Ps2Plugin` at `examples/fog/src/lib.rs` line 78 | Runs fogged blocks and changes the fog while it runs |
| [`forage`](examples/forage.md) | `Ps2Plugin` at `examples/forage/src/lib.rs` line 214 | Runs a whole small top-down game with sprites and a score |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | `Ps2Plugin` at `examples/fullcolour/src/lib.rs` line 109 | Runs a picture-only test: everything is made in `Startup`, checked in `First` |
| [`gallery`](examples/gallery.md) | `Ps2Plugin` at `examples/gallery/src/lib.rs` line 93 | Runs a stand that shows one Blender prop at a time |
| [`gleamway`](examples/gleamway.md) | `Ps2Plugin` at `examples/gleamway/src/lib.rs` line 311; `small_app` at line 309 | Started with `small_app()` instead of `App::new()`; `Ps2Plugin` is first in a tuple of plugins |
| [`grabs`](climbing.md#the-grabs-example) | `Ps2Plugin` at `examples/grabs/src/lib.rs` line 154 | Runs a yard from Blender and draws the edges that can be grabbed |
| [`guards`](sight/guards.md#the-guards-example) | `Ps2Plugin` at `examples/guards/src/lib.rs` line 389 | Added after a `DisplaySettings` with the frame clock; guards that patrol, look and chase |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `Ps2Plugin` at `examples/hitboxes/src/lib.rs` line 138 | Added after a `DisplaySettings` with the frame clock, in an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature |
| [`hopper`](examples/hopper.md) | `Ps2Plugin` at `examples/hopper/src/lib.rs` line 161 | Runs a whole small 3D platform game |
| [`jukebox`](audio/music.md#the-jukebox-example) | `Ps2Plugin` at `examples/jukebox/src/lib.rs` line 115 | Runs a sound playground with a level meter |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Ps2Plugin` at `examples/lantern/src/lib.rs` line 127 | Runs a night scene with a sky picture, a shadow and a light |
| [`launches`](assets/files.md#the-launches-example) | `Ps2Plugin` at `examples/launches/src/lib.rs` line 112 | Runs a program that counts its own starts in a save |
| [`layers`](animation/layers.md#the-layers-example) | `Ps2Plugin` at `examples/layers/src/lib.rs` line 114 | Runs five figures that show animation layers side by side |
| [`ledges`](climbing.md#the-ledges-example) | `Ps2Plugin` at `examples/ledges/src/lib.rs` line 168 | Added to an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature; runs a character that vaults and grabs ledges |
| [`levels`](levels/example.md#the-levels-example) | `Ps2Plugin` at `examples/levels/src/lib.rs` line 177 | In a tuple with Bevy's `StatesPlugin`: two levels and a loading screen as states |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Ps2Plugin` at `examples/lifecycle/src/lib.rs` line 327 | In a tuple with Bevy's `StatesPlugin`; systems in nearly every schedule, each of which writes a line when it runs |
| [`lod`](lod/examples.md#the-lod-example) | `Ps2Plugin` at `examples/lod/src/lib.rs` line 86 | Runs a runner up to a tower and back, to see its versions change |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Ps2Plugin` at `examples/lod-props/src/lib.rs` line 171 | Added after a `DisplaySettings` with the frame clock, so the slide past the urns repeats exactly |
| [`menu`](ui.md#the-menu-example) | `Ps2Plugin` at `examples/menu/src/lib.rs` line 112 | In a tuple with `UiPlugin` and Bevy's `StatesPlugin`: four screens as states |
| [`mist`](effects/fog.md#the-mist-example) | `Ps2Plugin` at `examples/mist/src/lib.rs` line 110 | Runs posts in fog and a pond whose water flows |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | `Ps2Plugin` at `examples/mixes/src/lib.rs` line 81 | Runs a picture-only test of blend modes: made in `Startup`, checked in `First` |
| [`models`](models/materials.md#the-models-example) | `Ps2Plugin` at `examples/models/src/lib.rs` line 31 | Runs three shaded models that turn |
| [`motor`](characters/intent.md#the-motor-example) | `Ps2Plugin` at `examples/motor/src/lib.rs` line 203 | Added after a `DisplaySettings` with the frame clock, so characters move by the same steps every run |
| [`moves`](characters/moves.md#the-moves-example) | `Ps2Plugin` at `examples/moves/src/lib.rs` line 251 | Added after a `DisplaySettings` with the frame clock, so that every dodge and dive has the same steps in every run |
| [`music`](audio/music.md#the-music-example) | `Ps2Plugin` at `examples/music/src/lib.rs` line 29 | Runs music streamed from a file with a sound over it |
| [`occluders`](occluders.md#the-occluders-example) | `Ps2Plugin` at `examples/occluders/src/lib.rs` line 299 | Added after a `DisplaySettings` with the frame clock, in an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature |
| [`pictures`](2d/pictures.md#the-pictures-example) | `Ps2Plugin` at `examples/pictures/src/lib.rs` line 40 | Runs a picture-only test: pictures loaded in `Startup`, checked in `First` |
| [`platformer`](2d/bodies.md#the-platformer-example) | `Ps2Plugin` at `examples/platformer/src/lib.rs` line 242 | Runs bodies on a tile map, moved by their components |
| [`players`](input/more.md#the-players-example) | `Ps2Plugin` at `examples/players/src/lib.rs` line 99 | Runs two squares for two controllers; all four systems chained in `Update` |
| [`playground`](blender/playground.md#the-playground-example) | `Ps2Plugin` at `examples/playground/src/lib.rs` line 73 | Added with the rules library's plugins, one for each rule it uses |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Ps2Plugin` at `examples/projectiles/src/lib.rs` line 138 | Added after a `DisplaySettings` with the frame clock, in an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature |
| [`puppet`](animation/bones.md#the-puppet-example) | `Ps2Plugin` at `examples/puppet/src/lib.rs` line 88 | Runs a fish on bones with three animations |
| [`quads`](first-programs.md#the-quads-example) | `Ps2Plugin` at `examples/quads/src/lib.rs` line 42 | The smallest app with a picture: `setup` in `Startup`, `bounce` and `steer` in `Update`, `checks` in `First` |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `Ps2Plugin` at `examples/ragdoll/src/lib.rs` line 329 | Added after a `DisplaySettings` with the frame clock; a figure that goes limp on a flight of steps |
| [`rally`](examples/rally.md) | `Ps2Plugin` at `examples/rally/src/lib.rs` line 99 | Runs a whole small 3D racing game |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Ps2Plugin` at `examples/reactions/src/lib.rs` line 204 | Added after a `DisplaySettings` with the frame clock, in an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature |
| [`rope`](rope.md#the-rope-example) | `Ps2Plugin` at `examples/rope/src/lib.rs` line 154 | Added after a `DisplaySettings` with the frame clock; four ropes, each with other numbers |
| [`saves`](saves.md#the-saves-example) | `Ps2Plugin` at `examples/saves/src/lib.rs` line 58 | Runs a memory card test with no `Update` system: the card is written and read back by the checks, in `First` |
| [`scene`](examples/scene.md) | `Ps2Plugin` at `examples/scene/src/lib.rs` line 68 | Runs a walk-around level from Blender; `./x new` starts a game from its level |
| [`screens`](ui/screens.md#the-screens-example) | `Ps2Plugin` at `examples/screens/src/lib.rs` line 267 | In a tuple with `UiPlugin` and Bevy's `StatesPlugin`: menus, a HUD and fades, with `OnEnter` and `OnExit` |
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | `Ps2Plugin` at `examples/slots/src/lib.rs` line 183 | Added before `AutosavePlugin` and a `SettingsPlugin`; has systems in `PostUpdate` and `Last` as well as `Update` |
| [`sparks`](particles/examples.md#the-sparks-example) | `Ps2Plugin` at `examples/sparks/src/lib.rs` line 95 | Runs a fountain of a few hundred quads inside the frame budget |
| [`sprites`](2d/pictures.md#the-sprites-example) | `Ps2Plugin` at `examples/sprites/src/lib.rs` line 35 | Runs textured, tinted and transparent sprites with text |
| [`states`](animation/states.md#the-states-example) | `Ps2Plugin` at `examples/states/src/lib.rs` line 260 | Runs a figure whose animation follows what the game says it is doing |
| [`streaming`](tiles/examples.md#the-streaming-example) | `Ps2Plugin` at `examples/streaming/src/lib.rs` line 92 | Runs a runner across one long level that is spawned and despawned round it |
| [`stress`](measuring/time-and-memory.md#the-stress-example) | `Ps2Plugin` at `examples/stress/src/lib.rs` line 85 | Runs a 3D load test and prints where each frame's time went |
| [`surfaces`](effects.md#the-surfaces-example) | `Ps2Plugin` at `examples/surfaces/src/lib.rs` line 120 | Runs a level whose surfaces are set by Blender properties |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `Ps2Plugin` at `examples/sweeps/src/lib.rs` line 156 | Added to an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature; runs a ball and a capsule swept through a level |
| [`targets`](aim.md#the-targets-example) | `Ps2Plugin` at `examples/targets/src/lib.rs` line 187 | Added to an `App` kept in a variable, so that `DebugPlugin` is added after it only with the `debug` feature; eight systems chained in `Update` |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Ps2Plugin` at `examples/thicket/src/lib.rs` line 95 | Added with `UiPlugin`, for the health bar, and `LevelFlowPlugin` |
| [`tiles`](examples/tiles.md) | `Ps2Plugin` at `examples/tiles/src/lib.rs` line 400 | Runs a whole small side-scrolling scene with a tile map |
| [`tweens`](time/tweens.md#the-tweens-example) | `Ps2Plugin` at `examples/tweens/src/lib.rs` line 164 | Runs the time helpers; one system is in `FixedUpdate`, eight are chained in `Update` |
| [`walker`](characters.md#the-walker-example) | `Ps2Plugin` at `examples/walker/src/lib.rs` line 188 | Added after a `DisplaySettings` with the frame clock, so the walk repeats exactly |
| [`workflow`](workflow/example.md#the-workflow-example) | `Ps2Plugin` at `examples/workflow/src/lib.rs` line 168 | In a tuple with `LevelFlowPlugin`; a yard whose objects are set up by kinds |

Try it in `bricks`: open `examples/bricks/src/lib.rs`, and in `fly` change
`mut balls: Query<(&mut Transform, &mut Ball), Without<Bat>>` to
`mut balls: Query<(&mut Transform, &mut Ball)>`. Run `./x pc bricks --test`. It builds,
prints `bricks`, and stops with the panic `error[B0001]` of
[Common mistakes](#common-mistakes) before the first frame: the bat has a `Transform`
too, and Bevy can no longer tell that the two queries never meet. No check runs
(`pc-test: TIMEOUT or crash before a result`). Put it back with
`git checkout examples/bricks`.

### What it costs

- Console status: **run on a real PlayStation 2**. Measured there: an empty
  `App::update()` takes 297 µs; 5000 entities with one movement system take 1137 µs a
  frame; an empty `App` uses 43 KB of heap and 5000 entities 693 KB. (A 50 Hz frame is
  20 000 µs long, and the console has 32 MB of memory.) The example
  [`ecs-bench`](measuring/time-and-memory.md#the-ecs-bench-example) is the program that measures it.
- Only Bevy's core runs here: `bevy_ecs`, `bevy_app`, `bevy_time`, the gamepad part of
  `bevy_input`, `bevy_transform`, `bevy_math`. Bevy's own renderer, windows, sound,
  assets and UI do not; the engine has its own in their place.
- Reflection is off unless the game turns the `reflect` feature on; on, it is about
  430 KiB of the program, of which `small_app()` gives about 400 KB back.

Related features: [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame),
[Frame counters](debugging/counters-and-example.md#frame-counters), [The controller](input.md#the-controller).
Reference: [`Ps2Plugin`](reference.md#ps2plugin), [`small_app`](reference.md#small_app).

## A game to type in yourself: Coin Catch

Reading is half of it. This is a tiny game to type in (or paste) and then change: coins
fall from the top of the screen, and you move a square left and right with the d-pad
(the arrow keys on a PC or in a browser). Each coin you touch adds one to the score and
a new coin falls.

![A yellow square near the bottom of a black screen, five small coins above it](images/bevy-in-brief/coin-catch.png)
*Coin Catch after 120 frames: the player's square and five falling coins.*

It is not one of the examples: it was written for this chapter, to show in one file the
two things no example has, a message of the game's own (`Caught`) and a plugin of the
game's own (`CoinsPlugin`). It was built for a PC and for the web and run as it stands
here (the picture above is of that run). In outline, the whole game:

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

What is new in it, next to `quads`:

- `fn coin(rng: &mut Rng) -> (Coin, Quad, Transform)` returns the components of one
  coin as a tuple, so that two places can spawn a coin with one line:
  `commands.spawn(coin(&mut rng))`.
- `Rng` is the engine's random number generator, a resource that `Ps2Plugin` adds;
  `rng.range(60.0, 180.0)` is a number between the two.
- `Score` derives `Default`, and the plugin makes it with `init_resource`: it starts as
  `Score(0)`.
- `catch` asks for `Entity` in its query, so that it can despawn the coin it found.
- `(fall, catch, cheer).chain()`: coins first fall, then are caught, then cheered.
  Without `.chain()`, `catch` could look at coins before or after they moved this frame.
- `CoinsPlugin` packs everything about coins; `main` adds it after `Ps2Plugin`.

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

## Related chapters

- [Getting started](getting-started.md): install the tools and run the examples; the
  tours of `hello` and `quads`.
- [Rust in brief](rust-in-brief.md): the language, as much as a game needs.
- [Your first game](first-game.md): a 3D game made from the starter, step by step.
- [2D games](2d.md), [Input](input.md), [Menus, HUDs and screens](ui.md): the engine's own
  components, the controller, states at work.
- [Reference](reference.md): every component and resource of `bevy_ps2`.
- [Bevy on the PS2](bevy-on-ps2.md): how Bevy was made to run on the console.
- Bevy's own [Quick Start](https://bevyengine.org/learn/quick-start/introduction/) and
  [examples](https://github.com/bevyengine/bevy/tree/main/examples): the ECS parts
  apply here unchanged; the rendering, window and asset parts do not.
