# Settings that are kept

Category: [Features](README.md) › Saving and files

## What it is

Volumes, an inverted camera and vibration belong to the player, not to one save slot.
[`SettingsPlugin`](../reference.md#settingsplugin) keeps a resource of yours in a save of
its own: it is read before the game starts and stored again a moment after it changes.
The options screen only changes the resource.

## Turn it on

Make the resource [`SaveData`](../reference.md#savedata) and `Default`, insert
[`Saves`](../reference.md#saves-1), and add `SettingsPlugin::<T>::new(name)`. A game that
does not add the plugin runs none of it.

## Smallest example

```rust
app.insert_resource(Saves::new("SLUS_990.21", "My Game"))
    .add_plugins(SettingsPlugin::<Settings>::new("settings"));

fn louder(mut settings: ResMut<Settings>) {
    settings.music = (settings.music + 10).min(100);   // stored half a second later
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SettingsPlugin::<T>::new(name)` | | The name of the save the resource is kept in |
| `settle_frames` | 25 | Frames the resource must stay the same after a change before it is stored: a slider moved ten steps is one write |
| `SettingsFile<T>::loaded` | | How reading went at the start; `Some(Err(SaveError::NotFound))` on a first run |
| `SettingsFile<T>::stored` | | How the last write went |
| `SettingsFile<T>::pending()` | | True from a change until its write: show "SAVING" while it is |

## Blender properties

None: this is set in code.

## Example program

- [`slots`](../examples/slots.md): settings in a save of their own, beside the slots.
- [`gleamway`](../examples/gleamway.md): an options menu whose choices are kept.

## Used in

Every example in which `SettingsPlugin`, `SettingsFile` or `SaveData` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `SettingsPlugin` at `examples/gleamway/src/lib.rs` line 319; `SettingsFile` at `examples/gleamway/src/demo.rs` line 338; `SaveData` at `examples/gleamway/src/lib.rs` line 135 |  |
| [`launches`](../examples/launches.md) | `SaveData` at `examples/launches/src/lib.rs` line 55 |  |
| [`slots`](../examples/slots.md) | `SettingsPlugin` at `examples/slots/src/lib.rs` line 179; `SettingsFile` at line 398; `SaveData` at line 58 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The plugin inserts `T::default()` and replaces it before `Startup` if the save is there
  and whole, so every `Startup` system already sees the player's values.
- The write is a few dozen bytes, but it is a write: the game stands still for it, as for
  any save.
- A choice of TV standard cannot change while the game runs: store it here and use it at
  the next start (see [Display options](display-options.md)).

## Guide and reference

- Guide: [Saves: Step 3: settings](../saves.md#step-3-settings)
- Reference: [`SettingsPlugin`](../reference.md#settingsplugin),
  [`SettingsFile`](../reference.md#settingsfile), [`SaveData`](../reference.md#savedata)
- Related features: [Saves](saves.md), [Menus](menus.md),
  [Volume groups, fades and crossfades](volume-groups.md)
