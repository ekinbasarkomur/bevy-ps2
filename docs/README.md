# The bevy-ps2 book

Everything about making a game with bevy-ps2, from the first run to a disc image.
New here? Read the first two pages in order; the rest are for looking things up.

## Start

| Page | What is in it |
|---|---|
| [Getting started](getting-started.md) | What to install, and the first run on a PC, in a browser and on a console |
| [Your first game](first-game.md) | A small game built step by step from `./x new`, with its own checks |
| [A whole small game](showcase.md) | `examples/gleamway`, a complete game of two levels: which of its functions uses which part of the engine |
| [The examples](../README.md#examples) | One program per feature, and a few small complete games |
| [The examples' gallery](gallery.md) | `./x gallery --run`: every example on one web site, running, with its code, its files and its models in 3D |

## Making a game

| Page | What is in it |
|---|---|
| [From Blender to the PS2](BLENDER.md) | The `art/` and `assets/` layout, collection prefixes, exporters, custom properties, animations, bones, budgets, common mistakes |
| [Light, shadows and sky](lighting.md) | Light baked in Blender, coloured suns and ambient for what moves, blob shadows, a sky: what to add to a game, step by step |
| [Effects](effects.md) | Glows, fire and shade (additive and subtractive blending), particles, fog by distance, water and other moving textures: what to add to a game, step by step (the new ones not run on a console yet) |
| [Collision and movement](collision.md) | Level collision from Blender, rays, colliders and layers, trigger volumes from Blender, the character controller, what it all costs |
| [Cameras](camera.md) | A camera that follows and stays out of walls, a fixed one, one on a rail, first person; a shake; several cameras and a glide between them; a name over a character's head and a ray from the screen into the world: step by step |
| [Levels and loading](levels.md) | Several levels one at a time: unloading and what the rule for it is, switching with one call, a loading screen that keeps moving, spawn points, markers and templates from Blender, cleaning up what the game spawned |
| [More for models](models.md) | Billboards, level of detail, animation blending and events, attaching to bones, many copies: step by step |
| [2D games](2d.md) | Sprite sheets and animation, mirrored sprites, tile maps with collision, a scrolling camera with parallax and a HUD, text lined up and wrapped, fonts from a picture: step by step |
| [Menus, HUDs and screens](ui.md) | Menus for the d-pad (buttons, toggles, sliders, scrolling lists), nine-slice panels, bars, anchors and the TV's safe area, fades between screens, the pause pattern, a text box that types: step by step |
| [Display options](display.md) | PAL or NTSC at the start, a clock that steps one TV frame per update (the same run every time), a 16:9 picture: step by step |
| [Debugging a running game](debugging.md) | Lines, shapes and labels drawn over the picture, colliders and level collision shown, the frame time overlay and what each bar means, a camera to fly round with, pause, single frames and slow motion; keeping it out of a release: step by step |
| [The physics trial](physics-trial.md) | One small game on three physics engines (the project's own prototype, bullet-physics, Rapier), and what each costs on a real console |
| [Reference](reference.md) | Every type of the `bevy_ps2` plugin: components, resources, what their fields mean, a snippet each |
| [Time, tweens and random numbers](time.md) | The frame's time at 50 and 60 Hz, Bevy's timers and fixed steps, delays, cooldowns, tweens along easing curves, a seeded random number generator |
| [Input](input.md) | The controllers as Bevy `Gamepad`s; which keys stand in for which buttons in a browser; a second controller, rumble, an action map, recorded input for tests |
| [Sound and music](audio.md) | Sounds made in code, WAV files, the mixer's voices, music from a file, volume controls, fades, sounds placed in the world |
| [Saves](saves.md) | The memory card, the PC's folder, the browser's storage; typed saves with versions and a checksum, save slots, settings, free space and errors, an autosave with its notice |
| [Assets and file names](assets.md) | What goes in `assets/`, what the build makes of it, how a game finds its files |

## Running, testing, shipping

| Page | What is in it |
|---|---|
| [Three platforms](PLATFORMS.md) | What is the same on PS2, PC and web, what is not, and the memory limits (`PS2_RAM_MB`, `?ram=`; `PS2_VRAM_MB`, `?vram=`) |
| [Testing a game](testing.md) | The `PS2TEST` protocol, writing checks, running them on PC, web and a console, what CI covers |
| [A game in its own repository](own-repository.md) | A game in a folder of its own, outside the engine's: creating one, how it finds the engine, upgrading |
| [Disc images and OPL](disc-images.md) | `--iso`, what is on the disc, starting it with a loader |
| [Performance](performance.md) | The frame budget, `FrameStats::profile`, what is cheap and what is dear on this console |
| [Build settings for the console](build-settings.md) | `--opt`: the console program optimised for speed (the default) or for size, what each costs on a console, building and testing a game in all of them at once |
| [Vector maths on VU0](vu0.md) | What the console's vector unit 0 is, where the engine uses it, why `Vec3A` loads and `Vec3` must be copied, `ps2_rt::vu0` for a game's own maths |
| [Troubleshooting](troubleshooting.md) | Panic and fault screens, build errors, the messages the tools print |

## How it works, and where it is going

| Page | What is in it |
|---|---|
| [Architecture](ARCHITECTURE.md) | The layers, how a PS2 build works, the vector unit, assets, video memory |
| [Roadmap](ROADMAP.md) | What is done, what comes next, known limits |
| [Changelog](../CHANGELOG.md) | Every version, with the measurements taken on a console |
| [Third-party licences](../THIRD_PARTY.md) | What a built game contains besides your code, and what to ship with it |
| [Contributing](../CONTRIBUTING.md) | Rules, commit style, the test matrix, releases |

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
