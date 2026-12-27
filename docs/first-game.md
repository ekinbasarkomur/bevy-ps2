# Your first game

In this tutorial you turn the starter that `./x new` creates into a small game,
**Lantern Hunt**: walk around a hamlet and find the three things hidden in it. You will
add a resource, two systems, a line of text, a sound and the game's own automatic
checks, then change the level in Blender, and finally put it on a console.

It takes about half an hour. You need what [Getting started](getting-started.md) lists
for a PC and a browser; Blender and a console are only needed for the last two steps.
New to Rust or to Bevy? [Rust in brief](rust-in-brief.md) and
[Bevy in brief](bevy-in-brief.md) explain every idea this page uses.

The finished code is in [`first-game/lib.rs`](first-game/lib.rs). It is compiled and its
checks are run by this project's CI, so what you read here builds.

## 1. Create the game

```sh
./x new lanterns
./x web lanterns --run
```

Open <http://localhost:8000/?game=lanterns>. You are standing on a lawn between a hut, a
windmill and a pond; W A S D (or the arrow keys, or a gamepad's left stick) walk. Stop
the server with Ctrl-C when you have looked around.

(The game can just as well be in a folder of its own outside the engine's checkout:
`./x new ~/games/lanterns`, and then `./x web --run` in that folder. Everything below is
the same, with `~/games/lanterns/` for `games/lanterns/` and without the name after
`./x <platform>`; see [A game in its own repository](own-repository.md).)

What was created:

```text
games/lanterns/
  Cargo.toml          the game's package: its name and the crates it uses
  art/Hamlet.blend    the level, a character and two props, in Blender
  assets/             what Blender exported from it; the game reads only this
    levels/LVL_Hamlet.glb          what you see
    collision/COL_Hamlet.glb       what stops you (never drawn)
    props/PROP_Lantern.glb         a lantern that bobs up and down
    props/PROP_Flag.glb            a flag bent by bones
    characters/CH_Walker.glb       the player, with "Idle" and "Walk" animations
  src/lib.rs          the game
  src/main.rs         three lines that start the game on a PC
```

Open `src/lib.rs`. It is a Bevy app:

```rust
fn main() {
    println!("lanterns");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .add_systems(Startup, setup)
        .add_systems(Update, (place_player, start_props, walk).chain())
        .run();
}
```

`Ps2Plugin` is the engine: it runs the app once per TV frame, keeps Bevy's `Time`,
presents the controller as a Bevy `Gamepad`, and draws. `setup` loads the level and the
character; the three `Update` systems put the player on the level's spawn point, start
the props' animations and move the player. The camera moves itself: it has the engine's
[`FollowCamera`](camera.md), which keeps it behind and above the player. Read the
systems once: they are commented, and everything below builds on them.

Two things about the file as a whole:

- It starts with `#![no_std]`. A PS2 has no operating system, so Rust's standard library
  is not there; `core` and `alloc` (`Vec`, `String`, `format!`) are.
- The same file is the game on all three platforms. There is no `#[cfg]` in it.

## 2. Something to keep score in

A hunt needs to know how many things there are, how many are found, and how long it has
taken. In Bevy that is a *resource*. Add near the other types:

```rust
/// How close the player must come to a thing to find it, in metres.
const REACH: f32 = 2.5;

/// The hunt: how many things there are, how many are found, and for how long it has run.
#[derive(Resource, Default)]
struct Hunt {
    total: u32,
    found: u32,
    seconds: f32,
}

/// Marks a thing that has been found.
#[derive(Component)]
struct Found;

/// The line of text that counts.
#[derive(Component)]
struct Counter;

/// The note played when something is found.
#[derive(Resource)]
struct Ding(SoundId);
```

and register the resource in `main`:

```rust
        .init_resource::<Hunt>()
```

`Found` and `Counter` are *components* with nothing in them: marks to find entities by.

## 3. A line of text and a sound

Text is an entity with a `Text` and a `Transform`. In 2D, (0, 0) is the middle of the
screen, +y is up and one unit is one pixel, so y = 200 is near the top (of a PAL picture,
which is 512 lines, and of an NTSC one, which is 448). At the end of `setup`:

```rust
    commands.spawn((
        Counter,
        Text::new("", 2, Color(255, 236, 150)),
        Transform::from_xyz(0.0, 200.0, 0.0),
    ));
    commands.insert_resource(Ding(audio.add(Sound::tone(880, 150, 200))));
```

The second argument of `Text::new` is the size: each character is 8 pixels times that.
The built-in font has capitals, digits and punctuation; small letters are drawn as
capitals.

`Sound::tone(880, 150, 200)` makes a sound in code: 880 Hz for 150 milliseconds at
volume 200 of 255. `audio.add` stores it and returns a `SoundId` to play it by. For that
line `setup` needs the audio resource, so add a parameter to it:

```rust
    mut audio: ResMut<Audio>,
```

and bring the new names into scope at the top of the file (`Audio`, `FrameStats`,
`Rotate`, `Sound` and `SoundId` join the `bevy_ps2` list; the others are new lines):

```rust
use alloc::format;
use bevy_ps2::{
    AnimationPlayer, Audio, Camera3d, ClearColor, Color, Display, FrameStats, Meshes, PropSpawn,
    Ps2Plugin, Rotate, SceneId, Scenes, Sound, SoundId, SpawnPoint, Text,
};
use ps2_rt::{println, test::Checks};
```

## 4. Finding things

What is there to find? The level already says. In `Hamlet.blend` three empties carry the
custom property `PropSpawn` (two say `Lantern`, one says `Flag`); the engine puts the
named prop at each and gives the entity a `PropSpawn` component. So "a thing to find" is
simply "an entity with `PropSpawn`", and the game needs no list of its own:

```rust
/// Whether a player standing at `player` has found the thing at `thing`. Height does
/// not count: the lanterns hang above the ground.
fn reached(player: Vec3, thing: Vec3) -> bool {
    (player - thing).with_y(0.0).length() < REACH
}

/// Finds the things the player has walked up to: each gets the `Found` mark and starts
/// to turn, and a note plays.
#[allow(clippy::too_many_arguments)]
fn hunt(
    mut commands: Commands,
    time: Res<Time>,
    mut hunt: ResMut<Hunt>,
    mut audio: ResMut<Audio>,
    ding: Res<Ding>,
    players: Query<&Transform, With<Player>>,
    all: Query<(), With<PropSpawn>>,
    hidden: Query<(Entity, &GlobalTransform), (With<PropSpawn>, Without<Found>)>,
) {
    let Ok(player) = players.single() else { return };
    hunt.total = all.iter().count() as u32;
    if hunt.found < hunt.total {
        hunt.seconds += time.delta_secs();
    }
    for (thing, at) in &hidden {
        if reached(player.translation, at.translation()) {
            // `Rotate` is the component a `Rotate` property in Blender gives an object;
            // a game can add it itself just as well.
            commands
                .entity(thing)
                .insert((Found, Rotate { speed: 3.0 }));
            hunt.found += 1;
            audio.play(ding.0, 255);
            // To the terminal, the browser's log, or the development machine.
            println!("found {} of {}", hunt.found, hunt.total);
        }
    }
}
```

Three things to notice:

- `hidden` asks for things `Without<Found>`. Once a thing is marked it drops out of the
  query, so it is found only once, and the loop gets shorter as the hunt goes on.
- A thing's place is its `GlobalTransform` (where it is in the world), not its
  `Transform` (where it is relative to its parent).
- The reward costs one line. `Rotate` makes an entity turn about its own up axis, and
  the lantern is a child of the entity that carries the `PropSpawn`, so it turns along.

## 5. Showing the count

```rust
/// Keeps the line of text up to date.
fn count(hunt: Res<Hunt>, mut counters: Query<&mut Text, With<Counter>>) {
    let Ok(mut text) = counters.single_mut() else {
        return;
    };
    let shown = if hunt.total > 0 && hunt.found == hunt.total {
        format!("ALL {} FOUND IN {:.0} SECONDS", hunt.total, hunt.seconds)
    } else {
        format!("FOUND {} OF {}", hunt.found, hunt.total)
    };
    // Writing to a component marks it as changed: only do it when the words differ.
    if text.text != shown {
        text.text = shown;
    }
}
```

Add both systems to the chain in `main`, after the ones that move the player:

```rust
        .add_systems(
            Update,
            (place_player, start_props, walk, hunt, count).chain(),
        )
```

Run it (`./x web lanterns --run`) and walk to the lantern by the pond: a note, the
lantern spins, the text says `FOUND 1 OF 3`. The second lantern hangs on the hut, and
the flag stands to the left of it.

## 6. Checks: the game tests itself

Every example in this project carries its own checks, and so can your game. A check is
a line of code in a system; the test runners watch the program's output for the line
`PS2TEST status=N` and take N as the verdict (0 is a pass). The same checks then run on
a PC, in a browser and on the console.

```rust
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 30;

fn checks(
    stats: Res<FrameStats>,
    hunt: Res<Hunt>,
    players: Query<&Transform, With<Player>>,
    counters: Query<&Text, With<Counter>>,
) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    t.check("the level has three things to find", hunt.total == 3);
    t.check(
        "nothing is found before the player moves",
        hunt.found == 0 && counters.iter().any(|text| text.text == "FOUND 0 OF 3"),
    );
    t.check("the player is in the level", players.iter().count() == 1);
    let lantern = Vec3::new(0.5, 1.4, 4.0);
    t.check(
        "a thing is found from close by, whatever its height",
        reached(Vec3::new(0.5, 0.0, 5.0), lantern) && !reached(Vec3::new(0.5, 0.0, 8.0), lantern),
    );
    t.report(); // the test runner stops here; the game goes on
}
```

and in `main`:

```rust
        .add_systems(First, checks)
```

`FrameStats` is the engine's resource with the frame number and timings. `t.report()`
prints the verdict and lets the game carry on, so the same program is still a game;
`t.finish()` would end it. Now:

```sh
./x pc lanterns --test
```

```text
lanterns
  ok    the level has three things to find
  ok    nothing is found before the player moves
  ok    the player is in the level
  ok    a thing is found from close by, whatever its height
4 passed, 0 failed
PS2TEST status=0
pc-test: PASS lanterns
```

`./x web lanterns --test` runs the same under Node. More about checks, including how to
check the picture itself and how to script the controller, is in
[Testing a game](testing.md).

## 7. Change the level in Blender

Open `games/lanterns/art/Hamlet.blend` in Blender (4.2 or newer).

1. In the Outliner, click the collection **LVL_Hamlet** so that new objects go into it.
2. **Add → Empty → Plain Axes**. Move it somewhere on the lawn (for example X 6, Y −6,
   Z 1.2) and rename it `Lantern.Gate`.
3. In the **Object** properties tab, open **Custom Properties**, press **New**, then the
   gear beside the new property: set **Type** to *String*, **Property Name** to
   `PropSpawn` and the value to `Lantern`.
4. **File → Export → Export All Collections** (every collection here already has a glTF
   exporter that writes into `assets/`), and save the file.

Run the checks again:

```text
  FAIL  the level has three things to find
  FAIL  nothing is found before the player moves
```

Nothing in the code changed, and the checks noticed that the level did: there are four
things now. Change the two checks to say four (`hunt.total == 4`, `"FOUND 0 OF 4"`) and
they pass again; in the browser a fourth lantern bobs where you put the empty.

The whole Blender side (prefixes, exporter settings, properties, animations, bones,
budgets) is in [From Blender to the PS2](BLENDER.md).

## 8. On the console

With the toolchain image built and ps2link running (see
[Getting started](getting-started.md#first-run-a-playstation-2)):

```sh
export PS2HOSTNAME=<console address>
./x ps2 lanterns --release --test      # the same four checks, on the PlayStation 2
./x ps2 lanterns --release --run       # play it
./x ps2 lanterns --release --iso       # a disc image: target/ps2/release/lanterns.iso
```

The build prints how much of the console's memory the program takes
(`elf-size: program uses … KiB of RAM (budget 4096 KiB)`) and fails if any instruction is
left that the PS2's CPU cannot run.

## Where to go next

- Give the hunt an ending: when everything is found, play a longer sound, or let START
  begin again. `examples/hopper` restarts a level by despawning and spawning it.
- Hide things behind your own property instead of `PropSpawn`: any custom property is
  readable through the `Properties` component. See the [Reference](reference.md#properties).
- Keep the best time between runs: [Saves](saves.md), and `examples/launches`.
- Check what a frame costs on the console before the level grows:
  [Performance](performance.md).
- Read a complete small game: `examples/bricks` (2D), `examples/hopper` (3D) or
  `examples/rally`.
- Give things behaviour of their own (an enemy that notices, chases and gives up):
  [ECS and state machines](ecs-and-state-machines.md).
- See menus, a save, two levels, a pause and sound put together in one game:
  [A whole small game](showcase.md), a tour of `examples/gleamway`.
