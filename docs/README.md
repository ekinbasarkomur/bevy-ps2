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
| [Your first two programs](first-programs.md) | Guided tours of `hello` (the smallest program) and `quads` (the first picture): the code in reading order, what the checks prove, changes to try |
| [Your first game](first-game.md) | A small game made step by step from `./x new`, with checks that it works |
| [A whole small game](showcase.md) | A finished game of two levels, and which part of the engine each of its pieces uses |
| [The examples' gallery](gallery.md) | Every example running in a web page, with its code, its files and its models; how to build the gallery yourself |

## How a game runs

| Page | What is in it |
|---|---|
| [How a game runs](lifecycle/README.md) | When your code runs, one moment at a time, in the frame and in the game; the words this chapter uses |
| [One frame, from start to end](lifecycle/overview.md) | The whole order on one page |
| [Startup systems](lifecycle/startup.md) | What runs once, before anything else |
| [Update systems](lifecycle/update.md) | What runs every frame, in which order, and only when |
| [Time and the fixed frame](lifecycle/fixed-frame.md) | 50 and 60 frames a second, the same speed on both, work every few frames |
| [States](lifecycle/states.md) | Title, playing, game over: entering, leaving, and cleaning up |
| [Sub-states and pausing](lifecycle/pause.md) | A pause that stops the game and keeps the menu |
| [Levels in the cycle](lifecycle/levels.md) | What a system sees while a level arrives, and code that runs once when it starts |
| [Setup and teardown of one object](lifecycle/objects.md) | Code for one thing as it appears and as it goes |
| [Messages and observers](lifecycle/messages.md) | How one system tells another that something happened |
| [Commands, and when changes apply](lifecycle/commands.md) | Why a query does not find what was spawned a line ago |
| [The engine's place in the frame](lifecycle/engine.md) | The engine's jobs in order, and `Ps2Systems` to put a system before or after them |
| [Recipes](lifecycle/recipes.md) | Menu to game to pause to game over, and other short answers with code |
| [The `lifecycle` example](lifecycle/example.md) | The program every page of the chapter quotes |
| [ECS and state machines](ecs-and-state-machines.md) | How to cut a game into components, systems and states, and where a character's state belongs |
| [A bot in five steps](ecs/the-bot.md) | A state machine built up a step at a time; the `bot` example |
| [Before and after](ecs/before-and-after.md) | Four examples before and after they were moved to components, and common mistakes |

## 2D

| Page | What is in it |
|---|---|
| [2D games](2d.md) | The rules of 2D in one place, rectangles and sprites: the first things a 2D game draws |
| [Pictures](2d/pictures.md) | Picture files and their colours, `.full.png`, and tours of the `pictures`, `fullcolour` and `sprites` examples |
| [Text and fonts](2d/text.md) | Text on screen: measuring, lining up, wrapping, a shadow; a font of your own from a picture |
| [Sheets, tile maps, scrolling](2d/sheets-and-tiles.md) | Animation from a sprite sheet, a level made of tiles, a camera that follows over a wide world, parallax |
| [A platform hero](2d/bodies.md) | `TileBody`: walls, ladders and one-way platforms of a tile map, by components; the `platformer` example |
| [Menus, HUDs and screens](ui.md) | Menus for the d-pad, panels, health bars, the TV's safe area, fades, pausing, a text box that types |
| [Panels, bars and the TV's safe area](ui/hud.md) | A framed panel, a health bar, an icon; things pinned to a corner or an edge inside the part of the picture every television shows |
| [Fades, pause and a text box](ui/screens.md) | A fade between screens, a pause that freezes play but not the menu, a box whose text types itself; the `screens` example |

## 3D basics

| Page | What is in it |
|---|---|
| [Models, materials and copies](models.md) | The first 3D picture: a mesh, a camera and a light; shapes made in code; the `cubes` example |
| [Materials](models/materials.md) | Colour, texture, lit or unlit, smooth or flat, see-through; the `models` example |
| [Billboards, copies and hiding](models/billboards-and-copies.md) | Flat pictures that face the camera, many copies of one mesh as one entity, hiding an entity and all under it; the `extras` example |
| [Cameras](camera.md) | A camera that follows the player, turns with the right stick and stays out of walls; when cameras move in the frame and what they cost |
| [More cameras](camera/more-cameras.md) | A fixed camera, one on a rail, first person, a shake, several cameras and glides between them, world to screen; the `cameras` example |
| [Light, shadows and sky](lighting.md) | Light baked in Blender, coloured light for what moves, point lights; what is not built yet |
| [Blob shadows and a sky](lighting/shadows-and-sky.md) | A soft shadow under what moves, that follows the ground; a sky of three colours or a picture |
| [The two examples](lighting/examples.md) | `dusk` and `lantern`: the code in reading order, what the checks prove, changes to try |
| [Fog, glows and moving textures](effects.md) | Fog by distance, additive and subtractive blending, water and other textures that slide; the Blender properties for each |
| [Fog by distance](effects/fog.md) | The `Fog` resource, making the horizon join, `NoFog` on what must stay clear; the `mist` and `fog` examples |
| [Textures that move](effects/moving-textures.md) | `UvScroll` for water and waterfalls, which way a texture moves, `ScrollU` and `ScrollV` from Blender |
| [Blend modes: glow and shade](effects/blend-modes.md) | `Blend::Add` and `Blend::Subtract` on rectangles, sprites and meshes, the formula, `Blend` from Blender; the `mixes` example |
| [Particles](particles.md) | Sparks, smoke, dust and embers: emitters, what each setting does, and the two examples |
| [The two examples](particles/examples.md) | `embers` and `sparks`: the code in reading order, what the checks prove, changes to try |

## Blender and worlds

| Page | What is in it |
|---|---|
| [From Blender to the PS2](BLENDER.md) | Making levels, props and characters in Blender: collections and their names, exporting, materials, size limits, common mistakes |
| [Blender scenes in the game](blender/in-the-game.md) | Loading and spawning what the converter wrote (`Scenes`), and every property and name in one table of links |
| [Collection names and marker names](blender/names.md) | `LVL_`, `COL_`, `PROP_`, `CH_`, `DEV_` collections and marker names such as `Coin.001`: what each becomes |
| [Properties in Blender, components in the game](blender-properties.md) | A custom property typed in Blender becomes a value a system reads or a component on the entity; the built-in ones and your own |
| [A playground set up in Blender alone](blender/playground.md) | The Blender side, step by step: which button, what to type; hits, a character with its camera, places that hurt and heal, all by properties; the `playground` example |
| [Assets and file names](assets.md) | Where a game's pictures, models and sounds go, what the build makes of them, and how the game finds them |
| [Files on the development machine, and files kept between runs](assets/files.md) | Reading and writing files directly (`host:`, the memory card, the disc); the `files` and `launches` examples |
| [Levels and loading](levels.md) | Several levels one after another, a loading screen, spawn points and markers from Blender, cleaning up between levels |
| [Spawn points, markers and templates](levels/placing.md) | Where the character starts and where copies of a prop go, marked with empties in Blender; the `SpawnPoint` and `PropSpawn` properties |
| [Doors and level flow](levels/flow.md) | `LevelExit` doors, who walks through them, a message at each step; the `doors` example |
| [A tour of the `levels` example](levels/example.md) | A tour of the example that walks between two levels behind a loading screen, and what its checks prove |
| [Collision](collision.md) | Walls and floors from Blender, rays, sweeps, colliders and layers, trigger zones |
| [Sweeps, the nearest surface and overlaps](collision/sweeps.md) | Questions for shapes that move: where a ball or a capsule stops, the nearest surface, whether a shape overlaps the level; the `sweeps` example |
| [Colliders, layers and trigger zones](collision/colliders-and-triggers.md) | Things that meet each other, who meets whom, zones drawn in Blender; the `Trigger`, `Layers` and `Mask` properties; the `bumps` example |
| [What collision costs, and its limits](collision/costs.md) | The grid and its limits, what each question costs, choosing the cell size, what colliders cost |
| [Ragdolls, chains and nets](collision/ragdolls.md) | Points held together by sticks that fall over the collision; the `ragdoll` example |
| [Ropes and chains](rope.md) | A rope made by one component or one Blender property; the `rope` example |

## Large worlds and distances

| Page | What is in it |
|---|---|
| [The three distances](distances.md) | Load, spawn and draw: what a far thing costs, which distance to use when, and values to start from |
| [The `city` example](city.md) | A small city with all of them at work: how to run it, and its code |
| [Large worlds: tiles](tiles.md) | A world laid out as a grid of levels, loaded round the player in fixed memory |
| [Two radii, and versions by distance](tiles/radii.md) | Loaded, then spawned; a prop as several files |
| [The examples `fields` and `streaming`](tiles/examples.md) | The code in reading order, what the checks prove, changes to try |
| [Draw distance](draw-distance.md) | What is farther than a distance is not drawn, and goes on moving; the `draw-distance` example |
| [Occluders](occluders.md) | What stands wholly behind a marked box is not drawn; the `occluders` example |
| [Levels of detail](lod.md) | Less detail far away: the settings at a glance, `Lod` and versions made by hand in Blender (`_LOD1` names, `LodDistance`) |
| [Automatic levels of detail](lod/automatic.md) | A high-detail model cut by the converter to the console's budget, with coarser versions and smaller textures; every setting, in `lod.toml` or as a Blender property |
| [The three examples](lod/examples.md) | `auto-lod`, `lod-props` and `lod`: the code in reading order, what the checks prove, changes to try |

## Characters

| Page | What is in it |
|---|---|
| [A character that walks and jumps](characters.md) | The character controller: a capsule on the level's collision, steps, slopes, jumps; moved by a call or by an intent component |
| [Characters moved by intent](characters/intent.md) | The game says what a character wants (a direction, a jump, a crouch) and the engine walks it: `MoveIntent`, moving relative to the camera, facing the way it goes; the `motor` example |
| [Moves that are not a walk](characters/moves.md) | A dash, a slide, a push, speed that builds up: `MoveOverride`, `MovePush`, `Momentum`; the `moves` example |
| [A character made in Blender](characters/from-blender.md) | `Character`, `MoveIntent`, `Momentum` and the other properties that make a character without code |
| [Ledges, grabbing and climbing](climbing.md) | Grab points found on the level's edges, vaulting, climbing with the body on a spring; `NoGrab` and `Ledge` from Blender |
| [Climbing](climbing/climb.md) | Hanging from a ledge and moving along it hand over hand, with the body on a spring; the `climb` example |
| [Animation](animation.md) | Animations and bones from Blender, mixing and cross-fading, events at a frame, layers, things attached to a bone |
| [Bones, skins and the `puppet` example](animation/bones.md) | A skeleton made in Blender and the skin that follows it, bone names the game can ask for, and a skinned fish that plays its animations |
| [Mixing animations, events and things held in a hand](animation/mixing-and-events.md) | Cross-fades between animations, the frame a foot lands (the `Event` property), a thing attached to a bone |
| [Animation layers](animation/layers.md) | Another animation on part of the body: a wave over a walk, a breath over everything; the `layers` example |
| [Animation from a state machine](animation/states.md) | A table from states to animations or sprite frames, and clips whose time the game sets; the `states` example |
| [Feet on the ground, hands on points](ik.md) | Two-bone inverse kinematics: legs that stand on uneven ground, hands that reach a point |
| [Shots, swings and aiming](aim.md) | What a shot or a swing hits, aim assist, and marking in Blender what can be aimed at |
| [Aim assist](aim/assist.md) | The camera or the shot is pulled gently towards a target near where the player aims; the `aim` example |
| [Aim assist by property](aim/targets-by-property.md) | Targets marked in Blender with `AimTarget` and `AimHeight`, with a priority; the `aim-targets` example |
| [Input](input.md) | Reading the controller: buttons, sticks, dead zones, pressure; the keys and mouse that stand in for it on a PC and in a browser; the `gamepad` example |
| [Two players, actions, rumble, recordings](input/more.md) | A second controller, an action map the player can rebind, rumble, recorded input and games that play by themselves; the `players` example |

## Hits, blasts and sight

| Page | What is in it |
|---|---|
| [Hits: hit areas, damage and projectiles](hits.md) | Who can be hit, the parts of a body, and the messages a hit sends |
| [Hit areas on a blade](hits/hit-areas.md) | A shape that hurts only during the cut; the `hitboxes` example |
| [Projectiles and shots](hits/projectiles.md) | Balls, arrows, rockets and bullets; the `projectiles` example |
| [Reactions](hits/reactions.md) | Sounds, sparks and a blink by component, on a hit, a step or a trigger; the `reactions` example |
| [Blasts: damage over an area](blast.md) | A radius, how the damage falls off, walls that shelter, fire that goes on |
| [Blasts born of a hit](blast/born-of-a-hit.md) | A burning blade, a rocket; recipes; the blast's Blender properties |
| [The `blast` example](blast/example.md) | Its code in reading order, and what its checks prove |
| [Seeing and sensing](sight.md) | `LineOfSight`: who sees whom, with a cone, walls and a memory |
| [The ground under a thing](sight/ground.md) | `GroundProbe`: how far down, and how steep |
| [A guard's state machine](sight/guards.md) | Patrol, chase, search, return; the `guards` example |
| [Following, by property](sight/following.md) | A drone on a spring, a camera that keeps a hero in view |

## Rules of your own

| Page | What is in it |
|---|---|
| [Rules are yours: health, damage and death](rules.md) | What belongs to the engine and what to your game; a small game built rule by rule with the library beside the engine, and how to write a rule yourself |
| [Health, healing and coming back](rules/health.md) | A number that hits lower, a time without harm, pick-ups that heal, the dead who stand up again |
| [Sides, parts and kinds of damage](rules/sides-and-kinds.md) | Friends that are not hit, a head that hurts twice as much, fire that a golem shrugs off |
| [Pushes, and what a death does](rules/pushes-and-deaths.md) | Thrown back by a blow; a sound, smoke, a blast and gone at a death |
| [The `thicket` example](rules/thicket.md) | The small game of this chapter: how to play it, its files, what its checks prove |
| [The rules library: every component](rules-reference.md) | Its components, messages, plugins and properties, for looking things up |

## Sound, saves and time

| Page | What is in it |
|---|---|
| [Sound and music](audio.md) | Sound effects made in code or from WAV files, music, volume controls, fades, sounds placed in the world |
| [Music from a file](audio/music.md) | A long tune read from its file as it plays; the `music` and `jukebox` examples |
| [Volumes, fades and sounds placed in the world](audio/volumes-and-places.md) | Volume groups, fades and crossfades; a sound that is louder near it and comes from its side; the `echoes` example |
| [Saves](saves.md) | Saving to the memory card, a PC folder or the browser; save slots, settings, errors, an autosave |
| [Save slots, kept settings and an autosave](saves/slots-settings-autosave.md) | Several saves to choose from, settings kept whatever slot is played, a save the game writes by itself with its notice; the `slots` example |
| [Time, tweens and random numbers](time.md) | A frame's time at 50 and 60 Hz, timers, delays, smooth movement along curves, random numbers that repeat |
| [Tweens and random numbers](time/tweens.md) | A value that slides from one number to another along a curve; random numbers that repeat every run; the `tweens` example |
| [Display options](display.md) | PAL or NTSC TVs, a clock that ticks once per TV frame, a wide 16:9 picture |

## Debugging and testing

| Page | What is in it |
|---|---|
| [Debugging a running game](debugging.md) | Lines and labels drawn over the picture, the frame-time overlay, a free camera, pause and slow motion |
| [Frame counters and the `debugs` example](debugging/counters-and-example.md) | How long a frame took, how many triangles, how much memory: `FrameStats`; a tour of the `debugs` example |
| [Testing a game](testing.md) | How a game checks itself, and how to run those checks on a PC, in a browser and on a console |
| [Troubleshooting](troubleshooting.md) | Crash screens, build errors, and what the tools' messages mean |

## Blender as the editor

Blender in the place of Godot's editor: the object tree is the scene tree, a `PROP_`
collection is a saved scene, custom properties are exported variables, and a **kind**
(one Rust type) is the script. A Blender add-on shows it all in one panel. Every page
quotes `examples/workflow`.

| Page | What is in it |
|---|---|
| [From Godot to Blender + bevy-ps2](workflow/README.md) | The overview: each Godot idea and what it is here; which way the truth flows between Rust and Blender |
| [Kinds](workflow/kinds.md) | What an object is, as a Rust type in a file of its own; when its code runs; the order in which a scene's parts become ready |
| [Fields and their types](workflow/fields.md) | A kind's parameters: numbers, switches, text, choices, colours, vectors, angles, references to objects and assets, lists, with Godot's `@export` beside each |
| [Copies of a prop, and rules](workflow/copies-and-rules.md) | A prop's root holds the defaults, a copy sets its own; properties that name other things |
| [Spawners and bots](workflow/spawners.md) | A bot is a kind with a `MoveIntent`; `Spawner` makes them over time; keeping the dead dead |
| [The list file and the checks](workflow/checks.md) | `assets/properties.json`, written by every build, and what the converter and the panel catch with it |
| [The Blender add-on](workflow/addon.md) | Installing it, every part of its panel, roles, levels of detail, hints in the 3D view, the Scene / Game tab |
| [The `workflow` example](workflow/example.md) | A yard with a guard, crates, a lamp and a door: its Blender file, its code, its checks |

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
| [Performance](performance.md) | How much time a frame has, how to measure it, and what is cheap or dear on this console |
| [Vector maths on VU0](vu0.md) | The console's vector unit 0 doing Bevy's matrix and vector maths, why the same sum can come out different on two processors, and using it in a game |
| [The measuring examples](measuring.md) | The small programs that measure one thing on the console: triangles, the vector unit's program, the ECS, video memory, texture sampling |
| [Time and memory: `ecs-bench`, `stress` and `bigvram`](measuring/time-and-memory.md) | What a frame costs and where memory goes: the three programs that count |
| [The picture, pixel for pixel](measuring/pictures.md) | `triangle`, `vu1test`, `shades`, `texels`, `blends` and `bilin`: programs that draw a known picture and compare it |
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
| [What is left out of Bevy, and what is changed](inside/what-is-changed-in-bevy.md) | Every part of Bevy that is switched off, replaced or patched: why, what it saves, and what you notice in your game |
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
| [How large the programs are](program-sizes.md) | The size of every example's console program, version by version: what grew, what shrank, and why |

These are tables for looking one thing up: every example, every feature and every
Blender property, each with a link to the section of the chapter that explains it, and
every program's size.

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
