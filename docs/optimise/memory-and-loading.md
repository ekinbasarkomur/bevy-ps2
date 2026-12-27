# Memory and loading

Part of [Optimising for the console](README.md). This page is about the console's memory
budgets and about getting a level in and out of them: loading without freezing,
unloading without leaving holes, worlds larger than memory, and sound. Read it when the
heap or video memory fills, when the picture stops while loading, or before you design
a world that does not fit in one level. Program size has [its own page](program-size.md).

**Status:** of the ten techniques here, four are built and only run on a PC and the web
(unloading to a mark, loading a part each frame, a level in tiles, streaming the world);
four are partly built; two are not built. None has been timed on a console. The [status table](status.md) has them all.

**Where the numbers come from.** *(console)*: measured on a PlayStation 2. *(PC)*:
measured on a PC; for memory that means the same budgets the console has, since the PC
and web builds enforce them. *(calculation)*: worked out. "Used in" names only games
whose source was read (on 2026-12-19); see [Sources](README.md#sources).

## The memory budgets, and who spends them

The console has separate limits, each stopping a game in its own way; the engine enforces
the same limits on the PC and the web.

- **Runs on:** main CPU; the tools that print sizes.
- **For:** knowing which budget is filling and what fills it.
- **Our status:** **partly built.** Every budget is enforced on all three platforms
  ([Performance](../performance.md#memory-budgets)). Totals: `ps2_rt::heap::used()` and
  `peak()` (`crates/ps2-rt/src/heap.rs:61`, `:66`), `Display::free_texture_kb()`, the
  program's size at every build, the [build report](../performance.md#the-build-report)
  (assets by kind), `tools/size-by-crate.py` (the program by crate). Not built: the heap
  by owner (allocations tagged with who made them) and one view of all three budgets with
  their parts.
- **Used in:** no sourced example.

**The budgets.**

| Memory | Budget | Holds | Over it |
|---|---|---|---|
| Heap | 26 MiB | meshes, collision, animation, sounds, entities | `OUT OF MEMORY` and a panic |
| Program | 4 MiB | code and fixed data | the build stops |
| Stack | 128 KiB | function calls | "stack overflow" panic (checked once a frame on a console) |
| Video memory | 4 MB | screen buffers, depth, textures | `out of video memory` and a panic |

Memory is the one budget you can check without a console
([Three platforms](../PLATFORMS.md)).

**What is missing.** The numbers are totals: they do not say *who* holds the memory. The
catalog plans one command that shows the three budgets as bars, each cut into its parts
(meshes, collision; buffers, each texture; each crate). For the heap that needs every
allocation tagged with its owner.

**How the repository differs.** The build report and `size-by-crate.py` already cover the
program and the assets, in two tools rather than one view. Nothing covers the heap by
owner.

## Loading and unloading levels with marks

Put a mark before a level is loaded; to unload, give back everything loaded since the
mark at once, like taking plates off the top of a stack.

- **Runs on:** main CPU.
- **For:** the second level's memory coming back without holes.
- **Our status:** **built, not run on a console.** `Levels::switch_to`
  (`crates/bevy_ps2/src/levels.rs:84`), `Scenes::unload_since`
  (`crates/bevy_ps2/src/scene.rs:1626`), and the same on `Display` and `Meshes`. Round two
  levels six times: memory the same to the byte from the third round on, video memory and
  entity counts the same every round *(PC)*. Guide: [Levels and loading](../levels.md).
  Counters: `heap::used()`, `free_texture_kb()`.
- **Used in:** Jak and Daxter keeps two levels in memory ("there are two levels in
  memory!", `engine/level/level-h.gc` in the [OpenGOAL source](https://github.com/open-goal/jak-project));
  Ratchet & Clank loads each level's code and data from the level's file
  ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/file_loading.md)).

**How it works.**

```
 video memory, filled from the bottom         after unload_since(mark)
 ┌──────────────────────┐                    ┌──────────────────────┐
 │ level 2 textures     │ ◄─ since the mark   │                      │
 │ level 2 textures     │                    │     free, in one     │
 ├── mark ──────────────┤                    ├── mark ──────────────┤
 │ font, player, HUD    │ ◄─ kept all game    │ font, player, HUD    │
 └──────────────────────┘                    └──────────────────────┘
```

Taking one plate from the middle would leave a hole that only a texture of the same size
or smaller could fill, and after a few levels the free space would be all holes. Giving
back everything above a mark leaves no hole and costs nothing. Meshes and scenes follow
the same rule.

The rule for game code: load what stays for the whole game first (the player, the font,
the HUD's pictures), then go to the first level; everything loaded after that belongs to
the level and goes with it. An id of something unloaded goes *stale*: a stale mesh is not
drawn, a stale scene answers queries with nothing, and a stale id never points at
something loaded later. A forgotten entity is not drawn instead of crashing the game
([Ids of things that are gone](../levels.md#ids-of-things-that-are-gone)).

**Limits.** Only in stack order (never one thing from the middle); sounds are not
unloaded; a prop two levels both ask for is read again for each (load such props before
the first level).

**How the repository differs.** In name only: the catalog puts `mark` and `unload_since`
on `Levels`; they are on `Scenes`, `Display` and `Meshes`, and `Levels` uses them.

## Loading a part each frame

Cut loading into small parts, do one each frame, and draw a frame in between.

- **Runs on:** main CPU.
- **For:** the screen freezing while a level loads.
- **Our status:** **built, not run on a console.** `Loading`
  (`crates/bevy_ps2/src/scene.rs:919-937`): a part is 64 KB of a file
  (`scene.rs:766`), one texture decoded and copied to video memory, about 2,000
  triangles handed to the renderer, or a level's collision. `Levels::progress()` gives
  0 to 1 for a loading bar ([A loading screen](../levels.md#4-a-loading-screen)). How
  long a part takes from a disc is not measured, and nothing counts it.
- **Used in:** no sourced example.

**What still stops the picture.** A part is never cut in the middle. Reading 64 KB takes
as long as the device takes: a disc must first find the file. A large texture is decoded
in one go. During such a part the picture stops, and music played from its file can
stutter. A small level is ten to fifteen parts.

## A reader thread

A second thread takes read requests from a queue and does them, while the game thread
goes on drawing.

- **Runs on:** main CPU (a thread) and the I/O processor.
- **For:** the game waiting until a read call returns.
- **Our status:** **not built** (searched `CreateThread` and "reader thread" in `crates`:
  none; `examples/threads` only lists threads). On the roadmap, first for music
  ([Roadmap](../ROADMAP.md#0110--a-complete-game), "Music on its own thread"). No
  counter for read time.
- **Used in:** music streamed from disc was usual on the console ("We've tended to
  stream stereo music tracks ever since we moved to CDs with Playstation", a sound
  designer in [Mix, 2001](https://www.mixonline.com/sfp/sound-playstation2-369087));
  whether it ran on a thread of its own is not said.

**How it works.** While the disc works, the CPU has nothing to do, so a reader thread
takes almost nothing from the game's time. When a read is done, the data goes into a
buffer and the game picks it up the next frame. The same thread can read music ahead.

**Costs.** A thread, a queue and a lock, written with care: atomic operations are limited
on this console. It is the condition for [streaming](#streaming-the-world).

## A level in tiles

Cut the level into squares of a fixed size (32 or 64 metres, say), each with its own
mesh, collision, list of objects and bounding ball.

- **Runs on:** the converter (cutting); main CPU (using the tiles).
- **For:** a level that cannot be culled, loaded in parts or simplified far away because
  it is one piece.
- **Our status:** **built, not run on a console.** [`Tiles`](../tiles.md) loads a
  world of square tiles, each an ordinary level (`LVL_`, `COL_`) exported around its
  middle, and answers collision and ledges across them as one level
  (`crates/bevy_ps2/src/tiles.rs`). Each tile still has one collision grid of at most
  64 cells a side, whose cells grow to cover a wider one (a 512 m tile: 8 m cells). The
  converter does not cut a level into tiles: they are made in Blender
  ([From Blender](../BLENDER.md#a-world-in-tiles)). Example `fields`.
- **Used in:** no sourced example of fixed tiles (Jak and Daxter's world is in levels,
  two at a time, see [streaming](#streaming-the-world)).

**Four gains from one layout.** A tile out of view is not drawn. A far tile is drawn in
its coarse version. A tile in a file of its own can be loaded on its own. Physics and
queries look only at the tiles nearby.

**Why early.** If the shape of level data changes later, the converter, collision,
drawing and every level have to be gone through again. So the data is laid out tile by
tile from the start, even before a large world is needed; a level of one tile is the
simple case.

**Costs.** Seams at tile edges: the corners of two tiles must round to exactly the same
numbers, or light leaks between them.

## Streaming the world

Keep only the tiles around the player in memory, and load the next ones while the game
goes on.

- **Runs on:** main CPU and the I/O processor.
- **For:** a world that does not fit in 26 MiB, without loading screens.
- **Our status:** **built; run on a console with files through the network, not from a
  disc.** [`Tiles`](../tiles.md): tiles
  around the player loaded a part a frame within a time budget, nearest first, and
  given back in any order from fixed slots (a stretch of video memory each; the heap
  measured per slot against a budget); inside them, objects spawned within a spawn
  radius and prop files loaded within a larger load radius; props in versions by
  distance, only those near their distance in memory. Per-object radii from Blender
  properties. Measured on the console: a 128 m tile of 512 triangles keeps 59 KB of heap and
  2 KB of video memory; loading takes at most 6 ms a frame with the files coming through the
  network ([the times by kind of part](../tiles.md#what-loading-costs-on-the-console)).
  No reader thread yet: the frame still waits for each answer of the device. Examples `fields`, `streaming`,
  `lod`.
- **Used in:** Jak and Daxter: "levels could be moved in and out of memory without
  stalling gameplay" ([postmortem](https://www.gamedeveloper.com/design/postmortem-naughty-dog-s-i-jak-and-daxter-the-precursor-legacy-i-)),
  and when loading falls behind, Jak trips and falls (the state `target-load-wait` in
  `engine/target/target2.gc`, [OpenGOAL source](https://github.com/open-goal/jak-project));
  Grand Theft Auto III: "Streaming involves loading models from the DVD as the player
  moves around", with models close together in the world placed close together on the
  disc ([its technical director's posts](https://gist.github.com/WillPresley/d57d48b3d5f7f7b4bde4a2a3547c7de6));
  Mass Effect (not a PS2 game) used elevators "so we didn't have to show boring loading
  screens" ([Engadget, 2009](https://www.engadget.com/2009-12-06-mass-effect-2-ditching-elevators-for-load-screens.html)).

**How it works.**

1. Keep the tiles around the player in memory: 3 × 3, say.
2. As the player nears a tile's edge, ask the reader thread for the next row of tiles in
   that direction; let go of the row behind.
3. The player must not get there before the new tile does: a race between the player's
   speed and the disc's. Narrow passages, bends, doors and lifts are put into level
   design to win it.
4. Keep only the coarse version of far tiles; ask for the full one when they come near.

**The memory side.** "Give back everything since a mark" does not fit here, because
tiles do not leave in the order they came. Use [fixed pools](#fixed-pools) instead: a
slot of the same size for every tile, and texture slots of the same size in video memory.
Equal slots leave no holes; the cost is that every tile must fit the largest tile's
budget.

**The number side.** The further from the world's centre, the coarser an `f32`: 8 km out,
a step is about a millimetre *(calculation)* and movement starts to shake. Keep positions
relative to the tile, or move the world's centre with the player.

**Unknowns.** The disc's real read speed and time to find a file have not been measured
for this project.

## Fixed pools

An array of equal slots set aside up front for one kind of thing, with a list of the
free ones.

- **Runs on:** main CPU.
- **For:** memory breaking into pieces in a long session: enough free in total, but no
  single block large enough.
- **Our status:** **partly built.** Fixed-size storage inside features: `Emitter`
  capacity, `Overlaps` (256 pairs), `DebugDraw` (2,048 lines), tweens, actions,
  `Instances` (changelog 0.11.0). No general pool (searched "pool" in
  `crates/bevy_ps2/src` and `crates/ps2-rt/src`: none). Counter: `Overlaps::dropped()`,
  for pairs only.
- **Used in:** no sourced example.

**How it works.** Taking a slot is taking one from the free list; giving it back is
putting it on the list. A few instructions, always the same time, no breaking up.

**Costs.** The pool's size is chosen up front and, once full, a new request is refused
(or, in this engine, dropped and counted).

## A budget per level, and modules as features

Leave out at build time what a game never uses, and let each level say how much of each
module it needs.

- **Runs on:** the build (features); main CPU (per-level capacities).
- **For:** physics, particles and the like holding memory and program space in levels
  that do not use them.
- **Our status:** **partly built.** Cargo features (`debug`, `window`, `reflect`,
  `frame-log`) and jobs registered on first use keep code out
  (`crates/bevy_ps2/src/jobs.rs`; [Program size](../inside/program-size.md#2-the-fix-features-become-jobs)).
  Per-level capacities (a `PhysicsBudget`) are not built (searched: none).
- **Used in:** no sourced example.

**How it works.**

- *At build time.* Each module is a cargo feature, or registers its work only when a
  game first uses it. A game that never uses vehicle physics has none of its code.
- *Per level.* Each level states its capacities: 16 bodies, 64 contacts, 256 particles.
  That much memory is set aside when the level loads. A module like cloth holds memory
  only in the levels that use it.

Code cannot be taken out of the program per level: once built in, it is there. Swapping
code per level is the [code overlay](program-size.md#program-chaining-and-code-overlays)'s
job.

## Doing the heavy work in the converter

Whatever can be worked out once, when the game is built, is done there; the console
reads the ready result.

- **Runs on:** the converter (`tools/gltf2scene.py`, the asset tools).
- **For:** the console computing, while loading or playing, a result that is always the
  same.
- **Our status:** **partly built.** Done ahead: palette reduction, the mesh layout for
  VU1, levels of detail by name, triggers, the build report. Still on the console: the
  collision grid is built while loading (one part of `Loading`). Not built: grab points,
  impostor pictures, noise textures, tiles.
- **Used in:** Jak and Daxter and Ratchet & Clank build their level meshes' coarse
  versions ahead of time ("reduced in quality in a predetermined way",
  [Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/tfrag_renderer.md)).

**What belongs there:** the collision grid, edge flags, grab points and their order,
coarse versions, impostor pictures, baked light, palette textures, noise textures, tiles,
the VU1 layout of meshes.

**Gains.** Shorter loading and less code on the console. Mistakes show at build time,
by name: the build report's triangle counts, video memory, budget warnings and
misspelt property names ([The build report](../performance.md#the-build-report)).

## Sound memory and music (ADPCM)

Keep sounds in the sound chip's own compressed form, which it plays by itself.

- **Runs on:** the sound chip (SPU2) and main CPU.
- **For:** sounds taking 48,000 bytes a second in memory.
- **Our status:** **not built**; "to decide after that measurement … Not started"
  ([Roadmap](../ROADMAP.md#0110--a-complete-game);
  [Sound and music](../audio.md#what-sounds-weigh-and-compressed-sounds)). Music from a
  file with sound effects costs 3.9 ms a frame for the whole example *(console)*. No
  counter per sound.
- **Used in:** the console's VAG format "applies data compression of about 3.5:1", with
  two MB of sound memory ([Mix, 2001](https://www.mixonline.com/sfp/sound-playstation2-369087));
  how many games used it is not said.

**How it works.** The chip's format (ADPCM) is 4 bits a sample instead of 16: about 3.5
to 1. The chip decodes it and plays it on its own voices; the CPU does no mixing.
260 KB of sounds become 74 KB; a minute of speech 0.8 MB instead of 2.9 MB
*(calculation, from the roadmap)*.

**Costs.** Today's mixer runs on the CPU and sounds the same on every platform. ADPCM
means either moving the mixing to the chip's voices (a second path, on the console only,
without the mixer's fades, groups and level meter) or decoding in the software mixer
(the same everywhere, more work per sample).
