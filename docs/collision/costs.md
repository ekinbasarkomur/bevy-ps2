# What collision costs, and its limits

**Not run on a console yet**, except loading a level's collision, `ground` and
`push_out`. Times marked "expected" are worked out from PC measurements, not measured.

## The grid and its limits

A `Collision` keeps its triangles in a grid of squares seen from above, 4 m a side
unless asked otherwise. A question looks only into the squares it touches:

- `ground` looks at the one square the point is over;
- `push_out` at the squares the ball reaches;
- a ray at the squares it crosses, and it stops at the first hit;
- a sweep, `closest_point` and the overlaps at the squares under the box round the
  shape (and its move).

The limits, as the code has them (`Collision::from_triangles_with_cell` in
`crates/bevy_ps2/src/scene.rs`, `collision_grid` and `world_triangles` in
`tools/gltf2scene.py`):

| Limit | Value | Beyond it |
|---|---|---|
| Triangles in one level's collision | 65,535 | The converter stops the build ("the collision has N triangles; a level holds 65535 at most") and says to cut the level into tiles or make the collision coarser. `from_triangles` in code keeps the first 65,535 without a word |
| Squares a side | 64 | The level still works: the squares grow until 64 cover it, so every question finds its triangles, but tries many more of them. A level 1536 m across gets squares of 24 m |
| Width of a level with 4 m squares | 256 m | The squares grow, as above, and nothing is printed |
| The cell the converter chooses | 1 to 8 m | A level over 512 m across (64 squares of 8 m) makes the converter print a `WARNING` with the size the squares will have and how full they will be |
| A cell asked for in code | 0.5 to 32 m | Over 32 it is 32; under 0.5, or not a number, it is 4 |

So: cut a large world into tiles of 512 m or less, one `COL_` collection each (256 m
or less if you keep the 4 m squares), and load them as separate levels
([Levels](../levels.md)). A tall level with many floors above each other has all of them
in the same squares: the grid does not divide height.

## What the questions cost, while the game runs

[`CollisionStats`](../reference.md#collisionstats) counts every question, the squares it
looked into and the triangles it found there, for all levels together, as running
totals. Take the totals at the start of a frame and subtract
(`CollisionStats::total().since(earlier)`) for that frame's share; `examples/sweeps`
shows it on screen ([its `count`](sweeps.md#a-tour-of-the-source)). With the `frame-log` feature
the frame log prints the frame's `collision_queries`, `collision_cells` and
`collision_triangles` beside the times. A game that asks no questions pays nothing for
this.

## Debug drawing

With the `debug` feature ([Debugging](../debugging.md)): the `level` flag draws a small
level whole and the squares round the camera of a large one, and the `colliders` flag
every collider, triggers in another colour.
`DebugDraw::collision_near(&collision, centre, reach, colour)` draws the triangles near
any point, `capsule` draws a capsule, and `sweep_hit(&hit, radius, half_height,
colour)` where a sweep stopped. `examples/sweeps` uses all three.

## Choosing the cell size

A question looks at every triangle in the squares it touches, so squares much larger
than a level's triangles make each question try many triangles, and squares much
smaller cost memory and gain little: the research behind this (in the plan for the
physics work, section 3.10) found that the right square is about the size of the
level's triangles.

So the asset converter chooses a square for each `COL_` file: the middle (median) of
its triangles' sizes seen from above (for each triangle the larger of how far it
reaches along x and along z), rounded up to half a metre, kept between 1 and 8 m, and
no smaller than the level's width over 64. It writes it at the end of the file (where
an older engine stops reading), prints it while converting, and `./x pc <game>
--report` lists it with how full the squares are with it and with 4 m:

```text
gltf2scene:   collision: lookup cell 1.5 m (triangles 1.15 m across, the middle size);
  5x17 cells of 1.5 m, at most 18 triangles in one, 8.0 in each that has any; at the usual
  4 m, 2x7 cells of 4 m, at most 38 triangles in one, 16.6 in each that has any
```

**The engine still uses 4 m unless the game asks**, with
`scenes.use_converter_cells(true)` before loading its levels (nothing a game does
today changes). A level built in code can ask too:
`Collision::from_triangles_with_cell(triangles, Collision::suggested_cell(&triangles))`.
The answers are the same either way, to the last bit; only the work changes.
`examples/sweeps` checks that:

From `examples/sweeps/src/lib.rs`, lines 511-519:

```rust
    // The same level with cells the size the converter would choose: the same answers.
    let all = triangles();
    let cell = Collision::suggested_cell(&all);
    let other = Collision::from_triangles_with_cell(all, cell);
    t.check(
        "with another cell size the answers are the same",
        other.cell_size() == cell
            && other.sweep_ball(Vec3::new(-3.0, 1.0, 3.0), Vec3::new(-3.0, 1.0, -10.0), 0.4)
                == ball
```

Measured on a PC (Apple M-series laptop, the `cell_sizes` test in
`crates/bevy_ps2/src/sweep.rs`, 2,000 questions of each kind spread over the level, on
the ground where there is ground). "Memory" is the grid as the console would hold it
(12 bytes a square, 2 a triangle's place in a square, 36 a triangle; what the allocator
adds is not counted). Cells and triangles are those each question looked at, the mean
and the most. **Console: expected, not measured.**

| Level | Question | Cell | Memory | Cells | Triangles | PC time |
|---|---|---|---|---|---|---|
| The Pond of `hopper` and `levels` (136 triangles about 1.2 m across) | ground | 4 m | 5.4 KiB | 1.0 / 1 | 18.2 / 38 | 0.05 µs |
| | | 1.5 m | 6.8 KiB | 1.0 / 1 | 6.6 / 18 | 0.02 µs |
| | push_out | 4 m | | 2.6 / 8 | 47.0 / 198 | 0.29 µs |
| | | 1.5 m | | 4.2 / 8 | 28.3 / 120 | 0.16 µs |
| | flat ray, 16 m | 4 m | | 2.1 / 6 | 38.9 / 130 | 0.34 µs |
| | | 1.5 m | | 4.1 / 15 | 26.8 / 162 | 0.24 µs |
| | ball sweep, 0.5 m | 4 m | | 1.4 / 4 | 25.5 / 99 | 0.13 µs |
| | | 1.5 m | | 2.6 / 4 | 17.3 / 60 | 0.10 µs |
| FFNano's island (1,812 triangles, middle size 6.2 m, small ones packed in places) | ground | 4 m | 101.3 KiB | 1.0 / 1 | 7.4 / 58 | 0.06 µs |
| | | 6.5 m | 83.0 KiB | 1.0 / 1 | 11.7 / 80 | 0.09 µs |
| | push_out | 4 m | | 2.8 / 8 | 20.4 / 196 | 0.08 µs |
| | | 6.5 m | | 2.5 / 8 | 29.0 / 306 | 0.11 µs |
| | flat ray, 16 m | 4 m | | 5.4 / 8 | 39.6 / 193 | 0.34 µs |
| | | 6.5 m | | 3.7 / 6 | 43.1 / 203 | 0.39 µs |
| | ball sweep, 0.5 m | 4 m | | 1.6 / 4 | 11.6 / 98 | 0.16 µs |
| | | 6.5 m | | 1.3 / 4 | 15.7 / 153 | 0.16 µs |
| | capsule sweep, 0.5 m | 4 m | | 1.6 / 4 | 11.6 / 98 | 0.98 µs |
| | | 6.5 m | | 1.3 / 4 | 15.7 / 153 | 1.02 µs |

What it says: for a level of even, small triangles (the pond) the converter's square
helps everything (30 to 60 % fewer triangles tried, 1.4 KiB more). For a level whose
triangles are of very different sizes (the island: large flat ground, small detail
packed together) the middle size is too large a square: it saves 18 KiB but every
question tries 20 to 60 % more triangles. That is why 4 m stays the default and the
converter's square is asked for, not given: check the report's "at most ... in one"
for your level first. (A better rule for mixed levels, such as a smaller share than
the middle, or squares of different sizes per tile, is not decided yet.) The `scene`
example's Hamlet, with triangles of 3.2 m, gets 3.5 m and changes little.

A capsule sweep costs about six ball sweeps: it tries the triangle stretched up and
down, eight triangles for each one.

## What the colliders cost

Colliders are sorted from left to right (along x) each frame and each is compared only
with those that begin before it ends. Measured on a PC (an Apple M-series laptop, the
`what_a_crowd_costs` test), with half balls and half boxes one metre across:

| Colliders | Spread over the ground | All in one line front to back (the worst case) |
|---|---|---|
| 50 | 2 µs | 7 µs |
| 200 | 11 µs | 125 µs |
| 500 | 105 µs | 1.2 ms |

A console is some 20 to 50 times slower than that machine. **Expected, not measured:**
200 colliders spread over a level cost 0.2 to 0.5 ms of the 20 ms frame, 500 cost 2 to
5 ms, and 200 in the worst case 3 to 6 ms. So: up to a couple of hundred colliders is
comfortable, and a game that lines everything up along z (a corridor running straight
away from x) should turn its level a quarter turn or keep the count down.

**Fixed sizes.** [`Overlaps`](../reference.md#overlaps) holds 256 pairs and never grows
during play. If more pairs overlap, the rest are left out for that frame (a pair that
is left out and comes back looks like it ended and started again) and
`Overlaps::dropped()` says how many. Layers are the cure; `set_capacity` at startup is
the other (16 bytes a pair, twice). The list of colliders itself grows to the largest
number there has been at once and is kept. Nothing is allocated per frame; a message
that is written takes its place in Bevy's own queue.

A game that never spawns a `Collider` does not run the pass at all (it is put on the
plugin's list by the first collider); one whose colliders have all gone pays for one
empty query a frame.

## Which structure for level collision: counted in the R5900 interpreter

**Counted in the R5900 interpreter, not measured on a console.** The research behind
the [optimisation catalog](../optimise/collision.md) ran the same queries against the same
triangles in six structures, in code built for the console, in an interpreter that
counts instructions and cache misses (`experiments/sim-level` in the research folder).
The times below are those counts turned into time by a model that has come out up to
2.3 times too low on a console; read them as estimates, and their ratios as likely but
not certain. All six structures gave the same hits. 1,000 queries each:

- a **steep ray** from 8 m up (a ground or foot ray),
- a **flat ray** running up to 16 m sideways near the ground (a line of sight, a camera),
- a **box** of half a metre on the ground (a body's box): how many triangles the
  structure hands over for the exact test.

A ground of 10,082 triangles of 1 m:

| Structure | Memory | Steep ray | Flat ray | Triangles for a box |
|---|---|---|---|---|
| Tree of float boxes, 32-byte nodes (the physics trial's kind) | 246 KiB | 36 µs | 52 µs | 9.7 |
| Quantised tree, 16-byte nodes, no stack | 123 KiB | 31 µs | 56 µs | 9.7 |
| Grid, 4 m cells (this engine's size) | 32 KiB | 40 µs | 91 µs | 62.8 |
| Grid, 2 m cells | 49 KiB | 19 µs | 56 µs | 28.2 |
| Grid, 1 m cells | 99 KiB | 12 µs | 47 µs | 17.9 |

A coarse ground of 1,568 triangles of 4 m over 112 m, close to a game island whose
ground was reduced to about 1,500 triangles:

| Structure | Memory | Steep ray | Flat ray | Triangles for a box |
|---|---|---|---|---|
| Tree of float boxes | 32.0 KiB | 27 µs | 37 µs | 6.8 |
| Quantised tree, no stack | 16.0 KiB | 22 µs | 34 µs | 6.8 |
| Grid, 8 m | 7.8 KiB | 14 µs | 24 µs | 20.1 |
| Grid, 4 m | 15.5 KiB | 8.0 µs | 17 µs | 10.1 |
| Grid, 2 m | 40.3 KiB | 6.4 µs | 17 µs | 7.2 |
| Grid, 1 m | 126.4 KiB | 6.3 µs | 22 µs | 6.9 |

The 1 m ground with 49 pillars 20 m tall added (17,922 triangles) did not change the
order: a grid of 1 or 2 m still beat the trees on steep rays.

What the counts say:

- **The cell should be about the size of the level's triangles.** On 1 m triangles the
  4 m grid is the slowest choice for rays; 2 m halves a steep ray for 17 KiB more. On
  4 m triangles 4 m is right: 2 m gains 20 % on a steep ray for 2.6 times the memory,
  and 1 m nothing more.
- **With cells the size of the triangles, the grid beats every tree on steep rays**, by
  1.6 to 3.4 times, and ties on flat ones, in less memory.
- **A grid hands a body 2 to 6 times as many triangles** as a tree. Finding them is
  nearly free (under 1 µs), but each is then tested exactly; for piles of bodies this
  has to be counted again with the exact test.
- **Quantising the tree halves its memory at no cost in time**, and walking it without a
  stack is not slower.
- Not tried: a level that mixes very large and very small triangles.

This engine's cell is 4 m unless the game asks for the converter's, right for a level
of 4 m triangles. The ratios want one console check (a ray example) before they are
trusted.

## Left here for other chapters: the character, climbing and hit queries

These sentences of the old "Costs and limits" speak of things that now have chapters
of their own. They stand here unchanged in substance until those chapters take them.

| What | Its cost, as the old text had it | Its chapter |
|---|---|---|
| A player that walks on the level ([`Character`](../reference.md#character)) | Two or three lookups a frame; like `ground` and `push_out`, a character looks only at the squares it stands on | [A character that walks and jumps](../characters.md) |
| Characters walked by the engine from what they want ([`MoveIntent`](../reference.md#moveintent)) | The walks, and nothing in a game without one | [A character that walks and jumps](../characters.md) |
| Edges to grab, low walls to vault ([`Ledges`](../reference.md#ledges), [`vault_check`](../reference.md#vault_check)) | The ledges in the squares near the point | [Ledges, grabbing and climbing](../climbing.md) |
| Hanging from a ledge and climbing ([`Climb`](../reference.md#climb), with the body on a [`Spring`](../reference.md#spring)) | A sweep a frame; a few tests when the hands move | [Climbing](../climbing/climb.md) |
| A shot or a crosshair that says which entity it hit; a punch or a blade's reach ([hit queries](../reference.md#hit-queries)) | The colliders whose boxes the question crosses | [Shots, swings and aiming](../aim.md) |
