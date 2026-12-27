# Shots, swings and aiming

Asking the world what a shot or a swing hits, helping the player's aim, and marking in
Blender what can be aimed at. This chapter has the guide, the two Blender properties
and the examples.

## Hit queries: shots, aiming and swings

The overlap pass knows where every collider is. Ask it what a line, a moving ball, a
ball or a capsule meets among them, and whose they are. `examples/targets` aims, shoots
and swings with all of it:

```sh
./x pc targets --test    # or: ./x web targets --run, ./x ps2 targets --release --run
```

| Question | Method on [`Overlaps`](reference.md#overlaps) | Answer |
|---|---|---|
| The first collider along a ray | `ray_colliders(from, direction, reach, filter)` | [`ColliderHit`](reference.md#hit-queries): entity, distance, point, normal |
| The first collider a moving ball meets | `sweep_ball_colliders(from, to, radius, filter)` | `ColliderHit` |
| The first thing at all, the level or a collider | `first_hit(Some(&collision), from, direction, reach, filter)`, `first_ball_hit(...)` | [`FirstHit`](reference.md#hit-queries): `Level(Hit)` or `Collider(ColliderHit)` |
| What is under the crosshair | [`View::aimed_at`](reference.md#hit-queries)`(&overlaps, Some(&collision), reach, filter)` | `FirstHit` |
| Aim assist: a target near the crosshair draws the aim on | [`Assist::help`](reference.md#hit-queries)`(eye, yaw, pitch, targets, Some(&collision), seconds)` (not on `Overlaps`) | [`AssistHelp`](reference.md#hit-queries): a turn, a stick slow-down, which target |
| Every collider in a ball (a punch, a blast) | `hits_in_ball(centre, radius, filter, &mut list)` | the entities, in `list` |
| Every collider along a capsule (a blade, a swing) | `hits_in_capsule(a, b, radius, filter, &mut list)` | the entities, in `list` |

A [`HitFilter`](reference.md#hit-queries) says what the question sees: the layers in its
`mask`, never the entity it `skip`s (the shooter, whose own collider the shot starts
inside), and triggers only if asked (`with_triggers`): a shot passes through a trigger.

```rust
const ENEMY: u16 = 2;
const CRATE: u16 = 4;

/// L2 held and R2: shoot whatever is under the crosshair.
fn shoot(view: Res<View>, overlaps: Res<Overlaps>, level: Res<Level>,
         player: Single<Entity, With<Player>>, mut enemies: Query<&mut Health>) {
    let filter = HitFilter::mask(ENEMY | CRATE).skipping(*player);
    match view.aimed_at(&overlaps, Some(&level.0), 60.0, filter) {
        Some(FirstHit::Collider(hit)) => {
            if let Ok(mut health) = enemies.get_mut(hit.entity) {
                health.0 -= 10;
            }
        }
        Some(FirstHit::Level(hit)) => { /* a spark at hit.point, along hit.normal */ }
        None => {} // the sky
    }
}

/// R2 without aiming: a blade from the hilt to the tip, each frame of the swing.
fn swing(overlaps: Res<Overlaps>, mut blades: Query<(&Blade, &mut HitOnce)>,
         mut found: Local<Vec<Entity>>) {
    for (blade, mut struck) in &mut blades {
        overlaps.hits_in_capsule(blade.hilt, blade.tip, 0.15, HitFilter::mask(ENEMY), &mut found);
        for &enemy in found.iter() {
            if struck.first_time(enemy) {
                // damage it: once this swing, though the blade is in it for several frames
            }
        }
    }
}
```

### A swept blade

A blade in a swing is a line from the hilt to the tip that turns a long way between two
frames: at the tip, often further than the blade is thick. Asking only along the blade
where it is now misses what the tip passed through between the frames. Ask twice each
frame, with one `HitOnce` for the whole swing so that a target met by both questions, or
on several frames, counts once:

1. along the blade now, hilt to tip;
2. along the path of the tip, from where it was last frame to where it is now.

```rust
#[derive(Component)]
struct Sword {
    /// The frame the swing began; `None` when the sword is not swinging.
    swinging: Option<u32>,
    /// The tip last frame, for the second question.
    last_tip: Vec3,
    struck: HitOnce,
}

const EDGE: f32 = 0.1; // half the blade's thickness, metres

fn swing(overlaps: Res<Overlaps>, stats: Res<FrameStats>,
         mut swords: Query<(&mut Sword, &GlobalTransform)>,
         mut enemies: Query<&mut Health>, mut found: Local<Vec<Entity>>) {
    for (mut sword, hand) in &mut swords {
        let Some(began) = sword.swinging else { continue };
        let hilt = hand.translation();
        let tip = hand.transform_point(Vec3::new(0.0, 0.0, -1.2)); // a 1.2 m blade
        if stats.frame == began {
            sword.struck.reset();     // a new swing: nobody struck yet
            sword.last_tip = tip;     // no path on the first frame
        }
        let filter = HitFilter::mask(ENEMY);
        for (a, b) in [(hilt, tip), (sword.last_tip, tip)] {
            overlaps.hits_in_capsule(a, b, EDGE, filter, &mut found);
            for &enemy in found.iter() {
                if sword.struck.first_time(enemy)
                    && let Ok(mut health) = enemies.get_mut(enemy)
                {
                    health.0 -= 25;
                }
            }
        }
        sword.last_tip = tip;
    }
}
```

The path of the tip is a straight line, while the tip really moves round an arc. For a
blade that turns more than about a quarter turn in one frame, ask along two or three
points of the arc instead (the hilt plus the blade's direction turned part of the way).
The swing in `examples/targets` (`swing`) is this, with its checks: the two crates in
front are hit once each, the one behind not at all.

### Aim assist

[`Assist`](reference.md#hit-queries) helps a pad aim: a target near the middle of the
screen draws the aim onto itself, a share of the angle each frame, and the stick turns
more slowly over it. It is not a lock: the target is chosen anew each frame, and turned
further away than its cone, the aim is let go. Every number is a setting:

| Field | Default | What it is |
|---|---|---|
| `cone` | 0.12 | How far from the middle a target pulls: the angle (radians) between the view and the line to it |
| `pull` | 6.0 | How quickly: this many times the frame's length of the angle that is left, each frame. Never past the target |
| `slow` | 0.6 | The stick's speed over a target, as a share of its usual speed |
| `reach` | 50.0 | The furthest a target pulls, metres |
| `prefer` | `AssistPrefer::Centre` | With more than one target in the cone: the one nearest the middle, or `AssistPrefer::Nearest`, the nearest in metres |

`Assist::help` is a plain function: it keeps nothing between frames and allocates
nothing. It works with any camera that keeps the way it is **told** to look as a yaw
(radians about the upright axis, 0 looking along −z, more turning left) and a pitch
(radians above level), with the eye those angles put it at:

```rust
const ASSIST: Assist = Assist { cone: 0.12, pull: 6.0, slow: 0.6, reach: 40.0,
                                prefer: AssistPrefer::Centre };

fn aim(time: Res<Time>, level: Res<Level>, mut look: ResMut<Look>,
       enemies: Query<&GlobalTransform, With<Enemy>>) {
    let points = enemies.iter().map(|enemy| enemy.translation() + Vec3::Y * 1.2); // the chest
    let help = ASSIST.help(look.eye, look.yaw, look.pitch, points, Some(&level.0), time.delta_secs());
    look.yaw += help.turn.x;
    look.pitch += help.turn.y;
    look.stick_speed = TURN_SPEED * help.slow;
    look.on_target = help.target.is_some(); // e.g. a crosshair that changes colour
}
```

Give it the angles the camera is told to have, not the way the drawn view looks. A
camera that eases (or springs) towards its angles lags behind them; a pull measured from
the lagging view keeps pulling after the angles are already on the target, goes past and
swings back. With the commanded angles the gap only ever shrinks.

A [`FollowCamera`](reference.md#followcamera) does that sum itself:
`FollowCamera::assist((target, facing), points, Some(&level), &ASSIST, seconds)` works
out where the camera is told to be (its `yaw`, `pitch` and aiming place round the
target, not where its easing has it yet) and answers in the camera's own terms: add
`turn.x` to its `yaw` and `turn.y` to its `pitch`, and multiply its `turn_speed` and
`tilt_speed` by `slow`. A `Swing::Free` camera keeps its yaw only while it aims, so it
gets no help before that.

With a level, a target behind a wall does not pull (one ray to the best candidate, not
one to every target). `examples/targets` uses it while aiming, with checks: a target
outside the cone leaves the aim where it is, one inside draws it on, closer each frame
and never past.

`examples/aim` shows the assist alone: a view turned with the right stick (the mouse on
a PC), five targets near and far, one of them behind a wall. ✕ switches the assist on and
off, □ switches `prefer` between `Centre` and `Nearest`, and the screen says which
target helps, the turn and the stick's slow-down. Its checks, played by a
[`Recording`](reference.md#recording): outside the cone nothing moves; inside, the view
closes on the target every frame and never passes it; the target behind the wall never
pulls (without the level it would); from one place between two targets `Centre` takes
the far one nearer the middle and `Nearest` the near one; with the assist off nothing
moves. Not run on a console yet.

### Aim assist by property

The usual way, with no list of targets anywhere: put a component on what may be aimed
at, another on the camera, and read the help off the camera.

| Component | On | What it is |
|---|---|---|
| [`AimTarget`](reference.md#aim-assist-by-property) `{ priority, offset }` | anything that may be aimed at | `priority` (0) is added to its score, times the camera's `priority` setting; `offset` (zero) is where on it to aim, in its own space (a figure's chest) |
| [`AimAssist`](reference.md#aim-assist-by-property) `{ assist, from, priority, stick, level }` | the camera, or any entity that aims | the `Assist` settings; where it looks from; what a step of priority adds (1.0); the lead the last target keeps (0.25); a level whose walls hide targets |
| [`AimHelp`](reference.md#aim-assist-by-property) `{ turn, slow, target }` | added with `AimAssist` | this frame's help: add `turn` to the yaw and pitch, multiply the stick by `slow`; `target` is the entity |

```rust
// In Blender: the custom property AimTarget on each enemy, AimHeight = 1.2. Once:
app.property::<AimTarget>("AimTarget");
// Or in code: commands.spawn((enemy, AimTarget { offset: Vec3::Y * 1.2, ..default() }));

commands.spawn((Camera3d::default(), Transform::default(), Look::default(),
                AimAssist { level: Some(level), ..default() }));

fn look(mut cameras: Query<(&AimHelp, &mut Look, &mut Transform)>) {
    for (help, mut look, mut transform) in &mut cameras {
        look.yaw += help.turn.x;
        look.pitch += help.turn.y;
        look.stick_speed = TURN_SPEED * help.slow;
        transform.rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
    }
}
```

Every frame, after `Update`, the engine takes each `AimAssist`, looks at every entity
with an `AimTarget` and a `GlobalTransform`, and writes its `AimHelp`; the game reads
it in the next `Update`. Taking `AimTarget` off an entity (it died, it became a friend)
stops its help at once; taking `AimAssist` off a camera sets its `AimHelp` back to
`AimHelp::NONE`. A game that never makes an `AimAssist` has none of this code.

**Where it looks from** (`from`): `AimFrom::Transform` (the default) is the entity's
own place and the way its −z axis points: right for a camera whose transform is set
from its angles each frame. A camera that eases towards its angles should give the
angles it is told to have instead, each frame: `AimFrom::Angles { eye, yaw, pitch }`
(why: see above).

**How the target is chosen.** Each target in the cone has a score: its closeness, from 0
at the edge of the cone to 1 dead centre (with `prefer: Nearest`, from 0 at `reach` to 1
at the eye), plus its `priority` times the camera's `priority`, plus `stick` if it is
the one that helped last frame. The highest score helps.

- **Priority.** With the camera's `priority` at 1, a target of priority 1 beats one of
  priority 0 anywhere in the cone: a boss before its guards, an enemy before a crate
  (give crates −1). At 0.2, priority only settles targets about equally close.
- **Stickiness.** Two targets side by side, the view between them: without a lead the
  help goes to whichever is a hair nearer the middle, and a small shake of the stick
  flips it every frame (the turn jerks one way, then the other). With `stick` = 0.25 the
  one that has the help keeps it until another is clearly nearer, a quarter of the cone.
  0 switches it off.

Underneath is [`Assist::help_scored`](reference.md#hit-queries)`(eye, yaw, pitch,
targets, level, seconds)`, whose targets are points with a bonus each: `Assist::help`
with priorities and leads of your own, for a game that keeps its own list.

`examples/aim-targets` loads a small range made by a script, as Blender would export
it: five objects with the property `AimTarget`, one higher (`Boss`, `AimTarget` = 3),
one without (`Decoy`). Its checks: only the objects with the property are targets, and
the property's value is the component's; the object without it is never helped,
although it is in the cone; `Boss` wins over `Grunt` nearer the middle; while the view
shakes between two equal targets the camera keeps one, and a second aiming entity
without stickiness flips every frame; taking `AimTarget` off a target stops its help
and putting it back restores it; taking `AimAssist` off the camera sets its help to
none. Not run on a console yet.

Things to know:

- **Where the colliders are.** Where the overlap pass put them at the end of the last
  frame: the same places their `GlobalTransform`s hold during `Update`. An entity
  despawned since is still named: ask with `Query::get`, never unwrap. One spawned this
  frame is not there until the frame ends.
- **Walls.** `ray_colliders`, `hits_in_ball` and `hits_in_capsule` do not look at the
  level: a target behind a wall is still met. `first_hit` and `aimed_at` do. For a
  punch that walls should block, ask `Collision::segment` from the fist to each entity
  found.
- **A shot in a game seen from behind.** `aimed_at` starts at the camera. Fire from the
  gun towards the point it found (or the far end, when it found nothing), so that what
  is between the gun and the target is not missed.
- **A fast blade.** The tip can move further in a frame than the blade is thick. Ask
  twice: once along the blade, once from the tip's place last frame to this frame's
  ([a swept blade](#a-swept-blade)).
- **Counting each target once a swing.** [`HitOnce`](reference.md#hit-queries)
  remembers who was hit; `reset` it when a swing begins.
- **Shapes.** A box is met by the line exactly; a ball met by a box has round edges and
  corners, as it should. Hit points on a box are on its axis-aligned box (as in the
  overlap pass).
- **Cost.** Colliders are kept sorted from left to right: a question tests only those
  whose x range it crosses, then those whose box it crosses, then the shape.
  [`HitStats`](reference.md#hit-queries) counts the questions and the shapes tested
  (`examples/targets` shows them on screen); the level's part counts in `CollisionStats`.
  A game that never asks has none of this code.
- **Not yet: the surface type** (stone, grass, wood) of a level hit. It needs one byte
  per collision triangle from the converter; it waits for a game that needs it.
- **Debug drawing** (`debug` feature): `DebugDraw::first_hit(from, to, hit, colour)`
  draws a shot and where it stopped, `DebugDraw::capsule_between(a, b, radius, colour)`
  a blade.

## The features of this chapter, one by one

### Hit queries: shots and swings

#### What it is

The overlap pass knows where every collider is. A hit query asks it what a line, a
moving ball, a ball or a capsule meets among them, and whose they are: which enemy a
shot hit, what is under the crosshair, what a punch or a blade reaches. A query can
look at the level too and answer with whichever is first.

#### Turn it on

Give the things that can be hit a [`Collider`](reference.md#collider) and call the
methods on the [`Overlaps`](reference.md#overlaps) resource (or `View::aimed_at`).
A game that never asks has none of this code: it costs nothing unless used.

#### Smallest example

```rust
const ENEMY: u16 = 2;
const CRATE: u16 = 4;

fn shoot(view: Res<View>, overlaps: Res<Overlaps>, level: Res<Level>,
         player: Single<Entity, With<Player>>, mut enemies: Query<&mut Health>) {
    let filter = HitFilter::mask(ENEMY | CRATE).skipping(*player);
    match view.aimed_at(&overlaps, Some(&level.0), 60.0, filter) {
        Some(FirstHit::Collider(hit)) => {
            if let Ok(mut health) = enemies.get_mut(hit.entity) {
                health.0 -= 10;
            }
        }
        Some(FirstHit::Level(hit)) => { /* a spark at hit.point, along hit.normal */ }
        None => {} // the sky
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `ray_colliders(from, direction, reach, filter)` | | The first collider along a ray |
| `first_hit(level, from, direction, reach, filter)`, `first_ball_hit(..)` | | The first thing at all: the level or a collider |
| `view.aimed_at(&overlaps, level, reach, filter)` | | What is under the middle of the screen |
| `hits_in_ball(centre, radius, filter, &mut list)` | | Every collider in a ball: a punch, a blast |
| `hits_in_capsule(a, b, radius, filter, &mut list)` | | Every collider along a capsule: a blade |
| `HitFilter` | `HitFilter::ALL` | Every layer, no triggers |
| `HitFilter::mask(bits)`, `.skipping(entity)`, `.with_triggers()` | | The layers seen; an entity never hit (the shooter); triggers hit too |
| `HitOnce` | | Remembers who a swing has hit, so each counts once; `reset()` starts a new swing |

#### Blender properties

None: this is set in code.

#### Example program

- [`targets`](#the-targets-example): a crosshair, shots that skip the shooter, pass
  through a trigger and a friend and stop at a wall, and a swing that hits two crates
  once each.

#### Used in

Every example in which `HitFilter`, `ColliderHit`, `FirstHit` or `HitOnce` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`targets`](#the-targets-example) | `HitFilter` at `examples/targets/src/lib.rs` line 467; `FirstHit` at line 159; `HitOnce` at line 168 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Colliders are where the overlap pass put them at the end of the last frame. An
  entity despawned since is still named: ask with `Query::get`, never unwrap.
- `ray_colliders`, `hits_in_ball` and `hits_in_capsule` do not look at the level: a
  target behind a wall is still met. `first_hit` and `aimed_at` do.
- Not yet: the surface type (stone, grass, wood) of a level hit.
- [`HitStats`](reference.md#hitstats) counts the questions and the shapes tested.

#### Guide and reference

- Guide: [Collision: 3b. Hit queries](#hit-queries-shots-aiming-and-swings),
  [A swept blade](#a-swept-blade)
- Reference: [Hit queries](reference.md#hit-queries),
  [`HitFilter`](reference.md#hitfilter), [`ColliderHit`](reference.md#colliderhit),
  [`FirstHit`](reference.md#firsthit), [`HitOnce`](reference.md#hitonce)
- Related features: [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers), [Rays](collision.md#rays),
  [Aim assist](#aim-assist-1), [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world)

### Aim assist

#### What it is

`Assist` helps a pad aim: a target near the middle of the screen draws the aim onto
itself, a share of the angle each frame, and the stick turns more slowly over it. It is
not a lock: the target is chosen anew each frame, and turned further away than its
cone, the aim is let go.

#### Turn it on

Call [`Assist::help`](reference.md#assist) once a frame with the eye, the yaw and
pitch the camera is told to have, and the points to aim at. It is a plain function that
keeps nothing and allocates nothing; a game that never calls it has none of its code.

#### Smallest example

```rust
const ASSIST: Assist = Assist { cone: 0.12, pull: 6.0, slow: 0.6, reach: 40.0,
                                prefer: AssistPrefer::Centre };

fn aim(time: Res<Time>, level: Res<Level>, mut look: ResMut<Look>,
       enemies: Query<&GlobalTransform, With<Enemy>>) {
    let points = enemies.iter().map(|enemy| enemy.translation() + Vec3::Y * 1.2); // the chest
    let help = ASSIST.help(look.eye, look.yaw, look.pitch, points, Some(&level.0), time.delta_secs());
    look.yaw += help.turn.x;
    look.pitch += help.turn.y;
    look.stick_speed = TURN_SPEED * help.slow;
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `cone` | 0.12 | How far from the middle a target pulls: radians between the view and the line to it |
| `pull` | 6.0 | How quickly: this many times the frame's length of the angle left, each frame. Never past the target |
| `slow` | 0.6 | The stick's speed over a target, as a share of its usual speed |
| `reach` | 50.0 | The furthest a target pulls, metres |
| `prefer` | `AssistPrefer::Centre` | With several in the cone: the one nearest the middle, or `Nearest` in metres |
| `help.turn`, `help.slow`, `help.target` | | The answer: add to yaw and pitch, multiply the stick, which target |
| `FollowCamera::assist(..)` | | The same sum for a follow camera, in its own terms |

#### Blender properties

None: this is set in code.

To mark targets in Blender instead of listing them, see
[Aim assist by property](#aim-assist-by-property-1).

#### Example program

- [`aim`](#the-aim-example): the assist alone, five targets near and far, one behind
  a wall; switched on and off and between `Centre` and `Nearest`.
- [`targets`](#the-targets-example): the assist while aiming and shooting.

#### Used in

Every example in which `Assist`, `AssistPrefer`, `AssistHelp` or `FollowCamera` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](#the-aim-example) | `Assist` at `examples/aim/src/lib.rs` line 76; `AssistPrefer` at line 81; `AssistHelp` at line 160 |  |
| [`aim-targets`](#the-aim-targets-example) | `Assist` at `examples/aim-targets/src/lib.rs` line 55; `AssistPrefer` at line 60 |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `FollowCamera` at `examples/bumps/src/lib.rs` line 116 |  |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `FollowCamera` at `examples/cameras/src/lib.rs` line 223 |  |
| [`gleamway`](examples/gleamway.md) | `FollowCamera` at `examples/gleamway/src/demo.rs` line 544 |  |
| [`hopper`](examples/hopper.md) | `FollowCamera` at `examples/hopper/src/lib.rs` line 177 |  |
| [`motor`](characters.md#the-motor-example) | `FollowCamera` at `examples/motor/src/lib.rs` line 334 |  |
| [`scene`](examples/scene.md) | `FollowCamera` at `examples/scene/src/lib.rs` line 144 |  |
| [`targets`](#the-targets-example) | `Assist` at `examples/targets/src/lib.rs` line 103; `AssistPrefer` at line 108; `AssistHelp` at line 175 |  |
| [`walker`](characters.md#the-walker-example) | `FollowCamera` at `examples/walker/src/lib.rs` line 282 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Give it the angles the camera is told to have, not the way an eased view looks, or
  the pull goes past the target and swings back.
- Yaw is radians about the upright axis, 0 looking along −z, more turning left; pitch
  is radians above level.
- With a level, a target behind a wall does not pull: one ray to the best candidate,
  not one to every target.
- A `Swing::Free` follow camera gets no help before it aims.

#### Guide and reference

- Guide: [Collision: Aim assist](#aim-assist)
- Reference: [`Assist`](reference.md#assist),
  [`AssistPrefer`](reference.md#assistprefer), [`AssistHelp`](reference.md#assisthelp),
  [`FollowCamera`](reference.md#followcamera)
- Related features: [Aim assist by property](#aim-assist-by-property-1),
  [Hit queries: shots and swings](#hit-queries-shots-and-swings), [A camera that follows](camera.md#a-camera-that-follows),
  [A first-person camera](camera/more-cameras.md#a-first-person-camera)

### Aim assist by property

#### What it is

Aim assist with no list of targets anywhere. Put `AimTarget` on what may be aimed at
(in Blender, as a custom property), `AimAssist` on the camera, and read the help off
the camera's `AimHelp`. Targets can have a priority (a boss before its guards), and
the target that has the help keeps it until another is clearly nearer.

#### Turn it on

Add [`AimAssist`](reference.md#aimassist) to the camera, or to any entity that
aims, and [`AimTarget`](reference.md#aimtarget) to the targets. The job is enlisted
by the first `AimAssist`: a game without one has none of this code.

#### Smallest example

```rust
// In Blender: the custom property AimTarget on each enemy, AimHeight = 1.2. Once:
app.property::<AimTarget>("AimTarget");

commands.spawn((Camera3d::default(), Transform::default(), Look::default(),
                AimAssist { level: Some(level), ..default() }));

fn look(mut cameras: Query<(&AimHelp, &mut Look)>) {
    for (help, mut look) in &mut cameras {
        look.yaw += help.turn.x;
        look.pitch += help.turn.y;
        look.stick_speed = TURN_SPEED * help.slow;
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AimTarget::priority` | 0 | Added to the target's score, times the camera's `priority` |
| `AimTarget::offset` | zero | Where on it to aim, in its own space (a figure's chest) |
| `AimAssist::assist` | `Assist::default()` | Cone, pull, slow-down, reach, preference |
| `AimAssist::from` | `AimFrom::Transform` | Where it looks from; `AimFrom::Angles { eye, yaw, pitch }` for a camera that eases |
| `AimAssist::priority` | 1.0 | What one step of a target's priority adds to its score |
| `AimAssist::stick` | 0.25 | The lead the target that helped last frame keeps; 0 switches it off |
| `AimAssist::level` | `None` | A level whose walls hide targets |
| `AimHelp` | `AimHelp::NONE` | This frame's help: `turn`, `slow`, `target` (the entity) |

#### Blender properties

- [`AimTarget`](#the-aimtarget-property): the object may be aimed at; a number is
  its priority.
- [`AimHeight`](#the-aimheight-property): lifts the aim point above the object's
  origin.

The game registers the property once: `app.property::<AimTarget>("AimTarget")`.

#### Example program

- [`aim-targets`](#the-aim-targets-example): a range whose objects with `AimTarget`
  are targets and one without is never helped; priority and stickiness checked.

#### Used in

Every example in which `AimTarget`, `AimAssist`, `AimFrom`, `AimHelp` or `Assist` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](#the-aim-example) | `Assist` at `examples/aim/src/lib.rs` line 76 |  |
| [`aim-targets`](#the-aim-targets-example) | `AimTarget` at `examples/aim-targets/src/lib.rs` line 145; `AimAssist` at line 190; `AimFrom` at line 201; `AimHelp` at line 143; `Assist` at line 55 |  |
| [`targets`](#the-targets-example) | `Assist` at `examples/targets/src/lib.rs` line 103 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The help is written after `Update`; the game reads it in the next `Update`.
- Every `AimAssist` looks at every entity with an `AimTarget` and a `GlobalTransform`,
  every frame.
- Taking `AimTarget` off an entity stops its help at once; taking `AimAssist` off a
  camera sets its `AimHelp` back to `AimHelp::NONE`.

#### Guide and reference

- Guide: [Collision: Aim assist by property](#aim-assist-by-property)
- Reference: [`AimTarget`](reference.md#aimtarget), [`AimAssist`](reference.md#aimassist),
  [`AimFrom`](reference.md#aimfrom), [`AimHelp`](reference.md#aimhelp),
  [`Assist`](reference.md#assist)
- Related features: [Aim assist](#aim-assist-1),
  [Properties that become components](blender-properties.md#properties-that-become-components),
  [Hit queries: shots and swings](#hit-queries-shots-and-swings)

## The Blender properties and names of this chapter

### The `AimTarget` property

#### What it does

Marks the object as something that may be aimed at. A camera with aim assist is helped
onto it: the view is pulled a little towards it and the stick slows down near it. No
list of targets is kept anywhere in the game's code.

#### Where to put it in Blender

On any **object** of a level, prop or character collection: Object tab → Custom
Properties → New. Put it on the object whose origin moves with the thing: an enemy's
root.

#### Value and default

| | |
|---|---|
| Value | A number is the target's priority; an on/off switch that is on arrives as 1; text counts as 0 |
| Default | Not there: the object is never helped onto |

#### What it becomes in the game

The component [`AimTarget { priority, offset }`](reference.md#aimtarget), **once the
game has registered it**: `app.property::<AimTarget>("AimTarget")`. `priority` is the
value; `offset` comes from [`AimHeight`](#the-aimheight-property) beside it. See
[Aim assist by property](#aim-assist-by-property-1),
[Aim assist](#aim-assist-1) and
[Properties that become components](blender-properties.md#properties-that-become-components).

#### Example

In Blender, on the object `Boss`:

```text
AimTarget = 3
AimHeight = 1.6
```

In Rust:

```rust
app.property::<AimTarget>("AimTarget");

commands.spawn((Camera3d::default(), Transform::default(), Look::default(),
                AimAssist { level: Some(level), ..default() }));
```

#### Shown by

- [`aim-targets`](#the-aim-targets-example): five objects of its level `LVL_Range`
  have `AimTarget` (on for `Left`, `TwinA`, `TwinB` and `Grunt`; 3 for `Boss`) and
  `Decoy` has none. Its checks: only those five are targets, the value is the
  component's priority, and `Boss` wins over `Grunt` nearer the middle. The level is
  written by a script as Blender would export it.

#### Used in

Every example in which `"AimTarget"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](#the-aim-targets-example) | `"AimTarget"` at `examples/aim-targets/make-assets.py` line 31 |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- Without the registration nothing happens: unlike `SpawnPoint` or `Rotate`, the engine
  does not read this property by itself.
- A higher priority wins: with the camera's `priority` setting at 1, a target of
  priority 1 beats one of priority 0 anywhere in the cone. Give crates −1.
- The entity needs a `GlobalTransform`, which every object of a spawned scene has.
- Taking the component off an entity (it died, it became a friend) stops its help.
- The converter prints nothing for it.
- The guide: [Aim assist by property](#aim-assist-by-property).

### The `AimHeight` property

#### What it does

Lifts the point that aim assist aims at above the object's origin. A figure's origin is
at its feet; `AimHeight` = 1.2 makes the help aim at its chest.

#### Where to put it in Blender

On the **object that has an [`AimTarget`](#the-aimtarget-property) property**, beside it: Object
tab → Custom Properties → New. Without `AimTarget` on the same object it does nothing.

#### Value and default

| | |
|---|---|
| Value | A number: metres above the object's origin, in the object's own space |
| Default | 0: aim at the origin |

#### What it becomes in the game

The `offset` of the object's [`AimTarget`](reference.md#aimtarget):
`Vec3::Y * AimHeight`. It is not registered by itself: the component reads it when it
is made from the `AimTarget` property. See
[Aim assist by property](#aim-assist-by-property-1).

#### Example

In Blender, on the object `Grunt`:

```text
AimTarget = on
AimHeight = 1.6
```

In Rust, the component that comes out, and the same thing in code:

```rust
AimTarget { priority: 1.0, offset: Vec3::Y * 1.6 }

commands.spawn((enemy, AimTarget { offset: Vec3::Y * 1.2, ..default() }));
```

#### Shown by

- [`aim-targets`](#the-aim-targets-example): every target of `LVL_Range` has
  `AimHeight` = 1.6, the middle of its head: each figure is a post with a head and its
  origin at its feet. The example checks what the properties became.

#### Used in

Every example in which `"AimHeight"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](#the-aim-targets-example) | `"AimHeight"` at `examples/aim-targets/make-assets.py` line 31 |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- The value must be a number: text counts as 0.
- Only up and down. For a point off to the side, set `AimTarget::offset` in code.
- The offset is in the object's own space, so it turns and scales with the object.
- It is read once, when the entity is given its properties. To change it later, change
  the component.
- The converter prints nothing for it.
- The guide: [Aim assist by property](#aim-assist-by-property).

## The examples of this chapter

### The `targets` example

#### What it shows

Hit queries: a crosshair that finds the first thing under it; shots that skip the shooter,
pass through a trigger and a friend and stop at a wall; a swing that hits the two crates
in front once each; aim assist.

#### Picture

![The example targets on screen](images/examples/targets.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc targets --run` |
| In a browser | `./x web targets --run` |
| On a console | `./x ps2 targets --release --run` |
| Its checks | `./x pc targets --test`, `./x web targets --test`, `./x ps2 targets --release --test` |

#### Controls

Right stick: aim. L2 held: aim closer. R2 while aiming: fire. R2 otherwise: swing. In a
test and on a console a script plays the first seconds.

#### What it checks

16 checks in a run on a PC (`./x pc targets --test`); the program prints each with `ok` or
`FAIL`:

- four shots were fired
- a shot at a target hits that target, at its near side
- a shot at a target hits that target, at its near side
- the targets shot were hit once each and turned red
- a shot at the target behind the wall passes the friend and the trigger and stops at the
  wall
- a shot into the sky meets nothing
- the shooter's own collider is met unless it is skipped
- the friend and the trigger were in the way of the shot at the wall
- colliders alone are found through the wall
- the swing hit the two crates in front, once each, and not the one behind
- the blade was in the crates on several frames
- the crosshair finds the floor when no target is under it
- hit queries were counted, and tested few colliders
- aim assist leaves a target outside its cone alone
- aim assist draws the aim onto a target inside its cone, without going past
- something was drawn

The source has 15 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 311 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 320 |
| [Hit queries: shots and swings](#hit-queries-shots-and-swings) | `HitFilter` at `src/lib.rs` line 467; `FirstHit` at line 159; `HitOnce` at line 168 |
| [Aim assist](#aim-assist-1) | `Assist` at `src/lib.rs` line 103; `AssistPrefer` at line 108; `AssistHelp` at line 175 |
| [Aim assist by property](#aim-assist-by-property-1) | `Assist` at `src/lib.rs` line 103 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 187 |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.screen_to_ray` at `src/lib.rs` line 492; `View` at line 458 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 207 |
| [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 254; `Overlaps` at line 460 |
| [Debugging tools](debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 199; `DebugDraw` at line 593 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 347 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 348; `GamepadButton` at line 392 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 353 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 242; `Camera3d` at line 300 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 618 |
- **Engine types:** [`Assist`](reference.md#assist),
  [`AssistHelp`](reference.md#assisthelp), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Collider`](reference.md#collider),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`DebugDraw`](reference.md#debugdraw), [`DebugPlugin`](reference.md#debugplugin),
  [`Display`](reference.md#display), [`FirstHit`](reference.md#firsthit),
  [`FrameStats`](reference.md#framestats), [`HitFilter`](reference.md#hitfilter),
  [`HitOnce`](reference.md#hitonce), [`HitStats`](reference.md#hitstats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Overlaps`](reference.md#overlaps),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Text`](reference.md#text), [`View`](reference.md#view). Crates under them:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/targets/src/lib.rs`.

#### See also

- Guide: [Hit queries: shots, aiming and
  swings](#hit-queries-shots-aiming-and-swings)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `aim` example

#### What it shows

Aim assist and nothing else: a view turned with the right stick and five targets round it,
one of them behind a wall. The target that helps turns orange, and the turn and the
stick's slow-down are on screen.

#### Picture

![The example aim on screen](images/examples/aim.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc aim --run` |
| In a browser | `./x web aim --run` |
| On a console | `./x ps2 aim --release --run` |
| Its checks | `./x pc aim --test`, `./x web aim --test`, `./x ps2 aim --release --test` |

#### Controls

Right stick: turn the view. Cross: assist on or off. Square: the target nearest the
middle, or the nearest in metres. In a test and on a console a recording plays the first
seconds.

#### What it checks

10 checks (`./x pc aim --test`); the program prints each with `ok` or `FAIL`:

- the recording pressed the four buttons
- outside the cone nothing moves
- inside the cone the near target pulls and slows the stick
- the pull closes every frame and never passes
- the target behind the wall never pulls
- Centre takes the target nearest the middle, Nearest the nearest in metres
- each keeps its own target, and Nearest draws the view across to the one beside
- with the assist off nothing moves
- the wall is between the eye and the walled target
- something was drawn

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 253 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 264 |
| [Aim assist](#aim-assist-1) | `Assist` at `src/lib.rs` line 76; `AssistPrefer` at line 81; `AssistHelp` at line 160 |
| [Aim assist by property](#aim-assist-by-property-1) | `Assist` at `src/lib.rs` line 76 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 171 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 208 |
| [Rays](collision.md#rays) | `.ray` at `src/lib.rs` line 528 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 294 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 295; `GamepadButton` at line 116 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 308 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 302; `self_play` at line 281 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 217; `Camera3d` at line 243 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 438 |
- **Engine types:** [`Assist`](reference.md#assist),
  [`AssistHelp`](reference.md#assisthelp),
  [`AssistPrefer`](reference.md#assistprefer), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Collision`](reference.md#collision),
  [`Color`](reference.md#color), [`Controllers`](reference.md#controllers),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Port`](reference.md#port),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Recording`](reference.md#recording), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/aim/src/lib.rs`.

#### See also

- Guide: [Aim assist](#aim-assist)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `aim-targets` example

#### What it shows

Aim assist by property: a small range made by a script the way Blender would export it.
Objects with the `AimTarget` property are targets, a decoy without it is never helped, a
higher priority wins over a target nearer the middle, and the camera keeps its target
while the view shakes. The properties `Points` and `Team` become the game's own
components.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc aim-targets --run` |
| In a browser | `./x web aim-targets --run` |
| On a console | `./x ps2 aim-targets --release --run` |
| Its checks | `./x pc aim-targets --test`, `./x web aim-targets --test`, `./x ps2 aim-targets --release --test` |

#### Controls

Right stick: turn the view. In a test and on a console a recording plays the first seconds.

#### What it checks

11 checks (`./x pc aim-targets --test`); the program prints each with `ok` or `FAIL`:

- the objects with the AimTarget property, and only they, are targets
- a property's value is the component's: priority 3, a switch 1, aim 1.6 m up
- the game's own properties became its components: Points from a number, Team from text
- an object without AimTarget is never helped (as a target it would be)
- a higher priority wins over a target nearer the middle
- and draws the view across to itself, never past it
- with stickiness the help stays on one of two equal targets while the view shakes
- without it the help flips between them every frame
- removing AimTarget at run time stops the help, inserting it again restores it
- removing AimAssist sets the camera's help to none; another aiming entity goes on
- something was drawn

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 213 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 171; `SceneId` at line 136 |
| [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections) | the file `assets/levels/LVL_Range.glb` |
| [Aim assist](#aim-assist-1) | `Assist` at `src/lib.rs` line 55; `AssistPrefer` at line 60 |
| [Aim assist by property](#aim-assist-by-property-1) | `AimTarget` at `src/lib.rs` line 145; `AimAssist` at line 190; `AimFrom` at line 201; `AimHelp` at line 143; `Assist` at line 55 |
| [The `AimTarget` property](#the-aimtarget-property) | `"AimTarget"` at `make-assets.py` line 31 |
| [The `AimHeight` property](#the-aimheight-property) | `"AimHeight"` at `make-assets.py` line 31 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/levels/LVL_Range.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 151 |
| [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 70; `Value` at line 70 |
| [Properties that become components](blender-properties.md#properties-that-become-components) | `FromProperty` at `src/lib.rs` line 69; `Value` at line 70 |
| [Your own properties](blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 153; `.property_with` at line 155; `Properties` at line 70 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 258 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 259 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 221 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 355; `Camera3d` at line 184 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 427 |
- **Engine types:** [`AimAssist`](reference.md#aimassist),
  [`AimFrom`](reference.md#aimfrom), [`AimHelp`](reference.md#aimhelp),
  [`AimTarget`](reference.md#aimtarget), [`Assist`](reference.md#assist),
  [`AssistPrefer`](reference.md#assistprefer), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`FromProperty`](reference.md#fromproperty), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Properties`](reference.md#properties),
  [`PropertyApp`](reference.md#propertyapp), [`Ps2Plugin`](reference.md#ps2plugin),
  [`SceneId`](reference.md#sceneid), [`Scenes`](reference.md#scenes),
  [`Text`](reference.md#text), [`Value`](reference.md#value). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/aim-targets/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/aim-targets/src/lib.rs`, `examples/aim-targets/make-assets.py`.

#### See also

- Guide: [Your own properties as
  components](blender-properties.md#your-own-properties-as-components), [Aim assist by
  property](#aim-assist-by-property)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
