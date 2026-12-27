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

`examples/cameras` passes its 20 checks on a PC and in a browser. On a console 17 passed;
the causes of the other three are fixed (a stick that does not rest at zero, and an angle
the checks measured badly) and **have not been run there again yet**. Nothing here has
been timed there, and `examples/walker` has not been run there.

| Want | Add to the camera's entity | Cost |
|---|---|---|
| A camera behind the player | [`FollowCamera`](reference.md#followcamera) | a few dozen multiplications a frame; one ray if it minds the walls |
| A camera in a corner that watches | [`FixedCamera`](reference.md#fixedcamera) | next to nothing |
| A camera that slides along a line | [`RailCamera`](reference.md#railcamera) | next to nothing |
| Looking around in first person | [`FirstPerson`](reference.md#firstperson) | next to nothing |
| A shake | [`CameraShake`](reference.md#camerashake) | nothing while it is still |
| Several cameras, and a glide between them | [`CameraPriority`](reference.md#camerapriority), [`CameraBlend`](reference.md#camerablend) | one look at each camera a frame |
| A marker over a character, picking with a pointer | the [`View`](reference.md#view) resource | one matrix times a point |
| Anything that trails after something else: a drone, a pet, a floating marker, a camera of your own | [`SpringFollow`](reference.md#springfollow) on that entity ([section 8b](#8b-following-on-a-spring)) | an `exp` and a dozen multiplications each |
| A 2D picture that scrolls after the hero | [`Follow2d`](reference.md#follow2d) on any entity ([section 8c](#8c-a-2d-camera-that-follows)) | a handful of comparisons |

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
[`MoveRelativeTo(camera)`](collision.md#moving-by-intent-components) beside a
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

## 8b. Following on a spring

[`SpringFollow`](reference.md#springfollow) is not only for cameras: it moves *its own
entity* after another one. Each frame the entity's `Transform` goes towards the
target's place plus an offset, quickly while it is far and gently as it arrives.

```rust
use bevy_ps2::SpringFollow;

// A drone that hangs three and a half metres over the player.
commands.spawn((Drone, drone_mesh, SpringFollow::new(player).offset(Vec3::Y * 3.5)));

// A pet that keeps a metre and a half behind its owner, whichever way the owner faces.
commands.spawn((Pet, pet_mesh, SpringFollow::new(owner).offset(Vec3::Z * 1.5).relative()));
```

| Field | Default | Builder | |
|---|---|---|---|
| `target` | | `SpringFollow::new(entity)` | Whom to follow |
| `offset` | zero | `.offset(vec3)` | Where to be, from the target's place: along the world's axes |
| `relative` | `false` | `.relative()` | The offset turns with the target: (0, 0, 1.5) is then behind its back |
| `stiffness` | 8.0 | `.stiffness(per_second)`, `.settling(seconds)` | How hard the spring pulls. With the usual damping it is 99 % of the way after 6.6 / stiffness seconds: 0.8 s for 8. `.settling(0.3)` works the stiffness out from the time |
| `damping` | 1.0 | `.damping(ratio)` | 1 is as fast as it can go without swinging past. Below 1 it bobs about the place before it settles (0.3 is a jelly, 0 never rests); above 1 it creeps in |
| `velocity` | zero | | How fast it is moving. The engine keeps it; set it to give a push |

With a damping of 1 this is the engine's [`Spring`](reference.md#spring), the same one
the follow camera eases on: it never passes its target, and a frame of 1/25 s comes to
the same place as two of 1/50 s. Other dampings use the exact solution of the same
equation, so they too are the same at any frame rate and never blow up.

**A camera of your own.** A `Camera3d` with a `SpringFollow` and nothing else is a
camera that trails the player from a fixed side, looking the way you turned it:

```rust
commands.spawn((
    Camera3d::default(),
    SpringFollow::new(player).offset(Vec3::new(0.0, 9.0, 9.0)).settling(0.5),
    Transform::from_xyz(0.0, 9.0, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
));
```

That is all a top-down or side-on game needs. [`FollowCamera`](#1-a-camera-that-follows)
is the one for a camera the player swings round, that tilts, aims and minds the walls.

- Only the place is followed, never the rotation or the scale.
- The follower should have no parent: its `Transform` is taken as its place in the
  world. The target may be a child of something (a hand, a turret's barrel); it is
  then followed where it was at the end of the last frame.
- It runs after `Update` and after characters have walked, so it follows this frame's
  step. When the target is gone the follower stays where it is; a stopped clock moves
  nothing.
- At rest nothing is written: `Changed<Transform>` stays quiet.
- For a spring on a number of your own (a needle, a menu that slides in), the
  arithmetic is [`spring_toward`](reference.md#spring_toward).

`examples/guards` has a drone on one, and checks that it falls behind a running player
and settles over a standing one.

## 8c. A 2D camera that follows

In 2D the camera is the [`Camera2d`](2d.md#5-a-world-wider-than-the-screen) resource.
[`Follow2d`](reference.md#follow2d) moves it for you:

```rust
use bevy_ps2::Follow2d;

commands.spawn(
    Follow2d::new(hero)
        .dead_zone(48.0, 32.0)
        .speed(240.0)
        .limits(Vec2::new(320.0, 0.0), Vec2::new(LEVEL_WIDTH - 320.0, 0.0)),
);
```

The component goes on any entity, one of its own will do; that entity is not moved,
the `Camera2d` is.

| Field | Default | Builder | |
|---|---|---|---|
| `target` | | `Follow2d::new(entity)` | Whom to keep in view: its `Transform`, in the 2D world's pixels |
| `dead_zone` | zero | `.dead_zone(half_width, half_height)` | Half the size of a box in the middle of the screen. While the target stays inside it the picture stands still; when it leaves, the picture scrolls just enough to keep it at the edge |
| `speed` | without end | `.speed(pixels_a_second)` | The fastest the picture scrolls. A target that is faster gets ahead, and the camera catches up when it slows down |
| `limits` | none | `.limits(low, high)` | The lowest and highest place of the camera: the level's edges, less half a screen. For a limit on one axis only, give the same number twice on the other |
| `offset` | zero | `.offset(x, y)` | Where on the screen the target is kept, from the middle: (0, −60) keeps the hero below the middle, to show more of what is above |

**Why a dead zone.** A camera glued to the hero moves the whole screen with every
step, and a hero that turns round on the spot makes the world twitch. With a box of a
few dozen pixels the hero moves and the world stands still until it matters.

- Without a `speed` the target never leaves its box. With one, a fall or a dash can
  outrun the camera for a moment, which reads as speed.
- The camera's position may come to a part of a pixel; everything 2D is drawn on
  whole pixels all the same ([2D games](2d.md#5-a-world-wider-than-the-screen)).
- A HUD stays put with `Parallax::FIXED`, as with a camera you move yourself.
- Remove the component (or despawn its entity) to move `Camera2d` yourself again: for
  a cutscene, a room transition.
- `follow.step(camera, target, seconds)` is the arithmetic alone, for a camera you
  keep somewhere else.

`examples/guards` scrolls its radar with one: the player's blip is kept bottom right
with `offset`, in a dead zone of 9 pixels.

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
- `SpringFollow` and `Follow2d` are a job each, and only in a game that uses them:
  one pass over their entities, no question to the level.
- `CameraShake` and `CameraBlend` add one job that looks at every camera once a frame,
  after transforms have been passed down. A game with neither does not have that job.
- Cameras are placed after `Update` and before transforms are passed down, with the
  [tweens](time.md). A system of yours that must see this frame's camera goes in
  `PostUpdate`, after `TransformSystems::Propagate`; one in `Update` sees last
  frame's, which is what "walk away from the camera" wants.
- The picture always fills the screen. Its shape is 4:3, or 16:9 for a game that asks
  for it ([Display options](display.md#4-a-wide-screen)); the cameras need no change.
- A stick that nobody touches does not rest at zero: on the console `examples/cameras`
  was run on it read (0.03, 0.04), which turned the first-person camera by 4 degrees a
  second. Set a [dead zone](input.md#a-dead-zone-for-the-sticks), as the example does.
- What a camera costs on a console has not been measured.
