# Cameras

Where the picture is drawn from: a camera that follows the player and stays out of
walls, one that watches from a corner, one on a rail, first person; a shake, a glide
from one camera to another; a name over a character's head and a ray from the screen
into the world. Each part is independent; add the ones you want. `examples/cameras`
uses all of them and is the place to copy from (`examples/walker` for tilting, aiming
over the shoulder, a ball against walls and a spring):

```sh
./x pc cameras --run     # or: ./x web cameras --run, ./x ps2 cameras --release --run
```

A game that adds none of this keeps what it had: a [`Camera3d`](reference.md#camera3d)
drawn from wherever its `Transform` puts it.

**Not run on a console yet.** Everything on this page passes its checks on a PC and in
a browser (`examples/cameras`, 20 checks) and compiles for the console; nothing here
has been timed there.

| Want | Add to the camera's entity | Cost |
|---|---|---|
| A camera behind the player | [`FollowCamera`](reference.md#followcamera) | a few dozen multiplications a frame; one ray if it minds the walls |
| A camera in a corner that watches | [`FixedCamera`](reference.md#fixedcamera) | next to nothing |
| A camera that slides along a line | [`RailCamera`](reference.md#railcamera) | next to nothing |
| Looking around in first person | [`FirstPerson`](reference.md#firstperson) | next to nothing |
| A shake | [`CameraShake`](reference.md#camerashake) | nothing while it is still |
| Several cameras, and a glide between them | [`CameraPriority`](reference.md#camerapriority), [`CameraBlend`](reference.md#camerablend) | one look at each camera a frame |
| A marker over a character, picking with a pointer | the [`View`](reference.md#view) resource | one matrix times a point |

All of these move a camera once a frame **after your `Update` systems**, so they see
where the player has just gone. A game that uses none of them has no code for them and
does no work for them; a game that uses one has that one only.

## 1. A camera that follows

Put a `FollowCamera` on the camera's entity and tell it whom to follow. Nothing else:
there is no system to write.

```rust
use bevy_ps2::{Camera3d, FollowCamera};

fn setup(mut commands: Commands) {
    let player = commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 0.0))).id();
    commands.spawn((
        Camera3d::default(),
        FollowCamera::new(player),          // 7 m behind, 3.5 m above
        Transform::from_xyz(0.0, 3.5, 7.0), // where it starts
    ));
}
```

Each frame it moves part of the way to where it wants to be and turns to look at a
point one metre above the player's origin (for a character, its feet). Change what you
need:

```rust
let mut follows = FollowCamera::new(player).at(6.5, 3.4); // distance, height
follows.look_height = 1.5;   // look at the head, not the chest
follows.look_ahead = 4.0;    // ... and 4 m in front of the player, the way it faces
follows.speed = 8.0;         // closes the gap faster; 0.0: no easing at all
```

`speed` is the share of the gap it closes each second, taken a frame at a time: with
5.0 and a 50 Hz picture it moves a tenth of the way every frame. It is not exactly as
quick at 60 Hz as at 50 (a tenth 50 times a second, a twelfth 60 times), but nobody
can see the difference.

**Which side it stands on** is `swing`:

| `swing` | The camera | For |
|---|---|---|
| `Swing::Free` (the default) | stays on the side of the player it is already on; walk sideways and it swings round gently | characters on foot |
| `Swing::Behind` | stays behind the player's back (the player faces its own −z), turning as it turns | cars, planes, anything that goes where it points |
| `Swing::Fixed` | always on the same side, `yaw` says which (0: the +z side, looking along −z) | platform games seen from one side |

```rust
FollowCamera::new(car).swing(Swing::Behind)
```

**The right stick** swings it round the player when you name a controller:

```rust
FollowCamera::new(player).stick(Port::ONE)
```

Pushing the stick right turns the view right, at `turn_speed` radians a second (2.5
unless you change it). With `Swing::Fixed` and `Swing::Behind` the stick changes `yaw`,
and you can set `yaw` yourself from anything else (the shoulder buttons, an
[action](input.md)).

**Where the camera is** is its `Transform` and nothing else. To put it somewhere at
once (a new level, a respawn), set the `Transform`; it carries on from there. Walking
"away from the camera" is the usual way to read the left stick:

```rust
fn walk(cameras: Query<&Transform, With<FollowCamera>>, /* ... */) {
    let away = (player.translation - camera.translation).with_y(0.0).normalize_or_zero();
    let right = Vec3::new(-away.z, 0.0, away.x);
    let velocity = (away * stick.y + right * stick.x) * SPEED;
}
```

The player is followed where its `Transform` puts it this frame. A target that is a
child of something else is followed where it was drawn last frame.

**Tilting with the stick.** Give it a tilt speed and the right stick's up and down tilt
it too: pushed up, the view looks up (the camera goes down), within `pitch_limits`
(radians above the point it looks at; −0.35 to 1.2 unless changed). `pitch` is how far
it is tilted from where `height` puts it; set it yourself to tilt it from the game.

```rust
FollowCamera::new(player).stick(Port::ONE).tilt(1.5) // radians a second at full stick
```

**Aiming over the shoulder.** Set `aim` to 1 while the aim button is held and to 0
when it is let go; the camera eases to its aiming place and back (`aiming` says how far
it is, `aim_speed` how quickly it goes). There it is `aim_distance` metres from the point
it looks at, and that point is `shoulder` metres to the right of the target, so the
player stands to the left of the middle of the picture:

```rust
// At setup: 1.8 m from a point half a metre to the right.
FollowCamera::new(player).aim_place(1.8, 0.5)

// Each frame:
fn aim(gamepads: Query<&Gamepad>, mut cameras: Query<&mut FollowCamera>) {
    let held = gamepads.iter().any(|pad| pad.pressed(GamepadButton::LeftTrigger2));
    for mut camera in &mut cameras {
        camera.aim = if held { 1.0 } else { 0.0 };
    }
}
```

A `Swing::Free` camera keeps its side in `yaw` while it aims (its place no longer says
which side it is on), and takes it from its place again when it is back.

**A spring.** `.spring()` eases the camera with a critically damped spring instead of
closing a share of the gap each frame: it starts and stops gently, and never goes past
where it wants to be. `speed` is then how stiff the spring is (8 settles in about half a
second). The spring's speed is kept in `velocity`. Because the camera lags where it is
going, work out "forwards" for walking from the camera's `yaw`, not from its
`Transform`: a direction taken from the eased place bends a straight push into a curve
(the first game found this walking straight at a wall).
[`MoveRelativeTo(camera)`](characters.md#moving-by-intent-components) beside a
`MoveIntent` does exactly that for you.

## 2. Keeping it out of walls

Give the follow camera the level's collision and it does not look through walls: when
something is between the player's head and the camera, the camera comes forward to
just this side of it, and eases back out (at `speed`) when the way is clear.

```rust
let level = scenes.load_level("Yard", &mut display, &mut meshes)?;
// ...
FollowCamera::new(player).walls(level)
```

That is one [`Collision::segment`](collision.md#2-rays) a frame. `margin` (0.3 m) is
how far in front of the wall it stops, and the nearest it comes to the player.

A level made in code has no scene. Hand its collision to `Scenes` and it gets a
`SceneId` like any other:

```rust
let level = scenes.add_collision(Collision::from_triangles(triangles));
commands.spawn((Camera3d::default(), FollowCamera::new(player).walls(level)));
// When a door opens: build the collision again and put it in the old one's place.
scenes.set_collision(level, Collision::from_triangles(triangles_without_the_door));
```

Coming forward is a cut, not a glide: the picture jumps to the near side of the wall,
which is what keeps the wall from ever being drawn across the player. The camera minds
the level only, not [`Collider`](reference.md#collider)s.

**A ball rather than a line.** In a room's corner a line from the head to the camera
can pass while the camera itself is an inch from both walls, and the picture's near edge
then cuts into them: their inside shows. Give the camera a radius and it sweeps a ball
that size instead ([`Collision::sweep_ball`](collision.md#2b-sweeps-things-that-move)),
from the head to the shoulder point when it aims and from there to the camera, and stops
a hair short of the first touch:

```rust
let lens = Camera3d { near: 0.3, ..Camera3d::default() };
commands.spawn((lens, FollowCamera::new(player).walls(level).ball(0.3)));
```

The lens's `near` distance, or a little more, is the right radius. `margin` is not used
then: the ball is the margin, and the camera may come right up to the head. When it does
(a wall right behind the player), hide the player rather than show its inside:

```rust
fn hide(mut commands: Commands, cameras: Query<&Transform, With<FollowCamera>>,
        players: Query<(Entity, &Transform, Has<Hidden>), (With<Player>, Without<FollowCamera>)>) {
    let (Ok(eye), Ok((player, at, hidden))) = (cameras.single(), players.single()) else { return };
    let near = eye.translation.distance(at.translation + Vec3::Y * 0.9) < 0.8;
    if near && !hidden {
        commands.entity(player).insert(Hidden);
    } else if !near && hidden {
        commands.entity(player).remove::<Hidden>();
    }
}
```

[`Hidden`](reference.md#hidden) leaves the entity's meshes and all those under it out of
the picture; its shadow stays. `examples/walker` does all of this.

## 3. A fixed camera

A `FixedCamera` stays where its `Transform` puts it and turns to look at its target.

```rust
commands.spawn((
    Camera3d { fov_degrees: 40.0, ..Camera3d::default() },
    FixedCamera::new(player),
    Transform::from_xyz(-8.0, 5.0, -8.0),
));
```

A camera that does not turn either needs nothing from this page: a `Camera3d` with a
`Transform::from_xyz(..).looking_at(..)` is one.

## 4. A camera on a rail

A `RailCamera` moves along a line through a few points, to the place on the line that
is nearest to its target, and looks at the target. A corridor, a street seen from the
side, a boss room.

```rust
let rail = [
    Vec3::new(-10.0, 5.0, -9.0),
    Vec3::new(0.0, 6.0, -11.0),
    Vec3::new(10.0, 5.0, -9.0),
];
commands.spawn((
    Camera3d::default(),
    RailCamera::new(player, &rail),
    Transform::from_translation(rail[0]),
));
```

A rail holds eight points at most (`RailCamera::POINTS`); more are left out. `speed` is
how quickly the camera goes to its place on the rail, as the follow camera's.

## 5. First person

`FirstPerson` turns its entity to a `yaw` and a `pitch`, which a controller's right
stick changes. Where the camera *is* stays yours: the simplest way is to make it a
child of the player, at the height of the eyes.

```rust
commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 5.0))).with_child((
    Camera3d { near: 0.3, ..Camera3d::default() },
    FirstPerson::new(Port::ONE),
    Transform::from_xyz(0.0, 1.6, 0.0),
));

/// Walks the way the camera looks. (Do not turn the player itself: its child, the
/// camera, would turn twice.)
fn walk(looks: Query<&FirstPerson>, /* ... */) {
    let Ok(look) = looks.single() else { return };
    let velocity = (look.forward() * stick.y + look.right() * stick.x) * SPEED;
}
```

`pitch_limit` (1.4 radians, 80°) is how far it looks up and down; `invert` makes stick
up look down; `turn_speed` is radians a second at full stick. With `stick: None` the
engine only applies `yaw` and `pitch`, and you change them: `look.turn(stick, seconds)`
does what the stick would.

## 6. A shake

Put a `CameraShake` on a camera's entity, and when something hits, add trauma:

```rust
commands.spawn((Camera3d::default(), FollowCamera::new(player), CameraShake::default()));

fn crash(mut shakes: Query<&mut CameraShake>) {
    for mut shake in &mut shakes {
        shake.add(0.6); // 1.0 is the most there is
    }
}
```

`trauma` fades by itself (`decay`, 0.8 a second). The picture moves by the *square* of
it, so a little trauma is a tremble and a lot is a jolt, and two hits close together
are felt as more than one. `offset` (0.3 m) and `turn` (0.05 radians) are how far it
moves and turns at full trauma; `speed` (15) is how many wobbles a second.

The shake is put on top of the picture, not into the camera: the camera's `Transform`
does not change, so a follow camera goes on as if nothing had happened, and a camera
you place yourself needs no "un-shake".

The wobble is worked out from the time alone, with integer arithmetic: it is the same
on every platform and in every run, and it does not use the game's [`Rng`](time.md).

## 7. Several cameras, and gliding between them

With more than one `Camera3d`, the picture is drawn from the one with the highest
[`CameraPriority`](reference.md#camerapriority). A camera without one counts as 0;
among equals, the camera that was made first wins.

```rust
// Cut to the camera over the door ...
commands.entity(door_camera).insert(CameraPriority(1));
// ... and back.
commands.entity(door_camera).insert(CameraPriority(0));
```

Cameras that are not in use still follow, watch and slide, so they are in place when
their turn comes.

Give a camera a `CameraBlend` and the view **glides** to it when it takes over,
instead of cutting: place, direction, field of view and the near and far distances
all move over.

```rust
commands.spawn((
    Camera3d { fov_degrees: 40.0, ..Camera3d::default() },
    FixedCamera::new(player),
    CameraBlend::new(1.5).ease(Ease::CubicInOut), // seconds; the curve is optional
    Transform::from_xyz(-8.0, 5.0, -8.0),
));
```

The blend belongs to the camera the view is going *to*. Both cameras keep moving while
it runs. The curves are the [tweens'](time.md#6-tweens); one that overshoots
(`Ease::BackOut`) makes the camera overshoot.

A level from Blender brings a camera of its own. Either remove its `Camera3d` (as
`examples/hopper` does) or give your camera a `CameraPriority` above 0.

## 8. A marker over a character's head

The [`View`](reference.md#view) resource is the viewpoint the last frame was drawn
from. `world_to_screen` turns a point of the world into the 2D coordinates of
[`Quad`](reference.md#quad), [`Sprite`](reference.md#sprite) and
[`Text`](reference.md#text): (0, 0) is the centre of the screen, +y is up, one unit is
one pixel.

```rust
#[derive(Component)]
struct NameTag;

fn setup(mut commands: Commands) {
    commands.spawn((NameTag, Text::new("HERO", 1, Color(255, 255, 255)), Transform::default()));
}

fn name_tag(
    view: Res<View>,
    heroes: Query<&Transform, With<Hero>>,
    mut tags: Query<&mut Transform, (With<NameTag>, Without<Hero>)>,
) {
    let (Ok(hero), Ok(mut tag)) = (heroes.single(), tags.single_mut()) else { return };
    // Two metres above the feet. `None`: behind the camera, so off the screen with it.
    let at = view
        .world_to_screen(hero.translation + Vec3::Y * 2.0)
        .unwrap_or(Vec2::splat(10_000.0));
    tag.translation = at.extend(tag.translation.z);
}
```

It is the renderer's own matrix, shake and blend included, so the marker lands on the
pixel the point was drawn at (`examples/cameras` reads the picture back to check).

Three things to know:

- `Res<View>` is the **last** frame's view. While the camera moves, a marker placed
  from it is one frame behind the world; at 50 frames a second that is hard to see.
  For this frame's place of a camera you move yourself, make a view from it:
  `View::new(&camera3d, &global_transform, &display)`.
- A point off to the side still has a place, outside the screen. `view.half_size()` is
  the screen's top right corner, to keep an arrow at the edge:
  `at.clamp(-view.half_size(), view.half_size())`.
- A game that scrolls its 2D world with [`Camera2d`](2d.md) gives the marker
  `Parallax::FIXED`, so that it stays where it is put on the screen.

## 9. Picking: from the screen into the world

`screen_to_ray` is the other way round: the line into the world that is seen at a
point of the screen. It starts at the camera and its direction has length 1; hand both
to [`Collision::ray`](collision.md#2-rays).

```rust
fn point_at(view: Res<View>, scenes: Res<Scenes>, level: Res<Level>, cursor: Res<Cursor>) {
    let Some(collision) = scenes.collision(level.0) else { return };
    let (from, direction) = view.screen_to_ray(cursor.0); // a Vec2, (0, 0) the centre
    if let Some(hit) = collision.ray(from, direction, 100.0) {
        // hit.point is the place on the level under the cursor
    }
}
```

`view.screen_to_ray(Vec2::ZERO)` is what the middle of the screen looks at: the line
of a shot in first person. Rays see the level only; for things with a
[`Collider`](reference.md#collider), compare each one's distance from the line
yourself.

## 10. Split screen: not yet

Two pictures side by side are **not built**. What it takes is known and written down
in the [roadmap](ROADMAP.md#010x--game-basics): the frame is drawn as one clear, one
pass over the meshes and one over 2D, with the graphics chip's scissor and origin set
once when the screen is opened. A second viewport needs both set per pass, a pass over
the meshes for each camera, and a projection that knows its viewport is not 4:3. None
of it is hard, but it doubles the console's 3D work per frame, and it cannot be
measured without a console, so it waits for one.

## 11. Costs and limits

- Nothing here allocates per frame. A rail has eight points; everything else is a
  handful of numbers on the camera's entity.
- A follow camera with `walls` asks the level one question a frame (the triangles in
  the lookup cells between the player and the camera). Without `walls` it asks none.
  With a `ball` it is a sweep (two while it aims), which looks at every lookup cell
  under the box round the move: a little dearer than the line.
- `CameraShake` and `CameraBlend` add one job that looks at every camera once a frame,
  after transforms have been passed down. A game with neither does not have that job.
- Cameras are placed after `Update` and before transforms are passed down, with the
  [tweens](time.md). A system of yours that must see this frame's camera goes in
  `PostUpdate`, after `TransformSystems::Propagate`; one in `Update` sees last
  frame's, which is what "walk away from the camera" wants.
- The picture always fills the screen. Its shape is 4:3, or 16:9 for a game that asks
  for it ([Display options](display.md#4-a-wide-screen)); the cameras need no change.
- None of this has been run on a console.

## The features of this chapter, one by one

### A camera that follows

#### What it is

A third-person camera: behind and above its target, looking at it, easing after it as
it moves. The right stick can swing and tilt it, it can aim over the shoulder, and
given the level it comes forward rather than look through a wall.

#### Turn it on

Put a [`FollowCamera`](reference.md#followcamera) on the camera's entity and tell it
whom to follow. There is no system to write. A game without one has no code for it: it
costs nothing unless used.

#### Smallest example

```rust
use bevy_ps2::{Camera3d, FollowCamera};

let player = commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 0.0))).id();
commands.spawn((
    Camera3d::default(),
    FollowCamera::new(player),          // 7 m behind, 3.5 m above
    Transform::from_xyz(0.0, 3.5, 7.0), // where it starts
));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `distance`, `height` | 7, 3.5 | Metres behind and above; `.at(distance, height)` |
| `look_height`, `look_ahead` | 1, 0 | The point it looks at: above the target's origin, and in front of it |
| `speed` | 5 | The share of the gap it closes each second; 0 is no easing |
| `swing` | `Swing::Free` | Which side it stands on: `Free`, `Behind` (cars), `Fixed` |
| `stick` | `None` | The controller whose right stick swings it; `.stick(Port::ONE)` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `tilt_speed` | 0 | `.tilt(speed)`: the stick tilts it too, within `pitch_limits` (−0.35 to 1.2) |
| `walls` | `None` | `.walls(level)`: the level whose collision it stays out of |
| `margin` | 0.3 | Metres it stops in front of a wall |
| `radius` | 0 | `.ball(radius)`: sweep a ball rather than a line against walls |
| `aim`, `aim_distance`, `shoulder` | 0, 2, 0.5 | Aiming over the shoulder: set `aim` to 1 while the button is held |
| `spring` | `false` | `.spring()`: ease with a critically damped spring |

#### Blender properties

None: this is set in code.

#### Example program

- [`cameras`](#the-cameras-example): follows a character and comes forward rather
  than look through a wall.
- [`walker`](characters.md#the-walker-example): tilts, aims over the shoulder, keeps a ball's
  width out of walls, eases with a spring.
- [`motor`](characters.md#the-motor-example): the player's stick read relative to it.

#### Used in

Every example in which `FollowCamera` or `Swing` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](collision.md#the-bumps-example) | `FollowCamera` at `examples/bumps/src/lib.rs` line 116 |  |
| [`cameras`](#the-cameras-example) | `FollowCamera` at `examples/cameras/src/lib.rs` line 223; `Swing` at line 225 |  |
| [`gleamway`](examples/gleamway.md) | `FollowCamera` at `examples/gleamway/src/demo.rs` line 544; `Swing` at `examples/gleamway/src/world.rs` line 347 |  |
| [`hopper`](examples/hopper.md) | `FollowCamera` at `examples/hopper/src/lib.rs` line 177; `Swing` at line 179 |  |
| [`motor`](characters.md#the-motor-example) | `FollowCamera` at `examples/motor/src/lib.rs` line 334 |  |
| [`scene`](examples/scene.md) | `FollowCamera` at `examples/scene/src/lib.rs` line 144 |  |
| [`walker`](characters.md#the-walker-example) | `FollowCamera` at `examples/walker/src/lib.rs` line 282 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- A few dozen multiplications a frame; with `walls`, one ray a frame, or a sweep with
  a `ball` (two while it aims).
- It minds the level only, not `Collider`s. Coming forward is a cut, not a glide.
- The camera moves after `Update`: a system in `Update` sees last frame's camera.
- A target that is a child of something else is followed where it was drawn last frame.
- With a spring, work out "forwards" for walking from its `yaw`, not its `Transform`
  (`MoveRelativeTo` does that).

#### Guide and reference

- Guide: [Cameras: 1. A camera that follows](#1-a-camera-that-follows),
  [2. Keeping it out of walls](#2-keeping-it-out-of-walls)
- Reference: [`FollowCamera`](reference.md#followcamera), [`Swing`](reference.md#swing)
- Related features: [Fixed cameras and cameras on a rail](#fixed-cameras-and-cameras-on-a-rail),
  [Camera shake](#camera-shake), [Characters moved by intent](characters.md#characters-moved-by-intent),
  [Hiding an entity and all under it](models.md#hiding-an-entity-and-all-under-it), [Aim assist](aim.md#aim-assist-1)

### Fixed cameras and cameras on a rail

#### What it is

A `FixedCamera` stays where its `Transform` puts it and turns to look at its target: a
camera in a corner that watches. A `RailCamera` moves along a line through a few
points, to the place on the line nearest its target, and looks at it: a corridor, a
street seen from the side, a boss room.

#### Turn it on

Put a [`FixedCamera`](reference.md#fixedcamera) or a
[`RailCamera`](reference.md#railcamera) on the camera's entity. A game without them
has no code for them: each costs nothing unless used.

#### Smallest example

```rust
// In a corner, watching the player:
commands.spawn((
    Camera3d { fov_degrees: 40.0, ..Camera3d::default() },
    FixedCamera::new(player),
    Transform::from_xyz(-8.0, 5.0, -8.0),
));

// On a rail through three points:
let rail = [
    Vec3::new(-10.0, 5.0, -9.0),
    Vec3::new(0.0, 6.0, -11.0),
    Vec3::new(10.0, 5.0, -9.0),
];
commands.spawn((
    Camera3d::default(),
    RailCamera::new(player, &rail),
    Transform::from_translation(rail[0]),
));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `FixedCamera::new(target)` | | Whom it watches |
| `look_height` (both) | 1 | It looks at a point this far above the target's origin |
| `RailCamera::new(target, &points)` | | A rail through these points in order |
| `speed` (rail) | 5 | How quickly it goes to its place on the rail, as the follow camera's; 0 is no easing |
| `RailCamera::POINTS` | 8 | The most points a rail holds; more are left out |
| `points()`, `nearest(point)` | | The rail; the place on it nearest to a point |

#### Blender properties

None: this is set in code.

#### Example program

- [`cameras`](#the-cameras-example): a camera that watches from a corner and one that
  slides along three points.
- [`gleamway`](examples/gleamway.md): a fixed camera in a whole game.

#### Used in

Every example in which `FixedCamera` or `RailCamera` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `FixedCamera` at `examples/cameras/src/lib.rs` line 250; `RailCamera` at line 260 |  |
| [`gleamway`](examples/gleamway.md) | `FixedCamera` at `examples/gleamway/src/world.rs` line 424 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Next to nothing a frame; nothing is allocated.
- A rail holds eight points at most.
- A camera that neither moves nor turns needs neither: a `Camera3d` with a
  `Transform::from_xyz(..).looking_at(..)` is one.
- Cameras that are not in use still watch and slide, so they are in place when their
  turn comes.

#### Guide and reference

- Guide: [Cameras: 3. A fixed camera](#3-a-fixed-camera),
  [4. A camera on a rail](#4-a-camera-on-a-rail)
- Reference: [`FixedCamera`](reference.md#fixedcamera),
  [`RailCamera`](reference.md#railcamera), [`Camera3d`](reference.md#camera3d)
- Related features: [A camera that follows](#a-camera-that-follows),
  [Several cameras and glides between them](#several-cameras-and-glides-between-them),
  [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light)

### A first-person camera

#### What it is

`FirstPerson` turns its entity to a yaw and a pitch, which a controller's right stick
changes: looking around through the character's eyes. Where the camera is stays the
game's; the simplest way is to make it a child of the player, at the height of the
eyes.

#### Turn it on

Put a [`FirstPerson`](reference.md#firstperson) on the camera's entity and name a
controller. A game without one has no code for it: it costs nothing unless used.

#### Smallest example

```rust
commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 5.0))).with_child((
    Camera3d { near: 0.3, ..Camera3d::default() },
    FirstPerson::new(Port::ONE),
    Transform::from_xyz(0.0, 1.6, 0.0),
));

/// Walks the way the camera looks. (Do not turn the player itself: its child, the
/// camera, would turn twice.)
fn walk(looks: Query<&FirstPerson>, /* ... */) {
    let Ok(look) = looks.single() else { return };
    let velocity = (look.forward() * stick.y + look.right() * stick.x) * SPEED;
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `yaw` | 0 | Radians about the upright axis: 0 looks along −z, more turns left |
| `pitch` | 0 | Radians above the horizon |
| `stick` | the port given | The controller whose right stick looks around; `None`: the game sets `yaw` and `pitch` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `pitch_limit` | 1.4 | The furthest it looks up and down, radians (80°) |
| `invert` | `false` | Stick up looks down |
| `turn(stick, seconds)` | | Does what the stick would, for a game that drives it |
| `forward()`, `right()` | | The way it looks along the ground, length 1, for walking |

#### Blender properties

None: this is set in code.

#### Example program

- [`cameras`](#the-cameras-example): a camera at the character's eyes, among the
  other kinds.

#### Used in

Every example in which `FirstPerson` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `FirstPerson` at `examples/cameras/src/lib.rs` line 270 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Next to nothing a frame.
- It turns the camera only. Moving the player is the game's (or a
  [`MoveIntent`](characters.md#characters-moved-by-intent) with `MoveRelativeTo(camera)`, which reads its `yaw`).
- Do not turn the player the camera is a child of: the camera would turn twice.
- `view.screen_to_ray(Vec2::ZERO)` is what the middle of the screen looks at: the line
  of a shot.

#### Guide and reference

- Guide: [Cameras: 5. First person](#5-first-person)
- Reference: [`FirstPerson`](reference.md#firstperson),
  [`Camera3d`](reference.md#camera3d)
- Related features: [A camera that follows](#a-camera-that-follows),
  [World to screen and screen to world](#world-to-screen-and-screen-to-world), [Aim assist](aim.md#aim-assist-1),
  [The controller](input.md#the-controller)

### Camera shake

#### What it is

A `CameraShake` shakes the picture when something hits. The game adds "trauma", which
fades by itself; the picture moves by the square of it, so a little is a tremble, a lot
is a jolt, and two hits close together are felt as more than one.

#### Turn it on

Put a [`CameraShake`](reference.md#camerashake) on a camera's entity and call `add`
when something hits. A game without a shake (or a camera blend) does not have its job:
it costs nothing unless used, and nothing while it is still.

#### Smallest example

```rust
commands.spawn((Camera3d::default(), FollowCamera::new(player), CameraShake::default()));

fn crash(mut shakes: Query<&mut CameraShake>) {
    for mut shake in &mut shakes {
        shake.add(0.6); // 1.0 is the most there is
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `trauma` | 0 | How hard it shakes now, 0 to 1 |
| `decay` | 0.8 | Trauma lost each second |
| `offset` | 0.3 | Metres it moves sideways and up at full trauma |
| `turn` | 0.05 | Radians it turns at full trauma |
| `speed` | 15 | Wobbles a second |
| `add(amount)` | | Shakes harder |
| `shaking()`, `now()` | | Whether it shakes; the movement and turn at this moment |

#### Blender properties

None: this is set in code.

#### Example program

- [`cameras`](#the-cameras-example): a shake among every kind of camera.
- [`gleamway`](examples/gleamway.md): a shake in a whole game.

#### Used in

Every example in which `CameraShake` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `CameraShake` at `examples/cameras/src/lib.rs` line 239 |  |
| [`gleamway`](examples/gleamway.md) | `CameraShake` at `examples/gleamway/src/world.rs` line 359 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The shake is put on top of the picture, not into the camera: the camera's
  `Transform` does not change, so a follow camera goes on as if nothing had happened.
- The picture is shaken only while that camera is the one in use.
- The wobble is worked out from the time alone, with integer arithmetic: it is the
  same on every platform and in every run, and does not use the game's `Rng`.
- [`View`](reference.md#view) includes the shake, so a marker placed with
  `world_to_screen` shakes with the world.

#### Guide and reference

- Guide: [Cameras: 6. A shake](#6-a-shake)
- Reference: [`CameraShake`](reference.md#camerashake)
- Related features: [A camera that follows](#a-camera-that-follows),
  [Several cameras and glides between them](#several-cameras-and-glides-between-them), [Rumble](input.md#rumble-1),
  [Random numbers that repeat](time.md#random-numbers-that-repeat)

### Several cameras and glides between them

#### What it is

With more than one `Camera3d`, the picture is drawn from the one with the highest
`CameraPriority`: change a number to cut to the camera over the door and back. Give a
camera a `CameraBlend` and the view glides to it when it takes over, instead of
cutting: place, direction, field of view and the near and far distances all move over.

#### Turn it on

Insert a [`CameraPriority`](reference.md#camerapriority) on a camera to choose it,
and a [`CameraBlend`](reference.md#camerablend) on the camera the view should glide
*to*. The blend's job is there only in a game with a `CameraBlend` or a `CameraShake`.

#### Smallest example

```rust
commands.spawn((
    Camera3d { fov_degrees: 40.0, ..Camera3d::default() },
    FixedCamera::new(player),
    CameraBlend::new(1.5).ease(Ease::CubicInOut), // seconds; the curve is optional
    Transform::from_xyz(-8.0, 5.0, -8.0),
));

// Go to the camera over the door ...
commands.entity(door_camera).insert(CameraPriority(1));
// ... and back.
commands.entity(door_camera).insert(CameraPriority(0));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `CameraPriority(number)` | 0 without one | The camera with the highest number draws the picture; among equals, the one made first |
| `CameraBlend::new(seconds)` | | How long the glide to this camera takes |
| `ease` | `Ease::QuadraticInOut` | The curve of the glide; `.ease(ease)` sets another |

#### Blender properties

None: this is set in code.

A level from Blender brings a camera of its own: remove its `Camera3d` or give your
camera a `CameraPriority` above 0.

#### Example program

- [`cameras`](#the-cameras-example): four cameras, a glide from one to another.
- [`gleamway`](examples/gleamway.md): priorities and a blend in a whole game.

#### Used in

Every example in which `CameraPriority`, `CameraBlend` or `Ease` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `CameraPriority` at `examples/cameras/src/lib.rs` line 333; `CameraBlend` at line 233 |  |
| [`debugs`](debugging.md#the-debugs-example) | `CameraPriority` at `examples/debugs/src/script.rs` line 248 |  |
| [`gleamway`](examples/gleamway.md) | `CameraPriority` at `examples/gleamway/src/demo.rs` line 545; `CameraBlend` at `examples/gleamway/src/world.rs` line 361; `Ease` at line 425 |  |
| [`tweens`](time.md#the-tweens-example) | `Ease` at `examples/tweens/src/lib.rs` line 59 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- One look at each camera a frame, after transforms have been passed down.
- Cameras that are not in use still follow, watch and slide. Both cameras keep moving
  while a blend runs.
- A curve that overshoots (`Ease::BackOut`) makes the camera overshoot.
- One picture: split screen is not built.

#### Guide and reference

- Guide: [Cameras: 7. Several cameras, and gliding between them](#7-several-cameras-and-gliding-between-them)
- Reference: [`CameraPriority`](reference.md#camerapriority),
  [`CameraBlend`](reference.md#camerablend), [`Ease`](reference.md#ease)
- Related features: [Fixed cameras and cameras on a rail](#fixed-cameras-and-cameras-on-a-rail),
  [A camera that follows](#a-camera-that-follows), [Camera shake](#camera-shake),
  [Tweens](time.md#tweens)

### World to screen and screen to world

#### What it is

The `View` resource is the viewpoint the last frame was drawn from. `world_to_screen`
turns a point of the world into 2D screen coordinates: a name over a character's head,
an arrow to a goal. `screen_to_ray` is the other way round: the line into the world
seen at a point of the screen, for picking with a pointer or a crosshair.

#### Turn it on

Ask for `Res<View>` in a system: the plugin inserts the [`View`](reference.md#view)
resource, so it is there in every game. There is nothing to add.

#### Smallest example

```rust
fn name_tag(view: Res<View>, heroes: Query<&Transform, With<Hero>>,
            mut tags: Query<&mut Transform, (With<NameTag>, Without<Hero>)>) {
    let (Ok(hero), Ok(mut tag)) = (heroes.single(), tags.single_mut()) else { return };
    // Two metres above the feet. `None`: behind the camera.
    if let Some(at) = view.world_to_screen(hero.translation + Vec3::Y * 2.0) {
        tag.translation = at.extend(tag.translation.z);
    }
}

// The other way: the place on the level under a point of the screen.
let (from, direction) = view.screen_to_ray(cursor.0); // a Vec2, (0, 0) the centre
if let Some(hit) = collision.ray(from, direction, 100.0) { /* hit.point */ }
```

#### Settings and defaults

There is nothing to set. The methods:

| Setting | Default | What it is |
|---|---|---|
| `world_to_screen(point)` | | Where a point is on screen: (0, 0) the centre, +y up, pixels. `None` behind the camera |
| `screen_to_ray(point)` | | Where the line starts (the camera) and its direction, length 1 |
| `half_size()` | | Half the screen in pixels: its top right corner, to keep an arrow at the edge |
| `eye()`, `lens()` | | Where the camera is and how it is turned; its field of view and distances |
| `View::new(&camera3d, &global_transform, &display)` | | The view from any camera, for this frame's place of one you move yourself |
| `aimed_at(&overlaps, level, reach, filter)` | | What is under the middle of the screen ([hit queries](aim.md#hit-queries-shots-and-swings)) |

#### Blender properties

None: this is set in code.

#### Example program

- [`cameras`](#the-cameras-example): a marker and a name over the character's head,
  and a ray from the screen onto the ground.
- [`targets`](aim.md#the-targets-example): the crosshair's line into the world.

#### Used in

Every example in which `.world_to_screen`, `.screen_to_ray` or `View` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `.world_to_screen` at `examples/cameras/src/lib.rs` line 418; `.screen_to_ray` at line 576; `View` at line 355 |  |
| [`debugs`](debugging.md#the-debugs-example) | `.world_to_screen` at `examples/debugs/src/script.rs` line 268; `View` at line 241 |  |
| [`display`](display.md#the-display-example) | `.world_to_screen` at `examples/display/src/lib.rs` line 267; `View` at line 243 |  |
| [`extras`](models.md#the-extras-example) | `.world_to_screen` at `examples/extras/src/lib.rs` line 397; `View` at line 396 |  |
| [`gleamway`](examples/gleamway.md) | `.world_to_screen` at `examples/gleamway/src/world.rs` line 704; `View` at line 678 |  |
| `grabs` | `.world_to_screen` at `examples/grabs/src/lib.rs` line 412; `View` at line 365 |  |
| [`lantern`](lighting.md#the-lantern-example) | `.world_to_screen` at `examples/lantern/src/lib.rs` line 439; `View` at line 413 |  |
| [`targets`](aim.md#the-targets-example) | `.screen_to_ray` at `examples/targets/src/lib.rs` line 492; `View` at line 458 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- One matrix times a point.
- `Res<View>` is the last frame's view: a marker placed from it is one frame behind
  a moving camera.
- It is the renderer's own matrix, shake and blend included, so a marker lands on the
  pixel the point was drawn at.
- `screen_to_ray` with `Collision::ray` sees the level only.
- In a game that scrolls its 2D world, give the marker `Parallax::FIXED`.

#### Guide and reference

- Guide: [Cameras: 8. A marker over a character's head](#8-a-marker-over-a-characters-head),
  [9. Picking](#9-picking-from-the-screen-into-the-world)
- Reference: [`View`](reference.md#view), [`Hit`](reference.md#hit),
  [`Parallax`](reference.md#parallax)
- Related features: [Rays](collision.md#rays), [Hit queries: shots and swings](aim.md#hit-queries-shots-and-swings),
  [Text](2d.md#text), [A scrolling 2D camera and parallax](2d.md#a-scrolling-2d-camera-and-parallax)

## The examples of this chapter

### The `cameras` example

#### What it shows

Every kind of camera the engine has: one that follows a character and stays out of a wall,
one that watches from a corner, one on a rail, first person; a glide from one to another,
a shake, a marker over the character's head and a ray from the screen onto the ground.

#### Picture

![The example cameras on screen](images/examples/cameras.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc cameras --run` |
| In a browser | `./x web cameras --run` |
| On a console | `./x ps2 cameras --release --run` |
| Its checks | `./x pc cameras --test`, `./x web cameras --test`, `./x ps2 cameras --release --test` |

#### Controls

Left stick or d-pad: walk. Right stick: look round. Triangle: the next camera. Cross:
shake. In a test and on a console a script plays the first seconds.

#### What it checks

20 checks in a run on a PC (`./x pc cameras --test`); the program prints each with `ok` or
`FAIL`:

- the follow camera keeps its distance and height in the open
- without priorities the first camera is the one in use
- the character walked behind the wall
- the camera came forward to this side of the wall
- nothing was ever between the camera and the character
- the rail camera is at the place on its rail nearest the character
- a marker put on the hat is on the hat on screen
- the ray through the marker passes through the hat
- a pick ray finds a known spot of the ground
- the right stick swings the follow camera round the character
- and turns the first-person camera
- a blend starts from the camera the view is leaving
- on the way the view is between the two, field of view and all
- the blend ends on the fixed camera
- the fixed camera has turned to the character
- a shaken camera's picture moves at once
- the shake moves the picture, no further than it may, and not the camera
- the shake has faded and the view is the camera's again
- the camera in use is the one with the highest priority
- something was drawn

The source has 5 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 285 |
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 293 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 185; `SceneId` at line 97 |
| [Aim assist](aim.md#aim-assist-1) | `FollowCamera` at `src/lib.rs` line 223 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 149 |
| [A camera that follows](#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 223; `Swing` at line 225 |
| [Fixed cameras and cameras on a rail](#fixed-cameras-and-cameras-on-a-rail) | `FixedCamera` at `src/lib.rs` line 250; `RailCamera` at line 260 |
| [A first-person camera](#a-first-person-camera) | `FirstPerson` at `src/lib.rs` line 270 |
| [Camera shake](#camera-shake) | `CameraShake` at `src/lib.rs` line 239 |
| [Several cameras and glides between them](#several-cameras-and-glides-between-them) | `CameraPriority` at `src/lib.rs` line 333; `CameraBlend` at line 233 |
| [World to screen and screen to world](#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 418; `.screen_to_ray` at line 576; `View` at line 355 |
| [The character controller](characters.md#the-character-controller-1) | `Character` at `src/lib.rs` line 211; `.walk` at line 393 |
| [Characters moved by intent](characters.md#characters-moved-by-intent) | `Character` at `src/lib.rs` line 211 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 200 |
| [Rays](collision.md#rays) | `.ray` at `src/lib.rs` line 589 |
| [Sweeps: things that move](collision.md#sweeps-things-that-move) | `.nearest` at `src/lib.rs` line 530 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 306 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 307; `GamepadButton` at line 324 |
| [A second controller](input.md#a-second-controller-1) | `Port` at `src/lib.rs` line 226 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 316; `self_play` at line 313 |
| [Baked light](lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 207 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 196; `Camera3d` at line 228 |
| [Materials](models.md#materials) | `.unlit` at `src/lib.rs` line 207 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 659 |
| [Fixed steps](time.md#fixed-steps) | `Fixed` at `src/lib.rs` line 225 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`CameraBlend`](reference.md#camerablend),
  [`CameraPriority`](reference.md#camerapriority),
  [`CameraShake`](reference.md#camerashake), [`Character`](reference.md#character),
  [`ClearColor`](reference.md#clearcolor), [`Collision`](reference.md#collision),
  [`Color`](reference.md#color), [`Controllers`](reference.md#controllers),
  [`Display`](reference.md#display), [`FirstPerson`](reference.md#firstperson),
  [`FixedCamera`](reference.md#fixedcamera),
  [`FollowCamera`](reference.md#followcamera),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Port`](reference.md#port), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad), [`RailCamera`](reference.md#railcamera),
  [`Recording`](reference.md#recording), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Swing`](reference.md#swing),
  [`Text`](reference.md#text), [`View`](reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/cameras/src/lib.rs`.

#### See also

- Guide: [Cameras](camera.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
