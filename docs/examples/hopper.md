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
  read in code;
- the engine's **`Character`**: walking, walls, gravity, jumping and steps in one call;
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
| D-pad | Arrow keys | The same; read when the stick is near its middle |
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

The last two mean nothing to the engine. It carries every property it does not know to
the game untouched, and the game asks for them by name
([Reading a property yourself](../blender-properties.md#reading-a-property-yourself)).

To change the level, open `art/Pond.blend` in Blender, change it, and export the
collections again: File → Export All Collections writes every collection that has an
exporter ([Setting up the exporters](../BLENDER.md#setting-up-the-exporters-step-by-step)).
Then build: the build turns each `.glb` into the `.scn` file the game reads
([The converter](../BLENDER.md#the-converter-from-glb-to-scn),
[Assets and file names](../assets.md)). Both the `.blend` and the `.glb` files are in the
repository, so the game builds without Blender.

## A tour of the source

### How it is put together

`Cargo.toml`, `src/main.rs` (four lines for the PC), `src/lib.rs` (459 lines), and the
`art/` and `assets/` folders above.

| Kind | Name | What it is for |
|---|---|---|
| Constants | `SPEED`, `JUMP`, `GRAVITY` | 4.5 metres a second; a jump starts at 7.5 metres a second upwards and loses 20 each second |
| Constants | `RADIUS`, `WAIST`, `STEP` | The hopper for collisions: a ball 0.35 m in radius, its middle 0.5 m above the feet; a ledge up to 0.3 m is stepped onto |
| Constants | `DROWNED`, `REACH`, `GEMS`, `CAMERA`, `CHECK_FRAME`, `SKY` | Below −1.2 m is water; a gem within 0.9 m is taken; five gems; the camera's place behind the hopper |
| Component | `Hopper` | Marks the player's entity |
| Component | `Character` (the engine's) | The hopper's size and strength, and whether it is on the ground or rising |
| Component | `Hud` | Marks the one line of text |
| Resource | `Run { level, hopper, level_root, start, goal, gems, splashes, seconds, finished }` | What was loaded, where the start and the goal are, and how the crossing is going |
| Resource | `Intent { walk, jump, restart }` | What the player or the script asks for this frame |
| Resource | `Sounds` | Four sounds made in code: jump, gem, splash, done |

Unlike in `bricks`, one unit here is a metre, and y is up. The pond lies along −z: the
start is near z = 0 and the far bank begins at z = −17.

There are two "screens", crossing and finished, and they are one `bool`,
`run.finished`. The game goes on in both; only the clock stops and the text changes.

The systems, in the order they run in a frame:

| When | System | What it does |
|---|---|---|
| Once (`Startup`) | `setup` | Loads the level and the character, reads the start and the goal from the level, spawns the level, the hopper, the camera, the text; makes the sounds |
| First in every frame (`First`) | `checks` | Remembers the highest point the hopper reached; at frame 350 of a run that plays by itself: 12 checks |
| Every frame (`Update`), 1st | `control` | Switches the level's own camera off; controller or script → `Intent` |
| 2nd | `restart` | On START: despawns the level, spawns it again, puts the hopper back |
| 3rd | `hop` | Moves the hopper with `Character::walk`; the water; facing and stretching |
| 4th | `collect` | Takes the gems in reach; notices the goal |
| 5th | `hud` | Rewrites the line of text ten times a second |
| After `Update` | the engine | Turns what has `Rotate`; moves the follow camera; draws |

### The app

From `examples/hopper/src/lib.rs`, lines 125-135:

```rust
fn main() {
    println!("hopper");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, restart, hop, collect, hud).chain())
        .add_systems(First, checks)
        .run();
}
```

The same shape as the 2D games: one plugin, a clear colour (the sky), an `Intent`, a
chain of systems in the order things must happen, and the checks before all of them.
Nothing has to be added for 3D, for scenes, for the character or for the camera:
`Ps2Plugin` brings them all.

### `setup`: load, read the level, spawn

From `examples/hopper/src/lib.rs`, lines 144-160:

```rust
    // LVL_Pond with COL_Pond, and the gems its PropSpawn objects ask for.
    let level = scenes.load_level("Pond", &mut display, &mut meshes);
    let hopper = scenes.load("characters/CH_Hopper.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(hopper)) = (level, hopper) else {
        panic!("could not load the level or the character: {level:?} {hopper:?}");
    };
    // Where things are, read from the level's objects by their properties.
    let marked = |property: &str| {
        scenes
            .objects(level)
            .find(|(_, _, properties)| properties.has(property))
            .map(|(_, at, _)| at.translation)
    };
    let (Some(start), Some(goal)) = (marked("SpawnPoint"), marked("Goal")) else {
        panic!("the level needs an object with SpawnPoint and one with Goal");
    };
    let level_root = scenes.spawn(level, &mut commands);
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
- `scenes.objects(level)` goes through the objects of the loaded file, each with its
  name, its place (measured from its parent, which for these two is the level itself)
  and its properties. The closure `marked` finds the first object that
  has a given property and answers where it is. That is how the game learns `start` and
  `goal` without a coordinate in the code: move the `Start` empty in Blender, export,
  and the hopper starts there
  ([Spawn points](../levels/placing.md#spawn-points)).
- `scenes.spawn(level, &mut commands)` makes the entities: one per object, all under one
  root entity, which is answered. Keep it: despawning the root removes the whole level,
  and `restart` does exactly that.

From `examples/hopper/src/lib.rs`, lines 172-189:

```rust
    let player = commands
        .spawn((Hopper, character(), Transform::from_translation(start)))
        .id();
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

The player is an entity of the game's own, with the game's mark, a `Character` and a
place. `spawn_under` hangs the hopper's model under it as children. The game then moves,
turns and stretches *its* entity, and the body, eyes and feet follow
([A character on an entity of your own](../blender/in-the-game.md#a-character-on-an-entity-of-your-own)).

The camera is an entity with a `Camera3d` (how wide it sees, 55 degrees, and between
which distances, 0.5 m to 70 m) and a `FollowCamera` that names the player. From then on
the engine keeps it 6.5 m behind and 3.4 m above the hopper, easing after it.
`Swing::Fixed` keeps it on the same side whatever the hopper does, which suits a course
that runs straight away from the viewer ([A camera that follows](../camera.md#a-camera-that-follows)).

The `Character` comes from a small function, because `restart` needs a fresh one too:

From `examples/hopper/src/lib.rs`, lines 92-103:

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

### `control`: one camera, and a script that looks before it leaps

From `examples/hopper/src/lib.rs`, lines 216-220:

```rust
    // The level brings a camera of its own (handy for looking at it in Blender); the
    // game uses the one that follows the hopper.
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
```

The level file has a camera object, and spawning the level makes it a `Camera3d` too. The
query finds every camera that has no `FollowCamera` and takes its `Camera3d` away, so
that only the game's camera is left. It runs every frame, which costs next to nothing and
also catches the camera that comes back when START spawns the level again.

The script is the most interesting of the four games', because it must jump:

From `examples/hopper/src/lib.rs`, lines 222-241:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: head for the gem with the lowest `Pickup` number, or the goal when
        // none is left, and jump wherever the floor ahead is not the floor underfoot.
        let (Ok((at, hopper)), Some(collision)) = (hoppers.single(), scenes.collision(run.level))
        else {
            return;
        };
        let next_gem = gems
            .iter()
            .filter_map(|(at, properties)| Some((properties.number("Pickup")?, at.translation())))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let target = next_gem.map_or(run.goal, |(_, place)| place);
        let way = (target - at.translation).with_y(0.0).normalize_or_zero();
        intent.walk = Vec2::new(way.x, -way.z);
        let ahead = collision.ground(at.translation + way * 0.9 + Vec3::Y * 2.0, 0.0);
        intent.jump = hopper.grounded
            && stats.frame > 20
            && ahead.is_none_or(|floor| (floor - at.translation.y).abs() > 0.05);
        return;
    }
```

- `gems` is a query for entities with a `PropSpawn` component: the level's gem markers.
  Each also carries a `Properties` component with everything typed into Blender.
  `properties.number("Pickup")` answers the number, or nothing if the object has no such
  property. The lowest number still in the world is the next gem; this is the game's own
  property at work.
- `way` is the level direction to it. The stick's "up" means away from the camera, which
  looks along −z, hence `-way.z`.
- `collision.ground(point, step)` asks the level's collision for the height of the floor
  under a point. The script asks 0.9 m ahead. Where there is no floor (water) or a floor
  at another height (the next stone), it jumps. A player's eyes do the same job
  ([The two questions for walking](../collision.md#the-two-questions-for-walking-ground-and-push_out)).

The player's half reads the stick, the d-pad, ✕ and START as in the other games.

### `restart`: take the level away and bring it back

From `examples/hopper/src/lib.rs`, lines 263-273:

```rust
    if !intent.restart {
        return;
    }
    commands.entity(run.level_root).despawn();
    run.level_root = scenes.spawn(run.level, &mut commands);
    (run.gems, run.splashes, run.seconds, run.finished) = (0, 0, 0.0, false);
    if let Ok((mut at, mut hopper)) = hoppers.single_mut() {
        at.translation = run.start;
        *hopper = character();
    }
}
```

A taken gem was despawned, so "start again" has to bring gems back. The simplest way to
put a level back as it was is to spawn it again: despawn the root (everything under it
goes too), spawn the same `SceneId` once more, and keep the new root. Nothing is read
from the disc; the loaded level is still in memory. The hopper is not part of the level
and stays; it gets its place and a fresh `Character`, so that a jump in progress does not
carry over ([Switching and unloading levels](../levels.md#switching-and-unloading-levels)
goes on from here to really unloading).

### `hop`: the character does the hard part

From `examples/hopper/src/lib.rs`, lines 290-318:

```rust
    // A long frame counts as a twentieth of a second, as it does for the character.
    let dt = time.delta_secs().min(0.05);
    if !run.finished {
        run.seconds += dt;
    }
    // Sideways: the stick's "up" is away from the camera, which looks along −z.
    let velocity = Vec3::new(intent.walk.x, 0.0, -intent.walk.y) * SPEED;
    let step = velocity * dt;
    if intent.jump && hopper.grounded {
        audio.play(sounds.jump, 200);
    }
    // Walls, gravity, the jump and the floor (a ledge within a step of the feet counts,
    // so the rim of a stone is climbed, not bumped) are the character's business.
    let mut feet = hopper.walk(collision, at.translation, velocity, intent.jump, dt);
    if feet.y < DROWNED {
        audio.play(sounds.splash, 255);
        run.splashes += 1;
        feet = run.start;
        hopper.rising = 0.0;
    }
    at.translation = feet;
    // Face the way it goes (the character faces −z), and stretch a little with the jump.
    if step.length_squared() > 0.0 {
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, step.normalize());
        at.rotation = at.rotation.slerp(facing, (12.0 * dt).min(1.0));
    }
    let stretch = (hopper.rising * 0.03).clamp(-0.2, 0.25);
    at.scale = Vec3::new(1.0 - stretch * 0.5, 1.0 + stretch, 1.0 - stretch * 0.5);
}
```

Compare this with `walk` in [`tiles`](tiles.md), which did walls, gravity and landing by
hand in forty lines. Here it is one call:

`hopper.walk(collision, feet, velocity, jump, seconds)` takes where the feet are, where
the game wants to go (metres a second; only across, not up), and whether to jump. It
answers where the feet end up after walls have pushed back, gravity has pulled and the
floor has been found. It keeps `grounded` and `rising` up to date in the component.
The game only says what it wants.

What the character does *not* decide is what a fall means. Over water there is no
collision, so the hopper would fall for ever. The game draws the line: below `DROWNED`
is a splash, and the feet are put back on the start with the fall cancelled.

The last lines are looks only. The model is turned towards where it goes, a part of the
way each frame (`slerp`) so that it does not snap round. And it is squashed and stretched
by its upward speed: taller and thinner going up, flatter coming down. Because the
model's parts are children of the player's entity, scaling that one entity does it all.

### `collect`: gems and the goal

From `examples/hopper/src/lib.rs`, lines 329-343:

```rust
    let Ok(hopper) = hoppers.single() else { return };
    let middle = hopper.translation + Vec3::Y * WAIST;
    for (marker, at, properties) in &gems {
        if properties.has("Pickup") && at.translation().distance(middle) < REACH {
            // The gem is the marker's child: it goes with it.
            commands.entity(marker).despawn();
            run.gems += 1;
            audio.play(sounds.gem, 230);
        }
    }
    if !run.finished && hopper.translation.distance(run.goal) < 1.4 {
        run.finished = true;
        audio.play(sounds.done, 255);
    }
}
```

The gems here are the *markers*: the empties of the level. Each has a `GlobalTransform`
(its place in the world; a plain `Transform` would be its place under the level's root)
and its `Properties`. A marker with `Pickup` within `REACH` of the hopper's middle is
despawned, and the visible gem, its child, goes with it. No collider and no trigger zone
is needed for five gems: a distance is enough. When a game has many things to walk into,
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
back with `git checkout examples/hopper`. The character's chapter has two more in this
game: [a weaker jump](../characters.md#used-in), and
[a script that never jumps](../input/more.md#try-changing-3).

In an unchanged run of mine the script had all 5 gems, no splash, and stood at the goal
at frame 350; its highest point was 2.43 m.

| Change | What happens | How it was verified |
|---|---|---|
| Keep the level's camera: `commands.entity(camera).remove::<Camera3d>();` becomes `let _ = camera;` | Two cameras are left, and the picture comes from the level's own: a still view of the whole pond from behind the near bank, the hopper small in the distance (the picture below) | Run: "only the following camera is in use" fails; the other 11 pass |
| A short reach: `const REACH: f32 = 0.9;` becomes `0.3` | A gem must be touched, and the first floats 0.4 m above the hopper's middle. The script walks onto the first stone and waits under the gem for ever: nothing tells it to jump there | Run: "the script takes gems, and a taken gem is gone" fails (0 gems); the other 11 pass |
| Twice as fast: `const SPEED: f32 = 4.5;` becomes `9.0` | A jump carries twice as far. The script fell in twice, and still had all five gems and stood at the goal by frame 350 | Run: all 12 checks pass, with 2 splashes: "the hopper is out of the water" only looks at where it is at frame 350 |
| No step: in `character()`, `step: STEP,` becomes `step: 0.0,` | The script's hopper never gets off the near bank: it walks into the water again and again and its feet are never above the bank (20 splashes, no gem, by frame 350) | Run: "the script jumps" and "the script takes gems, and a taken gem is gone" fail; the other 10 pass, "a ledge within a step counts as floor" among them, because that check uses the constant `STEP`, not the hopper's `Character` |
| A camera that swings: delete `.swing(Swing::Fixed)` (keep the `;`) | The camera uses `Swing::Free`: it stays on the side of the hopper it is on and swings round as the hopper walks sideways, instead of always looking the same way across the pond | Run: all 12 checks pass. What you see is from the description of `Swing::Free` in `crates/bevy_ps2/src/camera.rs`, not from a picture |
| Water everywhere: `const DROWNED: f32 = -1.2;` becomes `0.2` | The near bank's top is at height 0, which now counts as water: every frame is a splash and the hopper is put back on the start, so it cannot leave | Not run: the `if feet.y < DROWNED` in `hop` |
| No squash and stretch: delete the line that begins `at.scale = Vec3::new(` | The hopper keeps its shape in a jump | Not run: `hop` is the only place that writes the scale, and no check reads it |
| A camera without easing: `follows.speed = 4.0;` becomes `follows.speed = 0.0;` | The camera is always exactly at its place behind the hopper, and no longer glides after it | Not run: [Distance, easing and what it looks at](../camera.md#distance-easing-and-what-it-looks-at) says what `speed` 0 means |

![The whole pond from behind the near bank: grass in front, four stones in a zigzag, the far bank and its beacon, the hopper a small ball on the far stones](../images/examples/hopper-level-camera.png)
*With the level's own camera left in: the same frame as the first picture of this page,
seen from where the camera stands in `Pond.blend`. It is also the best view of the level
as a whole.*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 192 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Hopper.glb` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 142; `Sound` at line 196; `SoundId` at line 119 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 128 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 211; `Rotate` at line 376; `PropSpawn` at line 211 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Pond.glb` |
| [Your own properties](../blender-properties.md#your-own-properties) | `Properties` at `src/lib.rs` line 211 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 139; `SceneId` at line 76 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Pond.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Pond.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Gem.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Hopper.glb` |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 177; `Swing` at line 179 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 93 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 409; `.collision` at line 225; `.push_out` at line 423 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 206 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 209; `GamepadButton` at line 250 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 222 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 157 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Pond.glb` |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Pond.glb` |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Camera3d` at `src/lib.rs` line 183 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 388 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`Camera3d`](../reference.md#camera3d), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Meshes`](../reference.md#meshes),
  [`PropSpawn`](../reference.md#propspawn), [`Properties`](../reference.md#properties),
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
`Character` and its camera to the engine's `FollowCamera`.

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
