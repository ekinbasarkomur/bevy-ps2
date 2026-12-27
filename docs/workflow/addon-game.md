# The Scene / Game tab

What belongs to the whole file and not to one object: which game it is for, the
export, and the check. It is the panel "Scene / Game" in the 3D view's sidebar and
"bevy-ps2" in the Properties editor's Scene tab.

![The Scene / Game tab after Check scene](../images/workflow/panel-game.png)

## Which game

| Row | What |
|---|---|
| **List** | The game's `assets/properties.json`. Empty: the add-on uses the one it found by walking up from the .blend, and says which ("Found by itself: //../assets/properties.json"). A path chosen here is stored relative to the .blend |
| **Assets** | The game's assets folder, where the export goes and where pickers look for files. Empty: the folder the list is in |

`//` is Blender's sign for "the folder of this .blend".

## Export for bevy-ps2

One button instead of an exporter set up for each collection
([the long way](../BLENDER.md#setting-up-the-exporters-step-by-step) still works).
It:

1. marks every collection instance ([Placing copies](addon-copies.md));
2. exports each collection that has a role to its folder:
   `LVL_Yard` → `assets/levels/LVL_Yard.glb`, `PROP_Lamp` → `assets/props/PROP_Lamp.glb`,
   `COL_` → `assets/collision/`, `CH_` → `assets/characters/`;
3. uses the settings the converter expects, taken from the list file: glTF Binary,
   custom properties on, cameras and lights on, animations as NLA tracks, the active
   vertex colours, Y up.

Each file is written around its collection's **Instance Offset** (Properties, the
Collection tab, Instancing; 0, 0, 0 unless set): that point of the .blend is the zero of
the file, and Blender draws a copy of the collection from the same point. So props can
stand side by side in one .blend, and a level far from the middle. A `COL_` collection
without an offset takes that of its `LVL_`. Nothing in the .blend moves.

`DEV_` collections and collections without a prefix are skipped. **What is exported**
(fold it open) lists every collection with its file, and the settings.

Then build the game as always: `./x pc <game>`. The add-on does not run the build.

## Mark copies

Writes `InstanceOf` (and `PropSpawn` for a prop) on every collection instance of the
scene: [Placing copies](addon-copies.md). Saving and exporting do it too; the button
is for seeing the result at once.

## Hints in the 3D view

The tick box: [Hints in the 3D view](addon-hints.md).

## The game's level-of-detail settings

If the game has `assets/lod.toml`, a folding section shows its lines, read-only. Edit
the file in a text editor; the Object panel's
[Levels of detail](addon-lod.md) section shows what applies to each object.

## Check scene

Goes through every object and collection of the file and lists what the game would
not understand. Each entry is a button with the object's name: **click it to select
that object**, and the Object panel shows the same problem in red, with its fix.

| It finds | Level |
|---|---|
| Everything [the converter checks](validation.md#every-check): unknown names, wrong types, ranges, choices, references to objects | as there |
| A `Kind` or `Spawner` the game does not have | error (red) |
| A reference to a prop, character or level that neither the .blend nor the assets folder has; to a picture or sound file that is not in the assets folder; to an animation or spawn point the .blend does not have | warning |
| A property only a registering game reads, which this game does not register (`AimTarget` without `app.property::<AimTarget>(..)`) | warning |
| A collection instance that is not marked | warning |
| A collection instance of something that is neither `PROP_` nor `CH_` | warning |
| `<name>_LOD1` without an object `<name>`, or with another parent | warning |
| A collection whose prefix is in small letters (`lvl_Yard`) | warning |
| A `PROP_`, `CH_`, `COL_`, `LVL_` or `DEV_` collection inside an exported collection: its objects would be exported with that one too ([Collections inside collections](addon-roles.md#collections-inside-collections)) | warning |
| A plain collection inside an exported one that is switched off in the view layer: exported all the same | note |
| An object with properties in no exported collection | note |
| `COL_X` without `LVL_X`; a prop with several top-level objects (only the first by name is its root) | note |

The line under the button says how many there are, or "nothing wrong".

## Fix renamed

Appears when the list has an entry for a property that was renamed in Rust
(`.renamed_from("WalkSpeed")`). It renames that property on **every object of the
file**, keeping each value, and checks again.

## Try changing

Each is a step of `tools/blender/test-addon.sh`, on a scene like the one in the
picture.

| Do | What happens |
|---|---|
| Press **Check scene** on the yard with its three planted mistakes | "5 to look at": the unknown kind `Gost` (red), `Brightnes` with "did you mean", `Brightness` 9 out of range, `WalkSpeed` renamed, `Weight` as text |
| Click **Ghost** in the list | The object `Ghost` is selected and active |
| Press **Fix renamed** | `WalkSpeed` = 2.0 becomes `Speed` = 2.0 on the crate; four entries are left |
| Press **Export for bevy-ps2** in a game folder with `PROP_Lamp`, `CH_Guard` and `LVL_Yard` | `assets/characters/CH_Guard.glb`, `assets/levels/LVL_Yard.glb` and `assets/props/PROP_Lamp.glb` are written; the converter takes them without a warning, and the `.scn` has every property set in the panel |

Back to [the overview](README.md)
