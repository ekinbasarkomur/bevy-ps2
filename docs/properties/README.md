# Properties and names

Everything the build and the engine read from a Blender file has a short page here: the
custom properties of an object (Object tab → Custom Properties → New) and the names
that mean something (a collection's prefix, an object's ending). Each page says what it
does, where to put it in Blender, its values and default, what it becomes in the game,
an example in Blender and in Rust, **which example program shows it**, and what the
converter prints about it.

- How a Blender file is laid out, exported and loaded: [From Blender to the PS2](../BLENDER.md).
- What the properties drive: [Features](../features/README.md).
- The programs that show them: [Examples](../examples/README.md).

Names are spelt exactly, capitals included. A property on a collection, a mesh or a
material is not carried over: put it on the object. The tables below are written by
`tools/doc-page.py index` from the pages; to add a property,
`tools/doc-page.py property <Name>` ([Contributing](../../CONTRIBUTING.md#docs)).

## Naming conventions

Plain names in Blender and in `assets/`, not properties: the prefix of a collection's name, the ending of an object's or a file's name.

| Property or name | What it does | Shown by |
|---|---|---|
| [`LVL_<Name>` collections](LVL.md) | A collection whose name starts with `LVL_` is the part of a level you see: the ground, the walls, the camera, the sun, and the empties that say where things go | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md), [`dusk`](../examples/dusk.md), [`gallery`](../examples/gallery.md), [`puppet`](../examples/puppet.md), [`aim-targets`](../examples/aim-targets.md), [`bumps`](../examples/bumps.md) |
| [`COL_<Name>` collections](COL.md) | A collection whose name starts with `COL_` holds the surfaces of a level that things collide with: floors, walls, ramps | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`dusk`](../examples/dusk.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [`PROP_<Name>` collections](PROP.md) | A collection whose name starts with `PROP_` is a thing used on its own, any number of times: a lantern, a gem, a crate, an enemy | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`levels`](../examples/levels.md), [`gallery`](../examples/gallery.md), [`extras`](../examples/extras.md), [`auto-lod`](../examples/auto-lod.md), [`gleamway`](../examples/gleamway.md) |
| [`CH_<Name>` collections](CH.md) | A collection whose name starts with `CH_` is a character: its meshes, its armature if it has one, and its animations | [`scene`](../examples/scene.md), [`puppet`](../examples/puppet.md), [`extras`](../examples/extras.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md), [`climb`](../examples/climb.md), [`feet`](../examples/feet.md), [`layers`](../examples/layers.md) |
| [`DEV_<Name>` collections](DEV.md) | A collection whose name starts with `DEV_`, or has none of the four prefixes, stays in the `.blend` file | none yet |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](LOD-names.md) | An object named after another one with `_LOD1`, `_LOD2` or `_LOD3` at the end is a coarser version of it: the same thing with fewer triangles, shown instead from further away. `Rock_LOD1` belongs to `Rock` | [`extras`](../examples/extras.md), [`auto-lod`](../examples/auto-lod.md) |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](marker-names.md) | A marker is an object that says "something goes here" and nothing else | [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md), [`layers`](../examples/layers.md), [`climb`](../examples/climb.md), [`feet`](../examples/feet.md) |
| [Animation names: the names of NLA tracks](animation-names.md) | Every NLA track name becomes one animation of the exported collection | [`scene`](../examples/scene.md), [`puppet`](../examples/puppet.md), [`extras`](../examples/extras.md), [`gallery`](../examples/gallery.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md), [`climb`](../examples/climb.md), [`feet`](../examples/feet.md), [`layers`](../examples/layers.md) |
| [Bone names](bone-names.md) | Each bone of an armature becomes an entity with the bone's name | [`extras`](../examples/extras.md), [`layers`](../examples/layers.md), [`climb`](../examples/climb.md), [`feet`](../examples/feet.md), [`puppet`](../examples/puppet.md), [`scene`](../examples/scene.md) |
| [`<picture>.full.png` file names](full-png.md) | A picture whose file name ends in `.full.png` keeps all its colours | none yet |

## Level and spawning

Where things start and what appears where.

| Property or name | What it does | Shown by |
|---|---|---|
| [`SpawnPoint`](SpawnPoint.md) | Marks where the player starts | [`scene`](../examples/scene.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md), [`hopper`](../examples/hopper.md), [`bumps`](../examples/bumps.md), [`dusk`](../examples/dusk.md) |
| [`PropSpawn`](PropSpawn.md) | A prop appears at the object: the level itself says which prop goes where, with no code | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [`Rotate`](Rotate.md) | The object turns about its own up axis, all the time: a windmill's hub, a sign, a gem that should catch the eye | [`scene`](../examples/scene.md), [`hopper`](../examples/hopper.md), [`rally`](../examples/rally.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |

## Collision and triggers

What is solid, what notices being walked into, and which edges can be grabbed.

| Property or name | What it does | Shown by |
|---|---|---|
| [`ColliderMarker`](ColliderMarker.md) | Makes an object of a level part of the level's collision, and stops it being drawn | [`scene`](../examples/scene.md), [`levels`](../examples/levels.md), [`gleamway`](../examples/gleamway.md) |
| [`Trigger`](Trigger.md) | Makes the object a place that tells the game when something enters or leaves it: a pressure plate, a door zone, a finish line | [`bumps`](../examples/bumps.md) |
| [`Layers`](Layers.md) | Says what a trigger **is**, one bit per kind of thing | [`bumps`](../examples/bumps.md) |
| [`Mask`](Mask.md) | Says what a trigger **notices**: the kinds of thing, one bit each, that it makes pairs with | [`bumps`](../examples/bumps.md) |
| [`NoGrab`](NoGrab.md) | None of the object's edges are grab points (ledges) | none yet |
| [`Ledge`](Ledge.md) | The open edges of the object's floors are grab points (ledges) too | none yet |

## Rendering and materials

How an object is drawn.

| Property or name | What it does | Shown by |
|---|---|---|
| [`Blend`](Blend.md) | The object is added to what is behind it (a glow: a flame, a lamp's halo, a beam of light) or taken away from it (shade, dark smoke), instead of covering it | none yet |
| [`ScrollU`](ScrollU.md) | The object's texture slides **across** it, all the time: water, lava, a conveyor belt | none yet |
| [`ScrollV`](ScrollV.md) | The object's texture slides **down** it, all the time: a waterfall, rain on glass, a belt | none yet |
| [`NoFog`](NoFog.md) | The game's fog leaves the object alone: it keeps its own colour at any distance | [`mist`](../examples/mist.md) |

## Animation

Moments of an animation the game is told about.

| Property or name | What it does | Shown by |
|---|---|---|
| [`Event.<animation>.<name>`](Event.md) | Names a moment in an animation that the game is told about: the frame a foot lands, for the footstep sound; the frame a sword connects | [`extras`](../examples/extras.md) |

## Levels of detail

The first eight are settings for the converter ([Automatic levels of detail](../features/automatic-lod.md)): they are used while the game is built and are not in the game's `Properties`. `LodDistance` is read when the game runs ([Level of detail by distance](../features/lod.md)).

| Property or name | What it does | Shown by |
|---|---|---|
| [`LodLevels`](LodLevels.md) | How many coarser versions of the object the converter makes while the game is built | [`auto-lod`](../examples/auto-lod.md) |
| [`LodTopTriangles`](LodTopTriangles.md) | The triangle budget of the object itself, the version seen up close | none yet |
| [`LodTopTexture`](LodTopTexture.md) | The largest size the object's texture may keep, for the version seen up close | none yet |
| [`LodTriangles`](LodTriangles.md) | How many triangles each coarser version of the object has: one number per version, as a share of the top version or as a count | [`auto-lod`](../examples/auto-lod.md) |
| [`LodTextures`](LodTextures.md) | How large the texture of each coarser version of the object is: one number per version | none yet |
| [`LodColours`](LodColours.md) | How many colours the texture of each coarser version keeps: one number per version | none yet |
| [`LodDistances`](LodDistances.md) | From how far away each coarser version of the object is shown: one distance per version, in metres from the camera | [`auto-lod`](../examples/auto-lod.md) |
| [`NoAutoLod`](NoAutoLod.md) | Switches the automatic levels of detail off for one object | none yet |
| [`LodDistance`](LodDistance.md) | Says from how far away a coarser version of an object is shown | [`extras`](../examples/extras.md), [`auto-lod`](../examples/auto-lod.md) |

## Aim and gameplay

Read when the game registers the component ([Properties that become components](../features/properties-as-components.md)).

| Property or name | What it does | Shown by |
|---|---|---|
| [`AimTarget`](AimTarget.md) | Marks the object as something that may be aimed at | [`aim-targets`](../examples/aim-targets.md) |
| [`AimHeight`](AimHeight.md) | Lifts the point that aim assist aims at above the object's origin | [`aim-targets`](../examples/aim-targets.md) |

## Your own properties

Any other name is your game's own.

| Property or name | What it does | Shown by |
|---|---|---|
| [Your own properties](your-own.md) | Any custom property the engine does not know is yours: `Health`, `Opens`, `Waypoint` | [`aim-targets`](../examples/aim-targets.md), [`rally`](../examples/rally.md), [`hopper`](../examples/hopper.md), [`gleamway`](../examples/gleamway.md), [`gallery`](../examples/gallery.md), [`bumps`](../examples/bumps.md) |
