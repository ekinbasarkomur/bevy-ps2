# `saves`

Category: [Examples](README.md) › Saving and files

## What it shows

Saved games: it writes a save, reads it back, replaces it, and checks what a missing save
and a bad name report. On a console the save goes to the memory card in slot 1.

## Picture

![The example saves on screen](../images/examples/saves.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc saves --run` |
| In a browser | `./x web saves --run` |
| On a console | `./x ps2 saves --release --run` |
| Its checks | `./x pc saves --test`, `./x web saves --test`, `./x ps2 saves --release --test` |

## Controls

None: it runs by itself.

## What it checks

7 checks (`./x pc saves --test`); the program prints each with `ok` or `FAIL`:

- a save is written
- it reads back byte for byte
- a second write replaces it
- the newer, shorter save is what loads
- the save exists
- a save that was never written is reported missing
- a name that is not a file name is refused

The program ends when they are done.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 22 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 37 |
| [Saves](../features/saves.md) | `SaveError` at `src/lib.rs` line 48 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 42 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 32 |
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`FrameStats`](../reference.md#framestats),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SaveError`](../reference.md#saveerror),
  [`Saves`](../reference.md#saves), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/saves/src/lib.rs`.

## See also

- Guide: [Saves](../saves.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
