# The list file

`assets/properties.json` is how Blender and the converter learn what the game's Rust
code declares: its kinds, their fields, its property rules, and the engine's own
properties. **Rust is the source. The file is only for tools**: the game never reads
it, and it is not copied onto the disc.

Example: [`examples/workflow/assets/properties.json`](../../examples/workflow/assets/properties.json).

## Who writes it, and when

Every build does, when something changed:

```sh
./x pc workflow          # or web, or ps2: each runs the step first
```

```
props: examples/workflow/assets/properties.json: 4 kinds, 1 properties of the game's, 69 of the engine's
```

The step:

1. builds the game for this computer with the cargo feature `describe`
   (in `target/describe/`, apart from the real build);
2. runs it with `PS2_PROPS=<file>`: the game builds its `App` as always, and instead
   of running, writes what was registered and ends;
3. joins that with the engine's own table (`tools/engine-properties.json`) and writes
   `assets/properties.json`, **only if the content differs**.

It is skipped when nothing it depends on changed (the game's sources and `Cargo.toml`,
the engine's four files that define fields, the engine's table), so an ordinary build
pays nothing. A game that registers no kind and no property has no list and no step.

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

## What this costs the game

Nothing. The descriptions (`about`, `range`, `group`, `KindInfo`) exist only with the
`describe` feature, which only the step turns on. In a console build a field is its
name, type and default.

## What is in it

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

## The engine's own table

`tools/engine-properties.json` lists every property the engine or the converter reads:
`SpawnPoint`, `PropSpawn`, `Rotate`, `Trigger`, the level-of-detail settings and the
rest of [the table in the Blender guide](../BLENDER.md#every-property-and-name-in-one-table).
`tools/check-docs.py` fails if the loader, the converter or an engine component reads
a property that the table or the guide does not have.

It also lists properties that are **not in the engine yet** (hit boxes, sight, tiles,
draw distance), each marked with the branch that brings it. The panel shows them with
"(later)" and a note; the converter does not warn about them.

## Try changing

| Change | What happens |
|---|---|
| Add a field to a kind, run `./x pc workflow` | `props:` prints its line and `properties.json` has the field. An open Blender shows it within two seconds: [the add-on watches the file](addon-install.md#it-follows-the-code-by-itself) |
| Run `./x pc workflow` again with nothing changed | No `props:` line: the step was skipped. The file's date is unchanged |
| Change only a comment in `lamp.rs` | The step runs (the sources changed) and prints its line with `(unchanged)` at the end: the content is the same, so the file is **not** rewritten (its date stays) and Blender does not reload |
| Break the game's code so it does not compile, build | The `props: WARNING` lines, then the real build fails on the same error. The old list stays |

Next: [Checks](validation.md)
