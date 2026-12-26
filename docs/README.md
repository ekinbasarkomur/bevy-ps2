# The bevy-ps2 book

bevy-ps2 lets you write a game in the Rust programming language with the Bevy game
engine, and run it on a real Sony PlayStation 2. The same game also runs on a PC and in
a web browser, under the console's limits, so most of the work needs no console at all.
This book explains the console, the tools and every feature of the engine, from the
first run to a disc image, assuming you know none of them.

![Pebble Rally, a small racing game made with bevy-ps2, on a PS2](images/rally.jpg) ![A village level exported from Blender, on a PS2](images/scene-ps2.jpg)

## Where to start

- **New to the PlayStation 2?** Read [The PlayStation 2, explained](ps2-explained.md):
  its processors, its memory and why a game for it must be small.
- **New to Rust and Bevy?** Read [Rust in brief](rust-in-brief.md), then
  [Bevy in brief](bevy-in-brief.md): just enough to read and change the examples.
- **Want to make a game?** Start with [Getting started](getting-started.md), then build
  [Your first game](first-game.md).
- **Want to know how it works inside?** Read [How Bevy runs on a PS2](bevy-on-ps2.md),
  then [Architecture](ARCHITECTURE.md).
- **Just want to look?** Every example runs in a web page in
  [the examples' gallery](gallery.md), with its code beside it;
  [Examples](examples/README.md) lists them all, each with the chapter that walks
  through its code.
- **Looking for one thing?** [All features](features.md) and
  [All properties](properties.md) are tables that lead to the section of the chapter
  where each is explained.

Every chapter is about one topic and is written in the same order: what the thing is,
the smallest code that does it (quoted from an example that is compiled and tested),
the Blender side, each Blender property of the topic, the examples that show it with a
tour of their code, what happens when you change something, common mistakes, and what
it costs on the console.

## Start here

| Page | What is in it |
|---|---|
| [Overview](README.md) | What bevy-ps2 is, where to begin, and every page of this book |
| [The PlayStation 2, explained](ps2-explained.md) | The console from the inside in plain words: its processors, its memory, its graphics chip, and why a game for it must be small |
| [Rust in brief](rust-in-brief.md) | Just enough of the Rust language to read and change the examples |
| [Bevy in brief](bevy-in-brief.md) | How a Bevy game is made of entities, components and systems, with small examples |
| [Getting started](getting-started.md) | What to install, then your first run on a PC, in a browser and on a console |
| [Your first game](first-game.md) | A small game made step by step from `./x new`, with checks that it works |
| [A whole small game](showcase.md) | A finished game of two levels, and which part of the engine each of its pieces uses |
| [The examples' gallery](gallery.md) | Every example running in a web page, with its code, its files and its models; how to build the gallery yourself |

## 2D

| Page | What is in it |
|---|---|
| [2D games](2d.md) | Sprite sheets and animation, tile maps, a scrolling camera, text on screen, fonts from a picture |
| [Menus, HUDs and screens](ui.md) | Menus for the d-pad, panels, health bars, the TV's safe area, fades, pausing, a text box that types |

## 3D basics

| Page | What is in it |
|---|---|
| [Models, materials and copies](models.md) | 3D meshes and materials, flat sprites that face the camera, many copies of one mesh, hiding things |
| [Cameras](camera.md) | A camera that follows the player and stays out of walls, a fixed one, one on a rail, first person, a shake, glides between cameras |
| [Light, shadows and sky](lighting.md) | Light baked in Blender, coloured light for what moves, simple shadows under characters, a sky |
| [Fog, glows and moving textures](effects.md) | Fog by distance, additive and subtractive blending, water and other textures that slide; the Blender properties for each |
| [Particles](particles.md) | Sparks, smoke, dust and embers: emitters, what each setting does, and the two examples |

## Blender and worlds

| Page | What is in it |
|---|---|
| [From Blender to the PS2](BLENDER.md) | Making levels, props and characters in Blender: collections and their names, exporting, materials, size limits, common mistakes |
| [Properties in Blender, components in the game](blender-properties.md) | A custom property typed in Blender becomes a value a system reads or a component on the entity; the built-in ones and your own |
| [Assets and file names](assets.md) | Where a game's pictures, models and sounds go, what the build makes of them, and how the game finds them |
| [Levels and loading](levels.md) | Several levels one after another, a loading screen, spawn points and markers from Blender, cleaning up between levels |
| [Collision](collision.md) | Walls and floors from Blender, rays, sweeps, colliders and layers, trigger zones |

## Characters

| Page | What is in it |
|---|---|
| [A character that walks and jumps](characters.md) | The character controller: a capsule on the level's collision, steps, slopes, jumps; moved by a call or by an intent component |
| [Ledges, grabbing and climbing](climbing.md) | Grab points found on the level's edges, vaulting, climbing with the body on a spring; `NoGrab` and `Ledge` from Blender |
| [Animation](animation.md) | Animations and bones from Blender, mixing and cross-fading, events at a frame, layers, things attached to a bone |
| [Feet on the ground, hands on points](ik.md) | Two-bone inverse kinematics: legs that stand on uneven ground, hands that reach a point |
| [Shots, swings and aiming](aim.md) | What a shot or a swing hits, aim assist, and marking in Blender what can be aimed at |
| [Input](input.md) | Reading the controller; which keys stand in for its buttons on a PC and in a browser; a second controller, rumble, recorded input |

## Sound, saves and time

| Page | What is in it |
|---|---|
| [Sound and music](audio.md) | Sound effects made in code or from WAV files, music, volume controls, fades, sounds placed in the world |
| [Saves](saves.md) | Saving to the memory card, a PC folder or the browser; save slots, settings, errors, an autosave |
| [Time, tweens and random numbers](time.md) | A frame's time at 50 and 60 Hz, timers, delays, smooth movement along curves, random numbers that repeat |
| [Display options](display.md) | PAL or NTSC TVs, a clock that ticks once per TV frame, a wide 16:9 picture |

## Debugging and testing

| Page | What is in it |
|---|---|
| [Debugging a running game](debugging.md) | Lines and labels drawn over the picture, the frame-time overlay, a free camera, pause and slow motion |
| [Testing a game](testing.md) | How a game checks itself, and how to run those checks on a PC, in a browser and on a console |
| [Troubleshooting](troubleshooting.md) | Crash screens, build errors, and what the tools' messages mean |

## Optimising for the console

| Page | What is in it |
|---|---|
| [Optimising for the console](optimise/README.md) | A catalog of ways to make a game faster or smaller on a PS2: how to use it, the frame counters, from a symptom to the technique that treats it, what cannot be done on this hardware |
| [The main CPU and its memory](optimise/cpu-and-memory.md) | How to measure (counters, meters on the TV, timing a function, recorded input), then the caches, the hot path, data in arrays, the scratchpad, floats, the fixed step, spreading work over frames, Bevy's own cost |
| [Collision and queries](optimise/collision.md) | The level's grid and other structures, sweeps, the character controller, the camera, collider pairs, layers and triggers, several floors |
| [Physics](optimise/physics.md) | Why our own engine, the solver, sleeping, contacts, sweeps against tunnelling, springs, ragdolls of points and sticks, a car on rays |
| [Animation and characters](optimise/animation.md) | Skinning, characters of rigid parts, two-bone inverse kinematics, blending, far characters updated less |
| [Vector unit 1: geometry](optimise/vu1.md) | The work done for every triangle: batches, culling, clipping, double buffering, strips, copies, levels of detail, impostors, grass, particles |
| [Vector unit 0: the CPU's helper](optimise/vu0.md) | Macro mode, which the engine uses, and micro mode, which it does not yet |
| [The graphics chip](optimise/gs.md) | Video memory, palettes, filling, blend modes, fog, shadows, decals, baked light, sky, noise, bloom, water, 2D, split screen |
| [Distances: load, spawn, draw](distances.md) | The three distances round the player that decide what a far thing costs: in memory or not, in the world or not, drawn or not; which to use when |
| [Automatic levels of detail](lod.md) | Giving the converter a high-detail model: the top version cut to the console's budget and any number of coarser versions with smaller textures, all by settings; how to choose the numbers for the PS2 and what they cost |
| [Memory and loading](optimise/memory-and-loading.md) | The memory budgets, unloading to a mark, loading without freezing, tiles, streaming a world, pools, sound |
| [Program size](optimise/program-size.md) | Keeping a program under 4 MiB: the map by crate, unused code, chaining and overlays |
| [The status table](optimise/status.md) | Every technique of the catalog, whether the engine has it, the evidence, and the six pieces of Phase 1 |
| [Performance](performance.md) | How much time a frame has, how to measure it, and what is cheap or dear on this console |
| [Vector maths on VU0](vu0.md) | The console's vector unit 0 doing Bevy's matrix and vector maths, why the same sum can come out different on two processors, and using it in a game |
| [The measuring examples](measuring.md) | The small programs that measure one thing on the console: triangles, the vector unit's program, the ECS, video memory, texture sampling |
| [The physics trial](physics-trial.md) | One small game on three physics engines, and what each costs on a real console |

## How Bevy runs on a PS2

| Page | What is in it |
|---|---|
| [How Bevy runs on a PS2](bevy-on-ps2.md) | What had to change to fit Bevy on a console from the year 2000: what was tried, what was measured, what was kept |
| [1. Rust on the R5900](inside/rust-on-the-r5900.md) | Making Rust build for the console's processor: no operating system, a memory heap of our own, linking with the PS2's C libraries, floats that are not quite standard |
| [2. Bevy on the console](inside/bevy-on-the-console.md) | Which parts of Bevy run on the PS2, what had to be filled in under them, and how the game loop keeps time with the TV |
| [3. Drawing without a graphics API](inside/drawing.md) | How a picture is made: lists of commands for the graphics chip, sent by DMA, with the vector unit doing the 3D maths |
| [4. One game, three platforms](inside/three-platforms.md) | How the PC and the browser keep the console's limits and imitate its graphics chip, so that a test gives the same answer on all three |
| [5. Program size](inside/program-size.md) | Why a game's program must stay small on this console, what was changed to make it smaller, and what is still being measured |
| [Architecture](ARCHITECTURE.md) | The layers of the engine, how a PS2 build is made, the vector unit, assets and video memory |

## Platforms and building

| Page | What is in it |
|---|---|
| [Three platforms](PLATFORMS.md) | What is the same on PS2, PC and web, what is not, and the memory limits each one keeps |
| [A game in its own repository](own-repository.md) | Keeping your game in a folder of its own, outside the engine's, and upgrading the engine under it |
| [Build settings for the console](build-settings.md) | Making the console program smaller with the compiler: five settings, what each costs on a console, building and testing a game in all of them |
| [Disc images and OPL](disc-images.md) | Making a disc image of a game and starting it on a console with a loader |

## Reference and project

| Page | What is in it |
|---|---|
| [Settings and environment variables](settings.md) | Every switch in one place: the options of `./x`, the keys of a game's `Cargo.toml`, environment variables, options in a web page's address, cargo features, the tools' options |
| [Reference](reference.md) | Every type of the engine's plugin: what it is for, what its fields mean, a short example each |
| [Glossary](glossary.md) | The words of this book for the hardware, drawing, collision, animation and memory, one line each |
| [Roadmap](ROADMAP.md) | What is done, what comes next, and the known limits |
| [Changelog](../CHANGELOG.md) | What changed in each version, with the measurements taken on a console |
| [Third-party licences](../THIRD_PARTY.md) | What a built game contains besides your code, and what to ship with it |
| [Contributing](../CONTRIBUTING.md) | How to help: the rules, the commit style, the tests, how a version is released |

## Look something up

| Page | What is in it |
|---|---|
| [Examples](examples/README.md) | Every example program in one table: its picture, what it shows, how to run it, and the chapter that walks through its code; the small games have a page each |
| [All features](features.md) | Every feature of the engine in one table, each with the chapter and section that explains it |
| [All properties](properties.md) | Every Blender custom property and every name Blender must use, in one table, each with the section that explains it |

The last three are tables for looking one thing up: every example, every feature and
every Blender property, each with a link to the section of the chapter that explains it.

The API documentation of the crates is generated by `cargo doc` (see
[Getting started](getting-started.md#the-api-documentation)).

## Conventions in this book

- Commands are run in the repository's folder. `./x` is the one build command
  (`./x <ps2|pc|web> <game> [--release] [--test | --run | --iso] [--report]`, and for the
  console `--opt=<setting>`, see [Build settings](build-settings.md)).
- A *game* is a folder in `games/` (yours) or `examples/` (the engine's); the two work
  the same way. A game can also live [outside the repository](own-repository.md): give
  `./x` its path instead of its name.
- "The console" is a real PlayStation 2. Numbers given as measured were measured on one
  (an SCPH-70004, a PAL slim model) and come from the [changelog](../CHANGELOG.md) or the
  [roadmap](ROADMAP.md). Anything that has not been tried on a console says so.
