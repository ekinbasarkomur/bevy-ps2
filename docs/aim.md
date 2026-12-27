# Shots, swings and aiming

A game with something to shoot at, or to hit with a sword, keeps asking the same three
things: what is under the crosshair, what did this shot hit, and whom does this blade
reach? This chapter is about asking them. It is also about helping a player who aims
with a controller's stick: a target near the middle of the screen draws the view gently
onto itself.

![Seen from behind the player, a yellow box: two orange crates in front of it, two red balls further off, a brown wall, a white crosshair and thin lines for the shots; the top line reads 2/3, CRATES 2, WALL 16.0 M, QUERIES 3](images/aim/swing.png)
*`targets` after four shots and a swing. The two balls that were shot are red, the two
crates the blade passed through are orange, and the crate behind the player (bottom
edge) is untouched. The thin lines are the shots, drawn by the debug tools.*

Everything here is asked about **colliders**: a ball or a box that an entity carries as
a [`Collider`](reference.md#collider) component, on one or more
[**layers**](glossary.md#collision-and-physics) (bits whose meaning the game decides:
player, enemy, crate).
[Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)
explains them, and this chapter starts where that one ends. The level's own floor and
walls (its [`Collision`](reference.md#collision), see [Collision](collision.md)) can
be asked in the same breath.

**Console status.** The three examples of this chapter (`targets`, `aim` and `aim-targets`)
passed on a console on 27 December 2026, as on a PC and in a browser. No time has been
measured there.

## In this chapter

| You want | Use | Part |
|---|---|---|
| What is under the crosshair; which entity a shot hit | [`View::aimed_at`](reference.md#hit-queries), `Overlaps::first_hit`, `ray_colliders` | [Hit queries: shots and swings](#hit-queries-shots-and-swings) |
| Everything a punch or a blade reaches, each counted once | `Overlaps::hits_in_ball`, `hits_in_capsule`, [`HitOnce`](reference.md#hitonce) | [A swept blade](#a-swept-blade) |
| Help for a stick that aims | [`Assist`](reference.md#assist) | [Aim assist](aim/assist.md#aim-assist) |
| The same with no list of targets: mark them, in Blender or in code | [`AimTarget`](reference.md#aimtarget), [`AimAssist`](reference.md#aimassist), [`AimHelp`](reference.md#aimhelp) | [Aim assist by property](aim/targets-by-property.md#aim-assist-by-property) |
| To mark a target in Blender | the custom properties `AimTarget` and `AimHeight` | [The `AimTarget` property](aim/targets-by-property.md#the-aimtarget-property), [The `AimHeight` property](aim/targets-by-property.md#the-aimheight-property) |

Three examples, each read through from its first line:
[`targets`](#the-targets-example) (shots and a swing),
[`aim`](aim/assist.md#the-aim-example) (the assist alone) and
[`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) (targets marked by a property).

## Hit queries: shots and swings

Once a frame the engine works out where every collider is (the overlap pass of
[Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)) and
keeps the list in the resource [`Overlaps`](reference.md#overlaps). A **hit query** asks
that list a question: what does this line meet, what does this moving ball meet, what
is inside this ball or along this capsule (a capsule is a line with a thickness: a
blade)? The answer names the entity, so the game can take health off it.

| Question | Method on `Overlaps` | Answer |
|---|---|---|
| The first collider along a ray | `ray_colliders(from, direction, reach, filter)` | [`ColliderHit`](reference.md#colliderhit): `entity`, `distance`, `point`, `normal` |
| The first collider a moving ball meets | `sweep_ball_colliders(from, to, radius, filter)` | `ColliderHit` |
| The first thing at all, the level or a collider | `first_hit(Some(&collision), from, direction, reach, filter)`, `first_ball_hit(Some(&collision), from, to, radius, filter)` | [`FirstHit`](reference.md#firsthit): `Level(Hit)` or `Collider(ColliderHit)` |
| What is under the crosshair | [`View::aimed_at`](reference.md#hit-queries)`(&overlaps, Some(&collision), reach, filter)` (on `View`, not on `Overlaps`) | `FirstHit` |
| Every collider in a ball (a punch, a blast) | `hits_in_ball(centre, radius, filter, &mut list)` | the entities, in `list` |
| Every collider along a capsule (a blade) | `hits_in_capsule(a, b, radius, filter, &mut list)` | the entities, in `list` |

There is nothing to switch on: give the things that can be hit a `Collider` and call
the methods. A game that never calls them has none of their code.

### The smallest working code

`examples/targets` asks every frame what is under the middle of the screen, and turns
its crosshair red over a target:

From `examples/targets/src/lib.rs`, lines 457-480:

```rust
fn aim(
    view: Res<View>,
    level: Res<Level>,
    overlaps: Res<Overlaps>,
    mut story: ResMut<Story>,
    players: Query<Entity, With<Player>>,
    targets: Query<(), With<Target>>,
    mut crosshair: Query<&mut Quad, With<Crosshair>>,
) {
    let Ok(player) = players.single() else { return };
    let filter = HitFilter::mask(SHOT).skipping(player);
    story.aimed = view.aimed_at(&overlaps, Some(&level.0), REACH, filter);
    let on_target = story
        .aimed
        .and_then(|hit| hit.entity())
        .is_some_and(|entity| targets.contains(entity));
    for mut quad in &mut crosshair {
        quad.color = if on_target {
            Color(255, 60, 60)
        } else {
            Color(255, 255, 255)
        };
    }
}
```

Line by line:

- [`View`](reference.md#view) is the camera the last frame was drawn from: what the
  player saw when they pressed the button. `aimed_at` makes a ray from it through the
  middle of the screen and hands it to `first_hit`.
- `Some(&level.0)` is the level's `Collision` (here a resource of the example's own).
  With it, a wall in front of a target is the answer; with `None` only colliders are
  asked.
- `REACH` is how far the ray goes, 60 m here.
- `filter` says what the question sees: [the next section](#what-a-question-sees-hitfilter).
- The answer is an `Option<FirstHit>`: `None` is the sky. `hit.entity()` is the entity
  for a collider and `None` for the level; `hit.distance()`, `hit.point()` and
  `hit.normal()` work for both.
- The entity may be any collider the filter sees. `targets.contains(entity)` asks
  whether it is one of the things the game cares about. Always ask (`contains`,
  `Query::get`), never unwrap: the list is from the end of the last frame, and the
  entity may have been despawned since.

A shot is then only "do something to what the crosshair is over":

From `examples/targets/src/lib.rs`, lines 492-501:

```rust
    let (from, direction) = view.screen_to_ray(Vec2::ZERO);
    let hit = story.aimed;
    story.shots.push((from, from + direction * REACH, hit));
    // The entity hit may be any collider the filter sees: ask whether it is a target.
    if let Some(entity) = hit.and_then(|hit| hit.entity())
        && let Ok((mut target, mut mesh)) = targets.get_mut(entity)
    {
        target.hits += 1;
        mesh.color = Color(230, 50, 50);
    }
```

To tell the two kinds of answer apart, match on it, as the example's line of text does:

From `examples/targets/src/lib.rs`, lines 575-579:

```rust
    let under = match story.aimed {
        Some(FirstHit::Collider(hit)) => format!("{:.1} M", hit.distance),
        Some(FirstHit::Level(hit)) => format!("WALL {:.1} M", hit.distance),
        None => "NOTHING".into(),
    };
```

### What a question sees: `HitFilter`

A [`HitFilter`](reference.md#hitfilter) has three parts: the layers it sees (`mask`),
one entity it never sees (`skip`), and whether it sees triggers. `targets` gives every
kind of thing a layer of its own:

From `examples/targets/src/lib.rs`, lines 49-56:

```rust
/// What a collider is, one bit each: the `layers` of [`Collider`]. The game decides.
const PLAYER: u16 = 1;
const TARGET: u16 = 2;
const FRIEND: u16 = 4;
const CRATE: u16 = 8;
const ZONE: u16 = 16;
/// Everything but friends: what a shot sees.
const SHOT: u16 = !FRIEND;
```

- **`HitFilter::mask(SHOT)`** sees every layer but `FRIEND`: a shot passes through a
  friend as if it were not there.
- **`.skipping(player)`** leaves out the shooter. In `targets` the camera stands behind
  the player, so the ray from the camera would meet the player's own box first.
- **Triggers** are left out unless the filter says `.with_triggers()`: a trigger is a
  place to be in, not a thing to hit, and a shot passes through it.

The friend and the trigger of the example stand in the line of its third shot:

From `examples/targets/src/lib.rs`, lines 275-287:

```rust
    // A friend in the line of fire, on a layer the shot does not see.
    commands.spawn((
        Collider::sphere(0.5).with_layers(FRIEND, 0),
        Mesh3d::new(ball, Color(90, 140, 240)),
        Transform::from_translation(FRIEND_AT),
    ));
    // A trigger every shot crosses: a volume to be in, not a thing to hit.
    commands.spawn((
        Collider::cuboid(Vec3::new(8.0, 3.0, 0.5))
            .with_layers(ZONE, 0)
            .as_trigger(),
        Transform::from_xyz(0.0, 3.0, -4.0),
    ));
```

`with_layers(FRIEND, 0)` is "on the layer `FRIEND`, noticing nothing itself": the second
number is the collider's own mask for the overlap pass, which hit queries do not use.
The example's checks then ask the same line again with other filters, to prove that
both were really in the way, and that colliders alone are found through a wall:

From `examples/targets/src/lib.rs`, lines 700-716:

```rust
    let friend = overlaps.ray_colliders(from, to - from, REACH, HitFilter::mask(FRIEND));
    let zone = overlaps.ray_colliders(
        from,
        to - from,
        REACH,
        HitFilter::mask(SHOT).skipping(player).with_triggers(),
    );
    t.check(
        "the friend and the trigger were in the way of the shot at the wall",
        friend.is_some_and(|hit| hit.distance < 13.0)
            && zone.is_some_and(|hit| friend.is_some_and(|f| hit.distance < f.distance)),
    );
    let through = overlaps.ray_colliders(from, to - from, REACH, HitFilter::mask(TARGET));
    t.check(
        "colliders alone are found through the wall",
        through.is_some_and(|hit| Some(hit.entity) == target_at(TARGETS[2]).map(|(e, _)| e)),
    );
```

`ray_colliders`, `sweep_ball_colliders`, `hits_in_ball` and `hits_in_capsule` never look
at the level. Only `first_hit`, `first_ball_hit` and `aimed_at` do, and only when they
are given one.

### A swept blade

A swing is not one line but a blade that is somewhere for several frames. Ask each
frame which colliders the blade is in (`hits_in_capsule` from the hilt to the tip, with
half the blade's thickness as the radius), and let a [`HitOnce`](reference.md#hitonce)
remember who was hit, so that a crate the blade is in for five frames is hit once.

A blade also turns a long way between two frames: at the tip, often further than the
blade is thick. Asking only where the blade is now misses what the tip passed through
in between. So ask twice a frame, with one `HitOnce` for the whole swing:

1. along the blade now, hilt to tip;
2. along the path of the tip, from where it was last frame to where it is now.

This is the swing of `targets`, from the frame it begins:

From `examples/targets/src/lib.rs`, lines 516-550:

```rust
    if aim.swing && story.swing_from.is_none() {
        story.swing_from = Some(stats.frame);
        story.swing.reset();
    }
    // ...
    // The blade's direction: from 70° right of the facing to 70° left.
    let angle = (70.0 - 140.0 * step as f32 / SWING_FRAMES as f32).to_radians();
    let facing = player.rotation * Quat::from_rotation_y(-angle);
    let hilt = player.translation + player.rotation * CHEST;
    let tip = hilt + facing * Vec3::new(0.0, -0.4, -BLADE);
    let filter = HitFilter::mask(CRATE);
    // The blade where it is, and the path of its tip since last frame: a fast swing
    // moves the tip further than the blade is thick.
    for (a, b) in [(hilt, tip), (if step == 0 { tip } else { story.tip }, tip)] {
        overlaps.hits_in_capsule(a, b, EDGE, filter, &mut found);
        for &entity in found.iter() {
            story.blade_touches += 1;
            if story.swing.first_time(entity) {
                story.crates_hit += 1;
                if let Ok(mut mesh) = crates.get_mut(entity) {
                    mesh.color = Color(250, 150, 40);
                }
            }
        }
    }
    story.tip = tip;
    story.blade = Some((hilt, tip));
```

- `story.swing` is the `HitOnce`. `reset()` forgets everyone when a swing begins;
  `first_time(entity)` is `true` once for each entity until the next reset.
- `found` is a `Local<Vec<Entity>>`: a list the system keeps from frame to frame.
  `hits_in_capsule` empties it and fills it again, so nothing is allocated once it has
  grown large enough.
- On the first frame of a swing (`step == 0`) there is no "last frame", so the path is
  from the tip to itself.
- The example's blade hangs on nothing: its hilt and tip are worked out from the
  player's place. For a sword on a hand bone, take the hilt from the hand's
  `GlobalTransform` (`translation()`) and the tip from a point along it
  (`transform_point`), and keep the `HitOnce` and the last tip in a component on the
  sword instead of in a resource.

The path of the tip is a straight line, while the tip really moves round an arc. For a
blade that turns more than about a quarter turn in one frame, ask along two or three
points of the arc instead. A punch is the same with `hits_in_ball(fist, radius, ..)`.

![The same view as at the top of this chapter, but the crate behind the player, at the bottom edge, is orange too, and the top line reads CRATES 3](images/aim/swing-full-circle.png)
*The swing made a full circle (`70.0 - 140.0 * step` changed to `180.0 - 360.0 * step`):
the tip now moves almost a metre a frame, and the crate behind is hit as well. Compare
the picture at the top of this chapter.*

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `HitFilter::ALL` (also `HitFilter::default()`) | | Every layer, no entity skipped, no triggers |
| `HitFilter::mask(bits)` | | Only colliders with one of these bits in their `layers` |
| `.skipping(entity)` | nobody | An entity never hit (the shooter) |
| `.with_triggers()` | off | Triggers are hit too |
| `reach` (rays) | | Metres; 0 or less finds nothing. `direction` may have any length but zero |
| `radius` (balls, capsules) | | Metres; a negative one counts as 0 |
| `ColliderHit::distance` | | Metres from the start; 0 when the ray starts inside the shape or the ball already overlaps it |
| `ColliderHit::normal` | | The way the surface faces, length 1, towards where the ray came from |
| `HitOnce::first_time(entity)`, `contains(entity)`, `hit()`, `reset()` | empty | Who has been hit since the last reset, in the order they were first hit |
| [`HitStats::total()`](reference.md#hitstats), `.since(earlier)` | | Running counts of questions asked and shapes tested |

### Try changing

Edits to `examples/targets/src/lib.rs`; the example has 16 checks.

| Change | What you see | What the checks report |
|---|---|---|
| Do not skip the shooter: in `aim`, `HitFilter::mask(SHOT).skipping(player)` becomes `HitFilter::mask(SHOT)` | The crosshair is always over the player's own box: the text reads about 1.4 M, the crosshair never turns red and no target is hit | 12 passed, 4 failed: both "a shot at a target hits that target, at its near side", "the targets shot were hit once each and turned red", "a shot at the target behind the wall passes the friend and the trigger and stops at the wall" |
| Let shots see friends: `const SHOT: u16 = !FRIEND;` becomes `const SHOT: u16 = u16::MAX;` | The third shot stops at the blue ball | 15 passed, 1 failed: "a shot at the target behind the wall passes the friend and the trigger and stops at the wall" |
| Let shots see triggers: add `.with_triggers()` to the filter in `aim` | Every shot stops in mid-air about 5.3 m from the camera, at the unseen trigger box; no target turns red | The same four checks fail as in the first row |
| Leave the level out: in `aim`, `Some(&level.0)` becomes `None` | The third shot goes through the wall: the text reads 19.7 M, never WALL, and the third target is hit | "a shot at the target behind the wall passes the friend and the trigger and stops at the wall" fails |
| Count without `HitOnce`: in `swing`, `if story.swing.first_time(entity) {` becomes `if true {` | CRATES counts up to 20 instead of 2: every frame the blade is in a crate counts | "the swing hit the two crates in front, once each, and not the one behind" fails (tried in one run with the row above: 14 passed, 2 failed) |
| A fast swing: `const SWING_FRAMES: u32 = 10;` becomes `2` | The blade jumps 70 degrees a frame. Both crates in front still turn orange: the tip's path finds them | All 16 checks still pass (the blade touched a crate 4 times instead of 20) |
| The same fast swing without the second question: also change the `for` line to `for (a, b) in [(hilt, tip)] {` | Only one crate turns orange: the blade was never *in* the other on any frame, it jumped over it | 14 passed, 2 failed: "the swing hit the two crates in front, once each, and not the one behind", "the blade was in the crates on several frames" |
| A short reach: `const REACH: f32 = 60.0;` becomes `12.0` | Only the first target (9.3 m from the camera) can be shot. The second is 12.1 m away and the wall 16.2 m: the text reads NOTHING there | Five checks fail: one "a shot at a target hits that target, at its near side", "the targets shot were hit once each and turned red", "a shot at the target behind the wall ...", "colliders alone are found through the wall", "the crosshair finds the floor when no target is under it" |

### Common mistakes

- **Every shot hits something a metre or two away**: the shooter's own collider. Skip
  it: `.skipping(player)`.
- **A shot goes through a wall**: the question was `ray_colliders`, which does not look
  at the level, or `first_hit` was given `None`. For a punch or a blast that walls
  should block (`hits_in_ball`), ask the level's
  [`Collision::segment`](collision.md#rays) from the fist to each entity found.
- **An enemy just spawned cannot be hit; one just despawned still is**: colliders are
  where the overlap pass put them at the end of the last frame, the same places their
  `GlobalTransform`s hold during `Update`. One spawned this frame is not in the list
  until the frame ends. One despawned since is still named: ask with `Query::get`.
- **A target takes damage on every frame of a swing**: no `HitOnce`, or it is never
  `reset()` and so the second swing hits nobody.
- **A fast blade misses**: the tip moved further in a frame than the blade is thick.
  Ask the second question, along the tip's path.
- **In a game seen from behind, a shot hits what the gun could not reach**: `aimed_at`
  starts at the camera. Fire from the gun towards the point it found (or towards the
  far end, when it found nothing), so that what is between the gun and the target is
  not missed.
- **A hit point on a turned box is a little off**: a box is tested as the box round it
  that lies along the world's axes, as in the overlap pass. A ball is exact, and a ball
  swept against a box meets round edges and corners, as it should.

### Used in

Every example in which `HitFilter`, `FirstHit`, `HitOnce`, `HitStats`, `.aimed_at`,
`.hits_in_capsule` or `.ray_colliders` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `HitFilter` at `examples/blast/src/lib.rs` line 72 | Its blade and rocket hit dummies and barrels only |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `HitFilter` at `examples/hitboxes/src/lib.rs` line 211; `.hits_in_capsule` at line 349 | The swing hits only dummies; the same question is asked by hand to compare |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `HitFilter` at `examples/projectiles/src/lib.rs` line 270; `FirstHit` at line 547 | Balls and shots hit only dummies; the checks read what the first hit was |
| [`reactions`](hits/reactions.md#the-reactions-example) | `HitFilter` at `examples/reactions/src/lib.rs` line 362 | The blade hits only dummies |
| [`targets`](#the-targets-example) | `HitFilter` at `examples/targets/src/lib.rs` line 467; `FirstHit` at line 159; `HitOnce` at line 168; `HitStats` at line 179; `.aimed_at` at line 468; `.hits_in_capsule` at line 538; `.ray_colliders` at line 700 | The crosshair and the shots (`aimed_at`), the swing (`hits_in_capsule`, `HitOnce`), the cost on screen (`HitStats`), and other filters asked along the same lines in its checks |
| [`thicket`](rules/thicket.md#the-thicket-example) | `HitFilter` at `examples/thicket/src/kinds/beetle.rs` line 84 | The hoe and the jars see only the pests' layer, a beetle's jaws only the gardener's |

No other example asks a hit query yet, so there is nowhere else to try it.

### What it costs

Console status: **passed on a console**, in `targets`, `hitboxes` and `projectiles` (27
December 2026). No time has been measured.

- **What a question looks at.** The overlap pass keeps the colliders sorted from left to
  right (by the low x of the box round each). A question walks that list up to the
  first collider that begins to the right of the question's own box, compares boxes on
  the way, and tests exactly only the colliders whose boxes it crosses and whose layer
  the filter sees. So the cost of a shot or a crosshair that says which entity it hit,
  and of a punch's or a blade's reach, is the colliders whose boxes the question
  crosses.
- **The level's part.** `first_hit` asks the colliders first, and then the level only
  as far as the collider it found: a shorter line looks at fewer of the level's
  squares. That part is counted in
  [`CollisionStats`](collision/costs.md#what-collision-costs-and-its-limits), like any
  ray.
- **Counting.** [`HitStats`](reference.md#hitstats) counts questions (`queries`) and
  colliders tested exactly (`shapes`) since the game began. Take the difference of two
  for one frame's share (the code is below). With its nine colliders, `targets` asks
  at most three questions in a frame and tests fewer than ten shapes (its check "hit
  queries were counted, and tested few colliders").
- **Memory.** Nothing is allocated by a ray or a sweep. `hits_in_ball` and
  `hits_in_capsule` write into the list you hand them; a `HitOnce` keeps a list that
  grows to the most entities one swing has hit.
- **Not yet: the surface type** (stone, grass, wood) of a level hit. It needs one byte
  per collision triangle from the converter and waits for a game that needs it.
- **Debug drawing** (the `debug` feature): `DebugDraw::first_hit(from, to, hit, colour)`
  draws a shot and where it stopped, `DebugDraw::capsule_between(a, b, radius, colour)`
  a blade ([Debugging tools](debugging.md#debugging-tools)).

The counting, as `targets` does it to show the numbers on screen:

From `examples/targets/src/lib.rs`, lines 554-559:

```rust
fn count(mut story: ResMut<Story>) {
    let now = HitStats::total();
    story.work = now.since(story.before);
    story.before = now;
    story.most_queries = story.most_queries.max(story.work.queries);
}
```

## The `targets` example

### What it shows

Hit queries, all of them in one small scene: a crosshair that finds the first thing
under it; four shots that skip the shooter, pass through a trigger and a friend and
stop at a wall; a swing that hits the two crates in front once each; and
[aim assist](aim/assist.md#aim-assist) while aiming. The top line shows targets hit, crates hit,
what the crosshair is over and how far, and this frame's questions and shapes tested.

![Seen from behind the player, a yellow box: a white crosshair on a brown wall, a red ball on the left, a yellow line across the screen; the top line reads 2/3, CRATES 0, WALL 16.2 M, QUERIES 1](images/examples/targets.png)
*`targets` at the moment of its third shot. The crosshair is on the wall that hides the
third target, 16.2 m away; the first target (left) is red from its hit; the yellow
lines are the shots so far.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc targets --run` |
| In a browser | `./x web targets --run` |
| On a console | `./x ps2 targets --release --run` |
| Its checks | `./x pc targets --test`, `./x web targets --test`, `./x ps2 targets --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Right stick | mouse movement | Turns the aim |
| L2, held | right mouse button | Aims closer: the camera moves in, and aim assist works |
| R2 while aiming | left mouse button | Fires at what the crosshair is over |
| R2 otherwise | left mouse button | Swings the blade |

In the PC's window and on the web page the aim is yours from the start; F1 (or "Play by
itself" on the page) starts the script. In a test and on a console the script plays
the first 300 frames (four shots, a swing, two tries of the assist), then the aim is
yours. The keys are the fixed ones of [Keyboard and mouse](input.md#keyboard-and-mouse).

### Its assets

None: everything is made in code. The level is two boxes (the floor and the wall), each
a `Mesh::cuboid` to see and twelve triangles in a `Collision::from_triangles` to hit
([A level made in code](collision.md#a-level-made-in-code)). The places of the
targets, the friend, the wall and the crates are the constants at the top of the file.

### A tour of the source

Everything is in `examples/targets/src/lib.rs`; `src/main.rs` only calls it.

**1. The `App`.**

From `examples/targets/src/lib.rs`, lines 184-203:

```rust
fn main() {
    println!("targets");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Aim>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (control, assist, look, aim, fire, swing, count, hud).chain(),
        )
        .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, draw.after(count));
    }
    app.run();
}
```

`setup` runs once. Each frame, in this order: `control` reads the controller (or the
script) into the resource `Aim`, `assist` helps the aim, `look` puts the camera behind
the player, `aim` asks what the crosshair is over, `fire` and `swing` act on the
buttons, `count` and `hud` report. `checks` is in `First`, so on frame 300 it sees the
whole of frame 299. `Story` is a resource that remembers what happened, for the screen
and the checks.

**2. `setup`: who is on which layer.** The player is a box with a collider on its own
layer, the three targets are balls on `TARGET`, the crates boxes on `CRATE`:

From `examples/targets/src/lib.rs`, lines 251-274:

```rust
    commands
        .spawn((
            Player,
            Collider::cuboid(Vec3::new(0.3, 0.9, 0.3))
                .with_offset(Vec3::Y * 0.9)
                .with_layers(PLAYER, 0),
            Transform::IDENTITY,
        ))
        // ...
    // Targets: balls on the target layer. Their mask is 0: they notice nothing
    // themselves, and the hit queries do not need it.
    let ball = meshes.add(Mesh::sphere(0.5, 6, 10));
    for at in TARGETS {
        commands.spawn((
            Target::default(),
            Collider::sphere(0.5).with_layers(TARGET, 0),
            Mesh3d::new(ball, Color(240, 240, 240)),
            Transform::from_translation(at),
        ));
    }
```

The friend and the trigger are quoted [above](#what-a-question-sees-hitfilter). The
second target stands in the open, the third behind the wall.

**3. `control`: the stick, or the script.** With a player, the right stick turns the
aim, slower over a target (`aim.slow` comes from the assist), and R2 means "fire" while
L2 is held and "swing" otherwise:

From `examples/targets/src/lib.rs`, lines 383-395:

```rust
    // The right stick turns the aim, 2.5 radians a second at full tilt.
    let stick = gamepad.right_stick();
    let turn = if stick.length_squared() < 0.04 {
        Vec2::ZERO
    } else {
        stick * 2.5 * aim.slow * time.delta_secs()
    };
    aim.yaw -= turn.x;
    aim.pitch = (aim.pitch + turn.y).clamp(-1.2, 1.2);
    aim.close = gamepad.pressed(GamepadButton::LeftTrigger2);
    let pressed = gamepad.just_pressed(GamepadButton::RightTrigger2);
    aim.fire = pressed && aim.close;
    aim.swing = pressed && !aim.close;
```

**4. The part that plays by itself.** For the first 300 frames of a test the same
function ignores the controller and follows a table: from which frame to aim at what,
and on which frame to fire.

From `examples/targets/src/lib.rs`, lines 88-95:

```rust
const SCRIPT: [(u32, Vec3, u32); 4] = [
    (20, TARGETS[0], 50),
    (70, TARGETS[1], 100),
    (120, TARGETS[2], 150),
    // Up into the sky: nothing is there.
    (170, Vec3::new(0.0, 60.0, -20.0), 200),
];
const SWING_AT: u32 = 230;
```

`aim_at` works out the yaw and pitch that put a point in the middle of the screen. The
camera's place turns with the yaw, so it tries a few rounds until they settle. From
frame 250 the script tries the assist twice: it puts the aim 0.25 radians beside the
first target (outside the cone) and then 0.07 radians beside it (inside), and leaves
the rest to `assist`.

**5. `assist`, `look`.** `assist` is [aim assist](aim/assist.md#aim-assist) with the camera's place
worked out from the aim (it is quoted there). `look` puts the camera behind the
player's shoulder, turned with the aim, and turns the player.

**6. `aim`, `fire`, `swing`, `count`.** These are the hit queries, each quoted in
[Hit queries](#the-smallest-working-code) and [A swept blade](#a-swept-blade) above.

**7. `draw`** is only there with the `debug` feature (on by default, see the example's
`Cargo.toml`): each shot as a line with a mark where it stopped, and the blade.

From `examples/targets/src/lib.rs`, lines 592-600:

```rust
#[cfg(feature = "debug")]
fn draw(story: Res<Story>, mut debug: ResMut<bevy_ps2::DebugDraw>) {
    for (from, to, hit) in &story.shots {
        debug.first_hit(*from, *to, hit.as_ref(), Color(255, 230, 90));
    }
    if let Some((hilt, tip)) = story.blade {
        debug.capsule_between(hilt, tip, EDGE, Color(255, 255, 255));
    }
}
```

**8. `checks`** runs once, at the start of frame 300, on what `Story` remembers. It also
asks a few questions of its own: the first shot's line again without skipping the
player, and the third shot's line with other filters.

From `examples/targets/src/lib.rs`, lines 684-695:

```rust
    let (from, to) = line(0);
    let own = overlaps.first_hit(
        Some(&level.0),
        from,
        to - from,
        REACH,
        HitFilter::mask(SHOT),
    );
    t.check(
        "the shooter's own collider is met unless it is skipped",
        own.is_some_and(|hit| hit.entity() == Some(player) && hit.distance() < 3.0),
    );
```

### What it checks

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

What they prove:

- **The answer is right** (the two "at its near side" checks, one for each of the first
  two targets): the entity is the target aimed at, the distance is the distance to its
  middle less its radius of 0.5 m, within 5 cm, and the normal faces back at the
  shooter.
- **The filter works** ("passes the friend and the trigger and stops at the wall", "the
  shooter's own collider is met unless it is skipped", "the friend and the trigger were
  in the way"): the third shot ends on the wall's near face with the third target
  untouched; the same lines asked with other filters meet the player, the friend and
  the trigger.
- **The level is only looked at when asked** ("colliders alone are found through the
  wall"; "the crosshair finds the floor when no target is under it").
- **Nothing is an answer too** ("a shot into the sky meets nothing").
- **A swing counts each target once** ("once each, and not the one behind", with "the
  blade was in the crates on several frames" to show that there was something to count
  more than once).
- **The questions are cheap** ("tested few colliders"): never more than four questions
  in a frame, fewer than ten shapes.
- **The assist** (the two "aim assist" checks): 0.25 radians off, the aim stays where
  the script put it; 0.07 radians off, it closes every frame, never passes, and ends
  within 0.02 radians.

### Ideas to change

Edits to `examples/targets/src/lib.rs`, beyond those under
[Try changing](#try-changing) above.

| Change | What happens |
|---|---|
| A full circle: in `swing`, `(70.0 - 140.0 * step` becomes `(180.0 - 360.0 * step` | The blade goes all the way round and the crate behind is hit too (the picture under [A swept blade](#a-swept-blade)); CRATES reads 3. "the swing hit the two crates in front, once each, and not the one behind" fails |
| Put the third crate in front: in `CRATES`, `Vec3::new(0.0, 0.5, 1.6)` becomes `Vec3::new(0.0, 0.5, -1.4)` | Three crates turn orange; the same check fails |
| A shorter blade: `const BLADE: f32 = 1.5;` becomes `0.6` | Only one crate is within reach (CRATES 1); the same check fails |
| A lower wall: in `WALL`, `Vec3::new(6.0, 3.0, -14.0)` becomes `Vec3::new(6.0, 1.0, -14.0)` | The third shot passes over the wall and hits the third target (the text reads 19.7 M). "a shot at the target behind the wall ..." fails, and so does "aim assist leaves a target outside its cone alone": the third target is now in sight, close to where the script parks the aim, and the assist pulls towards it. The wall was hiding it from the assist too |
| Balls that are bigger to hit than to see: in `setup`, `Collider::sphere(0.5).with_layers(TARGET, 0)` becomes `Collider::sphere(1.0).with_layers(TARGET, 0)` | Each shot hits its target half a metre sooner (8.8 m instead of 9.3 m for the first), in the air in front of the ball you see. Both "a shot at a target hits that target, at its near side" fail |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 311 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 320 |
| [Hit queries: shots and swings](#hit-queries-shots-and-swings) | `HitFilter` at `src/lib.rs` line 467; `FirstHit` at line 159; `HitOnce` at line 168; `HitStats` at line 179; `.aimed_at` at line 468; `.hits_in_capsule` at line 538; `.ray_colliders` at line 700 |
| [Aim assist](aim/assist.md) | `Assist` at `src/lib.rs` line 103; `AssistPrefer` at line 108; `AssistHelp` at line 175; `.help` at line 409 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 187 |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.screen_to_ray` at `src/lib.rs` line 492; `View` at line 458 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 207 |
| [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 254; `Overlaps` at line 460; `.with_layers` at line 256 |
| [Trigger zones](collision/colliders-and-triggers.md#trigger-zones) | `.as_trigger` at `src/lib.rs` line 285 |
| [Debugging tools](debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 199; `DebugDraw` at line 593 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 347 |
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

### Console status

Passed on a console on 27 December 2026: 16 of 16 checks. What is still to be looked at and
measured there is written down in `console-todo/aim-assist.md` and
`console-todo/collision.md`.

### Files

`examples/targets/src/lib.rs` (and `src/main.rs`, which only calls it);
`examples/targets/Cargo.toml` has the `debug` feature.
[The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## Related chapters

- [Collision](collision.md): the level's own rays and sweeps, and
  [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers),
  which hit queries are asked of.
- [Cameras](camera.md): `View`, the follow camera and its aiming place.
- [Properties in Blender, components in the game](blender-properties.md): how any
  custom property becomes a component, as `AimTarget` does.
- [The controller](input.md): the sticks and triggers, and recordings that play a game
  by itself.
- [Debugging tools](debugging.md#debugging-tools): drawing shots and blades as lines.
- [What collision costs, and its limits](collision/costs.md#what-collision-costs-and-its-limits).
