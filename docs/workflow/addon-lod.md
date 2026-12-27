# Levels of detail from the panel

The converter can cut a model down to the console's budget and make coarser versions
for far away ([Automatic levels of detail](../lod.md)). Its settings are custom
properties of a mesh object, or tables in the game's `assets/lod.toml`. The panel's
**Levels of detail** section shows the settings **as they apply to the selected
object** and where each comes from, and edits them.

Example: `Ground` in the yard, as `tools/doc-shots/workflow_shots.py` builds it.

![Levels of detail for the ground](../images/workflow/panel-lod.png)

## The settings

| Row | Property | Meaning |
|---|---|---|
| `NoAutoLod` | switch | Nothing automatic for this object |
| `LodTopTriangles` | number | The budget the object itself is cut to: a count above 1, a share up to 1.0, 0 for no limit |
| `LodTopTexture` | pixels, a power of two | The longest side its texture may keep; 0 for the converter's largest |
| `LodLevels` | whole number, 0 to 3 | How many coarser versions are made |
| the table | `LodTriangles`, `LodTextures`, `LodColours`, `LodDistances` | One row a coarser version: its triangles, its texture's side, its texture's colours, and from how far it is shown |

## Where a value comes from

A greyed row shows the value that applies and its source. From weakest to strongest:

| Source, as the panel says it | What it is |
|---|---|
| `built in` | The converter's defaults |
| `built in for levels` | The defaults for that folder: levels 4,000 triangles, characters 1,000 |
| `assets/lod.toml [default]` | The game's file, for everything |
| `assets/lod.toml [levels]` | The game's file, for that folder |
| `assets/lod.toml [LVL_Yard]` | The game's file, for that one collection |
| *(a dot, an editor)* | The object's own custom property |

The add-on reads `lod.toml` from the game's assets folder with the converter's own
reader. In the picture the game's file says `LodTopTriangles = 3000` under
`[levels]`, and the ground sets `LodLevels` = 2 itself.

## The table

Without rows of its own an object's levels follow the rule: each coarser version has
a quarter of the triangles, half the texture side, the same colours and twice the
distance of the one before. The table shows those numbers greyed.

| Button | What it does |
|---|---|
| **+ Level**, **− Level** | Writes `LodLevels` on the selected objects, one more or fewer (0 to 3) |
| **Edit rows** | Writes all four lists onto the object, filled in by the rule, so that each cell becomes an editor. From then on the object's rows are its own |

A cell that is the object's own is a number field; drag or type.

Problems show in red under the table, the same sentences the build prints:
distances that do not rise, a texture side that is not a power of two.

## Preview levels

**Preview levels** works out what the converter would make of the object, with the
converter's own arithmetic (`tools/lod.py`, which the add-on carries):

```
Ground: 5,292 triangles as it is
the object: 3,000 triangles, no texture
_LOD1: 750 triangles, no texture, from 20 m
_LOD2: 188 triangles, no texture, from 40 m
```

The triangle counts of the coarser versions are **targets**. The preview does not run
the simplifier (that takes seconds to minutes and is the build's job), and the
simplifier may stop above a target rather than tear a seam: a flat-shaded box of 12
triangles cannot be cut at all. The build's report has what was really made.

## Versions made by hand

An object named `<name>_LOD1` is a coarser version made by hand
([Roles](addon-roles.md)). For it the section shows only `LodDistance`, and says
that the converter leaves it as it is.

## Distances the game sets

`LodDistances` is baked into the file. To change distances while the game runs, or by
kind, use the `Lod` component ([More for models](../models.md)). In a world of tiles
([Large worlds](../tiles.md)) a `PropSpawn` object also takes `PropLodDistances`,
`LodHide` and `LoadRadius`, and any top-level object `SpawnRadius`; `DrawDistance`
([Draw distance](../draw-distance.md)) is read once the game registers it. The panel
offers them all under "Distances".

In the 3D view each distance of the selected object is a ring:
[Hints in the 3D view](addon-hints.md).

## Try changing

Each is a step of `tools/blender/test-addon.sh`.

| Do | What happens |
|---|---|
| Select a mesh in a `LVL_` collection of a game without `lod.toml` | `LodTopTriangles` shows "4000 · built in for levels" |
| Write `[LVL_Yard]` `LodTopTriangles = 3000` into `assets/lod.toml` | The row shows "3000 · assets/lod.toml [LVL_Yard]" on the next redraw |
| Press **+ Level** on an object where one level applies | The object gets `LodLevels` = 2, and nothing else |
| Press **Edit rows** | It gets `LodTriangles` = [0.25, 0.0625], `LodTextures`, `LodColours`, `LodDistances` = [15, 30] |
| Set `LodDistances` to [30, 20] | Red, and **Check scene** lists it: "'LodDistances' should rise: each distance further than the one before" |

Next: [Hints in the 3D view](addon-hints.md)
