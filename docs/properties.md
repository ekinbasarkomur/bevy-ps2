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
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | The level's name | Collection | A collection whose name starts with `LVL_` is the part of a level you see: the ground, the walls, the camera, the sun, and the empties that say where things go | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example), [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`dusk`](lighting/examples.md#the-dusk-example), [`gallery`](examples/gallery.md), [`gleamway`](examples/gleamway.md), [`grabs`](climbing.md#the-grabs-example), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`puppet`](animation/bones.md#the-puppet-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md), [`surfaces`](effects.md#the-surfaces-example) |
| [`COL_<Name>` collections](blender/names.md#col_name-collections) | The level's name | Collection | A collection whose name starts with `COL_` holds the surfaces of a level that things collide with: floors, walls, ramps | [`dusk`](lighting/examples.md#the-dusk-example), [`gleamway`](examples/gleamway.md), [`grabs`](climbing.md#the-grabs-example), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md) |
| [`PROP_<Name>` collections](blender/names.md#prop_name-collections) | A name | Collection | A collection whose name starts with `PROP_` is a thing used on its own, any number of times: a lantern, a gem, a crate, an enemy | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`gallery`](examples/gallery.md), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`lod-props`](lod/examples.md#the-lod-props-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md) |
| [`CH_<Name>` collections](blender/names.md#ch_name-collections) | A name | Collection | A collection whose name starts with `CH_` is a character: its meshes, its armature if it has one, and its animations | [`climb`](climbing/climb.md#the-climb-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`feet`](ik.md#the-feet-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`layers`](animation/layers.md#the-layers-example), [`levels`](levels/example.md#the-levels-example), [`puppet`](animation/bones.md#the-puppet-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md) |
| [`DEV_<Name>` collections](blender/names.md#dev_name-collections) | Any name | Collection | A collection whose name starts with `DEV_`, or has none of the four prefixes, stays in the `.blend` file | none yet |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](lod.md#name_lod1-_lod2-_lod3-object-names) | The fine object's name + `_LOD1`…`_LOD3` | Mesh object | An object named after another one with `_LOD1`, `_LOD2` or `_LOD3` at the end is a coarser version of it, shown instead from further away. `Rock_LOD1` belongs to `Rock` | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](blender/names.md#marker-names-name-name001-name002) | Any name; `.001`, `.002` for copies | Object (usually an empty) | A marker is an object that says "something goes here" and nothing else | [`gleamway`](examples/gleamway.md), [`levels`](levels/example.md#the-levels-example), [`surfaces`](effects.md#the-surfaces-example) |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | Any name, spelt exactly | NLA track | Every NLA track name becomes one animation of the exported collection | [`climb`](climbing/climb.md#the-climb-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`feet`](ik.md#the-feet-example), [`gleamway`](examples/gleamway.md), [`layers`](animation/layers.md#the-layers-example), [`puppet`](animation/bones.md#the-puppet-example), [`scene`](examples/scene.md) |
| [Bone names](animation/bones.md#bone-names) | Any name, spelt exactly | Bone | Each bone of an armature becomes an entity with the bone's name | [`climb`](climbing/climb.md#the-climb-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`feet`](ik.md#the-feet-example), [`layers`](animation/layers.md#the-layers-example), [`levels`](levels/example.md#the-levels-example) |
| [`<picture>.full.png` file names](2d/pictures.md#picturefullpng-file-names) | `.full` before `.png` | Picture file in `assets/` | A picture whose file name ends in `.full.png` keeps all its colours | [`fullcolour`](2d/pictures.md#the-fullcolour-example) |

## Level and spawning

Where things start and what appears where.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`SpawnPoint`](levels/placing.md#the-spawnpoint-property) | Anything; text names the place | Object (usually an empty) | Marks where the player starts | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`dusk`](lighting/examples.md#the-dusk-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`scene`](examples/scene.md) |
| [`PropSpawn`](levels/placing.md#the-propspawn-property) | Text: the prop's name | Object (usually an empty) | A prop appears at the object: the level itself says which prop goes where, with no code | [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md) |
| [`Rotate`](blender-properties.md#the-rotate-property) | Number (radians a second) | Object | The object turns about its own up axis, all the time: a windmill's hub, a sign, a gem that should catch the eye | [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md), [`levels`](levels/example.md#the-levels-example), [`rally`](examples/rally.md), [`scene`](examples/scene.md) |

## Collision and triggers

What is solid, what notices being walked into, and which edges can be grabbed.

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`ColliderMarker`](collision.md#the-collidermarker-property) | Anything (presence counts) | Mesh object | Makes an object of a level part of the level's collision, and stops it being drawn | [`gleamway`](examples/gleamway.md), [`levels`](levels/example.md#the-levels-example), [`scene`](examples/scene.md) |
| [`Trigger`](collision/colliders-and-triggers.md#the-trigger-property) | Anything (a box); `sphere` for a ball | Empty | Makes the object a place that tells the game when something enters or leaves it: a pressure plate, a door zone, a finish line | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) |
| [`Layers`](collision/colliders-and-triggers.md#the-layers-property) | Whole number, 0 to 65535 (bits) | Object with `Trigger` | Says what a trigger **is**, one bit per kind of thing | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) |
| [`Mask`](collision/colliders-and-triggers.md#the-mask-property) | Whole number, 0 to 65535 (bits) | Object with `Trigger` | Says what a trigger **notices**: the kinds of thing, one bit each, that it makes pairs with | [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) |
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
| [`Event.<animation>.<name>`](animation/mixing-and-events.md#the-eventanimationname-property) | Number or list of numbers (seconds) | Object of the character | Names a moment in an animation that the game is told about: the frame a foot lands, the frame a sword connects | [`extras`](models/billboards-and-copies.md#the-extras-example) |

## Levels of detail

The first eight are settings for the converter ([Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail)): they are used while the game is built and are not in the game's `Properties`. `LodDistance` is read when the game runs ([Level of detail by distance](lod.md#level-of-detail-by-distance)).

| Property or name | Value | On what | What it does | Shown by |
|---|---|---|---|---|
| [`LodLevels`](lod/automatic.md#the-lodlevels-property) | Whole number, 0 to 3 | Mesh object, or `assets/lod.toml` | How many coarser versions of the object the converter makes | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTopTriangles`](lod/automatic.md#the-lodtoptriangles-property) | Number (a count, or a share up to 1.0) | Mesh object, or `assets/lod.toml` | The triangle budget of the object itself, the version seen up close | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTopTexture`](lod/automatic.md#the-lodtoptexture-property) | Whole number (pixels a side) | Mesh object, or `assets/lod.toml` | The largest size the object's texture may keep, for the version seen up close | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTriangles`](lod/automatic.md#the-lodtriangles-property) | Number or list (a count, or a share) | Mesh object, or `assets/lod.toml` | How many triangles each coarser version has: one number per version, as a share of the top version or as a count | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodTextures`](lod/automatic.md#the-lodtextures-property) | Number or list (pixels a side) | Mesh object, or `assets/lod.toml` | How large the texture of each coarser version is: one number per version | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodColours`](lod/automatic.md#the-lodcolours-property) | Number or list (2 to 256) | Mesh object, or `assets/lod.toml` | How many colours the texture of each coarser version keeps: one number per version | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodDistances`](lod/automatic.md#the-loddistances-property) | Number or list (metres) | Mesh object, or `assets/lod.toml` | From how far away each coarser version is shown: one distance per version, in metres from the camera | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`NoAutoLod`](lod/automatic.md#the-noautolod-property) | Tick box (on or off) | Mesh object, or `assets/lod.toml` | Switches the automatic levels of detail off for one object | [`lod-props`](lod/examples.md#the-lod-props-example) |
| [`LodDistance`](lod.md#the-loddistance-property) | Number (metres) | Mesh object named `_LOD1`…`_LOD3` | Says from how far away a coarser version of an object is shown | [`auto-lod`](lod/examples.md#the-auto-lod-example), [`extras`](models/billboards-and-copies.md#the-extras-example), [`lod-props`](lod/examples.md#the-lod-props-example) |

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
| [Your own properties](blender-properties.md#your-own-properties) | Number, tick box or text | Object | Any custom property the engine does not know is yours: `Health`, `Opens`, `Waypoint` | [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example), [`bumps`](collision/colliders-and-triggers.md#the-bumps-example), [`gleamway`](examples/gleamway.md), [`hopper`](examples/hopper.md) |
