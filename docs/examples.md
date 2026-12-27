# Every example

An example is one folder in `examples/`: a small program that shows one thing and checks
itself. Run any of them by name: `./x pc <name> --run` opens it in a window,
`./x pc <name> --test` runs its checks on this machine, `./x web <name> --run` serves it
to a browser, and `./x ps2 <name> --release --test` runs its checks on a console. With
`--test` the program ends with a line `PS2TEST status=N`, where N is the number of
checks that failed
([Testing a game](testing.md)). `./x gallery --run` builds one web site with every
example running in it ([The examples' gallery](gallery.md)).

On this page "Checks" is the number of checks in the example's run on a PC, and
"Console" says whether those checks have passed on a real PlayStation 2. Controls are
named by the controller: Cross, Circle, Square and Triangle are the ✕, ○, □ and △
buttons. The keys and the mouse that stand in for them on a PC and in a browser are the
same for every example: see [Input](input.md#buttons). Many examples play by
themselves at first in a test and on a console; in the window and on the web page F1
starts that ([Games that play by themselves](input.md#games-that-play-by-themselves)).

## All of them at a glance

| Example | Group | What it shows | Guide |
|---|---|---|---|
| [`actors`](#actors) | One feature | Input as a component: two players and a robot walked through the same `ActionState` | [Input as a component](input.md#input-as-a-component-actionstate) |
| [`aim`](#aim) | One feature | Aim assist alone, with five targets near and far | [Aim assist](collision.md#aim-assist) |
| [`aim-targets`](#aim-targets) | One feature | Aim assist by property, and properties that become components | [Your own properties as components](BLENDER.md#your-own-properties-as-components) |
| [`assets`](#assets) | One feature | A model, a picture and a sound loaded by name | [Assets and file names](assets.md) |
| [`auto-lod`](#auto-lod) | One feature | A 20,160-triangle statue cut down by the converter | [Automatic levels of detail](lod.md) |
| [`beep`](#beep) | One feature | A test tone, then notes and noises on the buttons | [Sounds made in code](audio.md#sounds-made-in-code) |
| [`bigvram`](#bigvram) | Measuring | More video memory than a PS2 has, for experiments | [More video memory than a PS2 has](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments) |
| [`blast`](#blast) | One feature | A bomb, a burning blade, rockets and a chain of barrels: damage over an area that falls off with distance | [Blasts](blast.md) |
| [`bilin`](#bilin) | Measuring | Probes for smoothed textures, to be dumped from a console | [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised) |
| [`blends`](#blends) | Measuring | Grids of blended pixels compared with the blend formula | [What is not confirmed](effects.md#what-is-not-confirmed) |
| [`bot`](#bot) | One feature | A state machine in five steps: a bot that notices, chases and searches; the game's own state beside it | [ECS and state machines](ecs-and-state-machines.md) |
| [`bricks`](#bricks) | Game | A bat-and-ball game of quads, text and generated sounds | [Sounds made in code](audio.md#sounds-made-in-code) |
| [`bumps`](#bumps) | One feature | Every kind of collision: a character, triggers, overlaps, rays | [Collision and movement](collision.md) |
| [`cameras`](#cameras) | One feature | Every kind of camera round one character and one wall | [Cameras](camera.md) |
| [`city`](#city) | One feature | The three distances in a small city: tiles loaded, things spawned and things drawn by distance, each kind with its own; buildings in three levels of detail | [The three distances](distances.md), [the tour](city.md) |
| [`climb`](#climb) | One feature | Climbing along a ledge, up and over a wall | [Climbing: the body on a spring](collision.md#2e-climbing-the-body-on-a-spring) |
| [`cubes`](#cubes) | One feature | 3D: lit cubes, a camera, a depth buffer | [Performance: 3D](performance.md#3d) |
| [`debugs`](#debugs) | One feature | The debugging tools on a small level | [Debugging a running game](debugging.md) |
| [`display`](#display) | One feature | The frame clock, PAL or NTSC, and a 16:9 picture | [Display options](display.md) |
| [`doors`](#doors) | One feature | Doors between two levels, with phases, messages and a game state following them | [Level flow](levels.md) |
| [`draw-distance`](#draw-distance) | One feature | Only what is within 60 m is drawn, on a 512 m ground cut into pieces | [Draw distance](draw-distance.md) |
| [`dusk`](#dusk) | One feature | Baked light, coloured lights, blob shadows and a sky | [Light, shadows and sky](lighting.md) |
| [`echoes`](#echoes) | One feature | Volume groups, fades, a crossfade, a circling sound | [Volume controls](audio.md#volume-controls-master-music-effects-voice) |
| [`ecs-bench`](#ecs-bench) | Measuring | What Bevy's `App` and ECS cost in time and memory | [What things cost](performance.md#what-things-cost) |
| [`embers`](#embers) | One feature | Particles from the engine's `Emitter`, in 2D and 3D | [Particles](effects.md#particles) |
| [`extras`](#extras) | One feature | Billboards, level of detail, mixed animations, many copies | [More for models](models.md) |
| [`feet`](#feet) | One feature | Feet put on stairs and a slope by two-bone IK | [Feet on the ground](models.md#7-feet-on-the-ground) |
| [`fields`](#fields) | One feature | A world in tiles: tiles come and go, seams, objects and prop versions by distance | [Large worlds](tiles.md) |
| [`files`](#files) | One feature | Writes a file on the development machine, reads it back | [Reading and writing files directly](assets.md#reading-and-writing-files-directly) |
| [`fog`](#fog) | One feature | Fog by distance out to 100 metres, on the vector unit | [Fog](effects.md) |
| [`forage`](#forage) | Game | A top-down collecting game with animated sprites | [Play an animation](2d.md#3-play-an-animation) |
| [`gallery`](#gallery) | One feature | Five props from Blender on a turning stand | [Materials](BLENDER.md#materials) |
| [`gamepad`](#gamepad) | One feature | The controller without Bevy: a square to move | [Without Bevy](input.md#without-bevy) |
| [`gleamway`](#gleamway) | Game | A whole game in two levels, using the newer parts | [A whole small game](showcase.md) |
| [`guards`](#guards) | One feature | Guards that see: a state machine of one component driven by line of sight | [Seeing and sensing](sight.md) |
| [`hello`](#hello) | One feature | The smallest program: print a line and report success | [First run: a PC](getting-started.md#first-run-a-pc) |
| [`hitboxes`](#hitboxes) | One feature | Hit areas on a blade, on only during the cut, and dummies with health | [Hits](hits.md) |
| [`hopper`](#hopper) | Game | A 3D platform game: jumping across a pond | [The character controller](collision.md#5-the-character-controller) |
| [`jukebox`](#jukebox) | One feature | Tones, a sequenced tune, music from a file, a meter | [Sound and music](audio.md) |
| [`lantern`](#lantern) | One feature | A picture as the sky, a fitted shadow, a point light | [A picture as the sky](lighting.md#a-picture-as-the-sky) |
| [`launches`](#launches) | One feature | A save that counts how often the program started | [When the save changes: versions](saves.md#when-the-save-changes-versions) |
| [`layers`](#layers) | One feature | Animation layers: legs walk while the body aims | [Layers: another animation on part of the body](models.md#layers-another-animation-on-part-of-the-body) |
| [`ledges`](#ledges) | One feature | Grab points and vaulting on a row of blocks | [Grab points and vaulting](collision.md#2d-grab-points-and-vaulting) |
| [`lifecycle`](#lifecycle) | One feature | The order a game's code runs in, written down by the game and checked | [How a game runs](lifecycle/README.md) |
| [`levels`](#levels) | One feature | Two levels switched behind a loading screen | [Levels and loading](levels.md) |
| [`lod`](#lod) | One feature | Versions by distance: a prop in four files, a `Lod` of six meshes | [Versions by distance](tiles.md#3-versions-by-distance) |
| [`menu`](#menu) | One feature | Screens as Bevy states: title, options, game, pause | [A menu](ui.md#1-a-menu) |
| [`mist`](#mist) | One feature | Fog by distance and a texture that moves | [Fog](effects.md#fog) |
| [`mixes`](#mixes) | One feature | Blend modes: things added to and taken from the picture | [Glow: additive and subtractive blending](effects.md#glow-additive-and-subtractive-blending) |
| [`models`](#models) | One feature | Smooth shading, a textured ball, a mesh of coloured parts | [Performance: 3D](performance.md#3d) |
| [`motor`](#motor) | One feature | Characters moved by intent: a player and a scripted walker share one component | [Moving by intent](collision.md#moving-by-intent-components) |
| [`moves`](#moves) | One feature | A dash, a slide, a plunge, a lunge, a knock-back and momentum for characters moved by intent | [Moves that are not a walk](collision.md#moves-that-are-not-a-walk-a-dash-a-slide-a-plunge-a-push-momentum) |
| [`music`](#music) | One feature | Music played from a file, a sound effect over it | [Music from a file](audio.md#music-from-a-file) |
| [`occluders`](#occluders) | One feature | What stands behind a block of a street is not drawn; the picture is the same with it on and off | [Occluders](occluders.md) |
| [`oops`](#oops) | Measuring | A program that fails on purpose, to show the message | [Failures while the game runs](troubleshooting.md#failures-while-the-game-runs) |
| [`pictures`](#pictures) | One feature | Pictures loaded from files, and one built into the program | [How a game finds its files](assets.md#how-a-game-finds-its-files) |
| [`platformer`](#platformer) | One feature | Bodies on a tile map: a hero with a forgiving jump, an enemy, things that fall | [A body on a tile map](2d.md#8-a-body-on-a-tile-map) |
| [`players`](#players) | One feature | Two controllers, an action map, rumble, recorded input | [A second controller](input.md#a-second-controller) |
| [`projectiles`](#projectiles) | One feature | Balls that fly and shots that arrive at once, from muzzles, with messages | [Hits: projectiles](hits.md#5-projectiles) |
| [`puppet`](#puppet) | One feature | A fish bent by five bones, with three animations | [Bones](BLENDER.md#bones) |
| [`quads`](#quads) | One feature | A Bevy game loop: 500 bouncing quads and a player square | [First run: a PC](getting-started.md#first-run-a-pc) |
| [`ragdoll`](#ragdoll) | One feature | A figure that goes limp, tumbles down steps and gets up; a chain on a pin | [Ragdolls, ropes and chains](collision.md#2f-ragdolls-ropes-and-chains-points-and-sticks) |
| [`rally`](#rally) | Game | A 3D race: three laps against three computer drivers | [From Blender to the PS2](BLENDER.md#the-layout) |
| [`reactions`](#reactions) | One feature | What things do when hit: a sound, sparks, a blink, a push, and gone after dying | [Hits: reactions](hits.md#14-reactions-sounds-sparks-and-clean-up-by-component) |
| [`rope`](#rope) | One feature | Four ropes by component: one from a Blender property, a cable, one under a moving trolley, one lying over a crate | [Ropes, chains and cables](rope.md) |
| [`saves`](#saves) | One feature | A save written to the memory card and read back | [Saves](saves.md) |
| [`scene`](#scene) | Game | A walk round a Blender level; the starter for `./x new` | [Your first game](first-game.md), [Behaviour: custom properties](BLENDER.md#behaviour-custom-properties) |
| [`screens`](#screens) | One feature | The menu and HUD kit in one small program | [Menus, HUDs and screens](ui.md) |
| [`selftest`](#selftest) | Measuring | Checks of the basics: integers, floats, heap, formatting | [Writing checks](testing.md#writing-checks) |
| [`shades`](#shades) | Measuring | Shaded triangles dumped from a console | [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised) |
| [`slots`](#slots) | One feature | Save slots, settings, damaged saves, free space, autosave | [Save slots](saves.md#step-2-save-slots) |
| [`sparks`](#sparks) | One feature | A particle fountain of a few hundred small quads | [Particles](effects.md#particles) |
| [`spin`](#spin) | Measuring | A program that hangs on purpose | [The protocol](testing.md#the-protocol) |
| [`sprites`](#sprites) | One feature | Textures, tints, transparency and text | [The rules of 2D](2d.md#the-rules-of-2d-in-one-place) |
| [`states`](#states) | One feature | Animations chosen by a state component: legs by one state machine, the upper body by another | [Animation from a state machine](models.md#animation-from-a-state-machine) |
| [`streaming`](#streaming) | One feature | One level streamed by distance: spawn and load radii | [Two radii](tiles.md#2-two-radii-loaded-then-spawned) |
| [`stress`](#stress) | Measuring | A 3D load test: grids of 16 to 256 meshes | [Measure first](performance.md#measure-first) |
| [`sweeps`](#sweeps) | One feature | Collision for things that move: swept balls and capsules | [Sweeps: things that move](collision.md#2b-sweeps-things-that-move) |
| [`targets`](#targets) | One feature | Hit queries: aiming, shots and a swung blade | [Hit queries: shots, aiming and swings](collision.md#3b-hit-queries-shots-aiming-and-swings) |
| [`texels`](#texels) | Measuring | Textured triangles dumped from a console | [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised) |
| [`thicket`](#thicket) | Game | A garden cleared with a hoe and fire: health, shells, bursting pods and coming back, all rules of the game's own | [Rules are yours](rules.md) |
| [`threads`](#threads) | Measuring | Lists the console's threads and their priorities | [Running tests](testing.md#running-tests) |
| [`tiles`](#tiles) | Game | A side-scrolling scene: tile map, parallax, laid-out text | [2D games](2d.md) |
| [`trial-bullet`](#trial-bullet) | Measuring | The physics trial on `bullet-physics`, a Rust port of Bullet | [The physics trial](physics-trial.md) |
| [`trial-own`](#trial-own) | Measuring | The physics trial on the project's own prototype engine | [The physics trial](physics-trial.md) |
| [`triangle`](#triangle) | Measuring | A shaded triangle and a rectangle, read back | [Checking the picture](testing.md#checking-the-picture) |
| [`tweens`](#tweens) | One feature | Easing curves, delays, cooldowns, fixed steps, seeded random numbers | [Time, tweens and random numbers](time.md) |
| [`vu1test`](#vu1test) | Measuring | The vector unit's programs compared with the Rust reference | [Architecture](ARCHITECTURE.md) |
| [`walker`](#walker) | One feature | A capsule character and a third-person camera | [A capsule, crouching and a ledge guard](collision.md#a-capsule-crouching-and-a-ledge-guard), [Keeping it out of walls](camera.md#2-keeping-it-out-of-walls) |
| [`workflow`](#workflow) | One feature | Kinds, every type of field, copies of a prop with their own values, `Ready`, a spawner, bots with bones; the list file and the checks | [From Godot to Blender + bevy-ps2](workflow/README.md) |

## Small complete games

### `rally`

![The example rally on screen](images/examples/rally.png)

**Pebble Rally**: three laps of a circuit against three computer drivers. The level, its collision, the props and the cars come from Blender.

| | |
|---|---|
| Run | `./x pc rally --run` (a window), `./x web rally --run` (a browser), `./x ps2 rally --release --run` (a console) |
| Controls | Cross or d-pad up: accelerate. Square, Circle or d-pad down: brake and reverse. Left stick or d-pad: steer. START: start the race again |
| Checks | 7 on a PC (`./x pc rally --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [From Blender to the PS2](BLENDER.md#the-layout) |
| Files | `examples/rally/src/lib.rs` (the scene, the race rules, the camera, the display, the sounds), `track.rs` and `car.rs` beside it; `assets/` holds the circuit, its collision, the car and four props; `art/Circuit.blend` is the source |

### `scene`

![The example scene on screen](images/examples/scene.png)

**Hamlet**: a small place to walk around in, laid out the way a Blender game is: a level, an animated character, a flag on bones, collision and custom properties. It is the starter that `./x new` copies.

| | |
|---|---|
| Run | `./x pc scene --run` (a window), `./x web scene --run` (a browser), `./x ps2 scene --release --run` (a console) |
| Controls | Left stick or d-pad: walk |
| Checks | 18 on a PC (`./x pc scene --test`). They run once, 40 frames in, and then the program ends |
| Console | Passed on a real PlayStation 2. Not run there again since its player moved to the engine's `Character` |
| Guide | [Your first game](first-game.md), [Behaviour: custom properties](BLENDER.md#behaviour-custom-properties) |
| Files | `examples/scene/src/lib.rs`; `assets/` holds the level, its collision, the character and two props; `art/Hamlet.blend` is the source |

### `bricks`

![The example bricks on screen](images/examples/bricks.png)

**Lantern Wall**: a bat-and-ball game. It is made of nothing but quads, text and sounds made in code: no files and no textures. It shows the usual shape of a game on this engine: its phases (serve, play, lost, cleared) are a Bevy state with a system for each, a new game is set up when a finished one is left (`OnExit`), and the bat is steered by actions read from its own `ActionState`.

| | |
|---|---|
| Run | `./x pc bricks --run` (a window), `./x web bricks --run` (a browser), `./x ps2 bricks --release --run` (a console) |
| Controls | Left stick or d-pad: move the bat. Cross: serve the ball. START: play again. In a test and on a console a script plays the first seconds. |
| Checks | 7 on a PC (`./x pc bricks --test`) |
| Console | Passed on a real PlayStation 2. Not run there again since its phases became a Bevy state and its controls actions |
| Guide | [Sounds made in code](audio.md#sounds-made-in-code), [ECS and state machines](ecs-and-state-machines.md#11-before-and-after) |
| Files | `examples/bricks/src/lib.rs` |

### `forage`

![The example forage on screen](images/examples/forage.png)

**Dew Run**: a beetle gathers dewdrops from a lawn before the morning is over. It shows animated sprites from a sprite sheet drawn in code, a score and a clock.

| | |
|---|---|
| Run | `./x pc forage --run` (a window), `./x web forage --run` (a browser), `./x ps2 forage --release --run` (a console) |
| Controls | Left stick or d-pad: walk. START: play again once the clock has run out. In a test and on a console a script plays the first seconds. |
| Checks | 10 on a PC (`./x pc forage --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Play an animation](2d.md#3-play-an-animation) |
| Files | `examples/forage/src/lib.rs` |

### `tiles`

![The example tiles on screen](images/examples/tiles.png)

**Tile Trot**: a chick walks along a meadow that is wider than the screen. It shows a tile map with collision, an animated and mirrored sprite, parallax, and a HUD with wrapped, aligned and shadowed text in a font from a picture.

| | |
|---|---|
| Run | `./x pc tiles --run` (a window), `./x web tiles --run` (a browser), `./x ps2 tiles --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Cross: jump. In a test and on a console a script plays the first seconds. |
| Checks | 29 on a PC (`./x pc tiles --test`) |
| Console | Ran on a real PlayStation 2: 28 of 29, its picture a pixel off in places. That is fixed and not run there again yet |
| Guide | [2D games](2d.md) |
| Files | `examples/tiles/src/lib.rs`, and `level.csv` beside it: the tile map |

### `hopper`

![The example hopper on screen](images/examples/hopper.png)

**Pond Hop**: cross a pond on stepping stones and pick up five gems on the way. It is the example to read for jumping on collision, spawn points, pick-ups placed in Blender and starting a level again. No system of the game moves the hopper: it has a `MoveIntent` and a `FaceMovement` and the engine walks it; a script writes the intent first, and then the hopper is handed to the controller by two components (`PlayerInput`, `MoveFromAction`). The gems and the goal are components made from the level's properties (`app.property`).

| | |
|---|---|
| Run | `./x pc hopper --run` (a window), `./x web hopper --run` (a browser), `./x ps2 hopper --release --run` (a console) |
| Controls | Left stick or d-pad: move. Cross: jump. START: start again. In a test and on a console a script plays the first seconds. |
| Checks | 12 on a PC (`./x pc hopper --test`) |
| Console | Passed on a real PlayStation 2. Not run there again since its player moved to the engine's `Character`, and then to a `MoveIntent` |
| Guide | [The character controller](collision.md#5-the-character-controller), [Moving by intent](collision.md#moving-by-intent-components), [ECS and state machines](ecs-and-state-machines.md#11-before-and-after) |
| Files | `examples/hopper/src/lib.rs`; `assets/` holds the pond, its collision, the hopper and the gem; `art/Pond.blend` is the source |

### `gleamway`

![The example gleamway on screen](images/examples/gleamway.png)

**Gleamway**: a whole small game in two levels. A title menu, options kept as settings, a save slot with an autosave, a character on a follow camera, glints to collect, a gate, a level change behind a fade and a loading screen, a pause menu, sound and music.

| | |
|---|---|
| Run | `./x pc gleamway --run` (a window), `./x web gleamway --run` (a browser), `./x ps2 gleamway --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Cross: jump. Right stick, or L1 and R1: swing the camera. START: pause. In menus: d-pad to move, Cross to choose, Triangle or Circle to go back. Without a controller it plays itself |
| Checks | 33 on a PC (`./x pc gleamway --test`) |
| Console | Not run on a console yet |
| Guide | [A whole small game](showcase.md) |
| Files | `examples/gleamway/src/lib.rs`, with `world.rs` (what happens in a level; the character and the camera found by marker, the pond's `Pickup` and `Goal` properties as components) and `demo.rs` (the script that plays the game, and its checks); `assets/` holds two levels with their collision, the character, three props, five pictures and two tunes |

## One feature each

### `hello`

The smallest program: it prints one line and reports success.

| | |
|---|---|
| Run | `./x pc hello --test`, `./x web hello --test`, `./x ps2 hello --release --test` (a console). There is no picture |
| Controls | None: it prints its lines and ends |
| Checks | 1 on a PC (`./x pc hello --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [First run: a PC](getting-started.md#first-run-a-pc) |
| Files | `examples/hello/src/lib.rs` |

### `quads`

![The example quads on screen](images/examples/quads.png)

A Bevy game loop: 500 bouncing quads and a square that the player steers. After 150 frames it checks timing, input and the picture, and keeps running.

| | |
|---|---|
| Run | `./x pc quads --run` (a window), `./x web quads --run` (a browser), `./x ps2 quads --release --run` (a console) |
| Controls | Left stick or d-pad: move the square. Cross: make it flash |
| Checks | 7 on a PC (`./x pc quads --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [First run: a PC](getting-started.md#first-run-a-pc) |
| Files | `examples/quads/src/lib.rs` |

### `sprites`

![The example sprites on screen](images/examples/sprites.png)

Textures and text: sprites at several sizes, tints and opacities, and the built-in font. The art is made in code, so the example needs no files.

| | |
|---|---|
| Run | `./x pc sprites --run` (a window), `./x web sprites --run` (a browser), `./x ps2 sprites --release --run` (a console) |
| Controls | Left stick or d-pad: move the big gem, after the checks |
| Checks | 12 on a PC (`./x pc sprites --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [The rules of 2D](2d.md#the-rules-of-2d-in-one-place) |
| Files | `examples/sprites/src/lib.rs` |

### `pictures`

![The example pictures on screen](images/examples/pictures.png)

Pictures loaded from QOI files while the program runs, and one picture built into the program, which needs no file access at all.

| | |
|---|---|
| Run | `./x pc pictures --run` (a window), `./x web pictures --run` (a browser), `./x ps2 pictures --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 11 on a PC (`./x pc pictures --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [How a game finds its files](assets.md#how-a-game-finds-its-files) |
| Files | `examples/pictures/src/lib.rs`; `assets/` holds three pictures, drawn by `make-assets.py` |

### `menu`

![The example menu on screen](images/examples/menu.png)

Which screen the game is on is a Bevy state: a title screen, an options screen, a game and a pause screen, with the menus of `UiPlugin`.

| | |
|---|---|
| Run | `./x pc menu --run` (a window), `./x web menu --run` (a browser), `./x ps2 menu --release --run` (a console) |
| Controls | D-pad or left stick: move and change values. Cross: choose. Triangle or Circle: back. START: pause. In a test and on a console a recording plays the first seconds. |
| Checks | 6 on a PC (`./x pc menu --test`) |
| Console | Not run on a console since its menus moved to `UiPlugin` |
| Guide | [A menu](ui.md#1-a-menu) |
| Files | `examples/menu/src/lib.rs` |

### `screens`

![The example screens on screen](images/examples/screens.png)

The menu and HUD kit (`UiPlugin`): a title menu, options with a toggle, a slider and a scrolling list, a HUD anchored inside the safe area with a panel and a health bar, pause, a text box that types, and fades between screens.

| | |
|---|---|
| Run | `./x pc screens --run` (a window), `./x web screens --run` (a browser), `./x ps2 screens --release --run` (a console) |
| Controls | D-pad or left stick: move and change values. Cross: confirm, and in the game open the text box. Triangle or Circle: back. START: pause. In a test and on a console a recording plays the first seconds. |
| Checks | 19 on a PC (`./x pc screens --test`) |
| Console | Not run on a console yet |
| Guide | [Menus, HUDs and screens](ui.md) |
| Files | `examples/screens/src/lib.rs` |

### `sparks`

![The example sparks on screen](images/examples/sparks.png)

A fountain of sparks made of small quads, one entity for each spark, with the frame's work time on screen. The engine's own particle system is in [`embers`](#embers).

| | |
|---|---|
| Run | `./x pc sparks --run` (a window), `./x web sparks --run` (a browser), `./x ps2 sparks --release --run` (a console) |
| Controls | Left stick or d-pad left and right: move the nozzle. Cross: a burst. D-pad up and down: more or fewer sparks (40 to 400). In a test and on a console a script plays the first seconds. |
| Checks | 6 on a PC (`./x pc sparks --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Particles](effects.md#particles) |
| Files | `examples/sparks/src/lib.rs` |

### `tweens`

![The example tweens on screen](images/examples/tweens.png)

Time helpers on one screen: sixteen easing curves side by side, a sequence, a delay, a cooldown on a button, fixed steps, and stars placed by the seeded random number generator.

| | |
|---|---|
| Run | `./x pc tweens --run` (a window), `./x web tweens --run` (a browser), `./x ps2 tweens --release --run` (a console) |
| Controls | Cross, held: fire, twice a second at most. In a test and on a console Cross counts as held for the first seconds |
| Checks | 21 on a PC (`./x pc tweens --test`) |
| Console | Not run on a console yet |
| Guide | [Time, tweens and random numbers](time.md) |
| Files | `examples/tweens/src/lib.rs` |

### `mixes`

![The example mixes on screen](images/examples/mixes.png)

The three ways something can be mixed with what is behind it: over it, added to it, taken away from it. Rectangles, sprites and meshes in each mode, every one checked against the graphics chip's blend formula.

| | |
|---|---|
| Run | `./x pc mixes --run` (a window), `./x web mixes --run` (a browser), `./x ps2 mixes --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 41 on a PC (`./x pc mixes --test`) |
| Console | Not run on a console yet |
| Guide | [Glow: additive and subtractive blending](effects.md#glow-additive-and-subtractive-blending) |
| Files | `examples/mixes/src/lib.rs` |

### `display`

![The example display on screen](images/examples/display.png)

Display options: a clock that steps one TV frame per update, so a bar is at the same place in every run, and a switch from 4:3 to 16:9 with a cube that stays square and a disc that stays round on the TV.

| | |
|---|---|
| Run | `./x pc display --run` (a window), `./x web display --run` (a browser), `./x ps2 display --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 16 on a PC (`./x pc display --test`). `PS2_REGION=ntsc ./x pc display --test` runs the same checks at 60 Hz |
| Console | Not run on a console yet |
| Guide | [Display options](display.md) |
| Files | `examples/display/src/lib.rs` |

### `embers`

![The example embers on screen](images/examples/embers.png)

Particles from the engine's `Emitter`: a fountain, a burst on demand and a one-shot, with and without a picture, in 2D and in 3D behind and in front of a wall and a pane of glass. In a test it also prints what 200, 500 and 1000 particles cost.

| | |
|---|---|
| Run | `./x pc embers --run` (a window), `./x web embers --run` (a browser), `./x ps2 embers --release --run` (a console) |
| Controls | Left stick or d-pad: move the fountain. Cross: a burst. In a test and on a console a script plays the first seconds. |
| Checks | 34 on a PC (`./x pc embers --test`) |
| Console | Not run on a console yet |
| Guide | [Particles](effects.md#particles) |
| Files | `examples/embers/src/lib.rs` |

### `cubes`

![The example cubes on screen](images/examples/cubes.png)

3D: lit cubes, a camera and a depth buffer, with text on top. A red cube stands in front of a larger blue one that is drawn after it; the checks make sure the blue one does not cover it.

| | |
|---|---|
| Run | `./x pc cubes --run` (a window), `./x web cubes --run` (a browser), `./x ps2 cubes --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 10 on a PC (`./x pc cubes --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Performance: 3D](performance.md#3d) |
| Files | `examples/cubes/src/lib.rs` |

### `models`

![The example models on screen](images/examples/models.png)

Richer 3D: smooth shading, a texture wrapped around a ball, and a mesh built from differently coloured parts. The texture is made in code.

| | |
|---|---|
| Run | `./x pc models --run` (a window), `./x web models --run` (a browser), `./x ps2 models --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 7 on a PC (`./x pc models --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Performance: 3D](performance.md#3d) |
| Files | `examples/models/src/lib.rs` |

### `bumps`

![The example bumps on screen](images/examples/bumps.png)

What touches what: a character that walks, climbs a kerb and a ramp and jumps a gap; a trigger from the scene file that opens a door; coins taken by overlap; a watcher's line of sight; a camera kept out of walls by rays. What the two triggers mean is decided in the scene file: their properties `Opens` and `Finish` become components (`app.property`). The walk is `Character::walk` called by the game, on purpose: the example's own camera and its watcher run after the walk in the same frame, which a system of a game cannot do after the engine's `MoveIntent` job ([`motor`](#motor) walks by intent).

| | |
|---|---|
| Run | `./x pc bumps --run` (a window), `./x web bumps --run` (a browser), `./x ps2 bumps --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Cross: jump. In a test and on a console a script plays the first seconds. |
| Checks | 19 on a PC (`./x pc bumps --test`) |
| Console | Not run on a console yet |
| Guide | [Collision and movement](collision.md) |
| Files | `examples/bumps/src/lib.rs`; `assets/levels/` holds one scene file, written by hand, with the two triggers |

### `sweeps`

![The example sweeps on screen](images/examples/sweeps.png)

Collision for things that move: a ball bounced round a small level and a capsule that walks into a step and slides along a beam, each swept so that it never passes through. The work the questions were is on screen.

| | |
|---|---|
| Run | `./x pc sweeps --run` (a window), `./x web sweeps --run` (a browser), `./x ps2 sweeps --release --run` (a console) |
| Controls | Left stick or d-pad: walk the capsule. In a test and on a console a script plays the first seconds. |
| Checks | 12 on a PC (`./x pc sweeps --test`) |
| Console | Not run on a console yet |
| Guide | [Sweeps: things that move](collision.md#2b-sweeps-things-that-move) |
| Files | `examples/sweeps/src/lib.rs` |

### `walker`

![The example walker on screen](images/examples/walker.png)

A character and its camera for a game on foot: a capsule that crouches under a beam, climbs stairs and is held at a high ledge; a camera that tilts, aims over the shoulder, keeps out of walls and hides the character when a wall brings it into its head. The game calls `Character::crouch` and `Character::walk` itself, on purpose: this is the example of those calls. [`motor`](#motor) walks the same way by a `MoveIntent` component, with no system of the game.

| | |
|---|---|
| Run | `./x pc walker --run` (a window), `./x web walker --run` (a browser), `./x ps2 walker --release --run` (a console) |
| Controls | Left stick or d-pad: walk. R1 held: run. Right stick: look round and up and down. Cross: jump. Circle held: crouch. L2 held: aim. In a test and on a console a recording plays the first seconds. |
| Checks | 15 on a PC (`./x pc walker --test`) |
| Console | Not run on a console yet |
| Guide | [A capsule, crouching and a ledge guard](collision.md#a-capsule-crouching-and-a-ledge-guard), [Keeping it out of walls](camera.md#2-keeping-it-out-of-walls) |
| Files | `examples/walker/src/lib.rs` |

### `targets`

![The example targets on screen](images/examples/targets.png)

Hit queries: a crosshair that finds the first thing under it; shots that skip the shooter, pass through a trigger and a friend and stop at a wall; a swing that hits the two crates in front once each; aim assist.

| | |
|---|---|
| Run | `./x pc targets --run` (a window), `./x web targets --run` (a browser), `./x ps2 targets --release --run` (a console) |
| Controls | Right stick: aim. L2 held: aim closer. R2 while aiming: fire. R2 otherwise: swing. In a test and on a console a script plays the first seconds. |
| Checks | 16 on a PC (`./x pc targets --test`) |
| Console | Not run on a console yet |
| Guide | [Hit queries: shots, aiming and swings](collision.md#3b-hit-queries-shots-aiming-and-swings) |
| Files | `examples/targets/src/lib.rs` |

### `aim`

![The example aim on screen](images/examples/aim.png)

Aim assist and nothing else: a view turned with the right stick and five targets round it, one of them behind a wall. The target that helps turns orange, and the turn and the stick's slow-down are on screen.

| | |
|---|---|
| Run | `./x pc aim --run` (a window), `./x web aim --run` (a browser), `./x ps2 aim --release --run` (a console) |
| Controls | Right stick: turn the view. Cross: assist on or off. Square: the target nearest the middle, or the nearest in metres. In a test and on a console a recording plays the first seconds. |
| Checks | 10 on a PC (`./x pc aim --test`) |
| Console | Not run on a console yet |
| Guide | [Aim assist](collision.md#aim-assist) |
| Files | `examples/aim/src/lib.rs` |

### `aim-targets`

Aim assist by property: a small range made by a script the way Blender would export it. Objects with the `AimTarget` property are targets, a decoy without it is never helped, a higher priority wins over a target nearer the middle, and the camera keeps its target while the view shakes. The properties `Points` and `Team` become the game's own components.

| | |
|---|---|
| Run | `./x pc aim-targets --run` (a window), `./x web aim-targets --run` (a browser), `./x ps2 aim-targets --release --run` (a console) |
| Controls | Right stick: turn the view. In a test and on a console a recording plays the first seconds. |
| Checks | 11 on a PC (`./x pc aim-targets --test`) |
| Console | Not run on a console yet |
| Guide | [Your own properties as components](BLENDER.md#your-own-properties-as-components), [Aim assist by property](collision.md#aim-assist-by-property) |
| Files | `examples/aim-targets/src/lib.rs`, `examples/aim-targets/make-assets.py` |

### `workflow`

A yard laid out as Blender would export it and set up by **kinds**, the way a scene of nodes with scripts is in Godot: `Guard`, `Crate`, `Lamp` and `Door` are one Rust type and one file each, an object says which it is with the property `Kind`, and its fields are custom properties with defaults in the code. A prop's root holds its copies' defaults and one copy changes two of them; a door names another object and gets its entity; `Ready` comes for the copies before the level; a spawner makes three guards, two at a time. A guard's figure is a character with bones and two animations, and every guard, placed or spawned, walks or looks about in its own time. Between them the kinds use every type of field. A second level has a mistake in every object, which the build reports and the game shows the effect of. One post looks for the door by its name (`LookFor`, a property made a component by a rule that waits for the whole scene: [Properties that name other things](workflow/scene-rules.md)), and the example measures when a kind is set up in the frame its level arrives in ([Setup and teardown of one object](lifecycle/objects.md#when-setup-runs)).

| | |
|---|---|
| Run | `./x pc workflow --run` (a window), `./x web workflow --run` (a browser), `./x ps2 workflow --release --run` (a console) |
| Controls | None: the guard walks its round |
| Checks | 38 on a PC (`./x pc workflow --test`); `python3 tools/props.py --self-test` checks the converter on its two levels; `tools/blender/test-addon.sh` builds a scene like it in Blender |
| Console | Not run on a console yet |
| Guide | [From Godot to Blender + bevy-ps2](workflow/README.md), and every page of that folder |
| Files | `examples/workflow/src/lib.rs`, `examples/workflow/src/kinds/` (one file a kind), `examples/workflow/make-assets.py`, `examples/workflow/assets/properties.json` (written by the build) |

### `fog`

Fog by distance over a world-sized view: nine blocks out to 100 metres in a fog from 45 to 95 metres, then a thick one from 10 to 40 in another colour, then none, then under coloured lights. Each block's colour is checked against the graphics chip's mix.

| | |
|---|---|
| Run | `./x pc fog --run` (a window), `./x web fog --run` (a browser), `./x ps2 fog --release --run` (a console) |
| Controls | Nothing to steer: the show plays by itself. |
| Checks | 11 on a PC (`./x pc fog --test`) |
| Console | Not run on a console yet; the checksum it prints is the software model's |
| Guide | [Fog](effects.md) |
| Files | `examples/fog/src/lib.rs` |

### `ledges`

![The example ledges on screen](images/examples/ledges.png)

Grab points and vaulting: a character walks along a row of blocks, vaults a fence and a low block, grabs a high one, hangs and pulls itself up. The ledges found in the level are drawn.

| | |
|---|---|
| Run | `./x pc ledges --run` (a window), `./x web ledges --run` (a browser), `./x ps2 ledges --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Cross: vault, grab, pull up. Square or Circle: let go. In a test and on a console a script plays the first seconds. |
| Checks | 11 on a PC (`./x pc ledges --test`) |
| Console | Not run on a console yet |
| Guide | [Grab points and vaulting](collision.md#2d-grab-points-and-vaulting) |
| Files | `examples/ledges/src/lib.rs` |

### `climb`

![The example climb on screen](images/examples/climb.png)

Climbing: a figure grabs a shelf, lets go, grabs it again, moves along it hand over hand, reaches up to the top of the wall and pulls itself up. The body hangs on a spring and the hands are held to the ledge.

| | |
|---|---|
| Run | `./x pc climb --run` (a window), `./x web climb --run` (a browser), `./x ps2 climb --release --run` (a console) |
| Controls | Left stick or d-pad: walk; while hanging, move along the ledge. Cross: grab; while hanging, pull up; with the stick up, reach for the ledge above. Square: let go. In a test and on a console a script plays the first seconds. |
| Checks | 9 on a PC (`./x pc climb --test`) |
| Console | Not run on a console yet |
| Guide | [Climbing: the body on a spring](collision.md#2e-climbing-the-body-on-a-spring) |
| Files | `examples/climb/src/lib.rs`; `assets/characters/` holds the figure, made by `make-assets.py` |

### `cameras`

![The example cameras on screen](images/examples/cameras.png)

Every kind of camera the engine has: one that follows a character and stays out of a wall, one that watches from a corner, one on a rail, first person; a glide from one to another, a shake, a marker over the character's head and a ray from the screen onto the ground.

| | |
|---|---|
| Run | `./x pc cameras --run` (a window), `./x web cameras --run` (a browser), `./x ps2 cameras --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Right stick: look round. Triangle: the next camera. Cross: shake. In a test and on a console a script plays the first seconds. |
| Checks | 20 on a PC (`./x pc cameras --test`) |
| Console | Ran on a real PlayStation 2: 17 of 20. The causes are fixed and not run there again yet |
| Guide | [Cameras](camera.md) |
| Files | `examples/cameras/src/lib.rs` |

### `levels`

![The example levels on screen](images/examples/levels.png)

Two levels switched back and forth behind a loading screen: unloading with memory and video memory counted each time round, loading a part each frame, props placed at named markers. It switches by calling `Levels` and asking it every frame how far it is, on purpose: it is the example of those calls (steps 2 to 6 of the guide). The same by components and messages is [`doors`](#doors).

| | |
|---|---|
| Run | `./x pc levels --run` (a window), `./x web levels --run` (a browser), `./x ps2 levels --release --run` (a console) |
| Controls | Cross: the other level. In a test and on a console a script switches twelve times first |
| Checks | 20 on a PC (`./x pc levels --test`) |
| Console | Not run on a console yet |
| Guide | [Levels and loading](levels.md) |
| Files | `examples/levels/src/lib.rs`; `assets/` holds the levels and props of `scene` and `hopper` |

### `fields`

![The example fields on screen](images/examples/fields.png)

A world streamed in tiles: a runner crosses four tiles of 128 m in a line. Tiles come in (the sea to the west among them) and go again in fixed slots; the runner walks across the seams without a stop or a fall, no ledge appears where two tiles meet, objects are spawned near and despawned far, and a beacon is loaded at 300 m, spawned at 80 m and drawn in three versions by distance without flicker.

| | |
|---|---|
| Run | `./x pc fields --run` (a window), `./x web fields --run` (a browser), `./x ps2 fields --release --run` (a console) |
| Controls | Left stick: run. In a test and on a console a script runs the first 1,800 frames |
| Checks | 15 on a PC (`./x pc fields --test`) |
| Console | Not run on a console yet |
| Guide | [Large worlds](tiles.md) |
| Files | `examples/fields/src/lib.rs`, `examples/fields/make-assets.py` |

### `streaming`

![The example streaming on screen](images/examples/streaming.png)

One level streamed by distance (`Tiles::level`): ten pieces of ground, five crates and a barrel spawned within 100 m and despawned beyond, their prop files loaded within 320 m and given back beyond; a crate with a spawn radius of its own, and memory kept in its slots.

| | |
|---|---|
| Run | `./x pc streaming --run` (a window), `./x web streaming --run` (a browser), `./x ps2 streaming --release --run` (a console) |
| Controls | Left stick: run. In a test and on a console a script runs the first 2,050 frames |
| Checks | 10 on a PC (`./x pc streaming --test`) |
| Console | Not run on a console yet |
| Guide | [Two radii: loaded, then spawned](tiles.md#2-two-radii-loaded-then-spawned) |
| Files | `examples/streaming/src/lib.rs`, `examples/streaming/make-assets.py` |

### `lod`

![The example lod on screen](images/examples/lod.png)

Versions by distance: a tower in four files, drawn in the one for its distance, with its finest version not in memory while it is far and nothing loaded beyond 150 m, and no flicker while standing at a switching distance; beside it a `Lod` of six meshes made in code, hidden far away.

| | |
|---|---|
| Run | `./x pc lod --run` (a window), `./x web lod --run` (a browser), `./x ps2 lod --release --run` (a console) |
| Controls | Left stick: run. In a test and on a console a script runs the first 1,900 frames |
| Checks | 8 on a PC (`./x pc lod --test`) |
| Console | Not run on a console yet |
| Guide | [Versions by distance](tiles.md#3-versions-by-distance) |
| Files | `examples/lod/src/lib.rs`, `examples/lod/make-assets.py` |

### `debugs`

![The example debugs on screen](images/examples/debugs.png)

The debugging tools: lines, boxes, balls, a grid and labels drawn over a level, colliders and triggers shown, the frame time overlay, a camera to fly round with, pause, single frames and slow motion.

| | |
|---|---|
| Run | `./x pc debugs --run` (a window), `./x web debugs --run` (a browser), `./x ps2 debugs --release --run` (a console) |
| Controls | SELECT + L1 + R1: the overlay. SELECT + L1 + Square: colliders. SELECT + L2 + R2: the fly camera (left stick moves, right stick looks, L1 and R1 down and up, R2 faster). SELECT + START: pause. SELECT + d-pad right: one frame. SELECT + d-pad down: slow motion. In a test and on a console a recording plays the first seconds. |
| Checks | 41 on a PC (`./x pc debugs --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Debugging a running game](debugging.md) |
| Files | `examples/debugs/src/lib.rs`, and `script.rs` beside it: the recording and the checks |

### `extras`

![The example extras on screen](images/examples/extras.png)

More for models: a field of crates that is one entity, pictures that face the camera, a rock that changes to coarser meshes at 12 and 24 metres, a fish that mixes and cross-fades its animations with its tail's beats counted, and a box riding on its fin.

| | |
|---|---|
| Run | `./x pc extras --run` (a window), `./x web extras --run` (a browser), `./x ps2 extras --release --run` (a console) |
| Controls | None: it runs by itself: a script of nine seconds |
| Checks | 19 on a PC (`./x pc extras --test`) |
| Console | Not run on a console yet |
| Guide | [More for models](models.md) |
| Files | `examples/extras/src/lib.rs`; `assets/` holds the fish, the rock and the crate; `art/Extras.blend` is the source |

### `auto-lod`

![The example auto-lod on screen](images/examples/auto-lod.png)

Automatic levels of detail: a statue of 20,160 triangles, cut by the converter to 2,000 triangles and three coarser versions with smaller textures, and a column whose version made by hand is kept. Both slide away from the camera and back, switching at their distances.

| | |
|---|---|
| Run | `./x pc auto-lod --run` (a window), `./x web auto-lod --run` (a browser), `./x ps2 auto-lod --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 8 on a PC (`./x pc auto-lod --test`) |
| Console | Not run on a console yet |
| Guide | [Automatic levels of detail](lod.md) |
| Files | `examples/auto-lod/src/lib.rs`; `assets/` holds `lod.toml` (the converter's settings) and the statue and column, made by `make-assets.py` |

### `city`

![The example city on screen](images/examples/city.png)

The three distances at work: a small city of eight tiles laid out in Blender, where what is in memory (the load radius), what exists (the spawn radius) and what is drawn (the draw distance) are each decided by how far the player is. Every kind of thing has its own distances and is one Rust file: buildings exist from 220 m and are always drawn, in three levels of detail made three ways; cars exist from 120 m, are drawn within 40 m and drive on unseen; bins exist within 40 m and are drawn within 30 m, except one copy that says otherwise on its marker; a lamp's glow gets its distance in code; pedestrians come from spawners and rest their bones while not drawn. Fog, the draw distance and the size of the ground's pieces change at a key press, with the counts on screen. A tour of 310 m measures all of it.

| | |
|---|---|
| Run | `./x pc city --run` (a window), `./x web city --run` (a browser), `./x ps2 city --release --run` (a console) |
| Controls | Left stick: walk. R1 held: run. Right stick: look round. Cross: jump. D-pad left and right: the draw distance (40, 60, 80, 120 m, off). D-pad up: the ground's pieces (64, 32, 16 m). D-pad down: fog. F1, a test and a console: the tour. |
| Checks | 25 on a PC and in a browser (`./x pc city --release --test`, `./x web city --release --test`) |
| Console | Passes its 25 checks (27 December 2026); 3,004 KiB of RAM of 4,096; 14.4 ms of work a frame at the street corner |
| Guide | [The three distances](distances.md); [the tour of the example](city.md) |
| Files | `examples/city/src/lib.rs`, `examples/city/src/kinds/` (one file a kind), `examples/city/src/tour.rs` (the tour and the checks), `examples/city/make-city.py` and `make-city.sh` (the city as a Blender file, `art/City.blend`, and its export) |

### `draw-distance`

![The example draw-distance on screen](images/examples/draw-distance.png)

Draw distance: a camera flies 400 m across a ground of 512 m, and only what is within 60 m of it is drawn. The ground is there four times, whole and cut by the converter into pieces of 64, 32 and 16 m; the same view is measured with each, without and with the distance, and the table is printed (the whole ground: 8,701 triangles; in 32 m pieces: 655). Crates that slide and a reed that sways go on doing so while they are not drawn.

| | |
|---|---|
| Run | `./x pc draw-distance --run` (a window), `./x web draw-distance --run` (a browser), `./x ps2 draw-distance --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 23 on a PC (`./x pc draw-distance --test`) |
| Console | Passes its 23 checks (27 December 2026); the times by distance and piece size are in the guide |
| Guide | [Draw distance](draw-distance.md) |
| Files | `examples/draw-distance/src/lib.rs`; `assets/` holds `lod.toml` (the converter's `DrawCell`) and the level and the reed, made by `make-assets.py` |

### `dusk`

![The example dusk on screen](images/examples/dusk.png)

A walled yard at dusk from Blender: light baked into the level's vertex colours, two coloured suns and a sky-and-ground ambient on what moves, blob shadows on the floor under it, and a sky.

| | |
|---|---|
| Run | `./x pc dusk --run` (a window), `./x web dusk --run` (a browser), `./x ps2 dusk --release --run` (a console) |
| Controls | None: it runs by itself: the ball circles the yard on its own |
| Checks | 23 on a PC (`./x pc dusk --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Light, shadows and sky](lighting.md) |
| Files | `examples/dusk/src/lib.rs`; `assets/` holds the yard and its collision; `art/Yard.blend` is the source |

### `mist`

![The example mist on screen](images/examples/mist.png)

Fog by distance and a moving texture: posts receding into mist that joins the sky's horizon, a beacon the fog leaves alone, and a pond whose texture slides.

| | |
|---|---|
| Run | `./x pc mist --run` (a window), `./x web mist --run` (a browser), `./x ps2 mist --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 17 on a PC (`./x pc mist --test`) |
| Console | Not run on a console yet |
| Guide | [Fog](effects.md#fog) |
| Files | `examples/mist/src/lib.rs` |

### `lantern`

![The example lantern on screen](images/examples/lantern.png)

A night walk made in code: a picture as the sky that slides as the camera turns, a shadow that is cut off at a ledge and goes down stairs in pieces, and a lantern that lights the crate beside it.

| | |
|---|---|
| Run | `./x pc lantern --run` (a window), `./x web lantern --run` (a browser), `./x ps2 lantern --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 24 on a PC (`./x pc lantern --test`) |
| Console | Not run on a console yet |
| Guide | [A picture as the sky](lighting.md#a-picture-as-the-sky) |
| Files | `examples/lantern/src/lib.rs` |

### `gallery`

![The example gallery on screen](images/examples/gallery.png)

Five props made in Blender, shown one at a time on a turning stand: vertex colours, a texture, several materials, see-through glass and a cut-out.

| | |
|---|---|
| Run | `./x pc gallery --run` (a window), `./x web gallery --run` (a browser), `./x ps2 gallery --release --run` (a console) |
| Controls | D-pad left and right, or L1 and R1: the previous and the next prop. Cross: stop and start the turning. Left stick: turn it by hand. In a test and on a console a script plays the first seconds. |
| Checks | 12 on a PC (`./x pc gallery --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Materials](BLENDER.md#materials) |
| Files | `examples/gallery/src/lib.rs`; `assets/` holds the five props and the level with the stand; `art/Gallery.blend` is the source |

### `puppet`

![The example puppet on screen](images/examples/puppet.png)

A character on bones: a lantern fish bent by a five-bone armature from Blender, with three animations to switch between, faster, slower, backwards and paused.

| | |
|---|---|
| Run | `./x pc puppet --run` (a window), `./x web puppet --run` (a browser), `./x ps2 puppet --release --run` (a console) |
| Controls | D-pad left and right: the previous and the next animation. D-pad up and down: faster and slower; down past zero plays backwards. Cross: pause and resume. Left stick: turn the fish. In a test and on a console a script plays the first seconds. |
| Checks | 10 on a PC (`./x pc puppet --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Bones](BLENDER.md#bones) |
| Files | `examples/puppet/src/lib.rs`; `assets/` holds the fish and its tank; `art/Lumen.blend` is the source |

### `feet`

![The example feet on screen](images/examples/feet.png)

Feet on the ground: a character on stairs and a slope, each foot put on the floor under it, the hips lowered and the knees bending forwards.

| | |
|---|---|
| Run | `./x pc feet --run` (a window), `./x web feet --run` (a browser), `./x ps2 feet --release --run` (a console) |
| Controls | Left stick: walk. Cross: march on the spot, or stand. Triangle: feet on the ground on and off. In a test and on a console a script plays the first seconds. |
| Checks | 11 on a PC (`./x pc feet --test`) |
| Console | Not run on a console yet |
| Guide | [Feet on the ground](models.md#7-feet-on-the-ground) |
| Files | `examples/feet/src/lib.rs`; `assets/characters/` holds the figure, made by `make-assets.py` |

### `layers`

![The example layers on screen](images/examples/layers.png)

Animation layers: five copies of one figure. The legs walk while a layer holds an aim on the upper body; beside it walking alone, a layer at weight 0, the aim alone, and a breath added on top.

| | |
|---|---|
| Run | `./x pc layers --run` (a window), `./x web layers --run` (a browser), `./x ps2 layers --release --run` (a console) |
| Controls | Cross: ease the first copy's aim layer out, or in again. Square: the fifth copy's breathing off or on |
| Checks | 10 on a PC (`./x pc layers --test`) |
| Console | Not run on a console yet |
| Guide | [Layers: another animation on part of the body](models.md#layers-another-animation-on-part-of-the-body) |
| Files | `examples/layers/src/lib.rs`; `assets/characters/` holds the figure, made by `make-assets.py` |

### `assets`

![The example assets on screen](images/examples/assets.png)

A game's files: a model, a picture and a sound loaded by name while the program runs. The same three calls work on every platform.

| | |
|---|---|
| Run | `./x pc assets --run` (a window), `./x web assets --run` (a browser), `./x ps2 assets --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 8 on a PC (`./x pc assets --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Assets and file names](assets.md) |
| Files | `examples/assets/src/lib.rs`; `assets/` holds a tree as a model, its picture and a chime, made by `make-assets.py` |

### `beep`

![The example beep on screen](images/examples/beep.png)

Sound: three seconds of a 1000 Hz test tone, then notes and noises on the controller's buttons.

| | |
|---|---|
| Run | `./x pc beep --run` (a window), `./x web beep --run` (a browser), `./x ps2 beep --release --run` (a console) |
| Controls | Cross, Circle, Square, Triangle: four notes. D-pad: a thud. Left stick up and down: the pitch of a quiet hum |
| Checks | 2 on a PC (`./x pc beep --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Sounds made in code](audio.md#sounds-made-in-code) |
| Files | `examples/beep/src/lib.rs` |

### `music`

![The example music on screen](images/examples/music.png)

Music played from a file as it goes: a short tune loops and a sound effect plays over it. The file is never loaded whole.

| | |
|---|---|
| Run | `./x pc music --run` (a window), `./x web music --run` (a browser), `./x ps2 music --release --run` (a console) |
| Controls | Cross: the sound effect |
| Checks | 6 on a PC (`./x pc music --test`). The program ends when they are done |
| Console | Passed on a real PlayStation 2 |
| Guide | [Music from a file](audio.md#music-from-a-file) |
| Files | `examples/music/src/lib.rs`; `assets/` holds `tune.wav`, made by `make-tune.py`, and `stereo.wav` |

### `jukebox`

![The example jukebox on screen](images/examples/jukebox.png)

A sound playground: single sounds, a looped voice with its pitch bent, a tune sequenced in code and music from a file, with a level meter.

| | |
|---|---|
| Run | `./x pc jukebox --run` (a window), `./x web jukebox --run` (a browser), `./x ps2 jukebox --release --run` (a console) |
| Controls | Cross: the sequenced tune on and off. Triangle: the music file on and off. Circle: a thud. Square: a chirp. R1 held: the siren, its pitch on the left stick. D-pad up and down: the music's volume. In a test and on a console a script plays the first seconds. |
| Checks | 11 on a PC (`./x pc jukebox --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Sound and music](audio.md) |
| Files | `examples/jukebox/src/lib.rs`; `assets/` holds one tune, made by `make-music.py` |

### `saves`

![The example saves on screen](images/examples/saves.png)

Saved games: it writes a save, reads it back, replaces it, and checks what a missing save and a bad name report. Then two saves, one of 20,000 bytes, are written in the background while a square goes on moving. On a console the save goes to the memory card in slot 1.

| | |
|---|---|
| Run | `./x pc saves --run` (a window), `./x web saves --run` (a browser), `./x ps2 saves --release --run` (a console) |
| Controls | None: it runs by itself |
| Checks | 12 on a PC (`./x pc saves --test`). The program ends when they are done |
| Console | Passed on a real PlayStation 2 |
| Guide | [Saves](saves.md) |
| Files | `examples/saves/src/lib.rs` |

### `launches`

![The example launches on screen](images/examples/launches.png)

A save that counts: how many times the program has been started, and how many times Cross has been pressed in all those runs together. It is a typed save that still reads the older layout, written by the autosave.

| | |
|---|---|
| Run | `./x pc launches --run` (a window), `./x web launches --run` (a browser), `./x ps2 launches --release --run` (a console) |
| Controls | Cross: count a press and save. Triangle: start counting from nothing again |
| Checks | 6 on a PC (`./x pc launches --test`) |
| Console | Passed on a real PlayStation 2 before its latest change; not run there since |
| Guide | [When the save changes: versions](saves.md#when-the-save-changes-versions) |
| Files | `examples/launches/src/lib.rs` |

### `slots`

![The example slots on screen](images/examples/slots.png)

Everything a game does with saves beyond one named save: three slots listed with their summaries, one deleted, damaged saves told apart, settings in a save of their own, free space, the card's errors, a save kept in two copies so that a write cut short leaves the one before it, and an autosave with its notice.

| | |
|---|---|
| Run | `./x pc slots --run` (a window), `./x web slots --run` (a browser), `./x ps2 slots --release --run` (a console) |
| Controls | None: it runs by itself: the whole run is a script |
| Checks | 24 on a PC (`./x pc slots --test`) |
| Console | Passed on a real PlayStation 2 before its latest change (the two copies); not run there since |
| Guide | [Save slots](saves.md#step-2-save-slots) |
| Files | `examples/slots/src/lib.rs` |

### `gamepad`

The controller without Bevy: a square moved with the d-pad or the left stick. Its checks work with or without a controller plugged in.

| | |
|---|---|
| Run | `./x pc gamepad --run` (a window), `./x ps2 gamepad --release --run` (a console). Not in a browser: it has a frame loop of its own, which a web page cannot run |
| Controls | D-pad or left stick: move the square. Cross, Circle, Triangle, Square: change its colour |
| Checks | 3 on a PC (`./x pc gamepad --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Without Bevy](input.md#without-bevy) |
| Files | `examples/gamepad/src/lib.rs` |

### `echoes`

![The example echoes on screen](images/examples/echoes.png)

Sound with controls: volume groups set from a menu, a sound and music that fade, a crossfade between two tunes, and a sound that circles the listener.

| | |
|---|---|
| Run | `./x pc echoes --run` (a window), `./x web echoes --run` (a browser), `./x ps2 echoes --release --run` (a console) |
| Controls | D-pad up and down: pick a volume control. D-pad left and right: change it. Cross: the other tune. Square: the hum on and off. In a test and on a console a script plays the first seconds. |
| Checks | 18 on a PC (`./x pc echoes --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Volume controls](audio.md#volume-controls-master-music-effects-voice) |
| Files | `examples/echoes/src/lib.rs`; `assets/` holds two tunes, made by `make-tunes.py` |

### `players`

![The example players on screen](images/examples/players.png)

Two players, two controllers: each moves a square of their own. It is the example to read for a second controller, an action map, rumble, pressure, a dead zone and input played back from a recording.

| | |
|---|---|
| Run | `./x pc players --run` (a window), `./x web players --run` (a browser), `./x ps2 players --release --run` (a console) |
| Controls | Left stick or d-pad: move. Cross: hop. Circle: rumble. START: swap Cross and Triangle. A second controller is player 2. In a test and on a console a recording plays the first seconds. |
| Checks | 15 on a PC (`./x pc players --test`) |
| Console | Not run on a console yet |
| Guide | [A second controller](input.md#a-second-controller) |
| Files | `examples/players/src/lib.rs` |

### `files`

File access: it writes a file on the development machine, reads it back and compares.

| | |
|---|---|
| Run | `./x pc files --test`, `./x web files --test`, `./x ps2 files --release --test` (a console). There is no picture |
| Controls | None: it prints its lines and ends |
| Checks | 6 on a PC (`./x pc files --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Reading and writing files directly](assets.md#reading-and-writing-files-directly) |
| Files | `examples/files/src/lib.rs` |

### `motor`

Movement by components: a player and a scripted walker are both moved only by `MoveIntent`. They walk, run, jump and land (with messages counted), crouch under a beam, turn to face the way they go, and the stick is read relative to the camera.

| | |
|---|---|
| Run | `./x pc motor --run` (a window), `./x web motor --run` (a browser), `./x ps2 motor --release --run` (a console) |
| Controls | Left stick or d-pad: walk. R1 held: run. Right stick: swing the camera. Cross: jump. Circle held: crouch. In a test and on a console a recording plays the first seconds. |
| Checks | 16 on a PC (`./x pc motor --test`) |
| Console | Not run on a console yet |
| Guide | [Moving by intent](collision.md#moving-by-intent-components) |
| Files | `examples/motor/src/lib.rs` |

### `moves`

Moves that are not a walk, for characters the engine walks by a `MoveIntent`: the game gives one a velocity for a while with a component, and no system calls `Character::walk`. A player dashes, slides crouched under a beam and plunges out of a jump (`MoveOverride`); a lunger steps in and is held still for its recovery; of a pair with the same wish one has a `Momentum` and trails; a trap hits a character and a crate, and the wall stops the one whose push is carried in a `MovePush`. The engine's `CharacterState` is `Driven` exactly while an override moves a character on the ground.

| | |
|---|---|
| Run | `./x pc moves --run` (a window), `./x web moves --run` (a browser), `./x ps2 moves --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Cross: jump. Circle: dash. Square: slide. Triangle in the air: plunge. In a test and on a console a recording plays the first seconds. |
| Checks | 25 on a PC (`./x pc moves --test`) |
| Console | Not run on a console yet |
| Guide | [Moves that are not a walk](collision.md#moves-that-are-not-a-walk-a-dash-a-slide-a-plunge-a-push-momentum) |
| Files | `examples/moves/src/lib.rs` |

### `doors`

Level flow by components: two small levels with a door in each. A character walks through them and back; each door fires once and only for the `Traveller`, the phases go in order behind a fade, and the game's own Bevy `States` follow the messages. The doors come from Blender properties.

| | |
|---|---|
| Run | `./x pc doors --run` (a window), `./x web doors --run` (a browser), `./x ps2 doors --release --run` (a console) |
| Controls | Left stick or d-pad: walk. In a test and on a console a recording holds the stick forward. |
| Checks | 16 on a PC (`./x pc doors --test`) |
| Console | Not run on a console yet |
| Guide | [Level flow](levels.md) |
| Files | `examples/doors/src/lib.rs`, `examples/doors/make-assets.py` |

### `hitboxes`

Hit areas by components: a figure from Blender's pipeline whose blade hurts only between two events of its attack animation. Dummies with the rules library's `Health` stand in its arc (hit once a swing; one dies on the third, one is safe for a while after each hit), in its follow-through and behind it (both untouched). Beside it a blade turned 50 degrees a frame: its swept hit area finds a thin post that an unswept one misses.

| | |
|---|---|
| Run | `./x pc hitboxes --run` (a window), `./x web hitboxes --run` (a browser), `./x ps2 hitboxes --release --run` (a console) |
| Controls | Square: the fencer slashes. Cross: the flail swings. In a test and on a console a script swings for the first seconds. |
| Checks | 12 on a PC (`./x pc hitboxes --test`) |
| Console | Not run on a console yet |
| Guide | [Hits](hits.md) |
| Files | `examples/hitboxes/src/lib.rs`, `examples/hitboxes/make-assets.py` |

### `projectiles`

Projectiles and shots by components, in six lanes: balls launched from muzzles that stop at a target (three from a magazine of two rounds, past a friend of the muzzle's own team), go through two targets and stop at the third, stop at a wall, are lobbed over a low wall and bounce to rest; and shots that arrive at once. The game only puts a `Launch` or a `Shoot` on a muzzle and reads the messages.

| | |
|---|---|
| Run | `./x pc projectiles --run` (a window), `./x web projectiles --run` (a browser), `./x ps2 projectiles --release --run` (a console) |
| Controls | Cross: every lane fires again. In a test and on a console a script fires for the first seconds. |
| Checks | 17 on a PC (`./x pc projectiles --test`) |
| Console | Not run on a console yet |
| Guide | [Hits: projectiles](hits.md#5-projectiles) |
| Files | `examples/projectiles/src/lib.rs` |

### `reactions`

Reactions by components: dummies that thud, throw sparks from the point of the hit, blink and are pushed when a blade or a ball hits them, and are removed half a second after dying; one that reacts only to fire of 50 damage or more; a walker from Blender's pipeline whose animation events play steps and puff dust at each foot; a trigger that chimes; and things that remove themselves when their sound or delay is over. No system of the game plays a sound, starts a particle or despawns anything.

| | |
|---|---|
| Run | `./x pc reactions --run` (a window), `./x web reactions --run` (a browser), `./x ps2 reactions --release --run` (a console) |
| Controls | Square: the blade swings. Cross: the muzzles fire. In a test and on a console a script swings and fires for the first seconds. |
| Checks | 19 on a PC (`./x pc reactions --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Hits: reactions](hits.md#14-reactions-sounds-sparks-and-clean-up-by-component) |
| Files | `examples/reactions/src/lib.rs`, `examples/reactions/make-assets.py` |

### `blast`

![The example blast on screen](images/examples/blast.png)

Damage over an area, by component. A bomb on a fuse goes off among dummies standing 1 to 7 metres from it: the numbers on the screen are what each took (60, 48, 36, 24, 12 and nothing), one behind a wall is sheltered, one is pushed straight away, and the bomb's owner is not hurt. A patch burns on where it went off and hurts the dummy in it five times. A burning blade swings beside a plain one: the same hit area, with a `BlastOnHit` that sets fire off at the point of contact, so the dummy beside the one it touches is hurt too, and one with the library's `Resistance` to fire takes half. One rocket bursts on a dummy and one at a wall. Three barrels, which are boxes of the level with the rules library's `Health` and `BlastOnDeath` properties, go up one frame after the other when the first is shot.

| | |
|---|---|
| Run | `./x pc blast --run` (a window), `./x web blast --run` (a browser), `./x ps2 blast --release --run` (a console) |
| Controls | Cross: a bomb. Square: both blades swing. Circle: the rockets. Triangle: a shot at the first barrel. R1: everything whole again. In a test and on a console a script does each once in the first five seconds. |
| Checks | 26 on a PC (`./x pc blast --test`) |
| Console | Passes its 26 checks (27 December 2026) |
| Guide | [Blasts: damage over an area, and kinds of damage](blast.md) |
| Files | `examples/blast/src/lib.rs`, `examples/blast/make-assets.py` |

### `thicket`

![The example thicket on screen](images/examples/thicket.png)

A small game seen from above, whose every rule is the game's own. A gardener with five health clears a walled garden with a hoe and with thrown ember jars. The beetle's shell takes a quarter of a blow, and fire goes through it. A mossling takes fire twice; the one behind the hedge is sheltered from it. One blow at the first of three spore pods sets off the row, a frame apart, and the gardener who stands too near is hurt once and safe for the next 0.6 seconds. A dewdrop heals. The hoe passes through the scarecrow, a friend, whose rules are typed in Blender. The deathcap's burst kills the gardener, who stands at the gate again a second and a half later. The engine finds who was touched; health, kinds of damage, sides, bursting, healing and coming back are from the library beside it, `crates/rules`, and each thing in the garden is one file in `src/kinds/`.

| | |
|---|---|
| Run | `./x pc thicket --run` (a window), `./x web thicket --run` (a browser), `./x ps2 thicket --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Square: swing the hoe. Circle: throw an ember jar. (Keyboard: W A S D, C, F.) In a test and on a console a script plays it through. |
| Checks | 29 on a PC (`./x pc thicket --test`) |
| Console | Not run on a console yet |
| Guide | [Rules are yours: health, damage and death](rules.md) |
| Files | `examples/thicket/src/lib.rs`, `examples/thicket/src/kinds/`, `examples/thicket/make-assets.py`, `examples/thicket/tests/guide.rs`; the rules in `crates/rules/src/` |

### `ragdoll`

A ragdoll of points and sticks: a figure goes limp at the top of four steps, tumbles down and comes to rest, is dragged up by its head, let go, and pulled back to its feet where its animation takes over. Beside the steps a chain swings down from a pin and hangs: the same engine with other data. The body (points, sticks, a rigid trunk, one-way knees and elbows, the bones the points turn) is the game's own data.

| | |
|---|---|
| Run | `./x pc ragdoll --run` (a window), `./x web ragdoll --run` (a browser), `./x ps2 ragdoll --release --run` (a console) |
| Controls | Triangle: go limp, or get up. R2 held: take the point nearest the middle of the screen and move it with the right stick. In a test and on a console a script plays the first seconds. |
| Checks | 10 on a PC (`./x pc ragdoll --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Ragdolls, ropes and chains](collision.md#2f-ragdolls-ropes-and-chains-points-and-sticks) |
| Files | `examples/ragdoll/src/lib.rs`, `examples/ragdoll/src/rest.rs`, `examples/ragdoll/make-assets.py` |

### `states`

Animation from a state machine: the game writes what a character is doing into two enums of its own (`Move`: idle, walk, run, jump; `Upper`: relaxed or aiming) and `AnimateByState` tables play the animation that goes with each, cross-faded, the second on a layer masked to the upper body. A second figure with only the `Move` table shows what the legs must match, and a sprite's frames follow the same state through `SpriteAnimByState`. Nothing in the game calls an animation player. A third state machine has a `driven()` entry: its animation stands at a time the game writes each frame (up to the end and back down), checked bone for bone against a player set by hand; a sprite does the same with frames.

| | |
|---|---|
| Run | `./x pc states --run` (a window), `./x web states --run` (a browser), `./x ps2 states --release --run` (a console) |
| Controls | Left stick: walk. Square held: run. Cross: jump. R1 held: aim. In a test and on a console a recording holds the controller. |
| Checks | 20 on a PC (`./x pc states --test`) |
| Console | Not run on a console yet |
| Guide | [Animation from a state machine](models.md#animation-from-a-state-machine) |
| Files | `examples/states/src/lib.rs`, `examples/states/make-assets.py` |

### `actors`

Input as a component: two characters on controller ports 1 and 2 and a robot the game steers, all three through an `ActionState` and walked by `MoveFromAction`. No system reads a controller or writes a `MoveIntent`. One player has a jump buffer and the other has none; then a player is taken from its controller and handed to the other port, so one controller walks two characters.

| | |
|---|---|
| Run | `./x pc actors --run` (a window), `./x web actors --run` (a browser), `./x ps2 actors --release --run` (a console) |
| Controls | Left stick or d-pad: walk. R1 held: run. Cross: jump. Circle held: crouch. Player two needs a second controller. In a test and on a console two recordings play the first seconds. |
| Checks | 16 on a PC (`./x pc actors --test`) |
| Console | Not run on a console yet |
| Guide | [Input as a component](input.md#input-as-a-component-actionstate) |
| Files | `examples/actors/src/lib.rs` |

### `guards`

A state machine made of one component: guards with an `enum Guard { Patrol, Chase, Search, Return }`, changed only by `SightChanged` messages, a `Delay` and arriving at a post, and walked through their `MoveIntent`. They see with a `LineOfSight` (a range, a cone, a memory). Round them: a sentry that looks all round and a wall that hides the player from it, eight cameras that take turns to look, a drone that follows on a spring with a `GroundProbe` for its shadow, a crate that lies along the slope its probe found, and a 2D radar scrolled by `Follow2d`. No system of the game casts a ray or calls `walk`.

| | |
|---|---|
| Run | `./x pc guards --run` (a window), `./x web guards --run` (a browser), `./x ps2 guards --release --run` (a console) |
| Controls | Left stick or d-pad: walk. R1 held: run. In a test and on a console a recording plays the first seconds. |
| Checks | 21 on a PC (`./x pc guards --test`) |
| Console | Not run on a console yet |
| Guide | [Seeing and sensing](sight.md) |
| Files | `examples/guards/src/lib.rs` |

### `platformer`

Bodies on a tile map moved by components alone: a hero whose `Move2d` is written from the controller (a jump that is still made just after an edge, buffered before landing and as high as the button is held; planks passed from below and dropped through; a ladder), an enemy that turns at walls and at the end of its floor from its `TileContact`, a crate, a stone and a dart that never pass through a tile however fast, and a bug seen from above on a second tile map. No system of the game asks the map whether a place is free.

| | |
|---|---|
| Run | `./x pc platformer --run` (a window), `./x web platformer --run` (a browser), `./x ps2 platformer --release --run` (a console) |
| Controls | Left stick or d-pad: walk, and up and down on the ladder. Cross: jump (hold for a higher one). Down and Cross: drop through a plank. In a test and on a console a recording plays the first seconds. |
| Checks | 23 on a PC (`./x pc platformer --test`) |
| Console | Not run on a console yet |
| Guide | [A body on a tile map](2d.md#8-a-body-on-a-tile-map) |
| Files | `examples/platformer/src/lib.rs` |
### `lifecycle`

![The example lifecycle on screen](images/examples/lifecycle.png)

How a game's code runs, shown by the game itself: a tiny game with states (title, playing, paused as a sub-state, over) in which every system, state schedule, hook and observer writes a line when it runs. The screen shows the last frame in which a state changed and the frame before this one; the checks compare chosen frames with what they must be, line by line.

| | |
|---|---|
| Run | `./x pc lifecycle --run` (a window), `./x web lifecycle --run` (a browser), `./x ps2 lifecycle --release --run` (a console) |
| Controls | START: begin, pause, resume, back to the title. Cross: catch a star (three end the game). On the title, Square asks for the state the game is in with `set`, Triangle with `set_if_different`. In a test and on a console a recording presses them for the first 80 frames. |
| Checks | 35 on a PC (`./x pc lifecycle --test`) |
| Console | Not run on a console yet |
| Guide | [How a game runs](lifecycle/README.md) |
| Files | `examples/lifecycle/src/lib.rs` |
### `rope`

![The example rope on screen](images/examples/rope.png)

Ropes by component: each is one entity with a `Rope` (length, segments, what holds its ends) and an `Instances` to be drawn with. A bell rope comes from a `Rope` property in the level and sways to rest; a cable sags between a point and an entity; a rope hangs under a trolley the stick drives, is let go, lies on the floor and is pinned again; a loose rope falls over a crate and sleeps there.

| | |
|---|---|
| Run | `./x pc rope --run` (a window), `./x web rope --run` (a browser), `./x ps2 rope --release --run` (a console) |
| Controls | Left stick or d-pad: move the trolley. Cross: let the trolley's rope go, or pin it again. Circle: a gust of wind. In a test and on a console a recording plays the first seconds. |
| Checks | 18 on a PC (`./x pc rope --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Ropes, chains and cables](rope.md) |
| Files | `examples/rope/src/lib.rs`, `examples/rope/make-assets.py` |

### `bot`

![The example bot on screen](images/examples/bot.png)

The worked example of the guide "ECS and state machines". Two bots, each with its own state in a component (`enum Bot { Idle, Notice, Chase, Search }`), and three systems that are the whole machine: `decide` (the only one that changes the state), `enter` (once on entering, found with `Changed<Bot>`), `act` (every frame). A `Delay` ends the states that end by themselves, a `Spotted` message tells when a bot gives chase, and a Bevy state for the whole game (`Playing`, `Caught`) stops the machine and shows its words with `OnEnter` and `DespawnOnExit`. The guide builds it in five steps; this is the fifth.

| | |
|---|---|
| Run | `./x pc bot --run` (a window), `./x web bot --run` (a browser), `./x ps2 bot --release --run` (a console) |
| Controls | Left stick or d-pad: move. START, once caught: play again. In a test and on a console a recording plays the first 8.6 seconds. |
| Checks | 14 on a PC (`./x pc bot --test`) |
| Console | Not run on a console yet |
| Guide | [ECS and state machines](ecs-and-state-machines.md) |
| Files | `examples/bot/src/lib.rs`; `examples/bot/tests/guide.rs` holds the guide's earlier steps and its other snippets, compiled |

### `occluders`

![The example occluders on screen](images/examples/occluders.png)

Occluders: a street between two rows of tall blocks, with two yards of crates behind them. Each block is an `Occluder` by a custom property in the level; what stands wholly behind one is not drawn, and goes on moving and animating. The camera walks the street, then stops at eleven places where the same view is drawn with occlusion on and off: the two pictures are the same to the pixel, and at street level 82 % fewer triangles are drawn (2,920 instead of 15,508 over six places).

| | |
|---|---|
| Run | `./x pc occluders --run` (a window), `./x web occluders --run` (a browser), `./x ps2 occluders --release --run` (a console) |
| Controls | Left stick or d-pad: walk. Right stick: look. Cross: occlusion off and on. Triangle: up above the street and down. Square: the occluders as lines, and a line from everything left out to what hides it. R1 held: run. In a test and on a console the camera walks by itself. |
| Checks | 22 on a PC (`./x pc occluders --test`) |
| Console | Passes its 22 checks (27 December 2026), the picture the same to the pixel at all eleven places |
| Guide | [Occluders](occluders.md) |
| Files | `examples/occluders/src/lib.rs`; `assets/` holds the street and the reed, made by `make-assets.py` |

## Measuring and diagnosing

### `selftest`

Checks that the basics behave on the real console: 64-bit and 128-bit integers, hardware floats, the heap, formatting and atomics.

| | |
|---|---|
| Run | `./x pc selftest --test`, `./x web selftest --test`, `./x ps2 selftest --release --test` (a console). There is no picture |
| Controls | None: it prints its lines and ends |
| Checks | 28 on a PC (`./x pc selftest --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Writing checks](testing.md#writing-checks) |
| Files | `examples/selftest/src/lib.rs` |

### `triangle`

![The example triangle on screen](images/examples/triangle.png)

The first picture: a shaded triangle and a flat rectangle on a dark blue background. Then it reads the framebuffer back and checks pixels exactly.

| | |
|---|---|
| Run | `./x pc triangle --test`, `./x web triangle --test`, `./x ps2 triangle --release --test` (a console). With `--run` the window closes when the checks are done |
| Controls | None: it draws, checks and ends |
| Checks | 5 on a PC (`./x pc triangle --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Checking the picture](testing.md#checking-the-picture) |
| Files | `examples/triangle/src/lib.rs` |

### `ecs-bench`

How much Bevy costs on the PS2: the frame time and memory of Bevy's `App` and ECS, empty and then with 1000 and 5000 moving entities.

| | |
|---|---|
| Run | `./x pc ecs-bench --test`, `./x web ecs-bench --test`, `./x ps2 ecs-bench --release --test` (a console). There is no picture |
| Controls | None: it prints its lines and ends |
| Checks | 3 on a PC (`./x pc ecs-bench --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [What things cost](performance.md#what-things-cost) |
| Files | `examples/ecs-bench/src/lib.rs` |

### `stress`

![The example stress on screen](images/examples/stress.png)

A 3D load test: a grid of turning cubes or balls, and where each frame's time went, on screen and once a second on the output.

| | |
|---|---|
| Run | `./x pc stress --run` (a window), `./x web stress --run` (a browser), `./x ps2 stress --release --run` (a console) |
| Controls | D-pad up and down: more or fewer meshes (16 to 256). Cross: cubes or balls. Triangle: move the camera in, so that part of the grid leaves the view. In a test and on a console a script plays the first seconds. |
| Checks | 5 on a PC (`./x pc stress --test`) |
| Console | Passed on a real PlayStation 2 |
| Guide | [Measure first](performance.md#measure-first) |
| Files | `examples/stress/src/lib.rs` |

### `bigvram`

![The example bigvram on screen](images/examples/bigvram.png)

More video memory than a PS2 has, on a PC and in a browser. With 8 MB it loads seventeen textures, over 4 MB of them; with a PS2's 4 MB it loads three. Every texture is shown as a tile and read back.

| | |
|---|---|
| Run | `./x pc bigvram --test` and `./x web bigvram --test` run it with 8 MB, which its `Cargo.toml` asks for; `PS2_VRAM_MB=4 ./x pc bigvram --test` runs it as a PS2 would. `./x pc bigvram --run` and `./x web bigvram --run` show it |
| Controls | None: it runs by itself |
| Checks | 9 on a PC (`./x pc bigvram --test`) |
| Console | Not run on a console yet. There it is the 4 MB case |
| Guide | [More video memory than a PS2 has](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments) |
| Files | `examples/bigvram/src/lib.rs` |

### `vu1test`

![The example vu1test on screen](images/examples/vu1test.png)

The vector unit step by step: it runs both of the unit's programs (one white light; coloured lights) on a few triangles, compares what they wrote with the Rust reference, and checks the picture.

| | |
|---|---|
| Run | `./x pc vu1test --test`, `./x web vu1test --test`, `./x ps2 vu1test --release --test` (a console). On a PC and the web the reference is the program, so only the console run compares the two |
| Controls | None: it runs its steps and ends |
| Checks | 20 on a PC (`./x pc vu1test --test`), 28 on a console |
| Console | Passed on a real PlayStation 2 |
| Guide | [Architecture](ARCHITECTURE.md) |
| Files | `examples/vu1test/src/lib.rs` |

### `shades`

A measuring program: it draws one shaded triangle after another and writes each picture to the development machine, so that the way a real console steps colours across a triangle could be built into the software model of the graphics chip.

| | |
|---|---|
| Run | `./x ps2 shades --release --test` (a console): it writes `shade_00.raw`, `shade_01.raw` and so on, and `shades.txt`, to the development machine. On a PC the same program writes what the software model draws, into the folder it was run from |
| Controls | None: it runs by itself |
| Checks | 1, counted in the code: that every picture was written. It is a measuring program, and the sweeps of every example on a PC and on the web leave it out |
| Console | Passed on a real PlayStation 2 |
| Guide | [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised) |
| Files | `examples/shades/src/lib.rs` |

### `texels`

A measuring program: it draws textured triangles over a texture whose every point says where it is, and writes each picture to the development machine, to work out which point of a texture each pixel takes.

| | |
|---|---|
| Run | `./x ps2 texels --release --test` (a console): it writes `texel_00.raw`, `texel_01.raw` and so on, and `texels.txt`, to the development machine. On a PC the same program writes what the software model draws, into the folder it was run from |
| Controls | None: it runs by itself |
| Checks | 2, counted in the code: that every picture was written. It is a measuring program, and the sweeps of every example on a PC and on the web leave it out |
| Console | Passed on a real PlayStation 2 |
| Guide | [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised) |
| Files | `examples/texels/src/lib.rs` |

### `blends`

A measuring program for blending: it draws grids of blended pixels, reads them back and compares every one with the blend formula of the software model. Run on a console, it is the measurement that formula still needs.

| | |
|---|---|
| Run | `./x ps2 blends --release --test` (a console): it writes `blends.txt` and a `blend_<n>.raw` for each grid to the development machine. `./x pc blends --test` compares the model with itself. Not in a browser: a web page cannot write its files |
| Controls | None: it runs by itself |
| Checks | 3 on a PC (`./x pc blends --test`) |
| Console | Not run on a console yet |
| Guide | [What is not confirmed](effects.md#what-is-not-confirmed) |
| Files | `examples/blends/src/lib.rs` |

### `bilin`

A measuring program for smoothed (bilinear) textures, which the engine does not offer yet: it draws each probe smoothed and again with its texture coordinates, to be dumped from a console and fitted with `tools/fit-bilinear.py`.

| | |
|---|---|
| Run | `./x ps2 bilin --release --test` (a console): it writes `bilin.txt` and `bilin_00.raw` to `bilin_50.raw` to the development machine. `./x pc bilin --release --test` shows that the program and the model agree. Not in a browser: a web page cannot write its files |
| Controls | None: it runs by itself |
| Checks | 3 on a PC (`./x pc bilin --test`) |
| Console | Not run on a console yet |
| Guide | [What is not the same](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised) |
| Files | `examples/bilin/src/lib.rs` |

### `threads`

A diagnostic: it lists the threads alive on the console and their priorities, which decides the priority a program must run at.

| | |
|---|---|
| Run | `./x ps2 threads --release --test` (a console). On a PC and the web there are no console threads to list. There is no picture |
| Controls | None: it prints its lines and ends |
| Checks | None: it lists the threads and reports success |
| Console | Passed on a real PlayStation 2 |
| Guide | [Running tests](testing.md#running-tests) |
| Files | `examples/threads/src/lib.rs` |

### `spin`

A program that hangs on purpose: after reporting, it loops for ever. It proves that a stuck program cannot lock up the console: any other console test run after it must still work.

| | |
|---|---|
| Run | `./x ps2 spin --test` (a console), followed by any other console test. On a PC and the web it just ends |
| Controls | None |
| Checks | None: it reports success, then hangs |
| Console | Passed on a real PlayStation 2 |
| Guide | [The protocol](testing.md#the-protocol) |
| Files | `examples/spin/src/lib.rs` |

### `oops`

![The example oops on screen](images/examples/oops.png)

A program that fails on purpose, to show what each kind of failure looks like on the TV: a panic, a CPU fault, a stack overflow or running out of memory.

| | |
|---|---|
| Run | `./x ps2 oops --release --test` (a console), `./x pc oops --run` (a window), `./x web oops --run` (a browser). It draws a green rectangle and then fails |
| Controls | None |
| Checks | None: it fails on purpose, with status 101 or 102. The sweeps of every example leave it out on a PC and on the web |
| Console | Passed on a real PlayStation 2 |
| Guide | [Failures while the game runs](troubleshooting.md#failures-while-the-game-runs) |
| Files | `examples/oops/src/lib.rs`; `assets/oops.txt` names the way it fails: `panic`, `fault`, `stack` or `memory` |

### `trial-own`

![The example trial-own on screen](images/examples/trial-own.png)

The physics trial on the project's own prototype engine: a walled yard of boxes and balls, a larger ball to roll through them, and what a physics step costs.

| | |
|---|---|
| Run | `./x pc trial-own --run` (a window), `./x web trial-own --run` (a browser), `./x ps2 trial-own --release --run` (a console) |
| Controls | Left stick or d-pad: roll the ball. Cross: jump. L1 and R1: fewer or more bodies (10, 25, 50, 100). START: build the scene again. Left alone it tests itself, then plays by itself; touching the controller takes over |
| Checks | 12, counted in the code of `crates/physics-trial`: four at each of 10, 25 and 50 bodies (`./x pc trial-own --test`) |
| Console | Passed on a real PlayStation 2 (see the guide) |
| Guide | [The physics trial](physics-trial.md) |
| Files | `examples/trial-own/src/lib.rs` only says which engine; the game is `crates/physics-trial` |

### `trial-bullet`

![The example trial-bullet on screen](images/examples/trial-bullet.png)

The physics trial on `bullet-physics` 0.3.0, a Rust port of Bullet: the same yard of boxes and balls as [`trial-own`](#trial-own), with this engine behind it.

| | |
|---|---|
| Run | `./x pc trial-bullet --run` (a window), `./x web trial-bullet --run` (a browser), `./x ps2 trial-bullet --release --run` (a console) |
| Controls | The same as [`trial-own`](#trial-own) |
| Checks | 12, counted in the code of `crates/physics-trial`: four at each of 10, 25 and 50 bodies (`./x pc trial-bullet --test`) |
| Console | Passed on a real PlayStation 2 (see the guide) |
| Guide | [The physics trial](physics-trial.md) |
| Files | `examples/trial-bullet/src/lib.rs` is the engine behind the game; the game is `crates/physics-trial` |
