# `scene`

Category: [Examples](README.md) › Small complete games

## What it shows

**Hamlet** is a small place to walk around in: a lawn with a hut, a fence, a windmill
that turns, a pond you cannot walk into, two lanterns that bob, a flag that waves, and
a little figure that walks where the stick points while a camera follows it.

Nothing is won or lost here. The example is the reference for how a game made with
Blender is laid out: one Blender file, one exported file per collection, and about 240
lines of code that load them, put a player on the level's spawn point and walk it
against the level's collision. Every other thing you see (the turning, the bobbing, the
waving, the unseen block round the pond) is set in Blender, not written in the code.

`./x new <name>` starts a new game from this example: it copies the same code with the
names changed (`tools/template`) and this example's `art/` and `assets/` folders
([Your first game](../first-game.md)).

## Picture

![A lawn under a blue sky: a brick hut with a red roof behind a white fence, a windmill, a pond, a flag on the left, and a small figure seen from behind in the middle](../images/examples/scene.png)
*The hamlet 40 frames in: the figure stands on the spawn point and plays its "Idle"
animation.*

![The same view a moment later: the figure in mid-stride, nearer the pond](../images/examples/scene-walking.png)
*D-pad up held for half a second: the figure plays "Walk", and the camera has followed
it towards the pond.*

![The figure stopped at the near edge of the pond, legs still walking](../images/examples/scene-pond-block.png)
*Up held for three seconds. The figure walks on the spot at the pond's edge: the block
that stops it is an object of the level that is never drawn.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc scene --run` |
| In a browser | `./x web scene --run` |
| On a console | `./x ps2 scene --release --run` |
| Its checks | `./x pc scene --test`, `./x web scene --test`, `./x ps2 scene --release --test` |

## Controls

| What | Controller | Keyboard (the PC's window and the web page) |
|---|---|---|
| Walk | left stick, or the d-pad | W A S D, or the arrow keys |

That is all: no jump, no buttons. "Up" walks away from the camera. The keys are the
engine's fixed layout ([Keyboard and mouse](../input.md#keyboard-and-mouse)).

Nothing plays by itself. The checks run once, 40 frames in, on a figure that stands
still; they assume nobody touches the controller. **Read this before you play it:** the
checks end with `t.finish()`, which ends the program, so as it is the example stops
after 40 frames (under a second) wherever it runs. To walk around, take that line's
ending away first: it is the first row of [Ideas to change](#ideas-to-change).

## Its assets

Five files in `examples/scene/assets/`, exported from one Blender file,
`examples/scene/art/Hamlet.blend`.

![The hamlet in Blender's 3D viewport: a lawn with a brick hut, a fence, a windmill, a pond, a flag and a small figure](../images/blender/hamlet-level.png)
*`art/Hamlet.blend` in Blender. Everything of the game is in this one file.*

### One collection, one file

In Blender the objects are sorted into collections, and the first letters of a
collection's name say what it is. Each collection is exported to its own file, into
the folder of its kind ([The layout](../BLENDER.md#the-layout),
[Collection names](../blender/names.md)):

![Blender's Outliner for Hamlet.blend: the collections CH_Walker, COL_Hamlet, LVL_Hamlet, PROP_Lantern and PROP_Flag, each with its objects](../images/blender/hamlet-outliner.png)
*The Outliner of `Hamlet.blend`: five collections, five files.*

| Collection | File in `assets/` | What it is |
|---|---|---|
| `LVL_Hamlet` | `levels/LVL_Hamlet.glb` | What you see: 17 objects, 88 triangles, two small textures (the planks of the hut and the mill, and the fence). `Ground`, `Hut` with the `Fence` as its child, `Mill` with its `Hub` and four `Sail`s, `Pond`, `PondEdge`, a `Camera`, a `Sun`, and four empties: `Start`, `Lantern.Pond`, `Lantern.Hut`, `Flag.Spot` |
| `COL_Hamlet` | `collision/COL_Hamlet.glb` | What stops you, never drawn: `Floor` (24 m square), `Edge` (a rim 3 m high round it) and `Blocks` (the hut and the mill's tower as plain boxes, the fence as a thin wall 1 m high). 40 triangles |
| `PROP_Lantern` | `props/PROP_Lantern.glb` | A lantern of 12 triangles with an animation, "Bob" |
| `PROP_Flag` | `props/PROP_Flag.glb` | A pole, and a cloth bent by an armature of four bones with an animation, "Wave". 60 triangles |
| `CH_Walker` | `characters/CH_Walker.glb` | The figure: a torso with a head, two arms and two legs as its children, 72 triangles, and two animations, "Idle" and "Walk" |

![Only the collision collection in the viewport: a flat floor with a rim, an L-shaped wall and a block, all grey](../images/blender/hamlet-collision.png)
*`COL_Hamlet` alone. The level you collide with is much plainer than the level you see:
the hut is a plain box, the fence a low wall, and the windmill's sails are not
there at all.*

### Properties: behaviour set in Blender

Four objects of the level carry a custom property (Object tab → Custom Properties in
Blender; [how to add one](../blender-properties.md#adding-a-custom-property-in-blender)).
The engine knows these names and turns each into a component when the level is
spawned:

```text
Start          SpawnPoint     = true        the player starts here
Hub            Rotate         = 0.8         turns about its own up axis, 0.8 radians a second
Lantern.Pond   PropSpawn      = "Lantern"   PROP_Lantern appears here
Lantern.Hut    PropSpawn      = "Lantern"   ... and here
Flag.Spot      PropSpawn      = "Flag"      PROP_Flag appears here
PondEdge       ColliderMarker = true        not drawn; its triangles stop the player
```

| Property | Becomes | Taught in |
|---|---|---|
| `SpawnPoint` | The component `SpawnPoint` on the entity | [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) |
| `Rotate` | `Rotate { speed }`, which the engine turns every frame | [The `Rotate` property](../blender-properties.md#the-rotate-property) |
| `PropSpawn` | The named prop, spawned as a child of the empty | [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) |
| `ColliderMarker` | No mesh on the entity; its triangles are added to the level's collision | [The `ColliderMarker` property](../collision.md#the-collidermarker-property) |

The windmill shows why `Rotate` is on the `Hub` and not on the `Mill`: the four sails
are children of the hub in Blender, so they go round with it, and the tower stands
still. The hub lies on its back (turned a quarter about x) so that its own up axis is
the axle.

![The hamlet in the viewport with the names of its empties shown: Lantern.Hut by the hut, Flag.Spot by the fence, Start in front, and Lantern.Pond, selected, at the pond](../images/blender/marker-empty.png)
*The four empties of `LVL_Hamlet`. An empty is a place with a name and nothing to draw:
move it in Blender and the lantern, the flag or the player's start moves in the game.*

### Animations and materials

Animations are the tracks of Blender's Nonlinear Animation editor; a track's name is
the animation's name in the game ([Animation names: the names of NLA
tracks](../animation.md#animation-names-the-names-of-nla-tracks)).

![Blender's Nonlinear Animation editor for the walker: under Arm.L and Arm.R two tracks each, called Walk and Idle](../images/blender/nla-walker.png)
*The walker's arms: every animated part has a track `Walk` and a track `Idle`. The code
asks for them by these names.*

The walker and the lantern are animated by moving whole objects. The flag is different:
its cloth is one mesh whose corners follow four bones
([Bones and skins](../animation/bones.md#bones-and-skins)).

The level also uses each kind of material that carries over: a texture (the hut's
bricks), colours painted on corners (the lawn), a cut-out seen from both sides (the
fence) and a see-through surface (the pond). [Materials](../BLENDER.md#materials) shows
each of them in this very file, with screenshots of the nodes.

### Exporting, and what the build does

Each collection has an exporter of its own (Collection tab → Exporters), set once:

![The Collection tab of Blender's Properties editor for LVL_Hamlet: the Exporters panel with one glTF 2.0 exporter, File Path //../assets/levels/LVL_Hamlet.glb, Format glTF Binary, and Custom Properties, Cameras, Punctual Lights and +Y Up ticked](../images/blender/exporter-hamlet.png)
*The exporter of `LVL_Hamlet`: it writes `../assets/levels/LVL_Hamlet.glb`, with custom
properties, cameras and lights.*

After a change, **File → Export All Collections** writes all five files, and the next
`./x pc scene --run` converts the ones that changed
([Setting up the exporters, step by step](../BLENDER.md#setting-up-the-exporters-step-by-step)).
The build turns each `.glb` into a `.scn` file the console can load, and each texture
into a picture with a palette; it prints one line per file:

```text
report for scene: 21 meshes, 272 triangles; 2 textures, 7 KB of video memory
(880 KB free for textures in 3D); assets 30 KB in 7 files
```

So the code asks for `characters/CH_Walker.scn`, although the file in `assets/` ends in
`.glb` ([The converter: from .glb to .scn](../BLENDER.md#the-converter-from-glb-to-scn)).

## A tour of the source

### How it is put together

One file, `examples/scene/src/lib.rs` (408 lines; the last 165 are the checks).

| Kind | Name | What it holds |
|---|---|---|
| Resource | `Game` | The ids of the two things `setup` loaded: the level and the walker |
| Component | `Player` | On the entity the controller moves: whether it is walking, and where it started |
| Engine components the code spawns | `Character`, `Camera3d`, `FollowCamera`, `Text` | The body that walks, the camera, the line of text |
| Engine components the level brings | `SpawnPoint`, `Rotate`, `PropSpawn`, `ColliderMarker`, `AnimationPlayer`, `Skin`, `Mesh3d`, `Name` | Put on the level's entities by `Scenes::spawn` |

There are no states: the game has one screen.

```text
Startup   setup          load the level and the walker; spawn the level; one line of text
First     checks         (frame 20: note the flag; frame 40: 18 checks, and the program ends)
Update    place_player   once, when a SpawnPoint entity exists: the player and the camera
          start_props    once per new AnimationPlayer: props play, the player idles
          walk           every frame: stick ─► velocity ─► Character::walk ─► Transform
```

The three systems of `Update` are chained: they run in this order.

### The app

From `examples/scene/src/lib.rs`, lines 65-74:

```rust
fn main() {
    println!("scene");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .add_systems(Startup, setup)
        .add_systems(Update, (place_player, start_props, walk).chain())
        .add_systems(First, checks)
        .run();
}
```

`Ps2Plugin` is the engine ([Bevy's App and ECS on the
console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console)). `ClearColor` is the
sky. No light is set: the level's sun sets it.

### `setup`: load, then spawn

From `examples/scene/src/lib.rs`, lines 83-95:

```rust
    let level = scenes.load_level("Hamlet", &mut display, &mut meshes);
    let walker = scenes.load("characters/CH_Walker.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(walker)) = (level, walker) else {
        // A panic's message is shown on the TV: a game started from a disc has no other
        // way to say that one of its files is missing or damaged.
        panic!("could not load the level or the character: {level:?} {walker:?}");
    };
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Game { level, walker });
    commands.spawn((
        Text::new("LEFT STICK: WALK", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -200.0, 0.0),
    ));
```

Two steps that are easy to mix up
([Scenes from Blender](../blender/in-the-game.md#scenes-from-blender)):

- **Loading** reads a file into memory and gives back an id. `load_level("Hamlet")` is
  three things in one call: `LVL_Hamlet`, `COL_Hamlet` because it exists, and the two
  props the level's `PropSpawn` objects name. `load` takes one file by its path. Nothing
  is on screen yet.
- **Spawning** makes entities from a loaded scene: one per object, with its name, its
  place, its parent, its mesh, and the components of its properties. `spawn(level)`
  makes the whole hamlet. The walker is loaded here but spawned later, under the player.

The entities do not exist when `setup` returns: commands are carried out afterwards.
That is why the next step is a system of its own.

### `place_player`: the spawn point, the body, the camera

From `examples/scene/src/lib.rs`, lines 108-147:

```rust
    if !players.is_empty() {
        return;
    }
    let Some(start) = spawn_points.iter().next().map(|at| at.translation()) else {
        return;
    };
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
    let player = commands
        .spawn((
            Player {
                walking: false,
                start,
            },
            // Walls, steps, slopes and gravity are the character's business.
            Character {
                radius: RADIUS,
                waist: WAIST,
                ..Character::default()
            },
            Transform::from_translation(start),
        ))
        .id();
    // The character's objects become the player's children, and the player gets the
    // character's animation player.
    scenes.spawn_under(game.walker, player, &mut commands);
    // The camera: the engine's `FollowCamera` keeps it behind and above the player,
    // looking at it, and swings it round gently when the player walks sideways.
    // (docs/camera.md has the other kinds, and how to keep it out of walls.)
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 80.0,
        },
        FollowCamera::new(player).at(CAMERA_BACK, CAMERA_UP),
        Transform::from_translation(start + Vec3::new(0.0, CAMERA_UP, CAMERA_BACK))
            .looking_at(start + Vec3::Y, Vec3::Y),
    ));
```

The system runs every frame but does its work once: the first two tests make it return
at once when a player exists, or while no entity has a `SpawnPoint` yet. This "wait
until it is there, then do it once" shape is the simple answer to "the level's entities
are not there in `Startup`".

- **The spawn point** is found as any entity with the component `SpawnPoint`: the
  object `Start` got it from its property
  ([Spawn points](../levels/placing.md#spawn-points)). The code never names the object
  and holds no coordinates: move `Start` in Blender and the game follows.
- **The level's camera** is put out of use. `LVL_Hamlet` has a camera object, which
  became an entity with `Camera3d`; the game wants its own camera, so it removes the
  component from the level's.
- **The player** is an entity of the game's own. `Character` is the engine's body for
  something that walks: a ball of `radius` 0.4 m held `waist` 0.6 m above the feet for
  walls, and the feet themselves for floors, steps and gravity
  ([The character controller](../characters.md#the-character-controller)).
- **`spawn_under`** hangs the walker's six objects under the player and gives the
  player the walker's `AnimationPlayer`
  ([A character on an entity of your own](../blender/in-the-game.md#a-character-on-an-entity-of-your-own)).
- **The camera** gets a `FollowCamera` aimed at the player, 7 m behind and 3.5 m up;
  the engine moves it from then on
  ([A camera that follows](../camera.md#a-camera-that-follows)). The `Transform` only
  says where it is in the first frame.

### `start_props`: who plays which animation

From `examples/scene/src/lib.rs`, lines 154-167:

```rust
fn start_props(
    scenes: Res<Scenes>,
    mut fresh: Query<(&mut AnimationPlayer, Has<PropSpawn>, Has<Player>), Added<AnimationPlayer>>,
) {
    for (mut player, is_prop, is_player) in &mut fresh {
        let scene = player.scene();
        if is_prop && scenes.animations(scene).next().is_some() {
            player.play(0);
        }
        if is_player && let Some(idle) = scenes.animation(scene, "Idle") {
            player.play(idle);
        }
    }
}
```

An `AnimationPlayer` is put on the root of every spawned scene and plays nothing until
it is told to ([Animations from Blender](../animation.md#animations-from-blender)).
`Added<AnimationPlayer>` makes the query see each one once, in the frame after it
appeared. A prop that has any animation plays its first one (number 0): that starts the
lanterns' "Bob" and the flag's "Wave" with one line that knows neither name. The player
is asked for "Idle" by name, because it has two.

### `walk`: from the stick to a step

From `examples/scene/src/lib.rs`, lines 189-212:

```rust
    let mut stick = Vec2::ZERO;
    if let Some(gamepad) = gamepads.iter().next() {
        stick = Vec2::new(
            gamepad.get(GamepadAxis::LeftStickX).unwrap_or(0.0),
            gamepad.get(GamepadAxis::LeftStickY).unwrap_or(0.0),
        );
        let held = |button| gamepad.pressed(button) as i32 as f32;
        stick.x += held(GamepadButton::DPadRight) - held(GamepadButton::DPadLeft);
        stick.y += held(GamepadButton::DPadUp) - held(GamepadButton::DPadDown);
    }
    // A worn stick never rests exactly at zero: ignore small values.
    let moving = stick.length_squared() >= 0.04;
    if moving != player.walking {
        player.walking = moving;
        let clip = if moving { "Walk" } else { "Idle" };
        if let Some(clip) = scenes.animation(animation.scene(), clip) {
            animation.play(clip);
        }
    }
    let stick = if moving {
        stick.clamp_length_max(1.0)
    } else {
        Vec2::ZERO
    };
```

The stick and the d-pad are added into one two-dimensional value
([The controller](../input.md#the-controller)). Under a length of 0.2 (`0.04` is 0.2
squared) it counts as nothing. The animation is changed only in the frame in which
"moving" changes: `play` starts an animation from its beginning, so calling it every
frame would freeze the figure on the first pose. `clamp_length_max(1.0)` keeps a
diagonal (stick and d-pad together, or two keys) from being faster than straight.

From `examples/scene/src/lib.rs`, lines 213-241:

```rust
    // "Up" on the stick is away from the camera, along the ground.
    let away = (at.translation - camera.translation)
        .with_y(0.0)
        .normalize_or_zero();
    let right = Vec3::new(-away.z, 0.0, away.x);
    let velocity = (away * stick.y + right * stick.x) * SPEED;
    if let Some(collision) = scenes.collision(game.level) {
        // Walls push a ball at waist height back out, the floor carries the feet, a
        // small step is climbed, and off a ledge the player falls.
        at.translation = character.walk(
            collision,
            at.translation,
            velocity,
            false,
            time.delta_secs(),
        );
        // Past the edge of the level there is no floor: a fall ends where the walk began.
        if at.translation.y < -10.0 {
            at.translation = player.start;
            character.rising = 0.0;
        }
    }
    if moving {
        // Turn towards the way it walks (the character faces −z).
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize_or_zero());
        at.rotation = at
            .rotation
            .slerp(facing, (TURN * time.delta_secs()).min(1.0));
    }
```

- **Which way is "up"?** Away from the camera, flattened onto the ground. So the stick
  always means what the player sees, wherever the camera has swung to
  ([Walking away from the camera](../camera.md#walking-away-from-the-camera)).
- **`scenes.collision(game.level)`** is the level's collision: the 40 triangles of
  `COL_Hamlet` and the 10 of `PondEdge`
  ([Level collision from Blender](../collision.md#level-collision-from-blender)).
- **`character.walk(collision, from, velocity, jump, seconds)`** is the whole of
  movement: it returns where the feet are after this frame, with walls pushed out of,
  the floor followed and gravity applied. `false` is "no jump". The game writes the
  result into the `Transform`; the walker's parts are children and come along.
- **The fall** is a safety net: ten metres under the floor, the player is put back on
  the start. In this level the rim round the floor keeps the player in, so it never
  happens; it is there for the level you make next.
- **Turning** is separate from moving: each frame the figure turns part of the way
  towards its velocity (`slerp`), 10 times the frame's seconds of it, so it comes round
  in about a tenth of a second and does not snap.

### The checks

`checks` runs first in each frame. At frame 20 it notes the flag's bounding box; at
frame 40 it judges and ends. Most checks ask the world a question the way a game would.
The collision ones are a small lesson in the two calls underneath `Character`:

From `examples/scene/src/lib.rs`, lines 329-349:

```rust
    if let Some(collision) = collision {
        t.check(
            "the ground is under the player",
            collision.ground(Vec3::new(0.0, 0.6, 8.0), 0.0) == Some(0.0),
        );
        let into_hut = collision.push_out(Vec3::new(-4.0, 0.6, 0.8), 0.4);
        t.check(
            "the hut's wall pushes back",
            (into_hut.z - 1.0).abs() < 0.01,
        );
        let into_pond = collision.push_out(Vec3::new(0.5, 0.3, 5.7), 0.4);
        t.check(
            "the pond's block pushes back",
            (into_pond.z - 5.9).abs() < 0.01,
        );
        let free = Vec3::new(8.0, 0.6, 8.0);
        t.check(
            "open lawn does not push",
            collision.push_out(free, 0.4) == free,
        );
    }
```

`ground(point, step)` answers how high the floor is under a point; `push_out(centre,
radius)` answers where a ball must be so that it is in no wall. A ball of 0.4 m put
0.2 m inside the hut's front wall (which is at z = 0.6) comes back to z = 1.0.

The last two checks look at the picture itself:

From `examples/scene/src/lib.rs`, lines 390-405:

```rust
    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let at = |x: i32, y: i32| {
        let p = snap.pixel((320 + x) as u32, (half_h - y) as u32);
        [p & 0xFF, p >> 8 & 0xFF, p >> 16 & 0xFF]
    };
    let near = |p: [u32; 3], want: [u32; 3], slack: u32| {
        p.iter().zip(want).all(|(&a, b)| a.abs_diff(b) <= slack)
    };
    let sky = [SKY.0 as u32, SKY.1 as u32, SKY.2 as u32];
    t.check("sky above the scene", near(at(-250, 200), sky, 0));
    let lawn = at(-200, -150);
    t.check(
        "the lawn is green",
        lawn[1] > lawn[0] + 30 && lawn[1] > lawn[2] + 30,
    );
```

`Snapshot::take` copies the finished picture so that single pixels can be read
([Testing a game](../testing.md)). Positions are counted from the middle of the screen
because a PAL picture is 512 lines tall and an NTSC one 448.

## What it checks

18 checks (`./x pc scene --test`); the program prints each with `ok` or `FAIL`:

- the level has its 17 objects
- the player starts on the spawn point
- the windmill's Rotate property turns it
- a lantern appears at each PropSpawn
- the props' animation plays
- a ColliderMarker object is not drawn
- the level's collision came with it
- the ground is under the player
- the hut's wall pushes back
- the pond's block pushes back
- open lawn does not push
- the flag's cloth hangs on four bones
- the bones bend the cloth
- the cloth keeps moving
- the character's parts follow the player
- the character has Idle and Walk, and idles
- sky above the scene
- the lawn is green

They run once, 40 frames in, and then the program ends.

What they prove, by group:

| Checks | What they prove | What they do not |
|---|---|---|
| the level has its 17 objects | The file that was loaded is the one in `assets/` | It is a count: rename an object and it still passes; add one in Blender and it fails though nothing is wrong |
| the player starts on the spawn point | The player's `Transform` is within a centimetre of (0, 0, 8): the `SpawnPoint` component arrived, and standing on the floor for 40 frames did not move the player | The place is written in the check, so moving `Start` in Blender fails it |
| the windmill's Rotate property turns it | Exactly one entity has `Rotate`, and the hub has turned between 0.3 and 1.2 radians from its rest (0.8 radians a second for 0.8 seconds is 0.64) | |
| a lantern appears at each PropSpawn | Three entities have `PropSpawn`, and two entities called `Lantern` stand over the two lantern empties | The third `PropSpawn` is the flag's; this check does not look for the flag (the three flag checks do) |
| the props' animation plays | The pond's lantern is above 1.3 m; its empty is at 1.2, so "Bob" has moved it | Only that one lantern is looked at |
| a ColliderMarker object is not drawn; the level's collision came with it | One entity has `ColliderMarker` and no mesh; the collision has 50 triangles: the 40 of `COL_Hamlet` plus the 10 of `PondEdge` | |
| the ground is under the player; the hut's wall pushes back; the pond's block pushes back; open lawn does not push | The collision answers rightly at four places: a floor, a wall from the `COL_` file, the wall from the `ColliderMarker` object, and nothing | They ask the collision directly; that the *player* is stopped is not checked (nobody walks in a test) |
| the flag's cloth hangs on four bones; the bones bend the cloth; the cloth keeps moving | One `Skin` with four bones; the cloth's box is more than 0.1 m deep (flat at rest); and the box differs between frames 20 and 40 | |
| the character's parts follow the player | The entity called `Head` is over the player's place, above 1.3 m: children follow their parent | |
| the character has Idle and Walk, and idles | The walker's file has exactly these two animations, and the player has been playing "Idle" for more than 0.2 seconds | "Walk" is never played in a test |
| sky above the scene; the lawn is green | One pixel near the top left is exactly the sky's colour; one near the bottom left is clearly green | Two pixels: they show that a picture with a level in it was drawn, not that it is right. The line `framebuffer crc32 = …` printed beside them is the whole picture as one number, to compare by eye between runs |

## Ideas to change

Each row is one small edit to `examples/scene/src/lib.rs` unless it says Blender. "Run"
means the change was made in a copy of the example and `./x pc scene --test` was run on
it; all 18 checks pass before any change. Put the file back with
`git checkout examples/scene`. Six more changes to this example (never spawn the
level, lift its root, keep its camera, and others) are tried in
[Blender scenes in the game](../blender/in-the-game.md#try-changing).

| Change | What happens | How it was verified |
|---|---|---|
| Keep playing after the checks: the last line of `checks`, `t.finish();`, becomes `t.report();` | The program no longer ends at frame 40: you can walk about for as long as you like. `report` prints the same result and returns | Run: all 18 checks still pass, and the program ran on to frame 170 with d-pad up held (the third picture at the top of this page was taken so) |
| Do not start the animations: `(place_player, start_props, walk)` becomes `(place_player, walk)` | The lanterns hang still, the flag hangs flat on its pole, and the figure stands in the pose it has in the file until you first move the stick (then `walk` plays "Walk") | Run: 14 passed, 4 failed: "the props' animation plays", "the bones bend the cloth", "the cloth keeps moving", "the character has Idle and Walk, and idles" |
| A camera further off: `const CAMERA_BACK: f32 = 7.0;` becomes `14.0` and `const CAMERA_UP: f32 = 3.5;` becomes `8.0` | You look down on the whole lawn, with sky beyond its near edge (picture below) | Run, together with the next two rows: 17 passed, 1 failed. "the lawn is green" fails: the pixel it reads, near the bottom left, is now sky. A check on a pixel is a check on the camera too |
| Run instead of walk: `const SPEED: f32 = 4.0;` becomes `12.0` | The figure crosses the lawn three times as fast; its "Walk" animation plays at the same pace as before, so the feet slide | Run in the same trial as the row above: no check but the pixel's failed. Nobody walks in a test, so no check can see the speed |
| A fatter player: `const RADIUS: f32 = 0.4;` becomes `1.2` | The figure looks the same but stops 1.2 m from every wall instead of 0.4 | Run in the same trial: no check sees it. The checks that push a ball out of walls use their own 0.4, not `RADIUS` |
| Check sooner: `const CHECK_FRAME: u32 = 40;` becomes `20` | The checks run after 20 frames, with the flag noted at frame 10 | Run: all 18 checks still pass. The windmill's is then near its limit: 0.8 radians a second for 0.4 seconds is 0.32, and it asks for more than 0.3 |
| In Blender: `Rotate` on `Hub` from 0.8 to 3.0, and export | The windmill turns nearly four times as fast | Not run. `checks` decides: after 0.8 seconds the hub has turned 2.4 radians, and "the windmill's Rotate property turns it" asks for less than 1.2, so that check fails |
| In Blender: move the empty `Start`, and export | The player and the camera begin there: `place_player` reads the place from the entity with `SpawnPoint` | Not run. `checks` decides: "the player starts on the spawn point" fails, because it has (0, 0, 8) written in it |
| In Blender: delete the `ColliderMarker` property of `PondEdge`, and export | The block round the pond is drawn (it is an ordinary mesh again) and no longer stops you | Not run. `Scenes::load_level` adds only `ColliderMarker` objects to the collision, so three checks fail: "a ColliderMarker object is not drawn", "the level's collision came with it" (40 triangles, not 50) and "the pond's block pushes back" |

![The whole lawn seen from high up and far back, with the hut, the mill and the pond small in its middle](../images/examples/scene-camera-far.png)
*`CAMERA_BACK` 14 and `CAMERA_UP` 8: the bottom of the picture is sky now, which is what
fails "the lawn is green".*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 93 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 156; `.animation` at line 163 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 163 |
| [Bones and skins](../animation/bones.md#bones-and-skins) | `Skin` at `src/lib.rs` line 255 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Walker.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 68 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Rotate` at `src/lib.rs` line 253; `ColliderMarker` at line 254; `PropSpawn` at line 156 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 78; `SceneId` at line 53 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Hamlet.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Hamlet.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Flag.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 144 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 124 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.collision` at `src/lib.rs` line 219; `.push_out` at line 334 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb`; `ColliderMarker` at `src/lib.rs` line 254 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 246 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 175; `GamepadButton` at line 196 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 105 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [Setup and teardown of one object](../lifecycle/objects.md) | `Added` at `src/lib.rs` line 156 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 250; `Camera3d` at line 106 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 266 |
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor),
  [`ColliderMarker`](../reference.md#collidermarker), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`PropSpawn`](../reference.md#propspawn),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Skin`](../reference.md#skin), [`SpawnPoint`](../reference.md#spawnpoint),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 5 files in `examples/scene/assets/`, exported from `art/Hamlet.blend` ([From
  Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2: 3.3 ms of work a frame there
([Performance](../performance.md)). Not run there again since its player moved to the
engine's `Character`.

## Files

`examples/scene/src/lib.rs` is all the code; `assets/` holds the level, its collision,
the character and two props; `art/Hamlet.blend` is their source. `tools/template/` is
the copy of this code that `./x new` starts a game from.

## See also

- [Your first game](../first-game.md) builds a game on top of this example, step by
  step.
- [From Blender to the PS2](../BLENDER.md): the Blender side from the start, with this
  file as its example.
- [Blender scenes in the game](../blender/in-the-game.md): loading and spawning, with
  six more changes to this example tried.
- [Properties in Blender, components in the game](../blender-properties.md).
- [A character that walks and jumps](../characters.md) and [Cameras](../camera.md).
- [`gleamway`](gleamway.md) uses this level in a whole game; [`rally`](rally.md) has
  the same layout on wheels.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
