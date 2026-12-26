# The panel

One panel shows everything the game will read from the selected object. It is in the
3D view's sidebar (**N**, tab **bevy-ps2**, "Object") and in the Properties editor's
Object tab ("bevy-ps2").

Example: the yard of [`examples/workflow`](../examples.md#workflow); the pictures are
made by `tools/doc-shots/run.sh`.

![The panel for the guard](../images/workflow/panel-guard.png)

## From top to bottom

| Part | What it is |
|---|---|
| **The first line** | The game, how many kinds it has, and when the list was last read. The round arrow is **Reload** |
| **Search** | Type part of a name: only the fields whose names contain it stay |
| **Role** | What the object's collection makes of it: [Roles](addon-roles.md) |
| **Kind** | The object's kind, and the kind's fields under their headings |
| *(headings such as* **Placement**, **Collision**, **Spawner**, **The game's own***)* | The engine's and the game's properties **the object has**, each under its group |
| **Animation events** | `Event.<animation>.<name>` properties, if the object has any |
| **Fields of a kind this object is not** | A field of some kind on an object that is not of that kind: nothing reads it |
| **Not known to the game** | Properties nobody declared, in red, with the name that was probably meant |
| **Add a property** | A menu of every known property, by group |
| **Levels of detail** | For a mesh: the converter's settings. [Levels of detail from the panel](addon-lod.md) |
| **Material** | For an object with a material: what the game reads from it, and where Blender sets each. Read-only |

Nothing is shown that does not apply: an empty has no "Levels of detail", an object
without a spawner has no "Spawner".

## A field's row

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
[where a value comes from](overrides.md#where-a-value-comes-from).

## Kind

The dropdown lists the game's kinds; the **✕** beside it removes `Kind`. Choosing a
kind writes one custom property, `Kind`. It does not write the kind's fields: they
stay at their defaults until you set one.

Under it is the kind's description from Rust, then its fields. A field with
`.group("Patrol")` sits under a folding heading "Patrol".

A copy of a prop shows the **prop's** kind ("Lamp · the prop's") and that kind's
fields: [Copies](overrides.md). A spawner shows the fields of the kind it makes, under
"Handed to each Guard it makes": [Spawners](spawners.md).

## Properties the object has

![The spawner's properties under their heading](../images/workflow/panel-spawner.png)

Each property the object has is under its group's heading, with its companions
(`SpawnCount` and the rest belong beside `Spawner`). **Remove …** takes the property
and its companions off.

Notes that can appear under a property:

- "This game does not read it. In Rust: `app.property::<AimTarget>("AimTarget")`":
  the engine has the property, but only a game that registers it reads it, and this
  one does not.
- "Not in the engine yet: arrives with feat/sight": the property is listed for a
  feature that has not been merged.

## Add a property

A menu with a column a group: Placement, Spawner, Collision, Behaviour, Rendering,
Distances, Aim, Level flow and the rest, and "The game's own" for properties the game
described with `.describe(..)`. Hover over an entry for its description and what kind
of object it goes on. Entries the object already has are greyed. "(later)" marks a
property that is not in the engine yet.

The property is added with its default and the right editor.

## Wrong things, in red

![A crate with a wrong type and a renamed property](../images/workflow/panel-wrong.png)

- A value of the wrong type or out of range: the row is red, with the reason under it
  (the same sentence the build prints).
- A property nobody knows: under "Not known to the game". The button **→ Speed**
  renames it to the suggested name, keeping its value (if the object has no property
  of that name yet). **✕** removes it.

![A misspelt name with its suggestion](../images/workflow/panel-typo.png)

## Several objects at once

![Two crates selected](../images/workflow/panel-crates.png)

With several objects selected the panel shows the **active** one (the last selected)
and says how many are selected. Then:

- every **button** acts on all of them: choosing a kind, **Set**, **Reset**,
  **Remove**, **Add a property**, the pickers, the flag toggles;
- typing into an **editor** changes the active object only (it is Blender's own
  field). The two-sheets button beside it, **Copy to selected**, gives every selected
  object the active one's value. (Or hold **Alt** while editing, as anywhere in
  Blender.)

## Search

![Searching for "spe"](../images/workflow/panel-search.png)

The search box filters field rows by name, in every section. Clear it with its **✕**.

## Try changing

Each is a step of `tools/blender/test-addon.sh`.

| Do | What happens |
|---|---|
| Choose `Lamp` in the Kind dropdown on a new cube | The cube has exactly one custom property: `Kind` = `Lamp`. `Brightness` shows "1 · the default of Lamp" |
| Press the pencil on `Brightness` | The cube gets `Brightness` = 1.0, a Float with limits 0 and 4 and the tooltip from Rust |
| Select three crates, press the pencil on `Weight`, type 40, press **Copy to selected** | All three have `Weight` = 40 |
| Press **Reset** on one | That crate has no `Weight`; the panel shows "10 · the default of Crate" |
| **Add a property → Spawner**, pick `Guard`, set `SpawnCount`; then **Remove Spawner** | The object has no custom properties left: the companions went with it |

Next: [Roles](addon-roles.md) · [The Scene / Game tab](addon-game.md)
