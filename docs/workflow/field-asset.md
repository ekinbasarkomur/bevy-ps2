# A reference to an asset

A field that names something the game loads: a prop, a character, a level, a picture,
a sound, an animation, a spawn point, or a kind.

Example: `Leads` of the door in [`examples/workflow`](../examples.md#workflow) names
a level. The engine's own `Spawner` (on `Nest`, a kind) and `PropSpawn` (on the
lamps' markers, a prop) are asset fields too.

```rust
// examples/workflow/src/kinds/door.rs
Field::asset("Leads", Asset::Level, "").about("The level behind it")

// in setup: the name, kept for when the door is used
Door { leads: String::from(fields.text("Leads")), .. }

// later, wherever the game opens the door:
levels.switch_to(&door.leads);
```

![Leads on the door: a picker of the game's levels](../images/workflow/panel-asset.png)

The example checks that the door of the yard has `leads == "Wrong"`: the name of its
second level, as picked.

Every sort of asset:

```rust
use bevy_ps2::{Asset, Field};

Field::asset("Drops", Asset::Prop, "")              // the name of a PROP_ collection
Field::asset("Next", Asset::Level, "")              // the name of a level
Field::asset("Cry", Asset::Sound, "")               // a sound file in assets/
Field::asset("Greets", Asset::Animation, "Wave")    // an animation's name

// in setup: the name, to load or look up
let drops: &str = fields.text("Drops");
```

![Spawner: a picker of the game's kinds](../images/workflow/panel-spawner.png)

Every asset field is **stored as text**: a name. What differs is what the panel's
picker offers and what **Check scene** looks for.

| `Asset::` | The picker lists | The stored text | Load it with |
|---|---|---|---|
| `Prop` | `PROP_` collections of the .blend, and `PROP_*.glb` in `assets/props/` | `Lamp` (without `PROP_`) | `Model::prop(name)` |
| `Character` | `CH_` collections and files | `Guard` | `Model::character(name)` |
| `Scene` | Both, with their prefix | `PROP_Lamp`, `CH_Guard` | `Model::collection(name)` (an `Option`) |
| `Level` | `LVL_` collections and files | `Yard` | `levels.switch_to(name)` |
| `Texture` | Pictures in the game's assets folder | `ui/heart` (the path inside `assets/`, without its ending) | the game's own loading: [Assets and file names](../assets.md) |
| `Sound` | `.wav` files | `sounds/step` | [Sound and music](../audio.md) |
| `Music` | `.mp3`, `.ogg`, `.flac`, `.m4a`, `.wav` files | `music/yard` | [Sound and music](../audio.md) |
| `Animation` | The names of all NLA tracks in the .blend | `Wave` | the character's `AnimationPlayer` |
| `SpawnPoint` | The spawn points of the scene | `north gate` | `scenes.spawn_point(level, name)` |
| `Kind` | The game's kinds, from the list file | `Guard` | `commands.spawn_kind(name, ..)`, a `Spawner` |

A text name costs nothing until the game loads it, and loading is the game's choice:
a field only carries the name.

A reference to a **mesh object** of the same scene is `Field::mesh("Shape")`: like
[`Field::object`](field-object.md), with a picker that lists only meshes.

**Materials** are not offered. A material has no name on the game's side: what a
material sets (texture, both sides, see-through, baked light) is read from the
material itself at export. The panel's "Material" section shows those settings, with
where Blender sets each.

## What is checked

| Asset | Converter | **Check scene** in Blender |
|---|---|---|
| `Kind` | **An error** (a warning with `unknown_kind = "warn"`): the list file names every kind | The same, red |
| Prop, character, level | Not checked: the converter sees one file at a time | A warning if neither the .blend nor the assets folder has it |
| Texture, sound, music | Not checked | A warning if the assets folder has no such file |
| Animation, spawn point | Not checked | A warning if the .blend has none by that name |

## Try changing

| Change | What happens |
|---|---|
| Set `Spawner` to `Gard` by hand | Red in the panel with "did you mean 'Guard'?". The build stops: `'Spawner' is 'Gard', and the game has no kind called that`. With `unknown_kind = "warn"` it goes on, with the warning `object 'Nest': 'Spawner' is 'Gard', and the game has no kind called that (did you mean 'Guard'?)`. At run time the game prints `Kind: there is no kind called 'Gard'` once and the spawner makes nothing: `spawner Some((0, 0, 0)), spawned 0`. Eight of the example's checks fail, among them the one that expects `Gost` to be the only unknown kind |
| Set `Leads` to `Wrnog` | The converter says nothing: it sees one file at a time and cannot know the game's levels. **Check scene** in Blender warns `'Leads' names the level 'Wrnog', which is not there`. In the game `door.leads` is `"Wrnog"`, and the example's check for the name fails |
| Rename the collection `PROP_Lamp` to `PROP_Lantern` | The copies in the level still say `PropSpawn` = `Lamp`, and **Check scene** lists each twice: `'PropSpawn' names the prop 'Lamp', which is not there` and `a copy of PROP_Lantern that does not say so yet: press Mark copies`. **Mark copies** (and every export) writes `PropSpawn` = `Lantern` on them. The add-on's test does exactly this |
| Write `Model::character("Gard")` in `Guard::setup` | The game prints `Model: could not load characters/CH_Gard.scn: File(Error(-1))` for every guard, placed or spawned. The guards are there and walk, without a figure, a skin or a player |

Back to [Fields and their types](fields.md)
