# Projectiles and shots

A thrown ball, an arrow, a bullet: each leaves a muzzle and meets something further
on. This page is the part of [Hits](../hits.md) about things that hit from a distance.
A [`Projectile`](../reference.md#projectile) is a ball that flies by itself, frame after
frame, until it meets a target or a wall. A [`Shoot`](../reference.md#shoot) is a shot
too fast to see: the first thing on its line is hit at once. Read
[Health and damage](../rules/health.md#health-and-damage) first: it explains what a hit carries
and what the target does with it.

![Seen from above and behind: six dark muzzles in a row at the near edge of a green floor, white balls standing in lanes in front of them, a blue ball in the second lane, two brown walls, and yellow rings in flight along the lanes; the top line reads HITS 0 HURT 0 DIED 0 STOPPED 0 SHOTS 0](../images/examples/projectiles.png)
*`projectiles` a quarter of a second after every lane fired. The yellow rings are the
balls in flight, drawn by the debug tools; the blue ball is a friend that the second
lane's balls pass through.*

**Console status.** `projectiles` passed on a console on 27 December 2026, as on a PC and in a
browser ([console-todo/hits.md](../../console-todo/hits.md) lists what to measure there).

On this page:

| You want | Use | Part |
|---|---|---|
| A ball or an arrow that flies | `Projectile`, fired by a [`Launch`](../reference.md#launch) on the muzzle | [Projectiles](#projectiles) |
| No entity spawned for each shot | [`Magazine`](../reference.md#magazine) | [A magazine](#a-magazine-no-spawning-in-play) |
| A bullet that arrives at once | `Shoot` on the muzzle | [Shots that arrive at once](#shots-that-arrive-at-once) |
| What is under the crosshair, every frame | [`AimProbe`](../reference.md#aimprobe) on the camera | [What is under the crosshair](#what-is-under-the-crosshair) |
| Balls and shots to stop at walls | [`InLevel`](../reference.md#inlevel), or a level loaded through `Levels` | [Walls: which level](#walls-which-level) |
| All of it running | | [The `projectiles` example](#the-projectiles-example) |

## Projectiles

A `Projectile` is a component on an entity with a `Transform`. Each frame the engine
pulls it down by its gravity, moves it by its velocity, and tests the whole stretch it
moved as a ball that slides along it. So it cannot pass through a thin wall or a small
target between two frames, however fast it is. What it meets gets a
[`HitLanded`](../hits.md#reading-the-messages) message, and its
[`Health`](../rules/health.md#health-and-damage) goes down.

### The smallest working code

A game rarely works out where a ball starts and which way it flies. It puts a
`Launch` on the **muzzle** (any entity with a place in the world: a gun's tip, a hand,
the character) and the engine fires one projectile from there. In
`examples/projectiles` every lane has a muzzle, and one function says what each fires:

From `examples/projectiles/src/lib.rs`:

```rust
fn round(lane: usize) -> Launch {
    let ball = Projectile::new(Vec3::ZERO, BALL)
        .with_radius(BALL_RADIUS)
        .with_filter(HitFilter::mask(DUMMY));
    match lane {
        BOUNCE => Launch::new(
            ball.with_gravity(9.8)
                .on_hit(OnHit::Bounce(0.6))
                .with_life(3.0),
            4.0,
        ),
        PIERCE => Launch::new(ball.on_hit(OnHit::Pierce(2)), 20.0),
        // Up and forwards: it comes down 9.8 metres on.
        LOB => Launch::new(ball.with_gravity(9.8), 10.0).towards(Vec3::new(0.0, 0.6, -0.8)),
        _ => Launch::new(ball, 30.0),
    }
}
```

and firing is one line:

From `examples/projectiles/src/lib.rs`:

```rust
        if launch {
            commands.entity(muzzle).insert(round(lane));
        }
```

- `Projectile::new(Vec3::ZERO, BALL)` is the round as it will be: its own velocity
  (zero here) and its [`Damage`](../rules/health.md#health-and-damage). The launch adds its
  speed to that velocity, so a game can hand the shooter's own velocity on.
- `.with_radius(BALL_RADIUS)` makes it a ball of 15 cm; without it, it is a point.
- `.with_filter(HitFilter::mask(DUMMY))` says which layers it meets
  ([`HitFilter`](../aim.md#what-a-question-sees-hitfilter)).
- `Launch::new(ball, 30.0)` fires it at 30 metres a second along the muzzle's forward
  (its −z). `.towards(direction)` fires another way, in the world's directions;
  `.from(point)` from another point of the muzzle's own space.
- After the frame's `Update` the projectile leaves, and the `Launch` is taken off the
  muzzle again. The muzzle is the round's owner unless the round names one: it is
  never hit by its own ball, and the messages name it as the attacker.

**A launched ball has nothing to see.** Without a magazine, a `Launch` spawns an entity
with a `Transform` and the `Projectile` and nothing else. In the example those lanes
show only the yellow rings of the debug drawing. For a ball with a mesh, give the
muzzle [a magazine](#a-magazine-no-spawning-in-play) of rounds that have one, or spawn
the entity yourself: a `Projectile` with a velocity, a `Mesh3d` and a `Transform` at
the muzzle, with no `Launch` at all.

The projectile's `Transform` is its place in the world. Do not make it a child of
something that moves.

### What it does at a target

| `on_hit` | What happens |
|---|---|
| `OnHit::Stop` (unless set) | It hits the first target and ends there |
| `OnHit::Pierce(n)` | It goes through `n` targets, hitting each once, and ends at the next |
| `OnHit::Bounce(keep)` | It hits and bounces, off targets and off the level, keeping the share `keep` of its speed. It ends when it is slower than half a metre a second after a bounce, or when its time is up |

The level always stops it, or bounces it. Something of its owner's own
[team](../hits.md#who-can-be-hit) is passed through as if it were not there.

When it ends, a [`ProjectileStopped`](../reference.md#projectilestopped) message says
where and why: `by` is `StoppedBy::Target(entity)`, `StoppedBy::Level` or
`StoppedBy::Time`; `at` is the ball's middle; `normal` is the way the surface it met
faces. That is the place for a puff of dust or a mark on the wall. The entity is then
despawned, unless the projectile was made with `.kept()`.

### A magazine: no spawning in play

Spawning an entity for every shot is work a console game avoids. A `Magazine` on the
muzzle holds rounds made once. The second lane of the example has one with two
rounds:

From `examples/projectiles/src/lib.rs`:

```rust
        if lane == STOP {
            let rounds = [0, 1].map(|_| {
                commands
                    .spawn((Mesh3d::new(ball, Color(250, 220, 90)), Transform::IDENTITY))
                    .id()
            });
            commands
                .entity(muzzle)
                .insert((Team(1), Magazine::new(rounds)));
        }
```

Each round is an entity with a mesh and a `Transform`. Each `Launch` on that muzzle
now takes the next round, moves it to the muzzle, turns it along the shot and gives it
the `Projectile`. A round that is not flying is hidden
([`Hidden`](../models/billboards-and-copies.md#hiding-an-entity-and-all-under-it)).
When all are in flight, the oldest is taken again, wherever it is. `.in_sight()`
leaves the rounds in view where they stopped: arrows in a wall.

### Settings and defaults

| `Projectile` | Default | What it is |
|---|---|---|
| `velocity` | | Metres a second, in the world |
| `gravity`, `.with_gravity(g)` | 0 | Metres a second each second, downwards; 0 is a straight line |
| `radius`, `.with_radius(r)` | 0 | The ball's size; 0 is a point |
| `life`, `.with_life(seconds)` | 5 | Seconds until it ends by itself |
| `damage` | | What it does to a target |
| `filter`, `.with_filter(filter)` | `HitFilter::ALL` | Which colliders it meets. Its owner is always skipped |
| `on_hit`, `.on_hit(what)` | `OnHit::Stop` | The table above |
| `owner`, `.owned_by(entity)` | none | Who shot it: named as the attacker, never hit by it. A `Launch` sets its muzzle |
| `despawn`, `.kept()` | despawned | With `.kept()` it stays where it stopped, with `flying` false: an arrow in a wall |
| `turn`, `.turned()` | off | The entity is turned to look along its flight |
| `flying` | true | Whether it is still on its way; the engine leaves one that is not alone |

| `Launch` | Default | What it is |
|---|---|---|
| `Launch::new(round, speed)` | | The round, and the metres a second added along the direction |
| `.from(point)` | the muzzle's origin | Where it leaves from, in the muzzle's own space |
| `.towards(direction)` | the muzzle's forward (−z) | Which way, in the world; any length but zero |

| `Magazine` | Default | What it is |
|---|---|---|
| `Magazine::new(rounds)` | | The round entities, used in turn |
| `.in_sight()` | hidden | Rounds that are not flying stay in view |
| `.rounds()` | | The rounds, in the order they are used |

### Try changing

Edits to `examples/projectiles/src/lib.rs`; the example has 17 checks.

| Change | What you see | What the checks report |
|---|---|---|
| The piercing ball: `OnHit::Pierce(2)` → `Pierce(3)` | It goes through the third dummy too and hits the fourth | 14 passed, 3 failed: "the piercing ball hit three dummies once each and not the fourth", "it went through two and stopped at the third", "every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 ..." |
| The dropped ball: `OnHit::Bounce(0.6)` → `Bounce(0.9)` | It springs back higher each time: by the end of the run it has bounced 2 times instead of 5, and is still in the air | 15 passed, 2 failed: "the dropped ball bounced several times and never sank into the floor", "it came to rest on the floor before its time was up" |
| The lob: `ball.with_gravity(9.8), 10.0)` → `ball, 10.0)` | It flies straight up and away, 24 metres high at the end, and never comes down on its dummy | 14 passed, 3 failed: "the rounds wait hidden, and no entity was added or lost", "the lobbed ball flew over the low wall and came down on the dummy", "every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 ..." |
| The stop lane: `Launch::new(ball, 30.0)` → `6.0` | Five times slower: two balls are in the air at once, and the third has not arrived when the run ends | 12 passed, 5 failed: "three balls stopped at the first dummy and took all of its health", "the third hit killed it, and the message names the muzzle", "each ball stopped at the dummy's near side", "the three balls were the magazine's two rounds, used in turn" and 1 more |

### Common mistakes

- **The ball flies but nothing shows**: a `Launch` without a `Magazine` spawns no
  mesh. See above.
- **The game stops with an error about a message at its first frame**: a system reads
  `ProjectileStopped` or `Shot` before the first projectile or shot exists. Register
  them yourself ([Reading the messages](../hits.md#reading-the-messages)).
- **Balls fly through walls**: the engine does not know which level they are in
  ([Walls: which level](#walls-which-level)).
- **The ball hits the one who threw it**: it was spawned by hand without
  `.owned_by(thrower)`, inside the thrower's collider.
- **A round of the magazine vanishes in mid-flight**: every round was in the air and
  the oldest was taken for the next shot. Make the magazine as large as the most
  rounds that fly at once.
- **A projectile under a moving parent flies in curves**: its `Transform` is read as a
  place in the world. Spawn it without a parent.
- **A piercing ball hits a large enemy twice**: it remembers the last four targets it
  went through. A fifth makes it forget the first.

### Used in

Every example in which `Projectile`, `Magazine`, `OnHit`, `ProjectileStopped` or
`StoppedBy` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `Projectile` at `examples/blast/src/lib.rs` line 430 | A rocket |
| [`projectiles`](#the-projectiles-example) | `Projectile` at `examples/projectiles/src/lib.rs` line 268; `Magazine` at line 230; `OnHit` at line 274; `ProjectileStopped` at line 112; `StoppedBy` at line 445 | Balls that stop, pierce, bounce and are lobbed |
| [`reactions`](reactions.md#the-reactions-example) | `Projectile` at `examples/reactions/src/lib.rs` line 539; `Magazine` at line 382 | Balls, one of them of fire |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Projectile` at `examples/thicket/src/kinds/gardener.rs` line 174 | An ember jar: thrown in an arc, it ends on a pest or on the ground |

### What it costs

Console status: **passed on a console**, in `projectiles` (27 December 2026). No time has been
measured.

- A game without a `Projectile`, a `Launch` or a `Magazine` has none of their code.
- A flying projectile costs one ball sweep through the level and one through the
  colliders each frame; a fast one crosses more of the level's cells
  ([Sweeps: things that move](../collision/sweeps.md#sweeps-things-that-move)). It
  meets at most four things in one frame; what is left of that frame's way is then
  not looked at.
- A `Launch` without a `Magazine` spawns an entity, and the projectile's end despawns
  it. With a magazine nothing is spawned in play: the example's check "the rounds
  wait hidden, and no entity was added or lost" counts the entities.
- A piercing projectile remembers the last four targets it went through.

## Shots that arrive at once

A bullet too fast to see is a line, not a ball. Put a `Shoot` on the muzzle, and after
the frame's `Update` the engine finds the first thing on the line: the level, or a
collider the filter sees. A target gets a `HitLanded`. A
[`Shot`](../reference.md#shot) message says where the line ran and what it met, for a
tracer or a spark on the wall. The `Shoot` is taken off again.

### The smallest working code

From `examples/projectiles/src/lib.rs`:

```rust
        if shoot {
            let shot = Shoot::new(BULLET, 40.0).with_filter(HitFilter::mask(DUMMY));
            commands.entity(muzzle).insert(shot);
        }
```

- `Shoot::new(BULLET, 40.0)`: the damage, and how far the line reaches in metres.
- The line starts at the muzzle and runs along its forward (−z). `.towards(direction)`
  aims it another way; the field `from` moves its start within the muzzle's own space.
- The attacker is the muzzle, or whoever `.owned_by(entity)` names. The attacker is
  never met by its own shot.

`Shot` has four fields: `shooter` (the entity that had the `Shoot`), `from`, `to`
(where the line ended: at what it met, or at its full reach) and `hit`, a
[`FirstHit`](../reference.md#firsthit) that is `Level(..)`, `Collider(..)` or nothing.
The example's check on the wall lane reads them:

From `examples/projectiles/src/lib.rs`:

```rust
        wall_shot.is_some_and(|shot| {
            matches!(shot.hit, Some(FirstHit::Level(_))) && (shot.to.z - HIGH_WALL.1.z).abs() < 0.01
        }) && left("behind wall") == 30.0,
```

A shot that meets a collider of its own [team](../hits.md#who-can-be-hit) stops
there without a hit: `Shot::hit` names the friend and no `HitLanded` is sent. Give
friends a layer the shot does not see if it should pass them. (A projectile passes
them by itself.)

### What is under the crosshair

`AimProbe` on the camera writes what is under the middle of the screen into the
component [`Aimed`](../reference.md#aimed) beside it, every frame: for a crosshair
that changes over a target, a name under the sight, or the point a shot should go to.
It has two fields: `reach` (metres from the camera, 100 unless set) and `filter`
(which colliders it sees: skip the player's own with `.skipping(player)`). `Aimed`
answers `aimed.entity()` (the entity whose collider is aimed at; nothing for the
level) and `aimed.point()`. It counts as changed only when the answer differs.

No example uses `AimProbe` yet. It asks the same question that `examples/targets`
asks by hand each frame, `View::aimed_at`, and
[Hit queries: shots and swings](../aim.md#hit-queries-shots-and-swings) walks through
that code.

In a game seen from behind the character, fire from the gun *towards* the point the
probe found, so that what stands between the gun and the target is not missed: the
direction is `aimed.point()` less the gun's place, given to `Shoot::towards` or
`Launch::towards`.

### Settings and defaults

| `Shoot` | Default | What it is |
|---|---|---|
| `Shoot::new(damage, reach)` | | What it does, and how far it reaches in metres |
| `from` | the muzzle's origin | Where the line starts, in the muzzle's own space |
| `direction`, `.towards(direction)` | the muzzle's forward (−z) | Which way, in the world |
| `filter`, `.with_filter(filter)` | `HitFilter::ALL` | Which colliders it meets. The attacker is skipped unless the filter skips someone else |
| `owner`, `.owned_by(entity)` | the muzzle | Who shoots |

### Try changing

Edits to `examples/projectiles/src/lib.rs`; 17 checks.

| Change | What you see | What the checks report |
|---|---|---|
| `Shoot::new(BULLET, 40.0)` → `Shoot::new(BULLET, 5.0)` | A reach of 5 metres: the lines end in the air, before the wall and before the dummy | 13 passed, 4 failed: "a shot stopped at the wall too, and the dummy behind it is whole", "two shots met the dummy's near side at once", "the second shot killed it: two hits of 25 on 50 health, one death", "every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 ..." |
| `HitFilter::mask(DUMMY)` → `HitFilter::mask(4)` | The shots go through the dummy, which keeps its health. The wall still stops them: a level is not asked for its layer | 14 passed, 3 failed: "two shots met the dummy's near side at once", "the second shot killed it: two hits of 25 on 50 health, one death", "every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 ..." |
| `BULLET`: `Damage::new(25.0)` → `50.0` | The first shot kills; the second still lands on the dead dummy (9 hits) and hurts nobody (8 hurts) | 16 passed, 1 failed: "every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 ..." |

### Common mistakes

- **A shot goes through a wall**: see [Walls: which level](#walls-which-level).
- **A shot stops at a friend and does nothing**: the friend's layer is one the filter
  sees. Teams decide who is *hurt*, layers decide what is *met*.
- **The shot hits the frame after the button**: it does not. It is fired after the
  frame's `Update`, in the same frame; the *messages* are read by `Update` in the
  next one ([When things happen in a frame](../hits.md#when-things-happen-in-a-frame)).
- **In a game seen from behind, the shot hits what the gun could not reach**: it was
  fired from the camera. Fire from the gun towards the point aimed at.

### Used in

Every example in which `Shoot`, `AimProbe` or `Aimed` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `Shoot` at `examples/blast/src/lib.rs` line 447 | A shot that sets off the first barrel |
| [`projectiles`](#the-projectiles-example) | `Shoot` at `examples/projectiles/src/lib.rs` line 317 | Bullets at a dummy, and one at a wall |

### What it costs

Console status: **passed on a console**, in `projectiles` (27 December 2026). A `Shoot` is one
ray through the colliders and, as far as the collider it found, through the level ([what a hit
query costs](../aim.md#what-it-costs)). An `AimProbe` is the same once a frame for each camera
that has one. A game without them has none of their code.

## Walls: which level

Projectiles, shots and the aim probe stop at the level's collision. They find it by
themselves when the level was loaded through [`Levels`](../levels.md). For a level
made in code, or loaded another way, say which one with `InLevel` on the muzzle, on
a projectile you spawn yourself, or on the camera with the probe.

`examples/projectiles` builds its floor and walls in code
([A level made in code](../collision.md#a-level-made-in-code)), so it makes one
`InLevel` and gives it to every muzzle:

From `examples/projectiles/src/lib.rs`:

```rust
    let level = InLevel(scenes.add_collision(Collision::from_triangles(triangles)));
```

From `examples/projectiles/src/lib.rs`:

```rust
        let muzzle = commands
            .spawn((
                Muzzle(lane),
                level,
                Mesh3d::new(barrel, Color(70, 70, 80)),
                Transform::from_translation(at),
            ))
            .id();
```

A `Launch` hands its muzzle's `InLevel` on to the projectile it fires. With neither
an `InLevel` nor a level in play, only colliders are met.

A [`Hitbox`](hit-areas.md#a-hit-area-on-a-blade) does not look at walls: a blade cuts
what it reaches.

### Try changing

Edits to `examples/projectiles/src/lib.rs`; 17 checks.

| Change | What you see | What the checks report |
|---|---|---|
| The muzzles: the line `level,` taken out | The level is not there for them: the ball and the shot of the wall lane go through the wall and hit the dummy behind it, and the dropped ball falls through the floor, 41 metres down at the end | 12 passed, 5 failed: "a ball stopped at the wall, touching it", "a shot stopped at the wall too, and the dummy behind it is whole", "the dropped ball bounced several times and never sank into the floor", "it came to rest on the floor before its time was up" and 1 more |

### Common mistakes

- **Balls fall through the floor of a level made in code**: no `InLevel` on the
  muzzle.
- **A projectile spawned by hand ignores the walls while launched ones do not**: only
  a `Launch` hands the `InLevel` on. Put it on the projectile's entity too.

### Used in

Every example in which `InLevel` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `InLevel` at `examples/blast/src/lib.rs` line 188 | Which level shelters from a blast and stops a rocket |
| [`projectiles`](#the-projectiles-example) | `InLevel` at `examples/projectiles/src/lib.rs` line 207 | The walls made in code |

## The `projectiles` example

### What it shows

Projectiles and shots by components, in six lanes, each with a muzzle at the near
end. From left to right:

![The range at the start: muzzles in front, targets and walls behind](../images/examples/projectiles.png)

- **bounce**: a ball dropped from three metres bounces along the floor until it lies
  still;
- **stop**: three balls, one after the other, from a magazine of two rounds. Each
  passes a friend of the muzzle's own team (the blue ball) and stops at the first
  dummy; the third kills it. The dummy behind is never touched;
- **pierce**: one ball goes through two dummies and stops at the third; the fourth
  is safe;
- **wall**: a ball stops at the level's wall, and so does a shot; the dummy behind
  the wall is safe;
- **lob**: a ball thrown upwards comes down over a low wall onto a dummy;
- **shot**: two shots that arrive at once; the second kills the dummy.

The game only puts a `Launch` or a `Shoot` on a muzzle and reads the messages to
colour the dummies and count. The picture is at the
[top of this page](#projectiles-and-shots).

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc projectiles --run` |
| In a browser | `./x web projectiles --run` |
| On a console | `./x ps2 projectiles --release --run` |
| Its checks | `./x pc projectiles --test`, `./x web projectiles --test`, `./x ps2 projectiles --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| ✕ | Space | Every lane fires again: a ball in the first five, a shot in the sixth |

In a test and on a console a script fires for the first 260 frames; after that the
button is yours. In the PC's window and on the web page it is yours from the start,
and F1 (or "Play by itself" on the page) starts the script. The key is the fixed one
of [Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

None: everything is made in code. The level is three boxes (the floor, the wall
across the wall lane and the low wall across the lob lane), each a `Mesh::cuboid` to
see and twelve triangles in a `Collision::from_triangles` to meet. The places of the
muzzles, the dummies and the walls are the constants at the top of the file.

### A tour of the source

Everything is in `examples/projectiles/src/lib.rs`; `src/main.rs` only calls it.

**1. The `App`.**

From `examples/projectiles/src/lib.rs`:

```rust
    // `record` reads these from the first frame, before the first projectile or shot
    // has registered them.
    .add_message::<ProjectileStopped>()
    .add_message::<Shot>()
    .add_systems(Startup, setup)
    .add_systems(Update, (fire, record, watch, hud).chain())
    .add_systems(First, checks);
```

As in `hitboxes`, the clock steps one TV frame and nothing is registered for the
engine's work. The two `add_message` lines are the exception that
[Reading the messages](../hits.md#reading-the-messages) explains: the first ball is
fired on frame 30, and `record` reads from frame 1.

**2. `setup`** builds the level and its `InLevel`
([Walls: which level](#walls-which-level)), the six muzzles (the second with its
[magazine](#a-magazine-no-spawning-in-play) and `Team(1)`), and the dummies: balls on
the layer `DUMMY` with 30 health (the shot lane's has 50). The dummy called "friend"
also gets `Team(1)` and a blue mesh.

**3. `fire`** puts a `Launch` or a `Shoot` on the muzzles, by the script or when ✕ is
pressed ([quoted above](#the-smallest-working-code)); `round` says what each lane
launches.

**4. `record`** reads the five messages and colours the dummies by their health:

From `examples/projectiles/src/lib.rs`:

```rust
    story.hits.extend(hits.read().copied());
    story.died.extend(died.read().copied());
    story.stopped.extend(stopped.read().copied());
    story.shots.extend(shots.read().copied());
```

**5. `watch`** follows the balls in flight, for the checks only: the lob's height,
how often the bouncing ball turned upwards, and how many balls of the stop lane are
in the air. It finds a lane's balls by their owner:

From `examples/projectiles/src/lib.rs`:

```rust
    let of = |lane: usize| {
        let owner = muzzle(lane).map(|(entity, ..)| entity);
        balls
            .iter()
            .filter(move |(_, ball, _)| ball.flying && ball.owner == owner)
    };
```

**6. `hud`** rewrites the top line ten times a second. **7. `checks`** runs once, at
the start of frame 260.

### What it checks

17 checks in a run on a PC (`./x pc projectiles --test`); the program prints each with
`ok` or `FAIL`:

- three balls stopped at the first dummy and took all of its health
- the dummy behind it and the friend on the muzzle's team were not hit
- the third hit killed it, and the message names the muzzle
- each ball stopped at the dummy's near side
- the three balls were the magazine's two rounds, used in turn
- the rounds wait hidden, and no entity was added or lost
- the piercing ball hit three dummies once each and not the fourth
- it went through two and stopped at the third
- a ball stopped at the wall, touching it
- a shot stopped at the wall too, and the dummy behind it is whole
- the lobbed ball flew over the low wall and came down on the dummy
- the dropped ball bounced several times and never sank into the floor
- it came to rest on the floor before its time was up
- two shots met the dummy's near side at once
- the second shot killed it: two hits of 25 on 50 health, one death
- every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 balls stopped, 3 shots
- something was drawn

What they prove:

- **Stop, teams and owners** (the first four): a ball ends at the first target, with
  its middle one radius in front of the dummy's surface; a friend in the way is
  neither hit nor an obstacle; `Died::by` is the muzzle, the round's owner.
- **The magazine** (the fifth and sixth): never more than one ball of that lane in
  the air, each of them one of the two rounds; at the end both wait hidden, and the
  world has as many entities as before the first shot.
- **Pierce** (the next two): three dummies lose 10 each, the fourth nothing, and
  `ProjectileStopped` names the third.
- **Walls** (the next two): the ball ends touching the wall's near face
  (`StoppedBy::Level`), the shot's line ends on it (`FirstHit::Level`), and the dummy
  behind keeps its 30.
- **Gravity** (the lob): it rose above 2.7 m, crossed the 2 m wall above it, and came
  down on the dummy 9.8 m away.
- **Bounce** (the next two): at least three bounces, never deeper in the floor than
  a centimetre, and one `ProjectileStopped` with `StoppedBy::Level` before its three
  seconds were up.
- **Shots** (the next two): both lines end on the dummy's near side in the frame they
  were fired, and 25 + 25 takes its 50.

### Ideas to change

Edits to `examples/projectiles/src/lib.rs`, beyond the rows under
[Projectiles](#try-changing), [Shots](#try-changing-1) and [Walls](#try-changing-2).

| Change | What happens |
|---|---|
| `BALL_RADIUS` 0.15 → 0.4 | Bigger balls, which stop further from the dummies and roll higher on the floor. All checks pass |
| One round in each magazine: `[0, 1].map` → `[0].map` | The same balls fly, one after the other: none is still flying when the next is launched. Only the count of waiting rounds differs. 1 check fails |
| The friend: `Team(1)` → `Team(2)` in `dummy.insert((Team(1), Mesh3d..` | No longer a friend: it stands first in the stop lane and takes the balls. 4 checks fail |
| `STOP_AT` `[30, 80, 130]` → `[30, 32, 34]` | Three balls close behind each other, from two rounds: the third launch takes back a round that is still in the air. 5 checks fail |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 261 |
| [Hit queries: shots and swings](../aim.md#hit-queries-shots-and-swings) | `HitFilter` at `src/lib.rs` line 270; `FirstHit` at line 547 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 138 |
| [Born of a hit: a rocket](../blast/born-of-a-hit.md#born-of-a-hit-a-rocket) | `Projectile` at `src/lib.rs` line 268 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 189 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 207 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 242; `.with_layers` at line 242 |
| [Debugging tools](../debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 155 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 287 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 133; `Region` at line 134 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 135 |
| [Who can be hit](../hits.md#who-can-be-hit) | `Team(1)` at `src/lib.rs` line 230 |
| [Projectiles](#projectiles) | `Projectile` at `src/lib.rs` line 268; `Magazine` at line 230; `OnHit` at line 274; `ProjectileStopped` at line 112; `StoppedBy` at line 445 |
| [Shots that arrive at once](#shots-that-arrive-at-once) | `Shoot` at `src/lib.rs` line 317 |
| [Walls: which level](#walls-which-level) | `InLevel` at `src/lib.rs` line 207 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 288; `GamepadButton` at line 296 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 292 |
| [Messages and observers](../lifecycle/messages.md) | `add_message` at `src/lib.rs` line 148 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 203; `Camera3d` at line 252 |
| [Hiding an entity and all under it](../models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` at `src/lib.rs` line 415 |
| [Health and damage](../rules/health.md#health-and-damage) | `Health` at `src/lib.rs` line 241; `Damage` at line 83; `Hurt` at line 110; `Died` at line 111; `HitLanded` at line 109 |
| [Sides](../rules/sides-and-kinds.md#sides) | `Team(` at `src/lib.rs` line 230 |
| [Kinds of damage, and resistance](../rules/sides-and-kinds.md#kinds-of-damage-and-resistance) | `.of_kind` at `src/lib.rs` line 84 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 421 |

- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Collider`](../reference.md#collider), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Damage`](../reference.md#damage),
  [`DebugPlugin`](../reference.md#debugplugin), [`Died`](../rules-reference.md#died),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FirstHit`](../reference.md#firsthit), [`FrameStats`](../reference.md#framestats),
  [`Health`](../rules-reference.md#health), [`Hidden`](../reference.md#hidden),
  [`HitFilter`](../reference.md#hitfilter), [`HitLanded`](../reference.md#hitlanded),
  [`Hurt`](../rules-reference.md#hurt), [`InLevel`](../reference.md#inlevel),
  [`Launch`](../reference.md#launch), [`Magazine`](../reference.md#magazine),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`OnHit`](../reference.md#onhit),
  [`Projectile`](../reference.md#projectile),
  [`ProjectileStopped`](../reference.md#projectilestopped),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Region`](../reference.md#region),
  [`Scenes`](../reference.md#scenes), [`Shoot`](../reference.md#shoot),
  [`Shot`](../reference.md#shot), [`StoppedBy`](../reference.md#stoppedby),
  [`Team`](../rules-reference.md#team), [`Text`](../reference.md#text). Crates: `ps2-rt`,
  `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 17 of 17 checks. What is still to be looked at and
measured there is written down in [console-todo/hits.md](../../console-todo/hits.md).

### Files

`examples/projectiles/src/lib.rs` (and `src/main.rs`, which only calls it);
`examples/projectiles/Cargo.toml` has the `debug` feature that draws the balls in
flight. [The examples' gallery](../gallery.md) runs it in a web page, with its code
beside it.

## Related chapters

- [Hits](../hits.md): health, damage, teams, the messages and when things happen in a
  frame.
- [Hit areas on a blade](hit-areas.md): the hit that is not thrown.
- [Reactions](reactions.md): a sound, sparks or a push when something is hit.
- [Blasts](../blast.md): a rocket is a projectile with a `BlastOnHit` beside it.
- [Shots, swings and aiming](../aim.md): the hit queries under all of this, and aim
  assist.
- [Collision](../collision.md): the level's collision, and a level made in code.
