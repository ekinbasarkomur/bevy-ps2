# From Blender to the PS2

A level, a prop or a character is modelled in Blender and ends up on the console's
screen. This chapter follows it the whole way: how the Blender file is laid out, how to
set up the export once, what the build makes of the exported files, what survives the
journey and what does not, and the few lines of Rust that load the result.

![The hamlet in Blender's 3D viewport: a lawn with a brick hut, a fence, a windmill, a pond, a flag and a small figure](images/blender/hamlet-level.png)
*`examples/scene/art/Hamlet.blend` in Blender: a hut, a windmill, a pond, a flag and the
character. The crosses and lines are empties: places where the game puts something.*

![The same hamlet in the game: the figure stands on the lawn in front of the hut and the windmill](images/examples/scene.png)
*The same file in the game (`./x pc scene --run`).*

![A converted scene on a real PS2](images/scene-ps2.jpg)
*`examples/scene` on a PS2, photographed through a capture card: a repeating texture, a
cut-out fence, a see-through pond, vertex colours, parents and two animations.*

The way in four steps:

```text
1. Blender     one collection per thing, named LVL_..., COL_..., PROP_... or CH_...
2. Export      each collection writes one .glb file into the game's assets/ folder
3. Build       ./x turns every .glb into a .scn file and palette textures
4. The game    scenes.load_level("Hamlet", ..) and scenes.spawn(level, ..)
```

Every example with 3D art from Blender is built exactly this way: `examples/scene`,
`examples/rally`, `examples/gallery`, `examples/hopper`, `examples/puppet`,
`examples/dusk` and `examples/extras`. Open their `.blend` files (in each example's
`art/` folder) next to this chapter. The pictures of Blender here were taken with
Blender 5.1; the collection exporters they show exist since Blender 4.2.

## In this chapter

- [The layout](#the-layout): the folders of a game and the five prefixes of collection
  names.
- [Setting up the exporters, step by step](#setting-up-the-exporters-step-by-step): once
  per collection, then one menu entry writes every file.
- [The converter](#the-converter-from-glb-to-scn): what the build does with a `.glb`.
- [What carries over](#what-carries-over), [Materials](#materials) and
  [Budgets](#budgets-what-a-ps2-can-take): what to model, and how much of it.
- [What the tools print](#what-the-tools-print) and [Common mistakes](#common-mistakes).
- [Scenes from Blender](blender/in-the-game.md#scenes-from-blender): the game's side, the `Scenes` resource.
- [Every property and name, in one table](blender/in-the-game.md#every-property-and-name-in-one-table).
- The names Blender must use, one section each: [`LVL_`](blender/names.md#lvl_name-collections),
  [`COL_`](blender/names.md#col_name-collections), [`PROP_`](blender/names.md#prop_name-collections),
  [`CH_`](blender/names.md#ch_name-collections), [`DEV_`](blender/names.md#dev_name-collections) and
  [marker names](blender/names.md#marker-names-name-name001-name002).
- [Related chapters](#related-chapters).

Custom properties (how an object gets behaviour) have a chapter of their own:
[Properties in Blender, components in the game](blender-properties.md).

## The layout

A game keeps three folders side by side, and the game itself reads only one of them:

```text
art/      Blender files: the sources, opened and edited by hand
assets/   what Blender exports; the game reads only this
src/      the game's Rust code
```

Edit in Blender, export, build, run. A **collection** is Blender's folder for objects
(the Outliner, top right, lists them). Each collection is exported as one glTF file
(`.glb`) named after the collection, and the prefix of the collection's name says what
it is and where it goes:

| Prefix | What | Export to | Loaded with |
|---|---|---|---|
| [`LVL_`](blender/names.md#lvl_name-collections) | the part of a level you see | `assets/levels/` | `Scenes::load_level("Name", ..)` |
| [`COL_`](blender/names.md#col_name-collections) | surfaces to collide with, never drawn | `assets/collision/` | comes with its level |
| [`PROP_`](blender/names.md#prop_name-collections) | a thing used on its own | `assets/props/` | a `PropSpawn` object, or `Scenes::load("props/PROP_Name.scn", ..)` |
| [`CH_`](blender/names.md#ch_name-collections) | a character | `assets/characters/` | `Scenes::load("characters/CH_Name.scn", ..)` |
| [`DEV_`](blender/names.md#dev_name-collections) or none | not exported | | |

A level is the pair with the same name: `LVL_Hamlet` and `COL_Hamlet`. The collision
collection is optional (`examples/gallery` has none).

![Blender's Outliner for Hamlet.blend: the collections CH_Walker, COL_Hamlet, LVL_Hamlet, PROP_Lantern and PROP_Flag, each with its objects](images/blender/hamlet-outliner.png)
*The Outliner of `examples/scene/art/Hamlet.blend`: one character, one level as a pair,
two props. The small arrow between a collection's box and its name says that the
collection has an exporter.*

![Only the collision collection in the viewport: a flat floor with a rim, an L-shaped wall and a block, all grey](images/blender/hamlet-collision.png)
*`COL_Hamlet` alone: what the player collides with. Compare it with the first picture of
this chapter, which is the same file with this collection hidden: the hut is an L of two
walls here, the windmill a block, and a rim keeps the player on the lawn.*

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)
*All five prefixes in one small file. `DEV_Notes` stays in the `.blend`. `Rock_LOD1` and
`Rock_LOD2` are the coarser versions of `Rock` (see
[Level of detail](lod.md#made-by-hand-in-blender)).*

![Blender's 3D viewport: a flat yard with a wall along one side, a plank, a rock, a pond, a small lantern and three empties](images/blender/scene.png)
*That small file in the 3D viewport. A script builds it and takes its pictures
(`tools/doc-shots/run.sh`); several chapters use them.*

Both the `.blend` files and the exported `.glb` files are committed. People without
Blender can then build the game, and a pull request shows which exports changed.

**Axes and units.** One Blender unit is one metre is one unit in the game. Blender's up
is Z and the engine's is Y: a point at Blender (x, y, z) is at (x, z, −y) in the game.
The examples' characters are modelled facing Blender's **+Y** (which is −z in the game,
the way a Bevy camera looks), and their code turns them from there.

## Setting up the exporters, step by step

**Why:** an exporter attached to a collection remembers the file's path and every
setting. You set it up once, and from then on one menu entry writes every file of the
game. Do this once per collection:

1. Save the `.blend` in the game's `art/` folder first, so that relative paths work.
2. In the **Outliner**, click the collection (say `LVL_Hamlet`).
3. In the **Properties** editor open the **Collection** tab (the white box) and find the
   **Exporters** panel. Press **+** and choose **glTF 2.0**.
4. In the exporter's settings:

   | Setting | Value | Why |
   |---|---|---|
   | **File Path** | `//../assets/levels/LVL_Hamlet.glb` | `//` means "next to the .blend"; the folder follows the prefix |
   | **Format** | glTF Binary (.glb) | one file, textures inside |
   | **Include → Data → Custom Properties** | on | properties are how objects get behaviour |
   | **Include → Data → Cameras** | on | a level's camera |
   | **Include → Data → Punctual Lights** | on | a level's sun |
   | **Transform → +Y Up** | on (the default) | the engine's up is +y |
   | **Data → Mesh → Vertex Colors → Use Vertex Color** | Active | exports the active colour attribute |
   | **Animation → Animation Mode** | NLA Tracks | one animation per track name (see [Animations from Blender](animation.md#animations-from-blender)) |

   Leave the rest at its defaults.
5. **File → Export All Collections** writes every collection that has an exporter. (The
   **Export All** button in the panel writes the exporters of that one collection.)

![The Collection tab of Blender's Properties editor for LVL_Hamlet: the Exporters panel with one glTF 2.0 exporter, File Path //../assets/levels/LVL_Hamlet.glb, Format glTF Binary, and Custom Properties, Cameras, Punctual Lights and +Y Up ticked](images/blender/exporter-hamlet.png)
*Steps 3 and 4: the Exporters panel of `LVL_Hamlet`. The first six rows of the table are
in view.*

![Further down the same panel: under Data, Mesh, Vertex Colors, the setting Use Vertex Color is Active](images/blender/exporter-vertex-colours.png)
*Scroll down in the same panel: **Data → Mesh → Vertex Colors → Use Vertex Color** is
set to **Active**.*

![The Animation part of the same panel: Animation Mode is NLA Tracks](images/blender/exporter-animation.png)
*Further down still: **Animation → Animation Mode** is **NLA Tracks**.*

![Blender's File menu, with the entry Export All Collections under Import and Export](images/blender/export-all-collections.png)
*Step 5: the entry is in the **File** menu itself, right under **Export**.*

With **NLA Tracks**, an animation's name in the game is the name of its track in
Blender's Nonlinear Animation editor, not the name of the action:

![Blender's Nonlinear Animation editor for the walker: under Arm.L and Arm.R two tracks each, called Walk and Idle](images/blender/nla-walker.png)
*The walker's arms in `Hamlet.blend`: every animated object has a track `Walk` and a
track `Idle`. All tracks called `Walk` together are the animation `Walk`
([Animation names](animation.md#animation-names-the-names-of-nla-tracks)).*

In Python the same settings are `export_format='GLB'`, `export_extras=True`,
`export_cameras=True`, `export_lights=True`, `export_animation_mode='NLA_TRACKS'` and
`export_vertex_color='ACTIVE'` on `collection.exporters[0].export_properties`.
`tools/doc-shots/blender_shots.py` sets up an exporter this way, in its function `build`.

Then build. `./x` converts whatever is in `assets/` before every build; there is no
separate import step.

## The converter: from .glb to .scn

**Why:** a `.glb` is text (JSON) plus PNG or JPEG pictures. Parsing and decoding those
on a 294 MHz machine with 32 MB would cost seconds and megabytes at every load. So the
build turns each `.glb` into a `.scn` file the console reads without parsing, and each
texture into a palette picture of at most 256x256: a quarter of the video memory of a
full-colour one.

`./x` runs `tools/assets.py` before every build, for the PC, the web and the console
alike. It walks the game's `assets/` folder and hands each `.glb` or `.gltf` to
`tools/gltf2scene.py` (its function `convert`). The layout is untouched: the converted
files live in `target/assets/<game>/` under the same folders and names, and the game
asks for `levels/LVL_Hamlet.scn`.

```text
assets/levels/LVL_Hamlet.glb      ->  target/assets/scene/levels/LVL_Hamlet.scn
                                      and one .qoi picture per texture beside it
assets/collision/COL_Hamlet.glb   ->  target/assets/scene/collision/COL_Hamlet.scn
assets/props/PROP_Lantern.glb     ->  target/assets/scene/props/PROP_Lantern.scn
```

What `convert` does with one file:

1. reads the objects with their names, parents, positions, rotations and scales;
2. reads the meshes and cuts each into one part per material;
3. resizes every texture to sides that are powers of two and reduces it to 256 colours;
4. keeps each object's custom properties (function `properties_of`; see
   [Properties in Blender, components in the game](blender-properties.md));
5. keeps cameras, suns, animations and armatures;
6. makes coarser versions of heavy meshes, if the game asks for them
   ([Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail));
7. for a `COL_` file, also works out a lookup grid for its triangles and finds the
   edges a character can grab ([Grab points](climbing.md#grab-points-and-vaulting));
8. prints one line about the file ([What the tools print](#what-the-tools-print)).

You can run the converter by hand on one file to see what it says, without building:

```sh
python3 tools/gltf2scene.py examples/scene/assets/levels/LVL_Hamlet.glb /tmp/out levels/
```

The second argument is the folder to write to, the third the folder inside `assets/`
the file will be loaded from (the scene names its textures by it). `--max-size=512`
lets textures keep up to 512 pixels a side instead of 256.

The format of a `.scn` file is described at the top of `crates/bevy_ps2/src/scene.rs`,
which reads it.

## What carries over

| In Blender | On the PS2 |
|---|---|
| Objects, names, parenting | One entity per object with a `Name`, a `Transform` and its parent |
| Mesh, smooth and flat shading, sharp edges | A `Mesh3d`; shading follows the exported normals |
| Several materials on one mesh | One `Mesh3d` per material (the extra ones as children) |
| Principled BSDF base colour, image texture | `Mesh3d::color`, `Mesh3d::texture` (repeating as in Blender) |
| Vertex colours (colour attribute) | Multiplied into the colour |
| A material made with an Emission shader | Baked: shown exactly as painted, no light on it (`Mesh3d::unlit`); see [Baked light](lighting.md#in-blender-an-emission-material) |
| Alpha clipped by nodes / render method "Blended" | `AlphaMode::Cutout` / `AlphaMode::Blend` |
| Custom property `Blend` = `add` or `subtract` on the object | `Blend::Add` / `Blend::Subtract` on its meshes; see [Glows](effects/blend-modes.md#the-blend-property) |
| Backface culling off | `Mesh3d::double_sided` |
| Camera (perspective) | `Camera3d` (the first camera of the file) |
| Sun lights, with colour and strength | A `Sun` each (used once the game has an `Ambient`); the first also sets the white `Light`'s direction. See [Suns from Blender](lighting.md#suns-from-blender) |
| Object animation (location, rotation, scale keys) | Animations played by `AnimationPlayer` |
| Armature (bones), with its actions | A `Skin` on the mesh; bones are entities the animation moves |
| Custom properties on objects | `Properties`, and the components the engine or the game makes of them ([Properties in Blender](blender-properties.md)) |

Not carried over: shape keys, modifiers other than Armature unless you apply them,
roughness, metal, normal maps, point and spot lights (a point light arrives as
an object, but only a sun lights anything), orthographic cameras, the world background.

## Materials

Colours look as they do in Blender's colour picker: pick a colour by its hex value or by
eye and that is what the TV shows. (Blender stores colours as amounts of light; the
converter encodes them for a screen.)

| For | Set up the material like this | Example |
|---|---|---|
| A plain colour | Principled BSDF, **Base Color** | most things |
| A texture | **Image Texture** → Base Color. Pack the image into the .blend (File → External Data → Pack Resources) | the hut's `Planks` in `scene`, `PROP_Crate` in `gallery` |
| Vertex colours | **Color Attribute** node → Base Color (or multiplied with a colour by a Mix node set to Multiply) | the lawn in `scene`, `PROP_Toadstool` in `gallery` |
| A cut-out (leaves, fences) | The texture's **Alpha** → Math (**Less Than** 0.5) → Math (**Subtract**: 1 − that) → the BSDF's **Alpha**. Switch **Backface Culling** off in the material's Settings if it should be seen from behind | the fence in `scene`, `PROP_Fern` in `gallery` |
| See-through (glass, water) | BSDF **Alpha** below 1, and Settings → **Render Method**: Blended | the pond in `scene`, `Glass` in `gallery` |

The pictures below are all of `examples/scene/art/Hamlet.blend`. A material's nodes are
in the **Shader Editor** (or the Shading workspace); its Settings are in the
**Material** tab of the Properties editor (the red ball).

**A texture.** One Image Texture node, its Color plugged into Base Color:

![Blender's shader editor: an Image Texture node, set to Repeat, plugged into the Base Color of a Principled BSDF](images/blender/material-texture.png)
*The material `Planks` of the hut and the windmill. The node's third box says **Repeat**
(Blender's default): the texture tiles in the game as it does here.*

**Vertex colours.** A mesh keeps colours per corner in a **colour attribute**. Paint them
in Vertex Paint mode; the list is in the Data tab (the green triangle):

![The Data tab of the object Ground: the panel Color Attributes with one attribute called Color, of the kind Face Corner, Byte Color](images/blender/vertex-colours-panel.png)
*The lawn's colour attribute. The exporter writes the active one (the highlighted row).*

![The lawn in the viewport, showing only its vertex colours: soft patches of green, blue-green and pink](images/blender/vertex-colours-viewport.png)
*What is painted on the lawn, shown alone (viewport shading → Color → Attribute).*

![Blender's shader editor: a Color Attribute node goes into input A of a Mix node set to Multiply, whose input B is a green colour; the result goes into Base Color](images/blender/material-vertex-colours.png)
*The lawn's material `Grass`: the painted colours multiplied with one green. In the game
the mesh's corner colours are multiplied into the material's colour in the same way.*

**A cut-out.** The texture's alpha decides, pixel by pixel, whether the surface is there
at all:

![Blender's shader editor: an Image Texture's Alpha goes through a Less Than node and a Subtract node, framed and labelled Alpha Clip, into the Alpha of the Principled BSDF](images/blender/material-cutout.png)
*The material `Fence`: the two Math nodes cut the picture at alpha 0.5. In the game this
is `AlphaMode::Cutout`.*

![The Material tab's Settings panel for Fence: Backface Culling, Camera is not ticked](images/blender/material-fence.png)
*`Fence`, Settings: **Backface Culling → Camera** is off, so the fence is seen from both
sides (`Mesh3d::double_sided`).*

**See-through.** Alpha below 1 in the Principled BSDF, and:

![The Material tab's Settings panel for Pond: Render Method is Blended](images/blender/material-pond.png)
*The material `Pond`, Settings: **Render Method** is **Blended**. In the game this is
`AlphaMode::Blend`.*

A PS2 texture has sides that are powers of two. Other sizes are resized by the
converter (to at most 256 a side unless you pass `--max-size=512` to
`tools/gltf2scene.py` yourself) and reduced to 256 colours. Small textures with few
colours look best; the examples use 32x32 and 64x64.

Roughness, metallic and normal maps have nothing to act on: the console lights each
corner of a triangle once. How a material is drawn, and how to make one in code, is in
[Materials](models/materials.md#materials).

## Budgets: what a PS2 can take

The PC and web builds enforce the memory limits below, so a scene that loads there
loads on the console. They cannot tell you whether it is fast enough: only a console
can ([Performance](performance.md)).

| What | Budget | Why |
|---|---|---|
| Triangles on screen | Measured so far: Pebble Rally, about 1,060 triangles in 105 meshes, takes 6.4 ms of a 20 ms frame with everything included. Start from there | the frame budget |
| Meshes | Fewer, larger ones are cheaper than many small ones: each mesh has a fixed cost | per-mesh set-up on the main CPU |
| Corners per mesh | 65,535 | 16-bit indices |
| Texture size | 256x256 at most by default | video memory |
| All textures together | about 0.9 MB in a 3D game (1.5 MB in a 2D one) | 4 MB of video memory minus the screen buffers and the depth buffer |
| Camera near and far | keep far / near under about 200 | the depth buffer has 16 bits |
| One triangle on screen | under 2047 pixels wide | larger ones are cut by the engine; cut huge ground planes into tiles |
| A boned mesh | a few hundred triangles | bent on the main CPU every frame |

`./x pc <game> --report` lists a game's meshes, textures and sizes against these budgets.

## What the tools print

For each `.glb` the build prints one line, which is the quickest check that an export
contains what you meant:

```text
gltf2scene: target/assets/hopper/levels/LVL_Pond.scn: 19 objects, 16 meshes, 336 triangles,
            0 textures (0 KB of video memory), 0 animations, 0 armatures, 19078 bytes
```

A `COL_` collection gets two more lines: how many grab points it has (see
[Grab points](climbing.md#grab-points-and-vaulting)), and the lookup cell for its
triangles.

Notes follow it when something was left out, and a few problems stop the build:

| Message | Meaning, and what to do |
|---|---|
| `assets: note: props/LVL_X.glb is a LVL_ collection; it belongs in levels/` | The file is in the wrong folder for its prefix. `load_level` looks in `levels/` and `collision/` |
| `note: object 'X': property 'Y' is neither a number nor text, left out` | Lists and nested tables are not carried over; use a number, a switch or text |
| `note: material 'X': normalTexture left out` (also `occlusionTexture`, `emissiveTexture`) | Harmless: the console has no use for them |
| `note: material 'X': texture has no plain image, skipped` | The texture uses an image format extension; use PNG or JPEG |
| `note: mesh 'X': a part that is not triangles was left out` | Loose edges or points in the mesh |
| `note: camera 'X': only perspective cameras are carried over` | Switch the camera to Perspective |
| `note: light 'X': only sun lights are used; this one is carried over as an empty` | A point or spot light. It lights nothing |
| `note: animation 'X': shape keys left out` | Shape keys are not supported |
| `note: animation 'X': curves are played as straight lines` | Cubic spline keys were flattened; usually invisible |
| `gltf2scene: sparse accessors are not supported (in Blender, apply shape keys before exporting)` | Stops the build. Apply or remove shape keys |
| `gltf2scene: mesh 'X' has N corners; 65535 at most. Split it in Blender.` | Stops the build |
| `gltf2scene: object 'X' uses a raw matrix; export from Blender with TRS transforms` | Stops the build. The file did not come from Blender's exporter with default settings |
| `gltf2scene: armature 'X': a bone is outside the exported scene` | Stops the build. The armature is not in the exported collection: move it there |
| `gltf2scene: mesh 'X': more than 256 bones in one armature` | Stops the build |
| `level of detail 'X': ...` and its lines, `warning: X_LOD2: ... over its target` | The automatic levels of detail: see [What the build prints](lod/automatic.md#what-the-build-prints) |
| `gltf2scene: Pillow is not installed (pip install -r requirements.txt); it is needed to convert textures` | Stops the build. Install Pillow: see [Getting started](getting-started.md#python-packages) |

In the game, a scene that cannot be loaded is a `SceneError` (see
[Scenes from Blender](blender/in-the-game.md#scenes-from-blender)); the examples turn it into a panic, whose
message appears on the TV.

## Common mistakes

- **The camera or the sun is missing in the game.** Include → Data → Cameras and
  Punctual Lights are off by default in the exporter.
- **The suns' colours do nothing.** The game has no `Ambient` resource: see
  [Suns from Blender](lighting.md#suns-from-blender).
- **A baked level is lit twice, or too dark.** Its material still has a Principled BSDF:
  see [Baked light](lighting.md#in-blender-an-emission-material).
- **Properties do nothing.** "Custom Properties" is off in the exporter, the property is
  on the mesh or the collection instead of the object, or its name is spelt differently
  (`Propspawn` is not `PropSpawn`).
- **A prop does not appear.** `PropSpawn = "Lantern"` needs `assets/props/PROP_Lantern.glb`;
  the value is the name without the prefix.
- **Nothing to stand on.** The level has no `COL_` collection of the same name, or it was
  exported somewhere other than `assets/collision/`.
- **An animation has the wrong name, or is missing.** With NLA Tracks the name is the
  *track's*, not the action's, and an action that was never pushed down to a track is
  not an animation of its own.
- **Uneven scale gives odd lighting.** Apply transforms (Ctrl+A → All Transforms) on mesh
  objects scaled differently along their axes: lighting assumes even scale.
- **A huge ground plane flickers or shows one flat colour.** Subdivide it into tiles of
  10 to 20 metres: a triangle may not span more than 2047 pixels, and light is worked out
  per corner.
- **Faces are missing from one side.** They face away. Recalculate normals (Shift+N in
  Edit Mode), or switch Backface Culling off for things without thickness.
- **Textures look blurred.** Their sides were not powers of two and were resized. Make
  them 32, 64, 128 or 256 pixels.
- **Distant surfaces flicker through each other.** The camera's far distance is too many
  times its near distance for a 16-bit depth buffer: raise near, lower far.
- **The export has no pictures.** The textures are not packed into the `.blend` and the
  paths broke; pack them.

**Check quickly on the PC or the web** (`./x pc mygame --run`, `./x web mygame --run`):
the picture comes from a software model of the PS2's graphics chip under the same
limits.

## Related chapters

- [A playground set up in Blender alone](blender/playground.md): what to click and what to
  type for hits, a character, a camera and more, with no code that names an object.
- [Properties in Blender, components in the game](blender-properties.md): how an object
  gets behaviour from a custom property.
- [Spawn points, markers and templates](levels/placing.md) and
  [Levels and loading](levels.md): placing things, switching levels, loading screens.
- [Collision](collision.md): what a `COL_` collection is used for.
- [Animation](animation.md): tracks, bones and events from Blender.
- [Materials](models/materials.md#materials), [Lighting](lighting.md) and
  [Level of detail](lod.md): what the game makes of materials, suns and `_LOD` names.
- [The `scene` example](examples/scene.md), the program this chapter leans on.
- [Reference](reference.md#scenes): `Scenes`, `SceneId`, `SceneError`.
