# The list file and the checks

The tools must know what the game's Rust code declares, or they could not tell a
property from a typing mistake. This page has two parts: the file that carries the
declarations from Rust to Blender and the converter, and the checks made with it.

## The list file

`assets/properties.json` is how Blender and the converter learn what the game's Rust
code declares: its kinds, their fields, its property rules, and the engine's own
properties. **Rust is the source. The file is only for tools**: the game never reads
it, and it is not copied onto the disc.

The example's is
[`examples/workflow/assets/properties.json`](../../examples/workflow/assets/properties.json).

### Who writes it, and when

Every build does, when something changed:

```sh
./x pc workflow          # or web, or ps2: each runs the step first
```

```
props: examples/workflow/assets/properties.json: 4 kinds, 1 properties of the game's, 140 of the engine's
```

The step:

1. builds the game for this computer with the cargo feature `describe`
   (in `target/describe/`, apart from the real build);
2. runs it with `PS2_PROPS=<file>`: the game builds its `App` as always, and instead
   of running, writes what was registered and ends;
3. joins that with the engine's own table (`tools/engine-properties.json`) and writes
   `assets/properties.json`, **only if the content differs**.

It is skipped when nothing it depends on changed (the game's sources and `Cargo.toml`,
the engine's four files that define fields, the engine's table, `tools/props.py`), so an
ordinary build pays nothing. A game that registers no kind and no property has no list
and no step.

By hand:

```sh
./x props workflow       # make it now, whatever the cache says
./x pc workflow --no-props     # build without the step
```

If the step cannot run (the game does not build for this computer), the build says so
loudly, **keeps the old file** and goes on:

```
props: WARNING: could not list workflow's properties and kinds: the game did not build or run on this machine
props: WARNING: ... assets/properties.json is left as it was and may be out of date
```

`./x props` alone stops with an error instead.

**Commit the file.** It is small, it changes only when registrations do, and whoever
works in Blender needs it without building the game.

### What this costs the game

Nothing. The descriptions (`about`, `range`, `group`, `KindInfo`) exist only with the
`describe` feature, which only the step turns on. In a console build a field is its
name, type and default.

### What is in it

Cut short, with one kind and two properties of the many:

```json
{
 "format": 1,
 "game": "workflow",
 "kind_property": "Kind",
 "kinds": [
  {
   "name": "Lamp",
   "about": "A light on a post",
   "group": "Things",
   "shape": "SPHERE", "size": 0.3,
   "color": [1, 0.90196, 0.58824],
   "model": "PROP_Lamp",
   "fields": [
    {"name": "Brightness", "type": "number", "default": 1, "about": "How strongly it shines: 4 is full",
     "group": "", "min": 0, "max": 4, "step": 0.1},
    {"name": "Tint", "type": "color", "default": [1, 1, 1], "about": "The colour of its light", "group": ""},
    {"name": "Lit", "type": "switch", "default": true, "about": "Whether it is on when the level begins", "group": ""}
   ]
  }
 ],
 "properties": [
  {"name": "Rotate", "type": "number", "default": 0.0, "about": "The object turns about its own up axis at this speed.",
   "group": "Behaviour", "unit": "degrees_per_second", "reads": "engine", "on": "any object", "from": "engine"},
  {"name": "Points", "type": "whole", "default": 10, "about": "What the object is worth when collected",
   "group": "", "min": 0, "max": 1000, "from": "game", "registered": true}
 ],
 "settings": {"Tint": "1 0.902 0.706"},
 "patterns": [{"pattern": "Event.<animation>.<name>", "type": "number", "array": true}],
 "names": [{"name": "LVL_<Name>", "what": "collection", "role": "level", "folder": "levels"}],
 "export": {"export_format": "GLB", "export_extras": true, "export_animation_mode": "NLA_TRACKS"},
 "material_notes": [{"name": "Double-sided", "set_in": "Material > Settings > Backface Culling (off)"}]
}
```

| Key | What |
|---|---|
| `format` | 1. A tool that meets a higher number should say it is too old |
| `game` | The game's name |
| `kind_property` | The property that names an object's kind: `Kind` unless the game said `app.kind_property(..)` |
| `kinds` | Each kind, by name: `about`, `group`, `shape` and `size` (how an empty of the kind looks in Blender), `color`, `model` (a collection it looks like), and its `fields` |
| `properties` | Every property known by name: the engine's (`"from": "engine"`) and the game's described ones (`"from": "game"`) |
| `settings` | The game-wide values, `app.property_default` |
| `patterns` | Names with a moving part: animation events |
| `names` | The naming conventions (`LVL_`, `_LOD1`, ...) |
| `export` | The glTF export settings the converter expects: **Export for bevy-ps2** uses exactly these |
| `material_notes` | What is read from a material, and where Blender sets it |

A field or property:

| Key | What |
|---|---|
| `name`, `type` | `number`, `whole`, `switch`, `text`, `multiline`, `choice`, `flags`, `color`, `color_alpha`, `vector2`, `vector3`, `angle`, `direction`, `object`, `mesh`, `asset`, `marker`, `any` |
| `default` | In the form people see: an angle in degrees, a colour as three numbers 0 to 1 |
| `about`, `group` | The tooltip; the heading |
| `min`, `max`, `step`, `unit` | For numbers |
| `choices` | The names of a choice or flags field |
| `asset` | What an asset field names: `prop`, `character`, `scene`, `level`, `texture`, `sound`, `music`, `animation`, `spawn_point`, `kind` |
| `list` | `true`: several values, with commas |
| `renamed_from` | Names the field had before |
| `companion_of` | The property it belongs beside; a list where it belongs beside several (`Mask`: `["Trigger", "Hitbox"]`) |
| `ring`, `cone_of`, `hint` | For the add-on's 3D view: a distance drawn as a ring; an angle drawn as a wedge of that other property's range; `capsule` (a hit area) or `drop` (a line down) |
| `reads` | For an engine property: `engine` (always read), `converter` (a setting for the build), `game` (read only if the game registers it) |
| `registered` | For a `reads: game` property: whether this game does |
| `register` | The Rust line that registers it |
| `arrives_with` | The engine does not read it yet: the branch that brings it |

The order is fixed (kinds by name, the engine's properties in the table's order, then
the game's by name), and the file has no paths and no names of people: building it on
two computers gives the same bytes.

### The engine's own table

`tools/engine-properties.json` lists every property the engine or the converter reads:
`SpawnPoint`, `PropSpawn`, `Rotate`, `Trigger`, the level-of-detail settings and the
rest of [the table in the Blender guide](../blender/in-the-game.md).
`tools/check-docs.py` fails if the loader, the converter or an engine component reads
a property that the table or the guide does not have.

An entry can also be marked `arrives_with`: a property that is **not in the engine
yet**, with the branch that brings it. The panel shows it with "(later)" and a note, and
the converter does not warn about it. No entry is marked so today.

### Try changing

| Change | What happens |
|---|---|
| Add a field to a kind, run `./x pc workflow` | `props:` prints its line and `properties.json` has the field. An open Blender shows it within two seconds: [the add-on watches the file](addon.md#it-follows-the-code-by-itself) |
| Run `./x pc workflow` again with nothing changed | No `props:` line: the step was skipped. The file's date is unchanged |
| Change only a comment in `lamp.rs` | The step runs (the sources changed) and prints its line with `(unchanged)` at the end: the content is the same, so the file is **not** rewritten (its date stays) and Blender does not reload |
| Break the game's code so it does not compile, build | The `props: WARNING` lines, then the real build fails on the same error. The old list stays |

## Checks

A misspelt property name is silent by nature: the game asks for `Brightness`, the
file says `Brightnes`, and the default is used. So the tools check every custom
property of every object against [the list file](#the-list-file), in two places with
the same rules (`tools/props.py`):

- **the converter**, on every build;
- **the add-on**, as you work: red rows in the panel, and **Check scene**.

The example has a level for this, `LVL_Wrong`, with one mistake in each object.

### What the build prints

```
gltf2scene:   warning: LVL_Wrong: object 'Ghost': 'Kind' is 'Gost', and the game has no kind called that
gltf2scene:   warning: LVL_Wrong: object 'Lamp.Typo': 'Brightnes' is not a property the game knows (did you mean 'Brightness'?)
gltf2scene:   warning: LVL_Wrong: object 'Lamp.Far': 'Brightness' is 9, outside 0 to 4
gltf2scene:   warning: LVL_Wrong: object 'Crate.Odd': 'Weight' should be a number, and is the text 'heavy'
gltf2scene:   warning: LVL_Wrong: object 'Old': 'WalkSpeed' is now called 'Speed'
```

`python3 tools/props.py --self-test` converts both of the example's levels and fails
unless the yard is clean and each of these five lines is printed.

### Every check

| What is wrong | Level | Message |
|---|---|---|
| A name nobody declared | warning | `'Brightnes' is not a property the game knows (did you mean 'Brightness'?)` The suggestion is the closest known name, if one is close |
| A name that was renamed (`renamed_from`) | warning | `'WalkSpeed' is now called 'Speed'`. Where the old name is also one the engine knows beside another property (`WalkSpeed` belongs beside `MoveIntent`), it is the old name only on an object without that other property |
| The wrong type | warning | `'Weight' should be a number, and is the text 'heavy'` |
| A number outside its range | warning | `'Brightness' is 9, outside 0 to 4` |
| A fraction where a whole number belongs | warning | `'SpawnCount' should be a whole number, and is 2.5` |
| A choice that is not in the list | warning | `'Mood' is 'angry', which is not one of calm, alert` |
| Flags with bits beyond the names | warning | `'Team' is 9, which has bits beyond its 3 names` |
| A colour or vector with the wrong count of numbers | warning | `'Tint' should be 3 numbers, and is a list of 2` |
| A reference to an object the file does not have | warning | `'Opens' names 'Lamp.Z', and there is no object called that in this file` |
| Level-of-detail distances that do not rise | warning | `'LodDistances' should rise: each distance further than the one before` |
| A level-of-detail list longer than `LodLevels` | warning | `'LodDistances' has 3 entries for 2 levels: the last 1 are not used` |
| A texture size that is not a power of two | warning | `'LodTopTexture' is 100, which is not a power of two` |
| **A `Kind` (or `Spawner`) the game does not have** | **error** | `'Kind' is 'Gost', and the game has no kind called that` |

**Check scene** in Blender adds what only Blender can see: a collection whose prefix
is in small letters, a copy that is not marked yet, a reference to a prop or file
that is not there, an object with properties in no exported collection
([The Scene / Game tab](addon.md#check-scene)).

### A wrong kind stops the build

A wrong value still gives a game that runs. A wrong `Kind` gives an object that does
nothing at all, so by default it is an error:

```
gltf2scene:   ERROR: LVL_Wrong: object 'Ghost': 'Kind' is 'Gost', and the game has no kind called that
gltf2scene: LVL_Wrong: 1 object names a kind the game does not have (see above). Fix the name in Blender,
add the kind in the game, or build with unknown_kind = "warn" (docs/workflow/checks.md)
```

To make it a warning, in the game's `Cargo.toml`:

```toml
[package.metadata.ps2]
unknown_kind = "warn"
```

The example has this line, because its second level is wrong on purpose. Use it while
levels are ahead of the code: an artist places `Kind` = `Barrel` before a programmer
writes `Barrel`.

### What the game does with a wrong value

The game does not check; it reads. `examples/workflow` spawns `LVL_Wrong` and checks
what each mistake turns into:

| In the file | In the game |
|---|---|
| `Kind` = `Gost` | The entity gets [`UnknownKind("Gost")`](../reference.md#unknownkind) and the game prints `Kind: there is no kind called 'Gost'`. `Query<(&UnknownKind, &Name)>` finds them all |
| `Spawner` = `Gard` | The spawner makes nothing and gets `UnknownKind("Gard")` itself; the same line is printed once ([Spawners](spawners.md)) |
| `Brightnes` = 3 | Nothing reads it. `Brightness` is the default, 1 |
| `Brightness` = 9 (range 0 to 4) | 9. A range is for the tools; clamp in `setup` if the game needs it: `fields.number("Brightness").clamp(0.0, 4.0)` |
| `Weight` = `heavy` | `fields.number("Weight")` is the default, 10: text where a number belongs counts as not set |
| `WalkSpeed` = 2 (renamed to `Speed`) | Nothing reads it. `Speed` is the default |

### Without a list file

A game without `assets/properties.json` (it registers nothing, or the file was never
made) is converted exactly as before: no checks, no warnings.

The converter by hand takes the file as an option:

```sh
python3 tools/gltf2scene.py assets/levels/LVL_Yard.glb out/ levels/ --properties=assets/properties.json --unknown-kind=warn
```

### Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Delete `unknown_kind = "warn"` from the example's `Cargo.toml` | The build stops at `LVL_Wrong` with the ERROR above. Nothing is run |
| Set the door's `Opens` to `Lamp.Z` | `warning: LVL_Yard: object 'Door': 'Opens' names 'Lamp.Z', and there is no object called that in this file`. The door's check fails: `door.opens` is `None` |
| Rename the field `Speed` to `Pace` with `.renamed_from("Speed")` | Two warnings, for `Guard` and for `Nest`: `'Speed' is now called 'Pace'`. Guards walk at 2 |
| Delete `.add_kind::<Door>()` | `'Kind' is 'Door', and the game has no kind called that`, and `Opens`, `Open` and `Swing` are "not a property the game knows": a kind's fields leave with it |

### Common mistakes

- **The converter warns about a property that is in the code**: the list file is old.
  Look for a `props: WARNING` further up in the build's output, or run
  `./x props <game>`.
- **Nothing is ever warned about**: the game has no `assets/properties.json`. A game
  that registers nothing has none.
- **The build passes and the door does nothing**: `Leads` names a level that is not
  there. The converter sees one file at a time; **Check scene** in Blender sees all.

Next: [The Blender add-on](addon.md).
