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
- **Coming from Godot or Unity, and asking "where does my code go"?** Read
  [How a game runs](lifecycle/README.md): startup, every frame, states, pausing, and
  where the engine's own work falls, with one example that writes the order down.
  Then [ECS and state machines](ecs-and-state-machines.md): how to cut a game into
  components, systems and states, with a bot built in five steps.
- **Want to know how it works inside?** Read [How Bevy runs on a PS2](bevy-on-ps2.md),
  then [Architecture](ARCHITECTURE.md).
- **Just want to look?** Every example runs in a web page in
  [the examples' gallery](gallery.md), with its code beside it;
  [Every example](examples.md) lists them with a picture each.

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
| [Every example](examples.md) | An index of every example: what it shows, a picture, how to run it, its controls, how many checks it has and whether it has run on a console |
| [The examples' gallery](gallery.md) | Every example running in a web page, with its code, its files and its models; how to build the gallery yourself |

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
| [Three platforms](PLATFORMS.md) | What is the same on PS2, PC and web, what is not, and the memory limits each one keeps |
| [Performance](performance.md) | How much time a frame has, how to measure it, and what is cheap or dear on this console |
| [Vector maths on VU0](vu0.md) | The console's vector unit 0 doing Bevy's matrix and vector maths, why the same sum can come out different on two processors, and using it in a game |

## How a game runs

| Page | What is in it |
|---|---|
| [How a game runs](lifecycle/README.md) | When a game's code runs: the pages of this chapter, the one idea to keep (no code per object), the words |
| [One frame, from start to end](lifecycle/overview.md) | The whole order as a diagram and a table, the log of a real frame, and Godot's `_ready`, `_process`, signals, groups and autoloads with what to write here instead |
| [Startup systems](lifecycle/startup.md) | Setting up once: `Startup`, order with `.chain()`, loading, and what is not there yet (the controller, a level, time; the first state's `OnEnter` runs earlier still) |
| [Update systems](lifecycle/update.md) | The code of every frame: queries, resources, `Time`; saying which system runs first with `.chain()`, `.before`, `.after` and sets; what order is not promised |
| [States](lifecycle/states.md) | Title, game, game over: `OnEnter`, `OnExit`, `OnTransition`, `in_state`, `NextState`, exactly when a change happens, cleaning up with `DespawnOnExit` |
| [Sub-states and pausing](lifecycle/pause.md) | A pause that does not end the game: a sub-state, what stops and what goes on, the game's clock, computed states |
| [Setup and teardown of one object](lifecycle/objects.md) | `_ready` and `_exit_tree` for one object: `on_add` and `on_remove` hooks, `Added<T>`, `RemovedComponents<T>`, observers, and where kinds will fit |
| [Messages and observers](lifecycle/messages.md) | One system telling another: same frame or next frame, how long a message lives, the engine's messages, observers that run at once |
| [Commands, and when changes apply](lifecycle/commands.md) | Why a query does not find what was just spawned, and when it will |
| [The engine's place in the frame](lifecycle/engine.md) | When the controller is read, things move, overlaps are found and the picture is drawn; where a game's system goes for each need |
| [Time and the fixed frame](lifecycle/fixed-frame.md) | 50 or 60 frames a second, `delta`, the three clocks, a slow frame, `FixedUpdate`, a timer of the game's own |
| [Levels in the cycle](lifecycle/levels.md) | When a level is there, frame by frame, and where the code goes that runs once when it starts |
| [Recipes](lifecycle/recipes.md) | Menu → game → pause → game over; once when a level starts; every N seconds; only while something exists; in the next frame |

## Making a game

| Page | What is in it |
|---|---|
| [ECS and state machines](ecs-and-state-machines.md) | For someone coming from Godot or from one big update function: components as data, markers, systems over queries; a state of one object (an enum component) and of the whole game (a Bevy state), who changes it and when it takes effect; movement and animation from state, messages, timers; a bot built in five steps with the code of each; examples of this repository before and after, with what each change cost; common mistakes |
| [Assets and file names](assets.md) | Where a game's pictures, models and sounds go, what the build makes of them, and how the game finds them |
| [From Blender to the PS2](BLENDER.md) | Making levels, props and characters in Blender: folders, names, exporting, animations, bones, size limits, common mistakes. For choosing in Blender what each object *is* and setting its parameters there, see [Blender as the editor](#blender-as-the-editor) below |
| [Automatic levels of detail](lod.md) | Giving the converter a high-detail model: the top version cut to the console's budget and any number of coarser versions with smaller textures, all by settings; how to choose the numbers for the PS2 and what they cost |
| [Draw distance](draw-distance.md) | Drawing only what is near the camera while the rest of the world goes on living: a distance for the game and for single things, large level meshes cut into pieces by the converter, fog to hide the edge, what it saves |
| [Occluders](occluders.md) | Not drawing what stands behind a building: which things to mark as solid, in code and in Blender, how the engine decides, when it pays and when it does not, the mistake of marking something with a hole, what it saves |
| [Input](input.md) | Reading the controller; which keys stand in for its buttons on a PC and in a browser; a second controller, an action map, input as a component on each character (`ActionState`), rumble, recorded input |
| [Time, tweens and random numbers](time.md) | A frame's time at 50 and 60 Hz, timers, delays, smooth movement along curves, random numbers that repeat |
| [Cameras](camera.md) | A camera that follows the player and stays out of walls, a fixed one, one on a rail, first person, a shake, glides between cameras; anything that trails after something on a spring; a 2D camera with a dead zone |
| [Collision and movement](collision.md) | Walls and floors from Blender, rays, colliders, trigger zones, a character that walks and jumps (by a call, or by itself from a `MoveIntent` component), and what it all costs |
| [Hits: hit areas, damage and projectiles](hits.md) | A blade whose hit area is on only during the cut, balls that fly, shots that arrive at once, and the messages that say who was hit: all by components. Also [reactions](hits.md#14-reactions-sounds-sparks-and-clean-up-by-component): the sound, the sparks and the blink of a hit, footsteps from animation events, and things that remove themselves |
| [Blasts: damage over an area](blast.md) | A bomb, a burning sword, a rocket, a barrel that goes up, a patch of fire: one component that hits everything round a point, less the further away; what sets one off; kinds of damage; what each parameter changes, with the example to try it in |
| [Rules are yours: health, damage and death](rules.md) | What a hit *means* is your game's: health, a moment of safety, shells and weaknesses, sides, what a death does, healing, coming back. A small game built step by step with the library of rules beside the engine, and how to write your own instead |
| [The rules library: every component and message](rules-reference.md) | The components, messages, plugins and Blender properties of that library, for looking up |
| [Seeing and sensing](sight.md) | Guards that see: line of sight as a component, with a range, a cone, walls in the way and a memory; a state machine built on its messages; the ground under a crate or a shadow |
| [Ropes, chains and cables](rope.md) | A rope as one component: hanging, pinned at both ends, tied to something that moves, lying on the level; what each parameter changes, with the example to try it in |
| [Levels and loading](levels.md) | Several levels one after another, a loading screen, spawn points and markers from Blender, cleaning up between levels; doors between levels by components (`LevelExit`, `Traveller`, `PlaceAtSpawn`) and messages for the game's state machine |
| [Large worlds](tiles.md) | A world in tiles loaded and given back around the player, objects spawned near and prop files loaded further out, props in versions by distance, memory in fixed slots |
| [The three distances](distances.md) | Load radius, spawn radius and draw distance together, on one worked example (a small city): each kind of thing with its own distances set in Blender, on one copy or in code; buildings in levels of detail; the ground in pieces; fog; what is skipped behind the camera; starting values; what was measured |
| [The city example, a tour](city.md) | Running `examples/city`, what to try in it, its files in reading order, what each of its checks proves |
| [Light, shadows and sky](lighting.md) | Light baked in Blender, coloured light for what moves, simple shadows under characters, a sky |
| [More for models](models.md) | Flat sprites that face the camera, less detail far away, blending animations, attaching things to bones, many copies |
| [Effects](effects.md) | Glows, fire, shade, particles, fog, water and other moving textures |
| [2D games](2d.md) | Sprite sheets and animation, tile maps, a body that walks, jumps and climbs on them (`TileBody`, `Move2d`), a scrolling camera, text on screen, fonts from a picture |
| [Menus, HUDs and screens](ui.md) | Menus for the d-pad, panels, health bars, the TV's safe area, fades, pausing, a text box that types |
| [Sound and music](audio.md) | Sound effects made in code or from WAV files, music, volume controls, fades, sounds placed in the world |
| [Saves](saves.md) | Saving to the memory card, a PC folder or the browser; save slots, settings, errors, an autosave |
| [Display options](display.md) | PAL or NTSC TVs, a clock that ticks once per TV frame, a wide 16:9 picture |
| [Debugging a running game](debugging.md) | Lines and labels drawn over the picture, the frame-time overlay, a free camera, pause and slow motion |
| [The physics trial](physics-trial.md) | One small game on three physics engines, and what each costs on a real console |

## Blender as the editor

Blender in the place of Godot's editor: the object tree is the scene tree, a `PROP_`
collection is a saved scene, custom properties are exported variables, and a **kind**
(one Rust type) is the script. A Blender add-on shows it all in one panel. One short
page a topic; every page quotes `examples/workflow`.

| Page | What is in it |
|---|---|
| [From Godot to Blender + bevy-ps2](workflow/README.md) | The overview: each Godot idea and what it is here; which way the truth flows between Rust and Blender |
| [Kinds](workflow/kinds.md) | What an object is, as a Rust type in a file of its own: `setup` once for each object, systems over all of them |
| [When code runs](workflow/systems.md) | Startup, every frame, on entering and leaving a state, when a level is ready: where `_ready` and `_process` went |
| [Fields and their types](workflow/fields.md) | A kind's parameters; every type with Godot's `@export` beside it; ranges, units, groups, tooltips |
| [Number fields](workflow/field-number.md) | Numbers and whole numbers, ranges, steps, units |
| [Switch fields](workflow/field-switch.md) | On or off, and properties that count by being there |
| [Text fields](workflow/field-text.md) | Text on one line or several |
| [Choice fields](workflow/field-choice.md) | One of a fixed set of names |
| [Flags fields](workflow/field-flags.md) | Several of a fixed set of names, as bits |
| [Colour fields](workflow/field-color.md) | A colour, with or without see-through; a game-wide colour |
| [Vector fields](workflow/field-vector.md) | Two or three numbers, and which way is up |
| [Angle fields](workflow/field-angle.md) | Degrees on screen, radians in the game |
| [A reference to another object](workflow/field-object.md) | A field that names another object and arrives as its `Entity` |
| [A reference to an asset](workflow/field-asset.md) | A prop, level, picture, sound, animation, spawn point or kind by name, with a picker that fits |
| [Lists](workflow/field-list.md) | Several values in one field |
| [Copies and what they may change](workflow/overrides.md) | A prop's root holds the defaults; a copy sets its own; where a value comes from |
| [Properties that name other things](workflow/scene-rules.md) | `property_in_scene`: a component that names another object or a sound file, on any object; the engine's own (`LookFor`, `Follow`, `Hurtbox`, the sounds and bursts on a hit) |
| [The order things happen in](workflow/order.md) | Entities, property rules, copies, references, kinds, `Ready`, `LevelLoaded` |
| [Spawners and bots](workflow/spawners.md) | A bot is a kind with a `MoveIntent`; `Spawner` makes them over time; keeping the dead dead |
| [The list file](workflow/list-file.md) | `assets/properties.json`: written from the Rust code by every build, read by the tools |
| [Checks](workflow/validation.md) | What the converter and the panel catch: typing mistakes, wrong types, ranges, unknown kinds |
| [Installing the add-on](workflow/addon-install.md) | The zip, where the panel is, how it finds the game and follows the code by itself |
| [The panel](workflow/addon-panel.md) | Every part of the Object panel and every button |
| [Roles: what a name makes of a collection](workflow/addon-roles.md) | Levels, collision, props, characters, coarser versions, and the buttons that rename |
| [Placing copies of a prop](workflow/addon-copies.md) | Collection instances: what Blender exports for one, and what the add-on and the converter do |
| [Levels of detail from the panel](workflow/addon-lod.md) | The converter's settings as rows, where each value comes from, a preview |
| [Hints in the 3D view](workflow/addon-hints.md) | Distances as rings, references as lines, kinds as labels |
| [The Scene / Game tab](workflow/addon-game.md) | Which game, the export button, Check scene, Fix renamed |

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
| [Memory and loading](optimise/memory-and-loading.md) | The memory budgets, unloading to a mark, loading without freezing, tiles, streaming a world, pools, sound |
| [Program size](optimise/program-size.md) | Keeping a program under 4 MiB: the map by crate, unused code, chaining and overlays |
| [The status table](optimise/status.md) | Every technique of the catalog, whether the engine has it, the evidence, and the six pieces of Phase 1 |
| [Glossary](glossary.md) | The words of this book for the hardware, drawing, collision, animation and memory, one line each |

## Testing and shipping

| Page | What is in it |
|---|---|
| [Testing a game](testing.md) | How a game checks itself, and how to run those checks on a PC, in a browser and on a console |
| [A game in its own repository](own-repository.md) | Keeping your game in a folder of its own, outside the engine's, and upgrading the engine under it |
| [Build settings for the console](build-settings.md) | Making the console program smaller with the compiler: five settings, what each costs on a console, building and testing a game in all of them |
| [Disc images and OPL](disc-images.md) | Making a disc image of a game and starting it on a console with a loader |
| [Troubleshooting](troubleshooting.md) | Crash screens, build errors, and what the tools' messages mean |

## Reference and project

| Page | What is in it |
|---|---|
| [Settings and environment variables](settings.md) | Every switch in one place: the options of `./x`, the keys of a game's `Cargo.toml`, environment variables, options in a web page's address, cargo features, the tools' options |
| [Reference](reference.md) | Every type of the engine's plugin: what it is for, what its fields mean, a short example each |
| [Roadmap](ROADMAP.md) | What is done, what comes next, and the known limits |
| [Changelog](../CHANGELOG.md) | What changed in each version, with the measurements taken on a console |
| [Third-party licences](../THIRD_PARTY.md) | What a built game contains besides your code, and what to ship with it |
| [Contributing](../CONTRIBUTING.md) | How to help: the rules, the commit style, the tests, how a version is released |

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
