# Your first game

In this tutorial you turn the starter that `./x new` creates into a small game,
**Lantern Hunt**: walk around a hamlet and find the three things hidden in it. You will
add a resource, two systems, a line of text, a sound and the game's own automatic
checks, then change the level in Blender, and finally put it on a console.

It takes about half an hour. You need what [Getting started](getting-started.md) lists
for a PC and a browser; Blender and a console are only needed for the last two steps.
New to Rust or to Bevy? [Rust in brief](rust-in-brief.md) and
[Bevy in brief](bevy-in-brief.md) explain every idea this page uses.

The finished code is in [`first-game/lib.rs`](first-game/lib.rs). Every block of Rust on
this page is quoted from that file (or, for the starter, from the template that
`./x new` copies), with its line numbers. The file is compiled and its checks are run
by this project's CI (the machine that tests every change), so what you read here
builds.

## 1. Create the game

```sh
./x new lanterns
./x web lanterns --run
```

Open <http://localhost:8000/?game=lanterns>. You are standing on a lawn between a hut, a
windmill and a pond; W A S D (or the arrow keys, or a gamepad's left stick) walk. Stop
the server with Ctrl-C when you have looked around. (`./x pc lanterns --run` shows the
same game in a window; the keys are the same, see
[Input](input.md#keyboard-and-mouse).)

![A blocky figure in blue seen from behind on a green lawn, a brick hut with a red roof and a fence to the left, a windmill to the right, a lantern over a pond ahead, and LEFT STICK: WALK at the bottom](images/starter-ps2.jpg)
*The starter, here on a PlayStation 2: the level, the character and the line of text
that `./x new` gives you.*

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

Open `src/lib.rs`. It is a Bevy *app*: a list of *systems* (functions) that Bevy runs,
some once at the start and some every frame ([Bevy in brief](bevy-in-brief.md)). This is
the template it was copied from; in your file `GAME_NAME` reads `lanterns`:

From `tools/template/src/lib.rs`, lines 64-72:

```rust
fn main() {
    println!("GAME_NAME");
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
the props' animations and move the player. The player is a
[`Character`](characters.md): walls stop it and the ground carries it. The camera moves
itself: it has the engine's [`FollowCamera`](camera.md#a-camera-that-follows), which
keeps it behind and above the player. Read the systems once: they are commented, and
everything below builds on them.

Two things about the file as a whole:

- It starts with `#![no_std]`. A PS2 has no operating system, so Rust's standard library
  is not there; `core` and `alloc` (`Vec`, `String`, `format!`) are
  ([Rust in brief](rust-in-brief.md)).
- The same file is the game on all three platforms. There is no `#[cfg]` in it.

## 2. Something to keep score in

A hunt needs to know how many things there are, how many are found, and how long it has
taken. In Bevy that is a *resource*: one value that belongs to the whole game, not to
one entity. Add near the other types:

From `docs/first-game/lib.rs`, lines 42-65:

```rust
/// How close the player must come to a thing to find it, in metres.
const REACH: f32 = 2.5;
// ...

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

and register the resource in `main`, after the line with `ClearColor`:

From `docs/first-game/lib.rs`, line 86:

```rust
        .init_resource::<Hunt>()
```

Line by line: `REACH` is a constant, a number with a name, so that the distance is
written in one place. `Hunt` holds three numbers; `#[derive(Resource)]` is what lets
Bevy keep it for the whole game. `Found`, `Counter` and `Ding` are explained as they are
used below. Nothing happens on screen yet: these are only types.

`init_resource` makes the `Hunt` with its default values (all zero), which is what
`#[derive(Default)]` is for. `Found` and `Counter` are *components* with nothing in
them: marks to find entities by.

## 3. A line of text and a sound

Text is an entity with a `Text` and a `Transform`. In 2D, (0, 0) is the middle of the
screen, +y is up and one unit is one pixel, so y = 200 is near the top (of a PAL picture,
which is 512 lines, and of an NTSC one, which is 448). At the end of `setup`:

From `docs/first-game/lib.rs`, lines 119-124:

```rust
    commands.spawn((
        Counter,
        Text::new("", 2, Color(255, 236, 150)),
        Transform::from_xyz(0.0, 200.0, 0.0),
    ));
    commands.insert_resource(Ding(audio.add(Sound::tone(880, 150, 200))));
```

The first `spawn` makes one entity with three components: the `Counter` mark, the text
(empty for now; `count` in step 5 fills it in) in a pale yellow, and its place. The
last line makes the sound and stores its id in the `Ding` resource, where `hunt` will
find it.

The second argument of `Text::new` is the size: each character is 8 pixels times that.
The built-in font has capitals, digits and punctuation; small letters are drawn as
capitals ([Text and fonts](2d/text.md)).

`Sound::tone(880, 150, 200)` makes a sound in code: 880 Hz for 150 milliseconds at
volume 200 of 255. `audio.add` stores it and returns a `SoundId` to play it by
([Sound and music](audio.md)). For that line `setup` needs the audio resource, so add a
parameter to it:

From `docs/first-game/lib.rs`, line 101:

```rust
    mut audio: ResMut<Audio>,
```

and bring the new names into scope at the top of the file. `use alloc::format;` is a
new line; `Audio`, `FrameStats`, `Rotate`, `Sound` and `SoundId` join the `bevy_ps2`
list; and `test::Checks` joins `println` in the last line. The lines between stay as
they are:

From `docs/first-game/lib.rs`, lines 15-27:

```rust
use alloc::format;
// ...
use bevy_ps2::{
    AnimationPlayer, Audio, Camera3d, Character, ClearColor, Color, Display, FollowCamera,
    FrameStats, Meshes, PropSpawn, Ps2Plugin, Rotate, SceneId, Scenes, Sound, SoundId, SpawnPoint,
    Text,
};
// ...
use ps2_rt::{println, test::Checks};
```

## 4. Finding things

What is there to find? The level already says. In `Hamlet.blend` three *empties*
(objects with a place and no shape) carry the custom property `PropSpawn` (two say
`Lantern`, one says `Flag`); the engine puts the named prop at each and gives the entity
a `PropSpawn` component
([the `PropSpawn` property](levels/placing.md#the-propspawn-property)). So "a thing to
find" is simply "an entity with `PropSpawn`", and the game needs no list of its own:

From `docs/first-game/lib.rs`, lines 127-164:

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

Reading it from the top: `reached` is a plain function, so the checks can call it too.
`hunt` runs every frame. Its parameters are what it needs from the world: `commands`
to change entities, the clock, the `Hunt`, the sound, and three *queries* (lists of
the entities that have certain components). It counts the things, adds the frame's time
while the hunt is on, and then looks at each thing not found yet: if the player is
within reach it marks it, counts it, plays the note and prints a line.

Four things to notice:

- `hidden` asks for things `Without<Found>`. Once a thing is marked it drops out of the
  query, so it is found only once, and the loop gets shorter as the hunt goes on.
- A thing's place is its `GlobalTransform` (where it is in the world), not its
  `Transform` (where it is relative to its parent).
- The reward costs one line. `Rotate` makes an entity turn about its own up axis, and
  the lantern is a child of the entity that carries the `PropSpawn`, so it turns along.
- `time.delta_secs()` is the time since the last frame: a fiftieth of a second on a PAL
  TV, a sixtieth on an NTSC one. Adding it up counts seconds on both
  ([Time](time.md)).

## 5. Showing the count

From `docs/first-game/lib.rs`, lines 166-180:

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

`count` asks for the one `Text` that has the `Counter` mark, builds the words it should
show (`{:.0}` prints the seconds without decimals), and writes them only when they
differ, so that the engine is not told every frame that the text changed.

Add both systems to the chain in `main`, after the ones that move the player:

From `docs/first-game/lib.rs`, lines 88-91:

```rust
        .add_systems(
            Update,
            (place_player, start_props, walk, hunt, count).chain(),
        )
```

`.chain()` runs the five in this order every frame: the player moves first, then the
hunt looks where it stands, then the text is brought up to date.

Run it (`./x web lanterns --run`) and walk to the lantern by the pond: a note, the
lantern spins, the text says `FOUND 1 OF 3`. The second lantern hangs on the hut, and
the flag stands to the left of it.

![The lawn with the hut, the flag, the windmill and the pond, the figure seen from behind, FOUND 0 OF 3 at the top](images/start/lanterns-start.png)
*The finished game as it starts: the count at the top is the new line of text.*

![The same view a few steps further on, with FOUND 1 OF 3 at the top](images/start/lanterns-found.png)
*After walking straight ahead for a second and a half: the lantern by the pond is
found. (Both pictures are the web build's, taken with the stick held by a script.)*

## 6. Checks: the game tests itself

Every example in this project carries its own checks, and so can your game. A check is
a line of code in a system; the test runners watch the program's output for the line
`PS2TEST status=N` and take N as the verdict (0 is a pass). The same checks then run on
a PC, in a browser and on the console.

From `docs/first-game/lib.rs`, lines 44-206:

```rust
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 30;
// ...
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

`checks` does nothing until frame 30, by when the level has been spawned and `hunt` has
counted. Then each `t.check` takes a sentence and something that must be true: that
there are three things, that none is found and the text says so, that there is one
player, and that `reached` answers yes from one metre away and no from four. The last
check tests the rule itself with made-up places, so it needs nobody to walk.

and in `main`:

From `docs/first-game/lib.rs`, line 92:

```rust
        .add_systems(First, checks)
```

`FrameStats` is the engine's resource with the frame number and timings. The checks
run in `First`, the earliest part of a frame, so they look at what the frame before
left behind. `t.report()` prints the verdict and lets the game carry on, so the same
program is still a game; `t.finish()` would end it. Now:

```sh
./x pc lanterns --test
```

After the build's own lines (what the converter made of each Blender file, and one line
of sizes) the game speaks:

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

### Try changing

Each row was made in a fresh copy of the finished game and run (`./x pc … --release
--test`, or the web build with a script holding the stick forward). Put the line back
afterwards.

| Change | What you see | What the checks report |
|---|---|---|
| `const REACH: f32 = 0.5;` | You must stand right under a thing to find it | `FAIL  a thing is found from close by, whatever its height`; `3 passed, 1 failed`, `PS2TEST status=1` |
| `const REACH: f32 = 6.0;` | `found 1 of 3` is printed before you touch anything: the lantern by the pond is within 6 m of the start | `FAIL  nothing is found before the player moves` and `FAIL  a thing is found from close by, whatever its height`; status 2 |
| Take `hunt,` out of the chain in `main` | Nothing is ever counted or found | `FAIL  the level has three things to find` and `FAIL  nothing is found before the player moves`; status 2 |
| Delete the line `.init_resource::<Hunt>()` | The game stops at once with a panic that ends in `Resource does not exist`: a system asked for a `Hunt` and there is none | no verdict: `pc-test: TIMEOUT or crash before a result` |
| In `hunt`, write `With<PropSpawn>` for `(With<PropSpawn>, Without<Found>)` | At the first lantern the count runs away: `found 1 of 3`, `found 2 of 3`, … `found 8 of 3`, one more every frame you stand there | all 4 checks still pass: they look before anybody walks. A check is only as good as what it looks at |
| `t.finish();` for `t.report();` | The verdict is the last thing the program does: the picture stops at frame 30 and walking finds nothing | all 4 checks still pass |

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
   `PropSpawn` and the value to `Lantern`
   ([the steps with pictures](blender-properties.md#adding-a-custom-property-in-blender)).

   ![The Custom Properties panel of the empty Lantern.Pond: PropSpawn with the text Lantern](images/blender-properties/properties-lantern-pond.png)
   *What the panel looks like on one of the lanterns the level already has.*
4. **File → Export → Export All Collections** (every collection here already has a glTF
   exporter that writes into `assets/`), and save the file.

   ![Blender's File menu, with the entry Export All Collections under Import and Export](images/blender/export-all-collections.png)
   *One menu entry exports every collection.*

Run the checks again:

```text
  FAIL  the level has three things to find
  FAIL  nothing is found before the player moves
```

Nothing in the code changed, and the checks noticed that the level did: there are four
things now (`hunt` counts the entities with `PropSpawn` every frame). Change the two
checks to say four (`hunt.total == 4`, `"FOUND 0 OF 4"`) and they pass again; in the
browser a fourth lantern bobs where you put the empty. (This step needs Blender and was
not repeated when this page was last checked; the two failing lines follow from the
code of `hunt` and `checks` above.)

The whole Blender side (collection names, exporter settings, materials, budgets) is in
[From Blender to the PS2](BLENDER.md); properties are in
[Properties in Blender, components in the game](blender-properties.md), and animations
and bones in [Animation](animation.md).

## 8. On the console

With the toolchain image built and ps2link (the small program on the console that takes
a game over the network cable) running, see
[Getting started](getting-started.md#first-run-a-playstation-2):

```sh
export PS2HOSTNAME=<console address>
./x ps2 lanterns --release --test      # the same four checks, on the PlayStation 2
./x ps2 lanterns --release --run       # play it
./x ps2 lanterns --release --iso       # a disc image: target/ps2/release/lanterns.iso
```

The build prints how much of the console's memory the program takes
(`elf-size: program uses … KiB of RAM (budget 4096 KiB)`) and fails if any instruction is
left that the PS2's CPU cannot run ([why](ps2-explained.md#the-fpu-floats-but-not-quite-like-a-pcs)).
A disc image is one file with the program and its assets, for a loader on the console:
[Disc images and OPL](disc-images.md). How the three platforms differ is in
[Three platforms](PLATFORMS.md).

## Where to go next

- Give the hunt an ending: when everything is found, play a longer sound, or let START
  begin again. [`hopper`](examples/hopper.md) restarts a level by despawning the entity
  the whole level hangs under and spawning it again.
- Hide things behind your own property instead of `PropSpawn`: any custom property is
  readable through the `Properties` component. See
  [your own properties](blender-properties.md#behaviour-from-custom-properties).
- Keep the best time between runs: [Saves](saves.md), and
  [the `launches` example](assets/files.md#the-launches-example).
- Make the player jump, or keep the camera out of walls:
  [A character that walks and jumps](characters.md), [Cameras](camera.md).
- Check what a frame costs on the console before the level grows:
  [Performance](performance.md).
- Read a complete small game: [`bricks`](examples/bricks.md) (2D),
  [`hopper`](examples/hopper.md) (3D) or [`rally`](examples/rally.md).
- See menus, a save, two levels, a pause and sound put together in one game:
  [A whole small game](showcase.md), a tour of `examples/gleamway`.
