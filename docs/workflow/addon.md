# The Blender add-on

The add-on is one panel in Blender that knows the game's kinds and fields. This page
is its manual, in the order you meet its parts: installing it, the panel for one
object, what names make of collections, levels of detail, the hints drawn in the 3D
view, and the tab for the whole file with the export and the check.

The pictures show the yard of [`examples/workflow`](example.md#the-workflow-example),
built in Blender by `tools/doc-shots/run.sh`.

You can do without the add-on: it only writes ordinary custom properties, which you can
type yourself.

## Installing the add-on

The add-on is a folder of plain Python, `tools/blender/bevy_ps2_props/`, MIT like the
rest. It needs Blender 4.2 or later (made and tested with 5.1).

### Make the zip and install it

```sh
tools/blender/build-addon.sh          # writes target/bevy_ps2_props.zip
```

In Blender: **Edit → Preferences → Add-ons → the arrow at the top right → Install
from Disk...**, choose `bevy_ps2_props.zip`, and tick "bevy-ps2 properties" if it is
not ticked already. This is how the add-on's test installs it. (The zip also has an
extension manifest, `blender_manifest.toml`; installing it as an extension has not
been tried.)

The zip holds the add-on and copies of three files it shares with the converter, so
that both go by the same rules: `props.py` (the checks), `lod.py` (the level-of-detail
arithmetic) and `engine-properties.json` (the engine's own properties). After pulling
a new version of the engine, build the zip and install it again.

### Where the panel is

- The 3D view's sidebar (press **N**), tab **bevy-ps2**: the panels "Object" and
  "Scene / Game".
- The Properties editor: the **Object** tab has a panel "bevy-ps2" (the same as
  "Object"), and the **Scene** tab has one (the same as "Scene / Game").
- **Add → bevy-ps2** in the 3D view: a new object of one of the game's kinds.

### How it finds the game

Save the .blend **inside the game's folder**, anywhere under it:

```
my-game/
    Cargo.toml
    assets/
        properties.json     ← the list the build writes
    art/
        yard.blend          ← found from here
```

The add-on walks up from the .blend's folder until it finds `assets/properties.json`
(or a `Cargo.toml` beside a folder `assets`). The first line of the panel says what it
found:

![The panel's first line: which game, how many kinds, when the list was read](../images/workflow/panel-search.png)

A .blend kept elsewhere: choose the list by hand in the **Scene / Game** tab
("List"). The path is stored **relative to the .blend**, so the pair can move
together and no folder of your computer ends up in the file.

Without any list the panel still works, with the engine's own properties only: no
kinds, nothing of the game's.

### It follows the code by itself

Every second and a half the add-on looks at the list file's date. When a build has
rewritten it, the add-on reads it again and redraws: a kind added in Rust is in the
`Kind` dropdown and under **Add → bevy-ps2** before you have switched windows. The
time on the panel's first line is when it last read.

The round arrow beside that line (**Reload**) reads it at once.

The watching stops while no list is set, and costs one look at a file's date
otherwise.

### What it does, and what it never does

| It does | It never does |
|---|---|
| Reads `assets/properties.json` | Changes the list, or any Rust file |
| Writes **ordinary custom properties** on objects, the same as typing them in Object → Custom Properties | Stores anything of its own in the object: no hidden data |
| Renames a collection, when you press a Role button | Renames anything by itself |
| Exports to the game's `assets/` folder, when you press Export | Runs the game's build |
| Writes `InstanceOf` and `PropSpawn` on collection instances, on Mark copies, on saving and on exporting | |

A file made with the add-on opens, exports and converts the same **without** it. A
file made without it shows up in the panel as it is.

### Testing it

```sh
tools/blender/test-addon.sh
```

Starts a Blender without a window and with settings of its own (yours are not
touched), installs the zip, and does what a person would through the same buttons:
sets kinds and fields, places copies, checks the scene, fixes it, exports, converts
the export and looks for every property in the `.scn`; then changes the list file and
sees the panel follow. About 90 checks; it ends with `addon-test: PASS`.

It is not part of CI: the CI machines have no Blender. Run it after changing the
add-on, `tools/props.py` or `tools/engine-properties.json`.

### Try changing

| Change | What happens |
|---|---|
| Add a kind `Barrel` to the list file while Blender is open (the test does this by writing the file) | Within two seconds `Barrel` is among the kinds and **Add → bevy-ps2 → Barrel** makes an empty in its shape |
| Change a default in the list (`Brightness` 1 → 1.5) | Every lamp that set nothing shows 1.5, greyed; `Lamp.B`, which set 3.5, keeps it |
| Remove a kind from the list | Its objects turn red: **Check scene** lists each with "the game has no kind called that" |
| Disable the add-on | The panels go; every custom property is still there |

## The panel

One panel shows everything the game will read from the selected object. It is in the
3D view's sidebar (**N**, tab **bevy-ps2**, "Object") and in the Properties editor's
Object tab ("bevy-ps2").

![The panel for the guard](../images/workflow/panel-guard.png)

### From top to bottom

| Part | What it is |
|---|---|
| **The first line** | The game, how many kinds it has, and when the list was last read. The round arrow is **Reload** |
| **Search** | Type part of a name: only the fields whose names contain it stay |
| **Role** | What the object's collection makes of it: [Roles](#roles-what-a-name-makes-of-a-collection) |
| **Kind** | The object's kind, and the kind's fields under their headings |
| *(headings such as* **Placement**, **Collision**, **Spawner**, **The game's own***)* | The engine's and the game's properties **the object has**, each under its group |
| **Animation events** | `Event.<animation>.<name>` properties, if the object has any |
| **Fields of a kind this object is not** | A field of some kind on an object that is not of that kind: nothing reads it |
| **Not known to the game** | Properties nobody declared, in red, with the name that was probably meant |
| **Add a property** | A menu of every known property, by group |
| **Levels of detail** | For a mesh: the converter's settings. [Levels of detail from the panel](#levels-of-detail-from-the-panel) |
| **Material** | For an object with a material: what the game reads from it, and where Blender sets each. Read-only |

Nothing is shown that does not apply: an empty has no "Levels of detail", an object
without a spawner has no "Spawner".

### A field's row

![Rows of the lamp copy: one set, two not](../images/workflow/panel-lamp-copy.png)

| | A field the object **sets** | A field it does **not** set |
|---|---|---|
| Looks | A dot, the name, an editor | Greyed: the name, the value that applies, where it comes from |
| The editor | By type: [Fields](fields.md) | |
| Hover | The field's description from Rust (`about`) | |
| Right button | The curved arrow, **Reset to default**: removes the property | The pencil, **Set**: gives the object the value as its own. For a choice or reference: the dropdown arrow, which opens the picker |

"Where it comes from" is one of: `the root of PROP_Lamp`, `the game's setting`,
`the default of Lamp`, `the default`; for a level-of-detail setting also
`assets/lod.toml [levels]` or `built in`. See
[where a value comes from](copies-and-rules.md#where-a-value-comes-from).

### Kind

The dropdown lists the game's kinds; the **✕** beside it removes `Kind`. Choosing a
kind writes one custom property, `Kind`. It does not write the kind's fields: they
stay at their defaults until you set one.

Under it is the kind's description from Rust, then its fields. A field with
`.group("Patrol")` sits under a folding heading "Patrol".

A copy of a prop shows the **prop's** kind ("Lamp · the prop's") and that kind's
fields: [Copies](copies-and-rules.md#copies-and-what-they-may-change). A spawner shows the fields of the kind it makes, under
"Handed to each Guard it makes": [Spawners](spawners.md).

### Properties the object has

![The spawner's properties under their heading](../images/workflow/panel-spawner.png)

Each property the object has is under its group's heading, with its companions
(`SpawnCount` and the rest belong beside `Spawner`). **Remove …** takes the property
and its companions off.

Notes that can appear under a property:

- "This game does not read it. In Rust: `app.property::<AimTarget>("AimTarget")`":
  the engine has the property, but only a game that registers it reads it, and this
  one does not.
- "Not in the engine yet: arrives with ...": the property is listed for a feature
  that has not been merged. (No property of the engine's table is marked so now.)

### Add a property

A menu with a column a group: Placement, Spawner, Collision, Behaviour, Rendering,
Distances, Aim, Level flow and the rest, and "The game's own" for properties the game
described with `.describe(..)`. Hover over an entry for its description and what kind
of object it goes on. Entries the object already has are greyed. "(later)" marks a
property that is not in the engine yet.

The property is added with its default and the right editor.

### Wrong things, in red

![A crate with a wrong type and a renamed property](../images/workflow/panel-wrong.png)

- A value of the wrong type or out of range: the row is red, with the reason under it
  (the same sentence the build prints).
- A property nobody knows: under "Not known to the game". The button **→ Speed**
  renames it to the suggested name, keeping its value (if the object has no property
  of that name yet). **✕** removes it.

![A misspelt name with its suggestion](../images/workflow/panel-typo.png)

### Several objects at once

![Two crates selected](../images/workflow/panel-crates.png)

With several objects selected the panel shows the **active** one (the last selected)
and says how many are selected. Then:

- every **button** acts on all of them: choosing a kind, **Set**, **Reset**,
  **Remove**, **Add a property**, the pickers, the flag toggles;
- typing into an **editor** changes the active object only (it is Blender's own
  field). The two-sheets button beside it, **Copy to selected**, gives every selected
  object the active one's value.

### Search

![Searching for "spe"](../images/workflow/panel-search.png)

The search box filters field rows by name, in every section. Clear it with its **✕**.

### Try changing

Each is a step of `tools/blender/test-addon.sh`.

| Do | What happens |
|---|---|
| Choose `Lamp` in the Kind dropdown on a new cube | The cube has exactly one custom property: `Kind` = `Lamp`. `Brightness` shows "1 · the default of Lamp" |
| Press the pencil on `Brightness` | The cube gets `Brightness` = 1.0, a Float with limits 0 and 4 and the tooltip from Rust |
| Select three crates, press the pencil on `Weight`, type 40, press **Copy to selected** | All three have `Weight` = 40 |
| Press **Reset** on one | That crate has no `Weight`; the panel shows "10 · the default of Crate" |
| **Add a property → Spawner**, pick `Guard`, set `SpawnCount`; then **Remove Spawner** | The object has no custom properties left: the companions went with it |

## Roles: what a name makes of a collection

bevy-ps2 has no export settings per object. **Names decide**: a collection whose name
starts with `LVL_` is a level, and so on
([The layout](../BLENDER.md#the-layout)). The panel's **Role** section says what the
names make of the selected object, and has buttons that do the renaming.

![The Role section, with its buttons open](../images/workflow/panel-role.png)

### What it says

| Line | Meaning |
|---|---|
| "In LVL_Yard: a level, exported to assets/levels/" | The object is in an exported collection, and where its file goes |
| "In Collection: not exported" (with a warning sign) | The object is in no collection with a role: the game never sees it |
| "A coarser version of 'Rock' (level 1), by its name" | The object is called `Rock_LOD1`: [Level of detail](../lod.md#name_lod1-_lod2-_lod3-object-names) |
| "A copy of PROP_Lamp" | It is a collection instance: [Placing copies](copies-and-rules.md#placing-copies-of-a-prop) |
| "Shown as CH_Guard, which its kind loads in the game" | A collection instance used only to see the kind's figure in Blender |
| "The root of PROP_Lamp: its values are every copy's defaults" | The first top-level object of a prop or character collection: [Copies](copies-and-rules.md#copies-and-what-they-may-change) |

### The prefixes

| Prefix | Role | Exported to |
|---|---|---|
| `LVL_` | A level: what you see | `assets/levels/` |
| `COL_` | A level's collision; never drawn | `assets/collision/` |
| `PROP_` | A prop: placed any number of times | `assets/props/` |
| `CH_` | A character, with bones and animations | `assets/characters/` |
| `DEV_`, or none | Notes and references | not exported |

Capitals matter: `lvl_Yard` has no role. **Check scene** points it out.

### Collections inside collections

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
| `PROP_Bin` inside `LVL_City` | `Bin` is exported **twice**: to `props/PROP_Bin.glb`, and into `levels/LVL_City.glb` as one more object of the level, standing where it was modelled | **No.** It looks like "the level has a bin prop in it". It is a prop file nobody placed, plus a loose box in the level that is not a copy of anything. Keep the `PROP_` collection outside the level and place it with a collection instance ([Placing copies](copies-and-rules.md#placing-copies-of-a-prop)) |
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

### The buttons

Click **Change** to show them. They act on the **active collection** (the one
highlighted in the Outliner), not on the object's.

| Button | What it does |
|---|---|
| **Level**, **Collision**, **Prop**, **Character**, **Dev only** | Renames the active collection: takes off a role prefix if it has one, and puts this one on. The pressed-in button is the role it has now |
| **Add a coarser version** | Copies the selected mesh object beside itself as `<name>_LOD1` (or the next free number) with a mesh of its own and `LodDistance` = 20 (40 for the second, 60 for the third). Simplify the copy by hand; the game shows it from that distance. For versions made by the converter instead, see [Levels of detail from the panel](#levels-of-detail-from-the-panel) |

Renaming a `PROP_` collection changes the name copies must ask for: **Mark copies**
(or the next save or export) updates `PropSpawn` on every instance of it.

### Other names

These are conventions too; the panel does not set them, the [Blender guide](../blender/in-the-game.md) lists them:
`<name>.001` families of markers, `<picture>.full.png` for a picture that keeps all
its colours, tile set and sprite sheet names.

### Try changing

| Do | What happens |
|---|---|
| Drag `PROP_Lamp` into `LVL_Yard` in the Outliner and press **Check scene** | "PROP_Lamp: is inside LVL_Yard: its objects are exported twice, to props/PROP_Lamp.glb and as a part of LVL_Yard. ..." Export now, and the level's file has the prop's objects in it as plain objects of the level, at the place they were modelled (the add-on's test does this with a bin and reads the file) |
| Make a collection `Kerbs` inside `LVL_Yard` and move the posts into it | Nothing changes in the game: the posts are in the level's file as before, and **Check scene** says nothing |
| Name a collection `lvl_Yard` and press **Check scene** | "a collection whose prefix is not in capitals: it is not exported" |
| With it active, press **Level** | It becomes `LVL_lvl_Yard`: the button adds a prefix, it does not guess what the old letters meant. Rename it to `LVL_Yard` by hand |
| Press **Add a coarser version** on `Door` | `Door_LOD1` appears, in the same collections, with one property: `LodDistance` = 20. Its mesh is a copy, so editing it leaves `Door` alone |

## Levels of detail from the panel

The converter can cut a model down to the console's budget and make coarser versions
for far away ([Automatic levels of detail](../lod.md)). Its settings are custom
properties of a mesh object, or tables in the game's `assets/lod.toml`. The panel's
**Levels of detail** section shows the settings **as they apply to the selected
object** and where each comes from, and edits them.

The picture shows `Ground` of the yard.

![Levels of detail for the ground](../images/workflow/panel-lod.png)

### The settings

| Row | Property | Meaning |
|---|---|---|
| `NoAutoLod` | switch | Nothing automatic for this object |
| `LodTopTriangles` | number | The budget the object itself is cut to: a count above 1, a share up to 1.0, 0 for no limit |
| `LodTopTexture` | pixels, a power of two | The longest side its texture may keep; 0 for the converter's largest |
| `LodLevels` | whole number, 0 to 3 | How many coarser versions are made |
| the table | `LodTriangles`, `LodTextures`, `LodColours`, `LodDistances` | One row a coarser version: its triangles, its texture's side, its texture's colours, and from how far it is shown |

### Where a value comes from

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

### The table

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

### Preview levels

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

### Versions made by hand

An object named `<name>_LOD1` is a coarser version made by hand
([Roles](#roles-what-a-name-makes-of-a-collection)). For it the section shows only `LodDistance`, and says
that the converter leaves it as it is.

### Distances the game sets

`LodDistances` is baked into the file. To change distances while the game runs, or by
kind, use the `Lod` component ([Levels of detail](../lod.md)). In a world of tiles
([Large worlds](../tiles.md)) a `PropSpawn` object also takes `PropLodDistances`,
`LodHide` and `LoadRadius`, and any top-level object `SpawnRadius`; `DrawDistance`
([Draw distance](../draw-distance.md)) is read once the game registers it. The panel
offers them all under "Distances".

In the 3D view each distance of the selected object is a ring:
[Hints in the 3D view](#hints-in-the-3d-view).

### Try changing

Each is a step of `tools/blender/test-addon.sh`.

| Do | What happens |
|---|---|
| Select a mesh in a `LVL_` collection of a game without `lod.toml` | `LodTopTriangles` shows "4000 · built in for levels" |
| Write `[LVL_Yard]` `LodTopTriangles = 3000` into `assets/lod.toml` | The row shows "3000 · assets/lod.toml [LVL_Yard]" on the next redraw |
| Press **+ Level** on an object where one level applies | The object gets `LodLevels` = 2, and nothing else |
| Press **Edit rows** | It gets `LodTriangles` = [0.25, 0.0625], `LodTextures`, `LodColours`, `LodDistances` = [15, 30] |
| Set `LodDistances` to [30, 20] | Red, and **Check scene** lists it: "'LodDistances' should rise: each distance further than the one before" |

## Hints in the 3D view

Numbers in a panel say little about a place. With **Hints in the 3D view** ticked
(Scene / Game tab; on by default) the add-on draws what the properties mean.

Here is the yard from above, with the guard, the spawner, the door and the ground
selected.

![The yard with hints](../images/workflow/view-hints.png)

| Hint | For | Drawn |
|---|---|---|
| **A ring** on the ground | Each distance of a **selected** object: a field in metres (`Field::number(..).unit(Unit::Metres)`), `SpawnScatter`, `LodDistance`, each of `LodDistances`, `LodHide`, `DrawDistance`, and for a world of tiles `SpawnRadius` and `LoadRadius` | A circle of that radius around the object, with the property's name and value |
| **A cone** | An object that looks: `LineOfSight` or `LookFor`, with its `Range` and `Cone` (the usual 20 m and 60° to each side where they are not set) | A ring of the range, and a wedge of it as wide as the cone, the way the object faces |
| **A capsule or a box** | A hit area: `Hitbox` (the radius) with `HitLength`, or with `HitHalf` | The capsule's outline from the object along its +Y (the game's −z), turned and scaled with the object; with `HitHalf`, the box |
| **A line down** | `GroundProbe` (the reach) with `Lift` | From `Lift` above the object straight down by the reach, with a small cross at its end |
| **A line** | Each [reference to another object](fields.md#a-reference-to-another-object) of a **selected** object | A line to that object, labelled with the field's name |
| **A label** | Every **visible** object with a `Kind` or a `Spawner` | The kind's name, in the kind's colour (`KindInfo::color`) |

In the picture: the guard's three `Round` lines to its posts, the door's `Opens` line
to `Lamp.B`, the green ring of the spawner's `SpawnScatter` (2 m), and each object's
kind. `Gost` at the bottom left is the kind of an object whose `Kind` is misspelt:
the label shows what the file says.

Colours of rings: green for a spawner, blue for levels of detail, yellow for
distances, red for senses and hit areas, white for a game's own field.

The hints are drawn by the add-on over the view; they are not objects, are not
exported, and are not in a render. They are skipped in a Blender without a window.
At most 50 selected objects get rings and lines, and 300 visible ones a label.

### The shape and colour of an empty

A kind without a figure is an empty. `KindInfo` says how it looks. The
crate's:

From `examples/workflow/src/kinds/crate_.rs`, lines 48-53:

```rust
fn info() -> KindInfo {
    KindInfo::new(Self::NAME)
        .about("A box with a weight and something in it")
        .group("Things")
        .shape(KindShape::Cube, 0.4)
}
```

**Add → bevy-ps2 → Crate** makes an empty drawn as a cube of that size.
Shapes: `PlainAxes`, `Arrows`, `SingleArrow`, `Circle`, `Cube`, `Sphere`, `Cone`.
`.color(Color(..))` is the label's colour and the object's viewport colour.
`.group("Things")` is the heading the kind is under in the Add menu.

### Try changing

| Do | What happens |
|---|---|
| Set `SpawnScatter` on a selected spawner to 2 | One ring of 2 m, labelled "SpawnScatter 2 m" (the add-on's test asks for exactly this) |
| Select the guard | Lines to `Post.A` and `Post.B`, one for each name in `Round` |
| Untick **Hints in the 3D view** | All of it goes. The setting is for the session, not saved in the file |

## The Scene / Game tab

What belongs to the whole file and not to one object: which game it is for, the
export, and the check. It is the panel "Scene / Game" in the 3D view's sidebar and
"bevy-ps2" in the Properties editor's Scene tab.

![The Scene / Game tab after Check scene](../images/workflow/panel-game.png)

### Which game

| Row | What |
|---|---|
| **List** | The game's `assets/properties.json`. Empty: the add-on uses the one it found by walking up from the .blend, and says which ("Found by itself: //../assets/properties.json"). A path chosen here is stored relative to the .blend |
| **Assets** | The game's assets folder, where the export goes and where pickers look for files. Empty: the folder the list is in |

`//` is Blender's sign for "the folder of this .blend".

### Export for bevy-ps2

One button instead of an exporter set up for each collection
([the long way](../BLENDER.md#setting-up-the-exporters-step-by-step) still works).
It:

1. marks every collection instance ([Placing copies](copies-and-rules.md#placing-copies-of-a-prop));
2. exports each collection that has a role to its folder:
   `LVL_Yard` → `assets/levels/LVL_Yard.glb`, `PROP_Lamp` → `assets/props/PROP_Lamp.glb`,
   `COL_` → `assets/collision/`, `CH_` → `assets/characters/`;
3. uses the settings the converter expects, taken from the list file: glTF Binary,
   custom properties on, cameras and lights on, animations as NLA tracks, the active
   vertex colours, Y up.

`DEV_` collections and collections without a prefix are skipped. **What is exported**
(fold it open) lists every collection with its file, and the settings.

Each file is written around its collection's **Instance Offset** (Properties, the
Collection tab, Instancing; 0, 0, 0 unless set): that point of the .blend is the zero of
the file, and Blender draws a copy of the collection from the same point. So props can
stand side by side in one .blend, and a level far from the middle. A `COL_` collection
without an offset takes that of its `LVL_`. Nothing in the .blend moves.

Then build the game as always: `./x pc <game>`. The add-on does not run the build.

### Mark copies

The button writes `InstanceOf` (and `PropSpawn` for a prop) on every collection instance of the
scene: [Placing copies](copies-and-rules.md#placing-copies-of-a-prop). Saving and exporting do it too; the button
is for seeing the result at once.

### The other rows

The tick box **Hints in the 3D view** switches [the hints](#hints-in-the-3d-view) on and off.

If the game has `assets/lod.toml`, a folding section shows its lines, read-only. Edit
the file in a text editor; the Object panel's
[Levels of detail](#levels-of-detail-from-the-panel) section shows what applies to each object.

### Check scene

Goes through every object and collection of the file and lists what the game would
not understand. Each entry is a button with the object's name: **click it to select
that object**, and the Object panel shows the same problem in red, with its fix.

| It finds | Level |
|---|---|
| Everything [the converter checks](checks.md#every-check): unknown names, wrong types, ranges, choices, references to objects | as there |
| A `Kind` or `Spawner` the game does not have | error (red) |
| A reference to a prop, character or level that neither the .blend nor the assets folder has; to a picture or sound file that is not in the assets folder; to an animation or spawn point the .blend does not have | warning |
| A property only a registering game reads, which this game does not register (`AimTarget` without `app.property::<AimTarget>(..)`) | warning |
| A collection instance that is not marked | warning |
| A collection instance of something that is neither `PROP_` nor `CH_` | warning |
| `<name>_LOD1` without an object `<name>`, or with another parent | warning |
| A collection whose prefix is in small letters (`lvl_Yard`) | warning |
| A `PROP_`, `CH_`, `COL_`, `LVL_` or `DEV_` collection inside an exported collection: its objects would be exported with that one too ([Collections inside collections](#collections-inside-collections)) | warning |
| A plain collection inside an exported one that is switched off in the view layer: exported all the same | note |
| An object with properties in no exported collection | note |
| `COL_X` without `LVL_X`; a prop with several top-level objects (only the first by name is its root) | note |

The line under the button says how many there are, or "nothing wrong".

### Fix renamed

Appears when the list has an entry for a property that was renamed in Rust
(`.renamed_from("WalkSpeed")`). It renames that property on **every object of the
file**, keeping each value, and checks again.

### Try changing

Each is a step of `tools/blender/test-addon.sh`, on a scene like the one in the
picture.

| Do | What happens |
|---|---|
| Press **Check scene** on the yard with its three planted mistakes | "5 to look at": the unknown kind `Gost` (red), `Brightnes` with "did you mean", `Brightness` 9 out of range, `WalkSpeed` renamed, `Weight` as text |
| Click **Ghost** in the list | The object `Ghost` is selected and active |
| Press **Fix renamed** | `WalkSpeed` = 2.0 becomes `Speed` = 2.0 on the crate; four entries are left |
| Press **Export for bevy-ps2** in a game folder with `PROP_Lamp`, `CH_Guard` and `LVL_Yard` | `assets/characters/CH_Guard.glb`, `assets/levels/LVL_Yard.glb` and `assets/props/PROP_Lamp.glb` are written; the converter takes them without a warning, and the `.scn` has every property set in the panel |

Back to [the overview](README.md).
