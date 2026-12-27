# Fixed, rail and first-person cameras, shake and glides

The other cameras: one that stands still or runs on a rail, one in the player's eyes,
a shake for any of them, several cameras with glides between them, and finding where a
point of the world is on the screen. The `cameras` example shows them all.

## Fixed cameras and cameras on a rail

Two cameras for when the designer, not the player, decides where the picture is taken
from. A [`FixedCamera`](../reference.md#fixedcamera) stays where its `Transform` puts it
and turns to look at its target: a camera in a corner that watches. A
[`RailCamera`](../reference.md#railcamera) moves along a line through a few points, to the
place on the line nearest its target, and looks at it: a corridor, a street seen from
the side, a boss room.

### The smallest of each

Both are in `examples/cameras`, with their places as constants at the top of the file:

From `examples/cameras/src/lib.rs`, lines 76-83:

```rust
/// Where the fixed camera is.
const CORNER: Vec3 = Vec3::new(-8.0, 5.0, -8.0);
/// The rail camera's rail.
const RAIL: [Vec3; 3] = [
    Vec3::new(-10.0, 5.0, -9.0),
    Vec3::new(0.0, 6.0, -11.0),
    Vec3::new(10.0, 5.0, -9.0),
];
```

From `examples/cameras/src/lib.rs`, lines 256-278:

```rust
    // 2. The fixed camera in a corner: a narrower view, so the blend changes that too.
    let fixed = commands
        .spawn((
            Camera3d {
                fov_degrees: 40.0,
                ..lens
            },
            FixedCamera::new(player),
            glide,
            CameraShake::default(),
            Transform::from_translation(CORNER),
        ))
        .id();
    // 3. The rail camera.
    let rail = commands
        .spawn((
            lens,
            RailCamera::new(player, &RAIL),
            glide,
            CameraShake::default(),
            Transform::from_translation(RAIL[0]),
        ))
        .id();
```

- `FixedCamera::new(player)`: each frame the engine turns this entity to look at a
  point one metre (`look_height`) above the player's origin. It never moves it: the
  `Transform` you gave is its place for good, unless you change it.
- `RailCamera::new(player, &RAIL)`: the rail goes through these points in order, as
  straight pieces. Each frame the engine finds the place on the rail that is nearest to
  the player, moves the camera part of the way there (`speed`, as the follow camera's)
  and turns it to the player.
- The rail camera's `Transform` is where it starts: on the rail's first point here.

A camera that neither moves nor turns needs nothing from this chapter: a `Camera3d` with
a `Transform::from_xyz(..).looking_at(..)` is one.

![The wall and the character seen from a high corner, small in a narrow view](../images/camera/fixed.png)
*`cameras` at frame 425: the fixed camera in the corner, with its 40 degree lens.*

![The character in front of the wall, seen from above and behind the wall's far side](../images/camera/rail.png)
*The rail camera of `cameras` (the script changed to go to it instead of the fixed one).*

### A bigger use: watching a gate open

`examples/gleamway` has a fixed camera that watches its gate, not the player. It is
spawned with the level and waits with a low priority (see
[Several cameras and glides between them](#several-cameras-and-glides-between-them)):

From `examples/gleamway/src/world.rs`, lines 435-448:

```rust
        commands.spawn((
            GateCamera,
            Camera3d {
                fov_degrees: 45.0,
                near: 0.5,
                far: 80.0,
            },
            FixedCamera::new(gate),
            CameraBlend::new(0.7).ease(Ease::CubicInOut),
            CameraPriority(0),
            Delay::new(GATE_WATCHED),
            Transform::from_xyz(4.5, 3.2, -2.5),
            ChildOf(root),
        ));
```

The target can be any entity with a `Transform`, here the gate. `ChildOf(root)` makes the
camera part of the level, so it goes when the level goes.

### Cameras and rails from a Blender level

There are no Blender properties for cameras. What a level brings is this:

- **A camera.** The first camera object of a scene becomes an entity with a `Camera3d`:
  its field of view and its clip distances come from Blender, its `Transform` is the
  object's. The converter (`tools/gltf2scene.py`, where it reads `node["camera"]`)
  carries over perspective cameras only and prints a note for any other kind;
  `Scenes::spawn_under` in `crates/bevy_ps2/src/scene.rs` gives the `Camera3d` to the
  first one and to no other. So a still camera placed in Blender works with no code.
- **To make it watch or follow**, find that entity (a `Query<Entity, With<Camera3d>>`,
  or by its `Name`, which is the object's name in Blender) and insert a `FixedCamera`
  or a `FollowCamera` on it. No example does this yet; the examples that load a level
  take the level's camera out of use and spawn their own
  ([A level from Blender brings a camera of its own](#a-level-from-blender-brings-a-camera-of-its-own)).
- **A rail** is not read from a level by the engine. A game can do it: put a few empty
  objects along the rail in Blender, read their places after loading
  (`Scenes::objects(scene)` gives every object's name and its `Transform` relative to
  its parent, so leave those empties without a parent), and hand the
  places to `RailCamera::new` in the order of their names. No example does this yet.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `FixedCamera::new(target)` | | Whom it watches |
| `look_height` (both) | 1 | It looks at a point this far above the target's origin |
| `RailCamera::new(target, &points)` | | A rail through these points in order |
| `speed` (rail) | 5 | How quickly it goes to its place on the rail, as the follow camera's; 0 is no easing |
| `RailCamera::POINTS` | 8 | The most points a rail holds; more are left out |
| `points()`, `nearest(point)` | | The rail; the place on it nearest to a point |

### Try changing

All in `examples/cameras/src/lib.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| `fov_degrees: 40.0,` to `fov_degrees: 60.0,` (the fixed camera's lens) | The corner camera sees as wide as the others, so the character is smaller in its picture and the glide no longer zooms | 2 fail: "on the way the view is between the two, field of view and all", "the blend ends on the fixed camera"; 18 pass |
| `(cameras.current + 1) %` to `(cameras.current + 2) %` in `direct` | The script (and △) goes from the follow camera to the rail camera: the picture of the rail above | 5 fail, all about the fixed camera: "on the way the view is between the two, field of view and all", "the blend ends on the fixed camera", "the shake moves the picture, no further than it may, and not the camera", "the shake has faded and the view is the camera's again", "the camera in use is the one with the highest priority"; 15 pass |
| `FixedCamera::new(player),` to `FixedCamera { look_height: 3.0, ..FixedCamera::new(player) },` | The camera looks at a point 3 m above the feet, so the character is in the lower part of the picture (`enlist_fixed` in `crates/bevy_ps2/src/camera.rs`) | "the fixed camera has turned to the character" fails: it expects the camera to look at the point 1 m up |
| `RailCamera::new(player, &RAIL),` to `RailCamera::new(player, &RAIL[..1]),` | A rail of one point: the camera stands on it and only turns, like a fixed camera (`RailCamera::nearest` gives that point for every place) | "the rail camera is at the place on its rail nearest the character" still passes: it asks `nearest` too |
| Take `Transform::from_translation(RAIL[0]),` out of the rail camera | It starts at (0, 0, 0), the `Transform` every camera gets if none is given, and slides up to its rail in the first second (`enlist_rail`: it closes a share of the gap each frame) | By frame 250 it is in place: the rail check still passes |
| A ninth point in `RAIL` | Nothing: `RailCamera::new` keeps the first eight (`RailCamera::POINTS`) and leaves the rest out without a message | No check looks at this |

Rows that name a function were read from the code; every other row was run.

### Common mistakes

- **The fixed camera looks at the feet (or over the head).** It looks one metre above
  the target's origin. Set `look_height` for a target that is taller, shorter, or whose
  origin is at its middle.
- **The rail camera cuts corners or jumps.** The camera goes to the *nearest* place on
  the rail. Where a rail bends back on itself, the nearest place can jump from one piece
  to another as the player walks; keep rails gentle, and roughly alongside the path the
  player takes.
- **The last points of a long rail are ignored.** A rail holds eight points; more are
  left out without a message.
- **The rail camera flies in at the start.** It started somewhere else than on the
  rail: give it `Transform::from_translation(rail[0])`, or the place nearest the player.
- **The picture is still the other camera's.** Spawning a camera does not put it in
  use: see [Several cameras and glides between them](#several-cameras-and-glides-between-them).

### Used in

Every example in which `FixedCamera` or `RailCamera` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `FixedCamera` at `examples/cameras/src/lib.rs` line 263; `RailCamera` at line 273 | A camera that watches from a corner with a narrower lens, and one that slides along three points |
| [`gleamway`](../examples/gleamway.md) | `FixedCamera` at `examples/gleamway/src/world.rs` line 442 | Watches the gate sink when enough glints are found, then gives the view back |

### What it costs

- Console status: **run on a real PlayStation 2** (17 of the 20 checks of
  [`cameras`](#the-cameras-example) passed; the rest are fixed and not run there again
  yet); not timed there.
- Next to nothing a frame; nothing is allocated. A rail is eight points kept inside the
  component.
- Cameras that are not in use still watch and slide, so they are in place when their
  turn comes.

## A first-person camera

Looking around through the character's eyes. [`FirstPerson`](../reference.md#firstperson)
turns its entity to a `yaw` (left and right) and a `pitch` (up and down), which a
controller's right stick changes. Where the camera *is* stays yours: the simplest way
is to make it a child of the player, at the height of the eyes.

### The smallest first-person camera

From `examples/cameras/src/lib.rs`, lines 279-289:

```rust
    // 4. First person: a child of the character, at its eyes.
    let first = commands
        .spawn((
            lens,
            FirstPerson::new(Port::ONE),
            glide,
            CameraShake::default(),
            Transform::from_xyz(0.0, 1.6, 0.0),
            ChildOf(player),
        ))
        .id();
```

- `FirstPerson::new(Port::ONE)`: looks along −z, level, and is turned by the right
  stick of the controller in port 1.
- `Transform::from_xyz(0.0, 1.6, 0.0)` with `ChildOf(player)`: the camera is 1.6 m above
  the player's feet and goes wherever the player goes. The engine sets only the
  rotation of this `Transform`, never its place.
- `lens` has `near: 0.3`. In first person things come close to the camera; a small
  `near` keeps a wall you stand against from being cut open.

![Ground, sky and the dark end of the wall, seen from the character's eyes](../images/camera/first-person.png)
*The first-person camera of `cameras` (the script changed to go to it), turned towards
the wall by the stick: the character is not in its own picture, and the marker is off
the screen because the hat is behind the camera.*

**Do not turn the player itself** while its child, the camera, is turned by
`FirstPerson`: the camera would turn twice. Walk the way the camera looks instead.
`FirstPerson` has `forward()` and `right()` for that: the way it looks along the ground
and the way to its right, both of length 1. Multiply them by the left stick's `y` and
`x`. `examples/cameras` does the same from the [`View`](#world-to-screen-and-screen-to-world),
so that one piece of code serves all four of its cameras:

From `examples/cameras/src/lib.rs`, lines 400-407:

```rust
        // "Up" on the stick is the way the picture looks, along the ground.
        let eye = view.eye();
        let away = (eye.rotation * Vec3::NEG_Z)
            .with_y(0.0)
            .try_normalize()
            .unwrap_or(Vec3::NEG_Z);
        let right = Vec3::new(-away.z, 0.0, away.x);
        velocity = (away * stick.y + right * stick.x).clamp_length_max(1.0) * SPEED;
```

`pitch_limit` (1.4 radians, 80°) is how far it looks up and down; `invert` makes stick
up look down; `turn_speed` is radians a second at full stick. With `stick: None` the
engine only applies `yaw` and `pitch`, and you change them: `look.turn(stick, seconds)`
does what the stick would, for a game that reads the stick through an
[action map](../input.md) or turns the view from a mouse of its own.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `yaw` | 0 | Radians about the upright axis: 0 looks along −z, more turns left |
| `pitch` | 0 | Radians above the horizon (below, if negative) |
| `stick` | the port given | The controller whose right stick looks around; `None`: the game sets `yaw` and `pitch` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `pitch_limit` | 1.4 | The furthest it looks up and down, radians (80°) |
| `invert` | `false` | Stick up looks down |
| `turn(stick, seconds)` | | Does what the stick would, for a game that drives it |
| `rotation()` | | The rotation that looks this way |
| `forward()`, `right()` | | The way it looks along the ground, length 1, for walking |

### Try changing

All in `examples/cameras/src/lib.rs`. To look through this camera, run
`./x pc cameras --run` and press △ (F) three times.

| Change | What you see | What the checks report |
|---|---|---|
| `(cameras.current + 1) %` to `(cameras.current + 3) %` in `direct` | The script (and △) goes straight to first person: the picture above | Only the picture was run. Read from `checks`: the same five checks about the fixed camera fail as when the script goes to the rail camera |
| `FirstPerson::new(Port::ONE),` to `FirstPerson { turn_speed: 1.0, ..FirstPerson::new(Port::ONE) },` | Looking round is slower: 1 radian a second at full stick | "and turns the first-person camera" fails (the 40 frames of stick no longer turn it a whole radian); 19 pass |
| The same with `invert: true` | Stick up looks down (`FirstPerson::turn`) | The script pushes the stick sideways only (`direct`), so no check changes |
| The same with `stick: None` | Nothing turns it: the engine only applies `yaw` and `pitch` (`Frame::stick` gives zero for no port) | "and turns the first-person camera" fails |
| `Transform::from_xyz(0.0, 1.6, 0.0)` to `Transform::from_xyz(0.0, 0.4, 0.0)` | The view is from knee height: the place is yours, the engine sets only the rotation (`enlist_first_person`) | No check looks at the height of the eyes |
| Take `ChildOf(player),` out | The camera stays at (0, 1.6, 0) in the world and only turns: nothing moves it (`enlist_first_person`) | "and turns the first-person camera" looks at the rotation only, which still changes |

Rows that name a function were read from the code; every other row was run.

### Common mistakes

- **The view turns twice as fast as it should, or the world spins.** The player entity
  is being turned too, and the camera is its child. Turn only the `FirstPerson`.
- **The player's own body fills the picture.** The camera is inside the player's mesh.
  Put the camera in front of the face, or mark the body
  [`Hidden`](../models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) while this camera is in use.
- **Walls are cut open when you stand against them.** The lens's `near` is larger than
  the distance from the eyes to the wall. Make `near` smaller than the character's
  radius.
- **The camera looks the right way but does not move.** `FirstPerson` only turns. Make
  the camera a child of the player, or move its `Transform` yourself.
- **Stick up looks up and the player wanted a plane's stick.** Set `invert`.

### Used in

Every example in which `FirstPerson` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `FirstPerson` at `examples/cameras/src/lib.rs` line 283 | A camera at the character's eyes, the fourth of its cameras |

### What it costs

- Console status: **run on a real PlayStation 2** (17 of the 20 checks of
  [`cameras`](#the-cameras-example) passed; the rest are fixed and not run there again
  yet); not timed there.
- Next to nothing a frame.
- It turns the camera only. Moving the player is the game's (or a
  [`MoveIntent`](../characters/intent.md#characters-moved-by-intent) with
  `MoveRelativeTo(camera)`, which reads its `yaw`).
- `view.screen_to_ray(Vec2::ZERO)` is what the middle of the screen looks at: the line
  of a shot (see [World to screen and screen to world](#world-to-screen-and-screen-to-world)).

## Camera shake

A shake of the picture when something hits, lands or explodes. The game adds "trauma";
the trauma fades by itself; the picture moves by the *square* of it. So a little trauma
is a tremble and a lot is a jolt, and two hits close together are felt as more than one.

### The smallest shake

Put a [`CameraShake`](../reference.md#camerashake) on a camera's entity
(`CameraShake::default()` beside the `Camera3d` when you spawn it), and when something
happens, call `add`.
`examples/cameras` shakes when ✕ is pressed:

From `examples/cameras/src/lib.rs`, lines 338-359:

```rust
    } else if let Some(gamepad) = gamepads.iter().next() {
        next = gamepad.just_pressed(GamepadButton::North);
        if gamepad.just_pressed(GamepadButton::South) {
            shake = 0.6;
        }
    }
    // ...
    if shake > 0.0 {
        // Each camera has a shake of its own; only the one in use shows.
        for mut each in &mut shakes {
            each.add(shake);
        }
    }
```

`shakes` is a `Query<&mut CameraShake>`. The loop adds 0.6 to the trauma of every
camera's shake (1.0 is the most there is; `add` stops there). The example shakes all
four because any of them may be the one in use; a game with one camera has one.

`examples/gleamway` shakes when its gate starts to sink:

From `examples/gleamway/src/world.rs`, lines 762-765:

```rust
    audio.play(sounds.gate, 255);
    for mut shake in &mut shakes {
        shake.add(0.45);
    }
```

### How it works

`trauma` fades by `decay` (0.8) a second, so a full shake is gone in a little over a
second. `offset` (0.3 m) and `turn` (0.05 radians, about 3°) are how far the picture
moves and turns at full trauma; `speed` (15) is how many wobbles a second.

The shake is put on top of the picture, not into the camera: the camera's `Transform`
does not change. So a follow camera goes on as if nothing had happened, and a camera you
place yourself needs no "un-shake". The picture is shaken only while that camera is the
one in use, but every shake fades whether its camera is in use or not, so a camera that
takes over later does not bring an old shake with it.

The wobble is worked out from the time alone, with integer arithmetic: it is the same on
every platform and in every run, and it does not use the game's
[`Rng`](../time/tweens.md#random-numbers-that-repeat). When the trauma reaches 0 the wobble starts
from the same place again, so the same hit always shakes the same way.

[`View`](#world-to-screen-and-screen-to-world) includes the shake, so a marker placed
with `world_to_screen` shakes with the world and stays on its character.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `trauma` | 0 | How hard it shakes now, 0 to 1 |
| `decay` | 0.8 | Trauma lost each second |
| `offset` | 0.3 | Metres it moves sideways and up at full trauma |
| `turn` | 0.05 | Radians it turns at full trauma |
| `speed` | 15 | Wobbles a second |
| `add(amount)` | | Shakes harder |
| `shaking()`, `now()` | | Whether it shakes; the movement and turn at this moment |

### Try changing

All in `examples/cameras/src/lib.rs`. In the script the shake is `shake = 1.0;` at
frame 430; in your hands it is `shake = 0.6;` on ✕ (Space).

| Change | What you see | What the checks report |
|---|---|---|
| `shake = 1.0;` to `shake = 0.3;` (the script's) | A tremble: the program prints "the shake moved the view by up to 0.030 m", where it was 0.335 m. Trauma 0.3 moves the picture by 0.3 × 0.3 = 0.09 of what it may | "the shake moves the picture, no further than it may, and not the camera" fails (it wants more than 5 cm); 19 pass |
| `shake = 0.6;` to `shake = 0.2;` (the player's, on ✕) | ✕ can hardly be seen: 0.04 of `offset`, about a centimetre (`CameraShake::now`) | The script does not press ✕ (`direct`): no check changes |
| Give the fixed camera a slower fade: `let mut slow = CameraShake::default(); slow.decay = 0.2;` and spawn `slow` | The shake lasts five seconds, not a second and a quarter (`CameraShake::tick` takes `decay` off the trauma each second) | "the shake has faded and the view is the camera's again" fails: it looks 130 frames after the hit |
| The same with `slow.offset = 1.0;` | The picture is thrown about three times as far: the movement is `offset` times the square of the trauma (`CameraShake::now`) | "the shake moves the picture, no further than it may, and not the camera" fails: it allows 0.43 m, and 0.335 m at 0.3 becomes about 1.1 m |
| `each.add(shake);` written twice | The script's 1.0 stays 1.0 (`CameraShake::add` stops at 1); ✕ now gives 1.0, not 0.6 | No check changes |
| `CameraBlend::new(1.0)` to `CameraBlend::new(3.0)` | The shake arrives while the view is still gliding to the corner: the blended view is shaken | 2 fail: "the blend ends on the fixed camera", "the shake moves the picture, no further than it may, and not the camera"; 18 pass |

Rows that name a function were read from the code; every other row was run.

`CameraShake` and `RailCamera` have a private field each, so the `..CameraShake::default()`
way of writing a changed copy does not compile for them: make one, then set its fields.

### Common mistakes

- **Nothing shakes.** The camera in use has no `CameraShake`, or `add` was called on
  another camera's. Shake them all, as the example does, or the one in use.
- **A small hit cannot be seen.** The picture moves by the square of the trauma: 0.2
  moves it by a twenty-fifth of `offset`. Add more, or raise `offset`.
- **The shake never stops.** Something calls `add` every frame (a collision that lasts,
  not one that started). Call it once, on the frame of the hit.
- **You tried to undo the shake by setting the camera's `Transform`.** There is nothing
  to undo: the `Transform` was never changed.

### Used in

Every example in which `CameraShake` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `CameraShake` at `examples/cameras/src/lib.rs` line 252 | One on each of the four cameras; ✕ adds 0.6 to all, and the checks measure how far the picture moved |
| [`gleamway`](../examples/gleamway.md) | `CameraShake` at `examples/gleamway/src/world.rs` line 378 | On the follow camera: 0.45 when the gate starts to sink |

### What it costs

- Console status: **run on a real PlayStation 2** (17 of the 20 checks of
  [`cameras`](#the-cameras-example) passed; the rest are fixed and not run there again
  yet); not timed there.
- Nothing while it is still. `CameraShake` and `CameraBlend` share one job that looks
  at every camera once a frame, after transforms have been passed down. A game with
  neither does not have that job.
- A shake goes well with [rumble](../input/more.md#rumble) on the same hit.

## Several cameras and glides between them

A game often has more than one camera: the one behind the player, one over a door for a
moment, one for a conversation. Only one draws the picture. You choose it with a number,
and you can ask for a glide instead of a cut.

### Choosing the camera in use

With more than one `Camera3d`, the picture is drawn from the one with the highest
[`CameraPriority`](../reference.md#camerapriority). A camera without one counts as 0;
among equals, the camera that was made first wins. That is why the follow camera of
`examples/cameras`, spawned first, is the one in use at the start though no camera has a
priority yet. △ goes to the next:

From `examples/cameras/src/lib.rs`, lines 344-353:

```rust
    if next {
        // The one in use gets the higher number; the one it was goes back to 0.
        commands
            .entity(cameras.all[cameras.current])
            .insert(CameraPriority(0));
        cameras.current = (cameras.current + 1) % cameras.all.len();
        commands
            .entity(cameras.all[cameras.current])
            .insert(CameraPriority(1));
    }
```

`cameras.all` is the example's own list of its four camera entities. Inserting a
component that is already there replaces it, so this is "set the number".

Cameras that are not in use still follow, watch and slide, so they are in place when
their turn comes.

### A glide instead of a cut

Give a camera a [`CameraBlend`](../reference.md#camerablend) and the view **glides** to it
when it takes over, instead of cutting: place, direction, field of view and the near and
far distances all move over. In `examples/cameras` every camera carries the same one,
`let glide = CameraBlend::new(1.0);` (one second), spawned beside each `Camera3d`.

![The character and the wall from a place between the follow camera's and the corner](../images/camera/blend.png)
*`cameras` at frame 332, twelve frames into the glide from the follow camera to the
fixed one. The line of help already names the camera the view is going to.*

- The blend belongs to the camera the view is going **to**.
- Both cameras keep moving while it runs: the view glides from where the old camera is
  *now* to where the new one is *now*.
- The curve is `Ease::QuadraticInOut` (slow at both ends) unless `.ease(..)` sets
  another. The curves are the [tweens'](../time/tweens.md#tweens); one that overshoots
  (`Ease::BackOut`) makes the camera overshoot.
- The first frame of a blend shows the start, as a tween does.
- If another camera takes over while a blend is running, the new blend starts from the
  view as it was at that moment, standing still.

### A bigger use: over to the gate and back

`examples/gleamway` cuts over to its gate camera (a `FixedCamera`, quoted in
[A bigger use: watching a gate open](#a-bigger-use-watching-a-gate-open)) by raising its number, and
gives the view back when a timer on the same entity runs out:

From `examples/gleamway/src/world.rs`, lines 766-771:

```rust
    // Cut over to the camera at the gate (it glides: it has a `CameraBlend`), and back
    // when its delay is over (`tidy`).
    for (mut priority, mut delay) in &mut watchers {
        priority.0 = 2;
        delay.restart();
    }
```

From `examples/gleamway/src/world.rs`, lines 822-826:

```rust
    for (mut priority, delay) in &mut watchers {
        if delay.just_finished() && priority.0 != 0 {
            priority.0 = 0;
        }
    }
```

The gate camera's own blend (0.7 s, `Ease::CubicInOut`) is used on the way there; the
follow camera's (`CameraBlend::new(0.6)`) on the way back.

### A level from Blender brings a camera of its own

A level made in Blender usually has a camera object, and the loader gives it a
`Camera3d` (see [Cameras and rails from a Blender level](#cameras-and-rails-from-a-blender-level)).
It is made when the
level is spawned, so it may well be "the camera made first". Either take it out of use:

From `examples/hopper/src/lib.rs`, lines 268-277:

```rust
/// The level brings a camera of its own (handy for looking at it in Blender); the game
/// uses the one that follows the hopper.
fn one_camera(
    mut commands: Commands,
    level_cameras: Query<Entity, (With<Camera3d>, Without<FollowCamera>)>,
) {
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
}
```

(`Without<FollowCamera>` spares the game's own camera. The system runs every frame, so it also
catches the camera that comes back when the level is spawned again.) Or give your own camera
a `CameraPriority` above 0, as `gleamway` does with `CameraPriority(1)` on its follow camera.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `CameraPriority(number)` | 0 without one | The camera with the highest number draws the picture; among equals, the one made first. The number may be negative |
| `CameraBlend::new(seconds)` | | How long the glide to this camera takes |
| `ease` | `Ease::QuadraticInOut` | The curve of the glide; `.ease(ease)` sets another |

### Try changing

All in `examples/cameras/src/lib.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| `.insert(CameraPriority(1));` to `.insert(CameraPriority(0));` in `direct` | △ changes the name in the line of help but not the picture: all four cameras count as 0, and the follow camera was made first | 5 fail: "on the way the view is between the two, field of view and all", "the blend ends on the fixed camera", "the shake moves the picture, no further than it may, and not the camera", "the shake has faded and the view is the camera's again", "the camera in use is the one with the highest priority"; 15 pass |
| `CameraBlend::new(1.0)` to `CameraBlend::new(3.0)` | Every change of camera is a slow glide of three seconds | 2 fail: "the blend ends on the fixed camera" (it is not there yet at frame 430), "the shake moves the picture, no further than it may, and not the camera"; 18 pass |
| `CameraBlend::new(1.0)` to `CameraBlend::new(0.0)` | Every change of camera is a cut | 2 fail: "a blend starts from the camera the view is leaving", "on the way the view is between the two, field of view and all"; 18 pass |
| `(cameras.current + 1) %` to `(cameras.current + 2) %` | △ skips a camera: follow, rail, follow, rail | 5 fail, the same five as in the first row; 15 pass |
| `fov_degrees: 40.0,` to `fov_degrees: 60.0,` | The glide to the corner moves and turns but no longer zooms | 2 fail: "on the way the view is between the two, field of view and all", "the blend ends on the fixed camera" (both look at the field of view); 18 pass |
| Take `glide,` out of the fixed camera only | The view cuts to the corner and glides back out of it: the blend belongs to the camera the view goes to (`rig` in `crates/bevy_ps2/src/camera.rs`) | Read from `checks`: the same two as with `CameraBlend::new(0.0)` |

Rows that name a function were read from the code; every other row was run.

### Common mistakes

- **The picture is the level's camera, not yours.** The level's camera was made first
  and both count as 0. Remove its `Camera3d` or give yours a `CameraPriority` above 0.
- **The view cuts where a glide was wanted.** The `CameraBlend` is on the camera the
  view leaves. Put it on the camera the view goes *to*.
- **The glide back is a cut.** Each direction uses the blend of the camera it goes to:
  both cameras need one.
- **Two cameras were given the same high number.** Among equals the one made first
  wins, whichever was raised last. Lower the old one when you raise the new one, as the
  example does.
- **The very first picture is not blended.** There is nothing to glide from: a blend
  needs a camera that was in use before.

### Used in

Every example in which `CameraPriority`, `CameraBlend` or `Ease` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `CameraPriority` at `examples/cameras/src/lib.rs` line 348; `CameraBlend` at line 246 | Four cameras; △ gives the next one priority 1, and the view glides to it in a second |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `CameraPriority` at `examples/debugs/src/script.rs` line 248 | Checks that the engine's fly camera takes over with `CameraPriority(i32::MAX)`, the highest there is |
| [`gleamway`](../examples/gleamway.md) | `CameraPriority` at `examples/gleamway/src/demo.rs` line 545; `CameraBlend` at `examples/gleamway/src/world.rs` line 380; `Ease` at line 443 | The follow camera has priority 1, above the level's own camera; the gate camera is raised to 2 for a moment and glides both ways |
| [`tweens`](../time/tweens.md#the-tweens-example) | `Ease` at `examples/tweens/src/lib.rs` line 59 | Shows every curve side by side (for tweens; a blend takes the same ones) |

### What it costs

- Console status: **run on a real PlayStation 2** (17 of the 20 checks of
  [`cameras`](#the-cameras-example) passed; the rest are fixed and not run there again
  yet); not timed there.
- One look at each camera a frame, after transforms have been passed down. That job is
  there only in a game with a `CameraBlend` or a `CameraShake`; with priorities alone
  the renderer picks the camera as it always does.
- Cameras that are not in use still follow, watch and slide: four cameras cost four
  cameras' worth of placing (very little), and a follow camera with `walls` still asks
  the level its question.
- One picture: [split screen is not built](../camera.md#split-screen-not-yet).

## World to screen and screen to world

Two questions a game asks about its picture. "Where on the screen is this point of the
world?", to put a name over a character's head or an arrow at a goal. And the other way
round: "what in the world is under this point of the screen?", to pick with a pointer or
shoot along a crosshair.

The [`View`](../reference.md#view) resource answers both. It is the viewpoint the last
frame was drawn from, and the plugin puts it in every game: ask for `Res<View>` in a
system and it is there.

### A marker over a character's head

`world_to_screen` turns a point of the world into the 2D coordinates of
[`Quad`](../reference.md#quad), [`Sprite`](../reference.md#sprite) and
[`Text`](../reference.md#text): (0, 0) is the centre of the screen, +y is up, one unit is
one pixel. `examples/cameras` spawns a small square and a name in 2D:

From `examples/cameras/src/lib.rs`, lines 295-308:

```rust
    // 2D: the marker and the name over the head, and a line of help.
    commands.spawn((
        Mark,
        Quad {
            size: Vec2::splat(MARK_SIZE),
            color: MARK_COLOR,
        },
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
    commands.spawn((
        NameTag,
        Text::new("HERO", 1, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
```

and moves both every frame to where the character's hat is on screen:

From `examples/cameras/src/lib.rs`, lines 418-439:

```rust
/// Puts the marker on the hat and the name above it: where the hat was drawn last
/// frame is where [`View`] says its middle is.
#[allow(clippy::type_complexity)]
fn mark(
    view: Res<View>,
    mut story: ResMut<Story>,
    players: Query<&Transform, With<Player>>,
    mut marks: Query<&mut Transform, (With<Mark>, Without<Player>, Without<NameTag>)>,
    mut tags: Query<&mut Transform, (With<NameTag>, Without<Player>, Without<Mark>)>,
) {
    let (Ok(player), Ok(mut mark), Ok(mut tag)) =
        (players.single(), marks.single_mut(), tags.single_mut())
    else {
        return;
    };
    // Behind the camera (in first person the hat is): off the screen with both.
    let at = view.world_to_screen(player.translation + HAT);
    story.mark = at;
    let at = at.unwrap_or(Vec2::splat(10_000.0));
    mark.translation = at.extend(mark.translation.z);
    tag.translation = (at + Vec2::Y * 14.0).extend(tag.translation.z);
}
```

- `player.translation + HAT` is the point of the world: the feet plus 1.45 m up.
- `world_to_screen` gives `Some(place)` or `None`. `None` means the point is behind the
  camera, or nearer to it than the lens's `near` distance: it is not in the picture and
  has no place. The example then sends both far off the screen (`10_000`).
- `at.extend(mark.translation.z)` keeps the marker's own z, which in 2D is its layer
  (what is drawn over what).
- The name goes 14 pixels above the marker. Pixels, not metres: the name stays the same
  size however far the character is.
- `story.mark = at` only remembers the place for the checks.

It is the renderer's own matrix, shake and blend included, so the marker lands on the
pixel the point was drawn at. The example reads the picture back to check that the
marker's pixels are in the middle of the hat's.

Three things to know:

- `Res<View>` is the **last** frame's view. While the camera moves, a marker placed
  from it is one frame behind the world; at 50 frames a second that is hard to see. For
  this frame's place of a camera you move yourself, make a view from it:
  `View::new(&camera3d, &global_transform, &display)`.
- A point off to the side still has a place, outside the screen. `view.half_size()` is
  the screen's top right corner, to keep an arrow at the edge:
  `at.clamp(-view.half_size(), view.half_size())`.
- A game that scrolls its 2D world with
  [`Camera2d`](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) gives the marker
  `Parallax::FIXED`, so that it stays where it is put on the screen.

`examples/gleamway` uses the same call for a "+1" that appears where a glint was picked
up; there, a point that is not in the picture simply gets no "+1":

From `examples/gleamway/src/world.rs`, lines 720-729:

```rust
        if let Some(on_screen) = view.world_to_screen(at.translation()) {
            let from = on_screen.extend(Z_HUD);
            commands.spawn((
                Popup,
                Session,
                Text::new("+1", 2, GOLD),
                Tween::translate(from, from - Vec3::Y * 40.0, 0.6).ease(Ease::QuadraticOut),
                Delay::new(0.6),
            ));
        }
```

Many examples use it in their checks, to find the pixel of the picture where a thing
should be. The 2D coordinates have their zero in the middle and +y up; the pixels of a
picture count from the top left corner, downwards:

From `examples/extras/src/lib.rs`, lines 395-402:

```rust
/// A point of the world as a pixel of the picture, if it is on the screen.
fn pixel_at(view: &View, snap: &Snapshot, point: Vec3) -> Option<u32> {
    let at = view.world_to_screen(point)?;
    let half = view.half_size();
    let (x, y) = (half.x + at.x, half.y - at.y);
    (x >= 0.0 && y >= 0.0 && x < half.x * 2.0 && y < half.y * 2.0)
        .then(|| snap.pixel(x as u32, y as u32) & 0xFF_FFFF)
}
```

### Picking: from the screen into the world

`screen_to_ray` is the other way round: the line into the world that is seen at a point
of the screen. It gives two things: where the line starts (the camera's own place) and
its direction, of length 1. Hand both to [`Collision::ray`](../collision.md#rays) to find
what the line hits. The checks of `examples/cameras` do it for a known spot of the
ground:

From `examples/cameras/src/lib.rs`, lines 613-618:

```rust
        // Picking: a ray through where a spot of the ground is on screen hits the
        // ground there.
        let hit = view.world_to_screen(SPOT).and_then(|at| {
            let (origin, direction) = view.screen_to_ray(at);
            collision.ray(origin, direction, 50.0)
        });
```

In a game the point of the screen would be a cursor's place (a `Vec2`, (0, 0) the
centre) instead of `at`, and `hit.point` is the place on the level under the cursor. 50
is how far along the line to look, in metres.

`view.screen_to_ray(Vec2::ZERO)` is what the middle of the screen looks at: the line of
a shot in first person or over the shoulder. `examples/targets` fires along it:

From `examples/targets/src/lib.rs`, lines 492-494:

```rust
    let (from, direction) = view.screen_to_ray(Vec2::ZERO);
    let hit = story.aimed;
    story.shots.push((from, from + direction * REACH, hit));
```

`Collision::ray` sees the level only. For things with a
[`Collider`](../reference.md#collider), `view.aimed_at(..)` finds what is under the middle
of the screen, level or collider: see
[Hit queries: shots and swings](../aim.md#hit-queries-shots-and-swings).

### The methods

There is nothing to set.

| Method | What it gives |
|---|---|
| `world_to_screen(point)` | Where a point is on screen: (0, 0) the centre, +y up, pixels. `None` behind the camera or nearer than `near` |
| `screen_to_ray(point)` | Where the line starts (the camera) and its direction, length 1 |
| `half_size()` | Half the screen in pixels: its top right corner, to keep an arrow at the edge |
| `eye()`, `lens()` | Where the camera is and how it is turned; its field of view and distances |
| `View::new(&camera3d, &global_transform, &display)` | The view from any camera, for this frame's place of one you move yourself |
| `aimed_at(&overlaps, level, reach, filter)` | What is under the middle of the screen ([hit queries](../aim.md#hit-queries-shots-and-swings)) |

The picture's shape (4:3, or 16:9 for a game that asks for it, see
[Display options](../display.md)) comes from the display, so on a wide screen every method
here stays exact.

### Try changing

All in `examples/cameras/src/lib.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| `view.world_to_screen(player.translation + HAT)` to `view.world_to_screen(player.translation + HAT + Vec3::Y * 0.5)` in `mark` | The marker and the name float half a metre above the hat (the picture below) | 2 fail: "a marker put on the hat is on the hat on screen", "the ray through the marker passes through the hat"; 18 pass |
| `const MARK_SIZE: f32 = 4.0;` to `12.0` | The marker covers the hat: 12 pixels across, where the hat is 11 at that distance | "a marker put on the hat is on the hat on screen" fails (the hat must show all round the marker); 19 pass |
| `const SPOT: Vec3 = Vec3::new(1.0, 0.0, -1.5);` to `Vec3::new(1.0, 0.0, 3.0)` | Nothing on screen. At frame 250 the camera is behind the wall and that spot is behind the camera: `world_to_screen` gives `None`, so there is no ray | "a pick ray finds a known spot of the ground" fails; 19 pass |
| Take `.walls(level)` out of the follow camera | The wall hides the hat, but the marker and the name are still drawn over the wall: 2D knows nothing of walls | "a marker put on the hat is on the hat on screen" fails with three others (see [A camera that follows](../camera.md#a-camera-that-follows)) |
| `at.unwrap_or(Vec2::splat(10_000.0))` to `at.unwrap_or(Vec2::ZERO)` | In first person the marker and the name sit in the middle of the screen, though the hat is behind the camera (`mark`) | The script never uses the first-person camera (`direct`): no check changes |
| `Vec2::Y * 14.0` to `Vec2::Y * 40.0` | The name is 40 pixels above the marker, at any distance | No check looks at the name: `checks` looks for the hat's and the marker's colours only |

Rows that name a function were read from the code; every other row was run.

![The name and the marker float above the character, clear of the pink hat](../images/camera/marker-off.png)
*`cameras` at frame 250 with the point half a metre higher: the marker is no longer on
the hat, and two checks say so.*

### Common mistakes

- **The marker is in the middle of the screen when the character is behind the
  camera.** `None` was turned into (0, 0). Send it off the screen, or do not draw it.
- **The marker lags a moving character by a frame.** `Res<View>` is last frame's view,
  and the place was taken from this frame's `Transform`. For a marker that must be
  exact, read the character's `GlobalTransform` (also last frame's) in place of its
  `Transform`.
- **The marker is upside down relative to the picture's pixels.** 2D coordinates have
  +y up and their zero in the middle; pixels count down from the top left. Convert as
  `pixel_at` does above.
- **The marker drifts in a game that scrolls its 2D world.** Give it `Parallax::FIXED`.
- **A pick goes through a crate.** `Collision::ray` sees the level only; use
  `view.aimed_at` or compare each collider's distance from the line yourself.

### Used in

Every example in which `.world_to_screen`, `.screen_to_ray` or `View` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](#the-cameras-example) | `.world_to_screen` at `examples/cameras/src/lib.rs` line 434; `.screen_to_ray` at line 604; `View` at line 371 | A marker and a name over the character's head; a ray back through the marker; a pick ray onto the ground; "up" on the stick from `view.eye()` |
| [`city`](../city.md#the-city-example) | `View` at `examples/city/src/tour.rs` line 370 | Works out how large a building is on the screen, for its checks |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `.world_to_screen` at `examples/debugs/src/script.rs` line 268; `View` at line 241 | In its checks: finds the pixels where debug lines should be drawn |
| [`display`](../display.md#the-display-example) | `.world_to_screen` at `examples/display/src/lib.rs` line 267; `View` at line 243 | In its checks: where a cube's corner should be on screen, in each picture shape |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `.world_to_screen` at `examples/extras/src/lib.rs` line 397; `View` at line 396 | In its checks: the pixel of the picture at a point of the world (`pixel_at`) |
| [`gleamway`](../examples/gleamway.md) | `.world_to_screen` at `examples/gleamway/src/world.rs` line 720; `View` at line 694 | A "+1" in 2D where a glint was picked up |
| [`grabs`](../climbing.md#the-grabs-example) | `.world_to_screen` at `examples/grabs/src/lib.rs` line 412; `View` at line 365 | In its checks: the pixel where each object should be |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `.world_to_screen` at `examples/lantern/src/lib.rs` line 439; `View` at line 413 | In its checks: the pixels of the floor that the lantern should light |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | `.world_to_screen` at `examples/ragdoll/src/lib.rs` line 614; `.screen_to_ray` at line 545; `View` at line 503 | Finds the bone under the point on screen with `screen_to_ray`; the script aims with `world_to_screen` |
| [`targets`](../aim.md#the-targets-example) | `.screen_to_ray` at `examples/targets/src/lib.rs` line 492; `View` at line 458 | The line of a shot from the middle of the screen |

### What it costs

- Console status: **run on a real PlayStation 2** (17 of the 20 checks of
  [`cameras`](#the-cameras-example) passed; the rest are fixed and not run there again
  yet); not timed there.
- One matrix times a point for `world_to_screen`; a rotation of one vector for
  `screen_to_ray`. The cost of a pick is the ray's
  ([Rays](../collision.md#rays)).
- `Res<View>` is the last frame's view: a marker placed from it is one frame behind a
  moving camera.

## The `cameras` example

### What it shows

Every kind of camera the engine has, around one character and one wall: one that follows
the character and stays out of the wall, one that watches from a corner, one on a rail,
first person; a glide from one to another, a shake, a marker and a name over the
character's head and a ray from the screen onto the ground.

![The example cameras on screen](../images/examples/cameras.png)
*`cameras` with the follow camera in use. The line on top names the camera and the two
buttons.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc cameras --run` |
| In a browser | `./x web cameras --run` |
| On a console | `./x ps2 cameras --release --run` |
| Its checks | `./x pc cameras --test`, `./x web cameras --test`, `./x ps2 cameras --release --test` |

### Controls

| Controller | Keyboard and mouse | What it does |
|---|---|---|
| Left stick, or the d-pad | W A S D, or the arrow keys | Walk; "up" is the way the picture looks |
| Right stick | Moving the mouse | Swing the follow camera round; look around in first person |
| △ | F | The next camera: follow, fixed, rail, first person, and round again |
| ✕ | Space | Shake |

The keys are the fixed ones of every game of this engine
([Keyboard and mouse as the controller](../input.md#keyboard-and-mouse-as-the-controller)).

In a test and on a console a script plays the first 560 frames: it walks the character
round the wall, holds the right stick, changes to the fixed camera and shakes it, and
then the checks are reported. After that the controller is yours. In the PC's window and
on the web page the controller is yours from the start; F1 (or "Play by itself" on the
page) starts it again with the script.

### Its assets

None. There is no `assets/` folder and no `make-assets.py`: the ground, the wall, the
character and its hat are boxes made in code (`Mesh::cuboid`, `Mesh::cube`), and the
level's collision is made from the same boxes (`block` gives the twelve triangles of
one). To change the level, change the `BLOCKS` constant at the top of the file.

### A tour of the source

The whole example is `examples/cameras/src/lib.rs` (`src/main.rs` only starts it on a
PC). Read it in this order.

**1. The app.**

From `examples/cameras/src/lib.rs`, lines 154-164:

```rust
fn main() {
    println!("cameras");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (direct, walk, mark, hud).chain())
        .add_systems(First, checks)
        .run();
}
```

`Ps2Plugin` is the engine. Nothing is registered for the cameras: their jobs are added
when the first component of each kind is spawned. `setup` runs once. The four `Update`
systems run every frame in the order written (`.chain()`): decide which camera and
whether to shake, move the character, place the marker, write the line of help. `checks`
runs in `First`, the very start of a frame, so that what it sees is the frame before,
exactly as it was drawn.

**2. `setup`** makes the level and hands its collision to the engine (quoted in
[The right stick, and keeping out of walls](../camera.md#the-right-stick-and-keeping-out-of-walls)),
then the character:

From `examples/cameras/src/lib.rs`, lines 216-232:

```rust
    // The character: its transform is where its feet are.
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.5, 1.2, 0.5)));
    let hat = meshes.add(Mesh::cube(HAT_SIZE));
    let mut hat = Mesh3d::new(hat, HAT_COLOR);
    hat.unlit = true;
    let player = commands
        .spawn((
            Player,
            Character::default(),
            Transform::from_translation(START),
        ))
        .with_child((
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.6, 0.0),
        ))
        .with_child((hat, Transform::from_translation(HAT)))
        .id();
```

The player entity has no mesh itself: its `Transform` is its feet, and the body and the
hat are children. The hat is `unlit` so that its colour on screen is exactly
`HAT_COLOR`, a pink nothing else has: the checks look for those pixels.
[`Character`](../characters.md) is the engine's character controller, used here only so
that the wall stops the character.

Then come the four cameras, each quoted in its own part of the chapter: the
[follow camera](../camera.md#the-right-stick-and-keeping-out-of-walls), the
[fixed and the rail camera](#the-smallest-of-each) and the
[first-person camera](#the-smallest-first-person-camera). All four have the same
`CameraBlend` and a `CameraShake` of their own. Their entities are kept in a resource,
so that `direct` can go from one to the next:

From `examples/cameras/src/lib.rs`, lines 290-293:

```rust
    commands.insert_resource(Cameras {
        all: [follow, fixed, rail, first],
        current: FOLLOW,
    });
```

Last, the 2D things: the [marker and the name](#a-marker-over-a-characters-head) and the
line of help.

**3. `direct`** decides two things each frame: whether to go to the next camera, and
how hard to shake.

From `examples/cameras/src/lib.rs`:

```rust
    let at = |frame| frame_of(frame, display.hz());
    let (mut next, mut shake) = (false, 0.0);
    if stats.frame <= at(CHECK_FRAME) && bevy_ps2::self_play() {
        if stats.frame == at(STICK_FRAME) {
            // Nobody holds a controller in a test: a recording does.
            let script = Recording::new().state(Vec2::ZERO, Vec2::X, &[], at(STICK_FRAMES));
            controllers.play(Port::ONE, script);
        }
        next = stats.frame == at(SWITCH_FRAME);
        if stats.frame == at(SHAKE_FRAME) {
            shake = 1.0;
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        next = gamepad.just_pressed(GamepadButton::North);
        if gamepad.just_pressed(GamepadButton::South) {
            shake = 0.6;
        }
    }
```

The first branch is the part that plays by itself (`bevy_ps2::self_play()` is true in a
test, on a console, and after F1). The right stick cannot be faked by setting a number,
because the cameras read the controller themselves. So the script plays a
[recording](../input/more.md#recorded-input-and-games-that-play-by-themselves) into port 1: left
stick at rest, right stick fully right (`Vec2::X`), no buttons, for 40 frames. The
second branch is the player: △ is `GamepadButton::North`, ✕ is `South`. What follows
(the priorities and the shakes) is quoted in
[Choosing the camera in use](#choosing-the-camera-in-use) and
[The smallest shake](#the-smallest-shake).

**4. `walk`** moves the character. With the script it walks to the two corners of
`PATH`, round the end of the wall and along the back of it:

From `examples/cameras/src/lib.rs`:

```rust
    if stats.frame <= frame_of(CHECK_FRAME, display.hz()) && bevy_ps2::self_play() {
        if let Some(corner) = PATH.get(story.corner) {
            let way = Vec3::new(
                corner.x - at.translation.x,
                0.0,
                corner.y - at.translation.z,
            );
            if way.length() < 0.1 {
                story.corner += 1;
            } else {
                velocity = way.normalize() * SPEED;
            }
        }
```

With a player it reads the left stick (or the d-pad) relative to the picture, quoted in
[A first-person camera](#the-smallest-first-person-camera). Either way
`character.walk(collision, ..)` does the moving and keeps the character out of the wall.

**5. `mark`** places the marker and the name
(quoted in [A marker over a character's head](#a-marker-over-a-characters-head)), and **`hud`** writes the line of
help again when the camera in use has changed (`cameras.is_changed()`).

**6. The script's timetable**, from the constants at the top of the file. They are frames
at 50 Hz; `frame_of` turns each into the frame at the same moment of a 60 Hz screen,
because the walk and the cameras go by seconds. (Before it did, the check of the rail
camera failed at 60 Hz: 250 frames are 4.2 seconds there and not 5, and the camera was
still sliding. `PS2_REGION=ntsc ./x pc cameras --test` runs it at 60 Hz.)

```text
frame   2 .. 250   the character walks round the wall and stops; the follow camera is in use
frame  60          checks: distance and height in the open; which camera is in use
frame 250          MARK_FRAME: the walk is over; the wall, rail, marker and ray checks
frame 252 .. 291   STICK_FRAME: the right stick is held to the right
frame 320          SWITCH_FRAME: the stick checks; then the fixed camera takes over
frame 321 .. 429   the view glides to the corner (one second) and rests there
frame 430          SHAKE_FRAME: the blend checks; then trauma 1.0
frame 560          CHECK_FRAME: the shake has faded; every check is reported
```

**7. `checks`** looks at one thing on each of those frames and keeps the result in
`Story` with its `note!` macro; at frame 560 it reports them all. Two examples of how a
check is made. The wall test is counted on every frame of the walk:

From `examples/cameras/src/lib.rs`:

```rust
    if frame <= at(MARK_FRAME) {
        let gap = (follow.0.translation - head).length();
        let wanted = (Vec3::new(0.0, UP - 1.0, BACK)).length();
        story.pulled += (gap < wanted - 1.0) as u32;
        story.blocked += collision.segment(head, follow.0.translation).is_some() as u32;
    }
```

`pulled` counts the frames on which the camera was more than a metre nearer than it
wants to be, `blocked` the frames on which something was between the head and the
camera. The first must be many, the second none. And the blend is watched through
`Res<View>`, which is what was really drawn:

From `examples/cameras/src/lib.rs`:

```rust
    if frame > at(SWITCH_FRAME) + 1 && frame < at(SHAKE_FRAME) {
        story.between |= !near(seen.translation, follow.0.translation, 1.0)
            && !near(seen.translation, CORNER, 1.0)
            && lens.fov_degrees > 45.0
            && lens.fov_degrees < 55.0;
    }
```

`seen` and `lens` are `view.eye()` and `view.lens()`: on some frame the view must be
more than a metre from both cameras with a field of view between theirs (60 and 40).

### What it checks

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
(Most checks are kept with the example's `note!` macro on the frame they are about, and
one `.check(` in a loop reports them all at the end.)

What each group proves:

- **The follow camera (the first, and the third to fifth).** In the open it is where
  `.at(BACK, UP)` says, within the lag of its easing. Behind the wall it really was
  pulled in (more than 20 frames), it ended on the character's side of the wall, and on
  no frame of the walk was any triangle between the head and the camera: the wall test
  never let the wall into the picture.
- **Which camera is in use (the second and the nineteenth).** With no priority anywhere
  the view is the first camera made; at the end it is the one with priority 1.
- **The rail (the sixth).** A camera that was never in use still moved: it is within
  5 cm of the nearest place on its rail.
- **The view (the seventh to ninth).** The picture is read back: the marker's pixels
  lie inside the hat's and both have their middle where `world_to_screen` said, to a
  pixel and a half. The ray through that point passes within a centimetre of the hat,
  and a ray through a known spot of the ground hits the ground within 2 cm of it. So
  the two conversions agree with each other and with what is drawn.
- **The stick (the tenth and eleventh).** A recorded right stick reaches both the
  follow camera and the first-person camera, and turns the view the same way.
- **The blend (the twelfth to fifteenth).** The first frame of a blend is still the old
  view; on the way the place and the field of view are both in between; at the end the
  view is exactly the fixed camera, which has not moved and looks at the character.
- **The shake (the sixteenth to eighteenth).** The picture moves on the very next
  frame, by more than 5 cm and never more than `offset` allows; the camera's own
  `Transform` never changes; and 130 frames later the view is the camera's again.
- **Something was drawn (the last).** More than 20 triangles reached the screen: the
  checks above did not pass on an empty picture.

### Ideas to change

Each was run (`./x pc cameras --test` for the checks, `./x pc cameras --run` to look);
put the file back with `git checkout examples/cameras`.

| Change | What happens |
|---|---|
| Add `let follows = FollowCamera { speed: 0.0, ..follows };` after the follow camera's builder | The camera no longer eases: it is locked to the character. All 20 checks still pass |
| `CameraBlend::new(1.0)` to `CameraBlend::new(3.0)` | Every glide takes three seconds; the script's shake arrives in the middle of one. "the blend ends on the fixed camera" and "the shake moves the picture, no further than it may, and not the camera" fail |
| `(cameras.current + 1) %` to `(cameras.current + 2) %` | △ and the script go to the rail camera, not the fixed one. The five checks about the fixed camera fail; the other 15 pass |
| `shake = 1.0;` to `shake = 0.3;` | The script's shake is a tremble of 3 cm, not a jolt of 33 cm. "the shake moves the picture, no further than it may, and not the camera" fails |
| `const SPOT: Vec3 = Vec3::new(1.0, 0.0, -1.5);` to `Vec3::new(1.0, 0.0, 3.0)` | The spot is behind the camera when the pick is made. "a pick ray finds a known spot of the ground" fails |
| `const MARK_SIZE: f32 = 4.0;` to `12.0` | The marker covers the hat. "a marker put on the hat is on the hat on screen" fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 298 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 306 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 157 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 193; `SceneId` at line 105 |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 236 |
| [Fixed cameras and cameras on a rail](#fixed-cameras-and-cameras-on-a-rail) | `FixedCamera` at `src/lib.rs` line 263; `RailCamera` at line 273 |
| [A first-person camera](#a-first-person-camera) | `FirstPerson` at `src/lib.rs` line 283 |
| [Camera shake](#camera-shake) | `CameraShake` at `src/lib.rs` line 252 |
| [Several cameras and glides between them](#several-cameras-and-glides-between-them) | `CameraPriority` at `src/lib.rs` line 348; `CameraBlend` at line 246 |
| [World to screen and screen to world](#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 434; `.screen_to_ray` at line 604; `View` at line 371 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 224 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 213; `.collision` at line 377 |
| [Rays](../collision.md#rays) | `.ray` at `src/lib.rs` line 617; `.segment` at line 535 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 319 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 321; `GamepadButton` at line 339; `DeadZone` at line 200 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 200 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 331; `self_play` at line 328 |
| [Baked light](../lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 220 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 209; `Camera3d` at line 241 |
| [Materials](../models/materials.md) | `.unlit` at `src/lib.rs` line 220 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 687 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`CameraBlend`](../reference.md#camerablend),
  [`CameraPriority`](../reference.md#camerapriority),
  [`CameraShake`](../reference.md#camerashake), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`FirstPerson`](../reference.md#firstperson),
  [`FixedCamera`](../reference.md#fixedcamera),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`RailCamera`](../reference.md#railcamera),
  [`Recording`](../reference.md#recording), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Swing`](../reference.md#swing),
  [`Text`](../reference.md#text), [`View`](../reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Ran on a real PlayStation 2 on 27 December 2026: 17 of the 20 checks passed. The causes of
the other three are fixed and **have not been run there again yet**: the pad's right stick
rested at (0.03, 0.04) and turned the first-person camera (the example sets a
[dead zone](../input.md#a-dead-zone-for-the-sticks) now), and two checks measured angles in a way that is
too coarse for equal rotations. What a camera costs there has not been measured
([console-todo/camera.md](../../console-todo/camera.md)).

### Files

`examples/cameras/src/lib.rs` is all of it; `examples/cameras/src/main.rs` starts it on a
PC; `examples/cameras/Cargo.toml` names the crates it uses.

### See also

- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
- [`walker`](../characters.md#the-walker-example) for everything else a follow camera does;
  [`gleamway`](../examples/gleamway.md) for cameras in a whole game.
