# How large the programs are

The size of every example's console program, version by version: what grew, what shrank,
and why. Look here when a game of yours is larger than you expected, or when you want to
know what a new version did to all of them. In short: the smallest game takes 1177 KiB today, where
it took 2316 in 0.10.1; the largest example takes 2127 of the 4096 a program may.

- [What the number is](#what-the-number-is), and how to see it for your own game.
- [Nine programs, every version](#nine-programs-every-version): the short table.
- [What happened between the versions](#what-happened-between-the-versions).
- [What using more of the engine costs](#what-using-more-of-the-engine-costs): `bricks` and `hopper`.
- [What the programs are made of](#what-the-programs-are-made-of), by crate.
- [Every example, every version](#every-example-every-version): the full table.
- [Your own game](#your-own-game): what usually costs.

## What the number is

A game on the console is one file, the *program*: the game's code, the engine, the parts of
Bevy it uses and the console's own libraries. The PS2 loads all of it into its 32 MiB of
memory and it stays there while the game runs. The number on this page is how much memory
that takes, in KiB (1 KiB is 1,024 bytes, 1 MiB is 1,024 KiB).

**A program may take 4096 KiB** (4 MiB). Over that, the build stops
([Memory budgets](performance.md#memory-budgets)).

What the number is **not**:

- **Not models, pictures, sounds or levels.** They are files of their own, loaded into other
  memory. A game with one level and the same game with twenty have the same program. (Data put
  into the code with `include_bytes!` does count.)
- **Not the size of the `.elf` file.** The file also holds the names of all functions, which
  are not loaded. It is about twice as large.
- **Not the web's size.** A `.wasm` file is built by other rules; compare it only with
  itself.
- **Not speed.** A large program is not a slow one.

Every console build prints it:

```sh
./x ps2 quads --release
```

```text
elf-size: program uses 1177 KiB of RAM (budget 4096 KiB)
```

All sizes here are of release builds with the default
[build setting](build-settings.md). A debug build is larger.

## Nine programs, every version

From the smallest program to the largest, in KiB. An empty cell: the example did not exist
yet.

<!-- size-history: short -->

| Example | 0.7.0 | 0.8.0 | 0.9.0 | 0.10.0 | 0.10.1 | 0.11.0 | 0.12.0 | 0.13 (not released) |
|---|---|---|---|---|---|---|---|---|
| [`hello`](first-programs.md#the-hello-example) | 180* | 180* | 180* | 206 | 206 | 205 | 205 | 204 |
| [`quads`](first-programs.md#the-quads-example) | 1814* | 1865* | 2163* | 2274 | 2316 | 1636 | 1638 | 1177 |
| [`sprites`](2d/pictures.md#the-sprites-example) | 1810* | 1862* | 2161* | 2275 | 2319 | 1612 | 1613 | 1150 |
| [`rally`](examples/rally.md) |  | 1982* | 2280* | 2592 | 2647 | 2113 | 2113 | 1434 |
| [`scene`](examples/scene.md) |  |  | 2244* | 2521 | 2572 | 2050 | 2104 | 1448 |
| [`menu`](ui.md#the-menu-example) |  |  |  | 2618 | 2666 | 2301 | 2311 | 1427 |
| [`gleamway`](examples/gleamway.md) |  |  |  |  |  | 3408 | 3449 | 2127 |
| [`city`](city.md#the-city-example) |  |  |  |  |  |  |  | 2051 |
| [`thicket`](rules/thicket.md#the-thicket-example) |  |  |  |  |  |  |  | 2010 |

<!-- /size-history -->

`hello` prints a line and has no Bevy in it. `quads` is the smallest game with the engine's
plugin. The step from the first to the second, about 1,000 KiB today, is what Bevy and the
engine cost before a game does anything of its own.

A mark behind a number says how it is known. No mark: measured from the program that CI
built for that version. `*`: no program was kept, so it was built again from the version's
tag in December 2026.

<!-- size-history: versions -->

| Version | Date | Programs | How the sizes are known |
|---|---|---|---|
| 0.7.0 | 2026-12-17 | 10 | built again from the tag (*) |
| 0.8.0 | 2026-12-17 | 17 | built again from the tag (*) |
| 0.9.0 | 2026-12-17 | 20 | built again from the tag (*) |
| 0.10.0 | 2026-12-18 | 32 | measured from the programs CI built |
| 0.10.1 | 2026-12-18 | 34 | measured from the programs CI built |
| 0.11.0 | 2026-12-20 | 56 | measured from the programs CI built |
| 0.12.0 | 2026-12-20 | 62 | measured from the programs CI built |
| 0.13 (not released) | 2026-12-28 | 95 | measured from the programs CI built |

<!-- /size-history -->

- **Can the two kinds be compared?** `hello`, `quads` and `rally` of 0.10.0 were built again
  as well: 205, 2273 and 2592 KiB, where CI's programs take 206, 2274 and 2592.
- **0.1.0 to 0.6.0 are not recorded.** No program was kept, and none was built again. From
  0.3.0 the README said "about 1 MB", without naming a program. That is no measurement, so it
  is not in the tables.

## What happened between the versions

For the examples with the engine's plugin that are in both versions, in KiB. The middle
change is that of the example in the middle, when all are put in order.

<!-- size-history: jumps -->

| From → to | Programs in both | Middle change | Lowest | Highest |
|---|---|---|---|---|
| 0.7.0 → 0.8.0 | 4 | +53 | `quads` +52 | `pictures` +55 |
| 0.8.0 → 0.9.0 | 8 | +302 | `beep` +297 | `assets` +308 |
| 0.9.0 → 0.10.0 | 11 | +113 | `pictures` +110 | `rally` +312 |
| 0.10.0 → 0.10.1 | 21 | +45 | `quads` +42 | `rally` +55 |
| 0.10.1 → 0.11.0 | 22 | −682 | `beep` −707 | `menu` −365 |
| 0.11.0 → 0.12.0 | 42 | +1 | `lantern` −4 | `scene` +54 |
| 0.12.0 → 0.13 (not released) | 48 | −511 | `gleamway` −1322 | `bricks` −353 |

<!-- /size-history -->

**0.7.0 to 0.8.0: a little larger.** Sound and the vector unit's drawing arrived, and every
game had them. 22 of the 51 KiB in `quads` are memory the console's sound library sets
aside for itself.

**0.8.0 to 0.9.0: about 300 KiB larger.** Scenes from Blender, materials, music, saves and
parents arrived. `quads` uses none of them and grew by 298: the plugin set all of it up in
every game. More than half of it was Bevy's ECS code, copied for the new systems.

**0.9.0 to 0.10.0: about 110 KiB larger, `rally` 312.** Every game got animated skeletons and
a pass of its own over parents and children. 16 KiB are a small stack that is kept free for
reporting a crash on the TV: `hello` has that too, which is why it grew by 26. `rally` was
also rebuilt on a level from Blender, and the scene loader came with it.

**0.10.0 to 0.10.1: about 45 KiB larger.** Coloured lights, soft shadows under things and a
sky were added. The drawing system asked for them in every game, so every game had their
code, also one that draws only rectangles.

**0.10.1 to 0.11.0: about 680 KiB smaller, for a game that did not change.** Two things
happened:

- While 0.11.0 was made, some twenty new features first made every game about 600 KiB
  *larger*: `quads` stood at 2922 KiB. No release was ever that large. The features were
  turned into [jobs](inside/program-size.md#2-the-fix-features-become-jobs), which are in a
  program only if the game names them, and `quads` was back at 2349.
- Then [four parts of Bevy were left out](inside/program-size.md#4-the-experiments):
  reflection (about 430 KiB), the input plugin (132), a check of parents (96) and the time
  plugin (75).

`menu` fell by only 365: in the same version it was rewritten on the engine's new menus,
which it now carries. The scene loader learnt to read more as well, so games with a level
from Blender fell less too, by about 480 to 550.

**0.11.0 to 0.12.0: almost nothing.** Most games moved by 2 KiB or less, although the version
brought climbing, hit queries and feet that find the ground: the jobs work. The games in which
a character walks (`scene`, `hopper`, `gleamway`, `bumps`, `cameras`) grew by 30 to 54 KiB. A
`Character` can be an upright capsule since then, not only a ball. Which of the two it is, is
known only while the game runs, so a game that walks has the code of both.

**0.12.0 to 0.13: about 510 KiB smaller, `gleamway` 1,322.** Two things happened:

- Release builds now compile
  [each crate as one piece](inside/program-size.md#one-piece-a-crate-in-every-release-build)
  instead of sixteen, so the compiler sees more code that can be shared or dropped. That alone
  made `quads` 116 KiB smaller when it was measured.
- Bevy's code for inserting, spawning, queries and registering was copied for each type a game
  uses. With a patch to `bevy_ecs` most of it is compiled once
  (`patches/bevy_ecs/PATCH.md`). The more components and systems a game has, the more it
  gains: `gleamway` has the most.

## What using more of the engine costs

While 0.13 was made, `bricks` and `hopper` were **rewritten to use more of the engine**, and
a game carries what it uses. Before `bevy_ecs` was patched, that made them larger than in
0.12.0. Now they are smaller, like all the others, but the rewrite still has its price.

In both, the changes pull in opposite directions:

| | `bricks` | `hopper` |
|---|---|---|
| In 0.12.0 | 1676 KiB | 2118 KiB |
| Just before the rewrite (most of the difference: one piece a crate) | 1551 | 1961 |
| Just after the rewrite | 1807 (**+256**) | 2239 (**+278**) |
| At the end of that month's work, before the patch | 1806 | 2216 |
| In 0.13, with the patch | 1323 | 1592 |

(The second and third row were written down when the rewrite was made.)

What the rewrite brought in, by the names of the functions in the two programs, before the
patch:

| `bricks`: functions that name | 0.12.0 | Before the patch |
|---|---|---|
| Bevy's states, or the game's own state `Phase` | 0 KiB | 193 KiB |
| Actions (`ActionState`, `PlayerInput`) | 1 | 52 |
| Anything else of the game | 129 | 64 |

| `hopper`: functions that name | 0.12.0 | Before the patch |
|---|---|---|
| Properties from Blender (in 0.13 they also become components, `app.property`) | 72 KiB | 145 KiB |
| The engine's walking by a `MoveIntent` | 0 | 62 |
| Actions | 1 | 60 |

- **`bricks`** had one system with a `match` on a field. Now its phases are a Bevy state, with
  a system for each and a schedule for entering and leaving. It is the example's
  first state, and the first one brings all of `bevy_state` and what it wakes up in the ECS.
  The bat is moved by actions, not by reading the buttons.
- **`hopper`** called the walking code itself. Now the engine walks the character, a pick-up
  and the goal are components made from Blender's properties, and the buttons are actions.

Was it worth it? The code is easier to read and to extend
([Before and after](ecs/before-and-after.md)), and both are far below 4096 KiB. A game near the
limit may choose otherwise.

Two small programs without the plugin are larger than in 0.12.0 by a few KiB: `vu1test` by 8, because it now checks
fog as well, and `selftest` by 3, almost all of it Rust's own code for printing numbers.

## What the programs are made of

In KiB, from `tools/size-by-crate.py`. A *crate* is a Rust library. Generic code counts for the
crate that wrote it: the code of a query in your game is counted under `bevy_ecs`.

`quads`, the smallest game with the plugin:

| Part | 0.9.0* | 0.10.0 | 0.10.1 | 0.11.0 | 0.12.0 | 0.13 |
|---|---|---|---|---|---|---|
| `bevy_ecs`: entities, systems, queries | 732 | 788 | 799 | 659 | 660 | 450 |
| `core`, `alloc`: Rust's own library | 238 | 276 | 280 | 253 | 224 | 140 |
| The console's C libraries | 198 | 214 | 214 | 215 | 215 | 217 |
| `bevy_ps2`: the engine | 81 | 84 | 101 | 146 | 164 | 107 |
| Hash maps (`hashbrown`, `indexmap`, `foldhash`) | 167 | 170 | 170 | 145 | 143 | 126 |
| Reflection (`bevy_reflect` and `serde`) | 363 | 353 | 353 | 0 | 0 | 0 |
| `bevy_app` | 98 | 102 | 108 | 77 | 82 | 31 |
| `bevy_time`, `bevy_input`, `bevy_transform` | 154 | 145 | 145 | 31 | 39 | 8 |
| The game itself | 10 | 12 | 12 | 12 | 12 | 7 |
| The rest | 121 | 128 | 134 | 98 | 98 | 91 |

`rally`, a 3D game with a level from Blender:

| Part | 0.9.0* | 0.10.0 | 0.10.1 | 0.11.0 | 0.12.0 | 0.13 |
|---|---|---|---|---|---|---|
| `bevy_ecs` | 783 | 962 | 982 | 877 | 876 | 549 |
| `core`, `alloc` | 286 | 363 | 369 | 369 | 341 | 186 |
| The console's C libraries | 197 | 214 | 214 | 215 | 215 | 217 |
| `bevy_ps2` | 85 | 121 | 139 | 260 | 278 | 196 |
| Hash maps | 167 | 170 | 170 | 145 | 142 | 126 |
| Reflection | 363 | 353 | 353 | 0 | 0 | 0 |
| `bevy_app` | 98 | 102 | 108 | 77 | 82 | 31 |
| `bevy_time`, `bevy_input`, `bevy_transform` | 154 | 145 | 145 | 31 | 39 | 8 |
| The game itself | 22 | 22 | 22 | 22 | 22 | 13 |
| The rest | 125 | 139 | 145 | 117 | 117 | 108 |

`gleamway`, a whole small game:

| Part | 0.11.0 | 0.12.0 | 0.13 |
|---|---|---|---|
| `bevy_ecs` | 1519 | 1527 | 889 |
| `core`, `alloc` | 548 | 517 | 208 |
| The console's C libraries | 226 | 226 | 230 |
| `bevy_ps2` | 511 | 563 | 389 |
| Hash maps | 154 | 153 | 140 |
| `bevy_app` | 81 | 86 | 34 |
| `bevy_time`, `bevy_input`, `bevy_transform` | 35 | 42 | 12 |
| `bevy_state` | 58 | 58 | 9 |
| The game itself | 95 | 95 | 46 |
| The rest | 183 | 183 | 170 |

What to see in them:

- **`bevy_ecs` is the largest part of every game, and it grows with the game**: 450 KiB in
  `quads`, 889 in `gleamway`. Every system, query and component type still has some code of its
  own.
- **A game's own lines are the smallest part.** What they *name* is what costs.
- Compare one column with the next with care: when the compiler's settings change, as in 0.13,
  the same function can be counted under another crate.

These three tables are written by hand, from the same programs as the rest.

## Every example, every version

In KiB, with the change from the version before in brackets (rounded by itself, so it can be 1
off). "First in" is the first version that had the example.

### Whole games

<!-- size-history: games -->

| Example | First in | 0.7.0 | 0.8.0 | 0.9.0 | 0.10.0 | 0.10.1 | 0.11.0 | 0.12.0 | 0.13 (not released) |
|---|---|---|---|---|---|---|---|---|---|
| [`bricks`](examples/bricks.md) | 0.10.0 |  |  |  | 2334 | 2382 (+48) | 1676 (−706) | 1676 (0) | 1323 (−353) |
| [`forage`](examples/forage.md) | 0.10.0 |  |  |  | 2342 | 2387 (+46) | 1725 (−662) | 1725 (0) | 1215 (−510) |
| [`gleamway`](examples/gleamway.md) | 0.11.0 |  |  |  |  |  | 3408 | 3449 (+41) | 2127 (−1322) |
| [`hopper`](examples/hopper.md) | 0.10.0 |  |  |  | 2535 | 2584 (+49) | 2081 (−503) | 2118 (+37) | 1592 (−526) |
| [`rally`](examples/rally.md) | 0.8.0 |  | 1982* | 2280* (+298) | 2592 (+312) | 2647 (+55) | 2113 (−534) | 2113 (0) | 1434 (−679) |
| [`scene`](examples/scene.md) | 0.9.0 |  |  | 2244* | 2521 (+277) | 2572 (+52) | 2050 (−522) | 2104 (+54) | 1448 (−656) |
| [`thicket`](rules/thicket.md#the-thicket-example) | 0.13 (not released) |  |  |  |  |  |  |  | 2010 |
| [`tiles`](examples/tiles.md) | 0.11.0 |  |  |  |  |  | 1848 | 1847 (−1) | 1269 (−578) |

<!-- /size-history -->

### Examples of one feature or a few

<!-- size-history: features -->

| Example | First in | 0.7.0 | 0.8.0 | 0.9.0 | 0.10.0 | 0.10.1 | 0.11.0 | 0.12.0 | 0.13 (not released) |
|---|---|---|---|---|---|---|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1360 |
| [`aim`](aim/assist.md#the-aim-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1244 |
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1472 |
| [`assets`](assets.md#the-assets-example) | 0.8.0 |  | 1883* | 2191* (+308) | 2305 (+114) | 2350 (+45) | 1647 (−703) | 1652 (+5) | 1194 (−458) |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1361 |
| [`beep`](audio.md#the-beep-example) | 0.8.0 |  | 1835* | 2132* (+297) | 2245 (+113) | 2289 (+44) | 1582 (−707) | 1583 (+2) | 1139 (−444) |
| [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) | 0.11.0 |  |  |  |  |  | 1606 | 1608 (+2) | 1167 (−441) |
| [`blast`](blast/example.md#the-blast-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1747 |
| [`bot`](ecs/the-bot.md#the-bot-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1324 |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | 0.11.0 |  |  |  |  |  | 2145 | 2176 (+30) | 1505 (−670) |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | 0.11.0 |  |  |  |  |  | 1930 | 1964 (+34) | 1374 (−589) |
| [`city`](city.md#the-city-example) | 0.13 (not released) |  |  |  |  |  |  |  | 2051 |
| [`climb`](climbing/climb.md#the-climb-example) | 0.12.0 |  |  |  |  |  |  | 2144 | 1535 (−609) |
| [`cubes`](models.md#the-cubes-example) | 0.7.0 | 1801* | 1854* (+53) | 2156* (+302) | 2269 (+113) | 2315 (+45) | 1612 (−702) | 1613 (+1) | 1168 (−445) |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | 0.11.0 |  |  |  |  |  | 1911 | 1914 (+3) | 1339 (−575) |
| [`display`](display.md#the-display-example) | 0.11.0 |  |  |  |  |  | 1670 | 1672 (+3) | 1202 (−471) |
| [`doors`](levels/flow.md#the-doors-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1755 |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1612 |
| [`dusk`](lighting/examples.md#the-dusk-example) | 0.10.1 |  |  |  |  | 2518 | 2034 (−483) | 2033 (−1) | 1407 (−627) |
| [`echoes`](audio/volumes-and-places.md#the-echoes-example) | 0.11.0 |  |  |  |  |  | 1745 | 1746 (+1) | 1225 (−521) |
| [`embers`](particles/examples.md#the-embers-example) | 0.11.0 |  |  |  |  |  | 1781 | 1782 (0) | 1252 (−529) |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | 0.11.0 |  |  |  |  |  | 2258 | 2260 (+2) | 1491 (−769) |
| [`feet`](ik.md#the-feet-example) | 0.12.0 |  |  |  |  |  |  | 2035 | 1407 (−627) |
| [`fields`](tiles/examples.md#the-fields-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1568 |
| [`fog`](effects/fog.md#the-fog-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1194 |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1153 |
| [`gallery`](examples/gallery.md) | 0.10.0 |  |  |  | 2446 | 2501 (+55) | 1956 (−545) | 1957 (+2) | 1333 (−624) |
| [`grabs`](climbing.md#the-grabs-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1405 |
| [`guards`](sight/guards.md#the-guards-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1473 |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1580 |
| [`jukebox`](audio/music.md#the-jukebox-example) | 0.10.0 |  |  |  | 2326 | 2370 (+44) | 1684 (−686) | 1685 (+1) | 1204 (−481) |
| [`lantern`](lighting/examples.md#the-lantern-example) | 0.11.0 |  |  |  |  |  | 1783 | 1779 (−4) | 1276 (−503) |
| [`launches`](assets/files.md#the-launches-example) | 0.10.0 |  |  |  | 2292 | 2337 (+45) | 1685 (−651) | 1685 (−1) | 1200 (−485) |
| [`layers`](animation/layers.md#the-layers-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1430 |
| [`ledges`](climbing.md#the-ledges-example) | 0.12.0 |  |  |  |  |  |  | 1990 | 1417 (−573) |
| [`levels`](levels/example.md#the-levels-example) | 0.11.0 |  |  |  |  |  | 2266 | 2271 (+4) | 1462 (−808) |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1722 |
| [`lod`](lod/examples.md#the-lod-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1558 |
| [`lod-props`](lod/examples.md#the-lod-props-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1387 |
| [`menu`](ui.md#the-menu-example) | 0.10.0 |  |  |  | 2618 | 2666 (+48) | 2301 (−365) | 2311 (+10) | 1427 (−883) |
| [`mist`](effects/fog.md#the-mist-example) | 0.11.0 |  |  |  |  |  | 1712 | 1711 (−1) | 1230 (−481) |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | 0.11.0 |  |  |  |  |  | 1638 | 1638 (0) | 1180 (−458) |
| [`models`](models/materials.md#the-models-example) | 0.8.0 |  | 1870* | 2173* (+303) | 2286 (+113) | 2331 (+44) | 1628 (−702) | 1630 (+2) | 1183 (−448) |
| [`motor`](characters/intent.md#the-motor-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1381 |
| [`moves`](characters/moves.md#the-moves-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1424 |
| [`music`](audio/music.md#the-music-example) | 0.9.0 |  |  | 2131* | 2244 (+113) | 2289 (+45) | 1606 (−682) | 1606 (0) | 1164 (−442) |
| [`occluders`](occluders.md#the-occluders-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1614 |
| [`pictures`](2d/pictures.md#the-pictures-example) | 0.7.0 | 1784* | 1839* (+55) | 2144* (+304) | 2253 (+110) | 2299 (+45) | 1595 (−703) | 1596 (0) | 1146 (−449) |
| [`platformer`](2d/bodies.md#the-platformer-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1282 |
| [`players`](input/more.md#the-players-example) | 0.11.0 |  |  |  |  |  | 1701 | 1701 (0) | 1201 (−501) |
| [`playground`](blender/playground.md#the-playground-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1937 |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1466 |
| [`puppet`](animation/bones.md#the-puppet-example) | 0.10.0 |  |  |  | 2442 | 2494 (+52) | 1970 (−524) | 1971 (+1) | 1356 (−614) |
| [`quads`](first-programs.md#the-quads-example) | 0.4.0 | 1814* | 1865* (+52) | 2163* (+298) | 2274 (+111) | 2316 (+42) | 1636 (−680) | 1638 (+2) | 1177 (−461) |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1452 |
| [`reactions`](hits/reactions.md#the-reactions-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1750 |
| [`rope`](rope.md#the-rope-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1505 |
| [`saves`](saves.md#the-saves-example) | 0.9.0 |  |  | 2129* | 2240 (+110) | 2284 (+44) | 1588 (−695) | 1589 (0) | 1189 (−399) |
| [`screens`](ui/screens.md#the-screens-example) | 0.11.0 |  |  |  |  |  | 2503 | 2510 (+7) | 1522 (−988) |
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | 0.11.0 |  |  |  |  |  | 1763 | 1762 (−1) | 1288 (−474) |
| [`sparks`](particles/examples.md#the-sparks-example) | 0.10.0 |  |  |  | 2292 | 2336 (+44) | 1631 (−705) | 1634 (+3) | 1156 (−478) |
| [`sprites`](2d/pictures.md#the-sprites-example) | 0.6.0 | 1810* | 1862* (+52) | 2161* (+299) | 2275 (+114) | 2319 (+44) | 1612 (−707) | 1613 (+1) | 1150 (−463) |
| [`states`](animation/states.md#the-states-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1492 |
| [`streaming`](tiles/examples.md#the-streaming-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1540 |
| [`stress`](measuring/time-and-memory.md#the-stress-example) | 0.10.0 |  |  |  | 2317 | 2361 (+44) | 1662 (−699) | 1661 (0) | 1189 (−473) |
| [`surfaces`](effects.md#the-surfaces-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1373 |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | 0.12.0 |  |  |  |  |  |  | 1918 | 1362 (−555) |
| [`targets`](aim.md#the-targets-example) | 0.12.0 |  |  |  |  |  |  | 2029 | 1380 (−648) |
| [`trial-bullet`](physics-trial.md#the-trial-bullet-example) | 0.11.0 |  |  |  |  |  | 2416 | 2417 (+1) | 1906 (−511) |
| [`trial-own`](physics-trial.md#the-trial-own-example) | 0.11.0 |  |  |  |  |  | 1752 | 1753 (+1) | 1280 (−473) |
| [`tweens`](time/tweens.md#the-tweens-example) | 0.11.0 |  |  |  |  |  | 1935 | 1939 (+4) | 1326 (−613) |
| [`walker`](characters.md#the-walker-example) | 0.12.0 |  |  |  |  |  |  | 1911 | 1334 (−576) |
| [`workflow`](workflow/example.md#the-workflow-example) | 0.13 (not released) |  |  |  |  |  |  |  | 1794 |

<!-- /size-history -->

### Without the engine's plugin

They use the console directly, most of them to measure or to test one thing. Two take a piece
of Bevy without the plugin: `ecs-bench` the ECS, which is why it is so much larger than the
others, and `selftest` the transforms.

<!-- size-history: no-plugin -->

| Example | First in | 0.7.0 | 0.8.0 | 0.9.0 | 0.10.0 | 0.10.1 | 0.11.0 | 0.12.0 | 0.13 (not released) |
|---|---|---|---|---|---|---|---|---|---|
| [`bilin`](measuring/pictures.md#the-bilin-example) | 0.11.0 |  |  |  |  |  | 247 | 247 (0) | 242 (−5) |
| [`blends`](measuring/pictures.md#the-blends-example) | 0.11.0 |  |  |  |  |  | 227 | 227 (0) | 225 (−2) |
| [`ecs-bench`](measuring/time-and-memory.md#the-ecs-bench-example) | 0.3.0 | 845* | 845* (0) | 845* (0) | 911 (+67) | 911 (0) | 909 (−2) | 909 (0) | 733 (−177) |
| [`files`](assets/files.md#the-files-example) | 0.2.0 | 194* | 194* (0) | 194* (−1) | 212 (+18) | 212 (0) | 212 (0) | 212 (0) | 210 (−1) |
| [`gamepad`](input.md#the-gamepad-example) | 0.2.0 | 206* | 206* (0) | 208* (+1) | 226 (+18) | 226 (0) | 228 (+2) | 228 (0) | 227 (−1) |
| [`hello`](first-programs.md#the-hello-example) | 0.1.0 | 180* | 180* (0) | 180* (0) | 206 (+26) | 206 (0) | 205 (0) | 205 (0) | 204 (−1) |
| [`oops`](troubleshooting.md#the-oops-example) | 0.10.0 |  |  |  | 231 | 231 (0) | 231 (0) | 231 (0) | 229 (−2) |
| [`selftest`](testing.md#the-selftest-example) | 0.1.0 | 218* | 218* (0) | 218* (0) | 236 (+18) | 236 (0) | 274 (+38) | 274 (0) | 276 (+2) |
| [`shades`](measuring/pictures.md#the-shades-example) | 0.10.0 |  |  |  | 227 | 227 (0) | 227 (0) | 227 (0) | 225 (−2) |
| [`spin`](measuring.md#the-spin-example) | 0.8.0 |  | 177* | 177* (0) | 206 (+29) | 206 (0) | 206 (0) | 206 (0) | 204 (−1) |
| [`texels`](measuring/pictures.md#the-texels-example) | 0.10.1 |  |  |  |  | 232 | 232 (0) | 232 (0) | 230 (−2) |
| [`threads`](measuring.md#the-threads-example) | 0.8.0 |  | 183* | 183* (0) | 207 (+24) | 207 (0) | 207 (0) | 207 (0) | 206 (−1) |
| [`triangle`](measuring/pictures.md#the-triangle-example) | 0.1.0 | 199* | 199* (0) | 199* (0) | 217 (+18) | 217 (0) | 217 (0) | 217 (0) | 216 (−1) |
| [`vu1test`](measuring/pictures.md#the-vu1test-example) | 0.8.0 |  | 205* | 214* (+8) | 236 (+23) | 246 (+9) | 254 (+8) | 254 (0) | 260 (+6) |

<!-- /size-history -->

## Your own game

**See the number.** `./x ps2 <game> --release` prints it at every build. Write it down now and
then, with the date: a jump is easy to explain on the day it happens.

**See what it is made of.**

```sh
python3 tools/size-by-crate.py target/ps2/release/<game>.elf
```

**See what a change cost.** Keep the program from before, and give the tool both:

```sh
cp target/ps2/release/<game>.elf before.elf
# ... change something, then ./x ps2 <game> --release
python3 tools/size-by-crate.py before.elf target/ps2/release/<game>.elf
```

It prints the difference for each crate, and then the 30 functions that changed most. Read the
*names* in that second list: they say which component, system or feature the code belongs to. A
function that only got another name shows up twice, once with a minus and once with a plus; take
the two together.

**What usually costs.** A game grows by what it *uses*. Moving to a new engine version adds
little by itself; the features you take up afterwards do. The first use of a feature is the
expensive one, a second use costs little:

| The first ... | About | Where that is from |
|---|---|---|
| property from Blender that becomes a component (`app.property`) | 106 KiB | [Features become jobs](inside/program-size.md#2-the-fix-features-become-jobs) |
| kind, after that (`app.kind`) | 15 KiB | the same |
| Bevy state | up to 190 KiB with the systems that use it | `bricks`, [above](#what-using-more-of-the-engine-costs) |
| character walked by the engine | 60 KiB | `hopper`, above |
| action (`ActionState`, `PlayerInput`) | 50 to 60 KiB | `bricks` and `hopper`, above |
| rope | 34 to 37 KiB | [Ropes](rope.md) |
| blast | 68 to 87 KiB | [Blasts](blast.md) |
| use of Bevy's reflection (the `reflect` feature, off by default) | 430 KiB | [Reflection off](inside/program-size.md#41-reflection-off) |

These were measured before `bevy_ecs` was patched, and are about twice what they are now. In an
action game measured before and after: the first blast 53 KiB, then 26; a kind of enemy with an
attack of its own 35, then 16; a small system 7, then 4.

Beyond that, each further system, query and message is a few KiB
([What a game pays for what it does not use](performance.md#what-a-game-pays-for-what-it-does-not-use)).

**When it gets tight:** `--opt=size-one-unit` makes a program about 40 % smaller for a frame
about 9 % slower ([Build settings](build-settings.md)). All the other ways are in
[Program size](optimise/program-size.md).

## Keeping this page up to date

The sizes are kept in [`tools/size-history.txt`](../tools/size-history.txt), a line for each, and
`tools/size-history.py` writes the tables from them:

```sh
python3 tools/size-history.py add 0.13.0 <folder of .elf files>   # records a version
python3 tools/size-history.py write                               # writes the tables here
python3 tools/size-history.py check                               # fails if they disagree
```

It is a step of every release ([Contributing](../CONTRIBUTING.md#versions-and-releases)). CI
runs `check`. The version `develop` stands for what is not released yet, here the programs CI
built on 28 December 2026; adding a release takes its column out. The text between the
tables is written by hand: add to it what a new version changed, and why.

Nothing here stops a program from growing. For `hello`, `quads` and `rally`,
[the size guard](testing.md#the-size-guard) does.
