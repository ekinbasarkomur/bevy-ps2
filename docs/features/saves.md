# Saves

Category: [Features](README.md) › Saving and files

## What it is

A save is a name and some bytes. The same code writes it to the memory card on a console,
to a folder on a PC and to the browser's storage on the web. A type that is
[`SaveData`](../reference.md#savedata) is stored with a tag, a version and a checksum, so
a broken or foreign save comes back as an error and never as half-filled data.

## Turn it on

Insert the [`Saves`](../reference.md#saves-1) resource. It is the one resource a game
inserts itself, because it needs the game's ID and title. A game without it saves nothing.

## Smallest example

```rust
use bevy_ps2::Saves;

app.insert_resource(Saves::new("SLUS_990.21", "Launch Counter"));

fn save(mut saves: ResMut<Saves>) {
    saves.store("progress", &[3, 1, 4]).unwrap();
    let back = saves.load("progress").unwrap();
}
```

## Settings and defaults

| Setting | What it is |
|---|---|
| `Saves::new(game_id, title)` | `game_id` is the disc's ID (`SLUS_990.21`), which names the save folder; `title` is what the console's browser shows, up to 32 letters, digits and spaces |
| `store(name, &bytes)`, `load(name)` | Write and read by name. Names are up to 31 letters, digits, `-` or `_` |
| `store_data(name, &value)`, `load_data::<T>(name)` | The same for a `SaveData` type: checked on the way back |
| `exists(name)`, `delete(name)`, `list()` | Whether it is there; remove it; the names of the game's saves |
| `free_space()` | Bytes free on the card; always 8 MB on a PC and the web |
| `pretend_card(state)` | Behave as if there were no card, or a full one, to try out messages on a PC |
| [`SaveWriter`](../reference.md#savewriter), [`SaveReader`](../reference.md#savereader) | The two halves by hand, without a type |

## Blender properties

None: this is set in code.

## Example program

- [`saves`](../examples/saves.md): a save written and read back byte for byte.
- [`launches`](../examples/launches.md): a typed save that still reads an older layout.
- [`slots`](../examples/slots.md): damaged saves, free space and the card's errors.

## Used in

Every example in which `SaveError`, `SaveData`, `SaveWriter` or `SaveReader` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `SaveError` at `examples/gleamway/src/lib.rs` line 143; `SaveData` at line 135; `SaveWriter` at line 139; `SaveReader` at line 143 |  |
| [`launches`](../examples/launches.md) | `SaveError` at `examples/launches/src/lib.rs` line 63; `SaveData` at line 55; `SaveWriter` at line 59; `SaveReader` at line 63 |  |
| [`saves`](../examples/saves.md) | `SaveError` at `examples/saves/src/lib.rs` line 48 |  |
| [`slots`](../examples/slots.md) | `SaveError` at `examples/slots/src/lib.rs` line 69; `SaveData` at line 58; `SaveWriter` at line 62; `SaveReader` at line 69 |  |

## Cost and limits

- Console status: storing and loading a save by name has **run on a real PlayStation 2**
  (version 0.9.0). Typed saves, deleting, listing, free space and the card's errors are
  **built for the console, not run on one yet**; `store` now asks the card first, so
  the old run has to be repeated too.
- Writing is slow and the game stands still meanwhile: keep saves small, and show a
  notice in the frame before.
- Only the memory card in slot 1. No date on a save, no icon of your own, and the engine
  does not format cards.
- A card hands out room in pieces of 1024 bytes, plus about 5 KB once for the folder and
  its icon. The engine puts 14 bytes in front of a typed save.
- There is no `serde`: a save is `u8`, `u16`, `u32`, `i32`, `f32`, `bool`, `str` and
  `bytes` fields in a fixed order.

## Guide and reference

- Guide: [Saves](../saves.md#step-1-what-is-in-a-save),
  [what can go wrong](../saves.md#step-4-free-space-and-what-can-go-wrong),
  [rules for a memory card](../saves.md#rules-for-a-memory-card)
- Reference: [`Saves`](../reference.md#saves-1), [`SaveError`](../reference.md#saveerror),
  [`SaveData`](../reference.md#savedata), [`SaveWriter`](../reference.md#savewriter),
  [`SaveReader`](../reference.md#savereader)
- Related features: [Save slots](save-slots.md), [Settings that are kept](saved-settings.md),
  [An autosave with its notice](autosave.md), [Disc images](disc-images.md)
