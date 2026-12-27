# Saves and settings on a real memory card

Ran on a PAL console with a real card on 27 December 2026: `slots` 21 of 21 with the
two card faults fixed (the list of saves, deleting a save that is not there),
`saves` 12 of 12 with the writing in the background, `launches` 6 of 6 before that. Since
then settings can be written in the background and a save can be kept in two copies.
**Neither has run on a console.**

## Run

Have a formatted memory card in slot 1 with 50 KB free.

```sh
./x ps2 slots    --release --test   # 24 checks; twice: it must cope with what the first left
./x ps2 saves    --release --test   # 12
./x ps2 launches --release --test   # 6; twice: the count goes up by one
./x ps2 gleamway --release --test   # 33; see showcase.md
./x ps2 slots    --test             # the debug build
```

`slots` must print the card's free room as `free space: Ok(N)`, in bytes (5,777,408 in one
run; compare with the console's browser), and `saves in the folder:` without `icon.sys`,
`.` or `..`.

## Measured (a real card)

`examples/gleamway`, before anything was written in the background. The game stood still
for all of it:

| What | First autosave in a new folder | An autosave of 63 bytes | A settings write of 17 bytes |
|---|---|---|---|
| Card's state and free room | | 108 ms | 28 to 83 ms |
| `icon.sys` opened and read | | 28 ms | |
| Folder | | 2 ms | |
| Save opened (emptied) | | 275 ms | 277 ms |
| Written | | 250 ms | 207 ms |
| Closed | | 185 ms | 185 ms |
| **The frame's work** | **2,103 ms** | **859 ms** | **700 to 763 ms** |

Reading 63 bytes back: 7.4 ms. In the background (`examples/saves`): 20,000 bytes in 79
frames, 60 bytes after them in 36, 2.9 ms of work in the longest frame.

## By hand

- `slots`: USING THE MEMORY CARD for a few seconds, then three lines SLOT 1..3 with LEVEL /
  COINS and a time, a settings line, `N KB FREE`. Twice, for a moment each, SAVING - DO NOT
  REMOVE THE MEMORY CARD at the bottom.
- `launches`: LOADING, then the SAVING notice for half a second, then FIRST RUN or SAVED.
  Press ✕ quickly several times: the count goes up at once, the notice comes back, and at
  most one write a second happens.
- In the console's own browser: the folders of `slots` ("Save Slots") and `launches` show
  with the gem icon. In the folder `BASLUS-99012` there is no empty folder named `slot-1`.
- With **no card** in the slot from the start: `saves` fails its first check at once with
  `no memory card to write to`, without a hang.

## Only with the owner's yes (it can cost what is on a card)

Use a card with nothing on it that anyone wants.

- Deleting the two folders in the console's browser: only those two.
- An **unformatted card**: `slots` prints `free space: Err(NotFormatted)`.
- A **full or nearly full card**: `Err(CardFull)`, and nothing lost. A save replaced on a
  nearly full card: the check gives the old save's room back before it compares.
- **The console switched off while the notice is up**, several times, with a game that uses
  `Saves::in_two_copies`: the save before must load every time. (`slots` only pretends the
  cut; a small game of its own is wanted.)
- **The card pulled out during a write**: what the game says, and what is left on the card.

## Also open

- A save's attributes on the card (`mcGetDir`) written by 0.12 and written now: both ways
  end in the same driver call with the same flags.
- OPL's virtual memory card: does `mcGetInfo` give sensible answers there? If not,
  `ask_card` should return `Card::Unknown`, which makes `store` write without the check.
