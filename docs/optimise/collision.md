# Collision and queries

Part of [the optimisation catalog](README.md). Questions about where things are: what is
under my feet, what does this line hit, what overlaps what. Everything here runs on the
main CPU (EE); the heavy preparation (building the structures) belongs in the converter,
when the level leaves Blender, so that the console only reads. How to *use* the engine's
collision is in [Collision](../collision.md); this page is about what makes
it cheap or dear.

**Status:** of the 13 techniques here, 1 is built and run on a console (the level's
grid), 4 are built but not run on a console yet, 2 are partly built and 6 are not built.
The sweeps of a ball and a capsule, which the character and the camera need next, are
built (0.12.0 work, not run on a console).

**Where the numbers come from.** The comparison of collision structures was **counted
in the R5900 interpreter, not on a console**: instructions and cache misses of code
built for the console, turned into time by a model that has come out up to 2.3 times
too low (see [Counting without a console](cpu-and-memory.md#counting-without-a-console-the-r5900-interpreter)).
Read those times as estimates and their ratios as likely, not certain. The colliders'
times were measured on a PC; the console times for them are expected, not measured.
"Used in" names only what a source was read for; the sources are
[at the end of the page](#sources).

## Why a structure is needed

The plainest answer to "what is under my feet?" is to test every triangle of the level.
An island of 4,596 triangles (the first game's island, by that game's own count, not
rechecked here) makes one ray 4,596 tests; twenty rays a frame, ninety
thousand.

The idea of every structure below: divide the world into regions beforehand, and ask
the question only of the region that matters. In SimonDev's grid video, 1,000 queries
among 100,000 objects take about 6.5 seconds by plain search and about 18 milliseconds
with a grid, about 360 times less (the division is ours; the video gives the two
times). The same video gives the cost the other way: moving all 100,000 objects in the
grid takes about 350 ms, where the plain list costs nothing to move
([SimonDev, grid](#sources)).

The video's second lesson matters for this console as much. Its narrator recalls that
in the game Prototype an adaptive tree of boxes in the visibility system took "about 70
to 80 million" of a "90 million cpu cycle per frame budget"; keeping everything in the
root, never splitting, made it "about 10 times faster", on the Xbox 360
([SimonDev, grid](#sources)). A clever structure full of pointers that misses the cache
can be slower than a plain one read in order. That is why the simple structure is
chosen first below, and counted.

---

## Level collision

### Grid for level collision

Divide the level, seen from above, into square cells, and keep for each cell the list of
triangles that reach into it.

| | |
|---|---|
| Runs on | main CPU; built when the level loads |
| Our status | **built, run on a console** |
| Evidence | `Collision` in [`scene.rs`](../../crates/bevy_ps2/src/scene.rs): 4 m cells by default (another size on request, 0.5 to 32 m), at most 64 a side, at most 65,535 triangles; `ground` and `push_out` (0.10.0; the walk-around `scene` ran on a console, [Performance](../performance.md#what-things-cost)); rays walk the grid ([`collide.rs`](../../crates/bevy_ps2/src/collide.rs), `Collision::ray` and `segment`: 0.11.0, **not** run on a console) |
| Reach for it | "rays and collision are expensive": number of queries and time of one. `CollisionStats` counts the questions, the cells and the triangles tried; the build prints the triangles a cell; no time counter |

**How it works.**

1. *Build.* Look at the level from above and cut the ground into square cells. Work out
   each triangle's rectangle seen from above, and write the triangle into the list of
   every cell that rectangle touches. A big triangle goes into several cells.
2. *Store.* Rather than a list per cell, keep two flat arrays: all the triangle numbers
   one after another, and for each cell where its run starts. Cell `i`'s triangles are
   those between `start[i]` and `start[i + 1]`. No pointers; everything in a row.

   ```text
   start:     0     2     2     5 ...
   triangles: 7 9 | -   | 3 4 9 | ...
              cell0 cell1 cell2
   ```
3. *Ground query.* The point's cell is one division: `cell = (x − origin) / cell size`.
   Only that cell's triangles are tested.
4. *Ray query.* Seen from above a ray is a line, which crosses the cells in order;
   whether it crosses into the next cell across or along is one comparison of two
   numbers at each step. The ray tests each cell's triangles and stops after the cell in
   which it found a hit.

**How large a cell.** The cell should be **about the size of the level's triangles**.
Larger, and many triangles gather in each cell and a query slows down; smaller, and each
triangle is written into many cells: more memory and little gain. Counted in the R5900
interpreter on a ground of 4 m triangles: going from 4 m cells to 2 m ones made a steep
ray 20 % faster for 2.6 times the memory. The tables are in
[What collision costs: which structure](../collision/costs.md#which-structure-for-level-collision-counted-in-the-r5900-interpreter).

**Limits.** A flat ray crosses many cells and is dear. In a level with floors above each
other, each cell holds every floor's triangles ([several floors](#levels-with-several-floors)).
A level that mixes very large and very small triangles was not tried.

**What the repository does differently.**

- It keeps one list per cell (`Vec<Vec<u16>>`), not two flat arrays.
- It builds the grid on the console when the level loads, from the `COL_` collection,
  not in the converter.
- The cell is 4 m unless the game asks otherwise. That is right for the island, whose
  ground triangles are about 4 m, and slow for a level of 1 m triangles, by the
  interpreter's count. The converter now picks a cell from the size of the
  level's triangles, writes it into the `COL_` file and prints it with the number of
  triangles a cell; a game takes it with `Scenes::use_converter_cells(true)` (off by
  default), or names a cell itself with `Collision::from_triangles_with_cell`
  ([Choosing the cell size](../collision/costs.md#choosing-the-cell-size)). Not run on
  a console. Still missing from the research's list: one grid per tile of the level.
  **A cell size chosen by the converter is built beside the fixed one** (0.12.0 work):
  the converter writes it and `Scenes::use_converter_cells(true)` uses it. Measured on a
  PC, it helps a level of small triangles (The Pond: 1.5 m cells, 30–60 % fewer
  triangles a query) and not the first game's island (6.5 m cells: 20–60 % more), so
  4 m stays the default ([Choosing the cell size](../collision.md)); a cell per tile is
  still to come.

### Quantised bounding-volume tree

Put the triangles in boxes inside boxes; a query that misses a box skips everything in
it. Store the boxes as 16-bit numbers and walk them without a stack.

| | |
|---|---|
| Runs on | main CPU; built in the converter (in the trial, at start-up) |
| Our status | **partly built**: only inside the physics trial, as a tree of float boxes |
| Evidence | the trial's tree, median split, leaves of up to 4 triangles, built at start-up ([`own.rs`](../../crates/physics-trial/src/own.rs)); not quantised (32-byte nodes), not in `bevy_ps2`; searched `bvh`, `quantis`, `quantiz`: nothing else |
| Reach for it | levels where the grid does badly: many floors, triangles of very different sizes, detail heaped in one place. The research's trigger: the converter reports more than about 64 triangles in a cell (no such report yet) |

**How it works.** The root box holds the whole level, its two children half each, their
children a quarter; the leaves hold a few triangles. A query starts at the root; if the
ray misses a box, everything under it is ruled out by that one test.

- *Quantised*, for memory: a box's six bounds are kept as 16-bit integers instead of
  32-bit floats, the level's bounds scaled to 0–65,535. A node drops from 32 bytes to
  16, and twice as many fit in the cache.
- *Stackless*, for speed: the nodes are written into an array in depth order, and each
  holds "how many nodes to skip if this box is missed". The query walks the array from
  start to end: on a hit it goes to the next node, on a miss it jumps ahead by the skip
  count. No stack, no pointers.

```text
 index: 0      1      2     3     4      5     6
 node:  root   A      a1    a2    B      b1    b2
 skip:  7      3      1     1     3      1     1
 a ray that misses A jumps from 1 to 1 + 3 = 4 (B)
```

**Counted in the R5900 interpreter (an estimate):** as fast as a tree of float boxes in
half the memory. For a box query (the triangles around a body) it is better than the
grid: it hands the body 9.7 triangles where a 4 m grid hands 62.8. For rays, a grid with
cells the size of the triangles is faster
([the tables](../collision/costs.md#which-structure-for-level-collision-counted-in-the-r5900-interpreter)).

**What the repository does differently.** The trial's tree has float nodes and is built
at start-up; the trial's own notes say to build it in the converter and lay it out for
the cache ([The physics trial](../physics-trial.md#what-to-change-in-the-prototype-if-it-is-the-one-that-stays)).
The research's decision: the grid is the main structure, this tree the fallback.

**Used in:** Bullet keeps its static meshes in this structure, `btQuantizedBvh`, with
`unsigned short int m_quantizedAabbMin[3]` and a `walkStacklessTree` ([Bullet](#sources)).

### Height map

Keep open ground as a height at each point of a regular grid; no triangles are stored.

| | |
|---|---|
| Runs on | main CPU; made by the converter |
| Our status | **not built** |
| Evidence | searched `heightmap`, `height_map`, `heightfield`, `height field`: nothing |
| Reach for it | open terrain that takes too much heap as triangles: `ps2_rt::heap::used()` and `peak()` |

**How it works.** To find the ground under a point: its cell by a division, the four
heights around it read, and a value between them taken. For a ray, walk cell by cell as
in the grid, making each cell's two triangles from the heights on the spot. Heights are
16-bit integers.

**Pros:** a ground of 71 × 71 m at 1 m spacing takes about 10 KiB; the same ground as
triangles about 354 KiB (worked out, not measured). No search structure: the cell is
computed. **Cons:** one height per point, so no overhangs, caves or ground under a
bridge; those are separate meshes on top.

**Used in:** Bullet has it as a ready shape, `btHeightfieldTerrainShape` ("height at a
point is the short int value at that grid", [Bullet](#sources)).

### Storing triangles small

Write each corner once and let triangles name their corners by number.

| | |
|---|---|
| Runs on | main CPU; made by the converter |
| Our status | **not built** |
| Evidence | `Collision` keeps `Vec<[Vec3; 3]>` ([`scene.rs`](../../crates/bevy_ps2/src/scene.rs)): 36 bytes a triangle, no corner array |
| Reach for it | "the heap is filling": `ps2_rt::heap::used()` and `peak()`; there is no counter for collision's own memory |

**How it works.** A triangle stored as its three corners, three floats each, is 36
bytes. But a corner is shared by about six triangles. Write the corners once (a corner
array) and let a triangle hold three corner numbers, three 16-bit numbers, 6 bytes. With
the corners quantised to 16 bits as well, a corner is 6 bytes.

**Pros:** about a third of the memory (worked out). **Cons:** one more indirect read
before a triangle can be tested.

### Internal edge fix

Stop a ball rolling over a flat floor made of many triangles from bumping on the edges
between them.

| | |
|---|---|
| Runs on | the converter, then main CPU |
| Our status | **not built** |
| Evidence | searched `internal edge`, `edge flag`, `seam`: only the slack a ray has at a seam so it cannot slip between two triangles; `push_out` pushes sideways only and treats floors apart ([`scene.rs`](../../crates/bevy_ps2/src/scene.rs)) |
| Reach for it | "the character catches on triangle edges": look at the contact normals with debug drawing. [`DebugDraw`](../debugging.md#2-draw-things) exists (not run on a console); contacts are not exposed |

**Why it happens.** A flat floor is many triangles. When a ball passes right over the
edge two of them share, the test can find the ball touching the triangle's *edge*. A
contact on an edge has a normal pointing sideways, not up, and that wrong normal pushes
the ball back: an invisible bump.

```text
     ball
    (    )         contact on the edge → normal points this way ↖
 ────────●────────   two triangles, one flat floor
```

**How it works.**

1. *In the converter.* For each edge of each triangle, find the neighbour across it
   and look at the angle between them. If the edge is flat (both in one plane) or
   concave, flag it "not a real edge". Three bits a triangle are enough.
2. *In a query.* If a contact's nearest point falls on a flagged edge or corner, replace
   its normal with the triangle's own face normal.

**Cons:** a byte a triangle; a few comparisons a contact; working out the neighbours in
the converter. It belongs with the sweeps and the character controller, and should come
with them.

**Used in:** Bullet: `btGenerateInternalEdgeInfo` makes the triangle information and
`btAdjustInternalEdgeContacts` adjusts the normal (`btInternalEdgeUtility`,
[Bullet](#sources)).

---

## Moving through the level

### Sphere and capsule sweep

Slide a shape from one point to another and find where it first touches.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | `Collision::sweep_ball`, `sweep_capsule`, `closest_point`, `overlap_ball`, `overlap_capsule` ([`sweep.rs`](../../crates/bevy_ps2/src/sweep.rs)); `examples/sweeps`; [Collision](../collision.md); changelog, Unreleased |
| Reach for it | the camera and the character; a ray says a gap is passable when the body is too wide for it |

**How it works.** A ray is infinitely thin; a character or a camera has a size. To ask
"can I pass?", sweep the shape. For a ball: take the box around its whole path, ask the
grid for the triangles in that box, and for each triangle solve "when does the moving
ball first touch it?". The face, the three edges and the three corners are tested
separately; the earliest time wins. The answer: the time of touching (0 to 1 along the
path), the point, and the normal.

A **capsule** (a cylinder with half-balls at its ends) is the right shape for a person.
Sweeping a capsule can be turned into sweeping a ball against the triangle stretched
along the capsule's axis.

**Cost: not measured yet.** The research estimates the whole character controller at
0.25 to 0.65 ms a frame, with 0.5 ms as the target (an estimate; the sweep itself was
not counted). Its real cost is measured when it is first written, and goes into the
[unit cost table](cpu-and-memory.md#unit-cost-table).

### Kinematic character controller

Keep the player's character out of the physics simulation and move it by hand each
step: step up, move and slide, step down.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | [`Character`](../characters.md#the-character-controller) ([`collide.rs`](../../crates/bevy_ps2/src/collide.rs)): ball at the waist pushed out of walls, floor point, ceiling point, `step`, `max_slope`, gravity, jump; the sideways move cut into up to 4 pieces no longer than the radius; 0.11.0, not run on a console ([the roadmap](../ROADMAP.md)). Beside it, `CharacterShape::Capsule`: the three stages below with `sweep_capsule`, a ledge guard (`max_drop`) and crouching with a room test ([guide](../characters.md#a-capsule-crouching-and-a-ledge-guard), `examples/walker`); 0.12.0 work, PC about 0.5 µs a walk against the ball's 0.1, console expected, not measured |
| Reach for it | a character that slides, tips over or creeps down slopes as a physics body; target 0.5 ms a frame (no counter for the controller: it is inside `update_micros`) |

**How it works**, in the three stages of Bullet's controller:

1. *Step up.* Sweep the character up by the step height (stop at a ceiling).
2. *Forward and slide.* Sweep it the way it wants to go. If it touches something, drop
   the part of the remaining move that goes into the wall, keep the part along it, and
   sweep again. Repeat a few times (at most ten): the character slides along walls and
   stops in an inside corner.
3. *Step down.* Sweep down by what was gone up plus the step height. If there is ground,
   stand on it: a step has been climbed or gone down. If not, start to fall.

On top of that: a slope limit (ground whose normal leans too far is a wall), sticking
to the ground (so as not to fly off running downhill), an edge guard (stop if there is
no ground a step ahead), crouching (shorten the capsule; sweep upwards before standing).

**What the repository does differently.** With `CharacterShape::Capsule` it is this
controller, with four slide passes rather than ten, and the edge guard and crouching
as above; the edge guard keeps the part of the move along x or z, not along the edge
itself. The default `CharacterShape::Ball` is simpler: it moves sideways,
is pushed out of walls by one ball at the waist, jumps, falls and lands on the floor
under its feet. Its known limits: it does not feel a wall lower than its waist; it
walks under a low beam whatever its height; it does not stand on colliders, moving
platforms or other characters; it does not stop at a ledge; and it steps by real time,
not a fixed step ([A character that walks and jumps: the character controller](../characters.md#the-character-controller)).
Both ways are built; which one feels and costs better is for a console measurement and
playing to decide.

**Used in:** Bullet's `btKinematicCharacterController` has `stepUp`,
`stepForwardAndStrafe` and `stepDown` ([Bullet](#sources)). Super Mario 64 moves Mario
by steps of his position against floors and walls, not as a physics body
(`mario_step.c`, [Super Mario 64 decompilation](#sources)).

### Camera collision

Keep a third-person camera out of walls: come in at once, ease back out.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | `FollowCamera` with `walls` ([`camera.rs`](../../crates/bevy_ps2/src/camera.rs), `keep_out` with `Collision::segment`); [Cameras: keeping it out of walls](../camera.md#the-right-stick-and-keeping-out-of-walls); `console-todo/camera.md` |
| Reach for it | the camera goes into a wall or looks from behind one |

**How it works.** Test from the character's head to where the camera wants to be. If
something is between, bring the camera to just this side of the hit.

Two subtleties:

- A thin line is not enough. In a room's corner the line passes, but the camera's near
  plane cuts the wall and its inside shows. The right test sweeps a **ball** whose
  radius is the near-plane distance.
- Timing. Coming towards a wall the camera must move in **at once** (or for one frame the
  inside of the wall shows); moving away it must ease back **softly** (or it jumps). The
  easing back is a [critically damped spring](physics.md#critically-damped-spring).

```text
   head ●─────────────────────▶ wanted
              │ wall          ← come in at once to here
   easing out: spring, never past the wanted point
```

**What the repository does differently.** By default it tests with a line segment (with a
margin), not a ball, and eases out with an exponential blend (`lerp` by speed × seconds);
it comes in at once (the cut is applied after the easing). `.ball(radius)` makes it
sweep a ball, and `.spring()` eases with a critically damped spring, as described here
([Cameras](../camera.md#the-right-stick-and-keeping-out-of-walls), `examples/walker`).

---

## Things that move

### Grid for moving objects

A grid for the things that move (enemies, pick-ups, grab points) to answer "who is near
me?" without testing every pair.

| | |
|---|---|
| Runs on | main CPU (for things that never move, built by the converter) |
| Our status | **not built** |
| Evidence | searched `spatial hash`, `SpatialGrid`, `struct Grid`, `uniform grid`: nothing; "what is near" today is the colliders' [sort and sweep](#finding-collider-pairs-sort-and-sweep-on-one-axis) |
| Reach for it | "who is near me?" asked for every object grows with the square of their number; no counter |

**How it works.**

1. Cut the world into cells of a fixed size. A position's cell: take away the world's
   low corner, divide by the world's size (a number from 0 to 1), multiply by the number
   of cells and round down.
2. Write each object into every cell its position and size touch, and keep in the
   object which range of cells it was written into.
3. When it moves: take it out of its old cells and write it into the new ones. If the
   range of cells has not changed, do nothing.
4. "Who is near me?": visit the cells the query's area touches and collect what is in
   them. A large object is in several cells, so remove repeats; the cheap way is to
   write in each object "the last query number that saw me".
5. The result is not exact: everything within the distance comes, and some a little
   further. Test the real distance on what comes, if it matters.

On this console the cells are a plain array, `cell = row × width + column`, not a
dictionary.

**For things that never move** (grab points), simpler still: the converter sorts them
by cell and writes them in the same two flat arrays as the
[level's grid](#grid-for-level-collision); nothing is ever updated.

**Pros and cons.** In SimonDev's video, with 100,000 objects, queries are about 360
times faster (from its 6.5 s and 18 ms), and moving every object costs about 350 ms a
round ([SimonDev, grid](#sources)). With the tens of objects of a PS2 scene the gain is
far smaller, and below 30 to 40 objects a plain search may be faster (the research's
judgement, not measured).

**Used in:** SimonDev's grid video builds one for moving "clients" ([SimonDev, grid](#sources)).

### Finding collider pairs: sort and sweep on one axis

Sort the colliders along one axis, and compare each only with those that begin before it
ends.

| | |
|---|---|
| Runs on | main CPU |
| Our status | **built, not run on a console** |
| Evidence | `overlaps` in [`collide.rs`](../../crates/bevy_ps2/src/collide.rs): sorted on the low x, swept, 256 pairs; [Collision: costs and limits](../collision/costs.md#what-collision-costs-and-its-limits) |
| Reach for it | `Overlaps::dropped()` and `pairs().len()`; no time counter for the pass (inside `late_micros`) |

**How it works.** Take each collider's start and end along one axis (x). Sort by start.
Walk the list: each collider is compared only with the ones after it that start before
it ends. Two things whose x ranges do not overlap cannot touch, so most pairs are never
tested.

```text
x:  0    1    2    3    4    5
A   ├────────┤
B        ├────────┤            A–B compared
C                      ├──┤    nothing starts before B ends: C is not compared with A or B
```

The list changes little from frame to frame, so sorting it again is nearly free with an
insertion sort, which is linear on a list that is already sorted.

**Its weak case.** If everything lies at the same x (things in a corridor running along
z), all the ranges overlap and it falls back to testing every pair.

**Measured on a PC** (an Apple M-series laptop): 200 colliders spread over the ground,
11 µs; all in one row, 125 µs. Expected, not measured, on a console: 0.2 to 0.5 ms for
200 spread colliders ([Collision: costs and limits](../collision/costs.md#what-collision-costs-and-its-limits)).

**How it could be better.** Choose the axis along which positions are most spread (the
largest variance of the three), each frame or now and then, instead of a fixed one.
Beyond a few hundred colliders, the [grid for moving objects](#grid-for-moving-objects)
is better.

**What the repository does differently.** It sorts the whole list each frame with an
unstable sort, rather than an insertion sort that starts from last frame's order (the
physics trial does say its list is "nearly sorted already"); and its axis is fixed to x.

**Used in:** Bullet has it as a broad phase, `btAxisSweep3`, sweeping on all three axes
([Bullet](#sources)).

### Layers, masks and trigger volumes

Two small bit masks decide which colliders may pair at all; a trigger reports entering
and leaving and stops nothing.

| | |
|---|---|
| Runs on | main CPU; set in Blender (`Trigger`, `Layers`, `Mask` properties) |
| Our status | **built, not run on a console** |
| Evidence | `Collider.layers`, `mask`, `trigger` ([`collide.rs`](../../crates/bevy_ps2/src/collide.rs)), tested before any geometry; started and ended by comparing sorted lists; [Collision: colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers), [triggers from Blender](../collision/colliders-and-triggers.md#trigger-zones) |
| Reach for it | many things of one kind that need not notice each other: twenty coins are 190 pairs |

**How it works.** Each collider carries two 16-bit numbers: *layers* (what I am) and
*mask* (what I notice). Two colliders are a pair only if one's mask has a bit of the
other's layers. The test is two ANDs, done before any geometry.

A **trigger volume** stops nothing but reports who comes in. Each frame the engine
compares this frame's sorted list of pairs with the last one: a new pair is "started", a
lost one "ended".

The repository's rule is the same as the research's. Its limits: a box collider does not
turn (it stays in line with the world's axes), rays do not see colliders, colliders push
nothing.

**Used in:** Bullet (`m_collisionFilterGroup`, `m_collisionFilterMask`, two 32-bit `int`s; the 16 bits here are this engine's choice),
Rapier (`InteractionGroups` with `memberships` and `filter`) and Jolt (object layers
with `ShouldCollide`, and a `GroupFilterTable`) all have groups and masks. Bullet's
`btGhostObject` keeps the list of what overlaps it, but gives no enter and exit events
itself ([Bullet, Rapier, Jolt](#sources)).

### Rays that see colliders, and the surface type

Let a ray hit colliders as well as the level, and say what the surface it hit is made
of.

| | |
|---|---|
| Runs on | main CPU; the converter for the surface type |
| Our status | **partly built**: the colliders, not the surface type (0.12.0 work, not run on a console) |
| Evidence | [`hits.rs`](../../crates/bevy_ps2/src/hits.rs): `Overlaps::ray_colliders`, `sweep_ball_colliders`, `first_hit`, `first_ball_hit`, `hits_in_ball`, `hits_in_capsule`, `View::aimed_at`; `examples/targets`; [Collision: hit queries](../aim.md#hit-queries-shots-and-swings). The surface type: searched `surface type`, `material_id`, `SurfaceKind`: nothing; `Hit` holds distance, point and normal |
| Reach for it | the surface type: a game that needs to know if it hit stone, grass or something climbable; `HitStats` counts the collider questions and the shapes they test |

**How it works.** For colliders, use the same sorted list as the
[pairs](#finding-collider-pairs-sort-and-sweep-on-one-axis): find the colliders in the
ray's x range, test the ray against each ball or box, and compare the nearest with the
level's hit. (Built this way; the collider is asked first so that the level is only
searched as far as it. A ball against a box meets its rounded edges and corners, after
Ericson, *Real-Time Collision Detection*, 5.5.7.) For the surface, the converter writes one byte per collision triangle
(from its material's name or a property) and the hit gives that byte back.

### Levels with several floors

Keep a tall building's floors from all being tested by every ground query.

| | |
|---|---|
| Runs on | main CPU; the converter |
| Our status | **not built** |
| Evidence | cells hold every floor's triangles ([`scene.rs`](../../crates/bevy_ps2/src/scene.rs)); `ground` picks the highest floor not above the point plus `step`, which is correct but tests them all; [Collision: costs and limits](../collision/costs.md#what-collision-costs-and-its-limits) |
| Reach for it | a level with many floors over each other and slow ground queries; no per-cell count to show it |

**How it works**, one of three ways:

- write into each cell the height range of its triangles and skip what is out of range;
- sort each cell's list by height and find the floor by a binary search;
- export the floors as separate tiles.

The third is the cheapest, because it also lets drawing skip floors that cannot be seen.
The island has one floor, so this waits for a level that needs it.

---

## Sources

All read on 2026-12-19.

- **SimonDev, grid**: "Spatial Hash Grids & Tales from Game Development" (video; quotes
  from its automatic captions). <https://www.youtube.com/watch?v=sx4IIQL0x7c>
- **Bullet**: the Bullet source, `bulletphysics/bullet3`, master: `btQuantizedBvh.h`,
  `btHeightfieldTerrainShape.h`, `btInternalEdgeUtility.h`, `btAxisSweep3.h`,
  `btBroadphaseProxy.h`, `btGhostObject.h`, `btKinematicCharacterController.h`.
  <https://github.com/bulletphysics/bullet3/tree/master/src>
- **Rapier**: `src/geometry/interaction_groups.rs`.
  <https://github.com/dimforge/rapier/blob/master/src/geometry/interaction_groups.rs>
- **Jolt**: `Jolt/Physics/Collision/ObjectLayer.h`, `GroupFilterTable.h`.
  <https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/Collision/ObjectLayer.h>
- **Super Mario 64 decompilation**: `src/game/mario_step.c`.
  <https://github.com/n64decomp/sm64>
