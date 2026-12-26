# Features

Every feature of the engine has a short page here: what it is, how to switch it on, the
smallest example, its settings, the Blender properties that drive it, the example
program that shows it, what it costs, and where the long guide and the reference
describe it. Start from what you want your game to do, then follow the links.

- The programs that show the features, one page each: [Examples](../examples/README.md).
- What can be set in Blender, one page each: [Properties](../properties/README.md).
- The whole story of a subject, in order: the guides in [the book's contents](../README.md).

Each page has the same sub-sections: *What it is*, *Turn it on*, *Smallest example*,
*Settings and defaults*, *Blender properties*, *Example program*, *Cost and limits*,
*Guide and reference*. The tables below are written by `tools/doc-page.py index` from
the pages; to add a feature, `tools/doc-page.py feature <name>`
([Contributing](../../CONTRIBUTING.md#docs)).

## Drawing 2D

| Feature | What it is | Example program |
|---|---|---|
| [Rectangles](quads.md) | A `Quad` is a filled rectangle in one colour, centred on its entity | [`quads`](../examples/quads.md), [`bricks`](../examples/bricks.md), [`sparks`](../examples/sparks.md) |
| [Sprites](sprites.md) | A `Sprite` is a rectangle with a picture on it, mixed over what is behind it by the picture's alpha | [`sprites`](../examples/sprites.md), [`pictures`](../examples/pictures.md), [`forage`](../examples/forage.md), [`tiles`](../examples/tiles.md) |
| [Text](text.md) | A `Text` draws words in the engine's built-in font: capitals, digits and punctuation, every character the same width | [`sprites`](../examples/sprites.md), [`bricks`](../examples/bricks.md), [`tiles`](../examples/tiles.md) |
| [Sprite sheets and animation](sprite-animation.md) | A sprite sheet is one texture with many pictures of the same size in a grid | [`forage`](../examples/forage.md), [`tiles`](../examples/tiles.md), [`extras`](../examples/extras.md) |
| [Tile maps](tile-maps.md) | A `TileMap` is a level drawn as a grid of tiles from one sprite sheet | [`tiles`](../examples/tiles.md) |
| [A scrolling 2D camera and parallax](camera-2d.md) | `Camera2d` is the point of the 2D world at the centre of the screen | [`tiles`](../examples/tiles.md), [`screens`](../examples/screens.md) |
| [Fonts from a picture](fonts.md) | The built-in font has capitals only and every character is 8 pixels wide | [`tiles`](../examples/tiles.md) |

## Drawing 3D and models

| Feature | What it is | Example program |
|---|---|---|
| [3D meshes, a camera and a light](meshes.md) | A `Mesh` is triangles in space; a `Mesh3d` draws one at its entity's place, seen through a `Camera3d` and shaded by one white `Light` | [`cubes`](../examples/cubes.md), [`models`](../examples/models.md), [`assets`](../examples/assets.md) |
| [Materials](materials.md) | How a mesh looks is set by the fields of its `Mesh3d`: a colour, a texture that repeats or stops at its edge, smooth or flat shading, cut-out or see-through alpha, both sides drawn, colours per corner, or no lighting at all | [`gallery`](../examples/gallery.md), [`scene`](../examples/scene.md), [`models`](../examples/models.md) |
| [Scenes from Blender](scenes-from-blender.md) | A level, a prop or a character is made in Blender, exported as a glTF file (`.glb`) per collection, and converted by the build into a `.scn` file the console reads without parsing | [`scene`](../examples/scene.md), [`gallery`](../examples/gallery.md), [`rally`](../examples/rally.md), [`hopper`](../examples/hopper.md) |
| [Billboards](billboards.md) | A `Billboard` is a picture with a place in the 3D world that always faces the camera: a far tree, a pickup, a puff of smoke | [`extras`](../examples/extras.md) |
| [Many copies of one mesh](instances.md) | Two ways to draw hundreds of the same thing for less than hundreds of entities. `Instances` is one entity that holds the places of all its copies, for copies that move, come and go. `Mesh::repeated` makes one mesh out of a copy at each place, for scenery that never moves | [`extras`](../examples/extras.md) |
| [Things attached to bones](bone-attachments.md) | Every bone of a character from Blender is an entity that the animations move | [`extras`](../examples/extras.md) |
| [Hiding an entity and all under it](hidden.md) | `Hidden` on an entity leaves its meshes out of the picture, and those of its children, their children and so on, until the component is removed | [`walker`](../examples/walker.md) |

## Lighting and effects

| Feature | What it is | Example program |
|---|---|---|
| [Baked light](baked-light.md) | The light a level stands in does not change, so it is worked out once in Blender and stored in the level's vertex colours | [`dusk`](../examples/dusk.md), [`lantern`](../examples/lantern.md) |
| [Coloured lights for what moves](coloured-lights.md) | The player, a ball or a door cannot be baked: they are lit while the game runs | [`dusk`](../examples/dusk.md), [`lantern`](../examples/lantern.md), [`fog`](../examples/fog.md) |
| [Blob shadows](blob-shadows.md) | A soft, round, dark patch on the ground under an entity: the cheapest shadow there is, and enough to make a moving thing sit in the world | [`dusk`](../examples/dusk.md), [`lantern`](../examples/lantern.md) |
| [A sky](sky.md) | A background behind everything 3D, in three colours: overhead, at the horizon, and below it (seen where the level ends) | [`dusk`](../examples/dusk.md), [`lantern`](../examples/lantern.md), [`mist`](../examples/mist.md) |
| [Point lights](point-lights.md) | A lantern, a torch, a fire: a light at a place that shines in all directions and fades with distance | [`lantern`](../examples/lantern.md) |
| [Fog by distance](fog.md) | The further a mesh is from the camera, the more of one colour it takes, until it is that colour and nothing else | [`fog`](../examples/fog.md), [`mist`](../examples/mist.md) |
| [Textures that move](moving-textures.md) | A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a waterfall | [`mist`](../examples/mist.md) |
| [Blend modes: glow and shade](blend-modes.md) | Something see-through is normally mixed *over* what is behind it | [`mixes`](../examples/mixes.md), [`blends`](../examples/blends.md), [`embers`](../examples/embers.md) |
| [Particles](particles.md) | Many small squares that are born, fly for a moment and die: sparks, fire, smoke, dust, the pop when something is picked up | [`embers`](../examples/embers.md), [`sparks`](../examples/sparks.md) |

## Animation

| Feature | What it is | Example program |
|---|---|---|
| [Animations from Blender](animations.md) | Every NLA track name in a Blender file becomes one animation of the scene: location, rotation and scale keys of its objects and bones | [`puppet`](../examples/puppet.md), [`scene`](../examples/scene.md), [`gallery`](../examples/gallery.md) |
| [Bones and skins](bones.md) | A mesh with an armature in Blender arrives with it | [`puppet`](../examples/puppet.md), [`scene`](../examples/scene.md), [`extras`](../examples/extras.md) |
| [Mixing and cross-fading animations](animation-blends.md) | An `AnimationPlayer` plays one animation | [`extras`](../examples/extras.md) |
| [Animation events](animation-events.md) | An event is a named moment in an animation that the game is told about: the frame a foot lands, for the footstep sound | [`extras`](../examples/extras.md) |
| [Animation layers](animation-layers.md) | A layer plays another animation on part of the body, over whatever the player plays: an aim on the upper body while the legs walk, crouch or run, without an animation for each pair | [`layers`](../examples/layers.md) |
| [Feet on the ground](foot-ik.md) | An animation is made on flat ground | [`feet`](../examples/feet.md) |
| [Hands on points](hand-ik.md) | `HandIk` does for the arms what `FootIk` does for the legs, with the points given by the game: a ledge held while climbing, the top of a wall vaulted over, a door handle | [`climb`](../examples/climb.md) |

## Collision and movement

| Feature | What it is | Example program |
|---|---|---|
| [Level collision from Blender](level-collision.md) | A level is two collections with the same name: `LVL_Yard` is what you see, `COL_Yard` what you bump into | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`bumps`](../examples/bumps.md) |
| [Rays](rays.md) | A ray asks what a straight line hits first in a level: can the guard see the player, where does a shot land, is a wall between the player and the camera | [`bumps`](../examples/bumps.md), [`cameras`](../examples/cameras.md) |
| [Sweeps: things that move](sweeps.md) | A ray is a point moving along a line; a sweep is a shape moving along a line | [`sweeps`](../examples/sweeps.md), [`walker`](../examples/walker.md) |
| [Colliders and layers](colliders.md) | A `Collider` is a ball or a box on an entity | [`bumps`](../examples/bumps.md), [`debugs`](../examples/debugs.md) |
| [Trigger zones](triggers.md) | A trigger is a place: walk in and something happens | [`bumps`](../examples/bumps.md), [`targets`](../examples/targets.md), [`debugs`](../examples/debugs.md) |
| [The character controller](character-controller.md) | `Character` is a component that walks an entity over a level's collision | [`bumps`](../examples/bumps.md), [`walker`](../examples/walker.md), [`hopper`](../examples/hopper.md) |
| [Characters moved by intent](move-intent.md) | With a `MoveIntent` on an entity the game only says what the character wants: a direction, run, jump, crouch | [`motor`](../examples/motor.md) |
| [Grab points and vaulting](grab-points.md) | A ledge (a grab point) is an edge a character can take hold of: where a floor that can be stood on meets a wall below it | [`ledges`](../examples/ledges.md), [`climb`](../examples/climb.md) |
| [Climbing](climbing.md) | Once a character hangs from a ledge, a `Climb` moves it: along the ledge hand over hand, up to a ledge above, over the top onto the floor, or off it | [`climb`](../examples/climb.md) |

## Hits and aiming

| Feature | What it is | Example program |
|---|---|---|
| [Hit queries: shots and swings](hit-queries.md) | The overlap pass knows where every collider is | [`targets`](../examples/targets.md) |
| [Aim assist](aim-assist.md) | `Assist` helps a pad aim: a target near the middle of the screen draws the aim onto itself, a share of the angle each frame, and the stick turns more slowly over it | [`aim`](../examples/aim.md), [`targets`](../examples/targets.md) |
| [Aim assist by property](aim-targets.md) | Aim assist with no list of targets anywhere | [`aim-targets`](../examples/aim-targets.md) |

## Cameras

| Feature | What it is | Example program |
|---|---|---|
| [A camera that follows](follow-camera.md) | A third-person camera: behind and above its target, looking at it, easing after it as it moves | [`cameras`](../examples/cameras.md), [`walker`](../examples/walker.md), [`motor`](../examples/motor.md) |
| [Fixed cameras and cameras on a rail](fixed-and-rail-cameras.md) | A `FixedCamera` stays where its `Transform` puts it and turns to look at its target: a camera in a corner that watches | [`cameras`](../examples/cameras.md), [`gleamway`](../examples/gleamway.md) |
| [A first-person camera](first-person-camera.md) | `FirstPerson` turns its entity to a yaw and a pitch, which a controller's right stick changes: looking around through the character's eyes | [`cameras`](../examples/cameras.md) |
| [Camera shake](camera-shake.md) | A `CameraShake` shakes the picture when something hits | [`cameras`](../examples/cameras.md), [`gleamway`](../examples/gleamway.md) |
| [Several cameras and glides between them](camera-blends.md) | With more than one `Camera3d`, the picture is drawn from the one with the highest `CameraPriority`: change a number to cut to the camera over the door and back | [`cameras`](../examples/cameras.md), [`gleamway`](../examples/gleamway.md) |
| [World to screen and screen to world](screen-points.md) | The `View` resource is the viewpoint the last frame was drawn from. `world_to_screen` turns a point of the world into 2D screen coordinates: a name over a character's head, an arrow to a goal. `screen_to_ray` is the other way round: the line into the world seen at a point of the screen, for picking with a pointer or a crosshair | [`cameras`](../examples/cameras.md), [`targets`](../examples/targets.md) |

## Levels and worlds

| Feature | What it is | Example program |
|---|---|---|
| [Switching and unloading levels](levels.md) | A game with more than one level keeps one in memory at a time | [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [A loading screen](loading-screens.md) | A level comes in a part each frame, and a frame is drawn after each part | [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [Spawn points](spawn-points.md) | A spawn point is an object of the level that says where the player starts | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [Markers and templates](markers-and-templates.md) | A level says where things are; the game decides what they are | [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [Behaviour from custom properties](custom-properties.md) | A custom property set on an object in Blender arrives on its entity in the game | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`gallery`](../examples/gallery.md) |
| [Properties that become components](properties-as-components.md) | Say once which Blender custom property becomes which component, and the engine puts that component on every object that has the property | [`aim-targets`](../examples/aim-targets.md) |

## Levels of detail

| Feature | What it is | Example program |
|---|---|---|
| [Level of detail by distance](lod.md) | A thing far away covers few pixels, so it can be drawn with fewer triangles | [`extras`](../examples/extras.md), [`auto-lod`](../examples/auto-lod.md) |
| [Automatic levels of detail](automatic-lod.md) | Give the converter a high-detail model and it makes the console's versions while the game is built: a top version cut down to a triangle budget, with its texture no larger than 256x256, and as many coarser versions as you ask for | [`auto-lod`](../examples/auto-lod.md) |

## Sound

| Feature | What it is | Example program |
|---|---|---|
| [Sound effects](sound-effects.md) | Short sounds played through a software mixer with 8 voices | [`beep`](../examples/beep.md), [`jukebox`](../examples/jukebox.md), [`assets`](../examples/assets.md), [`bricks`](../examples/bricks.md) |
| [Music from a file](music.md) | Music is not loaded: each frame the next frame's worth of samples is read from the file and added to the mix, so its length costs no memory | [`music`](../examples/music.md), [`jukebox`](../examples/jukebox.md), [`echoes`](../examples/echoes.md) |
| [Volume groups, fades and crossfades](volume-groups.md) | Every sound belongs to a group (effects, music or voice), and each group has a volume control, with a master over all of them: what an options menu shows | [`echoes`](../examples/echoes.md), [`gleamway`](../examples/gleamway.md) |
| [Sounds placed in the world](positional-sound.md) | A sound can belong to a place | [`echoes`](../examples/echoes.md), [`gleamway`](../examples/gleamway.md) |

## Input

| Feature | What it is | Example program |
|---|---|---|
| [The controller](gamepad.md) | The controller in port 1 is a Bevy `Gamepad` | [`quads`](../examples/quads.md), [`players`](../examples/players.md), [`gamepad`](../examples/gamepad.md) |
| [Keyboard and mouse as the controller](keyboard-and-mouse.md) | Games read only the controller | none yet |
| [A second controller](second-controller.md) | Each plugged-in controller is an entity with a `Gamepad` | [`players`](../examples/players.md) |
| [Rumble](rumble.md) | A controller has two motors | [`players`](../examples/players.md) |
| [An action map](action-map.md) | A game that asks "is ✕ pressed?" everywhere cannot let the player choose another button | [`players`](../examples/players.md), [`gleamway`](../examples/gleamway.md) |
| [Recorded input and games that play by themselves](recorded-input.md) | A `Recording` is what a controller did, frame by frame | [`players`](../examples/players.md), [`screens`](../examples/screens.md), [`walker`](../examples/walker.md), [`gleamway`](../examples/gleamway.md) |

## UI and text

| Feature | What it is | Example program |
|---|---|---|
| [Menus](menus.md) | A menu worked with the d-pad: a list or a grid of buttons, toggles and sliders, with a focus that moves, values that change with left and right, and lists that scroll | [`screens`](../examples/screens.md), [`menu`](../examples/menu.md), [`gleamway`](../examples/gleamway.md) |
| [Panels, bars and icons](panels-and-bars.md) | The pieces of a HUD | [`screens`](../examples/screens.md), [`gleamway`](../examples/gleamway.md) |
| [Anchors and the TV's safe area](safe-area.md) | A TV with a picture tube hides the outermost part of the picture, and a PAL picture is taller than an NTSC one | [`screens`](../examples/screens.md), [`gleamway`](../examples/gleamway.md) |
| [Fades between screens](fades.md) | The whole screen fades to a colour and back | [`screens`](../examples/screens.md), [`gleamway`](../examples/gleamway.md) |
| [Pause](pause.md) | Pausing is Bevy's own: a state that the game's systems are tied to, and the game's clock | [`screens`](../examples/screens.md), [`menu`](../examples/menu.md), [`gleamway`](../examples/gleamway.md) |
| [A text box that types](text-box.md) | Text that is typed out letter by letter, a page at a time, as in a conversation | [`screens`](../examples/screens.md), [`gleamway`](../examples/gleamway.md) |

## Time and tweens

| Feature | What it is | Example program |
|---|---|---|
| [Timers, delays and cooldowns](timers.md) | Three ways to wait | [`tweens`](../examples/tweens.md), [`gleamway`](../examples/gleamway.md) |
| [Fixed steps](fixed-steps.md) | Systems in Bevy's `FixedUpdate` schedule run at a rate of their own, not once a frame | [`tweens`](../examples/tweens.md), [`display`](../examples/display.md) |
| [Tweens](tweens.md) | A [`Tween`](../reference.md#tween) takes something from one state to another over a time: a thing slides in, grows, turns, changes colour or fades | [`tweens`](../examples/tweens.md), [`gleamway`](../examples/gleamway.md) |
| [Random numbers that repeat](random-numbers.md) | [`Rng`](../reference.md#rng) is a small seeded generator of random numbers | [`tweens`](../examples/tweens.md), [`sparks`](../examples/sparks.md), [`gleamway`](../examples/gleamway.md) |

## Saving and files

| Feature | What it is | Example program |
|---|---|---|
| [Saves](saves.md) | A save is a name and some bytes | [`saves`](../examples/saves.md), [`launches`](../examples/launches.md), [`slots`](../examples/slots.md) |
| [Save slots](save-slots.md) | Numbered saves to pick from on a load screen | [`slots`](../examples/slots.md), [`gleamway`](../examples/gleamway.md) |
| [Settings that are kept](saved-settings.md) | Volumes, an inverted camera and vibration belong to the player, not to one save slot | [`slots`](../examples/slots.md), [`gleamway`](../examples/gleamway.md) |
| [An autosave with its notice](autosave.md) | A console game that saves by itself says so first, and asks that the memory card stay in | [`slots`](../examples/slots.md), [`launches`](../examples/launches.md), [`gleamway`](../examples/gleamway.md) |
| [Assets by name](assets.md) | A game's files live in its `assets/` folder | [`assets`](../examples/assets.md), [`oops`](../examples/oops.md) |
| [Files on the development machine](host-files.md) | `ps2_rt::fs` reads and writes whole files by full path, with the device in front | [`files`](../examples/files.md) |

## Platform and tools

| Feature | What it is | Example program |
|---|---|---|
| [Bevy's App and ECS on the console](bevy-app.md) | A game is an ordinary Bevy `App`: entities, components, systems, resources, messages, `Time`, parents and `GlobalTransform` | [`quads`](../examples/quads.md), [`ecs-bench`](../examples/ecs-bench.md), [`gleamway`](../examples/gleamway.md) |
| [Display options: PAL, NTSC and 16:9](display-options.md) | Three things a game can decide about the screen: which TV standard it puts out (PAL at 50 Hz or NTSC at 60 Hz), what its clock follows, and whether the picture is drawn for a TV set to 16:9 | [`display`](../examples/display.md) |
| [A clock that steps one TV frame](frame-clock.md) | With [`Clock::Frame`](../reference.md#clock) every update moves Bevy's `Time` by exactly one TV frame: 1/50 s on a PAL screen, 1/60 s on an NTSC one | [`display`](../examples/display.md), [`motor`](../examples/motor.md), [`walker`](../examples/walker.md), [`extras`](../examples/extras.md), [`auto-lod`](../examples/auto-lod.md) |
| [Frame counters](frame-counters.md) | [`FrameStats`](../reference.md#framestats) is a resource the engine fills in every frame with counts and timings of the frame before: how long the work took, how many triangles, sprites and particles were drawn, and, in its [`Profile`](../reference.md#profile), where the time went | [`stress`](../examples/stress.md), [`quads`](../examples/quads.md), [`debugs`](../examples/debugs.md) |
| [Debugging tools](debug-tools.md) | Tools for looking into a game while it runs: lines, shapes and labels drawn over the picture; every collider and the level's collision shown at the press of a button; an overlay that says where the frame's time went; a camera to fly round the level with; and a clock that can be stopped, stepped one frame at a time and slowed down | [`debugs`](../examples/debugs.md), [`sweeps`](../examples/sweeps.md), [`ledges`](../examples/ledges.md), [`targets`](../examples/targets.md) |
| [Checks that run the same everywhere](self-checks.md) | A game can be its own test | [`selftest`](../examples/selftest.md), [`triangle`](../examples/triangle.md), [`quads`](../examples/quads.md), [`players`](../examples/players.md) |
| [Crash screens](crash-screens.md) | Every failure says what it is: a Rust panic, a CPU fault, a stack overflow, running out of memory | [`oops`](../examples/oops.md), [`spin`](../examples/spin.md) |
| [Disc images](disc-images.md) | A disc image is one file that holds the program, the sound driver and every asset, laid out like a PlayStation 2 game disc | none yet |
| [A window on the PC build](pc-window.md) | `./x pc <game> --run` opens a window that stands in for the TV and the controller: the picture at a TV's shape, the game's sound from the speakers, and the keyboard and mouse as the controller in port 1 | [`rally`](../examples/rally.md), [`gamepad`](../examples/gamepad.md) |
| [More memory than a PS2 has](extra-memory.md) | A PC or web build keeps a PlayStation 2's limits: 32 MB of memory and 4 MB of video memory | [`bigvram`](../examples/bigvram.md) |
| [Vector maths on VU0](vu0-maths.md) | The PlayStation 2 has a small helper beside its main processor that does maths on four numbers at once: vector unit 0, or VU0 | [`selftest`](../examples/selftest.md), [`puppet`](../examples/puppet.md), [`rally`](../examples/rally.md) |
