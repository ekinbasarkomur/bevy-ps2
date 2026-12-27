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
| Name a collection `lvl_Yard` and press **Check scene** | "a collection whose prefix is not in capitals: it is not exported" |
| With it active, press **Level** | It becomes `LVL_lvl_Yard`: the button adds a prefix, it does not guess what the old letters meant. Rename it to `LVL_Yard` by hand |
| Press **Add a coarser version** on `Door` | `Door_LOD1` appears, in the same collections, with one property: `LodDistance` = 20. Its mesh is a copy, so editing it leaves `Door` alone |

Next: [Placing copies of a prop](addon-copies.md)
