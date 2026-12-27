# From Blender to the PS2

How a game's Blender work is laid out, how to set up the export, what carries over, and
how the game uses it. Every example with 3D art is built exactly this way:
`examples/scene`, `examples/rally`, `examples/gallery`, `examples/hopper` and
`examples/puppet`. Open their `.blend` files next to this page.

![A converted scene on a real PS2](images/scene-ps2.jpg)

*`examples/scene` on a PS2, photographed through a capture card: a repeating texture, a
cut-out fence, a see-through pond, vertex colours, parents and two animations.*

Contents: [layout](#the-layout) · [exporters](#setting-up-the-exporters-step-by-step) ·
[in the game](#in-the-game) · [custom properties](blender-properties.md#behaviour-custom-properties) ·
[what carries over](#what-carries-over) · [materials](#materials) ·
[animations](animation.md#animations-the-blender-side) · [bones](animation.md#bones-the-blender-side) · [budgets](#budgets-what-a-ps2-can-take) ·
[what the tools print](#what-the-tools-print) · [common mistakes](#common-mistakes)

## The layout

```text
art/      Blender files: the sources, opened and edited by hand
assets/   what Blender exports; the game reads only this
src/      the game's Rust code
```

Edit in Blender, export, build, run. Each collection is exported as one glTF file
(`.glb`) named after the collection, and the prefix of the collection's name says what
it is and where it goes:

| Prefix | What | Export to | Loaded with |
|---|---|---|---|
| `LVL_` | the part of a level you see | `assets/levels/` | `Scenes::load_level("Name", ..)` |
| `COL_` | surfaces to collide with, never drawn | `assets/collision/` | comes with its level |
| `PROP_` | a thing used on its own | `assets/props/` | a `PropSpawn` object, or `Scenes::load("props/PROP_Name.scn", ..)` |
| `CH_` | a character | `assets/characters/` | `Scenes::load("characters/CH_Name.scn", ..)` |
| `DEV_` or none | not exported | | |

A level is the pair with the same name: `LVL_Island` and `COL_Island`. The collision
collection is optional (`examples/gallery` has none).

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

*Blender's Outliner for a small level. `LVL_Yard` is what you see and `COL_Yard` what you
collide with; `PROP_Lantern` and `CH_Walker` are exported on their own (the arrow beside
`PROP_Lantern` says it has an exporter); `DEV_Notes` stays in the `.blend`. `Rock_LOD1`
and `Rock_LOD2` are the coarser versions of `Rock` (see
[Level of detail](lod.md#made-by-hand-in-blender)).*

![Blender's 3D viewport: a flat yard with a wall along one side, a plank, a rock, a pond, a small lantern and three empties](images/blender/scene.png)

*The same level in the 3D viewport. The pictures of Blender on this page are all of this
small scene; a script builds it and takes them (`tools/doc-shots/run.sh`).*

Both the `.blend` files and the exported `.glb` files are committed. People without
Blender can then build the game, and a pull request shows which exports changed.

## Setting up the exporters, step by step

Blender 4.2 and newer can attach an exporter to a collection, so that one command
writes every file. Do this once per collection (the names are Blender 4.3's):

1. Save the `.blend` in the game's `art/` folder first, so that relative paths work.
2. In the **Outliner**, click the collection (say `PROP_Lantern`).
3. In the **Properties** editor open the **Collection** tab and find the **Exporters**
   panel. Press **+** and choose **glTF 2.0**.
4. In the exporter's settings:

   | Setting | Value | Why |
   |---|---|---|
   | **File Path** | `//../assets/props/PROP_Lantern.glb` | `//` means "next to the .blend"; the folder follows the prefix |
   | **Format** | glTF Binary (.glb) | one file, textures inside |
   | **Include → Data → Custom Properties** | on | properties are how objects get behaviour |
   | **Include → Data → Cameras** | on | a level's camera |
   | **Include → Data → Punctual Lights** | on | a level's sun |
   | **Transform → +Y Up** | on (the default) | the engine's up is +y |
   | **Data → Mesh → Vertex Color → Use Vertex Color** | Active | exports the active colour attribute |
   | **Animation → Animation → Animation mode** | NLA Tracks | one animation per track name (see [Animations](animation.md#animations-the-blender-side)) |

   Leave the rest at its defaults.
5. **File → Export → Export All Collections** writes every collection that has an
   exporter. (The **Export** button in the panel writes just that one.)

![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](images/blender/exporter.png)

*The Exporters panel of the collection `PROP_Lantern`, set up as in the table above.*

In Python the same settings are `export_format='GLB'`, `export_extras=True`,
`export_cameras=True`, `export_lights=True`, `export_animation_mode='NLA_TRACKS'` and
`export_vertex_color='ACTIVE'` on `collection.exporters[0].export_properties`; the
example `.blend` files were built by scripts that set exactly these.

Then build. `./x` converts whatever is in `assets/` before every build; there is no
separate import step.

## Why not load the .glb on the console

A `.glb` is text (JSON) plus PNG or JPEG pictures. Parsing and decoding those on a
294 MHz machine with 32 MB would cost seconds and megabytes at every load. So the build
(`tools/assets.py`, run by `./x`) turns each `.glb` into a `.scn` file the console reads
without parsing, and each texture into a palette picture of at most 256x256: a quarter
of the video memory of a full-colour one. The layout above is untouched: the converted
files live in `target/assets/<game>/` under the same folders and names, and the game
asks for `levels/LVL_Island.scn`.

## In the game

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    // LVL_Island and COL_Island, and the props its objects ask for.
    let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
    scenes.spawn(island, &mut commands);
    // A character, put on an entity of the game's own.
    let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
    let player = commands.spawn(Transform::IDENTITY).id();
    scenes.spawn_under(hero, player, &mut commands);
}
```

Spawning makes one entity per object, with Blender's name (Bevy's `Name` component),
its parent and its transform. `scenes.collision(island)` answers the two questions
walking needs: `ground(point, step)` (how high is the floor here?) and
`push_out(centre, radius)` (where can a ball this wide stand?). A
[`Character`](reference.md#character) asks both for you, with jumping, as in
`examples/hopper`. Rays, colliders and triggers are in
[Collision and movement](collision.md); the types are described in the
[Reference](reference.md#scenes).

**Axes and units.** One Blender unit is one metre is one unit in the game. Blender's up
is Z and the engine's is Y: a point at Blender (x, y, z) is at (x, z, −y) in the game.
The examples' characters are modelled facing Blender's **+Y** (which is −z in the game,
the way a Bevy camera looks), and their code turns them from there.

## Every property and name, in one table

Everything the build and the engine read from a Blender file, in one place, to check a
level against. Each has a short page of its own in
[Properties and names](properties.md): where to put it, its values and default,
what it becomes in the game, an example, **which example program shows it** and what the
converter prints. Names are spelt exactly, capitals included.

**Names.** These are plain names in Blender, not properties.

| Name | In one line | Example |
|---|---|---|
| [`LVL_<Name>`](#lvl_name-collections) | A collection: the part of a level you see | `LVL_Yard` |
| [`COL_<Name>`](#col_name-collections) | A collection: what you collide with in the level of the same name | `COL_Yard` |
| [`PROP_<Name>`](#prop_name-collections) | A collection: a thing used on its own, any number of times | `PROP_Lantern` |
| [`CH_<Name>`](#ch_name-collections) | A collection: a character, with its bones and animations | `CH_Walker` |
| [`DEV_<Name>`, or no prefix](#dev_name-collections) | A collection that is not exported | `DEV_Notes` |
| [`<name>_LOD1`, `_LOD2`, `_LOD3`](lod.md#name_lod1-_lod2-_lod3-object-names) | An object: a coarser version of `<name>`, shown from further away | `Rock_LOD1` |
| [`<name>`, `<name>.001`, ...](#marker-names-name-name001-name002) | Objects, usually empties: places the game asks for by name | `Bat.001` |
| [an NLA track's name](animation.md#animation-names-the-names-of-nla-tracks) | One animation | `Walk` |
| [a bone's name](animation.md#bone-names) | The bone is an entity with that name | `Hand.R` |
| [`<picture>.full.png`](2d/pictures.md#picturefullpng-file-names) | A picture file that keeps all its colours | `title.full.png` |

**Custom properties of an object** (Object tab → Custom Properties → New). A property
on a collection, a mesh or a material is not carried over.

| Property | In one line | Example |
|---|---|---|
| [`SpawnPoint`](levels/placing.md#the-spawnpoint-property) | Where the player starts, or one of several named places | `SpawnPoint` = `north gate` |
| [`PropSpawn`](levels/placing.md#the-propspawn-property) | That prop appears there | `PropSpawn` = `Lantern` |
| [`Rotate`](blender-properties.md#the-rotate-property) | The object turns about its own up axis | `Rotate` = `1.5` |
| [`ColliderMarker`](collision.md#the-collidermarker-property) | Part of the level's collision, not drawn | `ColliderMarker` = `1` |
| [`Trigger`](collision/colliders-and-triggers.md#the-trigger-property) | A place that tells the game when something enters or leaves it | `Trigger` = `sphere` |
| [`Layers`](collision/colliders-and-triggers.md#the-layers-property) | What a trigger is | `Layers` = `2` |
| [`Mask`](collision/colliders-and-triggers.md#the-mask-property) | What a trigger notices | `Mask` = `1` |
| [`NoGrab`](climbing.md#the-nograb-property) | In a `COL_` collection: none of its edges are grab points | `NoGrab` = on |
| [`Ledge`](climbing.md#the-ledge-property) | In a `COL_` collection: the open edges of its floors are grab points too | `Ledge` = on |
| [`Blend`](effects/blend-modes.md#the-blend-property) | Added to what is behind it (a glow) or taken away from it (shade) | `Blend` = `add` |
| [`ScrollU`](effects/moving-textures.md#the-scrollu-property) | The texture slides across | `ScrollU` = `0.25` |
| [`ScrollV`](effects/moving-textures.md#the-scrollv-property) | The texture slides down | `ScrollV` = `0.1` |
| [`NoFog`](effects/fog.md#the-nofog-property) | The game's fog leaves the object alone | `NoFog` = on |
| [`Event.<animation>.<name>`](animation.md#the-eventanimationname-property) | The game is told when the animation passes each time | `Event.Walk.Step` = `[0.25, 0.75]` |
| [`LodDistance`](lod.md#the-loddistance-property) | On `<name>_LOD1` to `_LOD3`: from how far away this version is shown | `LodDistance` = `12.0` |
| [`LodLevels`](lod/automatic.md#the-lodlevels-property) | How many coarser versions the converter makes | `LodLevels` = `3` |
| [`LodTopTriangles`](lod/automatic.md#the-lodtoptriangles-property) | The triangle budget the object itself is cut to | `LodTopTriangles` = `1500` |
| [`LodTopTexture`](lod/automatic.md#the-lodtoptexture-property) | The longest side its texture may keep | `LodTopTexture` = `128` |
| [`LodTriangles`](lod/automatic.md#the-lodtriangles-property) | Each coarser version's triangles | `LodTriangles` = `[0.25, 0.08]` |
| [`LodTextures`](lod/automatic.md#the-lodtextures-property) | Each coarser version's texture side | `LodTextures` = `[128, 64]` |
| [`LodColours`](lod/automatic.md#the-lodcolours-property) | Each coarser version's number of texture colours | `LodColours` = `[255, 64]` |
| [`LodDistances`](lod/automatic.md#the-loddistances-property) | From how far each coarser version is shown | `LodDistances` = `[10, 20]` |
| [`NoAutoLod`](lod/automatic.md#the-noautolod-property) | Nothing automatic for this object | `NoAutoLod` = on |
| [`AimTarget`](aim.md#the-aimtarget-property) | Aim assist helps onto the object, once the game registers the property | `AimTarget` = on |
| [`AimHeight`](aim.md#the-aimheight-property) | Beside `AimTarget`: metres above the object's origin to aim at | `AimHeight` = `1.6` |
| [any other name](blender-properties.md#your-own-properties) | Your game's own meaning | `Opens` = `Door` |

Rules for all of them:

- A value is a number, an on/off switch (which arrives as 1 or 0) or text. A list
  arrives only for `Event.…` and the `Lod…` settings; any other list is left out with
  a note in the build's output.
- "Anything" means the engine only looks at whether the property is there: `SpawnPoint`
  = 0 is still a spawn point. Remove the property to switch it off. (`NoGrab` and
  `Ledge` are the exception: 0 or off counts as not there.)
- An object keeps at most 255 properties, and a name is at most 255 bytes.
- The eight `Lod…` settings and `NoAutoLod` are for the converter and are not in the
  game's `Properties`. They can also be set for a whole game or a kind of model in
  `assets/lod.toml`: see [Automatic levels of detail](lod/automatic.md#where-settings-go).
- The exporter must have **Include → Custom Properties** on, or none of this arrives.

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
| Camera (perspective) | `Camera3d` |
| Sun lights, with colour and strength | A `Sun` each (used once the game has an `Ambient`); the first also sets the white `Light`'s direction. See [Coloured lights](lighting.md#suns-from-blender) |
| Object animation (location, rotation, scale keys) | Animations played by `AnimationPlayer` |
| Armature (bones), with its actions | A `Skin` on the mesh; bones are entities the animation moves |
| Custom properties on objects | `Properties`, and the components above |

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
| A texture | **Image Texture** → Base Color. Pack the image into the .blend (File → External Data → Pack Resources) | `PROP_Crate` in `gallery` |
| Vertex colours | **Color Attribute** node → Base Color (or multiplied with a colour by a Mix node set to Multiply) | `PROP_Toadstool` in `gallery`, the lawn in `scene` |
| A cut-out (leaves, fences) | The texture's **Alpha** → Math (**Less Than** 0.5) → Math (**Subtract**: 1 − that) → the BSDF's **Alpha**. Switch **Backface Culling** off in the material's Settings if it should be seen from behind | `PROP_Fern` in `gallery`, the fence in `scene` |
| See-through (glass, water) | BSDF **Alpha** below 1, and Settings → **Render Method**: Blended | `Glass` in `gallery`, the pond in `scene` |

A PS2 texture has sides that are powers of two. Other sizes are resized by the
converter (to at most 256 a side unless you pass `--max-size=512` to
`tools/gltf2scene.py` yourself) and reduced to 256 colours. Small textures with few
colours look best; the examples use 32x32 and 64x64.

Roughness, metallic and normal maps have nothing to act on: the console lights each
corner of a triangle once.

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

## What the tools print

For each `.glb` the build prints one line, which is the quickest check that an export
contains what you meant:

```text
gltf2scene: target/assets/hopper/levels/LVL_Pond.scn: 19 objects, 16 meshes, 336 triangles,
            0 textures (0 KB of video memory), 0 animations, 0 armatures, 19078 bytes
```

A `COL_` collection gets two more lines: how many grab points it has (see
[Grab points](blender-properties.md#grab-points)), and the lookup cell for its triangles.

Notes follow it when something was left out, and a few problems stop the build:

| Message | Meaning, and what to do |
|---|---|
| `assets: note: props/LVL_X.glb is a LVL_ collection; it belongs in levels/` | The file is in the wrong folder for its prefix. `load_level` looks in `levels/` and `collision/` |
| `note: object 'X': property 'Y' is neither a number nor text, left out` | Arrays and nested tables are not carried over; use a number, a switch or text |
| `note: material 'X': normalTexture left out` (also `occlusionTexture`, `emissiveTexture`) | Harmless: the console has no use for them |
| `note: material 'X': texture has no plain image, skipped` | The texture uses an image format extension; use PNG or JPEG |
| `note: mesh 'X': a part that is not triangles was left out` | Loose edges or points in the mesh |
| `note: camera 'X': only perspective cameras are carried over` | Switch the camera to Perspective |
| `note: animation 'X': shape keys left out` | Shape keys are not supported |
| `note: animation 'X': curves are played as straight lines` | Cubic spline keys were flattened; usually invisible |
| `gltf2scene: sparse accessors are not supported (in Blender, apply shape keys before exporting)` | Stops the build. Apply or remove shape keys |
| `gltf2scene: mesh 'X' has N corners; 65535 at most. Split it in Blender.` | Stops the build |
| `gltf2scene: object 'X' uses a raw matrix; export from Blender with TRS transforms` | Stops the build. The file did not come from Blender's exporter with default settings |
| `gltf2scene: armature 'X': a bone is outside the exported scene` | Stops the build. The armature is not in the exported collection: move it there |
| `gltf2scene: mesh 'X': more than 256 bones in one armature` | Stops the build |
| `level of detail 'X': ...` and its lines, `warning: X_LOD2: ... over its target` | The automatic levels of detail: see [What the build prints](lod/automatic.md#what-the-build-prints) |
| `gltf2scene: Pillow is not installed (pip install -r requirements.txt); it is needed to convert textures` | Stops the build. Install Pillow: see [Getting started](getting-started.md#python-packages) |

In the game, a scene that cannot be loaded is a `SceneError` (see the
[Reference](reference.md#sceneerror)); the examples turn it into a panic, whose message
appears on the TV.

## Common mistakes

- **The camera or the sun is missing in the game.** Include → Data → Cameras and
  Punctual Lights are off by default in the exporter.
- **The suns' colours do nothing.** The game has no `Ambient` resource: see
  [Coloured lights](lighting.md#suns-from-blender).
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

## The features of this chapter, one by one

### Scenes from Blender

#### What it is

A level, a prop or a character is made in Blender, exported as a glTF file (`.glb`) per
collection, and converted by the build into a `.scn` file the console reads without
parsing. Loading it gives its meshes and textures; spawning it makes one entity per
object, with Blender's name, parent and transform.

#### Turn it on

Name the collection by what it is (`LVL_`, `COL_`, `PROP_`, `CH_`), give it a glTF
exporter that writes into the game's `assets/` folder, and build with `./x`. In the
game, use the [`Scenes`](reference.md#scenes) resource.

#### Smallest example

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    // LVL_Island and COL_Island, and the props its objects ask for.
    let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
    scenes.spawn(island, &mut commands);
}
```

#### Settings and defaults

| Setting | What it is |
|---|---|
| `scenes.load_level(name, ..)` | `levels/LVL_<name>` with `collision/COL_<name>` if there is one, and the props it asks for |
| `scenes.load(path, ..)` | Any scene file by its place in `assets/`, with `.scn` for `.glb` |
| `scenes.load_prop(name, ..)`, `spawn_prop(name, transform, ..)` | `props/PROP_<name>`, once; then one more copy at a place |
| `scenes.spawn(scene, &mut commands)` | Makes the entities; returns the root, which carries the scene's `AnimationPlayer` |
| `scenes.spawn_under(scene, root, &mut commands)` | The same under an entity of your own |
| `scenes.collision(level)` | What to collide with in a level |
| `scenes.objects(scene)`, `marker(scene, name)` | What the file says, without spawning it |
| Exporter: Custom Properties, Cameras, Punctual Lights on; +Y Up; Vertex Color "Active"; Animation mode "NLA Tracks" | The settings the exporter needs; the rest stays at its defaults |

#### Blender properties

- Names: [`LVL_<Name>`](#lvl_name-collections), [`COL_<Name>`](#col_name-collections),
  [`PROP_<Name>`](#prop_name-collections), [`CH_<Name>`](#ch_name-collections),
  [`DEV_<Name>`](#dev_name-collections) collections.
- [`PropSpawn`](levels/placing.md#the-propspawn-property): a prop appears at the object.
- [`SpawnPoint`](levels/placing.md#the-spawnpoint-property), [`Rotate`](blender-properties.md#the-rotate-property),
  [`ColliderMarker`](collision.md#the-collidermarker-property): behaviour for a level's objects.
- [Your own properties](blender-properties.md#your-own-properties): anything else arrives as an entry of
  the entity's `Properties`.

#### Example program

- [`scene`](examples/scene.md): a level, its collision, two props and a character,
  laid out the way a Blender game is.
- [`gallery`](examples/gallery.md): props loaded and swapped by hand.
- [`rally`](examples/rally.md), [`hopper`](examples/hopper.md): whole games on
  Blender levels.

#### Used in

Every example in which `Scenes`, `SceneId` or `SceneError` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim.md#the-aim-targets-example) | `Scenes` at `examples/aim-targets/src/lib.rs` line 171; `SceneId` at line 136 |  |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Scenes` at `examples/auto-lod/src/lib.rs` line 102 |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Scenes` at `examples/bumps/src/lib.rs` line 268 |  |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Scenes` at `examples/cameras/src/lib.rs` line 185; `SceneId` at line 97 |  |
| [`climb`](climbing/climb.md#the-climb-example) | `Scenes` at `examples/climb/src/lib.rs` line 196; `SceneId` at line 104 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Scenes` at `examples/debugs/src/lib.rs` line 131 |  |
| [`dusk`](lighting/examples.md#the-dusk-example) | `Scenes` at `examples/dusk/src/lib.rs` line 110; `SceneId` at line 64 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Scenes` at `examples/extras/src/lib.rs` line 210; `SceneId` at line 108 |  |
| [`feet`](ik.md#the-feet-example) | `Scenes` at `examples/feet/src/lib.rs` line 137; `SceneId` at line 79 |  |
| [`gallery`](examples/gallery.md) | `Scenes` at `examples/gallery/src/lib.rs` line 103; `SceneId` at line 64 |  |
| [`gleamway`](examples/gleamway.md) | `Scenes` at `examples/gleamway/src/demo.rs` line 334; `SceneId` at `examples/gleamway/src/lib.rs` line 222 |  |
| [`grabs`](climbing.md#the-grabs-example) | `Scenes` at `examples/grabs/src/lib.rs` line 165; `SceneId` at line 119 |  |
| [`hopper`](examples/hopper.md) | `Scenes` at `examples/hopper/src/lib.rs` line 139; `SceneId` at line 76 |  |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Scenes` at `examples/lantern/src/lib.rs` line 218; `SceneId` at line 113 |  |
| [`layers`](animation.md#the-layers-example) | `Scenes` at `examples/layers/src/lib.rs` line 111; `SceneId` at line 74 |  |
| [`levels`](levels/example.md#the-levels-example) | `Scenes` at `examples/levels/src/lib.rs` line 197; `SceneId` at line 98 |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Scenes` at `examples/lod-props/src/lib.rs` line 184; `SceneId` at line 184 |  |
| [`motor`](characters.md#the-motor-example) | `Scenes` at `examples/motor/src/lib.rs` line 292 |  |
| [`puppet`](animation.md#the-puppet-example) | `Scenes` at `examples/puppet/src/lib.rs` line 98; `SceneId` at line 55 |  |
| [`rally`](examples/rally.md) | `Scenes` at `examples/rally/src/lib.rs` line 141; `SceneId` at line 134 |  |
| [`scene`](examples/scene.md) | `Scenes` at `examples/scene/src/lib.rs` line 78; `SceneId` at line 53 |  |
| [`surfaces`](effects.md#the-surfaces-example) | `Scenes` at `examples/surfaces/src/lib.rs` line 131 |  |
| [`walker`](characters.md#the-walker-example) | `Scenes` at `examples/walker/src/lib.rs` line 237; `SceneId` at line 141 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2** (objects, parents, materials,
  textures, camera, sun). `scene` takes 3.3 ms a frame there.
- Not carried over: shape keys, modifiers other than Armature unless applied,
  roughness, metal, normal maps, point and spot lights, orthographic cameras, the world
  background.
- Textures are at most 256x256 by default, with 256 colours; about 0.9 MB of video
  memory is left for all textures of a 3D game.

#### Guide and reference

- Guide: [From Blender to the PS2](#the-layout),
  [setting up the exporters](#setting-up-the-exporters-step-by-step),
  [what carries over](#what-carries-over)
- Reference: [`Scenes`](reference.md#scenes), [`SceneId`](reference.md#sceneid),
  [`SceneError`](reference.md#sceneerror)
- Related features: [Materials](models/materials.md#materials), [Animations from Blender](animation.md#animations-from-blender),
  [Level collision from Blender](collision.md#level-collision-from-blender),
  [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties)

## The Blender properties and names of this chapter

### `LVL_<Name>` collections

#### What it does

A collection whose name starts with `LVL_` is the part of a level you see: the ground,
the walls, the camera, the sun, and the empties that say where things go. With the
[`COL_`](#col_name-collections) collection of the same name it makes one level.

#### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Give the
collection a glTF exporter that writes to `assets/levels/LVL_<Name>.glb`.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

#### Value and default

| | |
|---|---|
| Value | The rest of the name is the level's name: `LVL_Island` is the level `Island`. Spelt exactly, capitals included |
| Default | A collection with no prefix is not exported at all |

#### What it becomes in the game

The scene that [`Scenes::load_level("<Name>", ..)`](reference.md#scenes) loads, from
`levels/LVL_<Name>.scn`, together with `collision/COL_<Name>.scn` if there is one and the
props its [`PropSpawn`](levels/placing.md#the-propspawn-property) objects ask for. See
[Scenes from Blender](#scenes-from-blender) and
[Switching and unloading levels](levels.md#switching-and-unloading-levels).

#### Example

In Blender, a collection named:

```text
LVL_Island        exported to //../assets/levels/LVL_Island.glb
```

In Rust:

```rust
let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
scenes.spawn(island, &mut commands);
```

#### Shown by

- [`scene`](examples/scene.md): `LVL_Hamlet`, the starter level, with `COL_Hamlet`.
- [`hopper`](examples/hopper.md): `LVL_Pond`, a platform level with its gems.
- [`rally`](examples/rally.md): `LVL_Circuit`, a race track.
- [`levels`](levels/example.md#the-levels-example) and [`gleamway`](examples/gleamway.md): `LVL_Hamlet`
  and `LVL_Pond`, switched between while the game runs.
- [`dusk`](lighting/examples.md#the-dusk-example): `LVL_Yard`, a level with baked light.
- [`gallery`](examples/gallery.md) and [`puppet`](animation.md#the-puppet-example): `LVL_Gallery`
  and `LVL_Tank`, levels with no `COL_` collection.
- [`aim-targets`](aim.md#the-aim-targets-example): `LVL_Range`, written by a script as Blender
  would export it.
- [`bumps`](collision/colliders-and-triggers.md#the-bumps-example): `LVL_Bumps`, a `.gltf` written by hand and loaded with
  `Scenes::load("levels/LVL_Bumps.scn", ..)`.

#### Used in

Every example in which `file:assets/levels/LVL_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim.md#the-aim-targets-example) | the file `examples/aim-targets/assets/levels/LVL_Range.glb` |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | the file `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |
| [`dusk`](lighting/examples.md#the-dusk-example) | the file `examples/dusk/assets/levels/LVL_Yard.glb` |  |
| [`gallery`](examples/gallery.md) | the file `examples/gallery/assets/levels/LVL_Gallery.glb` |  |
| [`gleamway`](examples/gleamway.md) | the file `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`grabs`](climbing.md#the-grabs-example) | the file `examples/grabs/assets/levels/LVL_Grabs.glb` |  |
| [`hopper`](examples/hopper.md) | the file `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](levels/example.md#the-levels-example) | the file `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`puppet`](animation.md#the-puppet-example) | the file `examples/puppet/assets/levels/LVL_Tank.glb` |  |
| [`rally`](examples/rally.md) | the file `examples/rally/assets/levels/LVL_Circuit.glb` |  |
| [`scene`](examples/scene.md) | the file `examples/scene/assets/levels/LVL_Hamlet.glb` |  |
| [`surfaces`](effects.md#the-surfaces-example) | the file `examples/surfaces/assets/levels/LVL_Surfaces.glb` |  |

#### Limits and messages

- A file in the wrong folder gets this line from the build, and `load_level` will not
  find it: `assets: note: props/LVL_X.glb is a LVL_ collection; it belongs in levels/`
- For each file the converter prints one line, for example
  `gltf2scene: target/assets/hopper/levels/LVL_Pond.scn: 19 objects, 16 meshes, 336
  triangles, ...`
- Objects in `levels/` get a triangle budget of 4,000 each from the
  [automatic levels of detail](lod/automatic.md#the-lodtoptriangles-property).
- The guide: [From Blender to the PS2: the layout](#the-layout).

### `COL_<Name>` collections

#### What it does

A collection whose name starts with `COL_` holds the surfaces of a level that things
collide with: floors, walls, ramps. It is never drawn. It belongs to the
[`LVL_`](#lvl_name-collections) collection of the same name, and it is optional.

#### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Give the
collection a glTF exporter that writes to `assets/collision/COL_<Name>.glb`. Keep its
meshes simple: plain boxes and slopes, far fewer triangles than what you see.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

#### Value and default

| | |
|---|---|
| Value | The rest of the name must be the level's name: `COL_Island` goes with `LVL_Island` |
| Default | No `COL_` collection: the level has collision only from its [`ColliderMarker`](collision.md#the-collidermarker-property) objects |

#### What it becomes in the game

The level's [`Collision`](reference.md#collision), which `scenes.collision(level)`
gives ([Level collision from Blender](collision.md#level-collision-from-blender)), and its grab
points, the [`Ledges`](reference.md#ledges) the converter finds in it
([Grab points and vaulting](climbing.md#grab-points-and-vaulting)).

#### Example

In Blender, a collection named:

```text
COL_Island        exported to //../assets/collision/COL_Island.glb
```

In Rust, it comes with its level:

```rust
let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
let floor = scenes.collision(island).and_then(|collision| collision.ground(point, 0.5));
```

#### Shown by

- [`scene`](examples/scene.md): `COL_Hamlet`, which the walker stands on.
- [`hopper`](examples/hopper.md): `COL_Pond`, the stones a character jumps between.
- [`rally`](examples/rally.md): `COL_Circuit`, the track's ground.
- [`dusk`](lighting/examples.md#the-dusk-example): `COL_Yard`, the floor the blob shadows lie on.
- [`levels`](levels/example.md#the-levels-example) and [`gleamway`](examples/gleamway.md): `COL_Hamlet`
  and `COL_Pond`, loaded and unloaded with their levels.

#### Used in

Every example in which `file:assets/collision/COL_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](lighting/examples.md#the-dusk-example) | the file `examples/dusk/assets/collision/COL_Yard.glb` |  |
| [`gleamway`](examples/gleamway.md) | the file `examples/gleamway/assets/collision/COL_Hamlet.glb` |  |
| [`grabs`](climbing.md#the-grabs-example) | the file `examples/grabs/assets/collision/COL_Grabs.glb` |  |
| [`hopper`](examples/hopper.md) | the file `examples/hopper/assets/collision/COL_Pond.glb` |  |
| [`levels`](levels/example.md#the-levels-example) | the file `examples/levels/assets/collision/COL_Hamlet.glb` |  |
| [`rally`](examples/rally.md) | the file `examples/rally/assets/collision/COL_Circuit.glb` |  |
| [`scene`](examples/scene.md) | the file `examples/scene/assets/collision/COL_Hamlet.glb` |  |

#### Limits and messages

- The build prints two more lines for a `COL_` file, for example
  `gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)`
  and a line starting `gltf2scene:   collision: lookup cell`.
- Too many triangles stops the build: `gltf2scene: the collision has N triangles; a level
  holds 65535 at most. Cut the level into tiles (one COL_ collection each), or make the
  collision coarser.`
- A level wider than 512 m gets a line starting `gltf2scene:   WARNING: the collision is`.
- A `COL_` file never gets automatic levels of detail.
- [`NoGrab`](climbing.md#the-nograb-property) and [`Ledge`](climbing.md#the-ledge-property) are read only on objects of this
  collection.
- The guide: [Level collision from Blender](collision.md#level-collision-from-blender).

### `PROP_<Name>` collections

#### What it does

A collection whose name starts with `PROP_` is a thing used on its own, any number of
times: a lantern, a gem, a crate, an enemy. It is made once, at the collection's origin,
and every copy in the game shares its meshes and textures.

#### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Model the
prop around the world's origin and give the collection a glTF exporter that writes to
`assets/props/PROP_<Name>.glb`.

![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](images/blender/exporter.png)

#### Value and default

| | |
|---|---|
| Value | The rest of the name is the prop's name: `PROP_Lantern` is the prop `Lantern` |
| Default | A collection with no prefix is not exported at all |

#### What it becomes in the game

A scene loaded from `props/PROP_<Name>.scn`. Three things place it:
a [`PropSpawn`](levels/placing.md#the-propspawn-property) property in a level (no code), and
`Scenes::load_prop` and `Scenes::spawn_prop` from code
([`Scenes`](reference.md#scenes)). See
[Markers and templates](levels/placing.md#markers-and-templates) and
[Scenes from Blender](#scenes-from-blender).

#### Example

In Blender, a collection named:

```text
PROP_Bat          exported to //../assets/props/PROP_Bat.glb
```

In Rust, one copy at each marker:

```rust
let bat = scenes
    .spawn_prop("Bat", at, &mut commands, &mut display, &mut meshes)
    .unwrap();
```

#### Shown by

- [`scene`](examples/scene.md): `PROP_Lantern` and `PROP_Flag`, placed by `PropSpawn`.
- [`hopper`](examples/hopper.md): `PROP_Gem`, five copies placed by `PropSpawn`.
- [`rally`](examples/rally.md): `PROP_PostRed`, `PROP_PostWhite`, `PROP_Tree` and
  `PROP_Sign`, 89 copies around the track.
- [`levels`](levels/example.md#the-levels-example): `PROP_Lantern` and `PROP_Gem`, copied onto markers
  with `spawn_prop`.
- [`gallery`](examples/gallery.md): five props shown one at a time, loaded from code.
- [`extras`](models/billboards-and-copies.md#the-extras-example): `PROP_Rock` and `PROP_Crate`, with `load_prop` and
  `spawn_prop`.
- [`auto-lod`](lod/examples.md#the-auto-lod-example): `PROP_Statue`, a high-detail model the converter
  cuts down.
- [`gleamway`](examples/gleamway.md): the lanterns, the flag and the gems of its levels.

#### Used in

Every example in which `file:assets/props/PROP_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | the file `examples/auto-lod/assets/props/PROP_Statue.glb` |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | the file `examples/extras/assets/props/PROP_Crate.glb` |  |
| [`gallery`](examples/gallery.md) | the file `examples/gallery/assets/props/PROP_Buoy.glb` |  |
| [`gleamway`](examples/gleamway.md) | the file `examples/gleamway/assets/props/PROP_Flag.glb` |  |
| [`hopper`](examples/hopper.md) | the file `examples/hopper/assets/props/PROP_Gem.glb` |  |
| [`levels`](levels/example.md#the-levels-example) | the file `examples/levels/assets/props/PROP_Flag.glb` |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | the file `examples/lod-props/assets/props/PROP_Urns.glb` |  |
| [`rally`](examples/rally.md) | the file `examples/rally/assets/props/PROP_PostRed.glb` |  |
| [`scene`](examples/scene.md) | the file `examples/scene/assets/props/PROP_Flag.glb` |  |

#### Limits and messages

- The first `spawn_prop` of a prop reads its file, which stops the game for a moment:
  load it with the level (`levels.switch_to("Cave").with_prop("Bat")`) or with
  `load_prop`.
- A file in the wrong folder: `assets: note: levels/PROP_X.glb is a PROP_ collection; it
  belongs in props/`
- Objects in `props/` get a triangle budget of 2,000 each from the
  [automatic levels of detail](lod/automatic.md#the-lodtoptriangles-property).
- The guide: [Templates](levels/placing.md#templates) and
  [the layout](#the-layout).

### `CH_<Name>` collections

#### What it does

A collection whose name starts with `CH_` is a character: its meshes, its armature if
it has one, and its animations. The game loads it by its file's name and puts it on an
entity of its own.

#### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Put the
armature in the collection too. Give the collection a glTF exporter that writes to
`assets/characters/CH_<Name>.glb`, with **Animation mode: NLA Tracks**.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

#### Value and default

| | |
|---|---|
| Value | The rest of the name is the character's name: `CH_Hero` |
| Default | A collection with no prefix is not exported at all |

#### What it becomes in the game

A scene loaded with
[`Scenes::load("characters/CH_<Name>.scn", ..)`](reference.md#scenes).
Spawned, its root has an [`AnimationPlayer`](reference.md#animationplayer), and a
boned mesh has a [`Skin`](reference.md#skin). See
[Scenes from Blender](#scenes-from-blender),
[Animations from Blender](animation.md#animations-from-blender) and
[Bones and skins](animation.md#bones-and-skins).

#### Example

In Blender, a collection named:

```text
CH_Hero           exported to //../assets/characters/CH_Hero.glb
```

In Rust:

```rust
let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
let player = commands.spawn(Transform::IDENTITY).id();
scenes.spawn_under(hero, player, &mut commands);
```

#### Shown by

- [`scene`](examples/scene.md): `CH_Walker`, made of separate rigid parts.
- [`puppet`](animation.md#the-puppet-example) and [`extras`](models/billboards-and-copies.md#the-extras-example): `CH_Lumen`, a
  fish of 200 triangles on 5 bones.
- [`hopper`](examples/hopper.md): `CH_Hopper`. [`rally`](examples/rally.md): `CH_Car`.
- [`levels`](levels/example.md#the-levels-example) and [`gleamway`](examples/gleamway.md): `CH_Walker`.
- [`climb`](climbing/climb.md#the-climb-example), [`feet`](ik.md#the-feet-example) and
  [`layers`](animation.md#the-layers-example): `CH_Climber`, `CH_Strider` and `CH_Layered`, boned
  figures written by scripts as Blender would export them.

#### Used in

Every example in which `file:assets/characters/CH_*` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | the file `examples/climb/assets/characters/CH_Climber.glb` |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | the file `examples/extras/assets/characters/CH_Lumen.glb` |  |
| [`feet`](ik.md#the-feet-example) | the file `examples/feet/assets/characters/CH_Strider.glb` |  |
| [`gleamway`](examples/gleamway.md) | the file `examples/gleamway/assets/characters/CH_Walker.glb` |  |
| [`hopper`](examples/hopper.md) | the file `examples/hopper/assets/characters/CH_Hopper.glb` |  |
| [`layers`](animation.md#the-layers-example) | the file `examples/layers/assets/characters/CH_Layered.glb` |  |
| [`levels`](levels/example.md#the-levels-example) | the file `examples/levels/assets/characters/CH_Walker.glb` |  |
| [`puppet`](animation.md#the-puppet-example) | the file `examples/puppet/assets/characters/CH_Lumen.glb` |  |
| [`rally`](examples/rally.md) | the file `examples/rally/assets/characters/CH_Car.glb` |  |
| [`scene`](examples/scene.md) | the file `examples/scene/assets/characters/CH_Walker.glb` |  |

#### Limits and messages

- The examples' characters are modelled facing Blender's **+Y**, and their code turns
  them from there.
- A boned mesh is bent on the main CPU every frame: keep it to a few hundred triangles.
  Objects in `characters/` get a triangle budget of 1,000 each from the
  [automatic levels of detail](lod/automatic.md#the-lodtoptriangles-property).
- `gltf2scene: armature 'X': a bone is outside the exported scene` stops the build: the
  armature is not in the collection.
- A file in the wrong folder: `assets: note: props/CH_X.glb is a CH_ collection; it
  belongs in characters/`
- The guide: [From Blender to the PS2: in the game](#in-the-game).

### `DEV_<Name>` collections

#### What it does

A collection whose name starts with `DEV_`, or has none of the four prefixes, stays in
the `.blend` file. It is the place for notes, reference pictures, size guides and
things not finished yet.

#### Where to put it in Blender

It is the name of a **collection** in the Outliner, not a custom property. Do not give
it an exporter: **File → Export → Export All Collections** writes only the collections
that have one.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)

#### Value and default

| | |
|---|---|
| Value | Any name: `DEV_Notes`, `DEV_Reference` |
| Default | A collection without `LVL_`, `COL_`, `PROP_` or `CH_` is treated the same way |

#### What it becomes in the game

Nothing. No file is written for it, so the build and the game never see it. The other
four prefixes are [`LVL_`](#lvl_name-collections), [`COL_`](#col_name-collections), [`PROP_`](#prop_name-collections) and
[`CH_`](#ch_name-collections); see [Scenes from Blender](#scenes-from-blender).

#### Example

In Blender, a collection named:

```text
DEV_Notes         no exporter, no file
```

In Rust there is nothing to write: the game cannot ask for it.

#### Shown by

No example shows this yet. The small scene of the Blender screenshots
(`tools/doc-shots/blender_shots.py`) has a `DEV_Notes` collection with one object,
`Reference`, which is what the picture above shows.

#### Used in

Every example in which `"DEV_` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

**None.** No example's code or assets have it.

#### Limits and messages

- The prefix itself is a habit, not a rule the tools check: what keeps a collection out
  of the game is that it has no exporter. A `DEV_` collection that is given an exporter
  into `assets/` is converted like any other file.
- The build prints nothing about it.
- The guide: [From Blender to the PS2: the layout](#the-layout).

### Marker names: `<name>`, `<name>.001`, `<name>.002`

#### What it does

A marker is an object that says "something goes here" and nothing else. The game asks
for it by its name, so the name is the contract between the level and the code. Copies
that share the start of a name are a family: every bat, every crate.

#### Where to put it in Blender

It is the name of an **object**, usually an empty (Add → Empty → Plain Axes) in a
`LVL_` collection. Duplicate it with Shift+D: Blender numbers the copies `Bat.001`,
`Bat.002` by itself.

#### Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included; at most 255 bytes |
| Default | Every object already has a name, so every object can be asked for |

#### What it becomes in the game

A place the game reads from the file, with no entity needed:
`scenes.marker(level, "<name>")` for one and `scenes.markers(level, "<name>")` for all
whose names start so, in the order of their names
([`Scenes`](reference.md#scenes)). `scenes.entity_named` gives the entity spawned
for one. See [Markers and templates](levels/placing.md#markers-and-templates).

#### Example

In Blender, three empties:

```text
Bat
Bat.001
Bat.002
```

In Rust:

```rust
let door: Option<Transform> = scenes.marker(level, "Door");
for (name, at) in scenes.markers(level, "Bat") { /* a bat at each */ }
```

#### Shown by

- [`levels`](levels/example.md#the-levels-example): `markers(level, "Lantern.")` in the hamlet and
  `markers(level, "Stone.")` in the pond; a prop is copied onto each with `spawn_prop`.
- [`gleamway`](examples/gleamway.md): `scenes.marker(level, "Goal")` is where the pond
  level ends.
- [`layers`](animation.md#the-layers-example), [`climb`](climbing/climb.md#the-climb-example) and
  [`feet`](ik.md#the-feet-example): `scenes.entity_named(player, name)` finds a bone's
  entity by its name.

#### Used in

Every example in which `.marker` or `.markers` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `.marker` at `examples/gleamway/src/demo.rs` line 605 |  |
| [`levels`](levels/example.md#the-levels-example) | `.marker` at `examples/levels/src/lib.rs` line 594; `.markers` at line 348 |  |
| [`surfaces`](effects.md#the-surfaces-example) | `.marker` at `examples/surfaces/src/lib.rs` line 142 |  |

#### Limits and messages

- `markers` matches the **start** of a name: `markers(level, "Bat")` also finds an
  object called `Battery`. End a family's name with a dot (`"Bat."`) if that can happen,
  and name the first one `Bat.000`.
- A marker's rotation and scale arrive too. A marker inside another object is given
  where it ends up in the level, after its parents.
- Any object can be a marker, not only an empty.
- A level that should say which prop appears where, with no code, uses
  [`PropSpawn`](levels/placing.md#the-propspawn-property) instead. A named place for the player is a
  [`SpawnPoint`](levels/placing.md#the-spawnpoint-property).
- The tools print nothing about markers.
- The guides: [Markers and templates](blender-properties.md#markers-and-templates) and
  [Finding things by name](levels/placing.md#finding-things-by-name).
