<h1 align="center">bevy-ps2</h1>

<p align="center"><b>Rust and <a href="https://bevyengine.org">Bevy</a> on a real PlayStation 2.</b><br>
Write a game once. Run it on the console, on a PC and in a browser, under the console's limits.</p>

<p align="center">
<a href="https://github.com/ekinbasarkomur/bevy-ps2/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/ekinbasarkomur/bevy-ps2/actions/workflows/ci.yml/badge.svg?branch=main"></a>
<a href="LICENSE"><img alt="Licence: MIT" src="https://img.shields.io/badge/licence-MIT-blue"></a>
<a href="CHANGELOG.md"><img alt="Version" src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fekinbasarkomur%2Fbevy-ps2%2Fmain%2FCargo.toml&query=%24.workspace.package.version&label=version"></a>
<img alt="Bevy 0.20" src="https://img.shields.io/badge/Bevy-0.20-232326">
<img alt="Platforms: PS2, PC, web" src="https://img.shields.io/badge/platforms-PS2%20%7C%20PC%20%7C%20web-informational">
</p>

![Pebble Rally, a 3D racing game, running on a PS2](docs/images/rally.jpg)

*Pebble Rally (`examples/rally`), captured from a PS2's video output: a small racing game
written with this project. The same code runs on a PC and in a browser.*

bevy-ps2 is a game engine for the PlayStation 2 built on Bevy's `no_std` core: Bevy's
`App`, ECS, `Time`, `Gamepad` and transforms, with this project's own renderer, scenes,
sound and saves underneath. The PC and web builds draw through a software model of the
console's graphics chip and keep its heap, stack, video memory and frame rate, so that
**what runs there runs on the console**. Levels, props and characters come straight
from Blender.

> **This project is vibe coded.** It is written by an AI coding agent (Claude) working with a
> human who sets the direction, reviews the results and owns the console. Nothing is taken on
> trust: every feature has a test that runs on a real PS2, and rendering is checked pixel for
> pixel. Read the code with that in mind, and expect rough edges.

**[Documentation](docs/README.md)** ·
[Getting started](docs/getting-started.md) ·
[Your first game](docs/first-game.md) ·
[Blender workflow](docs/BLENDER.md) ·
[Light, shadows and sky](docs/lighting.md) · [Reference](docs/reference.md) ·
[Examples](#examples) ·
[Roadmap](docs/ROADMAP.md) ·
[Changelog](CHANGELOG.md)

## Features

Every feature is explained in a chapter of [the book](docs/README.md), with the
smallest code, the example program that shows it and what happens when you change
something; [All features](docs/features.md) lists them. The last column links to the
sections.

| | PS2 | PC | Web | |
|---|:-:|:-:|:-:|---|
| Bevy `App`, ECS, `Time`, parents and `GlobalTransform` | ✅ | ✅ | ✅ | 5000 entities updated in 1.1 ms on the console; pages: [Bevy's App and ECS on the console](docs/bevy-in-brief.md#bevys-app-and-ecs-on-the-console) |
| Controller as a Bevy `Gamepad` (buttons, both sticks) | ✅ | 🔶 | ✅ | keyboard and mouse (both sticks, every button) or gamepad in a browser; the keyboard and mouse in the PC build's window; pages: [The controller](docs/input.md#the-controller), [Keyboard and mouse as the controller](docs/input.md#keyboard-and-mouse-as-the-controller) |
| Input as a component: `PlayerInput(port)` and an `ActionState` on each entity (pressed, edges, held seconds, a buffered press), filled from the action map or written by the game for guards and demos; `MoveFromAction` walks a character by its actions with no game system; nothing in a game without one | 🔶 | ✅ | ✅ | `examples/actors`, [docs/input.md](docs/input/more.md#input-as-a-component-actionstate); compiles for the console, **not run on one yet** |
| A second controller, rumble, pressure-sensitive buttons, a dead zone, an action map, recorded input for tests | ❌ | ✅ | ✅ | written, not run on a console yet; on PC the controllers are recordings, in a browser a second gamepad and its vibration; pages: [A second controller](docs/input/more.md#a-second-controller), [Rumble](docs/input/more.md#rumble), [An action map](docs/input/more.md#an-action-map), [Recorded input and games that play by themselves](docs/input/more.md#recorded-input-and-games-that-play-by-themselves) |
| 2D: quads, sprites with transparency, tint and regions, text in a built-in font | ✅ | ✅ | ✅ | pictures identical pixel for pixel on all three; pages: [Rectangles](docs/2d.md#rectangles), [Sprites](docs/2d.md#sprites), [Text](docs/2d/text.md#text) |
| 2D for whole games: mirrored sprites, sprite sheets and animation, tile maps with collision, a scrolling camera with parallax, laid-out text, fonts from a picture | 🔶 | ✅ | ✅ | `examples/tiles`, [docs/2d.md](docs/2d.md); ran on a console, the picture a pixel off in places: fixed, not run there again yet; pages: [Sprite sheets and animation](docs/2d/sheets-and-tiles.md#sprite-sheets-and-animation), [Tile maps](docs/2d/sheets-and-tiles.md#tile-maps), [A scrolling 2D camera and parallax](docs/2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax), [Fonts from a picture](docs/2d/text.md#fonts-from-a-picture) |
| Menus and HUDs (`UiPlugin`): d-pad menus with toggles, sliders and scrolling lists, nine-slice panels, bars, anchors inside the TV's safe area, fades between screens, a text box that types | 🔶 | ✅ | ✅ | `examples/screens`, [docs/ui.md](docs/ui.md); the console build compiles but has not been run on a console yet; pages: [Menus](docs/ui.md#menus), [Panels, bars and icons](docs/ui/hud.md#panels-bars-and-icons), [Anchors and the TV's safe area](docs/ui/hud.md#anchors-and-the-tvs-safe-area), [Fades between screens](docs/ui/screens.md#fades-between-screens), [Pause](docs/ui/screens.md#pause), [A text box that types](docs/ui/screens.md#a-text-box-that-types) |
| Debugging tools (`DebugPlugin`, behind the `debug` feature): lines, shapes and labels over the picture, colliders and level collision shown, a frame time overlay, a fly camera, pause, single frames and slow motion | ✅ | ✅ | ✅ | `examples/debugs`, [docs/debugging.md](docs/debugging.md); its checks pass on a console. A game that does not ask for it has none of the code; pages: [Debugging tools](docs/debugging.md#debugging-tools) |
| 3D: camera, lit meshes (flat, smooth, textured), depth buffer, clipping | ✅ | ✅ | ✅ | vertex work on the console's vector unit (VU1); pages: [3D meshes, a camera and a light](docs/models.md#3d-meshes-a-camera-and-a-light) |
| Materials: cut-out and see-through alpha, repeating textures, double-sided, unlit, vertex colours | ✅ | ✅ | ✅ | Pages: [Materials](docs/models/materials.md#materials) |
| Blend modes: rectangles, sprites and meshes added to what is behind them (glows, fire) or taken away from it (shade) | 🔶 | ✅ | ✅ | `examples/mixes`, [docs/effects.md](docs/effects.md); compiles for the console, **not run on one yet**, and the PC's arithmetic for these two modes is from the chip's documentation, not measured on a console; pages: [Blend modes: glow and shade](docs/effects/blend-modes.md#blend-modes-glow-and-shade) |
| Particles: emitters of a fixed size in 2D and 3D (a rate, bursts, one-shots), one run of rectangles each, no entity per particle | 🔶 | ✅ | ✅ | `examples/embers`, [docs/effects.md](docs/particles.md#emitters); compiles for the console, **not run on one yet**, so its times there are not known; pages: [Particles](docs/particles.md#emitters) |
| Baked light: a level's vertex colours from Blender shown as painted, texture multiplied in | ✅ | ✅ | ✅ | an Emission shader in Blender; [docs/BLENDER.md](docs/lighting.md#in-blender-an-emission-material); pages: [Baked light](docs/lighting.md#baked-light) |
| Coloured lights for what moves: three suns, sky and ground ambient; blob shadows; a sky backdrop | ✅ | ✅ | ✅ | `examples/dusk`; untextured surfaces identical pixel for pixel on console and PC; pages: [Coloured lights for what moves](docs/lighting.md#coloured-lights-for-what-moves), [Blob shadows](docs/lighting/shadows-and-sky.md#blob-shadows), [A sky](docs/lighting/shadows-and-sky.md#a-sky) |
| Fog by distance (`Fog`, `NoFog`); textures that move, for water and the like (`UvScroll`) | ❌ | ✅ | ✅ | `examples/mist`, `examples/fog`, [docs/effects.md](docs/effects.md); built for the console, **not run on one yet**: there fogged meshes go to the vector unit with two programs of their own (checked on a model of it, loaded only by a game with fog); the chip's fog arithmetic is from documentation, not measured; pages: [Fog by distance](docs/effects/fog.md#fog-by-distance), [Textures that move](docs/effects/moving-textures.md#textures-that-move) |
| A picture as the sky; a blob shadow that follows stairs and stops at a ledge; point lights for what moves (one amount of light per mesh) | 🔶 | ✅ | ✅ | `examples/lantern`, [docs/lighting.md](docs/lighting.md); compiles for the console, **not run on one yet**; pages: [A sky](docs/lighting/shadows-and-sky.md#a-sky), [Blob shadows](docs/lighting/shadows-and-sky.md#blob-shadows), [Point lights](docs/lighting.md#point-lights) |
| Scenes from Blender (glTF): objects, parents, materials, textures, camera, sun | ✅ | ✅ | ✅ | [docs/BLENDER.md](docs/BLENDER.md); pages: [Scenes from Blender](docs/blender/in-the-game.md#scenes-from-blender) |
| Animations and bones (armatures) from Blender | ✅ | ✅ | ✅ | Pages: [Animations from Blender](docs/animation.md#animations-from-blender), [Bones and skins](docs/animation/bones.md#bones-and-skins) |
| Collision from Blender: ground height and push-out | ✅ | ✅ | ✅ | Pages: [Level collision from Blender](docs/collision.md#level-collision-from-blender) |
| Rays against a level; colliders (ball, box) with layers, overlap messages; trigger volumes from Blender; a character controller | 🔶 | ✅ | ✅ | `examples/bumps`, [docs/collision.md](docs/collision.md); compiles for the console, **not run on one yet**; pages: [Rays](docs/collision.md#rays), [Colliders and layers](docs/collision/colliders-and-triggers.md#colliders-and-layers), [Trigger zones](docs/collision/colliders-and-triggers.md#trigger-zones), [The character controller](docs/characters.md#the-character-controller) |
| Ball and capsule sweeps, the nearest surface and overlaps against a level; collision counters; a lookup cell chosen by the converter | 🔶 | ✅ | ✅ | `examples/sweeps`, [docs/collision.md](docs/collision/sweeps.md#sweeps-things-that-move); compiles for the console, **not run on one yet**; pages: [Sweeps: things that move](docs/collision/sweeps.md#sweeps-things-that-move) |
| A capsule character (three sweeps a walk), crouching with a test for room to stand, a ledge guard; a follow camera that tilts, aims over the shoulder, keeps out of walls with a ball and eases with a spring; `Hidden` for an entity and all under it | 🔶 | ✅ | ✅ | `examples/walker`, [docs/collision.md](docs/characters.md#a-capsule-crouching-and-a-ledge-guard), [docs/camera.md](docs/camera.md#the-right-stick-and-keeping-out-of-walls); compiles for the console, **not run on one yet**; pages: [The character controller](docs/characters.md#the-character-controller), [A camera that follows](docs/camera.md#a-camera-that-follows), [Hiding an entity and all under it](docs/models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) |
| A body on a tile map, by components: `TileBody` (a box swept against the solid tiles, so no speed passes through one) and `Move2d` (walk, a jump with coyote time, a buffer and a height that follows the button, ladders, a drop through a plank; with no gravity, a body seen from above), `TileKinds` for one-way and ladder tiles, `TileContact` with ledges to read with `Changed`, messages for jumps, landings and bumps; any number of bodies; nothing in a game without one | 🔶 | ✅ | ✅ | `examples/platformer`, [docs/2d/bodies.md](docs/2d/bodies.md#a-body-moved-by-the-engine-tilebody); compiles for the console, **not run on one yet** |
| Characters moved by components: a `MoveIntent` (stick, run, jump, crouch, speeds) written by the game for a player or by its own logic for anyone else, walked by the engine; relative to a camera, turning to face the way it goes; a `CharacterState` to read with `Changed`, messages for jumps, landings and a ledge; nothing in a game without one | 🔶 | ✅ | ✅ | `examples/motor`, [docs/collision.md](docs/characters/intent.md#characters-moved-by-intent); compiles for the console, **not run on one yet**; pages: [Characters moved by intent](docs/characters/intent.md#characters-moved-by-intent) |
| Moves that are not a walk, for a character moved by `MoveIntent`: a velocity of the game's in place of the wish for a while (`MoveOverride`: a dash or a roll for a time, a slide that slows, a plunge until it lands, held still for an attack; removed by the engine when over), a velocity on top of it (`MovePush`: a hit's knock-back that walls stop), speed that builds up and runs out (`Momentum`); a `CharacterState::Driven` that tells the truth meanwhile; nothing in a game without one | 🔶 | ✅ | ✅ | `examples/moves`, [docs/collision.md](docs/characters/moves.md#a-velocity-in-place-of-the-wish-moveoverride); compiles for the console, **not run on one yet** |
| Sensors and following by component: `LineOfSight` (a range, a cone, the level's walls and chosen collider layers in the way, a memory, looks spread over frames) with its answer in `Seen` and a `SightChanged` message; `GroundProbe` for the ground under what is not a character; `SpringFollow` (any entity after another on a spring with a damping of choice) and `Follow2d` (a 2D camera with a dead zone, a top speed and limits); nothing in a game without them | 🔶 | ✅ | ✅ | `examples/guards`, [docs/sight.md](docs/sight.md#a-viewer-that-sees-lineofsight), [docs/sight/following.md](docs/sight/following.md#the-follow-stiffness-and-damping-properties); compiles for the console, **not run on one yet** |
| Hit queries: rays, ball sweeps, balls and capsules against colliders that say which entity they hit; the level or a collider, whichever is first; what is under the crosshair; each target once a swing; aim assist | 🔶 | ✅ | ✅ | `examples/targets`, `examples/aim`, [docs/collision.md](docs/aim.md#hit-queries-shots-and-swings); compiles for the console, **not run on one yet**; pages: [Hit queries: shots and swings](docs/aim.md#hit-queries-shots-and-swings), [Aim assist](docs/aim/assist.md#aim-assist) |
| Hit areas, damage and projectiles by components: a `Hitbox` on a blade swept between frames and switched on by animation events or by time, `Projectile`s that stop, pierce or bounce, a `Magazine` of reused rounds, shots that arrive at once, an `AimProbe`; a message for every hit; a gate of the game's asked before one is sent (`HitGate`) | 🔶 | ✅ | ✅ | `examples/hitboxes`, `examples/projectiles`, [docs/hits.md](docs/hits.md); pages: [Who can be hit](docs/hits.md#who-can-be-hit), [A hit area on a blade](docs/hits/hit-areas.md#a-hit-area-on-a-blade), [Projectiles](docs/hits/projectiles.md); compiles for the console, **not run on one yet** |
| Reactions by components: a sound (`SoundOnHit`, `SoundOnEvent` for footsteps, `SoundOnEnter` for triggers), particles from the point of a hit (`BurstOnHit`, `BurstOnEvent`), a `FlashOnHit`, and clean-up (`DespawnWhenFinished`), each for all hits or only some kinds and amounts | 🔶 | ✅ | ✅ | `examples/reactions`, [docs/hits/reactions.md](docs/hits/reactions.md#reactions-to-a-hit); its checks pass on a console |
| **Game rules, in a library beside the engine and not in it** (`crates/rules`): health with a time without harm, `Hurt` and `Died`, parts that hurt more, kinds of damage and resistance, teams, the push of a hit, a sound, particles, a blast and the clean-up at a death, healing by touch, coming back; one short file and one plugin a rule, to depend on or to copy; nothing of a rule a game does not add | 🔶 | ✅ | ✅ | `examples/thicket`, [docs/rules.md](docs/rules.md); pages: [Health and damage](docs/rules/health.md#health-and-damage), [Sides and kinds](docs/rules/sides-and-kinds.md), [Pushes and deaths](docs/rules/pushes-and-deaths.md), [docs/rules-reference.md](docs/rules-reference.md); links for the console, **not run on one yet** |
| Grab points (ledges) found by the asset converter and kept per square; a vault-or-grab check | 🔶 | ✅ | ✅ | `examples/ledges`, [docs/collision.md](docs/climbing.md#grab-points-and-vaulting); compiles for the console, **not run on one yet**; pages: [Grab points and vaulting](docs/climbing.md#grab-points-and-vaulting) |
| Climbing: hanging from a ledge, along it, up to the next one, over the top, letting go, the body on a critically damped spring (`Climb`, `Spring`); hands held to points by two-bone IK (`HandIk`) | 🔶 | ✅ | ✅ | `examples/climb`, [docs/collision.md](docs/climbing/climb.md#climbing); compiles for the console, **not run on one yet**; pages: [Climbing](docs/climbing/climb.md#climbing), [Hands on points](docs/ik.md#hands-on-points) |
| Animation layers: another animation on part of the body (a bone and all under it, or a list), in place of the pose under it or added to it, with its own time, speed and eased weight (`AnimationLayers`, `BoneMask`) | 🔶 | ✅ | ✅ | `examples/layers`, [docs/models.md](docs/animation/layers.md#animation-layers); compiles for the console, **not run on one yet**; pages: [Animation layers](docs/animation/layers.md#animation-layers) |
| Ragdolls, ropes and chains of points and sticks: any body as data (rigid and least-length sticks, a rigid trunk, one-way hinges, the bones the points turn), limp from the animated pose, dragged, pulled back into a pose; sleeps when still (`Ragdoll`) | ✅ | ✅ | ✅ | `examples/ragdoll`, [docs/collision.md](docs/collision/ragdolls.md#points-and-sticks-ragdoll); run on a console, a step of a 17-point figure takes 0.8 ms there |
| Animation from a state machine: a table from a game's own state component to animations, cross-faded when the state changes, with speed, repeat and blend time an entry, a pace the game writes, and tables that drive a masked layer (`AnimateByState<S>`); the same for sprite sheets (`SpriteAnimByState<S>`); entries whose time the game sets (`driven()`) | 🔶 | ✅ | ✅ | `examples/states`, [docs/models.md](docs/animation/states.md#animation-from-a-state-machine), [docs/2d.md](docs/animation/states.md#frames-from-a-state-machine); compiles for the console, **not run on one yet** |
| Cameras: follow (out of walls, right stick), fixed, rail, first person; shake; priorities and blends between cameras; world to screen and screen to ray | 🔶 | ✅ | ✅ | `examples/cameras`, [docs/camera.md](docs/camera.md); 17 of 20 checks passed on a console, the rest are fixed and not run there again yet. No split screen; pages: [A camera that follows](docs/camera.md#a-camera-that-follows), [Fixed cameras and cameras on a rail](docs/camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail), [A first-person camera](docs/camera/more-cameras.md#a-first-person-camera), [Camera shake](docs/camera/more-cameras.md#camera-shake), [Several cameras and glides between them](docs/camera/more-cameras.md#several-cameras-and-glides-between-them), [World to screen and screen to world](docs/camera/more-cameras.md#world-to-screen-and-screen-to-world) |
| Levels that come and go: unloading (memory and video memory come back), one call to switch, loading a part each frame behind a loading screen, named markers and templates from Blender | 🔶 | ✅ | ✅ | `examples/levels`, [docs/levels.md](docs/levels.md); compiles for the console, **not run on one yet**; pages: [Switching and unloading levels](docs/levels.md#switching-and-unloading-levels), [A loading screen](docs/levels.md#a-loading-screen), [Markers and templates](docs/levels/placing.md#markers-and-templates) |
| Large worlds: tiles loaded and given back around the player as one level (collision and ledges across the seams), objects spawned near and prop files loaded further out, props in any number of versions by distance, memory in fixed slots (`Tiles`) | 🔶 | ✅ | ✅ | `examples/fields`, `examples/streaming`, `examples/lod`, [docs/tiles.md](docs/tiles.md#a-world-in-tiles); run on a console with the files coming through the network, not from a disc yet |
| Level flow by components: a door is a trigger with a `LevelExit`, the player a `Traveller`, `PlaceAtSpawn` puts things on named spawn points; an optional fade (`LevelFade`); what is going on as `LevelPhase` and messages (`LevelLoaded`, `LevelUnloaded`, `LevelExitTaken`, `LevelPhaseChanged`) for the game's own `States` to follow | 🔶 | ✅ | ✅ | `examples/doors`, [docs/levels/flow.md](docs/levels/flow.md#level-flow-by-components-and-messages); compiles for the console, **not run on one yet** |
| Ropes, chains and cables by component: a `Rope` (length, segments, iterations, stiffness, gravity, damping) with either end free or pinned to itself, a point or another entity (`RopePin`); optional collision with the level; its points in a `RopePoints` to read and push; drawn by an `Instances` on the same entity; asleep once at rest; from Blender by the `Rope` property; nothing in a game without one | ✅ | ✅ | ✅ | `examples/rope`, [docs/rope.md](docs/rope.md#ropes-by-component); run on a console |
| Damage over an area by component: a `Blast` (radius, damage at the middle, an inner radius of whole damage, a share left at the edge, a falloff that is straight, smooth or none) hits every collider in reach once, by its distance, and says which way and how hard it pushes; applied once or again and again (a burning patch); optionally sheltered by the level's walls; set off by a hit (`BlastOnHit` beside a `Hitbox` or a `Projectile`: a burning blade, a rocket) or from any system (`Blasts::set_off`: the rules library's barrel that goes up when it dies); from Blender by properties; nothing in a game without one | ✅ | ✅ | ✅ | `examples/blast`, [docs/blast.md](docs/blast.md#a-blast-damage-round-a-point); checked on a console |
| Automatic levels of detail: the converter cuts a high-detail model to the console's budget and makes any number of coarser versions with smaller textures, by settings for the game, a kind of model or one object | 🔶 | ✅ | ✅ | `examples/auto-lod`, [docs/lod.md](docs/lod.md); done on the development machine; the example's drawing **not run on a console yet**; pages: [Automatic levels of detail](docs/lod/automatic.md#automatic-levels-of-detail) |
| Draw distance: only what is within a set distance of the camera is drawn, the rest goes on moving and animating (`DrawDistance` for the game, `DrawWithin` for one thing and what is under it, the `DrawDistance` property in Blender, the marker `OutOfDrawRange`); the converter cuts large level meshes into pieces (`DrawCell`) so the far parts of one ground are left out too | ✅ | ✅ | ✅ | `examples/draw-distance`, [docs/draw-distance.md](docs/draw-distance.md#draw-distance-only-what-is-near-is-drawn); checked on a console |
| Occluders: what stands wholly behind a large solid thing is not drawn, and goes on moving and animating (`Occluder`: a box that moves with its entity, from a mesh's bounds or given; `Occlusion` for the game: the few that cover most of the picture are used each frame; the `Occluder` property in Blender with `OccluderMargin` and `OccluderOnly`; the marker `Occluded`; debug lines from what is left out to what hides it); the picture is the same to the pixel with it on and off | ✅ | ✅ | ✅ | `examples/occluders`, [docs/occluders.md](docs/occluders.md#occluders-not-drawing-what-is-hidden); checked on a console |
| More for models: billboards, level of detail by distance with any number of meshes (from `_LOD1`, `_LOD2` ... names in Blender), two animations mixed and cross-faded, animation events, things attached to bones, many copies from one entity | 🔶 | ✅ | ✅ | `examples/extras`, [docs/models.md](docs/models.md); compiles for the console, **not run on one yet**; pages: [Billboards](docs/models/billboards-and-copies.md#billboards), [Level of detail by distance](docs/lod.md#level-of-detail-by-distance), [Mixing and cross-fading animations](docs/animation/mixing-and-events.md#mixing-and-cross-fading-animations), [Animation events](docs/animation/mixing-and-events.md#animation-events), [Things attached to bones](docs/animation/mixing-and-events.md#things-attached-to-bones), [Many copies of one mesh](docs/models/billboards-and-copies.md#many-copies-of-one-mesh) |
| Behaviour from Blender custom properties | ✅ | ✅ | ✅ | `SpawnPoint`, `Rotate`, `PropSpawn`, `ColliderMarker`, `Trigger`, and your own; pages: [Behaviour from custom properties](docs/blender-properties.md#behaviour-from-custom-properties), [Spawn points](docs/levels/placing.md#spawn-points) |
| Hits, characters, cameras, sounds, sparks and pick-ups set up in Blender alone, by properties | 🔶 | ✅ | ✅ | `examples/playground` (not run on a console yet); page: [Set up in Blender alone](docs/blender/playground.md#set-up-in-blender-alone) |
| Custom properties become components of the game's choosing (`app.property::<T>("Name")`, `FromProperty`); aim assist by property: `AimTarget` on what may be aimed at, `AimAssist` on the camera, with priority and stickiness | 🔶 | ✅ | ✅ | `examples/aim-targets`, [docs/BLENDER.md](docs/blender-properties.md#properties-that-become-components), [docs/collision.md](docs/aim/targets-by-property.md#aim-assist-by-property); compiles for the console, **not run on one yet**; pages: [Properties that become components](docs/blender-properties.md#properties-that-become-components), [Aim assist by property](docs/aim/targets-by-property.md#aim-assist-by-property) |
| A Blender workflow like an editor's: **kinds** (`impl Kind for Guard`, `app.add_kind::<Guard>()`, chosen by the property `Kind`), typed fields with defaults, copies of a prop that change their own values, `Ready` bottom-up, `Spawner` for bots, a list of it all written by every build (`assets/properties.json`), checks in the converter, and a Blender add-on with one panel for everything | 🔶 | ✅ | ✅ | `examples/workflow`, [docs/workflow/kinds.md](docs/workflow/kinds.md#kinds); compiles for the console, not run on one yet; the add-on is tested in Blender 5.1 without a window |
| Sound: 8-voice mixer, tones and noise made in code, WAV files | ✅ | ✅ | ✅ | on a PC through the sound device when run in a window; the mix can also be written to a WAV file; pages: [Sound effects](docs/audio.md#sound-effects) |
| Music played from a file as it goes | ✅ | ✅ | ✅ | Pages: [Music from a file](docs/audio/music.md#music-from-a-file) |
| Volume controls (master, music, effects, voice), fades and music crossfades, sounds placed in the world with left/right panning | 🔶 | ✅ | ✅ | `examples/echoes`, [docs/audio.md](docs/audio.md); its checks pass on a console, but nobody has listened to it there yet; a game that pans nothing is mixed for one speaker as before; pages: [Volume groups, fades and crossfades](docs/audio/volumes-and-places.md#volume-groups-fades-and-crossfades), [Sounds placed in the world](docs/audio/volumes-and-places.md#sounds-placed-in-the-world) |
| Saves by name | ✅ | ✅ | ✅ | memory card / a folder / the browser's storage; pages: [Saves](docs/saves.md#a-save-by-name) |
| Saves with a version and a checksum, save slots with summaries, settings, free space and card errors, an autosave with its notice | ✅ | ✅ | ✅ | `examples/slots`, [docs/saves.md](docs/saves.md); pages: [Save slots](docs/saves/slots-settings-autosave.md#save-slots), [Settings that are kept](docs/saves/slots-settings-autosave.md#settings-that-are-kept), [An autosave with its notice](docs/saves/slots-settings-autosave.md#an-autosave-with-its-notice) |
| Saves written in the background while the game goes on | ✅ | ✅ | ✅ | `examples/saves`, [docs/saves.md](docs/saves.md#writing-while-the-game-goes-on); on a PC and the web a file is written at once |
| Saves in two copies: a write cut short by the power leaves the save before it | 🔶 | ✅ | ✅ | `examples/slots`, [docs/saves.md](docs/saves.md#when-the-power-goes-off); **not run on a console yet** |
| Display options: PAL or NTSC chosen by the game, a clock that steps one TV frame per update (the same run every time), a picture for a 16:9 TV | 🔶 | ✅ | ✅ | `examples/display`, [docs/display.md](docs/display.md); compiles for the console, **not run on one yet**. No 480p; pages: [Display options: PAL, NTSC and 16:9](docs/display.md#display-options-pal-ntsc-and-169), [A clock that steps one TV frame](docs/display.md#a-clock-that-steps-one-tv-frame) |
| Time helpers: delays, cooldowns, tweens along Bevy's easing curves, a seeded random number generator; Bevy's `Timer` and fixed steps | 🔶 | ✅ | ✅ | [docs/time.md](docs/time.md); compiles for the console, not run on one yet; pages: [Timers, delays and cooldowns](docs/time.md#timers-delays-and-cooldowns), [Fixed steps](docs/time.md#fixed-steps), [Tweens](docs/time/tweens.md#tweens), [Random numbers that repeat](docs/time/tweens.md#random-numbers-that-repeat) |
| Assets by name: scenes, pictures (QOI, PNG, JPEG), models (OBJ), sounds, music | ✅ | ✅ | ✅ | converted by the build; pages: [Assets by name](docs/assets.md#assets-by-name) |
| Disc images for loaders such as OPL | 🔶 | | | the 0.8.0 image of Pebble Rally was played from OPL; newer images are built but not yet tried; pages: [Disc images](docs/disc-images.md#disc-images) |
| Panics, CPU faults and stack overflows reported on the TV | ✅ | ✅ | ✅ | Pages: [Crash screens](docs/troubleshooting.md#crash-screens) |
| Checks that run the same on all platforms, with exact picture comparison | ✅ | ✅ | ✅ | `PS2TEST` protocol; pages: [Checks that run the same everywhere](docs/testing.md#checks-that-run-the-same-everywhere) |
| More RAM and video memory than a PS2 has, for experiments while developing | | ✅ | ✅ | `PS2_RAM_MB`, `PS2_VRAM_MB`, `?ram=`, `?vram=`, or per game in its `Cargo.toml`; off by default, and not a console: [docs/PLATFORMS.md](docs/PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments); pages: [More memory than a PS2 has](docs/PLATFORMS.md#more-memory-than-a-ps2-has) |
| A window on the PC build | | ✅ | | `./x pc <game> --run`: the picture at 4:3, the keyboard and mouse as the controller, sound; macOS and Linux. Tests run without it; pages: [A window on the PC build](docs/PLATFORMS.md#a-window-on-the-pc-build) |

✅ works and is tested there · 🔶 partly · ❌ not yet.
"PS2" means verified on a real console (an SCPH-70004, a PAL slim model), not in an
emulator. See [Status and limits](#status-and-limits) for what is not covered.

## Quick start

You need [rustup](https://rustup.rs), Python 3 with [Pillow](https://pypi.org/project/pillow/)
(`pip install -r requirements.txt`, [in a virtual environment](docs/getting-started.md#python-packages) on macOS),
and a C linker; [Node.js](https://nodejs.org) for the web tests. Nothing else for a PC
or a browser ([full requirements](#requirements)).

```sh
git clone https://github.com/ekinbasarkomur/bevy-ps2
cd bevy-ps2
./x pc quads --test          # build an example for this machine and run its checks
./x pc rally --run           # play Pebble Rally in a window
./x web rally --run          # ... or in a browser: http://localhost:8000/?game=rally
```

The first build compiles Bevy and takes a few minutes. In the window and in the browser:
the arrow keys steer and drive, Space accelerates, Enter restarts. Every game has the
same keys: W A S D are the left stick, the mouse the right stick, the arrows the d-pad
([all of them](docs/input.md#keyboard-and-mouse)). Games that play by themselves in
their tests wait for you there; F1 lets them play. (On Linux the
window needs a few system packages: [Getting started](docs/getting-started.md#what-you-need).)

On a console, with Docker and a PlayStation 2 running
[ps2link](https://github.com/ps2dev/ps2link) on your network:

```sh
docker build -t ps2dev-local docker/        # the PS2 toolchain, once
export PS2HOSTNAME=<console address>
./x ps2 quads --release --test              # build, send, run, PASS or FAIL
./x ps2 rally --release --run               # play it on the TV
```

`./x <ps2|pc|web> <game> [--release] [--test | --run | --iso] [--report]` covers every mode.
[Getting started](docs/getting-started.md) goes through each step.

## Make your own game in five minutes

```sh
./x new mygame                     # creates games/mygame/ from a starter
./x web mygame --run               # walk around in it: http://localhost:8000/?game=mygame
```

![The starter game on a PS2](docs/images/starter-ps2.jpg)

The starter is a small place to walk around in, laid out the way a Blender game is:

```text
games/mygame/
  art/       Blender files (the starter comes with Hamlet.blend)
  assets/    what Blender exports, sorted by the prefix of each collection's name:
             levels/  collision/  props/  characters/
  src/       the game: one Rust file to begin with
```

Change `src/lib.rs` and run again; change the level in Blender, export, and run again.
When it should go on the TV:

```sh
./x ps2 mygame --release --run     # over the network link
./x ps2 mygame --release --iso     # or as a disc image
```

A game can also live in a folder and a git repository of its own, with the engine
checked out somewhere else: `./x new ~/games/mygame`, then `./x web --run` in that
folder. See [A game in its own repository](docs/own-repository.md).

[Your first game](docs/first-game.md) builds a small game on the starter step by step:
a score, a sound, a reward, the game's own automatic checks, and a change to the level
in Blender.

## What the code looks like

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_ps2::{Color, Ps2Plugin, Quad};
use bevy_transform::components::Transform;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}

fn setup(mut commands: Commands) {
    // (0, 0) is the centre of the screen, +y is up, one unit is one pixel.
    commands.spawn((
        Quad { size: Vec2::splat(64.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
```

`Ps2Plugin` runs the app once per TV frame, drives Bevy's `Time`, presents the
controllers in ports 1 and 2 as Bevy `Gamepad`s, and draws.

<table>
<tr>
<td width="50%"><img alt="Sprites, transparency and text on a PS2" src="docs/images/sprites.jpg"></td>
<td width="50%"><img alt="A scene exported from Blender, on a PS2" src="docs/images/scene-ps2.jpg"></td>
</tr>
<tr>
<td><b>2D.</b> <code>Quad</code>, <code>Sprite</code> and <code>Text</code> components; textures with transparency, tints and regions. (<code>examples/sprites</code> on the console.)</td>
<td><b>Scenes from Blender.</b> Two calls load and spawn a level with its materials, camera, sun, animations and collision. (<code>examples/scene</code> on the console.)</td>
</tr>
<tr>
<td><img alt="Lit cubes with a depth buffer on a PS2" src="docs/images/cubes.jpg"></td>
<td><img alt="Flat, smooth and textured balls and a signpost on a PS2" src="docs/images/models.jpg"></td>
</tr>
<tr>
<td><b>3D.</b> A <code>Camera3d</code>, <code>Mesh3d</code> entities and a <code>Light</code>; a 16-bit depth buffer. (<code>examples/cubes</code>: the same picture, pixel for pixel, on console, PC and web.)</td>
<td><b>Materials.</b> Flat, smooth and textured meshes, transformed and lit on the console's vector unit. (<code>examples/models</code> on the console.)</td>
</tr>
</table>

```rust
// A level from Blender, with its collision and props:
let level = scenes.load_level("Island", &mut display, &mut meshes)?;
scenes.spawn(level, &mut commands);

// Sound made in code, and music from a file:
let ping = audio.add(Sound::tone(880, 120, 200));
audio.play(ping, 255);
audio.play_music("theme.wav", true)?;

// A save on the memory card: bytes by name, or a slot with a line for the list.
saves.store("progress", &bytes)?;
saves.store_slot(0, "LEVEL 3", seconds_played, &bytes)?;
```

Every type is described, with a snippet, in the [Reference](docs/reference.md).

## Examples

Each example is one folder in `examples/`, shows one thing, and checks itself: run any
of them with `./x pc <name> --test`, `./x web <name> --run` or
`./x ps2 <name> --release --test`.

To look at all of them at once, `./x gallery --run` builds every example for the browser
and serves one site: a page of cards, and a page for each example with the game
running, its code, its files and its 3D models to turn round
([The examples' gallery](docs/gallery.md)).

To read the documentation as a web site on your own computer:

```sh
./x gallery --docs --run   # only the book: builds it in seconds, serves http://localhost:8000/docs/
./x gallery --run          # the gallery and the book together (builds every example: slower)
```

Both stay running until you press Ctrl+C. The pages are plain files in `target/gallery/`,
so any web server can host them.

Every example with a ✅ under "Console" has passed its checks on a real PlayStation 2
(PAL, SCPH-70004), run by hand over the network.

### Small complete games

| Example | What it is | Checks | Console |
|---|---|:-:|:-:|
| `rally` | **Pebble Rally**: three laps of a circuit against three computer drivers. Level, collision, props and cars from Blender | 7 | ✅ |
| `scene` | **Hamlet**: a walk-around on the Blender layout, with an animated character, a flag on bones, collision and custom properties. The starter for `./x new` | 18 | ✅ |
| `bricks` | **Lantern Wall**: a bat-and-ball game made of quads, text and generated sounds; its phases are a Bevy state, its controls actions | 7 | ✅ (before its phases became a state) |
| `forage` | **Dew Run**: a top-down collecting game; animated sprites from a sprite sheet drawn in code, a score and a clock | 10 | ✅ |
| `tiles` | **Tile Trot**: a side-scrolling scene; a tile map with collision, an animated and mirrored sprite, parallax, a HUD with wrapped, aligned and shadowed text in a font from a picture | 29 | 28 of 29; the last is fixed, not run again yet |
| `hopper` | **Pond Hop**: a 3D platform game; jumping on `Collision` by a `MoveIntent`, `SpawnPoint`, `Rotate`, pick-ups from `PropSpawn` made components by `app.property`, level restart | 12 | ✅ (before it moved by intent) |
| `gleamway` | **Gleamway**: a whole game in two levels, as a tour of the newer parts: title menu, options kept as settings, a save slot with an autosave, a character on a follow camera, glints to collect, a gate whose collision is replaced, a level change behind a fade and a loading screen, a pause menu, sound groups, a humming thing in the world, music that crossfades. Without a controller it plays itself. [docs/showcase.md](docs/showcase.md) | 33 | not yet |

![Six of the newer examples](docs/images/new-examples-pc.jpg)

*`bricks`, `forage`, `sparks`, `hopper`, `gallery` and `puppet`, as drawn by the PC
build's software model of the graphics chip. All six have since passed their checks on
a console (0.10.0); `hopper` has not been run there again since its player moved to
the engine's `Character`.*

### One feature each

| Example | What it shows | Checks | Console |
|---|---|:-:|:-:|
| `hello` | The smallest program | — | ✅ |
| `quads` | A Bevy game loop: 500 bouncing quads, a player square on the controller | 7 | ✅ |
| `sprites` | Textures, tints, transparency and text; art generated in code | 12 | ✅ |
| `pictures` | Pictures loaded from QOI files at run time, and one built into the program | 11 | ✅ |
| `bot` | The worked example of [ECS and state machines](docs/ecs-and-state-machines.md): two bots with a state each in a component (idle, notice, chase, search), three systems that are the machine (`decide`, `enter` with `Changed`, `act`), a `Delay` for the states that end by themselves, a message when a bot gives chase, and a Bevy state for the whole game (playing, caught) with `OnEnter` and `DespawnOnExit`; the script counts in seconds, so its checks hold at 50 and at 60 frames a second | 14 | not yet |
| `lifecycle` | How a game's code runs: a tiny game with states (title, playing, paused as a sub-state, over, a computed state for the menus) that writes down the order of its own systems, state schedules, hooks, observers and messages, shows it on screen and checks it frame by frame; also where the engine's tweens, `Rotate`, overlaps and drawing fall, and what a pause stops | 35 | not yet |
| `menu` | Screens as Bevy states (`bevy_state`): title, options, game, pause, with the menus of `UiPlugin` | 6 | ✅ |
| `screens` | The menu and HUD kit: a title menu, options (toggle, slider, scrolling list), a HUD anchored inside the safe area with a nine-slice panel and a health bar, pause, a text box, fades; played by a recording | 19 | not yet |
| `sparks` | A particle fountain of a few hundred small quads, with the frame's work time on screen | 6 | ✅ |
| `tweens` | Time helpers on one screen: sixteen easing curves side by side, a sequence, a delay, a cooldown on a button, fixed steps, stars placed by the seeded random number generator | 21 | not yet |
| `mixes` | Blend modes: rectangles, sprites and meshes mixed over, added to and taken away from what is behind them, every one checked against the graphics chip's blend formula | 41 | not yet |
| `display` | Display options: the frame clock (a bar that is at the same place, to the bit, in every run, and as fast at 50 Hz as at 60), and a switch from 4:3 to 16:9 with a cube that stays square and a disc that stays round on the TV | 16 | not yet |
| `embers` | Particles from the engine's `Emitter`: a fountain, a burst on demand, a one-shot, with and without a picture, in 2D and 3D behind and in front of a wall and a pane of glass; pixels read back, and the cost of 200, 500 and 1000 particles printed | 34 | not yet |
| `cubes` | 3D: lit cubes, a camera, a depth buffer, text on top | 10 | ✅ |
| `models` | Smooth shading, a textured ball, a mesh of coloured parts | 7 | ✅ |
| `bumps` | Collision: a character that walks, climbs a kerb and a ramp and jumps a gap; a trigger from the scene file that opens a door; coins taken by overlap, with layers; a watcher's line of sight and a camera kept out of walls by rays | 19 | not yet |
| `sweeps` | Collision for things that move: a ball bounced round a small level and a capsule that walks into a step and slides along a beam, each swept so it never passes through; the nearest surface, room to stand up, and the work the questions were, on screen | 12 | not yet |
| `walker` | A character and its camera for a game on foot: a capsule that crouches under a beam, climbs stairs and is held at a high ledge, slides along it; a camera that tilts with the stick, aims over the shoulder, keeps a ball's width out of walls, eases with a spring and hides the character when a wall brings it into its head; played by a recording | 15 | not yet |
| `platformer` | Bodies on a tile map moved by components alone: a hero whose `Move2d` is written from the controller (coyote time, a buffered jump, a jump as high as the button is held, planks passed from below and dropped through, a ladder), an enemy that turns at walls and ledges by the same component, a crate that falls, a stone and a dart at 800 and 600 pixels a frame that pass through nothing, and a bug in a room seen from above; jumps, landings and bumps counted from messages; played by a recording, the same on PAL and NTSC | 23 | not yet |
| `motor` | Characters moved by components alone: a player whose `MoveIntent` is written from the controller and read relative to the camera (beam, crouch, stairs, ledge, a jump off it), a patrol that walks a ramp and drops off its end and a hopper, by the same component; states seen once each through `Changed<CharacterState>`; jumps, landings and the ledge counted from messages; a `Character` without an intent left alone; played by a recording | 16 | not yet |
| `moves` | Moves that are not a walk, by components beside a `MoveIntent`: a player that dashes, slides under a beam and plunges (`MoveOverride`), a lunger that steps in and is held still for its recovery, a pair with and without `Momentum`, a character and a crate hit by the same trap, one stopped by the wall (`MovePush` from a carried `KnockOnHit`) and one not; `Driven` checked against the override on every frame; played by a recording | 25 | not yet |
| `guards` | A state machine made of one component: guards with an `enum Guard { Patrol, Chase, Search, Return }`, changed only by `SightChanged` messages, a `Delay` and arriving, moved through `MoveIntent`; a sentry that looks for a collider layer and is blinded by a wall; eight cameras that take turns to look; a drone on a spring with its shadow put on the ground by a `GroundProbe`; a crate laid along a slope; a radar scrolled by `Follow2d` with a dead zone; played by a recording | 21 | not yet |
| `targets` | Hit queries: a crosshair that finds the first thing under it, level or target; shots that skip the shooter, pass through a trigger and a friend and stop at a wall; a swing that hits the two crates in front once each and not the one behind; aim assist that draws the aim onto a target near the crosshair and leaves one further off alone; the questions' cost on screen | 16 | not yet |
| `aim` | Aim assist alone: a view turned with the right stick, five targets near and far; one outside the cone left alone, one inside drawing the view on, closer every frame and never past; one behind a wall that never pulls; the target nearest the middle or the nearest in metres, switched with a button; the assist switched off; which target helps, the turn and the stick's slow-down on screen; played by a recording | 10 | not yet |
| `aim-targets` | Aim assist by property: a range made by a script as Blender would export it, whose objects with the `AimTarget` property are targets and one without is never helped; a higher priority wins over a target nearer the middle; while the view shakes between two equal targets the camera keeps one and an entity without stickiness flips; taking `AimTarget` off a target or `AimAssist` off the camera stops the help; properties with values become the game's own components | 11 | not yet |
| `playground` | Set up in Blender alone: a yard in which no object is named in the code. A machine cuts a guard with a soft head, who blinks, sparks, groans, smokes and comes back; a hero with camera and drone; thorns, a door that chimes, a drop that heals. The text lists what the nearest object was given in Blender. 23 checks. The page: [A playground set up in Blender alone](docs/blender/playground.md) |
| `workflow` | The Blender workflow, like an editor with nodes and scripts: four kinds (`Guard`, `Crate`, `Lamp`, `Door`), one Rust type and file each, chosen in Blender by the property `Kind`, with typed fields and defaults; a prop whose root holds its copies' defaults and a copy that changes two; a reference to another object arriving as its entity; `Ready` for the copies before the level and before `LevelLoaded`; a spawner making three guards two at a time, one removed by the game; the guards' figure a character with bones, each animated by its own player; every type of field; an unknown kind reported; a second level wrong on purpose | 36 | not yet |
| `hitboxes` | Hit areas by components: a figure from Blender's pipeline whose blade hurts only between two events of its attack animation; dummies with health in its arc (hit once a swing, one dies, one is safe for a while after each hit), in its follow-through and behind it (untouched); a blade turned 50 degrees a frame whose swept hit area finds a thin post that the unswept one misses | 12 | not yet |
| `projectiles` | Projectiles and shots by components: balls launched from muzzles that stop at a target, go through two and stop at the third, stop at a wall, are lobbed over one and bounce to rest; a magazine of two rounds used in turn; shots that arrive at once; health, hurts and deaths as messages | 17 | not yet |
| `reactions` | Reactions by components: dummies that thud, throw sparks from the point of the hit, blink and are pushed when a blade or a ball hits them, and are gone half a second after dying; one that answers only fire; a walker from Blender's pipeline whose animation events play its steps and puff dust at its feet; a post that chimes when it comes by; a sound and a crate that remove themselves | 19 | ✅ |
| `ledges` | Grab points and vaulting: a character walks along a row of blocks, vaults a fence and a low block, grabs a high one, hangs and pulls itself up; the ledges found in the level drawn round it, and none on a block under a low roof | 11 | not yet |
| `climb` | Climbing: a figure grabs a shelf, lets go, grabs it again, moves along it hand over hand across two ledge pieces, reaches up and across to the top of the wall and pulls itself up; the body on a spring never passes where it hangs, the hands held to the ledge by IK | 9 | not yet |
| `ragdoll` | A ragdoll: a figure goes limp at the top of four steps, tumbles down and comes to rest, is dragged up by its head, let go, and pulled back to its feet where its animation takes over; beside it a chain swings down from a pin and hangs. Sticks within 1 % and bones on their points at rest, no point in the level | 10 | ✅ |
| `cameras` | Cameras: one that follows a character and comes forward rather than look through a wall, one that watches from a corner, one on a rail, first person; a glide from one to another, a shake, a marker and a name over the character's head, a ray from the screen onto the ground | 20 | 17 of 20; the rest are fixed, not run again yet |
| `levels` | Two levels switched back and forth behind a loading screen: unloading with memory and video memory counted each time round, loading a part each frame, props placed at named markers, stale ids shown harmless | 20 | not yet |
| `fields` | A world in tiles: a runner crosses four tiles of 128 m; tiles come in and go (the sea among them) in fixed slots; no stop, fall or false ledge at a seam; objects spawned near and despawned far; a beacon loaded at 300 m, spawned at 80 m, drawn in three versions by distance without flicker | 15 | ✅ (files through the network) |
| `streaming` | One level streamed by distance: ground pieces, crates and a barrel spawned within 100 m and despawned beyond, their prop files loaded within 320 m and given back beyond, an object with its own spawn radius, memory in its slots | 10 | ✅ (files through the network) |
| `lod` | Versions by distance: a tower in four files drawn in the one for its distance, the finest not in memory when far, nothing beyond 150 m, no flicker at a switch; a `Lod` of six meshes hidden far away | 8 | not yet |
| `debugs` | The debugging tools on a small level: lines, boxes, balls, a grid and labels drawn over it, colliders and triggers shown, the frame time overlay, a camera to fly round with, pause, single frames and slow motion; worked by a recording | 41 | ✅ |
| `extras` | More for models: a field of crates that is one entity, pictures that face a camera going round them, a rock that changes to coarser meshes at 12 and 24 metres, a fish that mixes and cross-fades its animations with its tail's beats counted, a box riding on its fin | 19 | not yet |
| `doors` | Level flow by components: two small levels made by a script, a door in each (`Trigger`, `LevelExit`, `SpawnAt` properties); a character walks hall, yard, hall, yard on a recorded stick; each door fires once, a cart that is no `Traveller` sits in the doorway and nothing happens, the phases and the game's own state go in order behind a fade, the player stands on the spawn point each door names | 16 | not yet |
| `draw-distance` | Draw distance: a camera flies across a ground of 512 m and only what is within 60 m is drawn; the ground whole (drawn whole: the camera stands on it) and cut by the converter into pieces of 64, 32 and 16 m, measured without and with the distance; crates that slide and a reed that sways go on while they are not drawn; distances of an entity's own, from code and from Blender; the game's own `Hidden` kept apart; copies, billboards, shadows and particles left out | 23 | ✅ |
| `occluders` | Occluders: a street between two rows of tall blocks, each an `Occluder` by a Blender property, with yards of 588 crates, 90 copies of a bollard, two sliding crates and a swaying reed behind them; on a walk along the street everything left out is checked to be behind a block; at eleven places the picture is compared with occlusion on and off and is the same to the pixel (82 % fewer triangles at street level); nose to a wall, from above, a block the game hid, a draw distance | 22 | ✅ |
| `city` | The three distances in one small city made in Blender: eight tiles of 128 m streamed round the player (`Tiles`: load radius 228 m, spawn radius 100 m), a draw distance of 80 m with fog closing at 72 m, and each kind of thing with its own distances as a Rust file of its own (`Building`: there from 220 m, always drawn, three levels of detail made by hand, by the converter and as files of their own with each copy's distances; `Car`: there from 120 m, drawn within 40 m, driving on unseen; `Bin`: 40 m and 30 m, one copy 90 m and 70 m by its marker; `Lamp` with a glow whose distance is set in code; `Pedestrian` from a `Spawner`, bones at rest while not drawn); the ground of each tile in pieces of 64, 32 and 16 m; fog, distance and pieces changed by the d-pad with entities, meshes drawn, too far and out of view, triangles and versions counted on screen; a tour with 25 checks that also measures what is hidden behind buildings | 25 | ✅ |
| `rope` | Ropes by component: a bell rope made by a `Rope` property in the level that is pushed and sways to rest, a cable pinned to a point and to an entity that sags a metre, a rope under a trolley on a recorded stick that is let go (it falls and lies on the floor) and pinned again, a loose rope that falls over a crate and sleeps there; pins exact every frame, lengths within 8 per cent, nothing below the floor or in the crate, two equal ropes equal bit for bit, a sleeping rope asks the level nothing, a gust wakes them | 18 | ✅ |
| `blast` | Damage over an area: a bomb on a fuse among dummies 1 to 7 metres away, each taking what its distance gives (60, 48, 36, 24, 12, nothing), one sheltered by a wall, one pushed straight away, the owner unhurt; a patch that burns five times where it went off; a burning blade beside a plain one (its 10 and 12 of fire on the one it touches, 7.4 on the one beside, half on one with a `Resistance`); a rocket that bursts on a dummy and one at a wall; three barrels from Blender properties that go up a frame apart | 26 | ✅ |
| `thicket` | A small game whose every rule is the game's own, on the rules library: a gardener with five health clears a walled garden seen from above, with a hoe and thrown ember jars; a beetle whose shell takes a quarter of a blow, mosslings that take fire twice, one of them sheltered by a hedge; spore pods that burst when they die, a frame apart; a dewdrop that heals; a scarecrow on the gardener's side, set up in Blender alone; dying, and coming back at the gate | 29 | not yet |
| `auto-lod` | Automatic levels of detail: a statue of 20,160 triangles made by a script, cut by the converter to 2,000 triangles and three coarser versions with textures of 128, 64 and 32 pixels, and a column whose version made by hand is kept; both slide away and back, switching at their distances | 8 | not yet |
| `dusk` | A yard at dusk from Blender: light baked into the level's vertex colours, two coloured suns and a sky-and-ground ambient on what moves, blob shadows on the floor under it, a sky that follows the horizon | 23 | ✅ |
| `mist` | Fog by distance and a moving texture: posts receding into mist that joins the sky's horizon, a beacon the fog leaves alone, a pond whose texture slides; the checksum it prints is the software model's | 17 | not yet |
| `surfaces` | Surfaces set in Blender: a level whose objects carry the custom properties `Blend` (add, subtract), `ScrollU`, `ScrollV` and `NoFog`; a glowing pane and a shade pane on a wall, water that flows, and a far post the fog leaves alone | 21 | not yet |
| `fullcolour` | One smooth picture twice: as `.full.png`, which keeps every colour (64 KB of video memory), and as an ordinary `.png`, reduced to a palette of at most 255 colours (17 KB) | 12 | not yet |
| `grabs` | Grab points by property: a yard from Blender whose collision objects say which edges can be grabbed; a block's top edges are grab points unless it says `NoGrab`, a plank of one face has none unless it says `Ledge`; the edges found are drawn as yellow bars | 15 | not yet |
| `lod-props` | Level-of-detail settings as custom properties of an object: four identical urns of 4,032 triangles, each made into something else by `LodTopTriangles`, `LodTopTexture`, `LodLevels` with `LodTextures` and `LodColours`, or `NoAutoLod` | 12 | not yet |
| `fog` | Fog over a world-sized view on the vector unit: blocks out to 100 metres in a fog from 45 to 95 metres, then a thick one from 10 to 40 in another colour, then none, then under coloured lights; each block's colour checked against the chip's mix; the checksum it prints is the software model's | 11 | not yet |
| `lantern` | A night walk made in code: a picture as the sky that slides as the camera turns, a shadow that is cut off at a ledge and goes down stairs in pieces, a lantern that lights the crate beside it | 24 | not yet |
| `gallery` | Five props from Blender on a turning stand: vertex colours, a texture, several materials, see-through glass, a cut-out; props loaded and swapped by hand | 12 | ✅ |
| `puppet` | A character on bones: a fish bent by a five-bone armature, three animations, speed and pause | 10 | ✅ |
| `feet` | Feet on the ground: a character on stairs and a slope, each foot put on the floor under it by two-bone IK, the hips lowered, the knees bending forwards | 11 | not yet |
| `layers` | Animation layers: nine copies of one figure, the legs walking while a layer holds an aim on the upper body, walking alone, a layer at weight 0, the aim alone, and a breath added on top; three more that lose their layer and must be the walk alone again; the bones compared every frame | 10 | not yet |
| `states` | Animation from a state machine: a figure whose `Move` state (idle, walk, run, jump) and `Upper` state (relaxed, aim) are written from the controller, with tables that play, cross-fade and layer the animations; a twin to compare its bones with; a sprite on the same state; a figure and a sprite whose clip stands at a time the game writes (`driven()`), compared bone for bone with a player set by hand; played by a recording | 20 | not yet |
| `assets` | A model, a picture and a sound loaded from files by name | 8 | ✅ |
| `beep` | Sound: a test tone, then notes and noises on the controller | 2 | ✅ |
| `music` | Music played from a file as it goes, with a sound effect over it | 6 | ✅ |
| `jukebox` | A sound playground: tones, a looped voice with its pitch bent, a tune sequenced in code, music from a file, a level meter | 11 | ✅ |
| `saves` | A save written to the memory card and read back; two more written in the background while a square goes on moving | 12 | ✅ |
| `launches` | A save that counts how often the program was started: a typed save that still reads the older layout, written by the autosave | 6 | ✅ |
| `slots` | Three save slots listed with their summaries, one deleted, damaged saves told apart, settings in a save of their own, free space, the card's errors, a save in two copies that outlives a write cut short, an autosave with its notice | 24 | ✅ (21 before the two copies) |
| `gamepad` | The controller without Bevy: move a square with the d-pad or left stick | 3 | ✅ |
| `echoes` | Volume controls from a menu, a sound and music that fade, a crossfade between two tunes, a sound that circles the listener | 18 | ✅ |
| `actors` | Input as a component: two characters on two controller ports through `PlayerInput` and `ActionState`, and a robot whose `ActionState` the game writes, all walked by `MoveFromAction` with no system that reads a controller; a press seen for one frame, held time, a jump pressed just before landing made with a buffer and lost without; a character taken from its player and handed to the other; played by two recordings | 16 | not yet |
| `players` | Two controllers and an action map: two squares, rumble, a button swapped while playing, all driven by recorded input | 15 | not yet |
| `files` | Writes a file on the development machine and reads it back | 6 | ✅ |

### Measuring and diagnosing

| Example | What it shows | Checks | Console |
|---|---|:-:|:-:|
| `selftest` | 64/128-bit integers, hardware floats, heap, formatting, atomics | 28 | ✅ |
| `triangle` | A shaded triangle and a rectangle; reads the framebuffer back | 5 | ✅ |
| `ecs-bench` | Bevy's `App` and ECS: cost in time and memory | 3 | ✅ |
| `stress` | A 3D load test: grids of 16 to 256 turning meshes, with `FrameStats::profile` on screen and on the output | 5 | ✅ |
| `bigvram` | More video memory than a PS2 has, on a PC and in a browser: seventeen textures, over 4 MB of them, with 8 MB; three with a PS2's 4 MB. Not run on a console yet (there it is the 4 MB case) | 9 | not yet |
| `vu1test` | The vector unit step by step: both of its programs (one white light; coloured lights), their output compared with the Rust reference | 20 (28 on a console) | ✅ |
| `shades` | Shaded triangles dumped from a console, from which the graphics chip's colour stepping was worked out | 1 | ✅ |
| `texels` | Textured triangles over a texture that says where each of its points is, dumped from a console to work out which point each pixel takes | 2 | ✅ |
| `blends` | Grids of blended pixels read back and compared with the blend formula of the software chip: the measurement that formula still needs. Not run on a console yet | 3 | not yet |
| `bilin` | A measuring program for smoothed textures, which the engine does not have: probes drawn smoothed and with their texture coordinates, to be dumped from a console and fitted (`tools/fit-bilinear.py`). Not run on a console yet | 3 | not yet |
| `trial-own`, `trial-bullet` | The physics trial: one small game of falling crates on the engine's own physics and on Bullet, to compare what each costs ([docs/physics-trial.md](docs/physics-trial.md)) | 12 each | ✅ |
| `threads`, `spin`, `oops` | The console's threads; a program that hangs on purpose; one that panics, faults and overflows on purpose, to show the message on the TV | — | ✅ |

"Checks" is the number of checks in the example's PC run (a console run can have one
more, for timing). [Examples](docs/examples/README.md) lists them all, each with a picture and the chapter
that walks through its code; every option of `./x`, every environment variable
and every cargo feature is in
[Settings and environment variables](docs/settings.md).

`hopper`, `scene` and the starter from `./x new` now move their player with the
engine's `Character` instead of code of their own. Their checks pass unchanged on PC
and web; they have not been run on a console again since.

## Requirements

| To | You need |
|---|---|
| Build and test on a **PC** | Linux or another Unix with bash (WSL on Windows), [rustup](https://rustup.rs), a C linker (`gcc` or `clang`), Python 3. [Pillow](https://pypi.org/project/pillow/) for games with `.png`/`.jpg` pictures or textured Blender scenes; `ffmpeg` for music given as `.mp3`, `.ogg` or `.flac` |
| Play and test on the **web** | The above, a browser, and [Node.js](https://nodejs.org) 20 for `--test` |
| Build **PS2 programs** | The above and Docker, with the toolchain image built once: `docker build -t ps2dev-local docker/` |
| Run on a **real console** | A PlayStation 2 with a network adapter running [ps2link](https://github.com/ps2dev/ps2link), and [ps2client](https://github.com/ps2dev/ps2client) on your `PATH`. Or, without a network: a launcher such as wLaunchELF and a USB stick |
| Make **disc images** for a loader such as OPL | Docker (the image has `xorriso`): `./x ps2 <game> --release --iso`. See [Disc images](docs/disc-images.md) |
| Edit the **3D art** | [Blender](https://www.blender.org) 4.2 or newer. The exports are committed, so you only need it to change them |

The Rust toolchain is a pinned nightly that rustup installs by itself from
`rust-toolchain.toml`. No console development kit, BIOS file or emulator is needed.

## Platforms

| Platform | Target | How it is tested | Notes |
|---|---|---|---|
| **PlayStation 2** | `ps2-ee.json` (a custom target for the R5900 CPU), linked against PS2SDK | By hand on a real console over the network, `./x ps2 <example> --release --test` | Verified on an SCPH-70004 (PAL, slim). NTSC mode is supported; a run of every test in it is on the roadmap. Other models: untried |
| **PC** | the host (developed on Linux and macOS; CI on x86-64 Linux) | `./x pc <example> --test`, in CI, without a window | `--run` plays in a window with keyboard, mouse and sound. 64-bit pointers make it stricter than the console on memory |
| **Web** | `wasm32-unknown-unknown` | `./x web <example> --test` under Node, in CI | Playable in a browser with keyboard and mouse or gamepad. Only programs built on `Ps2Plugin` (or that run to completion) work there |

What is promised to be the same on all three, and what cannot be:
[docs/PLATFORMS.md](docs/PLATFORMS.md).

## Status and limits

Version 0.12.0, with more since ([changelog](CHANGELOG.md)). Honest edges:

- **Tests on the console are run by hand.** CI runs every example on PC and web, which
  enforce the console's limits, and builds every PS2 program. Running on a PlayStation 2
  needs a person with a console on the network; a release is only tagged after that
  run. No emulator is used. The newer examples have not had their console run yet (the
  tables above say which).
- **One console.** Everything verified on hardware was verified on one PAL slim model.
- **Speed can only be measured on the console.** The PC and web builds check
  correctness and memory, not time.
- **Textured meshes are not proven bit-exact off the console** yet. The texel a textured
  triangle shows follows the console's measured arithmetic (32 reference pictures are
  reproduced exactly), but the last bit of a texture gradient is wrong in about one
  triangle in twenty and depth across a triangle has not been measured. Rectangles,
  sprites and colour-shaded triangles are exact.
- **Disc images** are built but starting one on a console has not been verified; so far
  programs are started over ps2link.
- **Not there:** a gamepad in the PC build's window, the multitap, bilinear
  filtering, split screen, 480p, shape keys, point lights that light a level (they light
  what moves, one amount of light per mesh), Bevy's own renderer, UI and reflection-based
  features. Fog and the blend modes are written and pass on a PC and the web, but have
  not run on a console yet (the table above).
- **Memory:** 26 MiB of heap, 4 MiB of program, 128 KiB of stack, 4 MB of video memory
  (about 0.9 MB for textures in a 3D game). The PC and web builds enforce the same.
- **APIs change.** Before 1.0, minor versions may break them. The crates are not on
  crates.io.

### Measured on the console

| Measurement | Result |
|---|---|
| Empty `App::update()` | 297 µs per frame |
| 1000 / 5000 entities, one movement system | 504 µs / 1137 µs per frame (about 170 ns per entity) |
| Spawning an entity with two components | 4 µs |
| Heap: empty `App` / 5000 entities | 43 KB / 693 KB |
| `quads`: 502 entities, three systems, input, drawing | 2.8 ms per frame |
| `models`: 900 lit triangles | 2.5 ms per frame |
| `scene`: the walk-around from Blender | 3.3 ms per frame |
| `rally`: Pebble Rally | 6.6 ms per frame |
| `dusk`: a baked level, three coloured-lit things, two shadows, a sky (1108 triangles) | 4.5 ms per frame |

A frame is 20 ms at 50 Hz and 16.7 ms at 60 Hz. How to read and spend that budget:
[docs/performance.md](docs/performance.md).

## How it works

- **Compiling.** There is no official Rust target for the PS2, so `ps2-ee.json`
  describes its CPU to the compiler; cargo builds the game plus Rust's `core` and
  `alloc` for it.
- **Linking.** The PS2 GCC (in Docker) links the result with PS2SDK's start-up code and
  C libraries. A post-link step turns float routines into single FPU instructions,
  patches float compares the CPU lacks, and fails the build on any instruction the
  console cannot run.
- **Drawing.** The CPU never draws pixels: `ps2-gs` builds packets of register writes
  for the graphics chip, and a small program on the vector unit transforms and lights
  the triangles. It is written from public hardware documentation.
- **PC and web.** The same crates build there against `ps2-softgs`, a software model of
  the graphics chip that runs the same packets into 4 MB of emulated video memory.
- **Testing.** A program prints `PS2TEST status=N`; the runners turn that into an exit
  code on all three platforms. Programs read their own framebuffer back and compare
  pixels and checksums, so a picture is verified exactly, on the real machine.

```text
crates/bevy_ps2    the Bevy plugin: runner, time, input, 2D, 3D, scenes, sound, saves
crates/rules       game rules the examples share: health, death, teams; not the engine
crates/ps2-gs      the graphics chip: video mode, drawing packets, textures, VU1, readback
crates/ps2-softgs  a software model of the graphics chip, for PC and web
crates/ps2-rt      runtime: entry!, println!, heap, panic and fault screens, files, timing, tests
crates/ps2-pad     controllers          crates/ps2-audio   mixer, sounds, music, output
crates/ps2-image   QOI images           crates/ps2-sys     declarations of the PS2SDK functions in use
examples/          one folder per example        games/     your own games (./x new), or anywhere else (./x new <path>)
tools/             asset converters, link step, instruction and size checks, test runners, disc images,
                   the examples' gallery and its model viewer
web/               the page and JavaScript glue for the web build, and the gallery's pages
docs/              the guides
```

More: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Roadmap

- **0.10: the vector unit does it all, and a better picture.** The faster VU1 program,
  bit-exact shaded triangles, shared work on meshes at the edge of the view, baked
  lighting, coloured lights, blob shadows and a sky are in and have run on a console;
  blend modes, particles and fog are written and await their console run; next are
  bit-exact textured triangles.
- **0.11: a complete game.** Saves finished (slots, settings, free space and an autosave
  are written and await their console run; the console's browser is still to do), music
  on its own thread, starting without a loader, faster bones.
- **1.0: finish.** An NTSC run of every test, a soak test. (The window on the PC build
  is in.)

The full plan, with what each step is based on: [docs/ROADMAP.md](docs/ROADMAP.md).

## Contributing

Issues and pull requests are welcome, most of all reports from other console models.
[CONTRIBUTING.md](CONTRIBUTING.md) has the rules (the short version: open sources only,
the console decides, never weaken a test, say what you ran), and
[SECURITY.md](SECURITY.md) how to report a security problem.

## Acknowledgements

- [ps2-rust](https://github.com/danielnuld/ps2-rust) by Daniel Noé (MIT) showed that current
  nightly Rust can target the PS2 and link against PS2SDK. The target description, the
  hardware-float routines and the float-compare fix-up here follow its approach. If you
  want a Rust PS2 SDK without Bevy, look there first.
- [PS2SDK](https://github.com/ps2dev/ps2sdk) and the ps2dev toolchain, which every PS2
  program here links against, and [ps2link](https://github.com/ps2dev/ps2link) and
  ps2client, which carry programs to the console.
- [ps2tek](https://psi-rockin.github.io/ps2tek/), the public hardware documentation the
  graphics code is written from.
- [Bevy](https://bevyengine.org), whose `no_std` support makes this possible.
- [QOI](https://qoiformat.org), the image format, and [Blender](https://www.blender.org)
  with its glTF exporter.

## Licence

bevy-ps2 is under the [MIT licence](LICENSE).

A game built with it also contains third-party code: PS2SDK (Academic Free License),
two LGPL libraries from the ps2dev toolchain, and Rust crates under MIT, Apache-2.0 and
Zlib. [THIRD_PARTY.md](THIRD_PARTY.md) lists all of it and says what to ship or mention
when you release a game; [NOTICE.md](NOTICE.md) is the short form.

This project is not affiliated with or endorsed by Sony Interactive Entertainment or the
Bevy Foundation. It uses only open-source tools and public hardware documentation.
"PlayStation" and "PS2" are trademarks of Sony Interactive Entertainment.
