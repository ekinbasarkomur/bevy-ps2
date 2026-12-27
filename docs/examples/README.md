# Examples

An example is one folder in `examples/`: a small program that shows one thing and checks
itself. Each row below leads to the example's section in the chapter of its topic: what
it shows, a picture, how to run it, a tour of its code, what each of its checks proves,
and ideas to change. The small complete games have a page of their own.

Run any of them by name: `./x pc <name> --run` opens it in a window,
`./x pc <name> --test` runs its checks on this machine, `./x web <name> --run` serves it
to a browser, and `./x ps2 <name> --release --test` runs its checks on a console. With
`--test` the program ends with a line `PS2TEST status=N`, where N is the number of
checks that failed ([Testing a game](../testing.md)). `./x gallery --run` builds one web
site with every example running in it ([The examples' gallery](../gallery.md)).

Controls are named by the controller: Cross, Circle, Square and Triangle are the ✕, ○, □
and △ buttons. The keys and the mouse that stand in for them on a PC and in a browser
are the same for every example: see [Input](../input.md#buttons). Many examples play by
themselves at first in a test and on a console; in the window and on the web page F1
starts that
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

- What each example shows of the engine: [Features](../features.md).
- What its Blender files may say: [Properties](../properties.md).

The tables below are written by `tools/doc-page.py index` from the pages; to add an
example's page, `tools/doc-page.py example <name>`
([Contributing](../../CONTRIBUTING.md#docs)).

## Small complete games

Whole games, small: several features working together.

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`rally`](rally.md) | **Pebble Rally**: three laps of a circuit against three computer drivers | `./x pc rally --run` | <img src="../images/examples/rally.png" width="128" alt="rally"> |
| [`scene`](scene.md) | **Hamlet**: a small place to walk around in, laid out the way a Blender game is: a level, an animated character, a flag on bones, collision and custom properties | `./x pc scene --run` | <img src="../images/examples/scene.png" width="128" alt="scene"> |
| [`bricks`](bricks.md) | **Lantern Wall**: a bat-and-ball game | `./x pc bricks --run` | <img src="../images/examples/bricks.png" width="128" alt="bricks"> |
| [`forage`](forage.md) | **Dew Run**: a beetle gathers dewdrops from a lawn before the morning is over | `./x pc forage --run` | <img src="../images/examples/forage.png" width="128" alt="forage"> |
| [`tiles`](tiles.md) | **Tile Trot**: a chick walks along a meadow that is wider than the screen | `./x pc tiles --run` | <img src="../images/examples/tiles.png" width="128" alt="tiles"> |
| [`hopper`](hopper.md) | **Pond Hop**: cross a pond on stepping stones and pick up five gems on the way | `./x pc hopper --run` | <img src="../images/examples/hopper.png" width="128" alt="hopper"> |
| [`gleamway`](gleamway.md) | **Gleamway**: a whole small game in two levels | `./x pc gleamway --run` | <img src="../images/examples/gleamway.png" width="128" alt="gleamway"> |
| [`thicket`](../rules/thicket.md#the-thicket-example) | **Thicket**: a garden cleared with a hoe and thrown embers; health, shells, bursting pods and coming back are all rules of the game's own | `./x pc thicket --run` | <img src="../images/examples/thicket.png" width="128" alt="thicket"> |

## First programs

Where to begin reading.

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`hello`](../first-programs.md#the-hello-example) | The smallest program: it prints one line and reports success | `./x pc hello --run` | |
| [`quads`](../first-programs.md#the-quads-example) | A Bevy game loop: 500 bouncing quads and a square that the player steers | `./x pc quads --run` | <img src="../images/examples/quads.png" width="128" alt="quads"> |

## 2D

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`sprites`](../2d/pictures.md#the-sprites-example) | Textures and text: sprites at several sizes, tints and opacities, and the built-in font | `./x pc sprites --run` | <img src="../images/examples/sprites.png" width="128" alt="sprites"> |
| [`pictures`](../2d/pictures.md#the-pictures-example) | Pictures loaded from QOI files while the program runs, and one picture built into the program, which needs no file access at all | `./x pc pictures --run` | <img src="../images/examples/pictures.png" width="128" alt="pictures"> |
| [`fullcolour`](../2d/pictures.md#the-fullcolour-example) | One smooth picture twice: as `.full.png`, which keeps every colour, and as an ordinary `.png`, reduced to a palette. | `./x pc fullcolour --run` | |
| [`platformer`](../2d/bodies.md#the-platformer-example) | A body on a tile map, moved only by components: a hero whose Move2d is written from the controller (coyote time, a buffered jump, a jump as high as the button is held, platforms passed from below and dropped through, a ladder), an enemy that turns at walls and ledges by the same component, things that fall, and a room seen from above. | `./x pc platformer --run` | <img src="../images/examples/platformer.png" width="128" alt="platformer"> |

## 3D and models

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`cubes`](../models.md#the-cubes-example) | 3D: lit cubes, a camera and a depth buffer, with text on top | `./x pc cubes --run` | <img src="../images/examples/cubes.png" width="128" alt="cubes"> |
| [`models`](../models/materials.md#the-models-example) | Richer 3D: smooth shading, a texture wrapped around a ball, and a mesh built from differently coloured parts | `./x pc models --run` | <img src="../images/examples/models.png" width="128" alt="models"> |
| [`gallery`](gallery.md) | Five props made in Blender, shown one at a time on a turning stand: vertex colours, a texture, several materials, see-through glass and a cut-out | `./x pc gallery --run` | <img src="../images/examples/gallery.png" width="128" alt="gallery"> |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | More for models: a field of crates that is one entity, pictures that face the camera, a rock that changes to coarser meshes at 12 and 24 metres, a fish that mixes and cross-fades its animations with its tail's beats counted, and a box riding on its fin | `./x pc extras --run` | <img src="../images/examples/extras.png" width="128" alt="extras"> |
| [`auto-lod`](../lod/examples.md#the-auto-lod-example) | Automatic levels of detail: a statue of 20,160 triangles, cut by the converter to 2,000 triangles and three coarser versions with smaller textures, and a column whose version made by hand is kept | `./x pc auto-lod --run` | <img src="../images/examples/auto-lod.png" width="128" alt="auto-lod"> |
| [`lod-props`](../lod/examples.md#the-lod-props-example) | Level-of-detail settings as custom properties of an object: four identical urns of 4,032 triangles, each made into something else by LodTopTriangles, LodTopTexture, LodLevels with LodTextures and LodColours, or NoAutoLod. | `./x pc lod-props --run` | |

## Animation

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`puppet`](../animation/bones.md#the-puppet-example) | A character on bones: a lantern fish bent by a five-bone armature from Blender, with three animations to switch between, faster, slower, backwards and paused | `./x pc puppet --run` | <img src="../images/examples/puppet.png" width="128" alt="puppet"> |
| [`layers`](../animation/layers.md#the-layers-example) | Animation layers: nine copies of one figure | `./x pc layers --run` | <img src="../images/examples/layers.png" width="128" alt="layers"> |
| [`feet`](../ik.md#the-feet-example) | Feet on the ground: a character on stairs and a slope, each foot put on the floor under it, the hips lowered and the knees bending forwards | `./x pc feet --run` | <img src="../images/examples/feet.png" width="128" alt="feet"> |
| [`states`](../animation/states.md#the-states-example) | Animation from a state machine: a figure's Move and Upper states are written from the controller, and tables (AnimateByState) play, cross-fade and layer the animations; a sprite follows the same state (SpriteAnimByState). | `./x pc states --run` | <img src="../images/examples/states.png" width="128" alt="states"> |

## Collision and movement

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | What touches what: a character that walks, climbs a kerb and a ramp and jumps a gap; a trigger from the scene file that opens a door; coins taken by overlap; a watcher's line of sight; a camera kept out of walls by rays | `./x pc bumps --run` | <img src="../images/examples/bumps.png" width="128" alt="bumps"> |
| [`sweeps`](../collision/sweeps.md#the-sweeps-example) | Collision for things that move: a ball bounced round a small level and a capsule that walks into a step and slides along a beam, each swept so that it never passes through | `./x pc sweeps --run` | <img src="../images/examples/sweeps.png" width="128" alt="sweeps"> |
| [`walker`](../characters.md#the-walker-example) | A character and its camera for a game on foot: a capsule that crouches under a beam, climbs stairs and is held at a high ledge; a camera that tilts, aims over the shoulder, keeps out of walls and hides the character when a wall brings it into its head | `./x pc walker --run` | <img src="../images/examples/walker.png" width="128" alt="walker"> |
| [`motor`](../characters/intent.md#the-motor-example) | Movement by components: a player and a scripted walker are both moved only by `MoveIntent` | `./x pc motor --run` | |
| [`ledges`](../climbing.md#the-ledges-example) | Grab points and vaulting: a character walks along a row of blocks, vaults a fence and a low block, grabs a high one, hangs and pulls itself up | `./x pc ledges --run` | <img src="../images/examples/ledges.png" width="128" alt="ledges"> |
| [`climb`](../climbing/climb.md#the-climb-example) | Climbing: a figure grabs a shelf, lets go, grabs it again, moves along it hand over hand, reaches up to the top of the wall and pulls itself up | `./x pc climb --run` | <img src="../images/examples/climb.png" width="128" alt="climb"> |
| [`grabs`](../climbing.md#the-grabs-example) | Grab points by property: a yard from Blender whose collision objects say which edges can be grabbed; a block's top edges are grab points unless it says NoGrab, a plank of one face has none unless it says Ledge; the edges found are drawn as yellow bars. | `./x pc grabs --run` | |
| [`guards`](../sight/guards.md#the-guards-example) | A state machine made of one component: guards that patrol, chase, search and return, driven by SightChanged messages and a Delay and moved through MoveIntent; a sentry behind a wall, cameras that take turns to look, a drone on a spring with its shadow on the ground, a crate laid along a slope, a radar that scrolls with a dead zone. | `./x pc guards --run` | <img src="../images/examples/guards.png" width="128" alt="guards"> |
| [`moves`](../characters/moves.md#the-moves-example) | Moves that are not a walk, given to characters the engine walks: a dash, a slide under a beam, a plunge, a lunge and its recovery by MoveOverride; a hit's push that a wall stops by MovePush; a walker that takes time to reach its speed by Momentum. | `./x pc moves --run` | <img src="../images/examples/moves.png" width="128" alt="moves"> |
| [`rope`](../rope.md#the-rope-example) | Ropes by component: a bell rope made by a Blender property that sways, a cable pinned at both ends, a rope under a trolley the stick drives (let go and pinned again with a button), and a loose rope that falls over a crate and lies on the level's collision; drawn by Instances, with checks of length, pins, rest and the floor. | `./x pc rope --run` | <img src="../images/examples/rope.png" width="128" alt="rope"> |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | A ragdoll: a figure goes limp at the top of a flight of steps, tumbles down them and settles; it is dragged up by its head, let go, and pulled back into its standing pose, where the animation takes over again. The body is the game's data: points, sticks, a rigid trunk, hinged knees and elbows, and the bones the points turn. Beside it a chain of points and sticks hangs from a pin. | `./x pc ragdoll --run` | <img src="../images/examples/ragdoll.png" width="128" alt="ragdoll"> |

## Hits and aiming

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`targets`](../aim.md#the-targets-example) | Hit queries: a crosshair that finds the first thing under it; shots that skip the shooter, pass through a trigger and a friend and stop at a wall; a swing that hits the two crates in front once each; aim assist | `./x pc targets --run` | <img src="../images/examples/targets.png" width="128" alt="targets"> |
| [`aim`](../aim/assist.md#the-aim-example) | Aim assist and nothing else: a view turned with the right stick and five targets round it, one of them behind a wall | `./x pc aim --run` | <img src="../images/examples/aim.png" width="128" alt="aim"> |
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | Aim assist by property: a small range made by a script the way Blender would export it | `./x pc aim-targets --run` | |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | Hit areas by components: a figure whose blade hurts only during the cut of its attack animation (between two animation events), dummies with health in and out of its arc, one that dies and one that is safe for a while after each hit; and a blade swung so fast that only a swept hit area finds the thin post in its way. | `./x pc hitboxes --run` | <img src="../images/examples/hitboxes.png" width="128" alt="hitboxes"> |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | Projectiles and shots by components: balls launched from muzzles that stop at a target, go through three, stop at a wall, are lobbed over one and bounce; a magazine of two rounds used in turn; shots that arrive at once; health that goes down and a death. | `./x pc projectiles --run` | <img src="../images/examples/projectiles.png" width="128" alt="projectiles"> |
| [`reactions`](../hits/reactions.md#the-reactions-example) | Reactions by components: dummies that thud, throw sparks from the point of the hit, blink and are pushed when a blade or a ball hits them, and vanish a moment after dying; one that answers only fire; a walker whose animation events play its steps and puff dust at its feet; a post that chimes when it comes by; a sound and a crate that remove themselves. | `./x pc reactions --run` | <img src="../images/examples/reactions.png" width="128" alt="reactions"> |
| [`blast`](../blast/example.md#the-blast-example) | Damage over an area by components: a bomb on a fuse among dummies at measured distances (the falloff as numbers), a wall that shelters one and an owner it spares, the patch it leaves burning, a burning blade beside a plain one, a rocket that bursts on a dummy and one on a wall, and three barrels set up in Blender that set each other off a frame apart. | `./x pc blast --run` | <img src="../images/examples/blast.png" width="128" alt="blast"> |

## Levels and worlds

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`levels`](../levels/example.md#the-levels-example) | Two levels switched back and forth behind a loading screen: unloading with memory and video memory counted each time round, loading a part each frame, props placed at named markers | `./x pc levels --run` | <img src="../images/examples/levels.png" width="128" alt="levels"> |
| [`fields`](../tiles/examples.md#the-fields-example) | Field Walk: a world streamed in tiles. A runner crosses four 128 m tiles in a line; tiles load and unload around it, it walks across the seams as on one level, the ledges where tiles meet are left out, and objects are spawned near and despawned far. | `./x pc fields --run` | <img src="../images/examples/fields.png" width="128" alt="fields"> |
| [`streaming`](../tiles/examples.md#the-streaming-example) | Meadow Run: one level streamed by distance. Its objects are spawned within 100 m and despawned beyond, its props loaded within 320 m and given back beyond, nearest first, a part each frame, in fixed slots of memory. | `./x pc streaming --run` | <img src="../images/examples/streaming.png" width="128" alt="streaming"> |
| [`occluders`](../occluders.md#the-occluders-example) | Occluders: a street of tall blocks with hundreds of small things behind them; what stands wholly behind a block is not drawn, the picture is the same to the pixel with occlusion on and off, and the numbers on screen show the meshes and triangles left out. | `./x pc occluders --run` | <img src="../images/examples/occluders.png" width="128" alt="occluders"> |
| [`doors`](../levels/flow.md#the-doors-example) | Level flow by components: two small levels with a door each, a character that walks through them (LevelExit, Traveller, PlaceAtSpawn), the phases and messages of a level change, and a game state that follows them. | `./x pc doors --run` | <img src="../images/examples/doors.png" width="128" alt="doors"> |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | Draw distance: only what is within 60 m of the camera is drawn, on a 512 m ground cut into pieces by the converter; what is out of range goes on moving and animating, and the numbers on screen show the triangles saved. | `./x pc draw-distance --run` | <img src="../images/examples/draw-distance.png" width="128" alt="draw-distance"> |
| [`city`](../city.md#the-city-example) | A small city that shows the three distances at work: tiles loaded round the player, things spawned inside their spawn radius and drawn inside their draw distance. Buildings in three levels of detail, cars that drive on while nobody sees them, bins that exist only up close, each set up in Blender and built by a kind; fog, draw distance and the size of the ground's pieces change at a key press, with the counts on screen. | `./x pc city --run` | <img src="../images/examples/city.png" width="128" alt="city"> |
| [`lod`](../lod/examples.md#the-lod-example) | Tower Watch: versions by distance. A prop in four versions, each its own file, drawn in the one for its distance and loaded only near it, hidden far away; and a mesh with six versions all in memory (Lod). No flicker at a switching distance. | `./x pc lod --run` | <img src="../images/examples/lod.png" width="128" alt="lod"> |

## Cameras

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | Every kind of camera the engine has: one that follows a character and stays out of a wall, one that watches from a corner, one on a rail, first person; a glide from one to another, a shake, a marker over the character's head and a ray from the screen onto the ground | `./x pc cameras --run` | <img src="../images/examples/cameras.png" width="128" alt="cameras"> |

## Effects and lighting

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`sparks`](../particles/examples.md#the-sparks-example) | A fountain of sparks made of small quads, one entity for each spark, with the frame's work time on screen | `./x pc sparks --run` | <img src="../images/examples/sparks.png" width="128" alt="sparks"> |
| [`embers`](../particles/examples.md#the-embers-example) | Particles from the engine's `Emitter`: a fountain, a burst on demand and a one-shot, with and without a picture, in 2D and in 3D behind and in front of a wall and a pane of glass | `./x pc embers --run` | <img src="../images/examples/embers.png" width="128" alt="embers"> |
| [`mixes`](../effects/blend-modes.md#the-mixes-example) | The three ways something can be mixed with what is behind it: over it, added to it, taken away from it | `./x pc mixes --run` | <img src="../images/examples/mixes.png" width="128" alt="mixes"> |
| [`mist`](../effects/fog.md#the-mist-example) | Fog by distance and a moving texture: posts receding into mist that joins the sky's horizon, a beacon the fog leaves alone, and a pond whose texture slides | `./x pc mist --run` | <img src="../images/examples/mist.png" width="128" alt="mist"> |
| [`fog`](../effects/fog.md#the-fog-example) | Fog by distance over a world-sized view: nine blocks out to 100 metres in a fog from 45 to 95 metres, then a thick one from 10 to 40 in another colour, then none, then under coloured lights | `./x pc fog --run` | |
| [`dusk`](../lighting/examples.md#the-dusk-example) | A walled yard at dusk from Blender: light baked into the level's vertex colours, two coloured suns and a sky-and-ground ambient on what moves, blob shadows on the floor under it, and a sky | `./x pc dusk --run` | <img src="../images/examples/dusk.png" width="128" alt="dusk"> |
| [`lantern`](../lighting/examples.md#the-lantern-example) | A night walk made in code: a picture as the sky that slides as the camera turns, a shadow that is cut off at a ledge and goes down stairs in pieces, and a lantern that lights the crate beside it | `./x pc lantern --run` | <img src="../images/examples/lantern.png" width="128" alt="lantern"> |
| [`surfaces`](../effects.md#the-surfaces-example) | Surfaces set in Blender: a level whose objects carry the custom properties Blend (add, subtract), ScrollU, ScrollV and NoFog; a glowing pane and a shade pane on a wall, water that flows, and a far post the fog leaves alone. | `./x pc surfaces --run` | |

## Sound

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`beep`](../audio.md#the-beep-example) | Sound: three seconds of a 1000 Hz test tone, then notes and noises on the controller's buttons | `./x pc beep --run` | <img src="../images/examples/beep.png" width="128" alt="beep"> |
| [`music`](../audio/music.md#the-music-example) | Music played from a file as it goes: a short tune loops and a sound effect plays over it | `./x pc music --run` | <img src="../images/examples/music.png" width="128" alt="music"> |
| [`jukebox`](../audio/music.md#the-jukebox-example) | A sound playground: single sounds, a looped voice with its pitch bent, a tune sequenced in code and music from a file, with a level meter | `./x pc jukebox --run` | <img src="../images/examples/jukebox.png" width="128" alt="jukebox"> |
| [`echoes`](../audio/volumes-and-places.md#the-echoes-example) | Sound with controls: volume groups set from a menu, a sound and music that fade, a crossfade between two tunes, and a sound that circles the listener | `./x pc echoes --run` | <img src="../images/examples/echoes.png" width="128" alt="echoes"> |

## Input

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`gamepad`](../input.md#the-gamepad-example) | The controller without Bevy: a square moved with the d-pad or the left stick | `./x pc gamepad --run` | |
| [`players`](../input/more.md#the-players-example) | Two players, two controllers: each moves a square of their own | `./x pc players --run` | <img src="../images/examples/players.png" width="128" alt="players"> |
| [`actors`](../characters/intent.md#the-actors-example) | Input as a component: two characters, each driven by its own controller port through PlayerInput and ActionState, and a robot whose ActionState the game writes; all three walked by MoveFromAction with no system that reads a controller or writes a MoveIntent. A buffered jump, held time, a character handed from one player to the other. | `./x pc actors --run` | <img src="../images/examples/actors.png" width="128" alt="actors"> |

## UI

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`menu`](../ui.md#the-menu-example) | Which screen the game is on is a Bevy state: a title screen, an options screen, a game and a pause screen, with the menus of `UiPlugin` | `./x pc menu --run` | <img src="../images/examples/menu.png" width="128" alt="menu"> |
| [`screens`](../ui/screens.md#the-screens-example) | The menu and HUD kit (`UiPlugin`): a title menu, options with a toggle, a slider and a scrolling list, a HUD anchored inside the safe area with a panel and a health bar, pause, a text box that types, and fades between screens | `./x pc screens --run` | <img src="../images/examples/screens.png" width="128" alt="screens"> |

## Time, display and debugging

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`tweens`](../time/tweens.md#the-tweens-example) | Time helpers on one screen: sixteen easing curves side by side, a sequence, a delay, a cooldown on a button, fixed steps, and stars placed by the seeded random number generator | `./x pc tweens --run` | <img src="../images/examples/tweens.png" width="128" alt="tweens"> |
| [`display`](../display.md#the-display-example) | Display options: a clock that steps one TV frame per update, so a bar is at the same place in every run, and a switch from 4:3 to 16:9 with a cube that stays square and a disc that stays round on the TV | `./x pc display --run` | <img src="../images/examples/display.png" width="128" alt="display"> |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | The debugging tools: lines, boxes, balls, a grid and labels drawn over a level, colliders and triggers shown, the frame time overlay, a camera to fly round with, pause, single frames and slow motion | `./x pc debugs --run` | <img src="../images/examples/debugs.png" width="128" alt="debugs"> |

## Saving and files

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`assets`](../assets.md#the-assets-example) | A game's files: a model, a picture and a sound loaded by name while the program runs | `./x pc assets --run` | <img src="../images/examples/assets.png" width="128" alt="assets"> |
| [`saves`](../saves.md#the-saves-example) | Saved games: it writes a save, reads it back, replaces it, and checks what a missing save and a bad name report | `./x pc saves --run` | <img src="../images/examples/saves.png" width="128" alt="saves"> |
| [`launches`](../assets/files.md#the-launches-example) | A save that counts: how many times the program has been started, and how many times Cross has been pressed in all those runs together | `./x pc launches --run` | <img src="../images/examples/launches.png" width="128" alt="launches"> |
| [`slots`](../saves/slots-settings-autosave.md#the-slots-example) | Everything a game does with saves beyond one named save: three slots listed with their summaries, one deleted, damaged saves told apart, settings in a save of their own, free space, the card's errors, and an autosave with its notice | `./x pc slots --run` | <img src="../images/examples/slots.png" width="128" alt="slots"> |
| [`files`](../assets/files.md#the-files-example) | File access: it writes a file on the development machine, reads it back and compares | `./x pc files --run` | |

## Measuring and diagnosing

Programs that test the basics, measure a cost, or collect pictures from a console to make the PC's model of the graphics chip exact. Most show little on screen.

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`selftest`](../testing.md#the-selftest-example) | Checks that the basics behave on the real console: 64-bit and 128-bit integers, hardware floats, the heap, formatting and atomics | `./x pc selftest --run` | |
| [`triangle`](../measuring/pictures.md#the-triangle-example) | The first picture: a shaded triangle and a flat rectangle on a dark blue background | `./x pc triangle --run` | <img src="../images/examples/triangle.png" width="128" alt="triangle"> |
| [`vu1test`](../measuring/pictures.md#the-vu1test-example) | The vector unit step by step: it runs both of the unit's programs (one white light; coloured lights) on a few triangles, compares what they wrote with the Rust reference, and checks the picture | `./x pc vu1test --run` | <img src="../images/examples/vu1test.png" width="128" alt="vu1test"> |
| [`ecs-bench`](../measuring/time-and-memory.md#the-ecs-bench-example) | How much Bevy costs on the PS2: the frame time and memory of Bevy's `App` and ECS, empty and then with 1000 and 5000 moving entities | `./x pc ecs-bench --run` | |
| [`stress`](../measuring/time-and-memory.md#the-stress-example) | A 3D load test: a grid of turning cubes or balls, and where each frame's time went, on screen and once a second on the output | `./x pc stress --run` | <img src="../images/examples/stress.png" width="128" alt="stress"> |
| [`bigvram`](../measuring/time-and-memory.md#the-bigvram-example) | More video memory than a PS2 has, on a PC and in a browser | `./x pc bigvram --run` | <img src="../images/examples/bigvram.png" width="128" alt="bigvram"> |
| [`shades`](../measuring/pictures.md#the-shades-example) | A measuring program: it draws one shaded triangle after another and writes each picture to the development machine, so that the way a real console steps colours across a triangle could be built into the software model of the graphics chip | `./x pc shades --run` | |
| [`texels`](../measuring/pictures.md#the-texels-example) | A measuring program: it draws textured triangles over a texture whose every point says where it is, and writes each picture to the development machine, to work out which point of a texture each pixel takes | `./x pc texels --run` | |
| [`blends`](../measuring/pictures.md#the-blends-example) | A measuring program for blending: it draws grids of blended pixels, reads them back and compares every one with the blend formula of the software model | `./x pc blends --run` | |
| [`bilin`](../measuring/pictures.md#the-bilin-example) | A measuring program for smoothed (bilinear) textures, which the engine does not offer yet: it draws each probe smoothed and again with its texture coordinates, to be dumped from a console and fitted with `tools/fit-bilinear.py` | `./x pc bilin --run` | |
| [`threads`](../measuring.md#the-threads-example) | A diagnostic: it lists the threads alive on the console and their priorities, which decides the priority a program must run at | `./x pc threads --run` | |
| [`spin`](../measuring.md#the-spin-example) | A program that hangs on purpose: after reporting, it loops for ever | `./x pc spin --run` | |
| [`oops`](../troubleshooting.md#the-oops-example) | A program that fails on purpose, to show what each kind of failure looks like on the TV: a panic, a CPU fault, a stack overflow or running out of memory | `./x pc oops --run` | <img src="../images/examples/oops.png" width="128" alt="oops"> |
| [`trial-own`](../physics-trial.md#the-trial-own-example) | The physics trial on the project's own prototype engine: a walled yard of boxes and balls, a larger ball to roll through them, and what a physics step costs | `./x pc trial-own --run` | <img src="../images/examples/trial-own.png" width="128" alt="trial-own"> |
| [`trial-bullet`](../physics-trial.md#the-trial-bullet-example) | The physics trial on `bullet-physics` 0.3.0, a Rust port of Bullet: the same yard of boxes and balls as [`trial-own`](../physics-trial.md#the-trial-own-example), with this engine behind it | `./x pc trial-bullet --run` | <img src="../images/examples/trial-bullet.png" width="128" alt="trial-bullet"> |

## How a game runs

| Example | What it shows | Run it | Picture |
|---|---|---|---|
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | How a game's code runs: a tiny game with states that writes down, on screen and for its checks, the order in which its systems, state schedules, hooks, observers and messages run in a frame. | `./x pc lifecycle --run` | <img src="../images/examples/lifecycle.png" width="128" alt="lifecycle"> |
| [`bot`](../ecs/the-bot.md#the-bot-example) | The worked example of the guide "ECS and state machines": two bots, each with its own state in a component (idle, notice, chase, search), three systems that are the whole machine (decide, enter, act), a message when a bot gives chase, and a Bevy state for the whole game (playing, caught). | `./x pc bot --run` | <img src="../images/examples/bot.png" width="128" alt="bot"> |
| [`playground`](../blender/playground.md#the-playground-example) | Set up in Blender alone: a yard in which no object is named in the code. A machine cuts a guard with a soft head, who blinks, sparks, groans, smokes and comes back; a hero with camera and drone; thorns, a door that chimes, a drop that heals. The text lists what the nearest object was given in Blender |
| [`workflow`](../workflow/example.md#the-workflow-example) | A yard laid out the way Blender exports it and set up by kinds: each kind one Rust type in a file of its own (a guard that walks a round, a crate, a lamp, a door), typed fields with defaults, a prop whose copies change a value, references to other objects, Ready in order, a spawner of bots, and the list of properties the tools read. | `./x pc workflow --run` | <img src="../images/examples/workflow.png" width="128" alt="workflow"> |
