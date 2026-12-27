# `hopper`

Category: [Examples](README.md) › Small complete games

## What it shows

**Pond Hop** is a small 3D platform game. A round green hopper stands on the bank of a
pond. Four stepping stones lead to the far bank, where a beacon turns. Five amber gems
float on the way. Walk and jump across, take as many gems as you can, and reach the
beacon; a clock counts the seconds. Miss a stone and you splash, which costs nothing but
time: the hopper is back at the start.

It is the first of the larger games that is *made in Blender*: the pond, its collision,
the gem and the hopper are four files exported from one `.blend`. The code places
nothing by coordinates. Where the hopper starts, where the gems float and where the goal
is are written in the level, as custom properties on objects. So it is the example to
read for:

- loading a **level** with its **collision**, and a **character** on an entity of the
  game's own;
- a **spawn point**, **props placed by the level**, and **properties of the game's own**
  that become components;
- the engine's **`Character`**, walked by a **`MoveIntent`**: walls, gravity, jumping and
  steps, with no movement code in the game;
- **handing a character over** from a script to a player, by adding components;
- a **camera that follows**;
- **starting a level again** by despawning it and spawning it once more.

## Picture

![The far bank seen from behind the hopper: two grey eight-sided stones with grass tops in dark water, a green ball with eyes on the further one, a bank with a signpost-like beacon, and the words GEMS 3/5 SPLASHES 0 2.9 S](../images/examples/hopper.png)
*`hopper` after three seconds of its script: three gems taken, no splash, two stones to
go.*

![Seen from the near bank, whose grass fills the bottom of the picture: the green hopper in the air before the first stone, three more stones behind it with small amber gems over them, the far bank and its beacon, and the words GEMS 0/5 SPLASHES 0 0.5 S](../images/examples/hopper-start.png)
*Half a second into the script: the hopper has left the near bank with its first jump.
Each gem is a prop the level asked for with `PropSpawn`.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc hopper --run` |
| In a browser | `./x web hopper --run` |
| On a console | `./x ps2 hopper --release --run` |
| Its checks | `./x pc hopper --test`, `./x web hopper --test`, `./x ps2 hopper --release --test` |

## Controls

| On the controller | On the keyboard | What it does |
|---|---|---|
| Left stick | W A S D | Walks; up on the stick is away from the camera |
| D-pad | Arrow keys | The same; a pressed d-pad wins over a stick that is pushed less far |
| ✕ | Space | Jumps, when the hopper is on the ground |
| START | Enter | Starts again: the gems come back, the clock is at zero |

The keys are the engine's fixed layout
([Keyboard and mouse as the controller](../input.md#keyboard-and-mouse-as-the-controller)).
The camera cannot be turned: it always looks the same way across the pond.

In the PC's window and on the web page there is no script: the hopper is yours from the
first frame and the checks do not run. F1 (or "Play by itself" on the page) starts the
game again with the script. In a test and on a console a script walks and jumps towards
the next gem for the first 350 frames, then the hopper is yours
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

## Its assets

Four files in `examples/hopper/assets/`, all exported from one Blender file,
`examples/hopper/art/Pond.blend`. Each is one *collection* of that file (Blender's folder
for objects), and the start of the collection's name says what it is
([The layout](../BLENDER.md#the-layout)):

| File | Collection | What is in it |
|---|---|---|
| `levels/LVL_Pond.glb` | `LVL_Pond` | What you see: two banks (`Bank`, `Isle`), four stones (`Stone.1` to `Stone.4`), the pond's bed and its water, a beacon with a vane, and nine objects with nothing to draw: `Start`, `Goal`, `Gem.1` to `Gem.5`, a camera and `Sun`. 19 objects |
| `collision/COL_Pond.glb` | `COL_Pond` | What you stand on and bump into, never drawn: the four stones and the two banks as plain shapes, 136 triangles |
| `props/PROP_Gem.glb` | `PROP_Gem` | One gem |
| `characters/CH_Hopper.glb` | `CH_Hopper` | The hopper: a body, with two eyes (each with a pupil) and two feet as its children. 7 objects, no bones, no animations |

No file has a texture: every surface is a plain colour of its Blender material.

What makes the level a game is in its **custom properties**, small named values typed
into Blender's Object tab ([Adding a custom property in
Blender](../blender-properties.md#adding-a-custom-property-in-blender)):

```text
LVL_Pond
  Start      (an empty at 0.8 m from the bank's middle)     SpawnPoint = true
  Goal       (an empty at the beacon)                       Goal = 1.0
  Gem.1      (an empty 0.9 m above the first stone's top)   PropSpawn = "Gem"   Pickup = 1.0
  Gem.2 … Gem.5                                             PropSpawn = "Gem"   Pickup = 2.0 … 5.0
  Vane       (the beacon's top, a child of the beacon)      Rotate = 1.6
PROP_Gem
  Gem                                                       Rotate = 2.6
```

| Property | Whose it is | What it does |
|---|---|---|
| [`SpawnPoint`](../levels/placing.md#the-spawnpoint-property) | The engine's | Marks where the player starts. The engine moves nobody: the game reads the place |
| [`PropSpawn`](../levels/placing.md#the-propspawn-property) | The engine's | The prop of that name (`PROP_Gem`) is loaded with the level and appears at the object, as its child |
| [`Rotate`](../blender-properties.md#the-rotate-property) | The engine's | The object turns by itself, so many radians a second. No code of the game is involved |
| `Pickup` | This game's | "This is something to take", and in which order the script should take them |
| `Goal` | This game's | "The crossing ends here" |

The last two mean nothing to the engine. The game tells it, once, which component each of
them becomes ([The app](#the-app), below), and from then on the objects that carry them
are found with a query ([Properties that become
components](../blender-properties.md#properties-that-become-components)).

To change the level, open `art/Pond.blend` in Blender, change it, and export the
collections again: File → Export All Collections writes every collection that has an
exporter ([Setting up the exporters](../BLENDER.md#setting-up-the-exporters-step-by-step)).
Then build: the build turns each `.glb` into the `.scn` file the game reads
([The converter](../BLENDER.md#the-converter-from-glb-to-scn),
[Assets and file names](../assets.md)). Both the `.blend` and the `.glb` files are in the
repository, so the game builds without Blender.

## A tour of the source

### How it is put together

`Cargo.toml`, `src/main.rs` (four lines for the PC), `src/lib.rs` (545 lines), and the
`art/` and `assets/` folders above.

| Kind | Name | What it is for |
|---|---|---|
| Constants | `SPEED`, `TURN`, `JUMP`, `GRAVITY` | 4.5 metres a second; turning at up to 12 radians a second; a jump starts at 7.5 metres a second upwards and loses 20 each second |
| Constants | `RADIUS`, `WAIST`, `STEP` | The hopper for collisions: a ball 0.35 m in radius, its middle 0.5 m above the feet; a ledge up to 0.3 m is stepped onto |
| Constants | `DROWNED`, `REACH`, `GEMS`, `CAMERA`, `CHECK_FRAME`, `SKY` | Below −1.2 m is water; a gem within 0.9 m is taken; five gems; the camera's place behind the hopper |
| Constants | `MOVE`, `HOP`, `AGAIN` | The three things the player can do, by number (`Action`) |
| Component | `Hopper` | Marks the player's entity |
| Component | `Pond` | Marks the root entity of the level |
| Component | `Pickup(number)`, `Goal` | Made from the level's properties of the same names |
| Component | `Hud` | Marks the one line of text |
| Component | `Character`, `MoveIntent`, `FaceMovement` (the engine's) | The hopper's size and strength; where it wants to go; turning towards it |
| Resource | `Run { level, hopper, start, gems, splashes, seconds, finished }` | What was loaded, where the start is, and how the crossing is going |
| Resource | `Sounds` | Four sounds made in code: jump, gem, splash, done |

Unlike in `bricks`, one unit here is a metre, and y is up. The pond lies along −z: the
start is near z = 0 and the far bank begins at z = −17.

There are two "screens", crossing and finished, and they are one `bool`,
`run.finished`. The game goes on in both; only the clock stops and the text changes, so
it needs no Bevy state (`bricks` has one).

The systems, in the order they run in a frame:

| When | System | What it does |
|---|---|---|
| Once (`Startup`) | `setup` | Binds the buttons; loads the level and the character; spawns the level, the hopper, the camera, the text; makes the sounds |
| First in every frame (`First`) | `checks` | Remembers the highest point the hopper reached; at frame 350 of a run that plays by itself: 12 checks |
| Every frame (`Update`), 1st | `one_camera` | Switches the level's own camera off |
| 2nd | `splash` | A hopper in the water is put back on the start |
| 3rd | `collect` | Takes the gems in reach; notices the goal |
| 4th | `tick` | The clock of the crossing |
| 5th | `script` | In the first 350 frames of a run that plays by itself: writes the hopper's `MoveIntent` |
| 6th | `hand_over` | When the script is over: gives the hopper to the controller |
| 7th | `restart` | On START: despawns the level, spawns it again, puts the hopper back |
| 8th | `stretch` | Stretches the hopper with its jump |
| 9th | `jump_sound` | A sound for each jump the engine made |
| 10th | `hud` | Rewrites the line of text ten times a second |
| After `Update` | the engine | Writes the player's stick and ✕ into the `MoveIntent`; walks the hopper by it; turns it and what has `Rotate`; moves the follow camera; draws |

No system of the game moves the hopper. That is the engine's work, after `Update`.

### The app

From `examples/hopper/src/lib.rs`, lines 158-180:

```rust
fn main() {
    println!("hopper");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        // What is set in Blender arrives as components of this game.
        .property::<Pickup>("Pickup")
        .property::<Goal>("Goal")
        .add_systems(Startup, setup)
        // The engine walks the hopper after `Update`. So the game's rules come first
        // in a frame, and look at where the last frame's walk ended; then the intent
        // for this frame's walk is written.
        .add_systems(
            Update,
            (
                one_camera, splash, collect, tick, script, hand_over, restart, stretch, jump_sound,
                hud,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}
```

- One plugin, a clear colour (the sky), `setup`, a chain of small systems and the checks.
  Nothing has to be added for 3D, for scenes, for the character or for the camera:
  `Ps2Plugin` brings them all.
- `.property::<Pickup>("Pickup")` says: an object with the property `Pickup` gets this
  game's component `Pickup`. The same for `Goal`.
- The order is worth a look. The engine walks the hopper after `Update`, so when a frame's
  systems begin, the hopper stands where the last frame's walk left it. The rules look at
  that first (is it in the water, is a gem in reach); then the script writes the wish for
  this frame's walk.

How a property becomes a component is a few lines for each one:

From `examples/hopper/src/lib.rs`, lines 113-132:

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

/// Where the crossing ends, from the level's `Goal` property.
#[derive(Component)]
struct Goal;

impl FromProperty for Goal {
    fn from_property(_: &Value, _: &Properties) -> Option<Self> {
        Some(Goal)
    }
}
```

`from_property` gets the value typed into Blender. `value.number()?` gives up when it is
not a number: such an object gets no `Pickup`. `Goal` takes any value, because only its
being there counts ([Your own properties](../blender-properties.md#your-own-properties)).

### `setup`: load, read the level, spawn

From `examples/hopper/src/lib.rs`, lines 195-207:

```rust
    // LVL_Pond with COL_Pond, and the gems its PropSpawn objects ask for.
    let level = scenes.load_level("Pond", &mut display, &mut meshes);
    let hopper = scenes.load("characters/CH_Hopper.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(hopper)) = (level, hopper) else {
        panic!("could not load the level or the character: {level:?} {hopper:?}");
    };
    // Where the hopper starts: the level's spawn point.
    let Some((_, start)) = scenes.spawn_points(level).next() else {
        panic!("the level needs an object with SpawnPoint");
    };
    let start = start.translation;
    let root = scenes.spawn(level, &mut commands);
    commands.entity(root).insert(Pond);
```

Loading and spawning are two steps
([Scenes from Blender](../blender/in-the-game.md#scenes-from-blender)).

- `load_level("Pond", …)` reads `levels/LVL_Pond.scn`, the collision of the same name,
  and every prop a `PropSpawn` object of the level names: three files for one call. It
  answers a `SceneId`, a number for what was loaded. Nothing is on the screen yet.
- `scenes.load(path, …)` reads one file; the hopper is loaded this way. Note `.scn`, not
  `.glb`: the game reads what the build made.
- If either fails, the game stops with a message. A missing file is a mistake in the
  build, not something to play through.
- `scenes.spawn_points(level)` answers the level's objects with `SpawnPoint`, each with its
  name and place, read from the loaded file: no entity is needed yet. The game takes the
  first. There is no coordinate in the code: move the `Start` empty in Blender, export,
  and the hopper starts there ([Spawn points](../levels/placing.md#spawn-points)).
- `scenes.spawn(level, &mut commands)` makes the entities: one per object, all under one
  root entity, which is answered. The game marks that root with its own `Pond`:
  despawning the root removes the whole level, and `restart` finds it by the mark.

Then the hopper:

From `examples/hopper/src/lib.rs`, lines 217-247:

```rust
    // The hopper: an intent, a character of its own size for the engine to walk by it,
    // and a turn towards where it goes. The level's collision is the only one there
    // is, so the engine finds it by itself.
    let player = commands
        .spawn((
            Hopper,
            MoveIntent::default().speeds(SPEED, SPEED, SPEED),
            FaceMovement { turn_speed: TURN },
            character(),
            Transform::from_translation(start),
        ))
        .id();
    if !bevy_ps2::self_play() {
        // No script: the hopper is the player's from the first frame.
        commands.entity(player).insert(by_controller());
    }
    scenes.spawn_under(hopper, player, &mut commands);
    // The engine's follow camera, always on the same side of the hopper.
    let mut follows = FollowCamera::new(player)
        .at(CAMERA.z, CAMERA.y)
        .swing(Swing::Fixed);
    follows.speed = 4.0;
    commands.spawn((
        follows,
        Camera3d {
            fov_degrees: 55.0,
            near: 0.5,
            far: 70.0,
        },
        Transform::from_translation(start + CAMERA).looking_at(start + Vec3::Y, Vec3::Y),
    ));
```

The player is an entity of the game's own. Each component says one thing about it:

| Component | What it says |
|---|---|
| `Hopper` | This is the player (the game's own mark) |
| `MoveIntent` with `.speeds(SPEED, SPEED, SPEED)` | It is moved by its intent, always at 4.5 metres a second (walking, running and crouching alike) |
| `FaceMovement { turn_speed: TURN }` | It turns towards where it goes, at up to 12 radians a second |
| `Character` | Its size and strength |
| `Transform` | Where its feet are |

With `MoveIntent` and `Character` on one entity the engine walks it, every frame
([Characters moved by intent](../characters/intent.md)). Nobody has said yet *who* writes
the intent: that is [below](#script-and-hand_over-who-writes-the-intent). `spawn_under`
hangs the hopper's model under the entity as children. The engine moves and turns the
entity, and the body, eyes and feet follow
([A character on an entity of your own](../blender/in-the-game.md#a-character-on-an-entity-of-your-own)).

The camera is an entity with a `Camera3d` (how wide it sees, 55 degrees, and between
which distances, 0.5 m to 70 m) and a `FollowCamera` that names the player. From then on
the engine keeps it 6.5 m behind and 3.4 m above the hopper, easing after it.
`Swing::Fixed` keeps it on the same side whatever the hopper does, which suits a course
that runs straight away from the viewer ([A camera that follows](../camera.md#a-camera-that-follows)).

The `Character` comes from a small function, because `restart` needs a fresh one too:

From `examples/hopper/src/lib.rs`, lines 134-145:

```rust
/// The hopper's size and strength, standing still.
fn character() -> Character {
    Character {
        radius: RADIUS,
        waist: WAIST,
        height: 1.0,
        step: STEP,
        gravity: GRAVITY,
        jump: JUMP,
        ..Character::default()
    }
}
```

These numbers are the feel of the game. With `jump` 7.5 and `gravity` 20 a jump rises
7.5 × 7.5 ÷ (2 × 20) = 1.4 m and lasts three quarters of a second, in which the hopper
covers 3.4 m at `SPEED`: enough for the gaps between the stones
([The character controller](../characters.md#the-character-controller) explains every
field).

### `one_camera`: the level's own camera

From `examples/hopper/src/lib.rs`, lines 274-276:

```rust
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
```

The level file has a camera object, and spawning the level makes it a `Camera3d` too. The
query finds every camera that has no `FollowCamera` and takes its `Camera3d` away, so
that only the game's camera is left. It runs every frame, which costs next to nothing and
also catches the camera that comes back when START spawns the level again.

### `script` and `hand_over`: who writes the intent

The script is the most interesting of the four games', because it must jump:

From `examples/hopper/src/lib.rs`, lines 354-369:

```rust
    let next_gem = gems
        .iter()
        .map(|(at, pickup)| (pickup.0, at.translation()))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let goal = goals.iter().next().map(|goal| goal.translation);
    let Some(target) = next_gem.map(|(_, place)| place).or(goal) else {
        return;
    };
    let way = (target - at.translation).with_y(0.0).normalize_or_zero();
    // `way` is a unit vector already; written as the wish it is (x to the right, y
    // forwards, which is -z).
    intent.wish = Vec2::new(way.x, -way.z);
    let ahead = collision.ground(at.translation + way * 0.9 + Vec3::Y * 2.0, 0.0);
    intent.jump = hopper.grounded
        && stats.frame > 20
        && ahead.is_none_or(|floor| (floor - at.translation.y).abs() > 0.05);
```

- `gems` is a query for the game's own component, `Query<(&GlobalTransform, &Pickup)>`:
  the level's gem markers. The lowest number still in the world is the next gem. When none
  is left the script heads for the `Goal`.
- `way` is the level direction to it. `intent.wish` is a `Vec2`: x to the right, y
  forwards, which is −z here, hence `-way.z`. `intent.jump` is the other half of the wish.
  Both are written into the hopper's `MoveIntent`, and the engine does the rest.
- `collision.ground(point, step)` asks the level's collision for the height of the floor
  under a point. The script asks 0.9 m ahead. Where there is no floor (water) or a floor
  at another height (the next stone), it jumps. A player's eyes do the same job
  ([The two questions for walking](../collision.md#the-two-questions-for-walking-ground-and-push_out)).

A player writes into the same `MoveIntent`, but with no system of the game at all. Two
components do it:

From `examples/hopper/src/lib.rs`, lines 264-266:

```rust
fn by_controller() -> (PlayerInput, MoveFromAction) {
    (PlayerInput(Port::ONE), MoveFromAction::new(MOVE).jump(HOP))
}
```

`PlayerInput` lets the controller in port 1 fill the entity's actions
([Input as a component](../input/more.md#input-as-a-component-actionstate)), and
`MoveFromAction` writes the action `MOVE` into the intent's direction and `HOP` into its
jump. So "the player takes over" is not a flag that every system must ask about. It is
these two components arriving on the hopper:

From `examples/hopper/src/lib.rs`, lines 379-385:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        return;
    }
    for (hopper, mut intent) in &mut hoppers {
        intent.stop();
        commands.entity(hopper).insert(by_controller());
    }
```

The query only finds a `Hopper` *without* `PlayerInput`, so this happens once. Before it,
`intent.stop()` clears what the script asked for last. In the PC's window there is no
script, and `setup` adds the two components at once (the `if` in the code above).

### `restart`: take the level away and bring it back

From `examples/hopper/src/lib.rs`, lines 400-410:

```rust
    if !actions.just_pressed(AGAIN) {
        return;
    }
    for level in &levels {
        commands.entity(level).despawn();
    }
    let root = scenes.spawn(run.level, &mut commands);
    commands.entity(root).insert(Pond);
    (run.gems, run.splashes, run.seconds, run.finished) = (0, 0, 0.0, false);
    at.translation = run.start;
    *hopper = character();
```

`actions` is the hopper's own `ActionState`: it is there once the hopper is the player's.
A taken gem was despawned, so "start again" has to bring gems back. The simplest way to
put a level back as it was is to spawn it again: despawn the root (everything under it
goes too), spawn the same `SceneId` once more, and mark the new root. Nothing is read
from the disc; the loaded level is still in memory. The hopper is not part of the level
and stays; it gets its place and a fresh `Character`, so that a jump in progress does not
carry over ([Switching and unloading levels](../levels.md#switching-and-unloading-levels)
goes on from here to really unloading).

### The walk, and what the game adds to it

[`tiles`](tiles.md) does walls, gravity and landing by hand in its `walk`. Here the game
has no such system. The engine reads the `MoveIntent`, keeps a ball at waist height out of
the walls, lets gravity pull, finds the floor under the feet (a ledge within `STEP` counts,
so the rim of a stone is climbed, not bumped), and writes the entity's place. It keeps
`grounded` and `rising` up to date in the `Character`. The game only says what it wants.

What the engine does *not* decide is what a fall means. Over water there is no collision,
so the hopper would fall for ever. The game draws the line:

From `examples/hopper/src/lib.rs`, lines 286-293:

```rust
    for (mut at, mut hopper) in &mut hoppers {
        if at.translation.y < DROWNED {
            audio.play(sounds.splash, 255);
            run.splashes += 1;
            at.translation = run.start;
            hopper.rising = 0.0;
        }
    }
```

Below `DROWNED` is a splash: the feet are put back on the start and the fall is cancelled.

`stretch` is looks only. The hopper is squashed and stretched by its upward speed: taller
and thinner going up, flatter coming down.

From `examples/hopper/src/lib.rs`, lines 416-420:

```rust
        let stretch = (hopper.rising * 0.03).clamp(-0.2, 0.25);
        let scale = Vec3::new(1.0 - stretch * 0.5, 1.0 + stretch, 1.0 - stretch * 0.5);
        if at.scale != scale {
            at.scale = scale;
        }
```

Because the model's parts are children of the player's entity, scaling that one entity
does it all. The scale is only written when it changes, so a hopper that stands still
costs no new transforms.

`jump_sound` shows the other direction, from the engine to the game. The engine sends a
[`Jumped`](../reference.md#jumped) message for every jump it makes, and the game answers
with a sound:

From `examples/hopper/src/lib.rs`, lines 425-428:

```rust
fn jump_sound(mut jumped: MessageReader<Jumped>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    for _ in jumped.read() {
        audio.play(sounds.jump, 200);
    }
```

It rings for a real jump only: ✕ pressed in the air makes no message.

### `collect`: gems and the goal

From `examples/hopper/src/lib.rs`, lines 306-329:

```rust
    let Ok(hopper) = hoppers.single() else { return };
    let middle = hopper.translation + Vec3::Y * WAIST;
    for (marker, at) in &gems {
        if at.translation().distance(middle) < REACH {
            // The gem is the marker's child: it goes with it.
            commands.entity(marker).despawn();
            run.gems += 1;
            audio.play(sounds.gem, 230);
        }
    }
    // (The goal's own `Transform`: it is an object of the level, and the level stands
    // at the world's origin.)
    let at_goal = goals
        .iter()
        .any(|goal| hopper.translation.distance(goal.translation) < 1.4);
    if !run.finished && at_goal {
        run.finished = true;
        audio.play(sounds.done, 255);
    }
}

/// The clock of the crossing.
fn tick(time: Res<Time>, mut run: ResMut<Run>) {
    if !run.finished {
```

The gems here are the *markers*: the empties of the level that got a `Pickup`. Each has a
`GlobalTransform`, its place in the world (a plain `Transform` would be its place under
the level's root). A marker within `REACH` of the hopper's middle is despawned, and the
visible gem, its child, goes with it. No collider and no trigger zone is needed for five
gems: a distance is enough. When a game has many things to walk into,
[trigger zones](../collision/colliders-and-triggers.md#trigger-zones) do this for you.

`hud`, the last system, writes one of two lines into the text, every fifth frame: gems,
splashes and time while crossing, the result once finished.

## What it checks

12 checks (`./x pc hopper --test`); the program prints each with `ok` or `FAIL`:

- the level has its 19 objects
- the hopper started on the spawn point
- the level's collision came with it
- the bank is under the start, the water is not ground
- the far bank's wall pushes back
- a ledge within a step counts as floor
- the script jumps
- the script takes gems, and a taken gem is gone
- the hopper is out of the water
- Rotate properties arrived, on the level and inside the prop
- only the following camera is in use
- sky above the pond

What they prove, by group:

- **The files arrived whole (the first three).** The level has 19 objects and the
  character 7 (the name of the first check mentions only the level). The start read from
  `SpawnPoint` is at (0, 0, 0.8), where Blender has it. The collision has 136 triangles:
  four stones of 28 and two banks of 12. These catch a broken export or a converter that
  changed.
- **The collision answers (the next three).** `ground` finds the bank at height 0 under
  the start and nothing over the water. `push_out` moves a ball that overlaps the far
  bank's wall out to exactly its radius. `ground` with a step of 0.3 m counts a stone's
  top as floor for feet 0.2 m below it, and not for feet a metre lower. These ask the
  collision directly, with the game's constants; they do not show that the hopper itself
  did any of it.
- **The game was played (the next three).** "The script jumps" wants the hopper's feet to
  have been above 1 m at some time; the highest floor, the far bank, is at 1 m, so only
  a jump gets there (2.43 m in a run of mine). "The script takes gems" wants
  at least 2 taken, and as many markers with `Pickup` left as were not taken, so a taken
  gem is really gone. "Out of the water" wants the hopper above `DROWNED` at frame 350;
  it passes even after splashes (a run with the speed doubled had two, see below).
- **`Rotate` arrived.** One `Rotate` component for the beacon's vane and one for every
  gem still there: properties are turned into components both on a level's object and on
  an object inside a prop. It counts components; it does not watch anything turn.
- **"Only the following camera is in use"** counts `Camera3d` components: exactly one.
- **"Sky above the pond"** reads one pixel near the top left corner: it is the clear
  colour. It proves that the picture is not covered there, and nothing about the pond.

No check compares the picture as a whole, and the game runs on the real clock, so the
number of gems at frame 350 can differ between runs and machines.

## Ideas to change

Each change is one edit in `examples/hopper/src/lib.rs`. Try it with
`./x pc hopper --run` (F1 to watch the script) and `./x pc hopper --test`; put the file
back with `git checkout examples/hopper`. Two more changes to this
game are on other pages: [a weaker jump](../characters.md#used-in), and
[a script that never jumps](../input/more.md#try-changing-5).

In an unchanged run the script had all 5 gems, no splash, and stood at the goal
at frame 350; its highest point was 2.43 m.

| Change | What happens | How it was verified |
|---|---|---|
| Keep the level's camera: `commands.entity(camera).remove::<Camera3d>();` becomes `let _ = camera;` | Two cameras are left, and the picture comes from the level's own: a still view of the whole pond from behind the near bank, the hopper small in the distance (the picture below) | Run: "only the following camera is in use" fails; the other 11 pass |
| A short reach: `const REACH: f32 = 0.9;` becomes `0.3` | A gem must be touched, and the first floats 0.4 m above the hopper's middle. The script walks onto the first stone and waits under the gem for ever: nothing tells it to jump there | Run: "the script takes gems, and a taken gem is gone" fails (0 gems); the other 11 pass |
| Twice as fast: `const SPEED: f32 = 4.5;` becomes `9.0` | A jump carries twice as far. The script fell in twice, and still had all five gems and stood at the goal by frame 350 | Run: all 12 checks pass, with 2 splashes: "the hopper is out of the water" only looks at where it is at frame 350 |
| No step: in `character()`, `step: STEP,` becomes `step: 0.0,` | The script's hopper never gets off the near bank: it walks into the water again and again and its feet are never above the bank (20 splashes, no gem, by frame 350) | Run: "the script jumps" and "the script takes gems, and a taken gem is gone" fail; the other 10 pass, "a ledge within a step counts as floor" among them, because that check uses the constant `STEP`, not the hopper's `Character` |
| A camera that swings: delete `.swing(Swing::Fixed)` (keep the `;`) | The camera uses `Swing::Free`: it stays on the side of the hopper it is on and swings round as the hopper walks sideways, instead of always looking the same way across the pond | Run: all 12 checks pass. What you see is from the description of `Swing::Free` in `crates/bevy_ps2/src/camera.rs`, not from a picture |
| Water everywhere: `const DROWNED: f32 = -1.2;` becomes `0.2` | The near bank's top is at height 0, which now counts as water: every frame is a splash and the hopper is put back on the start, so it cannot leave | Run: 350 splashes in 350 frames. "The script jumps", "the script takes gems, and a taken gem is gone" and "the hopper is out of the water" fail; the other 9 pass |
| No squash and stretch: take `stretch` out of the list of systems in `main` | The hopper keeps its shape in a jump | Not run: `stretch` is the only system that writes the scale, and no check reads it |
| `Goal` means nothing: delete `.property::<Goal>("Goal")` from `main` | The empty at the beacon is there, but no entity has a `Goal`, so nobody can arrive: the clock runs on. The script has nowhere to go after the last gem; the `MoveIntent` keeps what it was last told, so the hopper walks on into the water | Run: all 12 checks pass, with 5 gems and 2 splashes. No check asks whether the goal was reached |
| `Pickup` means nothing: delete `.property::<Pickup>("Pickup")` | The gems hang there and turn, and cannot be taken. The script heads straight for the goal and lands in the water | Run: "the script takes gems, and a taken gem is gone" fails (0 gems, 3 splashes); the other 11 pass |
| A hopper that does not turn: delete `FaceMovement { turn_speed: TURN },` in `setup` | It walks and jumps as before, but slides sideways and backwards: only `FaceMovement` turns it to where it goes | Run: all 12 checks pass; none looks at which way it faces |
| A camera without easing: `follows.speed = 4.0;` becomes `follows.speed = 0.0;` | The camera is always exactly at its place behind the hopper, and no longer glides after it | Not run: [Distance, easing and what it looks at](../camera.md#distance-easing-and-what-it-looks-at) says what `speed` 0 means |

![The whole pond from behind the near bank: grass in front, four stones in a zigzag, the far bank and its beacon, the hopper a small ball on the far stones](../images/examples/hopper-level-camera.png)
*With the level's own camera left in: the same frame as the first picture of this page,
seen from where the camera stands in `Pond.blend`. It is also the best view of the level
as a whole.*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 250 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/properties.json` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 187; `Sound` at line 254; `SoundId` at line 152 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 161 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 119; `Value` at line 119; `Rotate` at line 462 |
| [Properties that become components](../blender-properties.md#properties-that-become-components) | `FromProperty` at `src/lib.rs` line 118; `Value` at line 119 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Pond.glb` |
| [Your own properties](../blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 164; `Properties` at line 119 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 184; `SceneId` at line 96 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Pond.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Pond.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Gem.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Hopper.glb` |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 235 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 135 |
| [Characters moved by intent](../characters/intent.md) | `MoveIntent` at `src/lib.rs` line 223; `FaceMovement` at line 224 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 495; `.collision` at line 350; `.push_out` at line 509 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 339 |
| [The controller](../input.md#the-controller) | `GamepadButton` at `src/lib.rs` line 192 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 265 |
| [An action map](../input/more.md#an-action-map) | `Actions` at `src/lib.rs` line 188; `Action` at line 89; `Binding` at line 190 |
| [Input as a component: ActionState](../input/more.md#input-as-a-component-actionstate) | `ActionState` at `src/lib.rs` line 395; `PlayerInput` at line 264; `MoveFromAction` at line 264 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 229 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 203 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Pond.glb` |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Pond.glb` |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 311 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Camera3d` at `src/lib.rs` line 241 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 474 |
- **Engine types:** [`Action`](../reference.md#action),
  [`ActionState`](../reference.md#actionstate), [`Actions`](../reference.md#actions),
  [`Audio`](../reference.md#audio), [`Binding`](../reference.md#binding),
  [`Camera3d`](../reference.md#camera3d), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FaceMovement`](../reference.md#facemovement),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats),
  [`FromProperty`](../reference.md#fromproperty), [`Jumped`](../reference.md#jumped),
  [`Meshes`](../reference.md#meshes), [`MoveFromAction`](../reference.md#movefromaction),
  [`MoveIntent`](../reference.md#moveintent), [`PlayerInput`](../reference.md#playerinput),
  [`Port`](../reference.md#port), [`Properties`](../reference.md#properties),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Swing`](../reference.md#swing), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 4 files in `examples/hopper/assets/`, exported from `art/Pond.blend` ([From
  Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2. Not run there again since its player moved to the engine's
`Character` and `MoveIntent`, and its camera to the engine's `FollowCamera`.

## Files

`examples/hopper/src/lib.rs` is the game; `src/main.rs` starts it on a PC; `assets/`
holds the pond, its collision, the hopper and the gem; `art/Pond.blend` is their source.

## See also

- [From Blender to the PS2](../BLENDER.md) and
  [Blender scenes in the game](../blender/in-the-game.md): collections, exporting,
  loading and spawning.
- [Properties in Blender, components in the game](../blender-properties.md): the engine's
  properties and your own.
- [Spawn points, markers and templates](../levels/placing.md).
- [A character that walks and jumps](../characters.md) and [Collision](../collision.md).
- [Cameras](../camera.md).
- [`scene`](scene.md): a larger level made the same way, with a character on bones.
- [`levels`](../levels/example.md): this pond as one of two levels that are switched and
  unloaded.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
