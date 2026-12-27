# Physics

Part of [the optimisation catalog](README.md). Bodies that fall, stack, roll and are
pushed about, and the cheaper tricks that look like physics: springs, particles on
sticks, a car on four rays. All of it runs on the main CPU (EE); some of it suits the
vector unit VU0 later.

**Status: the engine has no rigid bodies.** Two techniques on this page are built in
`bevy_ps2`: the [critically damped spring](#critically-damped-spring) and
[ragdolls, ropes and chains of points and sticks](#ragdoll-rope-and-cloth-from-particles-and-sticks)
([`Ragdoll`](../reference.md#ragdoll)), which has run on a console. The rest are **not
built**. What exists for them is [the physics trial](../physics-trial.md): one small game
built on three physics engines (`crates/physics-trial`) and run on a console, to find
out what the console can afford. It is not offered to games; its own prototype says it
"exists to be measured, not to be shipped" ([`own.rs`](../../crates/physics-trial/src/own.rs)).
Where the trial's prototype has a technique, each section says so, and what it lacks.
For questions without bodies (rays, overlaps, triggers, a character that walks) the
engine has [collision](../collision.md).

**Where the numbers come from.** The three engines' step times, sizes and memory were
**measured on a console** (a PAL slim, 2026-12-19, [The physics trial](../physics-trial.md#on-the-console-measured)).
The research's earlier comparison was **counted in the R5900 interpreter** and turned
into estimated times ([the research's comparison](../physics-trial.md#the-researchs-comparison-counted-in-the-r5900-interpreter));
on the console those estimates came out up to 2.3 times too low. Numbers measured on a
PC are marked as such. "Used in" names only what a source was read for; the sources
are [at the end of the page](#sources).

| Technique | Engine | The physics trial's prototype |
|---|---|---|
| [Why our own physics engine](#why-our-own-physics-engine) | not built | three engines measured on a console; no decision written down |
| [Sequential impulses](#sequential-impulses-how-the-solver-works) | not built | has it, run on a console |
| [Sleeping](#sleeping) | not built | has it, with one combined threshold |
| [Rolling friction](#rolling-friction) | not built | a spin damping on every body |
| [Limiting contacts](#limiting-contacts-and-shrinking-the-solvers-data) | not built | no |
| [Swept-sphere guard](#swept-sphere-guard) | not built | no |
| [Critically damped spring](#critically-damped-spring) | built, not run on a console | no |
| [Ragdoll, rope and cloth from particles and sticks](#ragdoll-rope-and-cloth-from-particles-and-sticks) | built, run on a console (ragdolls, ropes, chains; no cloth) | no |
| [A rope as one component](#ragdoll-rope-and-cloth-from-particles-and-sticks) (the same points and sticks, in a line) | built, run on a console (`Rope`) | no |
| [Raycast vehicle](#raycast-vehicle) | not built | no |

---

### Why our own physics engine

Whether to write a small physics engine of the project's own or take a ready one.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built**: no physics engine in `bevy_ps2`. The trial measured three |
| Evidence | [The physics trial](../physics-trial.md); `crates/physics-trial` |
| Reach for it | a game that needs bodies pushed about, stacked or thrown; the counter is the physics step's time (the trial prints it; `FrameStats` has no field for it) |

**What the console says** (measured on a console, release builds, the trial's yard, the
game playing itself; [The physics trial](../physics-trial.md#on-the-console-measured)):

| | The project's prototype | `bullet-physics` (a Rust port of Bullet) | Rapier |
|---|---|---|---|
| 10 bodies, mean / worst step | 0.87 / 2.88 ms | 1.65 / 8.53 ms | not run |
| 25 bodies | 3.25 / 7.92 ms | 4.81 / 17.75 ms | not run |
| 50 bodies | 7.48 / 14.15 ms | 11.79 / 35.32 ms | not run |
| Heap the world took | 23–31 KiB | 127–156 KiB | |
| Program size | 2,484 KiB | 3,144 KiB | 4,973 KiB: over the 4,096 KiB budget |

**Why the difference.** A ready engine covers every shape, every joint and every case;
its code is large and does not fit the 16 KB instruction cache. Counted in the R5900
interpreter, most of Rapier's estimated time was waiting on cache misses. Some ready
engines also have paths in double precision and software square roots
([floats](cpu-and-memory.md#floats-f32-only-the-hardware-square-root-fast-trigonometry)).

**What it costs.** The edge cases and the upkeep are the project's. Given up: general
convex shapes, the many kinds of joint, continuous collision, hundreds of bodies.

**Where things stand.** The repository has not written the decision down: the trial's
page lists the changes to make to the prototype "if it is the one that stays". The
prototype is the fastest of the two that ran, and neither fits 50 bodies of that yard
into the 2 to 4 ms a game has for physics.

**Used in:** games of the time went both ways. Psi-Ops: The Mindgate Conspiracy (PS2 and
Xbox) used Havok (Midway's release, 14 June 2004), and Destroy All Humans!
used Havok (Game Developer, 2005). Hitman: Codename 47 wrote its own physics, built on
particles, for "cloth, plants, rigid bodies, and for making dead human bodies fall"
([Psi-Ops 2004, Destroy All Humans! 2005, Jakobsen](#sources)).

### Sequential impulses: how the solver works

The usual way to keep resting and touching bodies from going into each other: correct
each contact in turn, several times.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built** in the engine. The trial's prototype has it, run on a console: 8 iterations, friction 0.5, warm started, pushed out at 0.2 of the depth beyond a 0.01 m slop ([`own.rs`](../../crates/physics-trial/src/own.rs)) |
| Reach for it | stacked boxes that sink into each other, slide or shake; the step is expensive when there are many awake bodies and contacts (only the trial counts them) |

**How it works.** Each contact point sets a rule: "these two bodies may not move into
each other here". The solver takes the rules one at a time:

1. Work out how fast the two bodies move towards each other along the contact's normal.
2. If they are closing, work out the impulse (a sudden push) that brings that speed to
   zero, and apply it to both, in opposite directions.
3. An impulse can only push, never pull: the total impulse at a contact never goes below
   zero.
4. Friction is the same along the two directions of the surface; its impulse is at
   most the normal impulse times the friction coefficient.

Fixing one contact upsets its neighbour, so the solver goes over all contacts a few
times (the prototype 8, Bullet 10 by default); each pass makes the error smaller.

**Warm starting.** In a pile at rest the impulses are nearly the same from frame to
frame. Keep last frame's, and apply them at the start of this one: the solver starts from
an almost right answer, and a stable pile needs fewer passes. It needs contacts matched
from one frame to the next ("this contact is that one from last frame").

**Fixing overlap.** If bodies have gone a little into each other, add a small "move
apart" term to the speed rule: a fraction of the depth (0.2 in Bullet and in the
prototype). The prototype ignores overlaps under a slop of 0.01 m, so that resting
bodies do not jitter. Bullet's own solver setting for this slop is 0 by default
(`m_linearSlop`); Bullet's 0.02 m is another number, the distance at which a contact
point is dropped (`gContactBreakingThreshold`), and its split impulse acts only beyond
0.04 m of overlap.

**Used in:** Erin Catto's GDC 2006 talk, "Fast and Simple Physics using Sequential
Impulses", presents the method with Box2D; Bullet's solver is
`btSequentialImpulseConstraintSolver`. Warm starting is in Catto's talk ("Apply old
accumulated impulses at the beginning of the step") and in Bullet, on by default with a
factor of 0.85; Bullet's defaults are 10 iterations and an error reduction of 0.2
([Catto 2006, Bullet](#sources)).

### Sleeping

Take bodies that have come to rest out of the simulation until something touches them.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built** in the engine. The trial's prototype has it: islands that sleep and wake together, after 0.5 s under one combined threshold ([`own.rs`](../../crates/physics-trial/src/own.rs)) |
| Reach for it | ten crates lying on the floor still cost collision tests and solver time every frame; the counter is the number of awake bodies (only the trial has it) |

**How it works.**

1. For each body, count how long its speed has stayed low. There are two thresholds,
   one for speed along a line and one for spin. Under both, the count goes up; over
   either, it goes back to zero.
2. When the count passes a set time, the body sleeps: its speed is set to zero and it
   leaves the simulation.
3. A sleeping body is still something to collide with; if something touches it or a
   force is applied, it wakes.
4. *Islands.* Bodies that touch are a group. Put the box in the middle of a stack to
   sleep alone and the bottom freezes while the top still moves. So an island sleeps
   only when all its members are ready, and wakes all together.

**The trap, measured.** The prototype's rule is one combined threshold:
speed² + spin² < 0.05². A rolling ball spins at several radians a second, so even when
it has nearly stopped the spin term is over the threshold. On a console, at 100 bodies
the prototype never had fewer than 42 of 101 awake, and the step stayed near 20 ms
([The physics trial](../physics-trial.md#on-the-console-measured)).

**The fix, measured on a PC by the research** (100 bodies, not in the trial and not run
on a console): separate thresholds (0.2–0.4 m/s and 0.5–1.0 rad/s), half a second of
waiting, and the [rolling friction](#rolling-friction) below, together: every body
asleep within 8 to 13 seconds, and the mean step from 301 µs down to 5 µs once they
were.

**Cons:** with loose thresholds, a body slowly sliding down a slope freezes in place.

**What the repository does differently.** The trial still has the combined threshold the
research calls the trap; its page names sleeping as "the first thing to do if it stays".

**Used in:** Bullet keeps separate `m_linearSleepingThreshold` and
`m_angularSleepingThreshold`, and islands that sleep (`ISLAND_SLEEPING`)
([Bullet](#sources)).

### Rolling friction

Slow the spin of a body that touches something, so that a ball on flat ground comes to
rest.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built** in the engine. The trial's prototype multiplies every awake body's spin by 0.995 each step, in the air too ([`own.rs`](../../crates/physics-trial/src/own.rs)) |
| Reach for it | balls that never stop on flat ground; the awake count stays high (only the trial counts it) |

**Why it is needed.** Friction stops sliding, not rolling: the point of a rolling ball
that touches the ground is not sliding.

**How it works.** Each step, multiply the spin of a body that is touching something by a
number a little under 1 (0.95 to 0.97). Not for bodies in the air. It is not exactly
physical, but real balls are stopped by rolling resistance too.

**What the repository does differently.** The trial uses 0.995 for every body every
step, touching or not; its own notes say that amount depends on the step's length,
different at 50 and at 60 steps a second
([The physics trial](../physics-trial.md#what-to-change-in-the-prototype-if-it-is-the-one-that-stays)).

**Used in:** Bullet has it as a per-body setting: "the m_rollingFriction prevents rounded
shapes, such as spheres, cylinders and capsules from rolling forever"; there it is solved
as a friction rule against spin, which is dearer than this ([Bullet](#sources)).

### Limiting contacts and shrinking the solver's data

Keep the number of contacts, and the bytes the solver goes over for each, small enough
to stay in the data cache.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built**. The trial's contact record is 120 bytes, gone over whole; no cap per pair (box on box can give up to 8), no total cap, no early stop ([`own.rs`](../../crates/physics-trial/src/own.rs)) |
| Reach for it | the solver's time is contacts × passes; when the contacts no longer fit the data cache, every pass misses. Counter: the contact count (only the trial has it) |

**Why.** Counted by the research on a PC, in a pile: 14–18 contacts at 10 bodies, 52–62
at 25, 86 at 50, 151–224 at 100. A 120-byte record fits 68 times in the 8 KB data cache,
so from about 40 bodies on, each pass of the solver overflows it.

**How it works.**

- Keep at most four contact points per pair. When a fifth comes, drop the one that
  leaves the smallest area: four points are enough to hold a face resting on a surface.
- Iterate not over the whole record, but over a small row of only what the passes need
  (normal, the two bodies' numbers, effective mass, accumulated impulse: 32 to 48 bytes).
  The rest is read once, when the row is set up.
- Give the total a fixed capacity; when it is full, drop the shallowest contacts.

**Early stop.** If the largest change of impulse in a pass is very small, skip the
remaining passes. It lowers the mean in a quiet scene; it does not lower the worst step.

**Used in:** Bullet keeps four points a pair (`MANIFOLD_CACHE_SIZE 4` in
`btPersistentManifold`), iterates over a compact row (`btSolverConstraint`), and has an
early stop that is off by default (`m_leastSquaresResidualThreshold = 0`)
([Bullet](#sources)).

### Swept-sphere guard

A cheap guard against a small fast body passing through a wall between two steps.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built**. The trial's prototype has no continuous collision; its notes suggest speculative contacts ([The physics trial](../physics-trial.md#what-to-change-in-the-prototype-if-it-is-the-one-that-stays)) |
| Reach for it | "a fast body passes through a wall": the distance a body moves in one step (no counter) |

**How it works.** Full continuous collision is dear. The cheap form: only for a body
that moves further than its own radius in one step, sweep a small ball from its old
position to its new one, against the level. If it hits, put the body back at the hit and
remove the part of its speed that goes into the wall. Slow bodies pay nothing.

**Cons:** only against fixed geometry; two fast bodies can still pass through each
other.

**What the repository does differently.** For the character, the engine avoids the same
problem by other means: `Character` cuts its move into up to four pieces no longer than
its radius, and counts a long frame as a twentieth of a second
([Collision: the character controller](../collision.md#5-the-character-controller)). The
guard needs a [ball sweep](collision.md#sphere-and-capsule-sweep), which is now built.

**Used in:** Bullet's `m_ccdMotionThreshold` ("Don't do continuous collision detection
if the motion (in one step) is less then m_ccdMotionThreshold") and
`m_ccdSweptSphereRadius` ([Bullet](#sources)).

### Critically damped spring

Move something towards a target as fast as possible without ever overshooting, with
a formula that stays stable at any step.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | `Spring` ([`spring.rs`](../../crates/bevy_ps2/src/spring.rs)), the exact closed form, for numbers, vectors and turns; the climbing body hangs on it (`Climb`, `examples/climb`: 0.0 mm past the target *(PC)*); `FollowCamera::spring()` has its own copy with an approximated `exp`; 0.12.0 work |
| Reach for it | a camera that jumps or swings past where it should be; a body hanging from a hand while climbing; the hips' height in foot placement; no counter |

**How it works.** A spring pulls towards the target; damping slows it down. *Critical*
damping is the amount that gets there fastest without passing it. Adding it up step by
step (velocity += force × time) blows up with a stiff spring; the exact solution of the
equation is stable at every step length:

```text
ω     = stiffness (larger: gets there sooner)
e     = exp(−ω · step)
diff  = position − target
temp  = (velocity + ω · diff) · step
velocity = (velocity − ω · temp) · e
position = target + (diff + temp) · e
```

With a [fixed step](cpu-and-memory.md#fixed-timestep), `e` is worked out once and kept;
each frame is then a few multiplications and additions.

**Where it is used:** a camera easing back out from a wall
([camera collision](collision.md#camera-collision)); the body hanging from the point a
hand holds while climbing; the hips' height in
[foot placement](animation.md#two-bone-inverse-kinematics); soft movement in menus.

### Ragdoll, rope and cloth from particles and sticks

A character, a rope or a cloth made of points joined by fixed distances, moved with
Verlet's method, instead of rigid bodies with joints.

| | |
|---|---|
| Runs on | main CPU first; its regular shape suits VU0 later |
| Our status | **built, run on a console**: [`Ragdoll`](../reference.md#ragdoll) (`ragdoll.rs`), any body as data, ropes and chains too; no cloth drawn. A step of 17 points: 0.8 ms, 5.3 ms before the level's triangles were gathered once a step ([where it goes](../collision.md#2f-ragdolls-ropes-and-chains-points-and-sticks)) |
| Evidence | `examples/ragdoll`; the engine's `many_throws` test; [the guide](../collision.md#2f-ragdolls-ropes-and-chains-points-and-sticks) |
| Reach for it | a body that goes limp, a rope or a chain; `Ragdoll::speed()`, `stretch()` and the step's time (`examples/ragdoll` prints it) |
| The rope alone | **built, run on a console**: [`Rope`](../reference.md#rope) (`rope.rs`), a line of up to 32 points as one component, with pins, the level and sleep; nothing allocated. `Ragdoll` makes ropes and chains too, as bodies of data; `Rope` is the one to reach for when a rope is all that is wanted |
| Evidence for it | `examples/rope` (18 checks on all three platforms); guide: [Ropes, chains and cables](../rope.md) |

**How it works:**

1. The character is a few **points** (shoulders, elbows, hips, knees: about fifteen),
   not rigid bodies. A point keeps no speed: only where it is now and where it was a
   step ago.
2. *Moving.* new = now + (now − before) + gravity × step². The speed is held in the
   difference of the two positions. This is Verlet's method.
3. *Sticks.* The distance between two points must stay fixed (a bone's length). If it is
   off, move the two points towards or away from each other by half the error each.
4. Fixing one stick upsets its neighbour, so go over all the sticks a few times.
5. *Collision.* A point that has gone under the ground is put back on it. Because the
   speed is in the positions, the point stops by itself; no separate response is
   needed.
6. Joint limits are distance rules too: to keep a knee from bending backwards, put an
   "at least this far" rule between hip and ankle.

```text
   shoulder ●───● elbow          ● now
             \                   ○ a step ago
              ● hip              next = ● + (● − ○) + gravity · step²
```

A rope is a line of points; a cloth a grid of them.

**Pros:** apart from the square root, nearly all additions and subtractions; stable;
short code. Even the square root in the distance rule can be replaced by an
approximation.

**In the engine** (measured on a PC, release): a step of a 17-point person is 20 to
40 µs; thrown down steps it comes to rest in 250 steps (median), every rigid stick within
1 % at rest and about 5 % off (up to 15 %) while it tumbles. Two things beyond the six
above made it settle on steps: the points that touch the level are held outside the
surface they touched in every round (not only at the end), and a point touching the level
that would move less than 4 mm along it stays put (grip). The console's cost is not
measured.

**Used in:** Hitman: Codename 47. Its corpses "consist of particles connected by stick
constraints"; "the number of relaxation iterations used in Hitman vary between 1 and 10
with the kind of object simulated", and for plants one pass was enough ([Jakobsen](#sources)).

### Raycast vehicle

A car that is one rigid body with a ray down from each wheel, instead of four wheel
bodies on jointed axles.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **not built** |
| Evidence | searched `raycast vehicle`, `suspension`, `wheel`: nothing. `examples/rally` drives its cars with its own simple code |
| Reach for it | a car that needs suspension and grip on uneven ground; no counter |

**How it works.** The car is one rigid body. From each wheel's place, cast a ray down.
If it hits the ground closer than the suspension's length, apply at that point a spring
force in proportion to how far the suspension is squeezed, and a damping force in
proportion to how fast it is being squeezed. Where the wheel touches, add the engine's
and the brakes' force forwards, and a force sideways that stops it sliding. The wheel's
mesh is drawn where the ray hit; in the physics there are no wheels at all.

```text
   ┌─────────── body ───────────┐
   │ ↓ ray          ray ↓       │
   ╧ spring        spring ╧
  ───────── ground ─────────────
```

**Used in:** Bullet has it ready, `btRaycastVehicle`, which casts one ray a wheel
([Bullet](#sources)).

---

## Sources

All read on 2026-12-19.

- **Jakobsen**: Thomas Jakobsen (IO Interactive), "Advanced Character Physics".
  <https://edelkas.github.io/n/files/bib/jakobsen.pdf>; reprinted by Game Developer,
  <https://gamedeveloper.com/programming/advanced-character-physics>
- **Catto 2006**: Erin Catto, "Fast and Simple Physics using Sequential Impulses", GDC
  2006 slides. <https://box2d.org/files/ErinCatto_SequentialImpulses_GDC2006.pdf>
- **Bullet**: the Bullet source, `bulletphysics/bullet3`, master:
  `btSequentialImpulseConstraintSolver.h` and `.cpp`, `btContactSolverInfo.h`,
  `btRigidBody.h`, `btCollisionObject.h`, `btPersistentManifold.h`,
  `btSolverConstraint.h`, `btRaycastVehicle.h`.
  <https://github.com/bulletphysics/bullet3/tree/master/src>
- **Psi-Ops 2004**: WorthPlaying, Midway's release "Psi-Ops: The Mindgate Conspiracy
  (PS2/Xbox) ships to stores", 14 June 2004.
  <http://worthplaying.com/article/2004/6/14/news/17481-psi-ops-the-mindgate-conspiracy-ps2xbox-ships-to-stores/>
- **Destroy All Humans! 2005**: Game Developer, "Havok physics co-opted by Irrational,
  Pandemic", 30 June 2005.
  <https://gamedeveloper.com/game-platforms/havok-physics-co-opted-by-irrational-pandemic>
