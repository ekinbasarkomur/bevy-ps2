# Roles: what a name makes of a collection

bevy-ps2 has no export settings per object. **Names decide**: a collection whose name
starts with `LVL_` is a level, and so on
([The layout](../BLENDER.md#the-layout)). The panel's **Role** section says what the
names make of the selected object, and has buttons that do the renaming.

![The Role section, with its buttons open](../images/workflow/panel-role.png)

## What it says

| Line | Meaning |
|---|---|
| "In LVL_Yard: a level, exported to assets/levels/" | The object is in an exported collection, and where its file goes |
| "In Collection: not exported" (with a warning sign) | The object is in no collection with a role: the game never sees it |
| "A coarser version of 'Rock' (level 1), by its name" | The object is called `Rock_LOD1`: [Level of detail](../BLENDER.md#level-of-detail) |
| "A copy of PROP_Lamp" | It is a collection instance: [Placing copies](addon-copies.md) |
| "Shown as CH_Guard, which its kind loads in the game" | A collection instance used only to see the kind's figure in Blender |
| "The root of PROP_Lamp: its values are every copy's defaults" | The first top-level object of a prop or character collection: [Copies](overrides.md) |

## The prefixes

| Prefix | Role | Exported to |
|---|---|---|
| `LVL_` | A level: what you see | `assets/levels/` |
| `COL_` | A level's collision; never drawn | `assets/collision/` |
| `PROP_` | A prop: placed any number of times | `assets/props/` |
| `CH_` | A character, with bones and animations | `assets/characters/` |
| `DEV_`, or none | Notes and references | not exported |

Capitals matter: `lvl_Yard` has no role. **Check scene** points it out.

## Collections inside collections

In Godot nodes sit inside nodes, and that nesting *is* the scene. Here two different
things nest, and they mean different things:

- **Objects inside objects** (a lamp's head parented to its post) are the scene tree.
  The parenting is exported as it is, and the game's entities have the same parents.
- **Collections** are not nodes. An exported collection is **a file**, and a collection
  inside it is only a folder for the eye.

The rule, as Blender's exporter does it (tried with Blender 5.1; the add-on's test
exports each case and reads the file):

> **A collection is exported with every object of every collection inside it, at any
> depth, whatever those collections are called.**

![The Outliner: a level with a plain collection and a prop inside it; a collision collection; props kept in a plain collection](../images/workflow/outliner-nesting.png)

| In the picture | What is exported | Is it what it looks like? |
|---|---|---|
| `Street`, a plain collection inside `LVL_City` | `Kerb` and `Sign` are in `levels/LVL_City.glb`, beside `Road`. The collection itself leaves no trace: no object, no entity, no name in the game | Yes. Use plain collections inside a level freely, as deep as you like: by street, by floor, by who is working on what |
| `PROP_Bin` inside `LVL_City` | `Bin` is exported **twice**: to `props/PROP_Bin.glb`, and into `levels/LVL_City.glb` as one more object of the level, standing where it was modelled | **No.** It looks like "the level has a bin prop in it". It is a prop file nobody placed, plus a loose box in the level that is not a copy of anything. Keep the `PROP_` collection outside the level and place it with a collection instance ([Placing copies](addon-copies.md)) |
| `COL_City` beside `LVL_City`, at the top | `collision/COL_City.glb`, on its own | Yes: this is where collision belongs. **Inside** `LVL_City` its meshes would also be in the level's file, and drawn |
| `Props`, a plain collection at the top with `PROP_Lamp` and `PROP_Bench` in it | `props/PROP_Lamp.glb` and `props/PROP_Bench.glb`. `Props` has no role, so it is no file | Yes. A plain collection (or a `DEV_` one) around collections that have a role is only tidiness |

Three more cases follow from the same rule:

| Case | What happens |
|---|---|
| A `DEV_` collection inside `LVL_City` | Its objects are exported with the level. `DEV_` leaves a collection out only when it is not inside an exported one: keep notes at the top |
| A collection inside `LVL_City` unticked in the Outliner (excluded from the view layer) | Its objects are exported with the level all the same |
| A `CH_` or `LVL_` collection inside another exported collection | Exported twice, as the prop is |

So: **collections with a role at the top (or inside plain collections); plain
collections anywhere.** The panel's Role line follows the rule: for `Kerb` it says
"In LVL_City (through Street): a level, exported to assets/levels/".

**Check scene** names every nesting that will not do what it looks like:

| It says | For |
|---|---|
| "is inside LVL_City: its objects are exported twice, to props/PROP_Bin.glb and as a part of LVL_City. Move it out of LVL_City and place copies with a collection instance" (warning) | A `PROP_` or `CH_` collection inside an exported one |
| "... or the level draws what should only be collided with" (warning) | A `COL_` collection inside an exported one |
| "DEV_ leaves a collection out only when it is not inside an exported one. Its objects are exported with LVL_City. Move it out" (warning) | A `DEV_` collection inside an exported one |
| "is switched off in the view layer, and is inside LVL_City: its objects are exported with it all the same" (note) | An excluded plain collection inside an exported one |

To move a collection out: drag it onto **Scene Collection** in the Outliner. Nothing
else changes; objects keep their places.

## The buttons

Click **Change** to show them. They act on the **active collection** (the one
highlighted in the Outliner), not on the object's.

| Button | What it does |
|---|---|
| **Level**, **Collision**, **Prop**, **Character**, **Dev only** | Renames the active collection: takes off a role prefix if it has one, and puts this one on. The pressed-in button is the role it has now |
| **Add a coarser version** | Copies the selected mesh object beside itself as `<name>_LOD1` (or the next free number) with a mesh of its own and `LodDistance` = 20 (40 for the second, 60 for the third). Simplify the copy by hand; the game shows it from that distance. For versions made by the converter instead, see [Levels of detail from the panel](addon-lod.md) |

Renaming a `PROP_` collection changes the name copies must ask for: **Mark copies**
(or the next save or export) updates `PropSpawn` on every instance of it.

## Other names

These are conventions too; the panel does not set them, the [Blender guide](../BLENDER.md#every-property-and-name-in-one-table) lists them:
`<name>.001` families of markers, `<picture>.full.png` for a picture that keeps all
its colours, tile set and sprite sheet names.

## Try changing

| Do | What happens |
|---|---|
| Drag `PROP_Lamp` into `LVL_Yard` in the Outliner and press **Check scene** | "PROP_Lamp: is inside LVL_Yard: its objects are exported twice, to props/PROP_Lamp.glb and as a part of LVL_Yard. ..." Export now, and the level's file has the prop's objects in it as plain objects of the level, at the place they were modelled (the add-on's test does this with a bin and reads the file) |
| Make a collection `Kerbs` inside `LVL_Yard` and move the posts into it | Nothing changes in the game: the posts are in the level's file as before, and **Check scene** says nothing |
| Name a collection `lvl_Yard` and press **Check scene** | "a collection whose prefix is not in capitals: it is not exported" |
| With it active, press **Level** | It becomes `LVL_lvl_Yard`: the button adds a prefix, it does not guess what the old letters meant. Rename it to `LVL_Yard` by hand |
| Press **Add a coarser version** on `Door` | `Door_LOD1` appears, in the same collections, with one property: `LodDistance` = 20. Its mesh is a copy, so editing it leaves `Door` alone |

Next: [Placing copies of a prop](addon-copies.md)
