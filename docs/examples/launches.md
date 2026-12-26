# `launches`

Category: [Examples](README.md) › Saving and files

## What it shows

A save that counts: how many times the program has been started, and how many times Cross
has been pressed in all those runs together. It is a typed save that still reads the older
layout, written by the autosave.

## Picture

![The example launches on screen](../images/examples/launches.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc launches --run` |
| In a browser | `./x web launches --run` |
| On a console | `./x ps2 launches --release --run` |
| Its checks | `./x pc launches --test`, `./x web launches --test`, `./x ps2 launches --release --test` |

## Controls

Cross: count a press and save. Triangle: start counting from nothing again.

## What it checks

6 checks (`./x pc launches --test`); the program prints each with `ok` or `FAIL`:

- a save's bytes turn back into what was saved
- bytes that are not a save are refused
- the first read found a save or reported none
- this launch was counted
- the save was written
- a later run finds this launch on the card

## Uses

| Feature or property | Where in this example |
|---|---|
| [An autosave with its notice](../features/autosave.md) | `AutosavePlugin` at `src/lib.rs` line 117; `Autosave` at line 118; `Autosaved` at line 174 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 150 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 184; `GamepadButton` at line 196 |
| [Settings that are kept](../features/saved-settings.md) | `SaveData` at `src/lib.rs` line 55 |
| [Saves](../features/saves.md) | `SaveError` at `src/lib.rs` line 63; `SaveData` at line 55; `SaveWriter` at line 59; `SaveReader` at line 63 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 247 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 138 |
- **Engine types:** [`Autosave`](../reference.md#autosave),
  [`AutosavePlugin`](../reference.md#autosaveplugin),
  [`Autosaved`](../reference.md#autosaved), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`FrameStats`](../reference.md#framestats),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SaveData`](../reference.md#savedata),
  [`SaveError`](../reference.md#saveerror), [`SaveReader`](../reference.md#savereader),
  [`SaveWriter`](../reference.md#savewriter), [`Saves`](../reference.md#saves),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2 before its latest change; not run there since.

## Files

`examples/launches/src/lib.rs`.

## See also

- Guide: [When the save changes: versions](../saves.md#when-the-save-changes-versions)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
