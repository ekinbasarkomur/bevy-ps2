# Save slots

Category: [Features](README.md) › Saving and files

## What it is

Numbered saves to pick from on a load screen. Each slot holds the game's bytes, a line
that says what is in it ("LEVEL 3  FOREST") and a number that only grows, by which the
newest slot is found for "continue". An empty slot and a damaged one are told apart.

## Turn it on

Slots are methods of the [`Saves`](../reference.md#saves-1) resource the game has
inserted: there is nothing else to add.

## Smallest example

```rust
// Save into slot 0, with a summary and the seconds played.
saves.store_slot(0, "LEVEL 3  FOREST", seconds_played, &progress.to_bytes())?;

// The list for the load screen. Call it once when the screen opens.
for (number, slot) in saves.slots(3).iter().enumerate() {
    match slot {
        Slot::Empty => println!("SLOT {}  EMPTY", number + 1),
        Slot::Damaged => println!("SLOT {}  DAMAGED", number + 1),
        Slot::Used(info) => println!("SLOT {}  {}", number + 1, info.summary),
    }
}
```

## Settings and defaults

| Setting | What it is |
|---|---|
| `store_slot(slot, summary, stamp, &bytes)` | Writes a slot (numbered from 0). `stamp` is yours: seconds played, or a count of saves |
| `load_slot(slot)` | The bytes back; `NotFound` for an empty slot, `Damaged` for a broken one |
| `delete_slot(slot)` | Empties it |
| `slot(slot)`, `slots(count)` | A [`Slot`](../reference.md#slot): `Empty`, `Used(SlotInfo)` or `Damaged` |
| `newest_slot(count)` | The slot with the highest stamp |
| [`SlotInfo`](../reference.md#slotinfo) | `summary`, `stamp`, and `size` in bytes of the game's own data |
| [`SUMMARY_MAX`](../reference.md#summary_max) | A summary is cut to 64 bytes |

## Blender properties

None: this is set in code.

## Example program

- [`slots`](../examples/slots.md): three slots listed with their summaries, one deleted,
  damaged ones told apart.
- [`gleamway`](../examples/gleamway.md): one save slot in a whole small game.

## Used in

Every example in which `Slot`, `SlotInfo` or `SUMMARY_MAX` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Slot` at `examples/gleamway/src/demo.rs` line 515 |  |
| [`slots`](../examples/slots.md) | `Slot` at `examples/slots/src/lib.rs` line 172 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. Reading a folder and
  removing a file on the card are written from PS2SDK's headers and have never been run.
- `slots` reads every slot whole and checks it. On a memory card that is a moment per
  used slot: do it once per screen, not per frame.
- There is no date: the engine does not read the console's clock yet. Show the play time.
- Slots are files named `slot-0`, `slot-1`, ... in the game's folder; there can be as
  many as fit on the card.

## Guide and reference

- Guide: [Saves: Step 2: save slots](../saves.md#step-2-save-slots)
- Reference: [`Saves`](../reference.md#saves-1), [`Slot`](../reference.md#slot),
  [`SlotInfo`](../reference.md#slotinfo), [`SUMMARY_MAX`](../reference.md#summary_max)
- Related features: [Saves](saves.md), [An autosave with its notice](autosave.md),
  [Menus](menus.md)
