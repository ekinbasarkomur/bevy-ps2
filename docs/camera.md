# Cameras

A camera is the place the picture is drawn from. In this engine a camera is an entity
with a [`Camera3d`](reference.md#camera3d) (how wide it sees, and the nearest and
farthest distance it draws: the [near and far planes](glossary.md)) and a `Transform`
(where it is and which way it looks). A game that adds nothing else keeps exactly that:
a picture drawn from wherever the `Transform` puts the camera.

Most games want more: a camera that walks behind the player and does not look through
walls, one that watches a room from a corner, a shake when something lands, a name that
floats over a character's head. Each of these is one component (a piece of data you put
on the camera's entity). You write no system for it: the engine moves the camera for you
once a frame, after your own `Update` systems have moved the player.

![A yellow character with a pink hat seen from behind and above; a line of help on top](images/examples/cameras.png)
*`examples/cameras`: the follow camera behind the character. "HERO" and the small
marker on the hat are 2D, put there with `world_to_screen`.*

Everything on this page is in one example, `examples/cameras`, which is the place to
copy from:

```sh
./x pc cameras --run     # or: ./x web cameras --run, ./x ps2 cameras --release --run
```

`examples/cameras` passes its 20 checks on a PC and in a browser. On a console 17 passed; the
causes of the other three are fixed (a stick that does not rest at zero, and an angle the
checks measured badly) and **have not been run there again yet**. `examples/walker`, with its
own use of the follow camera, passed there (15 checks). Nothing here has been timed there.

## In this chapter

| Want | Add to the camera's entity | Part |
|---|---|---|
| A camera behind the player, out of the walls | [`FollowCamera`](reference.md#followcamera) | [A camera that follows](#a-camera-that-follows) |
| A camera set up in Blender | the [`FollowCamera` property](#the-followcamera-cameradistance-and-cameraheight-properties) on the camera object | the same |
| A thing or a 2D camera that follows on a spring | [`SpringFollow`](reference.md#springfollow), [`Follow2d`](reference.md#follow2d) | [Following, by property](sight/following.md) |
| A camera in a corner that watches; one that slides along a line | [`FixedCamera`](reference.md#fixedcamera), [`RailCamera`](reference.md#railcamera) | [Fixed cameras and cameras on a rail](camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail) |
| Looking around through the character's eyes | [`FirstPerson`](reference.md#firstperson) | [A first-person camera](camera/more-cameras.md#a-first-person-camera) |
| A shake | [`CameraShake`](reference.md#camerashake) | [Camera shake](camera/more-cameras.md#camera-shake) |
| Several cameras, and a glide from one to another | [`CameraPriority`](reference.md#camerapriority), [`CameraBlend`](reference.md#camerablend) | [Several cameras and glides between them](camera/more-cameras.md#several-cameras-and-glides-between-them) |
| A marker over a character, picking with a pointer | nothing: the [`View`](reference.md#view) resource is always there | [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) |

Then [the `cameras` example](camera/more-cameras.md#the-cameras-example) is walked through from its first
line to its last check, and the chapter ends with
[when in the frame cameras move](#when-in-the-frame-cameras-move-and-what-it-all-costs)
and with [what is not built](#split-screen-not-yet).

Each part is independent. A game that never makes a `RailCamera` has no code for one in
its program, and a game with none of these does no work for them.

## A camera that follows

A third-person camera: behind and above its target, looking at it, easing after it as it
moves. This is the camera of most games with a character on foot or a car. The right
stick can swing and tilt it, it can aim over the shoulder, and when it knows the level
it comes forward rather than look through a wall.

### The smallest follow camera

Put a [`FollowCamera`](reference.md#followcamera) on the camera's entity and tell it
whom to follow. That is all `examples/scene` does:

From `examples/scene/src/lib.rs`, lines 138-147:

```rust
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

Line by line:

- `Camera3d { .. }` is the lens: a field of view of 60 degrees from top to bottom,
  nothing nearer than half a metre or farther than 80 metres is drawn.
- `FollowCamera::new(player)` names the entity to follow. `player` is the `Entity` that
  `commands.spawn(..).id()` gave back a few lines earlier. `.at(CAMERA_BACK, CAMERA_UP)`
  is the distance along the ground and the height above the target's origin (for a
  character, its feet): 7 and 3.5 metres here, which are also what you get without
  `.at`.
- The `Transform` is where the camera **starts**. From then on the engine moves it:
  each frame, after `Update`, the camera goes part of the way to where it wants to be
  and turns to look at a point one metre above the target's origin. Starting it where
  it wants to be means it starts at rest.

There is no system to write and nothing to register. The first `FollowCamera` that is
spawned adds the job that moves them all.

**Where the camera is** is its `Transform` and nothing else. To put it somewhere at once
(a new level, a respawn), set the `Transform`; it carries on from there.
`examples/motor` does that when its script starts again (`start_script` in
`examples/motor/src/lib.rs`).

### Distance, easing and what it looks at

The fields of a `FollowCamera` are public; set the ones that have no builder after
`new`. `examples/hopper` makes its camera a little slower:

From `examples/hopper/src/lib.rs`, lines 235-238:

```rust
    let mut follows = FollowCamera::new(player)
        .at(CAMERA.z, CAMERA.y)
        .swing(Swing::Fixed);
    follows.speed = 4.0;
```

`speed` is the share of the gap the camera closes each second, taken a frame at a time:
with 5.0 (the default) and a 50 Hz picture it moves a tenth of the way every frame. It
is not exactly as quick at 60 Hz as at 50 (a tenth 50 times a second, a twelfth 60
times), but nobody can see the difference. With 0.0 there is no easing: the camera is
always exactly where it wants to be.

`look_height` (1 m) is how far above the target's origin the camera looks: raise it to
look at the head, not the chest. `look_ahead` (0) moves that point in front of the
target, the way the target faces, so that more of the road ahead is in view.

### Which side it stands on

`swing` says on which side of the target the camera stands:

| `swing` | The camera | For |
|---|---|---|
| `Swing::Free` (the default) | stays on the side of the player it is already on; walk sideways and it swings round gently | characters on foot |
| `Swing::Behind` | stays behind the player's back (the player faces its own −z), turning as it turns | cars, planes, anything that goes where it points |
| `Swing::Fixed` | always on the same side, `yaw` says which (0: the +z side, looking along −z) | platform games seen from one side |

`yaw` is an angle in radians about the upright axis. With `Swing::Behind` it is an angle
away from straight behind.

### The right stick, and keeping out of walls

`examples/cameras` gives its follow camera a controller and the level:

From `examples/cameras/src/lib.rs`, lines 234-255:

```rust
    // 1. The follow camera. It is spawned first, so it is the one in use until
    //    another is given a higher `CameraPriority`.
    let follows = FollowCamera::new(player)
        .at(BACK, UP)
        .swing(Swing::Fixed)
        .stick(Port::ONE)
        .walls(level);
    let lens = Camera3d {
        fov_degrees: 60.0,
        near: 0.3,
        far: 70.0,
    };
    let glide = CameraBlend::new(1.0);
    let follow = commands
        .spawn((
            lens,
            follows,
            glide,
            CameraShake::default(),
            Transform::from_translation(START + Vec3::new(0.0, UP, BACK)),
        ))
        .id();
```

- `.stick(Port::ONE)`: the right stick of the controller in port 1 swings the camera
  round the player. Pushing the stick right turns the view right (so the camera goes
  round to the left), at `turn_speed` radians a second (2.5 unless you change it). With
  `Swing::Fixed` and `Swing::Behind` the stick changes `yaw`, and you can change `yaw`
  yourself from anything else (the shoulder buttons, an [action](input.md)).
- `.walls(level)`: the camera is given the level's collision (the triangles a character
  bumps into) and does not look through it. When something is between the point it
  looks at and the camera, the camera comes forward to just this side of it, and eases
  back out (at `speed`) when the way is clear. `margin` (0.3 m) is how far in front of
  the wall it stops, and the nearest it comes to the player.
- `glide` and `CameraShake::default()` belong to later parts of this chapter.

`level` is a [`SceneId`](reference.md#sceneid): the number of a loaded level. A level
from Blender has one from the moment it is loaded
([Scenes from Blender](blender/in-the-game.md#scenes-from-blender)). The level of `examples/cameras`
is made in code, so it hands its triangles to the engine and gets a `SceneId` back:

From `examples/cameras/src/lib.rs`, lines 202-214:

```rust
    // The level: every box is a mesh to see and twelve triangles to bump into. Handing
    // the triangles to `Scenes` gives them a `SceneId`, as a level from Blender has.
    let mut triangles = Vec::new();
    for (low, high, color) in BLOCKS {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let level = scenes.add_collision(Collision::from_triangles(triangles));
    commands.insert_resource(Level(level));
```

When a door opens, build the collision again without the door and put it in the old
one's place; the camera sees the change at once, because it asks for the collision by
its `SceneId` every frame. `examples/gleamway` does this for its gate:

From `examples/gleamway/src/world.rs`, lines 751-754:

```rust
    if let Some(works) = run.works {
        // The same triangles without the gate, in the old collision's place.
        scenes.set_collision(works, self::works(false));
    }
```

Here is the wall test at work. The character has walked behind the wall; on the left the
camera has come forward to the character's side of it, on the right the same frame
without `.walls(level)`:

![The character seen from close behind, the wall behind the camera](images/camera/behind-wall.png)
*`cameras` as it is, frame 250: the camera has come forward to this side of the wall.*

![The brown wall fills the picture; only the name and the marker show where the character is](images/camera/no-walls.png)
*The same frame with `.walls(level)` taken out: the camera stays 6.5 m back and the
wall fills the picture. The name and the marker are 2D, so they still show where the
character is.*

Three things to know about the wall test:

- Coming forward is a cut, not a glide: the picture jumps to the near side of the wall,
  which is what keeps the wall from ever being drawn across the player.
- The camera minds the level only, not [`Collider`](reference.md#collider)s (crates,
  doors that are entities).
- The test is one [`Collision::segment`](collision.md#rays) a frame: a line from the
  point the camera looks at to the camera.

### Walking away from the camera

With a camera behind the player, "up" on the left stick should mean "away from the
camera". The usual way is to take the direction from the camera to the player, flatten
it on the ground, and build "right" from it:

From `examples/scene/src/lib.rs`, lines 213-218:

```rust
    // "Up" on the stick is away from the camera, along the ground.
    let away = (at.translation - camera.translation)
        .with_y(0.0)
        .normalize_or_zero();
    let right = Vec3::new(-away.z, 0.0, away.x);
    let velocity = (away * stick.y + right * stick.x) * SPEED;
```

`camera` is the follow camera's `Transform` (a `Query<&Transform, With<FollowCamera>>`)
and `at` the player's. This system runs in `Update`, so it sees the camera where it was
drawn last frame, which is exactly what "away from the camera" should mean to the person
holding the controller.

A camera on a fixed side knows its direction without looking at where it is.
`examples/gleamway` reads it from `yaw`, and swings the camera with the shoulder buttons
by changing `yaw` itself:

From `examples/gleamway/src/world.rs`, lines 633-650:

```rust
    // L1 and R1 (or the right stick) swing the camera round: to the right turns the
    // view right, so the camera goes round to the left.
    let swing = player.value(SWING);
    if swing != 0.0 && listening {
        follow.yaw -= swing * follow.turn_speed * seconds;
    }
    // "Up" on the stick is away from the camera. The camera stands on the side `yaw`
    // says (`Swing::Fixed`), so that is known without looking at where it is now.
    let (away, right) = if follow.yaw == 0.0 {
        (Vec3::NEG_Z, Vec3::X)
    } else {
        let (sin, cos) = (
            ps2_rt::float::sin(follow.yaw),
            ps2_rt::float::cos(follow.yaw),
        );
        (Vec3::new(-sin, 0.0, -cos), Vec3::new(cos, 0.0, -sin))
    };
    let velocity = (away * stick.y + right * stick.x) * SPEED;
```

A game that moves its character with a `MoveIntent`
([Characters moved by intent](characters/intent.md#characters-moved-by-intent)) writes none of
this: it names the camera once, and the engine reads the stick relative to it.

From `examples/motor/src/lib.rs`, lines 334-350:

```rust
    let mut follow = FollowCamera::new(player)
        .at(6.0, 3.0)
        .stick(Port::ONE)
        .walls(level);
    follow.look_height = 0.9;
    // ...
    commands.entity(player).insert(MoveRelativeTo(camera));
```

### Tilting, aiming over the shoulder, a ball and a spring

`examples/walker` turns on everything else a follow camera can do:

From `examples/walker/src/lib.rs`, lines 286-307:

```rust
    // The camera: the right stick of controller 1 turns and tilts it, L2 brings it over
    // the shoulder (see `aim`), a ball keeps it out of walls, a spring eases it.
    let mut follow = FollowCamera::new(player)
        .at(6.0, 3.0)
        .stick(Port::ONE)
        .tilt(1.5)
        .aim_place(1.8, 0.5)
        .walls(level)
        .ball(CAMERA_RADIUS)
        .spring();
    follow.look_height = HEAD;
    follow.speed = 8.0;
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: CAMERA_RADIUS,
            far: 60.0,
        },
        follow,
        // Where it wants to be, so it starts at rest.
        Transform::from_translation(START + Vec3::new(0.0, 3.0, 6.0)),
    ));
```

**`.tilt(1.5)`: tilting with the stick.** The right stick's up and down tilt the camera
too, at 1.5 radians a second at full stick. Pushed up, the view looks up (so the camera
goes down), within `pitch_limits` (radians above the point it looks at; −0.35 to 1.2
unless changed). `pitch` is how far it is tilted from where `height` puts it; set it
yourself to tilt it from the game.

**`.aim_place(1.8, 0.5)`: aiming over the shoulder.** The camera has a second place,
for aiming: 1.8 m from the point it looks at, and that point half a metre to the right
of the target, so that the player stands to the left of the middle of the picture. The
game says when: it sets `aim` to 1 while the aim button is held and to 0 when it is let
go, and the camera eases there and back by itself (`aiming` says how far it is,
`aim_speed` how quickly it goes).

From `examples/walker/src/lib.rs`, lines 404-412:

```rust
/// L2 held: the camera goes to its place over the shoulder (it eases there itself).
fn aim(intent: Res<Intent>, mut cameras: Query<&mut FollowCamera>) {
    for mut camera in &mut cameras {
        let wanted = if intent.aim { 1.0 } else { 0.0 };
        if camera.aim != wanted {
            camera.aim = wanted;
        }
    }
}
```

A `Swing::Free` camera keeps its side in `yaw` while it aims (its place no longer says
which side it is on), and takes it from its place again when it is back.
[Aim assist](aim/assist.md#aim-assist) builds on this.

**`.ball(CAMERA_RADIUS)`: a ball rather than a line.** In a room's corner a line from
the head to the camera can pass while the camera itself is an inch from both walls, and
the picture's near edge then cuts into them: their inside shows. With a radius the
camera sweeps a ball that size instead
([`Collision::sweep_ball`](collision/sweeps.md#sweeps-things-that-move)), from the head to the
shoulder point when it aims and from there to the camera, and stops a hair short of the
first touch. The lens's `near` distance, or a little more, is the right radius: `walker`
uses the same constant for both. `margin` is not used then: the ball is the margin, and
the camera may come right up to the head. When it does (a wall right behind the player),
hide the player rather than show its inside:

From `examples/walker/src/lib.rs`, lines 414-430:

```rust
/// A wall right behind the character brings the camera into its head: then it is not
/// drawn, rather than seen from the inside.
fn hide(
    mut commands: Commands,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    players: Query<(Entity, &Transform, Has<Hidden>), With<Player>>,
) {
    let (Ok(eye), Ok((player, at, hidden))) = (cameras.single(), players.single()) else {
        return;
    };
    let near = eye.translation.distance(at.translation + Vec3::Y * HEAD) < TOO_NEAR;
    if near && !hidden {
        commands.entity(player).insert(Hidden);
    } else if !near && hidden {
        commands.entity(player).remove::<Hidden>();
    }
}
```

[`Hidden`](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) leaves the entity's meshes and
all those under it out of the picture; its shadow stays.

**`.spring()`: a spring.** The camera is eased with a critically damped spring instead
of closing a share of the gap each frame: it starts and stops gently, and never goes
past where it wants to be. `speed` is then how stiff the spring is (8 settles in about
half a second). The spring's speed is kept in `velocity`. Because the camera lags where
it is going, work out "forwards" for walking from the camera's `yaw` or from the way it
looks, not from where it is: a direction taken from the eased place bends a straight
push into a curve (the first game found this walking straight at a wall). `walker` uses
the way the camera looks (`eye.rotation * Vec3::NEG_Z` in its `walk`);
[`MoveRelativeTo(camera)`](characters/intent.md#characters-moved-by-intent) beside a
`MoveIntent` does it for you.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `distance`, `height` | 7, 3.5 | Metres behind and above; `.at(distance, height)` |
| `look_height`, `look_ahead` | 1, 0 | The point it looks at: above the target's origin, and in front of it |
| `speed` | 5 | The share of the gap it closes each second; 0 is no easing |
| `swing` | `Swing::Free` | Which side it stands on: `Free`, `Behind` (cars), `Fixed`; `.swing(swing)` |
| `yaw` | 0 | The side, in radians, for `Fixed`; away from straight behind for `Behind` |
| `stick` | `None` | The controller whose right stick swings it; `.stick(Port::ONE)` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `tilt_speed` | 0 | `.tilt(speed)`: the stick tilts it too |
| `pitch`, `pitch_limits` | 0, (−0.35, 1.2) | How far it is tilted; the lowest and highest it may be, radians above the point it looks at |
| `walls` | `None` | `.walls(level)`: the level whose collision it stays out of |
| `margin` | 0.3 | Metres it stops in front of a wall (not used with a ball) |
| `radius` | 0 | `.ball(radius)`: sweep a ball rather than a line against walls |
| `aim`, `aiming`, `aim_speed` | 0, 0, 10 | Aiming: what the game wants, how far it is, how quickly it goes |
| `aim_distance`, `shoulder` | 2, 0.5 | The aiming place; `.aim_place(distance, shoulder)` |
| `spring`, `velocity` | `false`, 0 | `.spring()`: ease with a critically damped spring; its speed |

A game that wants to drive a follow camera by hand calls `step` (or `look`, with the
whole right stick) itself: one frame of exactly what the engine's job does.

### Try changing

All in `examples/cameras/src/lib.rs` unless the row says otherwise; run
`./x pc cameras --test` for the checks and `./x pc cameras --run` to look.

| Change | What you see | What the checks report |
|---|---|---|
| Take `.walls(level)` out of the follow camera | Behind the wall the camera stays 6.5 m back and the wall fills the picture (the pair of pictures above) | 4 fail: "the camera came forward to this side of the wall", "nothing was ever between the camera and the character", "a marker put on the hat is on the hat on screen", "a pick ray finds a known spot of the ground"; 16 pass |
| `.swing(Swing::Fixed)` to `.swing(Swing::Free)` | The camera no longer keeps to the +z side: it stays on whichever side it is on and trails the character round the end of the wall (`FollowCamera::look`). The stick still swings it, but not through `yaw` | 4 fail: "the camera came forward to this side of the wall", "a marker put on the hat is on the hat on screen", "a pick ray finds a known spot of the ground", "the right stick swings the follow camera round the character"; 16 pass |
| Add the line `let follows = FollowCamera { speed: 0.0, ..follows };` after the builder | No easing: the camera is locked to the character and starts and stops with it | All 20 checks still pass |
| Take `.stick(Port::ONE)` out of the follow camera | The right stick no longer swings it; the first-person camera still turns | "the right stick swings the follow camera round the character" fails; 19 pass |
| Add `let follows = FollowCamera { turn_speed: -2.5, ..follows };` | The stick swings the camera the other way: `swung = -stick.x * self.turn_speed * seconds` in `FollowCamera::look` | "the right stick swings the follow camera round the character" fails: it expects `yaw` below −1, and `yaw` now grows; 19 pass |

Every row was run.

### Common mistakes

- **The camera looks through a wall.** It was not given the level: add `.walls(level)`.
  For a level made in code, hand the triangles to `Scenes::add_collision` first.
- **The camera still looks through a crate or a door.** The wall test sees the level's
  collision only, not `Collider`s. Put the door's triangles in a collision of their own
  with `add_collision`, as `gleamway` does for its gate, or accept it.
- **The inside of a wall shows in a corner.** A line slips past where a camera does not
  fit: use `.ball(radius)` with the lens's `near` as the radius.
- **The inside of the player shows with its back to a wall.** With a ball the camera
  may come right up to the head: hide the player when it is that near (`hide` above).
- **A straight push on the stick walks a curve.** "Forwards" was taken from where a
  lagging camera is. Take it from `yaw`, from the way the camera looks, or use
  `MoveRelativeTo`.
- **The camera flies in from the origin at the start.** No `Transform` was given, so it
  started at (0, 0, 0). Start it where it wants to be.
- **The stick does nothing.** `.stick(port)` was left out, or the controller is in the
  other port; a `Swing::Fixed` camera never turns by itself.
- **The camera trails one frame behind a moving platform's rider.** A target that is a
  child of something else is followed where it was drawn last frame (see
  [What it costs](#what-it-costs) below).

### Used in

Every example in which `FollowCamera` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `FollowCamera` at `examples/bumps/src/lib.rs` line 147 | Not the engine's: a marker component of the example's own, moved by its own `follow` system with one `Collision::segment`. Read it to see the wall test written by hand |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `FollowCamera` at `examples/cameras/src/lib.rs` line 236 | On a fixed side, swung by the right stick, kept out of the wall |
| [`city`](city.md#the-city-example) | `FollowCamera` at `examples/city/src/lib.rs` line 276 | 7 m behind the player and 3.2 m above, turned with the right stick |
| [`gleamway`](examples/gleamway.md) | `FollowCamera` at `examples/gleamway/src/demo.rs` line 544 | The game's camera: a fixed side, `yaw` changed by L1 and R1, out of the level's walls |
| [`hopper`](examples/hopper.md) | `FollowCamera` at `examples/hopper/src/lib.rs` line 235 | Always on the same side of the hopper, a little slower (`speed` 4) |
| [`motor`](characters/intent.md#the-motor-example) | `FollowCamera` at `examples/motor/src/lib.rs` line 334 | Swung by the stick; the player's stick is read relative to it (`MoveRelativeTo`) |
| [`playground`](blender/playground.md#the-playground-example) | `FollowCamera` at `examples/playground/src/lib.rs` line 119 | Registered as a property, nothing more |
| [`scene`](examples/scene.md) | `FollowCamera` at `examples/scene/src/lib.rs` line 144 | The smallest one: `Swing::Free`, no stick, no walls |
| [`walker`](characters.md#the-walker-example) | `FollowCamera` at `examples/walker/src/lib.rs` line 288 | Tilts, aims over the shoulder, keeps a ball's width out of walls, eases with a spring |

Three experiments in other examples, each run:

- **Try it in `walker`**: open `examples/walker/src/lib.rs`, delete the line
  `.ball(CAMERA_RADIUS)` from the camera's builder, run `./x pc walker --run` and walk
  into a corner with the camera behind you. The wall test is a line again, and the
  picture's near edge can cut into the walls. `./x pc walker --test` reports "the
  camera's ball was never in a wall" as `FAIL` (14 pass). Put it back with
  `git checkout examples/walker`.
- **Try it in `walker`**: change `.ball(CAMERA_RADIUS)` and `.spring();` to
  `.ball(CAMERA_RADIUS);` (no spring). The camera closes a share of the gap each frame
  again: it sets off at once when you start to walk instead of gathering speed. All 15
  checks still pass: none of them is about how the camera eases. Put it back with
  `git checkout examples/walker`.
- **Try it in `scene`**: open `examples/scene/src/lib.rs` and change
  `FollowCamera::new(player).at(CAMERA_BACK, CAMERA_UP),` to
  `FollowCamera::new(player).at(CAMERA_BACK, CAMERA_UP).swing(bevy_ps2::Swing::Fixed),`.
  Run `./x pc scene --run` and walk sideways: the camera no longer swings round, it
  slides along with you on the same side. All 18 checks still pass. Put it back with
  `git checkout examples/scene`.

### What it costs

- Console status: **run on a real PlayStation 2** (17 of the 20 checks of
  [`cameras`](camera/more-cameras.md#the-cameras-example) passed; the rest are fixed and not run there again
  yet); not timed there.
- A few dozen multiplications a frame. Without `walls` it asks the level nothing.
- With `walls`, one question to the level a frame: a line (the triangles in the lookup
  cells between the player and the camera). With a `ball` it is a sweep (two while it
  aims), which looks at every lookup cell under the box round the move: a little dearer
  than the line.
- Nothing is allocated per frame.
- It minds the level only, not `Collider`s. Coming forward is a cut, not a glide.
- The player is followed where its `Transform` puts it this frame. A target that is a
  child of something else is followed where it was drawn last frame (`Frame::place` in
  `crates/bevy_ps2/src/camera.rs`).

## The `FollowCamera`, `CameraDistance` and `CameraHeight` properties

### What it does

`FollowCamera` on a level's camera object names the object the camera follows. The other
two say how far behind and how high above it stands.

### Where to put it in Blender

On the **camera** object of the level: Object Properties → Custom Properties → New. The
value of `FollowCamera` is the other object's name, as text.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `FollowCamera` | text: the name of an object of the same scene | not there: the camera stands still | The object followed |
| `CameraDistance` | a number: metres | 7 | How far behind |
| `CameraHeight` | a number: metres | 3.5 | How high above |

The last two are read only beside `FollowCamera`.

### What it becomes in the game

A [`FollowCamera`](reference.md#followcamera) on the camera's entity, once the game has
said so. The property names another object, so it is registered with
`property_in_scene`:

From `examples/playground/src/lib.rs`, line 119:

```rust
    app.property_in_scene::<FollowCamera>("FollowCamera")
```

The camera of its level:

From `examples/playground/make-assets.py`, lines 209-211:

```python
    "Player": 1, "MoveRelativeTo": "Camera", "WalkOn": True,
    "Collider": 0.3, "Layers": HERO, "Mask": 0, "Health": 5, "Invulnerable": 0.4,
})
```

### The same from code

`FollowCamera::new(target).at(distance, height)`. That is what the property's own rule
does:

From `crates/bevy_ps2/src/camera.rs`:

```rust
        if let Some(target) = scene.named(value) {
            let usual = FollowCamera::new(target);
            let distance = all.number("CameraDistance").unwrap_or(usual.distance);
            let height = all.number("CameraHeight").unwrap_or(usual.height);
            entity.insert(usual.at(distance, height));
        }
```

### What the converter and the loader do

The converter writes the three as they are. When the scene is spawned and all of its
objects have an entity, `FollowCamera::from_scene` in `crates/bevy_ps2/src/camera.rs`
looks the name up in that scene.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the camera's object. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"FollowCamera": "Heroo"`, a name no object has | No component: the camera stands where Blender put it. The build warns `LVL_Playground: object 'Camera': 'FollowCamera' names 'Heroo', and there is no object called that in this file`, the game prints `FollowCamera: there is no object called 'Heroo'` | 21 passed, 2 failed: the camera's place, and "the stick of controller 1, pushed up, moved it away from the camera" (the camera no longer comes along) |
| `"CameraDistance": 3.0` | The camera follows at 3 metres; its height stays 3 | 22 passed, 1 failed: "the camera stands 6 metres from it and 3 above" |
| `"CameraDistance": "near"`, text | 7 metres, the usual distance: only a number is read. The build warns `'CameraDistance' should be a number, and is the text 'near'` | 22 passed, 1 failed: the same check |

### Common mistakes

- **Registered with `property`**: a name needs its scene. Use `property_in_scene`.
- **The character is made in code**: it has no object to name. Insert a `FollowCamera` in
  code too.
- **The camera goes through walls**: the property does not name a level. Insert `.walls(level)`
  in code ([keeping out of walls](#the-right-stick-and-keeping-out-of-walls)).

### Used in

Every example in which `"FollowCamera"`, `"CameraDistance"` or `"CameraHeight"` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](blender/playground.md#the-playground-example) | `"FollowCamera"` at `examples/playground/make-assets.py` line 217; `"CameraDistance"` at line 217; `"CameraHeight"` at line 217 | On the camera of the level: 6 metres back, 3 up |

### Limits and messages

- Turning with the stick, easing and walls are set in code only.
- Console status: built for the console, not run on one yet: only `playground` sets these
  properties.
- The exporter must have **Include → Custom Properties** on, or it does not arrive.

## When in the frame cameras move, and what it all costs

```text
PreUpdate    the controllers are read
Update       your systems: the player moves
PostUpdate   1. the cameras are placed (follow, fixed, rail, first person), with the tweens
             2. transforms are passed down from parents to children
             3. the camera in use is chosen, blended and shaken (only with a CameraBlend
                or a CameraShake in the game)
then         the frame is drawn, and `View` becomes what it was drawn from
```

- Cameras are placed after `Update` and before transforms are passed down, with the
  [tweens](time/tweens.md#tweens). So they see where the player has just gone, and the picture
  never lags the player by a frame.
- A system of yours that must see this frame's camera goes in `PostUpdate`, after
  `TransformSystems::Propagate`; one in `Update` sees last frame's, which is what "walk
  away from the camera" wants.
- Nothing here allocates per frame. A rail has eight points; everything else is a
  handful of numbers on the camera's entity.
- Each kind of camera is moved by a job of its own, added when the first component of
  that kind is spawned. A game that uses none of them has no code for them and does no
  work for them; a game that uses one has that one only.
- The picture always fills the screen. Its shape is 4:3, or 16:9 for a game that asks
  for it ([Display options](display.md)); the cameras need no change.
- None of this has been run on a console.

## Split screen: not yet

Two pictures side by side are **not built**. What it takes is known and written down
in the [roadmap](ROADMAP.md#split-screen): the frame is drawn as one clear, one
pass over the meshes and one over 2D, with the graphics chip's scissor and origin set
once when the screen is opened. A second viewport needs both set per pass, a pass over
the meshes for each camera, and a projection that knows its viewport is not 4:3. None
of it is hard, but it doubles the console's 3D work per frame, and it cannot be
measured without a console, so it waits for one.

## Related chapters

- [Characters](characters.md): the character the camera follows, and `MoveRelativeTo`,
  which reads the stick relative to a camera.
- [Collision](collision.md): the level's collision, rays and sweeps, which the wall test
  and picking use.
- [Aiming and hits](aim.md): aim assist for a follow camera, and what is under the
  crosshair.
- [Models](models.md): `Camera3d`, the lens itself, and `Hidden`.
- [Input](input.md): the sticks, the fixed keys, recordings and rumble.
- [Time, tweens and random numbers](time.md): the curves a blend takes.
- [2D](2d.md): `Quad`, `Text` and the layers the marker is drawn in.
- [Blender](BLENDER.md): what a level brings, its camera included.
- [Reference](reference.md#cameras): every field of every type on this page.
