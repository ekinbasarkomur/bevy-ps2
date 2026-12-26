# A reference to an asset

A field that names something the game loads: a prop, a character, a level, a picture,
a sound, an animation, a spawn point, or a kind.

Example: the `Spawner` property of `Nest` in
[`examples/workflow`](../examples.md#workflow) names a kind, and `PropSpawn` on the
lamps' markers names a prop. Both are the engine's own asset fields.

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
| Set `Spawner` to `Gard` by hand | Red in the panel with "did you mean 'Guard'?". The build stops: `'Spawner' is 'Gard', and the game has no kind called that`. With `unknown_kind = "warn"` it goes on, with the warning `'Spawner' is 'Gard', and the game has no kind called that (did you mean 'Guard'?)`; at run time the spawner still makes its three, but each is an empty entity with an `UnknownKind("Gard")`, and the game prints `Kind: there is no kind called 'Gard'` for each |
| Rename the collection `PROP_Lamp` to `PROP_Lantern` | The copies in the level still say `PropSpawn` = `Lamp`. **Mark copies** (and every export) writes the new name on them |

Back to [Fields and their types](fields.md)
