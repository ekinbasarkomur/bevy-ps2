# Checks

A misspelt property name is silent by nature: the game asks for `Brightness`, the
file says `Brightnes`, and the default is used. So the tools check every custom
property of every object against [the list file](list-file.md), in two places with
the same rules (`tools/props.py`):

- **the converter**, on every build;
- **the add-on**, as you work: red rows in the panel, and **Check scene**.

Example: `LVL_Wrong` in [`examples/workflow`](../examples.md#workflow), a second
level with one mistake in each object.

## What the build prints

```
gltf2scene:   warning: LVL_Wrong: object 'Ghost': 'Kind' is 'Gost', and the game has no kind called that
gltf2scene:   warning: LVL_Wrong: object 'Lamp.Typo': 'Brightnes' is not a property the game knows (did you mean 'Brightness'?)
gltf2scene:   warning: LVL_Wrong: object 'Lamp.Far': 'Brightness' is 9, outside 0 to 4
gltf2scene:   warning: LVL_Wrong: object 'Crate.Odd': 'Weight' should be a number, and is the text 'heavy'
gltf2scene:   warning: LVL_Wrong: object 'Old': 'WalkSpeed' is now called 'Speed'
```

`python3 tools/props.py --self-test` converts both of the example's levels and fails
unless the yard is clean and each of these five lines is printed.

## Every check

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
([The Scene / Game tab](addon-game.md#check-scene)).

## A wrong kind stops the build

A wrong value still gives a game that runs. A wrong `Kind` gives an object that does
nothing at all, so by default it is an error:

```
gltf2scene:   ERROR: LVL_Wrong: object 'Ghost': 'Kind' is 'Gost', and the game has no kind called that
gltf2scene: LVL_Wrong: 1 object names a kind the game does not have (see above). Fix the name in Blender,
add the kind in the game, or build with unknown_kind = "warn" (docs/workflow/validation.md)
```

To make it a warning, in the game's `Cargo.toml`:

```toml
[package.metadata.ps2]
unknown_kind = "warn"
```

The example has this line, because its second level is wrong on purpose. Use it while
levels are ahead of the code: an artist places `Kind` = `Barrel` before a programmer
writes `Barrel`.

## What the game does with a wrong value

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

## Without a list file

A game without `assets/properties.json` (it registers nothing, or the file was never
made) is converted exactly as before: no checks, no warnings.

The converter by hand takes the file as an option:

```sh
python3 tools/gltf2scene.py assets/levels/LVL_Yard.glb out/ levels/ --properties=assets/properties.json --unknown-kind=warn
```

## Try changing

Each was done on `examples/workflow`.

| Change | What happens |
|---|---|
| Delete `unknown_kind = "warn"` from the example's `Cargo.toml` | The build stops at `LVL_Wrong` with the ERROR above. Nothing is run |
| Set the door's `Opens` to `Lamp.Z` | `warning: LVL_Yard: object 'Door': 'Opens' names 'Lamp.Z', and there is no object called that in this file`. The door's check fails: `door.opens` is `None` |
| Rename the field `Speed` to `Pace` with `.renamed_from("Speed")` | Two warnings, for `Guard` and for `Nest`: `'Speed' is now called 'Pace'`. Guards walk at 2 |
| Delete `.add_kind::<Door>()` | `'Kind' is 'Door', and the game has no kind called that`, and `Opens`, `Open` and `Swing` are "not a property the game knows": a kind's fields leave with it |

Next: [Installing the add-on](addon-install.md)
