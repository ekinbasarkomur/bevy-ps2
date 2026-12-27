# All properties and names

Everything the build and the engine read from a Blender file: the custom properties of
an object (Object tab → Custom Properties → New) and the names that mean something (a
collection's prefix, an object's ending). Each row leads to the section of the chapter
that explains it: where to put it, its values and default, what it becomes in the game,
the same from code, and every example that uses it.

- How a Blender file is laid out, exported and loaded: [From Blender to the PS2](BLENDER.md).
- How a property becomes a component, and your own properties:
  [Properties in Blender, components in the game](blender-properties.md).
- Every example program: [Examples](examples/README.md).

Names are spelt exactly, capitals included. A property on a collection, a mesh or a
material is not carried over: put it on the object. `tools/doc-page.py index` adds a row
for a new property ([Contributing](../CONTRIBUTING.md#docs)).

## Naming conventions

Plain names in Blender and in `assets/`, not properties: the prefix of a collection's name, the ending of an object's or a file's name.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | The level's name | Collection | A collection whose name starts with `LVL_` is the part of a level you see: the ground, the walls, the camera, the sun, and the empties that say where things go | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example), [`blast`](blast/example.md#the-blast-example), [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`city`](city.md#the-city-example), [`doors`](levels/flow.md#the-doors-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`dusk`](lighting/examples.md#the-dusk-example), [`fields`](tiles/examples.md#the-fields-example), [`gallery`](examples/gallery.md), [`gleamway`](examples/gleamway.md), [`grabs`](climbing.md#the-grabs-example), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`lod`](lod/examples.md#the-lod-example), [`occluders`](occluders.md#the-occluders-example), [`playground`](blender/playground.md#the-playground-example), [`puppet`](animation/bones.md#the-puppet-example), [`rally`](examples/rally.md), [`rope`](rope.md#the-rope-example), [`scene`](examples/scene.md), [`streaming`](tiles/examples.md#the-streaming-example), [`surfaces`](effects.md#the-surfaces-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [`COL_<Name>` collections](blender/names.md#col_name-collections) | The level's name | Collection | A collection whose name starts with `COL_` holds the surfaces of a level that things collide with: floors, walls, ramps | [`city`](city.md#the-city-example), [`dusk`](lighting/examples.md#the-dusk-example), [`fields`](tiles/examples.md#the-fields-example), [`gleamway`](examples/gleamway.md), [`grabs`](climbing.md#the-grabs-example), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`lod`](lod/examples.md#the-lod-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md), [`streaming`](tiles/examples.md#the-streaming-example) |
| [`PROP_<Name>` collections](blender/names.md#prop_name-collections) | A name | Collection | A collection whose name starts with `PROP_` is a thing used on its own, any number of times: a lantern, a gem, a crate, an enemy | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`fields`](tiles/examples.md#the-fields-example), [`gallery`](examples/gallery.md), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`lod`](lod/examples.md#the-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example), [`playground`](blender/playground.md#the-playground-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md), [`streaming`](tiles/examples.md#the-streaming-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [`CH_<Name>` collections](blender/names.md#ch_name-collections) | A name | Collection | A collection whose name starts with `CH_` is a character: its meshes, its armature if it has one, and its animations | [`city`](city.md#the-city-example), [`climb`](climbing/climb.md#the-climb-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`feet`](ik.md#the-feet-example), [`gleamway`](examples/gleamway.md), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`hopper`](examples/hopper.md), [`layers`](animation/layers.md#the-layers-example), [`levels`](levels/example.md#the-levels-example), [`occluders`](occluders.md#the-occluders-example), [`puppet`](animation/bones.md#the-puppet-example), [`ragdoll`](collision/ragdolls.md#the-ragdoll-example), [`rally`](examples/rally.md), [`reactions`](hits/reactions.md#the-reactions-example), [`scene`](examples/scene.md), [`states`](animation/states.md#the-states-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [`DEV_<Name>` collections](blender/names.md#dev_name-collections) | Any name | Collection | A collection whose name starts with `DEV_`, or has none of the four prefixes, stays in the `.blend` file | none yet |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](lod.md#name_lod1-_lod2-_lod3-object-names) | The fine object's name + `_LOD1`…`_LOD3` | Mesh object | An object named after another one with `_LOD1`, `_LOD2` or `_LOD3` at the end is a coarser version of it, shown instead from further away. `Rock_LOD1` belongs to `Rock` | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`fields`](tiles/examples.md#the-fields-example), [`lod`](lod/examples.md#the-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](blender/names.md#marker-names-name-name001-name002) | Any name; `.001`, `.002` for copies | Object (usually an empty) | A marker is an object that says "something goes here" and nothing else | [`gleamway`](examples/gleamway.md), [`levels`](levels/example.md#the-levels-example), [`surfaces`](effects.md#the-surfaces-example) |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | Any name, spelt exactly | NLA track | Every NLA track name becomes one animation of the exported collection | [`city`](city.md#the-city-example), [`climb`](climbing/climb.md#the-climb-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`feet`](ik.md#the-feet-example), [`gleamway`](examples/gleamway.md), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`layers`](animation/layers.md#the-layers-example), [`occluders`](occluders.md#the-occluders-example), [`playground`](blender/playground.md#the-playground-example), [`puppet`](animation/bones.md#the-puppet-example), [`ragdoll`](collision/ragdolls.md#the-ragdoll-example), [`reactions`](hits/reactions.md#the-reactions-example), [`scene`](examples/scene.md), [`states`](animation/states.md#the-states-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [Bone names](animation/bones.md#bone-names) | Any name, spelt exactly | Bone | Each bone of an armature becomes an entity with the bone's name | [`climb`](climbing/climb.md#the-climb-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`feet`](ik.md#the-feet-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`layers`](animation/layers.md#the-layers-example), [`levels`](levels/example.md#the-levels-example), [`ragdoll`](collision/ragdolls.md#the-ragdoll-example), [`reactions`](hits/reactions.md#the-reactions-example), [`states`](animation/states.md#the-states-example) |
| [`<picture>.full.png` file names](2d/pictures.md#picturefullpng-file-names) | `.full` before `.png` | Picture file in `assets/` | A picture whose file name ends in `.full.png` keeps all its colours | [`fullcolour`](2d/pictures.md#the-fullcolour-example) |

## Level and spawning

Where things start and what appears where.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`SpawnPoint`](levels/placing.md#the-spawnpoint-property) | Anything; text names the place | Object (usually an empty) | Marks where the player starts | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`doors`](levels/flow.md#the-doors-example), [`dusk`](lighting/examples.md#the-dusk-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`scene`](examples/scene.md), [`workflow`](workflow/example.md#the-workflow-example) |
| [`PropSpawn`](levels/placing.md#the-propspawn-property) | Text: the prop's name | Object (usually an empty) | A prop appears at the object: the level itself says which prop goes where, with no code | [`city`](city.md#the-city-example), [`fields`](tiles/examples.md#the-fields-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`lod`](lod/examples.md#the-lod-example), [`playground`](blender/playground.md#the-playground-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md), [`streaming`](tiles/examples.md#the-streaming-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [`Rotate`](blender-properties.md#the-rotate-property) | Number (radians a second) | Object | The object turns about its own up axis, all the time: a windmill's hub, a sign, a gem that should catch the eye | [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`playground`](blender/playground.md#the-playground-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md) |
| [The `InstanceOf` property](workflow/copies-and-rules.md#the-instanceof-property) | Text: a prop's name | Empty | Made by Blender's collection instances: a copy of a prop | [`city`](city.md#the-city-example) |
| [The `LevelExit` property](levels/flow.md#the-levelexit-property) | Text: a level's name; a spawn point's name | Object with `Trigger` | A door to another level | [`doors`](levels/flow.md#the-doors-example) |
| [The `Spawner`, `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive`, `SpawnScatter` and `SpawnRespawn` properties](workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) | A kind's name; numbers | Empty | Makes things of a kind over time | [`city`](city.md#the-city-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [The `Model` property](models.md#the-model-property) | Text: `CH_Walker`, `PROP_Lantern` | Empty | The model that appears there | [`city`](city.md#the-city-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |

## Collision and triggers

What is solid, what notices being walked into, and which edges can be grabbed.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`ColliderMarker`](collision.md#the-collidermarker-property) | Anything (presence counts) | Mesh object | Makes an object of a level part of the level's collision, and stops it being drawn | [`blast`](blast/example.md#the-blast-example), [`doors`](levels/flow.md#the-doors-example), [`gleamway`](examples/gleamway.md), [`levels`](levels/example.md#the-levels-example), [`playground`](blender/playground.md#the-playground-example), [`rope`](rope.md#the-rope-example), [`scene`](examples/scene.md), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [`Trigger`](collision/colliders-and-triggers.md#the-trigger-property) | Anything (a box); `sphere` for a ball | Empty | Makes the object a place that tells the game when something enters or leaves it: a pressure plate, a door zone, a finish line | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`doors`](levels/flow.md#the-doors-example), [`playground`](blender/playground.md#the-playground-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [The `Collider` and `ColliderHalf` properties](collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties) | Number: a radius; three numbers: half a box | Object | Makes the object something solid that a blade, a shot, a blast or a trigger can meet | [`playground`](blender/playground.md#the-playground-example) |
| [`Layers`](collision/colliders-and-triggers.md#the-layers-property) | Whole number, 0 to 65535 (bits) | Object with `Trigger` or `Collider` | Says what a trigger or a collider **is**, one bit per kind of thing | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`playground`](blender/playground.md#the-playground-example) |
| [`Mask`](collision/colliders-and-triggers.md#the-mask-property) | Whole number, 0 to 65535 (bits) | Object with `Trigger`, `Collider` or `Hitbox` | Says what a trigger or a collider **notices**: the kinds of thing, one bit each, that it makes pairs with | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`playground`](blender/playground.md#the-playground-example) |
| [`NoGrab`](climbing.md#the-nograb-property) | Tick box (on or off) | Mesh object of a `COL_` collection | None of the object's edges are grab points (ledges) | [`grabs`](climbing.md#the-grabs-example) |
| [`Ledge`](climbing.md#the-ledge-property) | Tick box (on or off) | Mesh object of a `COL_` collection | The open edges of the object's floors are grab points (ledges) too | [`grabs`](climbing.md#the-grabs-example) |

## Rendering and materials

How an object is drawn.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`Blend`](effects/blend-modes.md#the-blend-property) | Text: `add` or `subtract` | Mesh object | The object is added to what is behind it (a glow: a flame, a lamp's halo, a beam of light) or taken away from it (shade, dark smoke), instead of covering it | [`surfaces`](effects.md#the-surfaces-example) |
| [`ScrollU`](effects/moving-textures.md#the-scrollu-property) | Number (texture widths a second) | Mesh object | The object's texture slides **across** it (along u, the picture's width), all the time: water, lava, a conveyor belt | [`surfaces`](effects.md#the-surfaces-example) |
| [`ScrollV`](effects/moving-textures.md#the-scrollv-property) | Number (texture heights a second) | Mesh object | The object's texture slides **along its height** (along v), all the time: a waterfall, rain on glass, a belt | [`surfaces`](effects.md#the-surfaces-example) |
| [`NoFog`](effects/fog.md#the-nofog-property) | Anything (presence counts) | Mesh object | The game's fog leaves the object alone: it keeps its own colour at any distance | [`surfaces`](effects.md#the-surfaces-example) |

## Animation

Moments of an animation the game is told about.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`Event.<animation>.<name>`](animation/mixing-and-events.md#the-eventanimationname-property) | Number or list of numbers (seconds) | Object of the character | Names a moment in an animation that the game is told about: the frame a foot lands, the frame a sword connects | [`extras`](models/billboards-and-copies.md#the-extras-example), [`hitboxes`](hits/hit-areas.md#the-hitboxes-example), [`playground`](blender/playground.md#the-playground-example), [`reactions`](hits/reactions.md#the-reactions-example) |

## Levels of detail

The first eight are settings for the converter ([Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail)): they are used while the game is built and are not in the game's `Properties`. `LodDistance` is read when the game runs ([Level of detail by distance](lod.md#level-of-detail-by-distance)).

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`LodLevels`](lod/automatic.md#the-lodlevels-property) | Whole number, 0 to 3 | Mesh object, or `assets/lod.toml` | How many coarser versions of the object the converter makes | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`lod-props`](lod/examples.md#the-lod-props-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [`LodTopTriangles`](lod/automatic.md#the-lodtoptriangles-property) | Number (a count, or a share up to 1.0) | Mesh object, or `assets/lod.toml` | The triangle budget of the object itself, the version seen up close | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTopTexture`](lod/automatic.md#the-lodtoptexture-property) | Whole number (pixels a side) | Mesh object, or `assets/lod.toml` | The largest size the object's texture may keep, for the version seen up close | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTriangles`](lod/automatic.md#the-lodtriangles-property) | Number or list (a count, or a share) | Mesh object, or `assets/lod.toml` | How many triangles each coarser version has: one number per version, as a share of the top version or as a count | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTextures`](lod/automatic.md#the-lodtextures-property) | Number or list (pixels a side) | Mesh object, or `assets/lod.toml` | How large the texture of each coarser version is: one number per version | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodColours`](lod/automatic.md#the-lodcolours-property) | Number or list (2 to 256) | Mesh object, or `assets/lod.toml` | How many colours the texture of each coarser version keeps: one number per version | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodDistances`](lod/automatic.md#the-loddistances-property) | Number or list (metres) | Mesh object, or `assets/lod.toml` | From how far away each coarser version is shown: one distance per version, in metres from the camera | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`NoAutoLod`](lod/automatic.md#the-noautolod-property) | Tick box (on or off) | Mesh object, or `assets/lod.toml` | Switches the automatic levels of detail off for one object | [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodDistance`](lod.md#the-loddistance-property) | Number (metres) | Mesh object named `_LOD1`…`_LOD3` | Says from how far away a coarser version of an object is shown | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`city`](city.md#the-city-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [The `LodHide` property](lod.md#the-lodhide-property) | Number (metres) | Finest object, or a prop's marker | Beyond it nothing is drawn | [`lod`](lod/examples.md#the-lod-example) |

## Aim and gameplay

Read when the game registers the component ([Properties that become components](blender-properties.md#properties-that-become-components)).

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`AimTarget`](aim/targets-by-property.md#the-aimtarget-property) | Number (priority) or tick box | Object | Marks the object as something that may be aimed at | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) |
| [`AimHeight`](aim/targets-by-property.md#the-aimheight-property) | Number (metres) | Object with `AimTarget` | Lifts the point that aim assist aims at above the object's origin | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) |

## Your own properties

Any other name is your game's own.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [Your own properties](blender-properties.md#your-own-properties) | Number, tick box or text | Object | Any custom property the engine does not know is yours: `Health`, `Opens`, `Waypoint` | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example), [`bot`](ecs/the-bot.md#the-bot-example), [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`city`](city.md#the-city-example), [`doors`](levels/flow.md#the-doors-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`occluders`](occluders.md#the-occluders-example), [`playground`](blender/playground.md#the-playground-example), [`rope`](rope.md#the-rope-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |

## Reactions to a hit and an event

Read once the game has registered them.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `SoundOnHit`, `HitSoundVolume`, `SoundOnEvent`, `SoundEvent`, `EventSoundVolume`, `SoundOnEnter` and `EnterSoundVolume` properties](hits/reactions.md#the-soundonhit-hitsoundvolume-soundonevent-soundevent-eventsoundvolume-soundonenter-and-entersoundvolume-properties) | Sound files; event names; volumes | Object | [`playground`](blender/playground.md#the-playground-example) |
| [The `BurstOnHit`, `HitBurstCount`, `BurstOnEvent`, `BurstEvent` and `EventBurstCount` properties](hits/reactions.md#the-burstonhit-hitburstcount-burstonevent-burstevent-and-eventburstcount-properties) | An object's name; event names; numbers | Object | [`playground`](blender/playground.md#the-playground-example) |
| [The `DespawnWhenFinished` property](hits/reactions.md#the-despawnwhenfinished-property) | Switch | Object | It goes away once its effect is over | [`playground`](blender/playground.md#the-playground-example) |
| [The `FlashOnHit` and `FlashSeconds` properties](hits/reactions.md#the-flashonhit-and-flashseconds-properties) | Colour; seconds | Object | A hit makes it blink | [`playground`](blender/playground.md#the-playground-example) |

## Characters by property

Read once the game has registered them ([Characters from Blender](characters/from-blender.md)).

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `Momentum`, `Acceleration`, `Deceleration` and `AirControl` properties](characters/from-blender.md#the-momentum-acceleration-deceleration-and-aircontrol-properties) | Switch; numbers | Object with `Character` | Speed that builds up and runs out | [`playground`](blender/playground.md#the-playground-example) |
| [The `Character`, `Radius`, `Height`, `Step` and `Jump` properties](characters/from-blender.md#the-character-radius-height-step-and-jump-properties) | Switch; numbers | Object | A capsule that walks on the collision | [`playground`](blender/playground.md#the-playground-example) |
| [The `MoveIntent`, `WalkSpeed`, `RunSpeed` and `CrouchSpeed` properties](characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) | Switch; numbers (metres a second) | Object with `Character` | It is walked by its intent, at these speeds | [`city`](city.md#the-city-example), [`playground`](blender/playground.md#the-playground-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [The `FaceMovement` property](characters/from-blender.md#the-facemovement-property) | Tick box, or radians a second | Object with `Character` | It turns the way it goes | [`playground`](blender/playground.md#the-playground-example) |
| [The `MoveRelativeTo` property](characters/from-blender.md#the-moverelativeto-property) | An object's name | Object with `MoveIntent` | Forward is away from that camera | [`playground`](blender/playground.md#the-playground-example) |
| [The `WalkOn` property](characters/from-blender.md#the-walkon-property) | Switch | Object with `MoveIntent` | It walks on the level it was placed in, when several are loaded | [`playground`](blender/playground.md#the-playground-example) |
| [The `Player` property](input/more.md#the-player-property) | 1 or 2 | Object | Which controller it obeys | [`city`](city.md#the-city-example), [`playground`](blender/playground.md#the-playground-example) |

## Sight, ground and following

Read once the game has registered them.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `LineOfSight`, `LookFor`, `Range`, `Cone`, `EyeHeight`, `Memory`, `Every` and `Blockers` properties](sight.md#the-lineofsight-lookfor-range-cone-eyeheight-memory-every-and-blockers-properties) | Layer bits, or an object's name; numbers | Object | It looks for something, and says when that is seen or lost | [`workflow`](workflow/example.md#the-workflow-example) |
| [The `Follow`, `Stiffness` and `Damping` properties](sight/following.md#the-follow-stiffness-and-damping-properties) | An object's name; numbers | Object | It follows another as if on a spring | [`playground`](blender/playground.md#the-playground-example) |
| [The `Follow2d` and `FollowSpeed` properties](sight/following.md#the-follow2d-and-followspeed-properties) | An object's name; pixels a second | 2D camera | It keeps that object in view | [`playground`](blender/playground.md#the-playground-example) |
| [The `GroundProbe` and `Lift` properties](sight/ground.md#the-groundprobe-and-lift-properties) | Numbers (metres) | Object | It knows the ground under it | [`playground`](blender/playground.md#the-playground-example) |
| [The `Rope`, `RopeSegments`, `RopeRadius` and `RopeCollide` properties](rope.md#the-rope-ropesegments-roperadius-and-ropecollide-properties) | Numbers; a switch | Object | A rope that hangs from here | [`rope`](rope.md#the-rope-example) |

## Hits and blasts

Read once the game has registered them.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `Hitbox`, `HitLength`, `HitHalf`, `Damage`, `DamageKind`, `Knock` and `HitOwner` properties](hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties) | Numbers; an object's name | Empty | A shape that hurts what it sweeps through | [`playground`](blender/playground.md#the-playground-example) |
| [The `HitboxWindow`, `HitboxWindowOff`, `HitboxFrom` and `HitboxTo` properties](hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties) | Event names, or seconds | Object with `Hitbox` | When the shape is on | [`playground`](blender/playground.md#the-playground-example) |
| [The `Blast`, `BlastOnHit`, `BlastDamage`, `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`, `BlastMask`, `BlastWalls`, `BlastEvery`, `BlastLife` and `BlastSpareHit` properties](blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) | Numbers; switches; text | Object | Damage round a point, at once, on a hit or at a death | [`blast`](blast/example.md#the-blast-example), [`playground`](blender/playground.md#the-playground-example) |
| [The `Hurtbox` property](hits.md#the-hurtbox-property) | An object's name | Object with a collider | [`playground`](blender/playground.md#the-playground-example) |

## Health, sides, pushes and deaths: the rules library's

Not the engine's: read in a game that uses [the library of rules](rules.md) and calls the
rule's `properties` function.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `Health` and `Invulnerable` properties](rules/health.md#the-health-and-invulnerable-properties) | Numbers | Object with a collider | [`blast`](blast/example.md#the-blast-example), [`playground`](blender/playground.md#the-playground-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [The `HealOnTouch` property](rules/health.md#the-healontouch-property) | Number | Object with `Trigger` | [`playground`](blender/playground.md#the-playground-example) |
| [The `ComeBack` and `ComeBackAt` properties](rules/health.md#the-comeback-and-comebackat-properties) | Number (seconds); an object's name | Object with `Health` | [`playground`](blender/playground.md#the-playground-example) |
| [The `Team` property](rules/sides-and-kinds.md#the-team-property) | Whole number, 0 to 255 | Object | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example), [`thicket`](rules/thicket.md#the-thicket-example), [`workflow`](workflow/example.md#the-workflow-example) |
| [The `HurtScale` property](rules/sides-and-kinds.md#the-hurtscale-property) | Number | Object with `Hurtbox` | [`playground`](blender/playground.md#the-playground-example) |
| [The `Resistance` and `ResistanceKind` properties](rules/sides-and-kinds.md#the-resistance-and-resistancekind-properties) | A number; a kind, 0 to 7 | Object with `Health` | [`thicket`](rules/thicket.md#the-thicket-example) |
| [The `KnockOnHit`, `KnockDrag`, `HitKind` and `MinDamage` properties](rules/pushes-and-deaths.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties) | Numbers | Object | [`playground`](blender/playground.md#the-playground-example), [`thicket`](rules/thicket.md#the-thicket-example) |
| [The `SoundOnDeath`, `DeathSoundVolume`, `BurstOnDeath` and `DeathBurstCount` properties](rules/pushes-and-deaths.md#the-soundondeath-deathsoundvolume-burstondeath-and-deathburstcount-properties) | A sound file, an object's name; numbers | Object with `Health` | [`playground`](blender/playground.md#the-playground-example) |
| [The `DespawnOnDeath` property](rules/pushes-and-deaths.md#the-despawnondeath-property) | Number (seconds) | Object with `Health` | [`thicket`](rules/thicket.md#the-thicket-example) |
| [The `BlastOnDeath` property](rules/pushes-and-deaths.md#the-blastondeath-property) | Number (metres), with the `Blast...` properties | Object with `Health` | [`blast`](blast/example.md#the-blast-example) |

## Distances and large worlds

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `SpawnRadius`, `LoadRadius` and `PropLodDistances` properties](tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties) | Numbers (metres); a list | A prop's marker | When its file is loaded, when it exists, which version shows | [`city`](city.md#the-city-example), [`fields`](tiles/examples.md#the-fields-example), [`streaming`](tiles/examples.md#the-streaming-example) |
| [The `DrawDistance`, `DrawRadius` and `DrawCell` properties](draw-distance.md#the-drawdistance-drawradius-and-drawcell-properties) | Numbers (metres) | Object or prop | How far it is drawn, how large it counts, the size of the ground's pieces | [`city`](city.md#the-city-example), [`draw-distance`](draw-distance.md#the-draw-distance-example), [`occluders`](occluders.md#the-occluders-example) |
| [The `Occluder`, `OccluderMargin` and `OccluderOnly` properties](occluders.md#the-occluder-occludermargin-and-occluderonly-properties) | Switch; number (metres) | Mesh object | What stands wholly behind it is not drawn | [`occluders`](occluders.md#the-occluders-example) |

## Cameras

Read once the game has registered it.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [The `FollowCamera`, `CameraDistance` and `CameraHeight` properties](camera.md#the-followcamera-cameradistance-and-cameraheight-properties) | An object's name; numbers (metres) | Camera | The camera follows it, this far behind and above | [`playground`](blender/playground.md#the-playground-example) |
