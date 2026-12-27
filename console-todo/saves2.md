# Console run: saves and settings (branch `feat/saves2`)

Run on a PAL console with a real card on 2026-12-27: `slots` 21 of 21, `saves` 7 of 7,
`launches` 6 of 6, `menu` 6 of 6. Two bugs showed only there and are fixed: `list()` came
back empty (the folder entry shared its cache lines with other variables), and deleting a
save that is not there answered `Ok` (now `mcDelete`, whose answer is true). What is left
of this page: the looks on the TV, and a card that is missing, unformatted or full. Have a formatted memory card in slot 1 with 50 KB free.

## Run

```sh
./x ps2 saves --release --test      # 7 checks; passed on a console before, but `store` now asks the card first
./x ps2 slots --release --test      # 21 checks; about twenty small writes on frame 3
./x ps2 slots --test                # the debug build too
./x ps2 slots --release --test      # a second time: it must cope with what the first left
./x ps2 launches --release --test   # 6 checks; twice: the second run says "loaded: Ok(.. launches: 1 ..)"
./x ps2 quads --release --test      # 7 checks, framebuffer crc32 = 0x3d83e41d
./x ps2 rally --release --test      # 7 checks
```

The link step now has `-lmc` (`tools/link.mk`). If linking fails on `mcInit`,
`mcGetInfo`, `mcSync`, `fioDopen`, `fioDread`, `fioDclose`, `unlink` or `rmdir`, that
declaration in `crates/ps2-sys/src/lib.rs` is wrong.

## New PS2SDK declarations: what to verify for each

All in `crates/ps2-sys/src/lib.rs`, written from PS2SDK's headers, never linked or run.

| Declaration | Used by | Verify |
|---|---|---|
| `mc::mcInit(MC_TYPE_MC)` | `saves.rs`, `ask_card`, once | Returns 0 or more with `rom0:MCMAN`/`MCSERV` loaded by ps2link and by OPL. It must not hang (it waits for the driver) |
| `mc::mcGetInfo(0, 0, &kind, &free, &format)` + `mc::mcSync(0, null, &result)` | `ask_card`, before every `store` and after a failed `load` | `slots` prints `free space: Ok(N)`: N must be the card's free room in bytes (compare with the console's browser; N = clusters x 1024). `result` is taken as 0 or -1 = formatted card, -2 = unformatted, lower = no card. The very first call is expected to give -1 |
| the same, with no card | | Pull the card, run `saves`: check 1 must fail with the output `no memory card to write to` (`SaveError::NoCard`), at once and without a hang |
| the same, unformatted card | | If one is at hand: `slots` prints `free space: Err(NotFormatted)` |
| `fio::fioDopen` / `fioDread` / `fioDclose`, `fio::DirEntry` (300 bytes), `FIO_SO_IFDIR = 0x20` | `ps2_rt::fs::list`, `Saves::list` | `slots` prints `saves in the folder: ["slot-0", "slot-2"]` (plus `"settings"` on a second run) and the check `the folder's list has the two slots that are left` passes. `icon.sys`/`icon.icn` are left out by name; `.` and `..` must not appear (they are skipped by name and by the folder bit) |
| `mc::mcDelete` | `ps2_rt::card::remove`, `Saves::delete` | `a deleted slot is empty` and `deleting it again reports that there is nothing` pass. Then look at the folder `BASLUS-99012` in the console's browser or with a file manager: no empty folder named `slot-1` may be left (the ROM's file driver is known to make one when it removes a file; `rmdir` after `unlink` is there to undo it) |

## Checks that matter most on the console

- `free space is reported`, `three slots are written`, `the folder's list ...`, `a
  deleted slot ...`: the four that reach the new calls.
- `no card, an unformatted card and a full card each have their error`: pretended
  states; it shows that nothing is written when `store` refuses.
- `the first autosave is written when its notice has been up for 3 frames`: frame
  counts, the same as on a PC.

## Look at on the TV

- `slots`: USING THE MEMORY CARD for a few seconds (the picture stands still on frame
  3), then three lines SLOT 1..3 with LEVEL / COINS and a time, a settings line, `N KB
  FREE`. Twice, for about a quarter of a second each, SAVING - DO NOT REMOVE THE
  MEMORY CARD at the bottom; it must be visible *before* the short stall of the write.
- `launches`: LOADING, then SAVING - DO NOT REMOVE THE MEMORY CARD for half a second,
  then FIRST RUN or SAVED. Press ✕ quickly several times: the count goes up at once,
  the notice comes back, and at most one write a second happens.
- In the console's browser: the folders of `slots` ("Save Slots") and `launches` show
  with the gem icon and can be deleted there.

## Measured (PAL console, real card, 2026-12-27)

`examples/gleamway`, every call timed. The game stood still for all of it:

| What | First autosave in a new folder | An autosave of 63 bytes | A settings write of 17 bytes |
|---|---|---|---|
| Card's state and free room | | 108 ms | 28 to 83 ms |
| `icon.sys` opened and read | | 28 ms | |
| Folder | | 2 ms | |
| Save opened (emptied) | | 275 ms | 277 ms |
| Written | | 250 ms | 207 ms |
| Closed | | 185 ms | 185 ms |
| **The frame's work** | **2,103 ms** | **859 ms** | **700 to 763 ms** |

Reading 63 bytes back: 7.4 ms (open 2.6 to 3.6, size 1.5, read 1.5 to 2.0, close 0.8).

In the background (`examples/saves`, 12 of 12): 20,000 bytes in 79 frames, 60 bytes after
them in 36, and 2.9 ms of work in the longest frame.

## Still to run with the background writing

The console stopped answering before these:

```sh
./x ps2 gleamway --release --test   # 33 checks; autosave and settings in the background now
./x ps2 slots --release --test      # 24; reads and writes go through libmc, three checks of two copies
./x ps2 saves --release --test      # 12; again, for the last changes (exit, reading)
./x ps2 launches --release --test   # 6
./x ps2 menu --release --test       # 6
```

For the settings in the background, look at gleamway's `frame work, menus: ... at worst`:
it was 700 to 763 ms because of their write.

For the two copies (`Saves::in_two_copies`), also by hand: a game with it, the console
switched off while the notice is up, several times; the save before must load every time.
Not on the owner's card without asking.

Also: compare a save's attributes on the card (`mcGetDir`) between one written by 0.12
and one written now; both ways end in the same driver call with the same flags.

## Could not be checked here

- Whether `mcGetInfo` gives sensible answers on OPL's virtual memory card. If it does
  not, `ask_card` should return `Card::Unknown` there, which makes `store` write
  without the check, as it did before.
- A save replaced on a nearly full card: the check gives the old save's room back
  before it compares, by reading the old save; not tried on a real card.
- The cost of a write that fails half-way (card pulled during the write).
