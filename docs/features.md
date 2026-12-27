# All features

Every feature of the engine, each with a link to the section of the chapter that
explains it: what it is, the smallest code, what happens when you change something, and
every example that uses it. Start from what you want your game to do.

- Every example program: [Examples](examples/README.md).
- Everything that can be set in Blender: [All properties](properties.md).
- The chapters in reading order: [the book's contents](README.md).

A row's link must lead to a section with a "Used in" under it; `tools/doc-page.py index`
adds a row for a new one ([Contributing](../CONTRIBUTING.md#docs)).

## Drawing 2D

| Feature | What it is | Example program |
|---|---|---|
| [Rectangles](2d.md#rectangles) | A `Quad` is a filled rectangle in one colour, centred on its entity | [`quads`](first-programs.md#the-quads-example), [`bricks`](examples/bricks.md), [`sparks`](particles/examples.md#the-sparks-example) |
| [Sprites](2d.md#sprites) | A `Sprite` is a rectangle with a picture on it, mixed over what is behind it by the picture's alpha | [`sprites`](2d/pictures.md#the-sprites-example), [`pictures`](2d/pictures.md#the-pictures-example), [`forage`](examples/forage.md), [`tiles`](examples/tiles.md) |
| [Text](2d/text.md#text) | A `Text` draws words in the engine's built-in font: capitals, digits and punctuation, every character the same width | [`sprites`](2d/pictures.md#the-sprites-example), [`bricks`](examples/bricks.md), [`tiles`](examples/tiles.md) |
| [Sprite sheets and animation](2d/sheets-and-tiles.md#sprite-sheets-and-animation) | A sprite sheet is one texture with many pictures of the same size in a grid | [`forage`](examples/forage.md), [`tiles`](examples/tiles.md), [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Tile maps](2d/sheets-and-tiles.md#tile-maps) | A `TileMap` is a level drawn as a grid of tiles from one sprite sheet | [`tiles`](examples/tiles.md) |
| [A scrolling 2D camera and parallax](2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) | `Camera2d` is the point of the 2D world at the centre of the screen | [`tiles`](examples/tiles.md), [`screens`](ui/screens.md#the-screens-example) |
| [Fonts from a picture](2d/text.md#fonts-from-a-picture) | The built-in font has capitals only and every character is 8 pixels wide | [`tiles`](examples/tiles.md) |
| [A body moved by the engine: `TileBody`](2d/bodies.md#a-body-moved-by-the-engine-tilebody) | A platform hero on a tile map, moved by components: walls, ladders, one-way platforms, a forgiving jump | [`platformer`](2d/bodies.md#the-platformer-example) |

## Drawing 3D and models

| Feature | What it is | Example program |
|---|---|---|
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | A `Mesh` is triangles in space; a `Mesh3d` draws one at its entity's place, seen through a `Camera3d` and shaded by one white `Light` | [`cubes`](models.md#the-cubes-example), [`models`](models/materials.md#the-models-example), [`assets`](assets.md#the-assets-example) |
| [Materials](models/materials.md#materials) | How a mesh looks is set by the fields of its `Mesh3d`: a colour, a texture that repeats or stops at its edge, smooth or flat shading, cut-out or see-through alpha, both sides drawn, colours per corner, or no lighting at all | [`gallery`](examples/gallery.md), [`scene`](examples/scene.md), [`models`](models/materials.md#the-models-example) |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | A level, a prop or a character is made in Blender, exported as a glTF file (`.glb`) per collection, and converted by the build into a `.scn` file the console reads without parsing | [`scene`](examples/scene.md), [`gallery`](examples/gallery.md), [`rally`](examples/rally.md), [`hopper`](examples/hopper.md) |
| [Billboards](models/billboards-and-copies.md#billboards) | A `Billboard` is a picture with a place in the 3D world that always faces the camera: a far tree, a pickup, a puff of smoke | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh) | Two ways to draw hundreds of the same thing for less than hundreds of entities. `Instances` is one entity that holds the places of all its copies, for copies that move, come and go. `Mesh::repeated` makes one mesh out of a copy at each place, for scenery that never moves | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Things attached to bones](animation/mixing-and-events.md#things-attached-to-bones) | Every bone of a character from Blender is an entity that the animations move | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` on an entity leaves its meshes out of the picture, and those of its children, their children and so on, until the component is removed | [`walker`](characters.md#the-walker-example) |

## Lighting and effects

| Feature | What it is | Example program |
|---|---|---|
| [Baked light](lighting.md#baked-light) | The light a level stands in does not change, so it is worked out once in Blender and stored in the level's vertex colours | [`dusk`](lighting/examples.md#the-dusk-example), [`lantern`](lighting/examples.md#the-lantern-example) |
| [Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves) | The player, a ball or a door cannot be baked: they are lit while the game runs | [`dusk`](lighting/examples.md#the-dusk-example), [`lantern`](lighting/examples.md#the-lantern-example), [`fog`](effects/fog.md#the-fog-example) |
| [Blob shadows](lighting/shadows-and-sky.md#blob-shadows) | A soft, round, dark patch on the ground under an entity: the cheapest shadow there is, and enough to make a moving thing sit in the world | [`dusk`](lighting/examples.md#the-dusk-example), [`lantern`](lighting/examples.md#the-lantern-example) |
| [A sky](lighting/shadows-and-sky.md#a-sky) | A background behind everything 3D, in three colours: overhead, at the horizon, and below it (seen where the level ends) | [`dusk`](lighting/examples.md#the-dusk-example), [`lantern`](lighting/examples.md#the-lantern-example), [`mist`](effects/fog.md#the-mist-example) |
| [Point lights](lighting.md#point-lights) | A lantern, a torch, a fire: a light at a place that shines in all directions and fades with distance | [`lantern`](lighting/examples.md#the-lantern-example) |
| [Fog by distance](effects/fog.md#fog-by-distance) | The further a mesh is from the camera, the more of one colour it takes, until it is that colour and nothing else | [`fog`](effects/fog.md#the-fog-example), [`mist`](effects/fog.md#the-mist-example) |
| [Textures that move](effects/moving-textures.md#textures-that-move) | A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a waterfall | [`mist`](effects/fog.md#the-mist-example) |
| [Blend modes: glow and shade](effects/blend-modes.md#blend-modes-glow-and-shade) | Something see-through is normally mixed *over* what is behind it | [`mixes`](effects/blend-modes.md#the-mixes-example), [`blends`](measuring/pictures.md#the-blends-example), [`embers`](particles/examples.md#the-embers-example) |
| [Particles: emitters](particles.md#emitters) | Many small squares that are born, fly for a moment and die: sparks, fire, smoke, dust, the pop when something is picked up | [`embers`](particles/examples.md#the-embers-example), [`sparks`](particles/examples.md#the-sparks-example) |

## Animation

| Feature | What it is | Example program |
|---|---|---|
| [Animations from Blender](animation.md#animations-from-blender) | Every NLA track name in a Blender file becomes one animation of the scene: location, rotation and scale keys of its objects and bones | [`puppet`](animation/bones.md#the-puppet-example), [`scene`](examples/scene.md), [`gallery`](examples/gallery.md) |
| [Bones and skins](animation/bones.md#bones-and-skins) | A mesh with an armature in Blender arrives with it | [`puppet`](animation/bones.md#the-puppet-example), [`scene`](examples/scene.md), [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Mixing and cross-fading animations](animation/mixing-and-events.md#mixing-and-cross-fading-animations) | An `AnimationPlayer` plays one animation | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Animation layers](animation/layers.md#animation-layers) | A layer plays another animation on part of the body, over whatever the player plays: an aim on the upper body while the legs walk, crouch or run, without an animation for each pair | [`layers`](animation/layers.md#the-layers-example) |
| [Animation events](animation/mixing-and-events.md#animation-events) | An event is a named moment in an animation that the game is told about: the frame a foot lands, for the footstep sound | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Feet on the ground](ik.md#feet-on-the-ground) | An animation is made on flat ground | [`feet`](ik.md#the-feet-example) |
| [Hands on points](ik.md#hands-on-points) | `HandIk` does for the arms what `FootIk` does for the legs, with the points given by the game: a ledge held while climbing, the top of a wall vaulted over, a door handle | [`climb`](climbing/climb.md#the-climb-example) |
| [A clip whose time the game sets: `driven()`](animation/states.md#a-clip-whose-time-the-game-sets-driven) | An animation moved to any moment by the game: a climb by the stick, a door by a wheel | [`states`](animation/states.md#the-states-example) |
| [Frames from a state machine](animation/states.md#frames-from-a-state-machine) | The same table for a sprite's pictures | [`states`](animation/states.md#the-states-example) |
| [Animation from a state machine](animation/states.md#animation-from-a-state-machine) | A table says which animation belongs to which state; the engine plays, cross-fades and layers them | [`states`](animation/states.md#the-states-example) |

## Collision and movement

| Feature | What it is | Example program |
|---|---|---|
| [Level collision from Blender](collision.md#level-collision-from-blender) | A level is two collections with the same name: `LVL_Yard` is what you see, `COL_Yard` what you bump into | [`scene`](examples/scene.md), [`hopper`](examples/hopper.md), [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) |
| [Rays](collision.md#rays) | A ray asks what a straight line hits first in a level: can the guard see the player, where does a shot land, is a wall between the player and the camera | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`cameras`](camera/more-cameras.md#the-cameras-example) |
| [Sweeps: things that move](collision/sweeps.md#sweeps-things-that-move) | A ray is a point moving along a line; a sweep is a shape moving along a line | [`sweeps`](collision/sweeps.md#the-sweeps-example), [`walker`](characters.md#the-walker-example) |
| [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) | A `Collider` is a ball or a box on an entity | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`debugs`](debugging/counters-and-example.md#the-debugs-example) |
| [Trigger zones](collision/colliders-and-triggers.md#trigger-zones) | A trigger is a place: walk in and something happens | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`targets`](aim.md#the-targets-example), [`debugs`](debugging/counters-and-example.md#the-debugs-example) |
| [Characters moved by intent](characters/intent.md#characters-moved-by-intent) | With a `MoveIntent` on an entity the game only says what the character wants: a direction, run, jump, crouch | [`motor`](characters/intent.md#the-motor-example) |
| [Climbing](climbing/climb.md#climbing) | Once a character hangs from a ledge, a `Climb` moves it: along the ledge hand over hand, up to a ledge above, over the top onto the floor, or off it | [`climb`](climbing/climb.md#the-climb-example) |
| [Grab points and vaulting](climbing.md#grab-points-and-vaulting) | A ledge (a grab point) is an edge a character can take hold of: where a floor that can be stood on meets a wall below it | [`ledges`](climbing.md#the-ledges-example), [`climb`](climbing/climb.md#the-climb-example) |
| [The character controller](characters.md#the-character-controller) | `Character` is a component that walks an entity over a level's collision | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`walker`](characters.md#the-walker-example), [`hopper`](examples/hopper.md) |
| [The nearest surface, and overlaps](collision/sweeps.md#the-nearest-surface-and-overlaps) | Two questions about a shape that stands still: how far is the nearest wall, and does this shape fit here? | [`climb`](climbing/climb.md#the-climb-example), [`ledges`](climbing.md#the-ledges-example), [`sweeps`](collision/sweeps.md#the-sweeps-example), [`walker`](characters.md#the-walker-example) |
| [A velocity in place of the wish: `MoveOverride`](characters/moves.md#a-velocity-in-place-of-the-wish-moveoverride) | A dash, a slide, a lunge: for a while the character moves at a velocity of its own, and walls still stop it | [`moves`](characters/moves.md#the-moves-example) |
| [A velocity on top: `MovePush`](characters/moves.md#a-velocity-on-top-movepush) | A push added to the walk, which dies down: a blow, wind, a belt | [`moves`](characters/moves.md#the-moves-example) |
| [Speed that builds up and runs out: `Momentum`](characters/moves.md#speed-that-builds-up-and-runs-out-momentum) | A character that needs time to reach its speed and to stop | [`moves`](characters/moves.md#the-moves-example) |
| [A viewer that sees: `LineOfSight`](sight.md#a-viewer-that-sees-lineofsight) | "Does the guard see the player?": how far, which way and what is between, with a memory and a message when it changes | [`guards`](sight/guards.md#the-guards-example) |
| [The ground under a thing: `GroundProbe`](sight/ground.md#the-ground-under-a-thing-groundprobe) | What is under a thing, how far down and how steep, asked by one component | [`blends`](measuring/pictures.md#the-blends-example), [`guards`](sight/guards.md#the-guards-example), [`streaming`](tiles/examples.md#the-streaming-example), [`trial-bullet`](physics-trial.md#the-trial-bullet-example) |
| [Ropes by component](rope.md#ropes-by-component) | A rope or a chain between two things, made by one component or one Blender property | [`rope`](rope.md#the-rope-example) |
| [Points and sticks: `Ragdoll`](collision/ragdolls.md#points-and-sticks-ragdoll) | Points held together by sticks fall and tumble over the collision: a figure that goes limp, a chain, a net | [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) |

## Hits and aiming

| Feature | What it is | Example program |
|---|---|---|
| [Hit queries: shots and swings](aim.md#hit-queries-shots-and-swings) | The overlap pass knows where every collider is | [`targets`](aim.md#the-targets-example) |
| [Aim assist](aim/assist.md#aim-assist) | `Assist` helps a pad aim: a target near the middle of the screen draws the aim onto itself, a share of the angle each frame, and the stick turns more slowly over it | [`aim`](aim/assist.md#the-aim-example), [`targets`](aim.md#the-targets-example) |
| [Aim assist by property](aim/targets-by-property.md#aim-assist-by-property) | Aim assist with no list of targets anywhere | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) |
| [Reactions to a hit](hits/reactions.md#reactions-to-a-hit) | Blink, thud and sparks when something is hit: a component on the target says each, and no system is written | [`playground`](blender/playground.md#the-playground-example), [`reactions`](hits/reactions.md#the-reactions-example) |
| [A blast: damage round a point](blast.md#a-blast-damage-round-a-point) | A `Blast` hurts everything within its radius once: full damage inside, less towards the edge, nothing behind a wall | [`blast`](blast/example.md#the-blast-example) |
| [A blast that goes on: a burning patch](blast.md#a-blast-that-goes-on-a-burning-patch) | Fire on the ground or a cloud of gas: an area that hurts again and again for a while | [`blast`](blast/example.md#the-blast-example) |
| [A hit area on a blade](hits/hit-areas.md#a-hit-area-on-a-blade) | A `Hitbox` is an invisible shape on an entity that hurts what it sweeps through, once in a swing | [`blast`](blast/example.md#the-blast-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`reactions`](hits/reactions.md#the-reactions-example) |
| [On only during the cut](hits/hit-areas.md#on-only-during-the-cut) | A hit area that is on only between two moments of the attack animation | [`actors`](characters/intent.md#the-actors-example), [`blast`](blast/example.md#the-blast-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`gleamway`](examples/gleamway.md), [`grabs`](climbing.md#the-grabs-example), [`guards`](sight/guards.md#the-guards-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`hopper`](examples/hopper.md), [`motor`](characters/intent.md#the-motor-example), [`moves`](characters/moves.md#the-moves-example), [`reactions`](hits/reactions.md#the-reactions-example), [`rope`](rope.md#the-rope-example), [`scene`](examples/scene.md), [`screens`](ui/screens.md#the-screens-example), [`tiles`](examples/tiles.md), [`walker`](characters.md#the-walker-example) |
| [Projectiles](hits/projectiles.md#projectiles) | A ball, an arrow, a rocket: a component moves it, stops it at walls and says what it hit | [`blast`](blast/example.md#the-blast-example), [`launches`](assets/files.md#the-launches-example), [`projectiles`](hits/projectiles.md#the-projectiles-example), [`reactions`](hits/reactions.md#the-reactions-example) |
| [Shots that arrive at once](hits/projectiles.md#shots-that-arrive-at-once) | A bullet too fast to see is a line: a `Shot` asks what it meets, in the frame it is fired | [`blast`](blast/example.md#the-blast-example), [`projectiles`](hits/projectiles.md#the-projectiles-example), [`tweens`](time/tweens.md#the-tweens-example) |
| [Walls: which level](hits/projectiles.md#walls-which-level) | Projectiles, shots and the aim probe stop at a level's collision once they know which level | [`blast`](blast/example.md#the-blast-example), [`projectiles`](hits/projectiles.md#the-projectiles-example) |
| [Things that remove themselves](hits/reactions.md#things-that-remove-themselves) | A sound, a puff or a bit of debris that is despawned when it is over | [`reactions`](hits/reactions.md#the-reactions-example) |
| [Reactions to an animation event and to a trigger](hits/reactions.md#reactions-to-an-animation-event-and-to-a-trigger) | A sound or sparks at a named moment of an animation, or when something enters a zone | [`reactions`](hits/reactions.md#the-reactions-example) |
| [Born of a hit: a burning blade](blast/born-of-a-hit.md#born-of-a-hit-a-burning-blade) | `BlastOnHit` beside a hit area: a blast where the blade lands | [`blast`](blast/example.md#the-blast-example) |
| [Born of a hit: a rocket](blast/born-of-a-hit.md#born-of-a-hit-a-rocket) | `BlastOnHit` beside a projectile: a blast where it stops | [`blast`](blast/example.md#the-blast-example), [`projectiles`](hits/projectiles.md#the-projectiles-example), [`reactions`](hits/reactions.md#the-reactions-example) |
| [Who can be hit](hits.md#who-can-be-hit) | Layers, the owner of a weapon and a gate of the game's decide who is hit; a collider may be a part of something else | [`blast`](blast/example.md#the-blast-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`projectiles`](hits/projectiles.md#the-projectiles-example) |

## Rules: health, sides, pushes and deaths

From [the library beside the engine](rules.md), not the engine.

| Feature | What it is | Example program |
|---|---|---|
| [Rules are yours: health, damage and death](rules.md#rules-are-yours-health-damage-and-death) | A library beside the engine with the usual rules, and how to write one of your own | [`blast`](blast/example.md#the-blast-example), [`playground`](blender/playground.md#the-playground-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [Health and damage](rules/health.md#health-and-damage) | A number that hits lower, a moment in which nothing hurts, and a message when it reaches zero | [`blast`](blast/example.md#the-blast-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`moves`](characters/moves.md#the-moves-example), [`projectiles`](hits/projectiles.md#the-projectiles-example), [`reactions`](hits/reactions.md#the-reactions-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [Healing by touch](rules/health.md#healing-by-touch) | A pick-up that heals the first hurt thing that walks into it | [`thicket`](rules/thicket.md#the-thicket-example) |
| [Coming back](rules/health.md#coming-back) | The dead stand up again after some seconds, where they fell or at a gate | [`thicket`](rules/thicket.md#the-thicket-example) |
| [Sides](rules/sides-and-kinds.md#sides) | Two things on one side do not hit each other | [`projectiles`](hits/projectiles.md#the-projectiles-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [Parts that hurt more](rules/sides-and-kinds.md#parts-that-hurt-more) | A head that takes twice the damage, a shield that takes none | [`playground`](blender/playground.md#the-playground-example) |
| [Kinds of damage, and resistance](rules/sides-and-kinds.md#kinds-of-damage-and-resistance) | Fire and the rest, and targets that take more or less of a kind | [`blast`](blast/example.md#the-blast-example), [`projectiles`](hits/projectiles.md#the-projectiles-example), [`reactions`](hits/reactions.md#the-reactions-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [A push: `KnockOnHit`](rules/pushes-and-deaths.md#a-push-knockonhit) | A hit pushes the target back, along the blow | [`blast`](blast/example.md#the-blast-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`moves`](characters/moves.md#the-moves-example), [`reactions`](hits/reactions.md#the-reactions-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [A sound, a puff, and gone](rules/pushes-and-deaths.md#a-sound-a-puff-and-gone) | What happens at a death: a sound, particles, and the entity removed after a while | [`reactions`](hits/reactions.md#the-reactions-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [Bursting at a death: a barrel](rules/pushes-and-deaths.md#bursting-at-a-death-a-barrel) | `BlastOnDeath` on something with `Health`: it bursts when its health reaches zero, and may set off the next | [`blast`](blast/example.md#the-blast-example), [`thicket`](rules/thicket.md#the-thicket-example) |

## Cameras

| Feature | What it is | Example program |
|---|---|---|
| [A camera that follows](camera.md#a-camera-that-follows) | A third-person camera: behind and above its target, looking at it, easing after it as it moves | [`cameras`](camera/more-cameras.md#the-cameras-example), [`walker`](characters.md#the-walker-example), [`motor`](characters/intent.md#the-motor-example) |
| [Fixed cameras and cameras on a rail](camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail) | A `FixedCamera` stays where its `Transform` puts it and turns to look at its target: a camera in a corner that watches | [`cameras`](camera/more-cameras.md#the-cameras-example), [`gleamway`](examples/gleamway.md) |
| [A first-person camera](camera/more-cameras.md#a-first-person-camera) | `FirstPerson` turns its entity to a yaw and a pitch, which a controller's right stick changes: looking around through the character's eyes | [`cameras`](camera/more-cameras.md#the-cameras-example) |
| [Camera shake](camera/more-cameras.md#camera-shake) | A `CameraShake` shakes the picture when something hits | [`cameras`](camera/more-cameras.md#the-cameras-example), [`gleamway`](examples/gleamway.md) |
| [Several cameras and glides between them](camera/more-cameras.md#several-cameras-and-glides-between-them) | With more than one `Camera3d`, the picture is drawn from the one with the highest `CameraPriority`: change a number to cut to the camera over the door and back | [`cameras`](camera/more-cameras.md#the-cameras-example), [`gleamway`](examples/gleamway.md) |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | The `View` resource is the viewpoint the last frame was drawn from. `world_to_screen` turns a point of the world into 2D screen coordinates: a name over a character's head, an arrow to a goal. `screen_to_ray` is the other way round: the line into the world seen at a point of the screen, for picking with a pointer or a crosshair | [`cameras`](camera/more-cameras.md#the-cameras-example), [`targets`](aim.md#the-targets-example) |

## Levels and worlds

| Feature | What it is | Example program |
|---|---|---|
| [Switching and unloading levels](levels.md#switching-and-unloading-levels) | A game with more than one level keeps one in memory at a time | [`levels`](levels/example.md#the-levels-example), [`gleamway`](examples/gleamway.md) |
| [A loading screen](levels.md#a-loading-screen) | A level comes in a part each frame, and a frame is drawn after each part | [`levels`](levels/example.md#the-levels-example), [`gleamway`](examples/gleamway.md) |
| [Markers and templates](levels/placing.md#markers-and-templates) | A level says where things are; the game decides what they are | [`levels`](levels/example.md#the-levels-example), [`gleamway`](examples/gleamway.md) |
| [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties) | A custom property set on an object in Blender arrives on its entity in the game | [`scene`](examples/scene.md), [`hopper`](examples/hopper.md), [`rally`](examples/rally.md), [`gallery`](examples/gallery.md) |
| [Properties that become components](blender-properties.md#properties-that-become-components) | Say once which Blender custom property becomes which component, and the engine puts that component on every object that has the property | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) |
| [Set up in Blender alone](blender/playground.md#set-up-in-blender-alone) | Hits, a character with its camera, a drone, thorns, a chime and a pick-up, all by properties typed in Blender | [`playground`](blender/playground.md#the-playground-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [Spawn points](levels/placing.md#spawn-points) | A spawn point is an object of the level that says where the player starts | [`scene`](examples/scene.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`gleamway`](examples/gleamway.md) |
| [Level flow by components and messages](levels/flow.md#level-flow-by-components-and-messages) | Doors between levels, who walks through them, and a message at each step of the change | [`bot`](ecs/the-bot.md#the-bot-example), [`doors`](levels/flow.md#the-doors-example), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |

## Levels of detail

| Feature | What it is | Example program |
|---|---|---|
| [Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail) | Give the converter a high-detail model and it makes the console's versions while the game is built: a top version cut down to a triangle budget, with its texture no larger than 256x256, and as many coarser versions as you ask for | [`auto-lod`](lod/examples.md#the-auto-lod-example) |
| [Level of detail by distance](lod.md#level-of-detail-by-distance) | A thing far away covers few pixels, so it can be drawn with fewer triangles | [`extras`](models/billboards-and-copies.md#the-extras-example), [`auto-lod`](lod/examples.md#the-auto-lod-example) |

## Sound

| Feature | What it is | Example program |
|---|---|---|
| [Sound effects](audio.md#sound-effects) | Short sounds played through a software mixer with 8 voices | [`beep`](audio.md#the-beep-example), [`jukebox`](audio/music.md#the-jukebox-example), [`assets`](assets.md#the-assets-example), [`bricks`](examples/bricks.md) |
| [Volume groups, fades and crossfades](audio/volumes-and-places.md#volume-groups-fades-and-crossfades) | Every sound belongs to a group (effects, music or voice), and each group has a volume control, with a master over all of them: what an options menu shows | [`echoes`](audio/volumes-and-places.md#the-echoes-example), [`gleamway`](examples/gleamway.md) |
| [Sounds placed in the world](audio/volumes-and-places.md#sounds-placed-in-the-world) | A sound can belong to a place | [`echoes`](audio/volumes-and-places.md#the-echoes-example), [`gleamway`](examples/gleamway.md) |
| [Music from a file](audio/music.md#music-from-a-file) | Music is not loaded: each frame the next frame's worth of samples is read from the file and added to the mix, so its length costs no memory | [`music`](audio/music.md#the-music-example), [`jukebox`](audio/music.md#the-jukebox-example), [`echoes`](audio/volumes-and-places.md#the-echoes-example) |

## Input

| Feature | What it is | Example program |
|---|---|---|
| [The controller](input.md#the-controller) | The controller in port 1 is a Bevy `Gamepad` | [`quads`](first-programs.md#the-quads-example), [`players`](input/more.md#the-players-example), [`gamepad`](input.md#the-gamepad-example) |
| [Keyboard and mouse as the controller](input.md#keyboard-and-mouse-as-the-controller) | Games read only the controller | none yet |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | A `Recording` is what a controller did, frame by frame | [`players`](input/more.md#the-players-example), [`screens`](ui/screens.md#the-screens-example), [`walker`](characters.md#the-walker-example), [`gleamway`](examples/gleamway.md) |
| [A second controller](input/more.md#a-second-controller) | Each plugged-in controller is an entity with a `Gamepad` | [`players`](input/more.md#the-players-example) |
| [An action map](input/more.md#an-action-map) | A game that asks "is ✕ pressed?" everywhere cannot let the player choose another button | [`players`](input/more.md#the-players-example), [`gleamway`](examples/gleamway.md) |
| [Rumble](input/more.md#rumble) | A controller has two motors | [`players`](input/more.md#the-players-example) |
| [Input as a component: ActionState](input/more.md#input-as-a-component-actionstate) | What a character is told to do, as a component: written by a controller, by a recording or by the game itself | [`actors`](characters/intent.md#the-actors-example), [`bricks`](examples/bricks.md), [`hopper`](examples/hopper.md) |

## UI and text

| Feature | What it is | Example program |
|---|---|---|
| [Menus](ui.md#menus) | A menu worked with the d-pad: a list or a grid of buttons, toggles and sliders, with a focus that moves, values that change with left and right, and lists that scroll | [`screens`](ui/screens.md#the-screens-example), [`menu`](ui.md#the-menu-example), [`gleamway`](examples/gleamway.md) |
| [Panels, bars and icons](ui/hud.md#panels-bars-and-icons) | The pieces of a HUD | [`screens`](ui/screens.md#the-screens-example), [`gleamway`](examples/gleamway.md) |
| [Anchors and the TV's safe area](ui/hud.md#anchors-and-the-tvs-safe-area) | A TV with a picture tube hides the outermost part of the picture, and a PAL picture is taller than an NTSC one | [`screens`](ui/screens.md#the-screens-example), [`gleamway`](examples/gleamway.md) |
| [Fades between screens](ui/screens.md#fades-between-screens) | The whole screen fades to a colour and back | [`screens`](ui/screens.md#the-screens-example), [`gleamway`](examples/gleamway.md) |
| [Pause](ui/screens.md#pause) | Pausing is Bevy's own: a state that the game's systems are tied to, and the game's clock | [`screens`](ui/screens.md#the-screens-example), [`menu`](ui.md#the-menu-example), [`gleamway`](examples/gleamway.md) |
| [A text box that types](ui/screens.md#a-text-box-that-types) | Text that is typed out letter by letter, a page at a time, as in a conversation | [`screens`](ui/screens.md#the-screens-example), [`gleamway`](examples/gleamway.md) |

## Time and tweens

| Feature | What it is | Example program |
|---|---|---|
| [Timers, delays and cooldowns](time.md#timers-delays-and-cooldowns) | Three ways to wait | [`tweens`](time/tweens.md#the-tweens-example), [`gleamway`](examples/gleamway.md) |
| [Fixed steps](time.md#fixed-steps) | Systems in Bevy's `FixedUpdate` schedule run at a rate of their own, not once a frame | [`tweens`](time/tweens.md#the-tweens-example), [`display`](display.md#the-display-example) |
| [Tweens](time/tweens.md#tweens) | A [`Tween`](reference.md#tween) takes something from one state to another over a time: a thing slides in, grows, turns, changes colour or fades | [`tweens`](time/tweens.md#the-tweens-example), [`gleamway`](examples/gleamway.md) |
| [Random numbers that repeat](time/tweens.md#random-numbers-that-repeat) | [`Rng`](reference.md#rng) is a small seeded generator of random numbers | [`tweens`](time/tweens.md#the-tweens-example), [`sparks`](particles/examples.md#the-sparks-example), [`gleamway`](examples/gleamway.md) |

## Saving and files

| Feature | What it is | Example program |
|---|---|---|
| [Save slots](saves/slots-settings-autosave.md#save-slots) | Numbered saves to pick from on a load screen | [`slots`](saves/slots-settings-autosave.md#the-slots-example), [`gleamway`](examples/gleamway.md) |
| [Settings that are kept](saves/slots-settings-autosave.md#settings-that-are-kept) | Volumes, an inverted camera and vibration belong to the player, not to one save slot | [`slots`](saves/slots-settings-autosave.md#the-slots-example), [`gleamway`](examples/gleamway.md) |
| [An autosave with its notice](saves/slots-settings-autosave.md#an-autosave-with-its-notice) | A console game that saves by itself says so first, and asks that the memory card stay in | [`slots`](saves/slots-settings-autosave.md#the-slots-example), [`launches`](assets/files.md#the-launches-example), [`gleamway`](examples/gleamway.md) |
| [Writing while the game goes on](saves.md#writing-while-the-game-goes-on) | The card is written over many frames while the game draws | [`gleamway`](examples/gleamway.md), [`saves`](saves.md#the-saves-example) |
| [When the power goes off](saves.md#when-the-power-goes-off) | Two copies of every save: a write cut short leaves the save before it | [`slots`](saves/slots-settings-autosave.md#the-slots-example) |
| [Assets by name](assets.md#assets-by-name) | A game's files live in its `assets/` folder | [`assets`](assets.md#the-assets-example), [`oops`](troubleshooting.md#the-oops-example) |
| [Files on the development machine](assets/files.md#files-on-the-development-machine) | `ps2_rt::fs` reads and writes whole files by full path, with the device in front | [`files`](assets/files.md#the-files-example) |
| [A save by name](saves.md#a-save-by-name) | The smallest save is a name and some bytes | [`gleamway`](examples/gleamway.md), [`launches`](assets/files.md#the-launches-example), [`saves`](saves.md#the-saves-example), [`slots`](saves/slots-settings-autosave.md#the-slots-example) |
| [Typed saves and versions](saves.md#typed-saves-and-versions) | Bytes are what a card holds, but a game thinks in levels and coins | [`gleamway`](examples/gleamway.md), [`launches`](assets/files.md#the-launches-example), [`slots`](saves/slots-settings-autosave.md#the-slots-example) |

## Platform and tools

| Feature | What it is | Example program |
|---|---|---|
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | A game is an ordinary Bevy `App`: entities, components, systems, resources, messages, `Time`, parents and `GlobalTransform` | [`quads`](first-programs.md#the-quads-example), [`ecs-bench`](measuring/time-and-memory.md#the-ecs-bench-example), [`gleamway`](examples/gleamway.md) |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | Three things a game can decide about the screen: which TV standard it puts out (PAL at 50 Hz or NTSC at 60 Hz), what its clock follows, and whether the picture is drawn for a TV set to 16:9 | [`display`](display.md#the-display-example) |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | With [`Clock::Frame`](reference.md#clock) every update moves Bevy's `Time` by exactly one TV frame: 1/50 s on a PAL screen, 1/60 s on an NTSC one | [`display`](display.md#the-display-example), [`motor`](characters/intent.md#the-motor-example), [`walker`](characters.md#the-walker-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`auto-lod`](lod/examples.md#the-auto-lod-example) |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | [`FrameStats`](reference.md#framestats) is a resource the engine fills in every frame with counts and timings of the frame before: how long the work took, how many triangles, sprites and particles were drawn, and, in its [`Profile`](reference.md#profile), where the time went | [`stress`](measuring/time-and-memory.md#the-stress-example), [`quads`](first-programs.md#the-quads-example), [`debugs`](debugging/counters-and-example.md#the-debugs-example) |
| [Debugging tools](debugging.md#debugging-tools) | Tools for looking into a game while it runs: lines, shapes and labels drawn over the picture; every collider and the level's collision shown at the press of a button; an overlay that says where the frame's time went; a camera to fly round the level with; and a clock that can be stopped, stepped one frame at a time and slowed down | [`debugs`](debugging/counters-and-example.md#the-debugs-example), [`sweeps`](collision/sweeps.md#the-sweeps-example), [`ledges`](climbing.md#the-ledges-example), [`targets`](aim.md#the-targets-example) |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | A game can be its own test | [`selftest`](testing.md#the-selftest-example), [`triangle`](measuring/pictures.md#the-triangle-example), [`quads`](first-programs.md#the-quads-example), [`players`](input/more.md#the-players-example) |
| [Crash screens](troubleshooting.md#crash-screens) | Every failure says what it is: a Rust panic, a CPU fault, a stack overflow, running out of memory | [`oops`](troubleshooting.md#the-oops-example), [`spin`](measuring.md#the-spin-example) |
| [Disc images](disc-images.md#disc-images) | A disc image is one file that holds the program, the sound driver and every asset, laid out like a PlayStation 2 game disc | [`gleamway`](examples/gleamway.md), [`launches`](assets/files.md#the-launches-example), [`saves`](saves.md#the-saves-example), [`slots`](saves/slots-settings-autosave.md#the-slots-example) |
| [A window on the PC build](PLATFORMS.md#a-window-on-the-pc-build) | `./x pc <game> --run` opens a window that stands in for the TV and the controller: the picture at a TV's shape, the game's sound from the speakers, and the keyboard and mouse as the controller in port 1 | [`rally`](examples/rally.md), [`gamepad`](input.md#the-gamepad-example) |
| [More memory than a PS2 has](PLATFORMS.md#more-memory-than-a-ps2-has) | A PC or web build keeps a PlayStation 2's limits: 32 MB of memory and 4 MB of video memory | [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) |
| [The functions of `ps2_rt::vu0`](vu0.md#the-functions-of-ps2_rtvu0) | A game can use VU0 for its own maths without writing a line of assembly: the functions are in `ps2_rt::vu0` (`ps2-rt` is already a dependency of a game made with `./x new`) | [`selftest`](testing.md#the-selftest-example) |

## How a game runs

| Feature | What it is | Example program |
|---|---|---|
| [Commands, and when changes apply](lifecycle/commands.md) | When a spawned entity exists and a removed component is gone | [`bricks`](examples/bricks.md), [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`echoes`](audio/volumes-and-places.md#the-echoes-example), [`embers`](particles/examples.md#the-embers-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`gallery`](examples/gallery.md), [`gleamway`](examples/gleamway.md), [`guards`](sight/guards.md#the-guards-example), [`hopper`](examples/hopper.md), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`menu`](ui.md#the-menu-example), [`screens`](ui/screens.md#the-screens-example), [`sparks`](particles/examples.md#the-sparks-example), [`stress`](measuring/time-and-memory.md#the-stress-example), [`tweens`](time/tweens.md#the-tweens-example), [`walker`](characters.md#the-walker-example) |
| [The engine's place in the frame](lifecycle/engine.md) | Where the engine's jobs fall in a frame, and `Ps2Systems` to order a system against them | [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`slots`](saves/slots-settings-autosave.md#the-slots-example) |
| [Time and the fixed frame](lifecycle/fixed-frame.md) | A frame of 50 or 60 a second, and work at a pace of its own | [`cameras`](camera/more-cameras.md#the-cameras-example), [`display`](display.md#the-display-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`tweens`](time/tweens.md#the-tweens-example) |
| [Messages and observers](lifecycle/messages.md) | How one system tells another that something happened | [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`moves`](characters/moves.md#the-moves-example), [`players`](input/more.md#the-players-example), [`projectiles`](hits/projectiles.md#the-projectiles-example) |
| [Setup and teardown of one object](lifecycle/objects.md) | Code that runs when one object appears and when it goes | [`blast`](blast/example.md#the-blast-example), [`gallery`](examples/gallery.md), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`rally`](examples/rally.md), [`reactions`](hits/reactions.md#the-reactions-example), [`scene`](examples/scene.md) |
| [Sub-states and pausing](lifecycle/pause.md) | A pause that stops the game and not the menu; states inside a state | [`debugs`](debugging/counters-and-example.md#the-debugs-example), [`gleamway`](examples/gleamway.md), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`screens`](ui/screens.md#the-screens-example) |
| [States](lifecycle/states.md) | Title, playing, game over: which systems run in which, and what is cleaned up between | [`bricks`](examples/bricks.md), [`gleamway`](examples/gleamway.md), [`levels`](levels/example.md#the-levels-example), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`menu`](ui.md#the-menu-example), [`screens`](ui/screens.md#the-screens-example) |
| [Update systems](lifecycle/update.md) | Systems that run every frame, and their order | [`bricks`](examples/bricks.md), [`gleamway`](examples/gleamway.md), [`levels`](levels/example.md#the-levels-example), [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`menu`](ui.md#the-menu-example), [`screens`](ui/screens.md#the-screens-example) |

## Large worlds and distances

| Feature | What it is | Example program |
|---|---|---|
| [A world in tiles](tiles.md#a-world-in-tiles) | Many levels side by side on a grid, loaded and unloaded round the player | [`fields`](tiles/examples.md#the-fields-example), [`streaming`](tiles/examples.md#the-streaming-example) |
| [Memory: slots and budgets](tiles.md#memory-slots-and-budgets) | Tiles come and go in any order, each in a slot of fixed size, so the memory never runs out halfway | [`fields`](tiles/examples.md#the-fields-example), [`streaming`](tiles/examples.md#the-streaming-example) |
| [Two radii: loaded, then spawned](tiles/radii.md#two-radii-loaded-then-spawned) | Within the larger distance a tile is in memory; within the smaller its objects exist | [`fields`](tiles/examples.md#the-fields-example), [`streaming`](tiles/examples.md#the-streaming-example) |
| [Versions by distance](tiles/radii.md#versions-by-distance) | A prop as several files, of which only the ones near its distance are in memory | [`fields`](tiles/examples.md#the-fields-example) |
| [Draw distance: only what is near is drawn](draw-distance.md#draw-distance-only-what-is-near-is-drawn) | What is farther than a distance is not drawn, and goes on moving | [`city`](city.md#the-city-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`occluders`](occluders.md#the-occluders-example) |
| [Occluders: not drawing what is hidden](occluders.md#occluders-not-drawing-what-is-hidden) | What stands wholly behind a marked box is not drawn | [`occluders`](occluders.md#the-occluders-example) |

## Blender as the editor

| Feature | What it is | Example program |
|---|---|---|
| [Kinds](workflow/kinds.md#kinds) | What an object is, as one Rust type with its fields: the script of a Blender object | [`city`](city.md#the-city-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [The order things happen in](workflow/kinds.md#the-order-things-happen-in) | What is ready when, while a scene is spawned: entities, properties, copies, references, kinds, `Ready` | [`lifecycle`](lifecycle/example.md#the-lifecycle-example), [`moves`](characters/moves.md#the-moves-example) |
| [Fields](workflow/fields.md#fields) | A kind's parameters, typed in Blender with an editor that fits each | [`city`](city.md#the-city-example), [`playground`](blender/playground.md#the-playground-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [Properties that name other things](workflow/copies-and-rules.md#properties-that-name-other-things) | A property whose value is another object of the scene and arrives as its entity | [`playground`](blender/playground.md#the-playground-example), [`workflow`](workflow/example.md#the-workflow-example) |
