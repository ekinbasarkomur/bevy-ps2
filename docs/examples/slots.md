# `slots`

Category: [Examples](README.md) › Saving and files

## What it shows

Everything a game does with saves beyond one named save: three slots listed with their
summaries, one deleted, damaged saves told apart, settings in a save of their own, free
space, the card's errors, and an autosave with its notice.

## Picture

![The example slots on screen](../images/examples/slots.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc slots --run` |
| In a browser | `./x web slots --run` |
| On a console | `./x ps2 slots --release --run` |
| Its checks | `./x pc slots --test`, `./x web slots --test`, `./x ps2 slots --release --test` |

## Controls

None: it runs by itself: the whole run is a script.

## What it checks

21 checks (`./x pc slots --test`); the program prints each with `ok` or `FAIL`:

- free space is reported
- after clearing up, all three slots are empty
- three slots are written
- the list shows each slot's summary, stamp and size
- the newest slot is found by its stamp
- a slot loads as the progress that was saved
- a deleted slot is empty, and the others are not
- deleting it again reports that there is nothing
- the folder's list has the two slots that are left
- a save with one byte changed is reported as damaged
- a save cut short is reported as damaged
- a save from an older version still loads
- a save of another kind is refused
- no card, an unformatted card and a full card each have their error
- settings were read at the start, or there were none yet
- changed settings wait until they stop changing
- then they are stored, and read back the same
- the first autosave is written when its notice has been up for 3 frames
- the notice stays for 10 more frames, then goes
- the notice's text holds the words exactly while it is due
- requests made right after wait for the interval, and the last one is written

## Uses

| Feature or property | Where in this example |
|---|---|
| [An autosave with its notice](../features/autosave.md) | `AutosavePlugin` at `src/lib.rs` line 185; `Autosave` at line 186; `Autosaved` at line 436; `SaveNotice` at line 232 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 182 |
| [Save slots](../features/save-slots.md) | `Slot` at `src/lib.rs` line 172 |
| [Settings that are kept](../features/saved-settings.md) | `SettingsPlugin` at `src/lib.rs` line 179; `SettingsFile` at line 398; `SaveData` at line 58 |
| [Saves](../features/saves.md) | `SaveError` at `src/lib.rs` line 69; `SaveData` at line 58; `SaveWriter` at line 62; `SaveReader` at line 69 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 158 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 210 |
| [Volume groups, fades and crossfades](../features/volume-groups.md) | `Volumes` at `src/lib.rs` line 101 |
- **Engine types:** [`Autosave`](../reference.md#autosave),
  [`AutosavePlugin`](../reference.md#autosaveplugin),
  [`Autosaved`](../reference.md#autosaved), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SaveData`](../reference.md#savedata), [`SaveError`](../reference.md#saveerror),
  [`SaveNotice`](../reference.md#savenotice), [`SaveReader`](../reference.md#savereader),
  [`SaveWriter`](../reference.md#savewriter), [`Saves`](../reference.md#saves),
  [`SettingsFile`](../reference.md#settingsfile),
  [`SettingsPlugin`](../reference.md#settingsplugin), [`Slot`](../reference.md#slot),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/slots/src/lib.rs`.

## See also

- Guide: [Save slots](../saves.md#step-2-save-slots)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
